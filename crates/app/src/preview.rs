//! Renders documents to textures without blocking the interface.
//!
//! Worker threads do the drawing, web workers in the browser, and only what is still wanted
//! matters.

use crate::vision::Sight;
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::{HashMap, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::sync::Arc;
use tabard_core::{Document, RenderOptions, RenderOutput};
use tabard_raster::Painter;

/// A finished picture plus where everything in it is.
pub struct Picture {
    pub texture: TextureHandle,
    /// The pixels, for the eyedropper.
    pub image: Arc<ColorImage>,
    pub output: RenderOutput,
}

#[cfg_attr(target_arch = "wasm32", derive(serde::Serialize, serde::Deserialize))]
struct Job {
    doc: Document,
    opts: RenderOptions,
    long_side: u32,
    sight: Sight,
}

struct Done {
    image: ColorImage,
    output: RenderOutput,
}

fn run(painter: &mut Painter, job: &Job) -> Option<Done> {
    let pixels = job.sight.pixels(job.long_side);
    let (img, output) = painter
        .draw(&job.doc, &job.opts, pixels, None)
        .map_err(|e| log::error!("cannot draw {:?}: {e}", job.doc.name))
        .ok()?;
    let img = job.sight.see(img);
    let image = ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.rgba);
    Some(Done { image, output })
}

