//! Drawing in web workers: the browser's stand-in for the threads of `preview::worker`.
//!
//! A worker is a second copy of this program without a window. Jobs travel to it as JSON; pixels
//! come back as a transferred buffer, the layout as JSON. Without workers, drawing happens in
//! place, a little per frame.

use super::{egui, first, run, Done, Job, Painter, Share, Waiting};
use crate::web::page;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

// ---- In the worker ----

#[wasm_bindgen]
pub struct Drawing {
    done: Done,
}

thread_local! {
    /// Keeps what it drew, to draw only what changed.
    static PAINTER: RefCell<Painter> = RefCell::new(Painter::new());
}

fn paint(job: &Job) -> Option<Done> {
    PAINTER.with_borrow_mut(|p| run(p, job))
}

/// Called by `web/worker.js`.
#[wasm_bindgen]
pub fn draw(job: &str) -> Option<Drawing> {
    let job: Job = serde_json::from_str(job).ok()?;
    let mut done = paint(&job)?;
    // Large, and of no use to the interface.
    done.output.svg.clear();
    Some(Drawing { done })
}

#[wasm_bindgen]
impl Drawing {
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize {
        self.done.image.width()
    }

    /// Premultiplied, ready for the graphics card.
    #[wasm_bindgen(getter)]
    pub fn pixels(&self) -> Vec<u8> {
        self.done.image.pixels().iter().flat_map(|p| p.to_array()).collect()
    }

    #[wasm_bindgen(getter)]
    pub fn layout(&self) -> String {
        serde_json::to_string(&self.done.output).unwrap_or_default()
    }
}

// ---- In the page ----

#[wasm_bindgen]
extern "C" {
    /// A worker, looked after by `web/tabard.js`.
    type Hand;
    #[wasm_bindgen(js_namespace = tabard)]
    fn hire(answer: &Closure<dyn FnMut(Answer)>) -> Hand;
    #[wasm_bindgen(method)]
    fn send(this: &Hand, job: String);
    /// Drops the job in progress.
    #[wasm_bindgen(method)]
    fn restart(this: &Hand);
    /// Ends the worker.
    #[wasm_bindgen(method)]
    fn dismiss(this: &Hand);

    type Answer;
    /// The browser allows no workers.
    #[wasm_bindgen(method, getter)]
    fn unavailable(this: &Answer) -> bool;
    /// Zero if the job failed.
    #[wasm_bindgen(method, getter)]
    fn width(this: &Answer) -> usize;
    #[wasm_bindgen(method, getter)]
    fn pixels(this: &Answer) -> Vec<u8>;
    #[wasm_bindgen(method, getter)]
    fn layout(this: &Answer) -> String;
}

fn read(a: &Answer) -> Option<Done> {
    let width = a.width();
    if width == 0 {
        return None;
    }
    let output = serde_json::from_str(&a.layout()).map_err(|e| log::error!("cannot read a layout: {e}")).ok()?;
    let color = |p: &[u8]| egui::Color32::from_rgba_premultiplied(p[0], p[1], p[2], p[3]);
    let pixels: Vec<_> = a.pixels().chunks_exact(4).map(color).collect();
    let image = egui::ColorImage::new([width, pixels.len() / width], pixels);
    Some(Done { image, output })
}

/// A worker and its answers.
struct Desk {
    hand: Hand,
    answers: Rc<RefCell<VecDeque<Answer>>>,
    _listener: Closure<dyn FnMut(Answer)>,
}

enum Post {
    Done(Option<Done>),
    /// There will be no answers at all.
    Closed,
}

impl Desk {
    fn new(ctx: &egui::Context) -> Desk {
        let answers = Rc::new(RefCell::new(VecDeque::new()));
        let (inbox, ctx) = (answers.clone(), ctx.clone());
        let listener = Closure::new(move |a| {
            inbox.borrow_mut().push_back(a);
            ctx.request_repaint();
        });
        Desk { hand: hire(&listener), answers, _listener: listener }
    }

    fn send(&self, job: &Job) {
        self.hand.send(serde_json::to_string(job).unwrap_or_default());
    }

    fn receive(&self) -> Option<Post> {
        let a = self.answers.borrow_mut().pop_front()?;
        Some(if a.unavailable() { Post::Closed } else { Post::Done(read(&a)) })
    }

