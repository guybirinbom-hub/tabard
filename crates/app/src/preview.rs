//! Renders documents to textures without blocking the interface.
//!
//! Worker threads do the drawing, web workers in the browser, and only what is still wanted
//! matters. [`Preview`] draws for the canvas, [`Thumbs`] for everything else.

mod cut;
mod easel;
mod glass;
#[cfg_attr(target_arch = "wasm32", path = "web/lane.rs")]
mod lane;
mod pace;
mod stack;

pub use easel::{Ask, Preview};
pub use glass::Glass;
pub use stack::Hold;

use crate::fingerprint::fingerprint;
use crate::vision::Sight;
use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;
use tabard_core::{Document, RenderOptions, RenderOutput};
use tabard_raster::Painter;

/// A finished picture plus where everything in it is.
pub struct Picture {
    pub texture: TextureHandle,
    /// The pixels, for the eyedropper.
    pub image: Arc<ColorImage>,
    pub output: RenderOutput,
    /// The rows that the picture shows, in shares of the page's height, if these are not all.
    pub part: Option<Range<f32>>,
    /// What it shows; `None` for one drawn in a hurry.
    id: Option<u64>,
}

impl Picture {
    /// The pixel at a place given in shares of the page.
    pub fn color_at(&self, x: f32, y: f32) -> Option<Color32> {
        let part = self.part.clone().unwrap_or(0.0..1.0);
        let y = (y - part.start) / (part.end - part.start);
        let [w, h] = self.image.resolution();
        let inside = (0.0..1.0).contains(&x) && (0.0..1.0).contains(&y);
        inside.then(|| self.image.pixels()[(y * h as f32) as usize * w + (x * w as f32) as usize])
    }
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

/// A picture for the canvas.
struct Order {
    job: Arc<Job>,
    /// Only these rows of it.
    rows: Option<Range<u32>>,
}

fn run(painter: &mut Painter, job: &Job, rows: Option<Range<u32>>) -> Option<Done> {
    let (img, output) = painter
        .draw(&job.doc, &job.opts, job.long_side, rows)
        .map_err(|e| log::error!("cannot draw {:?}: {e}", job.doc.name))
        .ok()?;
    let img = job.sight.see(img);
    let mut image = ColorImage::filled([img.width as usize, img.height as usize], Color32::TRANSPARENT);
    if image.as_raw().len() != img.rgba.len() {
        return None;
    }
    image.as_raw_mut().copy_from_slice(&img.rgba);
    premultiply(image.as_raw_mut());
    Some(Done { image, output })
}

/// Straight colours to those that the graphics card mixes.
fn premultiply(rgba: &mut [u8]) {
    for p in rgba.chunks_exact_mut(4) {
        match p[3] {
            255 => {}
            0 => p.fill(0),
            a => p[..3].iter_mut().for_each(|c| *c = ((u32::from(*c) * u32::from(a) + 127) / 255) as u8),
        }
    }
}

/// Milliseconds since some fixed moment, for work that is spread over several frames.
pub fn clock() -> f64 {
    #[cfg(target_arch = "wasm32")]
    return crate::web::page::now();
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() * 1e3
    }
}

/// The same in seconds.
fn seconds() -> f64 {
    clock() / 1000.0
}

/// A bug in drawing one design must not kill the thread for good.
#[cfg(not(target_arch = "wasm32"))]
fn attempt(painter: &mut Painter, job: &Job, rows: Option<Range<u32>>) -> Option<Done> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(painter, job, rows))).unwrap_or_else(|_| {
        *painter = Painter::new();
        None
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .name(name.into())
        // Deeply nested designs recurse in the SVG parser.
        .stack_size(16 << 20)
        .spawn(work)
        .expect("can start a thread");
}

/// Has large pictures given back to the system as soon as they are not needed. The C library of Linux
/// keeps more and more of them otherwise: a gigabyte after half an hour.
#[cfg(not(target_arch = "wasm32"))]
pub fn return_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        extern "C" {
            fn mallopt(what: i32, value: i32) -> i32;
        }
        const MMAP_THRESHOLD: i32 = -3;
        // SAFETY: a plain call.
        unsafe { mallopt(MMAP_THRESHOLD, 512 << 10) };
    }
}

