//! Drawing in web workers: the browser's stand-in for the threads of `preview::worker`.
//!
//! A worker is a second copy of this program without a window. Jobs travel to it as JSON; pixels
//! come back as a transferred buffer, the layout as JSON. Without workers, drawing happens in
//! place, a little per frame.

use super::{egui, run, Done, Job, Painter};
use crate::web::page;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::rc::Rc;
use tabard_core::{CustomArt, Document};
use wasm_bindgen::prelude::*;
use web_sys::js_sys::Uint8Array;

/// A job on its way to a worker.
#[derive(Serialize, Deserialize)]
struct Parcel<J> {
    job: J,
    rows: Option<Range<u32>>,
    /// Imported art that the design needs: its key, and the name under which the worker has it.
    art: Vec<(String, String)>,
}

// ---- In the worker ----

#[wasm_bindgen]
pub struct Drawing {
    done: Done,
}

thread_local! {
    /// Keeps what it drew, to draw only what changed.
    static PAINTER: RefCell<Painter> = RefCell::new(Painter::new());
    /// Imported art, which can be large and is sent only once.
    static ART: RefCell<HashMap<String, CustomArt>> = RefCell::default();
}

pub fn paint(job: &Job, rows: Option<Range<u32>>) -> Option<Done> {
    PAINTER.with_borrow_mut(|p| run(p, job, rows))
}

/// Called by `web/worker.js` with art that later jobs will name.
#[wasm_bindgen]
pub fn learn(name: String, art: &str) {
    if let Ok(art) = serde_json::from_str(art) {
        ART.with_borrow_mut(|a| a.insert(name, art));
    }
}

