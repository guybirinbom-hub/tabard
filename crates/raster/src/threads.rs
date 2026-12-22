//! Work done on several cores at once where there are any to spare.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

/// How many cores drawing takes. One stays free for the interface, and web pages have only one.
pub(crate) fn count() -> usize {
    if cfg!(target_arch = "wasm32") {
        return 1;
    }
    static COUNT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *COUNT.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1)).clamp(1, 8))
}

/// Does all jobs, the first ones first, and gives the results in the same order.
pub(crate) fn each<T: Send, R: Send>(jobs: Vec<T>, threads: usize, work: impl Fn(T) -> R + Sync) -> Vec<R> {
    let threads = threads.min(jobs.len());
    if threads <= 1 {
        return jobs.into_iter().map(work).collect();
    }
    let jobs: Vec<Mutex<(Option<T>, Option<R>)>> = jobs.into_iter().map(|j| Mutex::new((Some(j), None))).collect();
    let next = AtomicUsize::new(0);
    let take = || {
        while let Some(slot) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let job = slot.lock().unwrap_or_else(PoisonError::into_inner).0.take();
            let done = job.map(&work);
            slot.lock().unwrap_or_else(PoisonError::into_inner).1 = done;
        }
    };
    std::thread::scope(|s| {
        for _ in 1..threads {
            s.spawn(take);
        }
        take();
    });
    jobs.into_iter().filter_map(|j| j.into_inner().unwrap_or_else(PoisonError::into_inner).1).collect()
}