/// Identifies what a picture shows. Imported artwork never changes under its key, so its size
/// stands in for its outlines, which can be megabytes.
fn identity(doc: &Document, opts: &RenderOptions, long_side: u32, sight: Sight) -> u64 {
    struct Sink(DefaultHasher);
    impl io::Write for Sink {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.write(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut h = Sink(DefaultHasher::new());
    let parts = (&doc.shape, &doc.coat, &doc.achievement, &doc.style, &doc.palette, &doc.background);
    let _ = serde_json::to_writer(&mut h, &parts);
    for (key, art) in &doc.assets {
        (key, art.body.len()).hash(&mut h.0);
        let _ = serde_json::to_writer(&mut h, &(art.bbox, art.tintable, &art.tints));
    }
    (opts.draft, opts.externals, opts.background, opts.only, &opts.lift, long_side, sight).hash(&mut h.0);
    h.0.finish()
}

/// Number that changes whenever the document does, for [`Thumbs::live`].
pub fn fingerprint(doc: &Document) -> u64 {
    identity(doc, &RenderOptions::default(), 0, Sight::Plain)
}

fn picture_id(place: &str, doc: &Document, long_side: u32, opts: &RenderOptions) -> String {
    format!("{place}#{:x}", identity(doc, opts, long_side, Sight::Plain))
}

/// Pictures the canvas can return to at once, such as the design before a style was tried on.
const RECENT: usize = 6;

/// The main canvas picture.
pub struct Preview {
    pub picture: Option<Picture>,
    /// Whose eyes the canvas shows the design through.
    pub sight: Sight,
    /// What `picture` shows; 0 for quick ones.
    shown: u64,
    recent: VecDeque<(u64, Picture)>,
    asked: Option<(Document, RenderOptions, u32, Sight)>,
    asked_id: u64,
    worker: worker::Worker,
}

impl Preview {
    pub fn new(ctx: &egui::Context) -> Preview {
        Preview {
            picture: None,
            sight: Sight::default(),
            shown: 0,
            recent: VecDeque::new(),
            asked: None,
            asked_id: 0,
            worker: worker::Worker::new(ctx.clone()),
        }
    }

    /// Asks for a picture of `doc` if the last request was for something else, and picks up
    /// finished ones.
    pub fn update(&mut self, ctx: &egui::Context, doc: &Document, opts: &RenderOptions, long_side: u32) {
        let same = self.asked.as_ref().is_some_and(|(d, o, s, e)| d == doc && o == opts && *s == long_side && *e == self.sight);
        if !same {
            // A smaller picture that is there sooner. Edits do with a draft, but styles look nothing
            // like themselves in one.
            let before = self.asked.as_ref().map(|(d, ..)| d);
            let quick = (before != Some(doc) && !opts.draft).then(|| Job {
                doc: doc.clone(),
                opts: RenderOptions { draft: before.is_some_and(|d| d.style.kind == doc.style.kind), ..opts.clone() },
                long_side: (long_side / 2).max(512),
                sight: self.sight,
            });
            self.asked = Some((doc.clone(), opts.clone(), long_side, self.sight));
            self.asked_id = identity(doc, opts, long_side, self.sight);
            if self.recall() {
                return;
            }
            let job = Job { doc: doc.clone(), opts: opts.clone(), long_side, sight: self.sight };
            self.worker.send(self.asked_id, job, quick);
        }
        while let Some(reply) = self.worker.receive() {
            // Late answers still show progress during a drag, but not a style that was left again.
            let current = self.asked.as_ref().is_some_and(|(d, ..)| d.style.kind == reply.style);
            if let Some(done) = reply.done.filter(|_| current && self.shown != self.asked_id) {
                self.show(ctx, reply.id, done);
            }
        }
    }

    /// Empties the canvas for another design: nothing in the last picture belongs to it.
    pub fn clear(&mut self) {
        while self.worker.receive().is_some() {}
        (self.picture, self.shown, self.asked) = (None, 0, None);
    }

    /// True while the picture lags behind the last request.
    #[cfg(test)]
    fn is_pending(&self) -> bool {
        self.shown != self.asked_id
    }

    fn recall(&mut self) -> bool {
        let Some(i) = self.recent.iter().position(|r| r.0 == self.asked_id) else { return self.shown == self.asked_id };
        let (id, picture) = self.recent.remove(i).expect("just found");
        self.replace(id, picture);
        true
    }

    fn show(&mut self, ctx: &egui::Context, id: u64, done: Done) {
        let image = Arc::new(done.image);
        let texture = ctx.load_texture("canvas", image.clone(), TextureOptions::LINEAR);
        self.replace(id, Picture { texture, image, output: done.output });
    }

    fn replace(&mut self, id: u64, picture: Picture) {
        let old = std::mem::replace(&mut self.shown, id);
        if let Some(p) = self.picture.replace(picture).filter(|_| old != 0 && old != id) {
            self.recent.push_back((old, p));
            if self.recent.len() > RECENT {
                self.recent.pop_front();
            }
        }
    }
}

/// Which part of the design a picture shows, and the boxes of the achievement's pieces in it.
#[derive(Clone)]
pub struct Laid {
    pub view: tabard_core::kurbo::Rect,
    pub pieces: Vec<tabard_core::externals::PieceBox>,
}

struct Slot {
    texture: Option<TextureHandle>,
    laid: Option<Laid>,
    done: bool,
    /// Frame in which it was last asked for.
    seen: u64,
}

impl Slot {
    fn bytes(&self) -> usize {
        self.texture.as_ref().map_or(0, |t| t.byte_size())
    }
}

/// Thumbnails for pickers, drawn when first seen and again when what they show has changed.
pub struct Thumbs {
    /// By key and fingerprint of the document.
    ready: HashMap<String, Slot>,
    /// Which picture finished last under each key: shown until a newer one is there.
    latest: HashMap<String, String>,
    /// For [`Thumbs::live`]: the version last asked for in each place and its picture.
    live: HashMap<String, (u64, String)>,
    frame: u64,
    /// Something is being dragged: leave the processor to the canvas.
    busy: bool,
    pool: worker::Pool,
}

/// Memory that thumbnails may take, in bytes: several hundred of the usual size.
const MAX_THUMBS: usize = 100 << 20;

impl Thumbs {
    pub fn new(ctx: &egui::Context) -> Thumbs {
        Thumbs {
            ready: HashMap::new(),
            latest: HashMap::new(),
            live: HashMap::new(),
            frame: 0,
            busy: false,
            pool: worker::Pool::new(ctx.clone()),
        }
    }

    /// The picture of the document that `make` builds. When the document changes, the last picture
    /// under the same `key` is returned until the new one is ready; `None` if there is none yet.
    pub fn get(&mut self, key: &str, long_side: u32, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        self.get_with(key, long_side, RenderOptions::default(), make)
    }

    /// Like [`Thumbs::get`], drawn with other options.
    pub fn get_with(&mut self, key: &str, long_side: u32, opts: RenderOptions, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        if self.busy {
            if let Some(t) = self.last(key) {
                return Some(t);
            }
        }
        let mut doc = make();
        let id = picture_id(key, &doc, long_side, &opts);
        let frame = self.frame;
        if let Some(slot) = self.ready.get_mut(&id) {
            slot.seen = frame;
            if slot.texture.is_some() {
                let texture = slot.texture.clone();
                self.latest.insert(key.into(), id);
                return texture;
            }
            return self.last(key);
        }
        self.ready.insert(id.clone(), Slot { texture: None, laid: None, done: false, seen: frame });
        doc.assign_ids();
        let job = Job { doc, opts, long_side, sight: Sight::Plain };
        self.pool.send(id, job, frame);
        self.last(key)
    }

    fn last(&mut self, key: &str) -> Option<TextureHandle> {
        let slot = self.ready.get_mut(self.latest.get(key)?)?;
        slot.seen = self.frame;
        slot.texture.clone()
    }

    /// Like [`Thumbs::get`] for pictures whose maker is costly: `make` is called only when
    /// `version` changes.
    pub fn live(&mut self, place: &str, version: u64, long_side: u32, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        if let Some((_, id)) = self.live.get(place).filter(|l| l.0 == version) {
            if let Some(slot) = self.ready.get_mut(id) {
                slot.seen = self.frame;
                if slot.texture.is_some() {
                    let texture = slot.texture.clone();
                    self.latest.insert(place.into(), id.clone());
                    return texture;
                }
                return self.last(place);
            }
        }
        if self.busy {
            if let Some(t) = self.last(place) {
                return Some(t);
            }
        }
        let doc = make();
        let id = picture_id(place, &doc, long_side, &RenderOptions::default());
        self.live.insert(place.into(), (version, id));
        self.get(place, long_side, || doc)
    }

    /// Layout of the picture last finished under a key.
    pub fn laid(&self, key: &str) -> Option<&Laid> {
        self.ready.get(self.latest.get(key)?)?.laid.as_ref()
    }

    /// Call once per frame.
    pub fn update(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        self.busy = ctx.input(|i| i.pointer.any_down());
        self.forget();
        while let Some((key, done)) = self.pool.receive() {
            self.store(ctx, key, done);
        }
    }

    /// Cancels drawings nobody looks at any more and drops the pictures not used for longest.
    fn forget(&mut self) {
        let (ready, frame) = (&mut self.ready, self.frame);
        self.pool.retain(|id| {
            let wanted = ready.get(id).is_some_and(|s| s.seen + 2 >= frame);
            if !wanted {
                ready.remove(id);
            }
            wanted
        });
        let used: usize = self.ready.values().map(Slot::bytes).sum();
        if used > MAX_THUMBS {
            let mut ages: Vec<(u64, usize)> = self.ready.values().map(|s| (s.seen, s.bytes())).collect();
            ages.sort_unstable();
            let mut excess = used - MAX_THUMBS * 3 / 4;
            let kept = ages.iter().find(|(_, bytes)| {
                let full = excess == 0;
                excess = excess.saturating_sub(*bytes);
                full
            });
            // What is on screen stays, however much that is.
            let limit = kept.map_or(u64::MAX, |a| a.0).min(frame.saturating_sub(2));
            self.ready.retain(|_, s| s.seen >= limit || !s.done);
            let ready = &self.ready;
            self.latest.retain(|_, id| ready.contains_key(id));
            self.live.retain(|_, (_, id)| ready.contains_key(id));
        }
    }

    fn store(&mut self, ctx: &egui::Context, key: String, done: Option<Done>) {
        if let Some(slot) = self.ready.get_mut(&key) {
            slot.done = true;
            slot.laid = done.as_ref().map(|d| Laid { view: d.output.view, pieces: d.output.pieces.clone() });
            slot.texture = done.map(|d| ctx.load_texture(key, d.image, TextureOptions::LINEAR));
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[path = "web/worker.rs"]
mod worker;

#[cfg(not(target_arch = "wasm32"))]
mod worker {
    use super::{egui, run, Done, Job, Painter};
    use std::cmp::Reverse;
    use std::panic::AssertUnwindSafe;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
    use std::time::{Duration, Instant};

    /// Pictures slower than this get a draft first.
    const SLOW: Duration = Duration::from_millis(90);

    /// A bug in drawing one design must not kill the thread for good.
    fn attempt(painter: &mut Painter, job: &Job) -> Option<Done> {
        std::panic::catch_unwind(AssertUnwindSafe(|| run(painter, job))).unwrap_or_else(|_| {
            *painter = Painter::new();
            None
        })
    }

    fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new()
            .name(name.into())
            // Deeply nested designs recurse in the SVG parser.
            .stack_size(16 << 20)
            .spawn(work)
            .expect("can start a thread");
    }

    pub struct Reply {
        /// 0 for a quick one drawn on the way to the real picture.
        pub id: u64,
        pub style: String,
        pub done: Option<Done>,
    }

    struct Request {
        id: u64,
        job: Job,
        /// Drawn first if the real picture is slow.
        quick: Option<Job>,
    }

    /// Draws for the canvas, where only the newest request matters.
    pub struct Worker {
        jobs: Sender<Request>,
        replies: Receiver<Reply>,
    }

    impl Worker {
        pub fn new(ctx: egui::Context) -> Worker {
            let (jobs, inbox) = channel::<Request>();
            let (outbox, replies) = channel::<Reply>();
            spawn("canvas", move || {
                // The first picture may well be slow, and nothing is on the canvas yet.
                let mut cost = Duration::MAX;
                let mut painter = Painter::new();
                let mut waiting = None;
                while let Some(first) = waiting.take().or_else(|| inbox.recv().ok()) {
                    let next = inbox.try_iter().last().unwrap_or(first);
                    let reply = |id, done| {
                        let sent = outbox.send(Reply { id, style: next.job.doc.style.kind.clone(), done });
                        ctx.request_repaint();
                        sent.is_ok()
                    };
                    if let Some(quick) = next.quick.as_ref().filter(|_| cost > SLOW) {
                        if !reply(0, attempt(&mut painter, quick)) {
                            return;
                        }
                        // Still moving? Then the full picture would be out of date already.
                        waiting = inbox.recv_timeout(Duration::from_millis(30)).ok();
                        if waiting.is_some() {
                            continue;
                        }
                    }
                    let start = Instant::now();
                    let done = attempt(&mut painter, &next.job);
                    if !next.job.opts.draft {
                        cost = start.elapsed();
                    }
                    if !reply(next.id, done) {
                        return;
                    }
                }
            });
            Worker { jobs, replies }
        }

        pub fn send(&self, id: u64, job: Job, quick: Option<Job>) {
            let _ = self.jobs.send(Request { id, job, quick });
        }

        pub fn receive(&self) -> Option<Reply> {
            self.replies.try_recv().ok()
        }
    }

    struct Waiting {
        key: String,
        job: Job,
        frame: u64,
    }

    #[derive(Default)]
    struct Queue {
        jobs: Vec<Waiting>,
        closed: bool,
    }

    type Shared = Arc<(Mutex<Queue>, Condvar)>;

    fn lock(m: &Mutex<Queue>) -> MutexGuard<'_, Queue> {
        m.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Several threads drawing thumbnails, leaving one core to the interface.
    pub struct Pool {
        shared: Shared,
        replies: Receiver<(String, Option<Done>)>,
    }

    impl Pool {
        pub fn new(ctx: egui::Context) -> Pool {
            let shared = Shared::default();
            let (outbox, replies) = channel();
            let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
            for _ in 0..(cores - 1).clamp(1, 4) {
                let (shared, outbox, ctx) = (shared.clone(), outbox.clone(), ctx.clone());
                spawn("thumbnails", move || {
                    let mut painter = Painter::new();
                    while let Some(w) = take(&shared) {
                        if outbox.send((w.key, attempt(&mut painter, &w.job))).is_err() {
                            return;
                        }
                        ctx.request_repaint();
                    }
                });
            }
            Pool { shared, replies }
        }

        pub fn send(&self, key: String, job: Job, frame: u64) {
            lock(&self.shared.0).jobs.push(Waiting { key, job, frame });
            self.shared.1.notify_one();
        }

        pub fn retain(&self, mut wanted: impl FnMut(&str) -> bool) {
            lock(&self.shared.0).jobs.retain(|w| wanted(&w.key));
        }

        pub fn receive(&self) -> Option<(String, Option<Done>)> {
            self.replies.try_recv().ok()
        }
    }

    impl Drop for Pool {
        fn drop(&mut self) {
            let mut q = lock(&self.shared.0);
            q.closed = true;
            q.jobs.clear();
            self.shared.1.notify_all();
        }
    }

    /// Waits for the next job: what came into view last goes first, in reading order.
    fn take(shared: &Shared) -> Option<Waiting> {
        let mut q = lock(&shared.0);
        loop {
            if q.closed {
                return None;
            }
            if let Some(i) = (0..q.jobs.len()).min_by_key(|&i| (Reverse(q.jobs[i].frame), i)) {
                return Some(q.jobs.remove(i));
            }
            q = shared.1.wait(q).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use tabard_core::{render, Coat};

    fn plain(ink: &str) -> Document {
        Document::new("t", "square", Coat::plain(ink))
    }

    fn wait(what: &str, mut ready: impl FnMut() -> bool) {
        let start = Instant::now();
        while !ready() {
            assert!(start.elapsed() < Duration::from_secs(20), "{what}");
            std::thread::sleep(Duration::from_millis(3));
        }
    }

    #[test]
    fn pictures_follow_the_document() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        let mut look = |ink: &str| {
            thumbs.update(&ctx);
            thumbs.get("a", 32, || plain(ink)).map(|t| t.id())
        };
        assert!(look("gules").is_none());
        wait("first picture", || look("gules").is_some());
        let red = look("gules");
        // The old picture stays until the new one is there.
        assert_eq!(look("azure"), red);
        wait("second picture", || look("azure") != red);
        assert_eq!(look("gules"), red);
    }

    #[test]
    fn unseen_requests_are_dropped() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        for i in 0..200 {
            thumbs.get(&format!("k{i}"), 400, templates);
        }
        for _ in 0..4 {
            thumbs.update(&ctx);
        }
        assert!(thumbs.ready.len() < 60, "{} left", thumbs.ready.len());
    }

    #[test]
    fn old_pictures_make_room() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        let picture = || Done { image: ColorImage::filled([1024, 1024], egui::Color32::RED), output: render(&plain("or"), &RenderOptions::default()) };
        for i in 0..40u64 {
            thumbs.update(&ctx);
            thumbs.ready.insert(i.to_string(), Slot { texture: None, laid: None, done: false, seen: thumbs.frame });
            thumbs.store(&ctx, i.to_string(), Some(picture()));
        }
        let kept: usize = thumbs.ready.values().map(Slot::bytes).sum();
        assert!(kept <= MAX_THUMBS && kept > MAX_THUMBS / 2, "{kept}");
        assert!(thumbs.ready.contains_key("39") && !thumbs.ready.contains_key("0"));
    }

    fn templates() -> Document {
        (tabard_core::templates::all()[0].build)()
    }

    #[test]
    fn canvas_remembers_recent_pictures() {
        let ctx = egui::Context::default();
        let mut p = Preview::new(&ctx);
        let opts = RenderOptions::default();
        let mut settle = |doc: &Document| {
            wait("canvas picture", || {
                p.update(&ctx, doc, &opts, 64);
                !p.is_pending()
            });
            p.picture.as_ref().unwrap().texture.id()
        };
        let red = settle(&plain("gules"));
        assert_ne!(settle(&plain("azure")), red);
        assert_eq!(settle(&plain("gules")), red);
    }

    /// `cargo test -p tabard-app --release -- --ignored --nocapture time_all_styles`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn time_all_styles() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        let start = Instant::now();
        let mut first = None;
        let make = |id: &str| {
            let mut d = templates();
            d.style.kind = id.into();
            d
        };
        wait("all styles", || {
            thumbs.update(&ctx);
            let n = tabard_core::style::ALL.iter().filter(|i| thumbs.get(i.id, 150, || make(i.id)).is_some()).count();
            if n > 0 {
                first.get_or_insert(start.elapsed());
            }
            n == tabard_core::style::ALL.len()
        });
        println!("first {:?}, all {} styles {:?}", first.unwrap(), tabard_core::style::ALL.len(), start.elapsed());
        for i in tabard_core::style::ALL {
            let t = Instant::now();
            run(&mut Painter::new(), &Job { doc: make(i.id), opts: RenderOptions::default(), long_side: 1280, sight: Sight::Plain });
            println!("{:>6} ms at 1280 px  {}", t.elapsed().as_millis(), i.id);
        }
    }
}
