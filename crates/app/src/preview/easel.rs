//! The picture on the canvas: which one to draw next, and which one to show.
//!
//! Two lanes draw at the same time. The quick one answers every change at once, with a picture as
//! large as time allows; the sharp one draws what stays on the screen when things rest. While
//! layers are moved nothing is drawn at all: see [`Stack`].

use super::glass::Glass;
use super::lane::Lane;
use super::pace::Pace;
use super::stack::{Hold, Piece, Pose, Stack};
use super::{identity, seconds, Done, Job, Order, Picture};
use eframe::egui::{self, Color32, Painter, Pos2, Rect, TextureOptions};
use std::cell::Cell;
use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;
use tabard_core::kurbo::{self, Point};
use tabard_core::render::LayerBox;
use tabard_core::{motion, Document, LayerKind, RenderOptions};

/// Pictures the canvas can return to at once, such as the design before a style was tried on.
const RECENT: usize = 6;

const WEB: bool = cfg!(target_arch = "wasm32");
/// Milliseconds that a picture drawn in a hurry may take.
const HURRY: f64 = if WEB { 70.0 } else { 40.0 };
/// The same for each of the pictures of a stack, which move without being drawn again.
const PIECE: f64 = if WEB { 60.0 } else { 35.0 };
/// Seconds without a change after which a stream of changes is over.
const REST: f64 = 0.08;
/// A change this many seconds after the last one is not part of a stream.
const APART: f64 = 0.25;
/// Seconds for which the size on the screen must stay the same before the design is drawn for it.
const SETTLE: f64 = 0.12;
/// Seconds after which a picture of a style that was left again is better than none.
const STARVED: f64 = 0.3;
/// Largest pictures of the whole page, and of lifted layers, in pixels of the longer side.
const MAX_WHOLE: u32 = 3072;
const MAX_PIECE: u32 = 2400;
const MAX_LONG: u32 = if WEB { 6144 } else { 8192 };

/// What the canvas asks for in a frame.
#[derive(Clone)]
pub struct Ask<'a> {
    pub doc: &'a Document,
    pub opts: &'a RenderOptions,
    /// Pixels on the screen along the longer side of the page.
    pub long_side: u32,
    /// The part of the page's height that is on the screen, in shares.
    pub seen: Range<f32>,
    /// Layers that may be moved next.
    pub hold: Option<Hold>,
    /// The pointer has taken hold of them.
    pub pressed: bool,
    /// They are being moved.
    pub dragging: bool,
}

/// How large a picture is, and which rows of the page it shows.
#[derive(Clone, PartialEq, Debug)]
struct Size {
    long: u32,
    /// None: all.
    rows: Option<Range<u32>>,
}

impl Size {
    fn whole(long: u32) -> Size {
        Size { long, rows: None }
    }
}

struct Wish {
    doc: Arc<Document>,
    opts: RenderOptions,
    size: Size,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    Picture,
    /// All of the page, to lie under a picture of some rows.
    Base,
    /// Of the stack with this number.
    Piece(u64, Piece),
}

/// A picture that is being drawn.
struct Task {
    ticket: u64,
    what: What,
    version: u64,
    size: Size,
    doc: Arc<Document>,
}

/// The main canvas picture.
pub struct Preview {
    pub picture: Option<Picture>,
    wish: Option<Wish>,
    /// Counts the changes of what is wished for, apart from its size.
    version: u64,
    /// When it last changed, when before that, and when the size did.
    changed: f64,
    before: f64,
    resized: f64,
    /// Version and size of `picture`.
    shown: (u64, Option<Size>),
    shown_at: f64,
    /// Nothing drawn before this version is to be shown any more.
    since: u64,
    /// The whole page, to lie under a picture of some rows. Nothing if it could not be drawn.
    base: Option<(u64, Option<Picture>)>,
    recent: VecDeque<(u64, Picture)>,
    quick: Lane,
    sharp: Lane,
    on_quick: Option<Task>,
    on_sharp: Option<Task>,
    tickets: u64,
    pictures: Pace,
    pieces: Pace,
    hold: Option<Hold>,
    held_since: f64,
    pressed: bool,
    dragging: bool,
    stack: Option<Stack>,
    /// Takes the place of `stack` when it is ready.
    next: Option<Stack>,
    /// The one before, since the pointer goes back and forth.
    spare: Option<Stack>,
    /// The version for which no stack can be made.
    unfit: u64,
    /// How the stack shows the design, if it can.
    pose: Option<Pose>,
    /// What `pose` was worked out for: version, stack, and a count of the pieces that came in.
    posed: (u64, u64, u64),
    arrivals: u64,
    /// Boxes of the layers in `picture` while others stand in for them.
    boxes: Option<Vec<LayerBox>>,
    glass: Option<Glass>,
    /// `glass` has been used.
    is_warm: Cell<bool>,
}

