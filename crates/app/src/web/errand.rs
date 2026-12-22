//! Carries errands to web workers and back.

use super::page;
use crate::errand::{perform_by_name, Errand, Freight};
use crate::task::Progress;
use std::cell::RefCell;
use std::collections::VecDeque;
use wasm_bindgen::prelude::*;

/// Called by `web/worker.js`. The result is bytes, or a reason in plain words.
#[wasm_bindgen]
pub fn errand(name: &str, order: &str) -> Result<Vec<u8>, String> {
    perform_by_name(name, order, &Progress::ignored())
}

#[wasm_bindgen]
extern "C" {
    /// A worker, looked after by `web/tabard.js`.
    type Runner;
    #[wasm_bindgen(js_namespace = tabard, js_name = hire)]
    fn hire(answer: &Closure<dyn FnMut(Answer)>) -> Runner;
    #[wasm_bindgen(method)]
    fn send(this: &Runner, order: String, name: &str);
    #[wasm_bindgen(method)]
    fn restart(this: &Runner);

    type Answer;
    /// The browser allows no workers.
    #[wasm_bindgen(method, getter)]
    fn unavailable(this: &Answer) -> bool;
    /// Not finished, but this far.
    #[wasm_bindgen(method, getter)]
    fn progress(this: &Answer) -> Option<f32>;
    #[wasm_bindgen(method, getter)]
    fn freight(this: &Answer) -> Option<Vec<u8>>;
    #[wasm_bindgen(method, getter)]
    fn reason(this: &Answer) -> Option<String>;
}

const BROKEN: &str = "something went wrong while drawing; please try other settings";
/// Workers for errands. A second one keeps the view alive while a long film is made.
const RUNNERS: usize = 2;
/// Milliseconds that unwanted work may go on, since a new worker costs time as well.
const PATIENCE: f64 = 600.0;

struct Order {
    id: u64,
    name: &'static str,
    text: String,
    progress: Progress,
    deliver: Box<dyn FnOnce(Result<Vec<u8>, String>)>,
}

struct Desk {
    runner: Runner,
    /// With the time it was begun.
    order: Option<(Order, f64)>,
    _listener: Closure<dyn FnMut(Answer)>,
}

#[derive(Default)]
struct Office {
    last_id: u64,
    waiting: VecDeque<Order>,
    desks: Vec<Desk>,
    in_place: bool,
}

thread_local! {
    static OFFICE: RefCell<Office> = RefCell::default();
}

impl Office {
    fn hand_out(&mut self) {
        while !self.waiting.is_empty() {
            let free = self.desks.iter().position(|d| d.order.is_none());
            let i = match free {
                Some(i) => i,
                None if self.desks.len() < RUNNERS => {
                    let i = self.desks.len();
                    let listener = Closure::new(move |a| receive(i, a));
                    self.desks.push(Desk { runner: hire(&listener), order: None, _listener: listener });
                    i
                }
                None => return,
            };
            let Some(order) = self.waiting.pop_front() else { return };
            self.desks[i].runner.send(order.text.clone(), order.name);
            self.desks[i].order = Some((order, page::now()));
        }
    }

    /// Calls off an order that is waiting, or that has run for longer than `patience`.
    fn call_off(&mut self, id: u64, patience: f64) -> Option<Order> {
        if let Some(i) = self.waiting.iter().position(|o| o.id == id) {
            return self.waiting.remove(i);
        }
        let desk = self.desks.iter_mut().find(|d| d.order.as_ref().is_some_and(|(o, since)| o.id == id && page::now() - since >= patience))?;
        desk.runner.restart();
        desk.order.take().map(|o| o.0)
    }
}

/// An answer from the worker at desk `i`.
fn receive(i: usize, a: Answer) {
    if a.unavailable() {
        return close();
    }
    let order = OFFICE.with_borrow_mut(|office| {
        let order = &mut office.desks.get_mut(i)?.order;
        if let Some(share) = a.progress() {
            if let Some((o, _)) = order {
                let _ = o.progress.set(share);
            }
            return None;
        }
        let order = order.take()?.0;
        office.hand_out();
        Some(order)
    });
    if let Some(order) = order {
        finish(order, a.freight().ok_or_else(|| a.reason().unwrap_or_else(|| BROKEN.into())));
    }
}

/// There are no workers: from now on everything is done in place.
fn close() {
    let left: Vec<Order> = OFFICE.with_borrow_mut(|o| {
        o.in_place = true;
        let begun = o.desks.iter_mut().filter_map(|d| d.order.take()).map(|x| x.0);
        begun.chain(o.waiting.drain(..)).collect()
    });
    left.into_iter().for_each(perform_here);
}

fn perform_here(order: Order) {
    let result = perform_by_name(order.name, &order.text, &order.progress);
    finish(order, result);
}

fn finish(order: Order, result: Result<Vec<u8>, String>) {
    let Order { progress, deliver, .. } = order;
    deliver(result);
    // Wakes the interface.
    let _ = progress.set(1.0);
}

/// Keeps an order alive.
pub struct Ticket(u64);

impl Ticket {
    /// The result is out of date, so the worker need not finish if that takes long.
    pub fn cancel(&self) {
        // Called from the interface and never while an answer is received, so nothing is borrowed.
        if let Some(order) = OFFICE.with_borrow_mut(|o| o.call_off(self.0, PATIENCE)) {
            finish(order, Err("cancelled".into()));
        }
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        OFFICE.with_borrow_mut(|o| {
            if o.call_off(self.0, 0.0).is_some() {
                o.hand_out();
            }
        });
    }
}

pub fn send<E: Errand>(errand: E, progress: Progress, deliver: impl FnOnce(Result<E::Result, String>) + 'static) -> Ticket {
    let text = serde_json::to_string(&errand).unwrap_or_default();
    let deliver = move |r: Result<Vec<u8>, String>| {
        deliver(r.and_then(|bytes| E::Result::unload(&mut bytes.as_slice()).ok_or_else(|| BROKEN.into())));
    };
    let mut order = Order { id: 0, name: E::NAME, text, progress, deliver: Box::new(deliver) };
    let left = OFFICE.with_borrow_mut(|o| {
        o.last_id += 1;
        order.id = o.last_id;
        let id = order.id;
        if o.in_place {
            return (id, Some(order));
        }
        o.waiting.push_back(order);
        o.hand_out();
        (id, None)
    });
    let (id, here) = left;
    if let Some(order) = here {
        perform_here(order);
    }
    Ticket(id)
}
