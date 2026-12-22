//! Renders documents to textures without blocking the interface.
//!
//! On the desktop a worker thread does the drawing and only the newest request matters. The web
//! build has no threads, so it draws in place, using the cheaper draft mode while things move.

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::HashMap;
use tabard_core::{render, Document, RenderOptions, RenderOutput};

/// A finished picture plus where everything in it is.
pub struct Picture {
    pub texture: TextureHandle,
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
        match &mut self.picture {
            Some(p) => {
                p.texture.set(done.image, TextureOptions::LINEAR);
                p.output = done.output;
            }
            None => {
                let texture = ctx.load_texture("canvas", done.image, TextureOptions::LINEAR);
                self.picture = Some(Picture { texture, output: done.output });
            }
        }
    }
}

/// Thumbnails for pickers, drawn when first seen.
pub struct Thumbs {
    ready: HashMap<String, Option<TextureHandle>>,
    /// Where things are in the pictures of single pieces.
    laid: HashMap<String, Laid>,
    /// Keys in order of creation, for dropping the oldest.
    order: std::collections::VecDeque<String>,
    #[cfg(not(target_arch = "wasm32"))]
    worker: worker::Worker,
    #[cfg(target_arch = "wasm32")]
    queue: std::collections::VecDeque<(String, Job)>,
}

/// Which part of the design a picture shows, and the boxes of the achievement's pieces in it.
#[derive(Clone)]
pub struct Laid {
    pub view: tabard_core::kurbo::Rect,
    pub pieces: Vec<tabard_core::externals::PieceBox>,
}

const MAX_THUMBS: usize = 1500;

impl Thumbs {
    pub fn new(ctx: &egui::Context) -> Thumbs {
        let _ = ctx;
        Thumbs {
            ready: HashMap::new(),
            laid: HashMap::new(),
            order: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            worker: worker::Worker::new(ctx.clone(), false),
            #[cfg(target_arch = "wasm32")]
            queue: Default::default(),
        }
    }

    /// The thumbnail stored under `key`; `make` builds the document to draw the first time.
    /// `None` until it is ready.
    pub fn get(&mut self, key: &str, long_side: u32, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        self.get_with(key, long_side, RenderOptions::default(), make)
    }

    /// Like [`Thumbs::get`], drawn with other options.
    pub fn get_with(&mut self, key: &str, long_side: u32, opts: RenderOptions, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        if let Some(t) = self.ready.get(key) {
            return t.clone();
        }
        self.ready.insert(key.into(), None);
        self.order.push_back(key.into());
        if self.order.len() > MAX_THUMBS {
            if let Some(old) = self.order.pop_front() {
                self.ready.remove(&old);
                self.laid.remove(&old);
            }
        }
        let mut doc = make();
        doc.assign_ids();
        let job = Job { doc, opts, long_side };
        #[cfg(not(target_arch = "wasm32"))]
        self.worker.send(key.into(), job);
        #[cfg(target_arch = "wasm32")]
        self.queue.push_back((key.into(), job));
        None
    }

    /// Layout of a finished picture.
    pub fn laid(&self, key: &str) -> Option<&Laid> {
        self.laid.get(key)
    }

    /// Call once per frame.
    pub fn update(&mut self, ctx: &egui::Context) {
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
        if let (Some(slot), Some(done)) = (self.ready.get_mut(&key), done) {
            *slot = Some(ctx.load_texture(key.clone(), done.image, TextureOptions::LINEAR));
            self.laid.insert(key, Laid { view: done.output.view, pieces: done.output.pieces });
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
                    while let Ok(mut next) = inbox.recv() {
                        if latest_only {
                            while let Ok(newer) = inbox.try_recv() {
                                next = newer;
                            }
                        }
                        let (key, job) = next;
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