    fn restart(&self) {
        self.answers.borrow_mut().clear();
        self.hand.restart();
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        self.hand.dismiss();
    }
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

/// Pictures slower than this, in milliseconds, get a draft first.
const SLOW: f64 = 90.0;
/// How long the design must rest after a draft before the full picture is begun.
const REST: f64 = 30.0;
/// Overtaken jobs may go on for this long before their worker is replaced.
const PATIENCE: f64 = 1500.0;

/// Drafts are made smaller until they take about this long, so that dragging feels direct.
const FLUENT: f64 = 60.0;
/// The coarsest a draft may get.
const COARSEST: f64 = 0.4;

struct Running {
    id: u64,
    job: Job,
    /// A draft on the way to a full picture.
    quick: bool,
    since: f64,
}

/// Draws for the canvas, where only the newest request matters.
pub struct Worker {
    ctx: egui::Context,
    desk: Desk,
    state: RefCell<Canvas>,
}

struct Canvas {
    waiting: Option<Request>,
    /// Do not begin before this time.
    rest: f64,
    running: Option<Running>,
    /// Time the last full picture took.
    cost: f64,
    /// Size of drafts relative to what was asked for.
    detail: f64,
    in_place: bool,
}

impl Canvas {
    fn new() -> Canvas {
        Canvas { waiting: None, rest: 0.0, running: None, cost: 0.0, detail: 1.0, in_place: false }
    }

    fn learn(&mut self, cost: f64, draft: bool) {
        if draft {
            // The cost grows with the area.
            let wanted = self.detail * (FLUENT / cost.max(1.0)).sqrt();
            self.detail = ((self.detail + wanted) / 2.0).clamp(COARSEST, 1.0);
        } else {
            self.cost = cost;
        }
    }

    fn sized(&self, job: &Job) -> u32 {
        if job.opts.draft { (job.long_side as f64 * self.detail) as u32 } else { job.long_side }
    }
}

impl Worker {
    pub fn new(ctx: egui::Context) -> Worker {
        Worker { desk: Desk::new(&ctx), ctx, state: RefCell::new(Canvas::new()) }
    }

    pub fn send(&self, id: u64, job: Job, quick: Option<Job>) {
        let s = &mut *self.state.borrow_mut();
        let now = page::now();
        s.waiting = Some(Request { id, job, quick });
        s.rest = 0.0;
        if s.running.as_ref().is_some_and(|r| now - r.since > PATIENCE) {
            self.desk.restart();
            s.cost = PATIENCE;
            s.running = None;
        }
        self.begin(s, now);
    }

    pub fn receive(&self) -> Option<Reply> {
        let s = &mut *self.state.borrow_mut();
        if s.in_place {
            return self.draw_in_place(s);
        }
        let now = page::now();
        let reply = match self.desk.receive() {
            Some(Post::Closed) => {
                s.in_place = true;
                if let Some(r) = s.running.take().filter(|_| s.waiting.is_none()) {
                    s.waiting = Some(Request { id: r.id, job: r.job, quick: None });
                }
                self.ctx.request_repaint();
                None
            }
            Some(Post::Done(done)) => s.running.take().map(|r| {
                let draft = r.job.opts.draft;
                if draft || !r.quick {
                    s.learn(now - r.since, draft);
                }
                page::ready();
                Reply { id: r.id, style: r.job.doc.style.kind, done }
            }),
            None => None,
        };
        self.begin(s, now);
        reply
    }

    /// Hands the next job to the worker if it is free.
    fn begin(&self, s: &mut Canvas, now: f64) {
        if s.running.is_some() || s.in_place {
            return;
        }
        if s.rest > now {
            self.ctx.request_repaint_after_secs(((s.rest - now) / 1000.0) as f32);
            return;
        }
        let Some(mut next) = s.waiting.take() else { return };
        let quick = next.quick.take().filter(|_| s.cost > SLOW);
        let is_quick = quick.is_some();
        let (id, mut job) = match quick {
            Some(q) => {
                // Still moving? Then the full picture would be out of date already.
                s.rest = now + REST;
                s.waiting = Some(next);
                (0, q)
            }
            None => (next.id, next.job),
        };
        job.long_side = s.sized(&job);
        self.desk.send(&job);
        s.running = Some(Running { id, job, quick: is_quick, since: now });
    }

