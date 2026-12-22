//! Work that takes longer than a frame.
//!
//! On the desktop it runs on a thread of its own, in the browser in a web worker.

use crate::errand::Errand;
use eframe::egui;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// Told to the work, asked by the interface.
#[derive(Clone)]
pub struct Progress {
    /// Thousandths.
    done: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    ctx: egui::Context,
}

impl Progress {
    fn new(ctx: &egui::Context) -> Progress {
        Progress { done: Arc::default(), stop: Arc::default(), ctx: ctx.clone() }
    }

    /// Reports how much is done, 0..1. An error means that nobody wants the result any more, so
    /// that `progress.set(…)?` ends the work.
    pub fn set(&self, share: f32) -> Result<(), String> {
        self.done.store((share.clamp(0.0, 1.0) * 1000.0) as u32, Ordering::Relaxed);
        self.ctx.request_repaint();
        // The bar is on the page, the work in a worker.
        #[cfg(target_arch = "wasm32")]
        crate::web::page::report(share);
        if self.stop.load(Ordering::Relaxed) { Err("cancelled".into()) } else { Ok(()) }
    }

    /// For work that nobody watches.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn ignored() -> Progress {
        Progress::new(&egui::Context::default())
    }
}

/// Running work. Dropping it cancels.
pub struct Task<T> {
    result: Receiver<Result<T, String>>,
    progress: Progress,
    #[cfg(target_arch = "wasm32")]
    ticket: crate::web::errand::Ticket,
}

impl<T: Send + 'static> Task<T> {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn send<E: Errand<Result = T>>(ctx: &egui::Context, errand: E) -> Task<T> {
        Task::start(ctx, move |p| errand.run(p))
    }

    #[cfg(target_arch = "wasm32")]
    pub fn send<E: Errand<Result = T>>(ctx: &egui::Context, errand: E) -> Task<T> {
        let (tx, result) = channel();
        let progress = Progress::new(ctx);
        let ticket = crate::web::errand::send(errand, progress.clone(), move |r| {
            let _ = tx.send(r);
        });
        Task { result, progress, ticket }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn start(ctx: &egui::Context, work: impl FnOnce(&Progress) -> Result<T, String> + Send + 'static) -> Task<T> {
        let (tx, result) = channel();
        let progress = Progress::new(ctx);
        let p = progress.clone();
        let run = move || {
            // A bug in one job must not take the program down.
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&p)));
            let _ = tx.send(caught.unwrap_or_else(|_| Err("something went wrong while drawing; please try other settings".into())));
            p.ctx.request_repaint();
        };
        // Deeply nested designs recurse in the SVG parser.
        std::thread::Builder::new().name("work".into()).stack_size(16 << 20).spawn(run).expect("can start a thread");
        Task { result, progress }
    }

    /// The result, once.
    pub fn poll(&self) -> Option<Result<T, String>> {
        match self.result.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("the work stopped unexpectedly".into())),
        }
    }

    pub fn progress(&self) -> f32 {
        self.progress.done.load(Ordering::Relaxed) as f32 / 1000.0
    }

    fn cancel(&self) {
        self.progress.stop.store(true, Ordering::Relaxed);
        #[cfg(target_arch = "wasm32")]
        self.ticket.cancel();
    }
}

impl<T> Drop for Task<T> {
    fn drop(&mut self) {
        self.progress.stop.store(true, Ordering::Relaxed);
    }
}

/// Keeps something up to date with its settings: one job at a time, always the newest settings
/// next.
pub struct Latest<K, T> {
    /// Settings of the last finished job.
    done: Option<K>,
    running: Option<(K, Task<T>)>,
}

impl<K, T> Default for Latest<K, T> {
    fn default() -> Self {
        Latest { done: None, running: None }
    }
}

impl<K: PartialEq, T: Send + 'static> Latest<K, T> {
    /// Starts work for `key` if needed. Returns each new result once; results for older settings
    /// come through too, since they are better than nothing while a slider moves.
    pub fn update<E: Errand<Result = T>>(&mut self, ctx: &egui::Context, key: K, errand: impl FnOnce() -> E) -> Option<Result<T, String>> {
        let mut out = None;
        if let Some((k, task)) = &self.running {
            if *k != key {
                task.cancel();
            }
            if let Some(r) = task.poll() {
                let (k, _) = self.running.take().expect("is running");
                let current = k == key;
                self.done = Some(k);
                // The error of a cancelled job says nothing about the design.
                out = Some(r).filter(|r| current || r.is_ok());
            }
        }
        if self.running.is_none() && self.done.as_ref() != Some(&key) {
            self.running = Some((key, Task::send(ctx, errand())));
        }
        out
    }

    /// The last result is for `key`.
    pub fn is_ready(&self, key: &K) -> bool {
        self.done.as_ref() == Some(key)
    }

    pub fn is_busy(&self) -> bool {
        self.running.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errand::Facts;

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Say(i32);

    impl Errand for Say {
        const NAME: &'static str = "say";
        type Result = Facts<i32>;

        fn run(self, _: &Progress) -> Result<Facts<i32>, String> {
            Ok(Facts(self.0))
        }
    }

    fn wait<T: Send + 'static>(t: &Task<T>) -> Result<T, String> {
        loop {
            if let Some(r) = t.poll() {
                return r;
            }
            std::thread::yield_now();
        }
    }

    #[test]
    fn results_errors_and_panics_arrive() {
        let ctx = egui::Context::default();
        assert_eq!(wait(&Task::start(&ctx, |p| p.set(1.0).map(|_| 7))), Ok(7));
        assert!(wait::<()>(&Task::start(&ctx, |_| Err("no".into()))).is_err());
        assert!(wait::<()>(&Task::start(&ctx, |_| panic!("on purpose"))).unwrap_err().contains("went wrong"));
    }

    #[test]
    fn dropping_cancels() {
        let ctx = egui::Context::default();
        let (tx, rx) = channel();
        let t = Task::<()>::start(&ctx, move |p| loop {
            if let Err(e) = p.set(0.5) {
                let _ = tx.send(());
                return Err(e);
            }
        });
        drop(t);
        assert!(rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok());
    }

    #[test]
    fn latest_settles_on_the_newest_settings() {
        let ctx = egui::Context::default();
        let mut l = Latest::default();
        let mut last = None;
        for key in 0..50 {
            last = l.update(&ctx, key, || Say(key)).or(last);
        }
        while l.is_busy() {
            last = l.update(&ctx, 49, || Say(49)).or(last);
        }
        assert_eq!(last, Some(Ok(Facts(49))));
        assert!(l.update(&ctx, 49, || Say(0)).is_none() && !l.is_busy());
    }
}