impl Preview {
    pub fn new(ctx: &egui::Context) -> Preview {
        Preview {
            picture: None,
            wish: None,
            version: 0,
            changed: f64::MIN,
            before: f64::MIN,
            resized: f64::MIN,
            shown: (0, None),
            shown_at: f64::MIN,
            since: 0,
            base: None,
            recent: VecDeque::new(),
            quick: Lane::new(ctx.clone(), false),
            sharp: Lane::new(ctx.clone(), true),
            on_quick: None,
            on_sharp: None,
            tickets: 0,
            pictures: Pace::default(),
            pieces: Pace::default(),
            hold: None,
            held_since: f64::MIN,
            pressed: false,
            dragging: false,
            stack: None,
            next: None,
            spare: None,
            unfit: 0,
            pose: None,
            posed: (0, 0, 0),
            arrivals: 0,
            boxes: None,
            glass: None,
            is_warm: Cell::new(false),
        }
    }

    /// With the light on moving layers.
    pub fn with_glass(self, glass: Option<Glass>) -> Preview {
        Preview { glass, ..self }
    }

    /// Another one for the same window.
    pub fn sibling(&self, ctx: &egui::Context) -> Preview {
        Preview::new(ctx).with_glass(self.glass.clone())
    }

    /// Asks for what is missing to show the design, and picks up what has been drawn. Call once per
    /// frame.
    pub fn follow(&mut self, ctx: &egui::Context, ask: Ask) {
        let now = seconds();
        self.note(&ask, now, ctx.input(|i| i.max_texture_side) as u32);
        while let Some(a) = self.quick.receive() {
            if let Some(t) = self.on_quick.take_if(|t| t.ticket == a.ticket) {
                self.arrive(ctx, t, a.done, a.ms, now);
            }
        }
        while let Some(a) = self.sharp.receive() {
            if let Some(t) = self.on_sharp.take_if(|t| t.ticket == a.ticket) {
                self.arrive(ctx, t, a.done, a.ms, now);
            }
        }
        self.restack(now);
        if !self.quick.is_busy() || (self.quick.is_slow() && self.on_quick.as_ref().is_some_and(|t| t.version != self.version)) {
            if let Some((what, size)) = self.next_quick(now) {
                self.on_quick = Some(self.begin(what, size, false));
            }
        }
        let outdated = |t: &Option<Task>| t.as_ref().is_some_and(|t| t.version != self.version);
        if !self.sharp.is_busy() || (self.sharp.is_slow() && outdated(&self.on_sharp)) {
            if let Some((what, size)) = self.next_sharp(now) {
                self.on_sharp = Some(self.begin(what, size, true));
            }
        }
        if let Some(wait) = self.pause(now) {
            ctx.request_repaint_after_secs(wait as f32);
        }
        self.swap_boxes();
    }

    /// Takes down what is wished for now.
    fn note(&mut self, ask: &Ask, now: f64, most: u32) {
        let alike = |w: &Wish| *ask.opts == w.opts && motion::alike(&w.doc, ask.doc, &[], &[]);
        let same = self.wish.as_ref().is_some_and(alike);
        let size = self.size_for(ask, most);
        if ask.hold != self.hold {
            self.hold = ask.hold.clone();
            self.held_since = now;
        }
        if self.dragging && !ask.dragging {
            // Nothing more will come.
            self.before = f64::MIN;
        }
        (self.dragging, self.pressed) = (ask.dragging, ask.pressed || ask.dragging);
        if !same {
            self.version += 1;
            self.before = self.changed;
            self.changed = now;
            self.wish = Some(Wish { doc: Arc::new(ask.doc.clone()), opts: ask.opts.clone(), size });
            self.posed.0 = 0;
            self.recall();
        } else if let Some(w) = self.wish.as_mut().filter(|w| w.size != size) {
            w.size = size;
            self.resized = now;
            self.recall();
        }
    }

    /// The pixels that are worth drawing: those on the screen, and some around them to move the
    /// view a little.
    fn size_for(&self, ask: &Ask, most: u32) -> Size {
        let long = ask.long_side.clamp(32, MAX_LONG.min(most.max(1024)));
        let view = self.picture.as_ref().map(|p| p.output.view);
        let high = view.map_or(long, |v| (f64::from(long) * v.height() / v.width().max(v.height())).round() as u32).max(1);
        let row = |share: f32| (f64::from(share.clamp(0.0, 1.0)) * f64::from(high)) as u32;
        let (from, to) = (row(ask.seen.start), row(ask.seen.end));
        if to.saturating_sub(from) * 5 > high * 3 || long <= 1024 || to <= from {
            return Size::whole(long.min(MAX_WHOLE.min(most.max(1024))));
        }
        if let Some(Size { long: l, rows: Some(r) }) = self.wish.as_ref().map(|w| &w.size) {
            if *l == long && r.start <= from && r.end >= to {
                return Size { long, rows: Some(r.clone()) };
            }
        }
        let spare = (to - from) / 4;
        Size { long, rows: Some(from.saturating_sub(spare)..(to + spare).min(high)) }
    }

