//! Web workers that draw for the canvas: the browser's stand-in for `preview/lane.rs`.

use super::worker::{Desk, Post};
use super::{egui, Done, Order};
use crate::web::page;
use std::cell::RefCell;

/// Milliseconds after which a picture nobody wants any more is given up, since a new worker costs
/// time as well.
const PATIENCE: f64 = 1500.0;

pub struct Answer {
    pub ticket: u64,
    pub done: Option<Done>,
    /// Milliseconds it took.
    pub ms: f64,
}

/// Draws one picture after the other.
pub struct Lane {
    ctx: egui::Context,
    sharp: bool,
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    /// Hired for the first order.
    desk: Option<Desk>,
    running: Option<(u64, Order, f64)>,
    /// There are no workers here.
    in_place: bool,
}

impl Lane {
    /// `sharp`: for the pictures that take longer.
    pub fn new(ctx: egui::Context, sharp: bool) -> Lane {
        Lane { ctx, sharp, state: RefCell::default() }
    }

    pub fn is_busy(&self) -> bool {
        self.state.borrow().running.is_some()
    }

    /// Whether the picture has taken so long that a new order may take its place.
    pub fn is_slow(&self) -> bool {
        let s = self.state.borrow();
        !s.in_place && s.running.as_ref().is_some_and(|r| page::now() - r.2 > PATIENCE)
    }

    pub fn start(&self, ticket: u64, order: Order) {
        let s = &mut *self.state.borrow_mut();
        if !s.in_place {
            let desk = s.desk.get_or_insert_with(|| Desk::new(&self.ctx));
            if s.running.is_some() {
                desk.restart();
            }
            desk.send(&order.job, order.rows.clone());
        } else {
            self.ctx.request_repaint();
        }
        s.running = Some((ticket, order, page::now()));
    }

    pub fn receive(&self) -> Option<Answer> {
        let s = &mut *self.state.borrow_mut();
        if s.in_place {
            // Only quick pictures while the pointer is down.
            if self.sharp && self.ctx.input(|i| i.pointer.any_down()) {
                return None;
            }
            let (ticket, order, _) = s.running.take()?;
            let start = page::now();
            let done = super::worker::paint(&order.job, order.rows);
            page::ready();
            return Some(Answer { ticket, done, ms: page::now() - start });
        }
        let (post, at) = s.desk.as_ref()?.receive()?;
        match post {
            Post::Done(done) => {
                let (ticket, _, since) = s.running.take()?;
                page::ready();
                Some(Answer { ticket, done, ms: at - since })
            }
            Post::Closed => {
                (s.in_place, s.desk) = (true, None);
                self.ctx.request_repaint();
                None
            }
        }
    }
}