/// Lets all other threads go before the calling one.
#[cfg(not(target_arch = "wasm32"))]
fn step_back() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        const BELOW_NORMAL: i32 = -1;
        // SAFETY: plain calls about the calling thread.
        unsafe { SetThreadPriority(GetCurrentThread(), BELOW_NORMAL) };
    }
    #[cfg(target_os = "linux")]
    {
        extern "C" {
            fn nice(by: i32) -> i32;
        }
        // SAFETY: a plain call. On Linux it changes only the calling thread.
        unsafe { nice(10) };
    }
}

/// Identifies what a picture shows.
fn identity(doc: &Document, opts: &RenderOptions, long_side: u32, sight: Sight) -> u64 {
    let mut h = DefaultHasher::new();
    (fingerprint(doc), opts.draft, opts.externals, opts.background, opts.only, &opts.lift, long_side, sight).hash(&mut h);
    h.finish()
}

fn picture_id(place: &str, doc: &Document, long_side: u32, opts: &RenderOptions) -> String {
    format!("{place}#{:x}", identity(doc, opts, long_side, Sight::Plain))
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

/// Which thumbnails may be drawn now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Share {
    All,
    /// Only where there is nothing to be seen yet.
    Blank,
    /// None: whatever is drawn now is out of date in a moment.
    None,
}

/// Thumbnails for pickers, drawn when first seen and again when what they show has changed.
///
/// Pictures that change have a place, which stays the same, and a version. Nothing that changes
/// belongs in the name of the place: then the old picture stays until the new one is there.
pub struct Thumbs {
    /// By key and fingerprint of the document.
    ready: HashMap<String, Slot>,
    /// Which picture finished last under each key: shown until a newer one is there.
    latest: HashMap<String, String>,
    /// The version and size last asked for in each place, and the picture for them.
    live: HashMap<String, (u64, u32, String)>,
    frame: u64,
    share: Share,
    /// Version of the design in the last frame, and until when it is taken to be still changing.
    design: u64,
    changing: f64,
    /// Since when the canvas has been at work without a break.
    canvas: Option<f64>,
    /// Milliseconds that went into building documents in this frame.
    spent: f64,
    pool: worker::Pool,
}

/// Memory that thumbnails may take, in bytes: several hundred of the usual size.
const MAX_THUMBS: usize = 100 << 20;
/// Seconds that the design has to rest before thumbnails follow it.
const REST: f64 = 0.25;
/// The canvas goes first for this many seconds at most.
const PATIENCE: f64 = 2.0;
/// Milliseconds per frame for building documents. What does not fit waits for the next one.
const BUILDING: f64 = 4.0;

impl Thumbs {
    pub fn new(ctx: &egui::Context) -> Thumbs {
        Thumbs {
            ready: HashMap::new(),
            latest: HashMap::new(),
            live: HashMap::new(),
            frame: 0,
            share: Share::All,
            design: 0,
            changing: 0.0,
            canvas: None,
            spent: 0.0,
            pool: worker::Pool::new(ctx.clone()),
        }
    }

    /// A picture that never changes: `key` says all about it. See [`Thumbs::live`] for the others.
    pub fn get(&mut self, key: &str, long_side: u32, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        self.live(key, 0, long_side, make)
    }

    /// The version of the design on the canvas in this frame, for [`Thumbs::live`].
    pub fn design(&self) -> u64 {
        self.design
    }

    fn ask(&mut self, key: &str, id: String, long_side: u32, opts: RenderOptions, mut doc: Document) -> Option<TextureHandle> {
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
        let last = self.last(key);
        self.ready.insert(id.clone(), Slot { texture: None, laid: None, done: false, seen: frame });
        doc.assign_ids();
        let mut h = DefaultHasher::new();
        key.hash(&mut h);
        let job = Job { doc, opts, long_side, sight: Sight::Plain };
        self.pool.send(Waiting { key: id, place: h.finish(), blank: last.is_none(), job, frame });
        last
    }