    fn arrive(&mut self, ctx: &egui::Context, task: Task, done: Option<Done>, ms: f64, now: f64) {
        let area = self.area(&task.size);
        if matches!(task.what, What::Piece(..)) { self.pieces.learn(area, ms) } else { self.pictures.learn(area, ms) }
        log::debug!("{:?} {}x{:?} v{} in {ms:.0} ms", task.what, task.size.long, task.size.rows, task.version);
        if task.version <= self.since {
            return;
        }
        match task.what {
            What::Picture => {
                let style = |d: &Document| d.style.kind.clone();
                // Late answers still show progress, but not a style that was only passed by.
                let current = self.wish.as_ref().is_some_and(|w| style(&w.doc) == style(&task.doc)) || now - self.shown_at > STARVED;
                let newer = task.version > self.shown.0 || (task.version == self.shown.0 && !self.is_sharp());
                let Some(done) = done else {
                    // What cannot be drawn is not tried again and again.
                    if task.version >= self.shown.0 {
                        self.shown = (task.version, Some(task.size));
                    }
                    return;
                };
                if current && newer {
                    self.show(ctx, task, done, now);
                }
            }
            What::Base => {
                self.base = Some((task.version, done.map(|d| Picture::load(ctx, None, d, None))));
            }
            What::Piece(number, piece) => {
                self.arrivals += 1;
                let Some(s) = [&mut self.stack, &mut self.next].into_iter().flatten().find(|s| s.number == number) else { return };
                match done {
                    // The other lane may have been faster with a better one.
                    Some(done) if piece == Piece::Held || task.size.long > s.size(piece) => s.put(ctx, piece, task.size.long, &task.doc, done),
                    Some(_) => {}
                    None => {
                        self.unfit = self.version;
                        self.stack.take_if(|s| s.number == number);
                        self.next.take_if(|s| s.number == number);
                    }
                }
            }
        }
    }

    fn show(&mut self, ctx: &egui::Context, task: Task, done: Done, now: f64) {
        let part = task.size.rows.as_ref().map(|r| {
            let high = self.high(&task.size, done.output.view);
            r.start as f32 / high..(r.start as usize + done.image.height()) as f32 / high
        });
        self.put_boxes_back();
        // Pictures drawn in a hurry are not kept, so the next one can have their place.
        let old = if self.was_sharp() { None } else { self.picture.take().map(|p| p.texture) };
        let picture = Picture::load(ctx, old, done, part);
        self.replace((task.version, Some(task.size)), picture);
        self.shown_at = now;
    }

    /// Height in pixels of the whole page.
    fn high(&self, size: &Size, view: kurbo::Rect) -> f32 {
        ((f64::from(size.long) * view.height() / view.width().max(view.height())).round() as f32).max(1.0)
    }

    fn replace(&mut self, shown: (u64, Option<Size>), picture: Picture) {
        self.put_boxes_back();
        let was = std::mem::replace(&mut self.shown, shown);
        let id = self.picture.as_ref().and_then(|p| p.id);
        let old = self.picture.replace(picture);
        let current = self.shown == (self.version, self.wish.as_ref().map(|w| w.size.clone()));
        if let (Some(p), Some(w)) = (&mut self.picture, self.wish.as_ref().filter(|_| current)) {
            p.id.get_or_insert_with(|| w.id());
        }
        if let (Some(p), Some(id)) = (old, id.filter(|id| was.0 > 0 && self.picture.as_ref().is_some_and(|p| p.id != Some(*id)))) {
            if self.base.is_none() && p.part.is_some() {
                return;
            }
            self.recent.retain(|r| r.0 != id);
            self.recent.push_back((id, p));
            if self.recent.len() > RECENT {
                self.recent.pop_front();
            }
        }
    }

    /// Goes back to a picture drawn before.
    fn recall(&mut self) {
        let own = self.picture.as_ref().and_then(|p| p.id);
        if self.dragging || (self.recent.is_empty() && own.is_none()) {
            return;
        }
        let Some(w) = &self.wish else { return };
        let id = w.id();
        if own == Some(id) {
            self.shown = (self.version, Some(w.size.clone()));
            return;
        }
        if let Some(i) = self.recent.iter().position(|r| r.0 == id) {
            let (_, picture) = self.recent.remove(i).expect("just found");
            let size = w.size.clone();
            self.replace((self.version, Some(size)), picture);
        }
    }

    /// Empties the canvas for another design: nothing in the last picture belongs to it.
    pub fn clear(&mut self) {
        self.since = self.version;
        (self.picture, self.base, self.wish, self.boxes) = (None, None, None, None);
        (self.stack, self.next, self.spare) = (None, None, None);
        (self.pose, self.hold) = (None, None);
        self.shown = (self.version, None);
        self.recent.clear();
    }

    fn is_sharp(&self) -> bool {
        self.wish.as_ref().is_some_and(|w| self.shown.0 == self.version && self.shown.1.as_ref() == Some(&w.size))
    }

    /// Whether the picture has all changes, and whether it is the sharp one.
    #[cfg(test)]
    pub fn state(&self) -> (bool, bool) {
        (self.shown.0 == self.version, self.is_sharp())
    }

    /// The version that is shown.
    #[cfg(test)]
    pub fn seen(&self) -> u64 {
        self.shown.0
    }

    /// Whether `picture` was the sharp one of its version.
    fn was_sharp(&self) -> bool {
        self.picture.as_ref().is_some_and(|p| p.id.is_some())
    }

