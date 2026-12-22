//! Threads that draw for the canvas. The browser has `web/lane.rs` in place of this.

use super::{attempt, spawn, Done, Order, Painter};
use eframe::egui;
use std::cell::Cell;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Instant;

pub struct Answer {
    pub ticket: u64,
    pub done: Option<Done>,
    /// Milliseconds it took.
    pub ms: f64,
}

/// Draws one picture after the other.
pub struct Lane {
    orders: Sender<(u64, Order)>,
    answers: Receiver<Answer>,
    busy: Cell<bool>,
}

impl Lane {
    /// `sharp`: for the pictures that take longer.
    pub fn new(ctx: egui::Context, sharp: bool) -> Lane {
        let (orders, inbox) = channel::<(u64, Order)>();
        let (outbox, answers) = channel();
        spawn(if sharp { "canvas, sharp" } else { "canvas" }, move || {
            let mut painter = Painter::new();
            for (ticket, order) in inbox {
                let start = Instant::now();
                let done = attempt(&mut painter, &order.job, order.rows.clone());
                let answer = Answer { ticket, done, ms: start.elapsed().as_secs_f64() * 1e3 };
                if outbox.send(answer).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
        Lane { orders, answers, busy: Cell::new(false) }
    }

    pub fn is_busy(&self) -> bool {
        self.busy.get()
    }

    /// Whether the picture has taken so long that a new order may take its place. Threads cannot be
    /// stopped.
    pub fn is_slow(&self) -> bool {
        false
    }

    pub fn start(&self, ticket: u64, order: Order) {
        self.busy.set(true);
        let _ = self.orders.send((ticket, order));
    }

    pub fn receive(&self) -> Option<Answer> {
        let answer = self.answers.try_recv().ok()?;
        self.busy.set(false);
        Some(answer)
    }
}
