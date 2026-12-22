//! Renders documents to textures without blocking the interface.
//!
//! On the desktop a worker thread does the drawing and only the newest request matters. The web
//! build has no threads, so it draws in place, using the cheaper draft mode while things move.

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::sync::Arc;
use tabard_core::{render, Document, RenderOptions, RenderOutput};

/// A finished picture plus where everything in it is.
pub struct Picture {
    pub texture: TextureHandle,
    /// The pixels, for the eyedropper.
    pub image: Arc<ColorImage>,
    pub output: RenderOutput,
}

#[derive(Clone)]
struct Job {
    doc: Document,
    opts: RenderOptions,
    long_side: u32,
}

struct Done {
    image: ColorImage,
    output: RenderOutput,
}

fn run(job: &Job) -> Option<Done> {
    let output = render(&job.doc, &job.opts);
    let img = tabard_raster::rasterize(&output.svg, job.long_side)
        .map_err(|e| log::error!("cannot draw {:?}: {e}", job.doc.name))
        .ok()?;
    let image = ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.rgba);
    Some(Done { image, output })
}

/// The main canvas picture.
pub struct Preview {
    pub picture: Option<Picture>,
    asked: Option<(Document, RenderOptions, u32)>,
    #[cfg(not(target_arch = "wasm32"))]
    worker: worker::Worker,
}

impl Preview {
    pub fn new(ctx: &egui::Context) -> Preview {
        let _ = ctx;
        Preview {
            picture: None,
            asked: None,
            #[cfg(not(target_arch = "wasm32"))]
            worker: worker::Worker::new(ctx.clone(), true),
        }
    }