    /// True while the picture lags behind the design. Others should leave the processor alone then.
    pub fn is_working(&self) -> bool {
        self.wish.is_some() && !self.is_sharp() && !(self.dragging && self.pose.as_ref().is_some_and(|p| !p.is_rough()))
    }

    // ---- What to draw next ----

    /// Pixels of a picture.
    fn area(&self, size: &Size) -> f64 {
        let long = f64::from(size.long);
        let shape = self.picture.as_ref().map_or(1.0, |p| {
            let v = p.output.view;
            v.width().min(v.height()) / v.width().max(v.height()).max(1e-9)
        });
        match (&size.rows, &self.picture) {
            (Some(r), Some(p)) => {
                let v = p.output.view;
                long * (v.width() / v.width().max(v.height()).max(1e-9)) * f64::from(r.end - r.start)
            }
            _ => long * long * shape,
        }
    }

    /// A smaller size that takes about `budget` milliseconds.
    fn hurried(&mut self, size: &Size, budget: f64, pieces: bool) -> Size {
        let full = self.area(size);
        let area = |long: u32| full * (f64::from(long) / f64::from(size.long)).powi(2);
        let pace = if pieces { &mut self.pieces } else { &mut self.pictures };
        let long = pace.hurried(budget, size.long, area);
        let k = f64::from(long) / f64::from(size.long);
        let row = |r: u32| (f64::from(r) * k).round() as u32;
        Size { long, rows: size.rows.as_ref().map(|r| row(r.start)..row(r.end).max(row(r.start) + 1)) }
    }

    fn piece_size(&self) -> Option<Size> {
        self.wish.as_ref().map(|w| Size::whole(w.size.long.min(MAX_PIECE)))
    }

    fn next_quick(&mut self, now: f64) -> Option<(What, Size)> {
        let full = self.wish.as_ref()?.size.clone();
        let whole = self.piece_size()?;
        if self.pressed {
            // Whatever is missing to let go of the picture, in a size that is there soon.
            let stack = self.next.as_ref().or(self.stack.as_ref().filter(|_| self.pose.is_some()));
            let missing = stack.and_then(|s| s.wants(1).map(|p| What::Piece(s.number, p)));
            if let Some(what) = missing.filter(|w| self.on_sharp.as_ref().is_none_or(|t| t.what != *w)) {
                return Some((what, self.hurried(&whole, PIECE, true)));
            }
        }
        if self.is_sharp() {
            return None;
        }
        if let (Some(pose), Some(s)) = (&self.pose, &self.stack) {
            let resting = now - self.changed > SETTLE;
            if pose.fresh || !(pose.is_rough() || (resting && self.dragging && s.is_stale(pose))) {
                return None;
            }
            let number = s.number;
            let size = if pose.is_rough() && !resting { self.hurried(&whole, HURRY, true) } else { whole };
            return Some((What::Piece(number, Piece::Held), size));
        }
        if self.shown.0 == self.version || (self.dragging && self.next.is_some()) {
            return None;
        }
        // The first picture of all has nothing to go by.
        let size = if self.picture.is_none() { Size::whole(full.long.min(512)) } else { self.hurried(&full, HURRY, false) };
        Some((What::Picture, size))
    }

    /// Seconds that the design must rest before it is drawn for good.
    fn rest(&self) -> f64 {
        if self.dragging {
            0.2
        } else if self.changed - self.before > APART {
            0.0
        } else {
            REST
        }
    }

    fn next_sharp(&mut self, now: f64) -> Option<(What, Size)> {
        let full = self.wish.as_ref()?.size.clone();
        let whole = self.piece_size()?;
        if self.is_sharp() || (self.dragging && (self.pose.is_some() || self.next.is_some())) {
            return self.next_idle(now, whole);
        }
        if now - self.changed < self.rest() || (now - self.resized < SETTLE && self.picture.is_some()) {
            return None;
        }
        // The quick lane is about to draw the same.
        let quick = self.on_quick.as_ref().filter(|t| t.what == What::Picture && t.version == self.version);
        if quick.is_some_and(|t| t.size == full || !WEB) {
            return None;
        }
        Some((What::Picture, full))
    }

    /// Prepares for what may come.
    fn next_idle(&mut self, now: f64, whole: Size) -> Option<(What, Size)> {
        let part = self.wish.as_ref().is_some_and(|w| w.size.rows.is_some());
        if part && !self.dragging && self.base.as_ref().is_none_or(|b| b.0 != self.version) {
            return Some((What::Base, Size::whole(whole.long.min(1400))));
        }
        let hold = self.hold.as_ref()?;
        let number = |s: &Stack| s.number;
        // Better pictures of what is there already.
        if let Some(s) = self.stack.as_ref().filter(|s| s.hold == *hold && (self.pose.is_some() || self.next.is_none())) {
            if let Some(piece) = s.wants(1).or_else(|| s.wants(whole.long)) {
                return Some((What::Piece(number(s), piece), whole));
            }
            let stale = self.pose.as_ref().is_some_and(|p| !p.fresh && (p.is_rough() || s.is_stale(p)));
            return (stale && !self.dragging).then(|| (What::Piece(number(s), Piece::Held), whole));
        }
        if !self.dragging && now - self.held_since < SETTLE {
            return None;
        }
        let s = self.next.as_ref()?;
        // While someone waits, the other lane makes small ones.
        let piece = if self.pressed { s.wants(1)? } else { s.wants(whole.long)? };
        let what = What::Piece(number(s), piece);
        if self.on_quick.as_ref().is_some_and(|t| t.what == what) {
            return None;
        }
        Some((what, if self.pressed { self.hurried(&whole, PIECE, true) } else { whole }))
    }

