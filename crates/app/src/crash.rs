//! What the user sees and keeps when the program cannot start or breaks off.
//!
//! On Windows there is no console, so without this the window would just be gone.

use crate::platform::write_whole;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tabard_core::Document;

/// Since when there is a window with the app in it.
static STARTED: OnceLock<Instant> = OnceLock::new();
/// A crash this soon after the start may be due to the design that came back.
const SOON: Duration = Duration::from_secs(30);

const NO_GRAPHICS: &str = "Tabard cannot open its window, because this computer offers it no way to draw (OpenGL 2 or newer).\n\nA new driver for the graphics card usually helps. You find it on the website of its maker: Intel, NVIDIA or AMD.";

fn file(name: &str) -> Option<PathBuf> {
    Some(eframe::storage_dir("tabard")?.join(name))
}

/// Runs the program and says so if it does not end well. True if it did.
pub fn guard(run: impl FnOnce() -> eframe::Result) -> bool {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        usual(info);
        // Other threads catch their own.
        if std::thread::current().name() == Some("main") {
            let text = format!("Tabard {} on {}\n{info}\n\n{}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::backtrace::Backtrace::force_capture());
            if let Some(f) = file("crash.txt") {
                let _ = write_whole(&f, text.as_bytes());
            }
        }
    }));
    let cause = match catch_unwind(AssertUnwindSafe(run)) {
        Ok(Ok(())) => return true,
        Ok(Err(e)) => e.to_string(),
        Err(p) => p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(),
    };
    let text = match STARTED.get() {
        None => format!("{NO_GRAPHICS}\n\nWhat went wrong: {cause}"),
        Some(_) => {
            let report = file("crash.txt").filter(|f| f.exists()).map(|f| format!("\n\nIf it happens again, please pass this file on:\n{}", f.display()));
            format!("Something went wrong and Tabard had to close. Sorry about that!\n\nYour design is safe. You find it when you next start Tabard.{}", report.unwrap_or_default())
        }
    };
    eprintln!("{text}");
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Tabard").set_description(text).show();
    false
}

/// The app is there.
pub fn started() {
    let _ = STARTED.set(Instant::now());
}

/// Does the work of a frame. If that fails, the design is written down before the program ends.
pub fn rescuing<T>(app: &mut T, frame: impl FnOnce(&mut T), design: impl FnOnce(&T) -> &Document) {
    if let Err(p) = catch_unwind(AssertUnwindSafe(|| frame(app))) {
        let soon = STARTED.get().is_some_and(|t| t.elapsed() < SOON);
        if let Some(f) = file(if soon { SUSPECT } else { RESCUED }) {
            let _ = write_whole(&f, design(app).to_json().as_bytes());
        }
        resume_unwind(p);
    }
}

const RESCUED: &str = "rescued.tabard";
/// Written instead if the program had only just started.
const SUSPECT: &str = "suspect.tabard";

/// The design that was open when the program broke off. True if it may be the cause and had better
/// not be opened by itself. Such a one waits until there is no other window, as only the first keeps
/// a list of designs. If there are two, the other is for the next start.
pub fn take_rescued(alone: bool) -> Option<(Document, bool)> {
    let take = |name, suspect| {
        let f = file(name)?;
        let doc = std::fs::read_to_string(&f).ok().and_then(|t| Document::from_json(&t).ok());
        let _ = std::fs::remove_file(f);
        Some((doc?, suspect))
    };
    alone.then(|| take(SUSPECT, true)).flatten().or_else(|| take(RESCUED, false))
}