    /// Asks for a picture of `doc` if the last request was for something else, and picks up
    /// finished ones.
    pub fn update(&mut self, ctx: &egui::Context, doc: &Document, opts: &RenderOptions, long_side: u32) {
        let same = self.asked.as_ref().is_some_and(|(d, o, s)| d == doc && o == opts && *s == long_side);
        if !same {
            self.asked = Some((doc.clone(), opts.clone(), long_side));
            let job = Job { doc: doc.clone(), opts: opts.clone(), long_side };
            #[cfg(not(target_arch = "wasm32"))]
            self.worker.send(String::new(), job);
            #[cfg(target_arch = "wasm32")]
            if let Some(done) = run(&job) {
                self.show(ctx, done);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        while let Some((_, done)) = self.worker.receive() {
            if let Some(done) = done {
                self.show(ctx, done);
            }
        }
    }

    fn show(&mut self, ctx: &egui::Context, done: Done) {
        let image = Arc::new(done.image);
        match &mut self.picture {
            Some(p) => {
                p.texture.set(image.clone(), TextureOptions::LINEAR);
                p.image = image;
                p.output = done.output;
            }
            None => {
                let texture = ctx.load_texture("canvas", image.clone(), TextureOptions::LINEAR);
                self.picture = Some(Picture { texture, image, output: done.output });
            }
        }
    }
}

/// Thumbnails for pickers, drawn when first seen.
pub struct Thumbs {
    ready: HashMap<String, Option<TextureHandle>>,
    /// Keys in order of creation, for dropping the oldest.
    order: std::collections::VecDeque<String>,
    /// Pictures that change with the design: by place, with the version wanted there.
    live: HashMap<String, (u64, Option<TextureHandle>)>,
    /// A drag is going on; live pictures wait until it ends.
    busy: bool,
    #[cfg(not(target_arch = "wasm32"))]
    worker: worker::Worker,
    #[cfg(target_arch = "wasm32")]
    queue: std::collections::VecDeque<(String, Job)>,
}

const MAX_THUMBS: usize = 1500;
/// Separates place and version in the key of a live picture.
const LIVE: char = '\u{1}';

fn place(key: &str) -> Option<&str> {
    key.split_once(LIVE).map(|(p, _)| p)
}

/// Number that changes whenever the document does, for [`Thumbs::live`].
pub fn fingerprint(doc: &Document) -> u64 {
    use std::hash::Hasher;
    struct Sink(std::hash::DefaultHasher);
    impl std::io::Write for Sink {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.write(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut sink = Sink(Default::default());
    let _ = serde_json::to_writer(&mut sink, doc);
    sink.0.finish()
}

impl Thumbs {
    pub fn new(ctx: &egui::Context) -> Thumbs {
        let _ = ctx;
        Thumbs {
            ready: HashMap::new(),
            order: Default::default(),
            live: HashMap::new(),
            busy: false,
            #[cfg(not(target_arch = "wasm32"))]
            worker: worker::Worker::new(ctx.clone(), false),
            #[cfg(target_arch = "wasm32")]
            queue: Default::default(),
        }
    }

    /// The thumbnail stored under `key`; `make` builds the document to draw the first time.
    /// `None` until it is ready.
    pub fn get(&mut self, key: &str, long_side: u32, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        if let Some(t) = self.ready.get(key) {
            return t.clone();
        }
        self.ready.insert(key.into(), None);
        self.order.push_back(key.into());
        if self.order.len() > MAX_THUMBS {
            if let Some(old) = self.order.pop_front() {
                self.ready.remove(&old);
            }
        }
        let mut doc = make();
        doc.assign_ids();
        let job = Job { doc, opts: RenderOptions::default(), long_side };
        #[cfg(not(target_arch = "wasm32"))]
        self.worker.send(key.into(), job);
        #[cfg(target_arch = "wasm32")]
        self.queue.push_back((key.into(), job));
        None
    }

    /// Picture for a place in the interface whose content changes with the design. While a new
    /// `version` is being drawn, and as long as something is dragged, the old one stays.
    pub fn live(&mut self, slot: &str, version: u64, long_side: u32, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        if self.live.len() > MAX_THUMBS {
            self.live.clear();
        }
        let old = self.live.get(slot).and_then(|l| l.1.clone());
        if self.live.get(slot).is_some_and(|l| l.0 == version) || (self.busy && old.is_some()) {
            return old;
        }
        self.live.insert(slot.into(), (version, old.clone()));
        let mut doc = make();
        doc.assign_ids();
        let job = Job { doc, opts: RenderOptions::default(), long_side };
        let key = format!("{slot}{LIVE}{version}");
        #[cfg(not(target_arch = "wasm32"))]
        self.worker.send(key, job);
        #[cfg(target_arch = "wasm32")]
        {
            self.queue.retain(|(k, _)| place(k) != Some(slot));
            self.queue.push_back((key, job));
        }
        old
    }

    /// Call once per frame.
    pub fn update(&mut self, ctx: &egui::Context) {
        self.busy = ctx.input(|i| i.pointer.any_down());
        #[cfg(not(target_arch = "wasm32"))]
        while let Some((key, done)) = self.worker.receive() {
            self.store(ctx, key, done);
        }
        #[cfg(target_arch = "wasm32")]
        {
            // One or two per frame keeps scrolling smooth.
            for _ in 0..2 {
                let Some((key, job)) = self.queue.pop_front() else { break };
                let done = run(&job);
                self.store(ctx, key, done);
            }
            if !self.queue.is_empty() {
                ctx.request_repaint();
            }
        }
    }

    fn store(&mut self, ctx: &egui::Context, key: String, done: Option<Done>) {
        if let Some(slot) = place(&key).and_then(|p| self.live.get_mut(p)) {
            if let Some(done) = done {
                slot.1 = Some(ctx.load_texture(key, done.image, TextureOptions::LINEAR));
            }
            return;
        }
        if let (Some(slot), Some(done)) = (self.ready.get_mut(&key), done) {
            *slot = Some(ctx.load_texture(key, done.image, TextureOptions::LINEAR));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod worker {
    use super::{egui, run, Done, Job};
    use std::sync::mpsc::{channel, Receiver, Sender};

    type Reply = (String, Option<Done>);

    pub struct Worker {
        jobs: Sender<(String, Job)>,
        replies: Receiver<Reply>,
    }

    impl Worker {
        /// `latest_only`: skip requests that were overtaken by a newer one.
        pub fn new(ctx: egui::Context, latest_only: bool) -> Worker {
            let (jobs, inbox) = channel::<(String, Job)>();
            let (outbox, replies) = channel::<Reply>();
            std::thread::Builder::new()
                .name("render".into())
                // Deeply nested designs recurse in the SVG parser.
                .stack_size(16 << 20)
                .spawn(move || {
                    let mut waiting: Vec<(String, Job)> = vec![];
                    loop {
                        if waiting.is_empty() {
                            let Ok(next) = inbox.recv() else { return };
                            waiting.push(next);
                        }
                        // What was asked for last is what is on screen now, so it goes first.
                        let newer: Vec<_> = inbox.try_iter().collect();
                        if latest_only && !newer.is_empty() {
                            waiting.clear();
                        }
                        for (key, _) in &newer {
                            if let Some(p) = super::place(key) {
                                waiting.retain(|(k, _)| super::place(k) != Some(p));
                            }
                        }
                        waiting.extend(newer.into_iter().rev());
                        if latest_only {
                            waiting.truncate(1);
                        }
                        let Some((key, job)) = waiting.pop() else { continue };
                        // A bug in drawing one design must not kill the canvas for good.
                        let done = std::panic::catch_unwind(|| run(&job)).unwrap_or(None);
                        if outbox.send((key, done)).is_err() {
                            return;
                        }
                        ctx.request_repaint();
                    }
                })
                .expect("can start a thread");
            Worker { jobs, replies }
        }

        pub fn send(&self, key: String, job: Job) {
            let _ = self.jobs.send((key, job));
        }

        pub fn receive(&self) -> Option<Reply> {
            self.replies.try_recv().ok()
        }
    }
}