    /// Seconds until something may have to be begun although nothing happens.
    fn pause(&self, now: f64) -> Option<f64> {
        let mut wait = f64::MAX;
        let mut until = |at: f64| if at > now { wait = wait.min(at - now) };
        until(self.changed + self.rest());
        until(self.resized + SETTLE);
        if self.hold.is_some() {
            until(self.held_since + SETTLE);
            until(self.changed + SETTLE);
        }
        (wait < 1.0).then_some(wait + 0.002)
    }

    fn begin(&mut self, what: What, size: Size, sharp: bool) -> Task {
        self.tickets += 1;
        let w = self.wish.as_ref().expect("nothing is drawn without a wish");
        let (mut doc, mut opts) = (w.doc.clone(), w.opts.clone());
        let mut source = doc.clone();
        if let What::Piece(number, piece) = what {
            let s = [&self.stack, &self.next].into_iter().flatten().find(|s| s.number == number).expect("a stack that is there");
            (doc, opts.lift) = s.order(piece, &w.doc);
            source = w.doc.clone();
        }
        let job = Arc::new(Job { doc: Arc::unwrap_or_clone(doc), opts, long_side: size.long });
        let order = Order { job, rows: size.rows.clone() };
        let lane = if sharp { &self.sharp } else { &self.quick };
        lane.start(self.tickets, order);
        Task { ticket: self.tickets, what, version: self.version, size, doc: source }
    }

    // ---- Lifted layers ----

    /// Finds out whether a stack shows the design, and begins a new one if it is time.
    fn restack(&mut self, now: f64) {
        let Some(w) = &self.wish else { return };
        let mark = |s: &Option<Stack>, version, arrivals| (version, s.as_ref().map_or(0, |s| s.number), arrivals);
        if self.next.as_ref().is_some_and(|s| !s.fits(&w.doc) || Some(&s.hold) != self.hold.as_ref()) {
            self.next = None;
        }
        if self.next.as_ref().is_some_and(|s| s.is_ready()) {
            self.spare = std::mem::replace(&mut self.stack, self.next.take());
        }
        let holds = |s: &Option<Stack>| s.as_ref().is_some_and(|s| Some(&s.hold) == self.hold.as_ref());
        if holds(&self.spare) && !holds(&self.stack) {
            if self.spare.as_ref().is_some_and(|s| s.fits(&w.doc)) {
                std::mem::swap(&mut self.stack, &mut self.spare);
            } else {
                self.spare = None;
            }
        }
        if let Some(s) = self.stack_for_copy() {
            self.next = None;
            self.spare = self.stack.replace(s);
        }
        let Some(w) = &self.wish else { return };
        if self.posed != mark(&self.stack, self.version, self.arrivals) {
            self.pose = self.stack.as_ref().filter(|s| s.is_ready()).and_then(|s| s.pose(&w.doc));
            self.posed = mark(&self.stack, self.version, self.arrivals);
        }
        let Some(hold) = self.hold.as_ref().filter(|_| self.next.is_none()) else { return };
        let served = self.pose.is_some() && self.stack.as_ref().is_some_and(|s| s.hold == *hold);
        let idle = self.is_sharp() && now - self.held_since >= SETTLE;
        if !served && self.unfit != self.version && (self.pressed || idle) {
            self.tickets += 1;
            self.next = Stack::new(self.tickets, hold, &w.doc);
            if self.next.is_none() {
                self.unfit = self.version;
            }
        }
    }

    /// What there is already is enough to show a copy of the layer that was held, such as one that
    /// has been dragged off it.
    fn stack_for_copy(&mut self) -> Option<Stack> {
        if self.posed.0 == self.version {
            return None; // Only just after a change.
        }
        let (w, hold, s) = (self.wish.as_ref()?, self.hold.as_ref()?, self.stack.as_ref()?);
        let ([copy], [own]) = (hold.ids.as_slice(), s.hold.ids.as_slice()) else { return None };
        let layers = &w.doc.coat_at(&hold.path)?.layers;
        let at = layers.iter().position(|l| l.id == *copy)?;
        if s.hold.path != hold.path || at == 0 || layers[at - 1].id != *own || matches!(layers[at].kind, LayerKind::Inset(_)) {
            return None;
        }
        let picture = self.picture.as_ref().filter(|p| p.part.is_none())?;
        let mut before = (*w.doc).clone();
        before.coat_at_mut(&hold.path)?.layers.remove(at);
        let before = Wish { doc: Arc::new(before), opts: w.opts.clone(), size: w.size.clone() };
        if picture.id != Some(before.id()) {
            return None;
        }
        let boxes = self.boxes.as_ref().unwrap_or(&picture.output.layers);
        self.tickets += 1;
        s.for_copy(self.tickets, hold, &w.doc, &before.doc, &picture.texture, w.size.long, boxes)
    }