    fn last(&mut self, key: &str) -> Option<TextureHandle> {
        let slot = self.ready.get_mut(self.latest.get(key)?)?;
        slot.seen = self.frame;
        slot.texture.clone()
    }

    /// It changed just now and may go on doing so: a drag, or a word being typed. What takes long
    /// to work out can wait for the end of it.
    pub fn is_design_changing(&self) -> bool {
        self.share == Share::None
    }

    /// The picture of the document that `make` builds. That is called again when `version` changes;
    /// until the new picture is ready the last one in the same `place` is returned, `None` if there
    /// is none yet.
    pub fn live(&mut self, place: &str, version: u64, long_side: u32, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        self.live_with(place, version, long_side, RenderOptions::default(), make)
    }

    /// Like [`Thumbs::live`], drawn with other options.
    pub fn live_with(&mut self, place: &str, version: u64, long_side: u32, opts: RenderOptions, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
        if let Some((_, _, id)) = self.live.get(place).filter(|l| (l.0, l.1) == (version, long_side)) {
            if let Some(slot) = self.ready.get_mut(id) {
                slot.seen = self.frame;
                if slot.texture.is_some() {
                    let texture = slot.texture.clone();
                    if self.latest.get(place) != Some(id) {
                        self.latest.insert(place.into(), id.clone());
                    }
                    return texture;
                }
                return self.last(place);
            }
        }
        if self.share == Share::None || self.spent > BUILDING {
            let last = self.last(place);
            if last.is_some() || self.spent > BUILDING {
                return last;
            }
        }
        let start = clock();
        let doc = make();
        let id = picture_id(place, &doc, long_side, &opts);
        self.spent += clock() - start;
        self.live.insert(place.into(), (version, long_side, id.clone()));
        self.ask(place, id, long_side, opts, doc)
    }

    /// Layout of the picture last finished under a key.
    pub fn laid(&self, key: &str) -> Option<&Laid> {
        self.ready.get(self.latest.get(key)?)?.laid.as_ref()
    }