    /// Drafts while the pointer is down, the full picture afterwards.
    fn draw_in_place(&self, s: &mut Canvas) -> Option<Reply> {
        let held = self.ctx.input(|i| i.pointer.any_down());
        let mut next = s.waiting.take()?;
        let quick = next.quick.take().filter(|_| held && s.cost > SLOW);
        if quick.is_none() && held && !next.job.opts.draft && s.cost > SLOW {
            s.waiting = Some(next);
            return None;
        }
        let (id, mut job) = match quick {
            Some(q) => {
                s.waiting = Some(next);
                (0, q)
            }
            None => (next.id, next.job),
        };
        job.long_side = s.sized(&job);
        let start = page::now();
        let done = paint(&job);
        s.learn(page::now() - start, job.opts.draft);
        page::ready();
        Some(Reply { id, style: job.doc.style.kind, done })
    }
}

/// Jobs a thumbnail worker gets at a time, so that it need not wait for the next frame. They cannot
/// be taken back.
const AHEAD: usize = 2;
/// Milliseconds per frame for thumbnails when there are no workers.
const BUDGET: f64 = 12.0;

/// Several workers drawing thumbnails.
pub struct Pool {
    ctx: egui::Context,
    jobs: RefCell<Vec<Waiting>>,
    share: Cell<Share>,
    desks: RefCell<Vec<(Desk, VecDeque<Waiting>)>>,
    in_place: RefCell<bool>,
    /// End of this frame's share of drawing in place.
    until: RefCell<f64>,
}

impl Pool {
    pub fn new(ctx: egui::Context) -> Pool {
        // One core each for the interface and the canvas. Workers are not cheap in memory either.
        let cores = web_sys::window().map_or(2.0, |w| w.navigator().hardware_concurrency());
        let desks = (0..(cores as usize).saturating_sub(2).clamp(1, 3)).map(|_| (Desk::new(&ctx), VecDeque::new())).collect();
        Pool { ctx, jobs: Default::default(), share: Cell::new(Share::All), desks: RefCell::new(desks), in_place: Default::default(), until: Default::default() }
    }

    pub fn send(&self, w: Waiting) {
        self.jobs.borrow_mut().push(w);
        // They are handed out by `receive`, when the whole frame has asked.
        self.ctx.request_repaint();
    }

    pub fn allow(&self, share: Share) {
        self.share.set(share);
    }

    pub fn retain(&self, mut wanted: impl FnMut(&str) -> bool) {
        self.jobs.borrow_mut().retain(|w| wanted(&w.key));
        *self.until.borrow_mut() = page::now() + BUDGET;
    }

    pub fn receive(&self) -> Option<(String, Option<Done>)> {
        let mut desks = self.desks.borrow_mut();
        let mut found = None;
        for (desk, given) in desks.iter_mut() {
            match desk.receive() {
                Some(Post::Done(done)) => found = given.pop_front().map(|w| (w.key, done)),
                Some(Post::Closed) => {
                    self.jobs.borrow_mut().extend(given.drain(..));
                    self.ctx.request_repaint();
                    *self.in_place.borrow_mut() = true;
                }
                None => {}
            }
            if found.is_some() {
                break;
            }
        }
        if *self.in_place.borrow() {
            return self.draw_in_place();
        }
        // Everyone gets one before anyone gets a second.
        for n in 1..=AHEAD {
            let hands = desks.len();
            for (i, (desk, given)) in desks.iter_mut().enumerate().filter(|(_, (_, g))| g.len() < n) {
                if let Some(w) = self.next((i, hands)) {
                    desk.send(&w.job);
                    given.push_back(w);
                }
            }
        }
        found
    }

    fn draw_in_place(&self) -> Option<(String, Option<Done>)> {
        if page::now() > *self.until.borrow() {
            self.ctx.request_repaint();
            return None;
        }
        let w = self.next((0, 1))?;
        Some((w.key, paint(&w.job)))
    }

    fn next(&self, hand: (usize, usize)) -> Option<Waiting> {
        let mut jobs = self.jobs.borrow_mut();
        let i = first(&jobs, self.share.get(), hand)?;
        Some(jobs.remove(i))
    }
}