    /// Whether the stack stands in for the picture.
    fn is_stacked(&self) -> bool {
        self.pose.is_some() && !self.is_sharp()
    }

    /// Lets the boxes of the layers follow what is seen.
    fn swap_boxes(&mut self) {
        if !self.is_stacked() {
            return self.put_boxes_back();
        }
        if let (Some(p), Some(pose)) = (&mut self.picture, &mut self.pose) {
            // Taken over once, until the layers have moved again.
            if let Some(layers) = pose.layers.take() {
                let own = std::mem::replace(&mut p.output.layers, layers);
                self.boxes.get_or_insert(own);
            }
        }
    }

    fn put_boxes_back(&mut self) {
        if let (Some(own), Some(p)) = (self.boxes.take(), &mut self.picture) {
            p.output.layers = own;
            // The stack may have to lend its boxes again.
            self.posed = (0, 0, 0);
        }
    }

    /// Paints the design. `screen` leads from the page to the screen.
    pub fn paint(&self, p: &Painter, screen: impl Fn(Point) -> Pos2, scale: f32, pixel: f32) {
        if let (Some(s), Some(pose), true) = (&self.stack, &self.pose, self.is_stacked()) {
            return s.paint(p, self.glass.as_ref(), pose, screen, scale, pixel);
        }
        if let (Some(s), Some(glass), false) = (self.stack.as_ref().filter(|s| s.is_ready()), &self.glass, self.is_warm.get()) {
            s.warm_up(p, glass);
            self.is_warm.set(true);
        }
        let Some(pic) = &self.picture else { return };
        let v = pic.output.view;
        let page = Rect::from_two_pos(screen(v.origin()), screen(Point::new(v.x1, v.y1)));
        let page = if pic.part.is_none() { crisp(page, pic.image.resolution(), pixel) } else { page };
        if let (Some(part), Some((_, Some(base)))) = (&pic.part, &self.base) {
            // Around the rows that are there, not under them, since pages may be transparent.
            let (top, foot) = (page.top() + part.start * page.height(), page.top() + part.end * page.height());
            for y in [page.top()..=top, foot..=page.bottom()] {
                let band = Rect::from_x_y_ranges(page.x_range(), y);
                p.with_clip_rect(band.intersect(p.clip_rect())).image(base.texture.id(), page, WHOLE, Color32::WHITE);
            }
        }
        let y = pic.part.clone().unwrap_or(0.0..1.0);
        let rows = page.top() + y.start * page.height()..=page.top() + y.end * page.height();
        p.image(pic.texture.id(), Rect::from_x_y_ranges(page.x_range(), rows), WHOLE, Color32::WHITE);
    }
}

/// `page` moved to whole pixels if the picture has one for each on the screen.
pub(super) fn crisp(page: Rect, [w, h]: [usize; 2], pixel: f32) -> Rect {
    let size = egui::vec2(w as f32, h as f32) * pixel;
    let off = page.size() - size;
    if off.x.abs().max(off.y.abs()) > 1.01 * pixel {
        return page;
    }
    let grid = |v: f32| (v / pixel).round() * pixel;
    Rect::from_min_size(egui::pos2(grid(page.min.x), grid(page.min.y)), size)
}

const WHOLE: Rect = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

impl Wish {
    fn id(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        (identity(&self.doc, &self.opts, self.size.long), &self.size.rows).hash(&mut h);
        h.finish()
    }
}

impl Picture {
    /// A picture of which only the places of things matter.
    #[cfg(test)]
    pub fn of(ctx: &egui::Context, output: tabard_core::RenderOutput) -> Picture {
        let image = Arc::new(egui::ColorImage::filled([1, 1], egui::Color32::TRANSPARENT));
        let texture = ctx.load_texture("places", image.clone(), Default::default());
        Picture { texture, image, output, part: None, id: None }
    }