    /// Call once per frame. `design` is a number that changes with the design on the canvas;
    /// `canvas_busy` says that the canvas is waiting for a picture of it.
    pub fn update(&mut self, ctx: &egui::Context, design: u64, canvas_busy: bool) {
        self.frame += 1;
        if std::mem::take(&mut self.spent) > BUILDING {
            // Some had to wait.
            ctx.request_repaint();
        }
        let (now, held) = ctx.input(|i| (i.time, i.pointer.any_down()));
        let changed = std::mem::replace(&mut self.design, design) != design && self.frame > 1;
        // A pause in the middle of a drag is not the end of it.
        if changed || (held && self.changing > now) {
            self.changing = now + REST;
        }
        self.canvas = if canvas_busy { self.canvas.or(Some(now)) } else { None };
        self.share = if self.changing > now {
            ctx.request_repaint_after_secs((self.changing - now) as f32 + 0.01);
            Share::None
        } else if self.canvas.is_some_and(|since| now < since + PATIENCE) {
            Share::Blank
        } else {
            Share::All
        };
        self.pool.allow(self.share);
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
            self.live.retain(|_, (.., id)| ready.contains_key(id));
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

/// A thumbnail to be drawn.
pub struct Waiting {
    /// Name of the picture.
    key: String,
    /// Stands for the place where it is shown.
    place: u64,
    /// There is no older picture to show meanwhile.
    blank: bool,
    job: Job,
    /// When it was first asked for.
    frame: u64,
}

/// The job to do next: what came into view last goes first, in reading order. Of `hand.1` workers,
/// number `hand.0` prefers the places it has drawn for before, since it remembers how.
fn first(jobs: &[Waiting], share: Share, hand: (usize, usize)) -> Option<usize> {
    let may = |w: &Waiting| share == Share::All || (share == Share::Blank && w.blank);
    let strange = |w: &Waiting| w.place % hand.1 as u64 != hand.0 as u64;
    (0..jobs.len()).filter(|&i| may(&jobs[i])).min_by_key(|&i| (Reverse(jobs[i].frame), strange(&jobs[i]), i))
}

#[cfg(target_arch = "wasm32")]
#[path = "web/worker.rs"]
mod worker;

#[cfg(not(target_arch = "wasm32"))]
mod worker {
    use super::{attempt, egui, first, spawn, step_back, Done, Painter, Share, Waiting};
    use std::sync::mpsc::{channel, Receiver};
    use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

    struct Queue {
        jobs: Vec<Waiting>,
        share: Share,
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
            let shared: Shared = Arc::new((Mutex::new(Queue { jobs: vec![], share: Share::All, closed: false }), Condvar::new()));
            let (outbox, replies) = channel();
            let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
            let hands = (cores - 1).clamp(1, 4);
            for hand in 0..hands {
                let (shared, outbox, ctx) = (shared.clone(), outbox.clone(), ctx.clone());
                spawn("thumbnails", move || {
                    step_back();
                    let mut painter = Painter::new();
                    while let Some(w) = take(&shared, (hand, hands)) {
                        if outbox.send((w.key, attempt(&mut painter, &w.job, None))).is_err() {
                            return;
                        }
                        ctx.request_repaint();
                    }
                });
            }
            Pool { shared, replies }
        }

        pub fn send(&self, w: Waiting) {
            lock(&self.shared.0).jobs.push(w);
            self.shared.1.notify_one();
        }

        pub fn allow(&self, share: Share) {
            let mut q = lock(&self.shared.0);
            if q.share != share {
                q.share = share;
                self.shared.1.notify_all();
            }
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

    /// Waits for the next job.
    fn take(shared: &Shared, hand: (usize, usize)) -> Option<Waiting> {
        let mut q = lock(&shared.0);
        loop {
            if q.closed {
                return None;
            }
            if let Some(i) = first(&q.jobs, q.share, hand) {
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
            thumbs.update(&ctx, 0, false);
            thumbs.live("a", fingerprint(&plain(ink)), 32, || plain(ink)).map(|t| t.id())
        };
        assert!(look("gules").is_none());
        wait("first picture", || look("gules").is_some());
        let red = look("gules");
        // The old picture stays until the new one is there.
        assert_eq!(look("azure"), red);
        wait("second picture", || look("azure") != red);
        assert_eq!(look("gules"), red);
    }

    /// What may be drawn after a frame at `time`, in which the pointer is `down` or not.
    fn share_at(ctx: &egui::Context, thumbs: &mut Thumbs, time: f64, down: bool, design: u64, canvas_busy: bool) -> Share {
        let press = egui::Event::PointerButton { pos: egui::Pos2::ZERO, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
        let input = egui::RawInput { time: Some(time), events: vec![egui::Event::PointerMoved(egui::Pos2::ZERO), press], ..Default::default() };
        ctx.run_ui(input, |ui| thumbs.update(ui.ctx(), design, canvas_busy)).drop_without_applying_deltas();
        thumbs.share
    }

    #[test]
    fn thumbnails_stand_back() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        let mut at = |time, down, design, busy| share_at(&ctx, &mut thumbs, time, down, design, busy);
        assert_eq!(at(0.0, false, 1, false), Share::All);
        // Holding something, such as a scroll bar, is no reason to wait.
        assert_eq!(at(1.0, true, 1, false), Share::All);
        // Changing the design is, for as long as the pointer is down.
        assert_eq!(at(1.1, true, 2, false), Share::None);
        for i in 0..20 {
            assert_eq!(at(1.2 + 0.2 * f64::from(i), true, 2, false), Share::None);
        }
        assert_eq!(at(5.1, false, 2, false), Share::None);
        assert_eq!(at(5.1 + REST + 0.1, false, 2, false), Share::All);
        // What nobody has seen yet need not wait for the canvas, and nothing waits for ever.
        assert_eq!(at(6.0, false, 2, true), Share::Blank);
        assert_eq!(at(6.1 + PATIENCE, false, 2, true), Share::All);
    }

    #[test]
    fn old_pictures_stay_while_the_design_changes() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        let made = std::cell::Cell::new(0);
        let look = |thumbs: &mut Thumbs, version: u64| {
            let make = || {
                made.set(made.get() + 1);
                plain(if version == 1 { "gules" } else { "azure" })
            };
            thumbs.live("a", version, 32, make).map(|t| t.id())
        };
        let mut time = 0.0;
        wait("first picture", || {
            time += 0.01;
            share_at(&ctx, &mut thumbs, time, false, 1, false);
            look(&mut thumbs, 1).is_some()
        });
        let first = look(&mut thumbs, 1);
        assert_eq!(made.get(), 1);
        for version in 2..40 {
            time += 0.02;
            share_at(&ctx, &mut thumbs, time, true, version, false);
            assert_eq!(look(&mut thumbs, version), first);
        }
        assert_eq!(made.get(), 1, "a document was built for nothing");
        wait("picture after the drag", || {
            time += 0.1;
            share_at(&ctx, &mut thumbs, time, false, 39, false);
            look(&mut thumbs, 39) != first
        });
        assert!(look(&mut thumbs, 39).is_some());
    }

    #[test]
    fn workers_keep_to_their_places() {
        let job = |place, blank, frame| Waiting {
            key: String::new(),
            place,
            blank,
            job: Job { doc: Document::default(), opts: RenderOptions::default(), long_side: 1, sight: Sight::Plain },
            frame,
        };
        let jobs = [job(0, false, 1), job(1, false, 1), job(3, true, 1)];
        assert_eq!(first(&jobs, Share::All, (0, 2)), Some(0));
        assert_eq!(first(&jobs, Share::All, (1, 2)), Some(1));
        // Nobody is idle for lack of a place of their own.
        assert_eq!(first(&jobs[..1], Share::All, (1, 2)), Some(0));
        assert_eq!(first(&jobs, Share::Blank, (0, 2)), Some(2));
        assert_eq!(first(&jobs, Share::None, (0, 2)), None);
        let jobs = [job(1, false, 1), job(0, false, 2)];
        assert_eq!(first(&jobs, Share::All, (1, 2)), Some(1), "what came into view last goes first");
    }

    #[test]
    fn unseen_requests_are_dropped() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        for i in 0..200 {
            thumbs.get(&format!("k{i}"), 400, templates);
        }
        for _ in 0..4 {
            thumbs.update(&ctx, 0, false);
        }
        assert!(thumbs.ready.len() < 60, "{} left", thumbs.ready.len());
    }

    #[test]
    fn old_pictures_make_room() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbs::new(&ctx);
        let picture = || Done { image: ColorImage::filled([1024, 1024], egui::Color32::RED), output: render(&plain("or"), &RenderOptions::default()) };
        for i in 0..40u64 {
            thumbs.update(&ctx, 0, false);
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
            thumbs.update(&ctx, 0, false);
            let n = tabard_core::style::ALL.iter().filter(|i| thumbs.get(i.id, 150, || make(i.id)).is_some()).count();
            if n > 0 {
                first.get_or_insert(start.elapsed());
            }
            n == tabard_core::style::ALL.len()
        });
        println!("first {:?}, all {} styles {:?}", first.unwrap(), tabard_core::style::ALL.len(), start.elapsed());
        for i in tabard_core::style::ALL {
            let t = Instant::now();
            run(&mut Painter::new(), &Job { doc: make(i.id), opts: RenderOptions::default(), long_side: 1280, sight: Sight::Plain }, None);
            println!("{:>6} ms at 1280 px  {}", t.elapsed().as_millis(), i.id);
        }
    }
}