/// Called by `web/worker.js`.
#[wasm_bindgen]
pub fn draw(parcel: &str) -> Option<Drawing> {
    let Parcel { mut job, rows, art } = serde_json::from_str::<Parcel<Job>>(parcel).ok()?;
    ART.with_borrow(|known| {
        for (key, name) in art {
            if let Some(a) = known.get(&name) {
                job.doc.assets.insert(key, a.clone());
            }
        }
    });
    let mut done = paint(&job, rows)?;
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
    pub fn pixels(&self) -> Uint8Array {
        self.done.image.as_raw().into()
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
    /// Gives it something to remember, also when it is replaced.
    #[wasm_bindgen(method)]
    fn teach(this: &Hand, name: &str, art: String);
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
    fn pixels(this: &Answer) -> Uint8Array;
    #[wasm_bindgen(method, getter)]
    fn layout(this: &Answer) -> String;
}

fn read(a: &Answer) -> Option<Done> {
    let width = a.width();
    if width == 0 {
        return None;
    }
    let output = serde_json::from_str(&a.layout()).map_err(|e| log::error!("cannot read a layout: {e}")).ok()?;
    let pixels = a.pixels();
    let height = pixels.length() as usize / 4 / width;
    let mut image = egui::ColorImage::filled([width, height], egui::Color32::TRANSPARENT);
    if image.as_raw().len() != pixels.length() as usize {
        return None;
    }
    pixels.copy_to(image.as_raw_mut());
    Some(Done { image, output })
}

/// A worker and its answers.
pub struct Desk {
    hand: Hand,
    /// With the time at which they came.
    answers: Rc<RefCell<VecDeque<(Answer, f64)>>>,
    /// Names of the art it has.
    taught: RefCell<HashSet<String>>,
    _listener: Closure<dyn FnMut(Answer)>,
}

pub enum Post {
    Done(Option<Done>),
    /// There will be no answers at all.
    Closed,
}

impl Desk {
    pub fn new(ctx: &egui::Context) -> Desk {
        let answers = Rc::new(RefCell::new(VecDeque::new()));
        let (inbox, ctx) = (answers.clone(), ctx.clone());
        let listener = Closure::new(move |a| {
            inbox.borrow_mut().push_back((a, page::now()));
            ctx.request_repaint();
        });
        Desk { hand: hire(&listener), answers, taught: RefCell::default(), _listener: listener }
    }

    pub fn send(&self, job: &Job, rows: Option<Range<u32>>) {
        let text = if job.doc.assets.is_empty() {
            serde_json::to_string(&Parcel { job, rows, art: vec![] })
        } else {
            let art = job.doc.assets.iter().map(|(key, art)| (key.clone(), self.teach(key, art))).collect();
            let doc = Document { assets: Default::default(), ..job.doc.clone() };
            let job = Job { doc, opts: job.opts.clone(), ..*job };
            serde_json::to_string(&Parcel { job, rows, art })
        };
        self.hand.send(text.unwrap_or_default());
    }

    /// Sends art unless the worker has it. It never changes under its key, but another design may
    /// use the same.
    fn teach(&self, key: &str, art: &CustomArt) -> String {
        let name = format!("{key} {} {:?} {} {:?}", art.body.len(), art.bbox, art.tintable, art.tints);
        if self.taught.borrow_mut().insert(name.clone()) {
            self.hand.teach(&name, serde_json::to_string(art).unwrap_or_default());
        }
        name
    }

    pub fn receive(&self) -> Option<(Post, f64)> {
        let (a, at) = self.answers.borrow_mut().pop_front()?;
        Some((if a.unavailable() { Post::Closed } else { Post::Done(read(&a)) }, at))
    }

    /// Drops everything it has been sent.
    pub fn restart(&self) {
        self.answers.borrow_mut().clear();
        self.hand.restart();
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        self.hand.dismiss();
    }
}

struct Waiting {
    key: String,
    job: Job,
    frame: u64,
}

/// Jobs a thumbnail worker gets at a time, so that it need not wait for the next frame.
const AHEAD: usize = 3;
/// Milliseconds per frame for thumbnails when there are no workers.
const BUDGET: f64 = 12.0;

/// Several workers drawing thumbnails.
pub struct Pool {
    ctx: egui::Context,
    jobs: RefCell<Vec<Waiting>>,
    desks: RefCell<Vec<(Desk, VecDeque<Waiting>)>>,
    in_place: RefCell<bool>,
    paused: RefCell<bool>,
    /// End of this frame's share of drawing in place.
    until: RefCell<f64>,
}

impl Pool {
    pub fn new(ctx: egui::Context) -> Pool {
        // Cores for the interface and the canvas. Workers are not cheap in memory either.
        let cores = web_sys::window().map_or(2.0, |w| w.navigator().hardware_concurrency());
        let desks = (0..(cores as usize).saturating_sub(2).clamp(1, 3)).map(|_| (Desk::new(&ctx), VecDeque::new())).collect();
        Pool { ctx, jobs: Default::default(), desks: RefCell::new(desks), in_place: Default::default(), paused: Default::default(), until: Default::default() }
    }

    pub fn send(&self, key: String, job: Job, frame: u64) {
        self.jobs.borrow_mut().push(Waiting { key, job, frame });
        // They are handed out by `receive`, when the whole frame has asked.
        self.ctx.request_repaint();
    }

    pub fn retain(&self, mut wanted: impl FnMut(&str) -> bool) {
        self.jobs.borrow_mut().retain(|w| wanted(&w.key));
        *self.until.borrow_mut() = page::now() + BUDGET;
    }

    /// Hands out nothing new until it is told to go on.
    pub fn pause(&self, on: bool) {
        *self.paused.borrow_mut() = on;
    }

    pub fn receive(&self) -> Option<(String, Option<Done>)> {
        let mut desks = self.desks.borrow_mut();
        let mut found = None;
        for (desk, given) in desks.iter_mut() {
            match desk.receive().map(|p| p.0) {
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
        if *self.paused.borrow() {
            return found;
        }
        if *self.in_place.borrow() {
            return self.draw_in_place();
        }
        // Everyone gets one before anyone gets a second.
        for n in 1..=AHEAD {
            for (desk, given) in desks.iter_mut().filter(|(_, g)| g.len() < n) {
                if let Some(w) = self.next() {
                    desk.send(&w.job, None);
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
        let w = self.next()?;
        Some((w.key, paint(&w.job, None)))
    }

    /// What came into view last goes first, in reading order.
    fn next(&self) -> Option<Waiting> {
        let mut jobs = self.jobs.borrow_mut();
        let i = (0..jobs.len()).min_by_key(|&i| (Reverse(jobs[i].frame), i))?;
        Some(jobs.remove(i))
    }
}