    /// `old` is a texture that nothing else needs.
    fn load(ctx: &egui::Context, old: Option<egui::TextureHandle>, done: Done, part: Option<Range<f32>>) -> Picture {
        let image = Arc::new(done.image);
        let texture = match old.filter(|t| t.resolution() == image.resolution()) {
            Some(mut t) => {
                t.set_partial([0, 0], image.clone(), TextureOptions::LINEAR);
                t
            }
            None => ctx.load_texture("canvas", image.clone(), TextureOptions::LINEAR),
        };
        Picture { texture, image, output: done.output, part, id: None }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use tabard_core::{templates, Coat, Layer};

    struct Bench {
        ctx: egui::Context,
        p: Preview,
        long: u32,
        hold: Option<Hold>,
        dragging: bool,
    }

    impl Bench {
        fn new(long: u32) -> Bench {
            let ctx = egui::Context::default();
            Bench { p: Preview::new(&ctx), ctx, long, hold: None, dragging: false }
        }

        /// One frame.
        fn frame(&mut self, doc: &Document) {
            let opts = RenderOptions::default();
            let ask = Ask { doc, opts: &opts, long_side: self.long, seen: 0.0..1.0, hold: self.hold.clone(), pressed: self.dragging, dragging: self.dragging };
            self.p.follow(&self.ctx, ask);
        }

        /// Frames until something is so.
        fn until(&mut self, doc: &Document, what: &str, ready: impl Fn(&Preview) -> bool) -> Duration {
            let start = Instant::now();
            loop {
                self.frame(doc);
                if ready(&self.p) {
                    return start.elapsed();
                }
                assert!(start.elapsed() < Duration::from_secs(20), "{what}");
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    fn plain(ink: &str) -> Document {
        Document::new("t", "square", Coat::plain(ink))
    }

    fn lion() -> (Document, Hold) {
        let mut d = Document::new("t", "heater", Coat::plain("azure").with(Layer::ordinary("chief", "or")).with(Layer::charge("lion_rampant", "or")));
        d.assign_ids();
        let ids = vec![d.coat.layers[1].id];
        (d, Hold { path: vec![], ids })
    }

    fn shifted(doc: &Document, by: f64) -> Document {
        let mut d = doc.clone();
        d.coat.layers[1].transform_mut().unwrap().x += by;
        d
    }

    #[test]
    fn the_canvas_remembers_recent_pictures() {
        let mut b = Bench::new(64);
        let mut settle = |doc: &Document| {
            b.until(doc, "canvas picture", Preview::is_sharp);
            b.p.picture.as_ref().unwrap().texture.id()
        };
        let red = settle(&plain("gules"));
        assert_ne!(settle(&plain("azure")), red);
        assert_eq!(settle(&plain("gules")), red);
    }

    #[test]
    fn pictures_come_in_order_and_end_sharp() {
        let mut b = Bench::new(700);
        let (doc, _) = lion();
        b.until(&doc, "first picture", Preview::is_sharp);
        let mut last = 0;
        let (mut now, mut seen) = (doc.clone(), 0);
        for i in 0..60 {
            now = shifted(&doc, f64::from(i) * 0.004);
            b.frame(&now);
            assert!(b.p.shown.0 >= last, "an older picture came back");
            seen += u32::from(b.p.shown.0 > last);
            last = b.p.shown.0;
            std::thread::sleep(Duration::from_millis(8));
        }
        assert!(seen >= 2, "nothing was shown during the changes");
        b.until(&now, "last picture", Preview::is_sharp);
        assert_eq!(b.p.shown.0, b.p.version);
        assert_eq!(b.p.picture.as_ref().unwrap().image.width().max(b.p.picture.as_ref().unwrap().image.height()), 700);
    }

    /// The point of it all: no drawing between the pointer and the layer.
    #[test]
    fn held_layers_follow_at_once() {
        let mut b = Bench::new(500);
        let (doc, hold) = lion();
        b.hold = Some(hold.clone());
        b.until(&doc, "a stack of full size", |p| p.stack.as_ref().is_some_and(|s| s.wants(500).is_none()) && p.on_sharp.is_none());
        assert!(!b.p.is_stacked(), "at rest the real picture shows");
        let place = |p: &Preview| p.picture.as_ref().unwrap().output.layers.iter().find(|l| l.id == hold.ids[0]).unwrap().quad[0].x;
        let before = place(&b.p);
        b.dragging = true;
        let tickets = b.p.tickets;
        for i in 1..20 {
            b.frame(&shifted(&doc, f64::from(i) * 0.01));
            assert!(b.p.is_stacked());
            assert!(place(&b.p) > before + f64::from(i));
        }
        assert_eq!(b.p.tickets, tickets, "something was drawn");
        // Letting go keeps the stack until the real picture is there.
        b.dragging = false;
        let end = shifted(&doc, 0.2);
        b.frame(&end);
        assert!(b.p.is_stacked());
        b.until(&end, "the real picture", Preview::is_sharp);
        assert!(!b.p.is_stacked() && place(&b.p) > before + 20.0);
    }

    #[test]
    fn a_copy_dragged_off_a_layer_shows_at_once() {
        let mut b = Bench::new(500);
        let (doc, hold) = lion();
        b.hold = Some(hold.clone());
        b.until(&doc, "a stack of full size", |p| p.stack.as_ref().is_some_and(|s| s.wants(500).is_none()) && p.on_sharp.is_none());
        let mut with = doc.clone();
        let mut copy = with.coat.layers[1].clone();
        copy.id = 77;
        if let LayerKind::Charges(g) = &mut copy.kind {
            g.transform.x += 0.05;
        }
        with.coat.layers.insert(2, copy);
        (b.hold, b.dragging) = (Some(Hold { path: vec![], ids: vec![77] }), true);
        let tickets = b.p.tickets;
        b.frame(&with);
        assert!(b.p.is_stacked());
        let place = |p: &Preview, id: u64| p.picture.as_ref().unwrap().output.layers.iter().find(|l| l.id == id).unwrap().quad[0].x;
        assert!(place(&b.p, 77) > place(&b.p, hold.ids[0]) + 5.0);
        assert_eq!(b.p.tickets, tickets + 1, "something was drawn");
        b.dragging = false;
        b.until(&with, "the real picture", Preview::is_sharp);
    }

    #[test]
    fn other_edits_of_held_layers_redraw_only_them() {
        let mut b = Bench::new(500);
        let (mut doc, hold) = lion();
        b.hold = Some(hold);
        b.until(&doc, "a stack", |p| p.pose.is_some() && p.on_sharp.is_none());
        let rest = b.p.stack.as_ref().unwrap().number;
        if let LayerKind::Charges(g) = &mut doc.coat.layers[1].kind {
            g.fill = "gules".into();
        }
        b.frame(&doc);
        assert!(matches!(b.p.on_quick, Some(Task { what: What::Piece(n, Piece::Held), .. }) if n == rest));
        // Something else that changes needs a new picture.
        doc.coat.parts[0].fill = "vert".into();
        b.frame(&doc);
        assert!(!b.p.is_stacked());
        b.until(&doc, "the real picture", Preview::is_sharp);
    }

    #[test]
    fn a_drag_out_of_nothing_soon_has_its_stack() {
        let mut b = Bench::new(500);
        let (doc, hold) = lion();
        b.until(&doc, "first picture", Preview::is_sharp);
        (b.hold, b.dragging) = (Some(hold), true);
        b.until(&shifted(&doc, 0.1), "a stack", Preview::is_stacked);
        b.p.clear();
        assert!(b.p.picture.is_none() && b.p.stack.is_none());
        b.dragging = false;
        b.until(&plain("or"), "another design", Preview::is_sharp);
    }

    #[test]
    fn only_rows_on_the_screen_are_drawn_when_zoomed_in() {
        let mut b = Bench::new(500);
        let (doc, _) = lion();
        b.until(&doc, "first picture", Preview::is_sharp);
        let opts = RenderOptions::default();
        let start = Instant::now();
        while !(b.p.is_sharp() && b.p.base.is_some()) || b.p.picture.as_ref().unwrap().part.is_none() {
            b.p.follow(&b.ctx, Ask { doc: &doc, opts: &opts, long_side: 2000, seen: 0.4..0.6, hold: None, pressed: false, dragging: false });
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(1));
        }
        let pic = b.p.picture.as_ref().unwrap();
        let part = pic.part.clone().unwrap();
        assert!(part.start < 0.4 && part.end > 0.6 && part.end - part.start < 0.35, "{part:?}");
        assert!(pic.color_at(0.5, 0.5).is_some() && pic.color_at(0.5, 0.1).is_none());
        assert!(pic.image.width() > 1000 && pic.image.height() < 700);
    }

    /// `cargo test -p tabard-app --release -- --ignored --nocapture time_changes`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn time_changes() {
        for id in ["grand_ashcombe", "arms_england", "club_harbour", "blank_seal"] {
            for long in [900, 1800, 3400] {
                let mut b = Bench::new(long);
                let mut doc = (templates::get(id).unwrap().build)();
                doc.assign_ids();
                b.until(&doc, "first picture", Preview::is_sharp);
                let (mut first, mut sharp) = (vec![], vec![]);
                for (i, ink) in ["vert", "azure", "gules", "sable", "purpure", "or"].iter().enumerate() {
                    // As if someone clicked on one paint after the other.
                    std::thread::sleep(Duration::from_millis(300));
                    doc.coat.parts[0].fill = (*ink).into();
                    let a = b.until(&doc, "a picture", |p| p.shown.0 == p.version);
                    let c = b.until(&doc, "the sharp one", Preview::is_sharp);
                    if i > 1 {
                        first.push(a.as_secs_f64() * 1e3);
                        sharp.push((a + c).as_secs_f64() * 1e3);
                    }
                }
                let mid = |v: &mut Vec<f64>| {
                    v.sort_by(f64::total_cmp);
                    v[v.len() / 2]
                };
                println!("{id:<16} {long:>5} px: first {:>4.0} ms, sharp {:>4.0} ms", mid(&mut first), mid(&mut sharp));
                let Some(n) = doc.coat.layers.iter().rposition(|l| l.visible && l.transform().is_some()) else { continue };
                b.hold = Some(Hold { path: vec![], ids: vec![doc.coat.layers[n].id] });
                b.until(&doc, "a stack", |p| p.stack.as_ref().is_some_and(|s| s.wants(long).is_none()) && p.on_sharp.is_none());
                b.dragging = true;
                let mut frames = vec![];
                for i in 0..200 {
                    doc.coat.layers[n].transform_mut().unwrap().x += f64::from(i % 7 - 3) * 0.003;
                    let _ = b.ctx.run_ui(Default::default(), |ui| {
                        let start = Instant::now();
                        b.p.follow(ui.ctx(), Ask { doc: &doc, opts: &RenderOptions::default(), long_side: long, seen: 0.0..1.0, hold: b.hold.clone(), pressed: true, dragging: true });
                        b.p.paint(ui.painter(), |q| egui::pos2(q.x as f32, q.y as f32), 1.0, 1.0);
                        frames.push(start.elapsed().as_secs_f64() * 1e3);
                    });
                }
                println!("{:<16} dragging: {:.2} ms per frame", "", mid(&mut frames));
            }
        }
    }
}
