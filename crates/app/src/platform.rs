//! Opening and saving files, on the desktop and in the browser.

use eframe::egui;
use std::sync::Arc;
use std::sync::mpsc::{channel, Receiver, Sender};

pub enum Event {
    Opened { name: String, data: Vec<u8> },
    /// `design`: it was the design file itself, not an export.
    Saved { design: bool, name: String },
    Failed(String),
}

/// File dialogs never block the interface: results arrive later through [`Files::poll`].
pub struct Files {
    tx: Sender<Event>,
    rx: Receiver<Event>,
    ctx: egui::Context,
}

/// `tabard FILE` opens the file, as does "Open with" on the desktop.
#[cfg(not(target_arch = "wasm32"))]
fn open_argument(tx: &Sender<Event>) {
    let Some(path) = std::env::args_os().nth(1).map(std::path::PathBuf::from) else { return };
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let _ = tx.send(match std::fs::read(&path) {
        Ok(data) => Event::Opened { name, data },
        Err(e) => Event::Failed(format!("Could not read {name}: {e}")),
    });
}

impl Files {
    pub fn new(ctx: egui::Context) -> Files {
        let (tx, rx) = channel();
        #[cfg(not(target_arch = "wasm32"))]
        open_argument(&tx);
        Files { tx, rx, ctx }
    }

    pub fn poll(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }

    /// Shows a dialog to open a design or SVG.
    pub fn open(&self) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        run(async move {
            let file = rfd::AsyncFileDialog::new().add_filter("Designs and artwork", &["tabard", "json", "svg", "png", "jpg", "jpeg", "webp", "gif"]).pick_file().await;
            if let Some(f) = file {
                let _ = tx.send(Event::Opened { name: f.file_name(), data: f.read().await });
                ctx.request_repaint();
            }
        });
    }

    /// Reads a file dropped on the window.
    pub fn read(&self, file: Arc<dyn egui::DroppedFile + Send + Sync>) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        let task = move || async move {
            let name = file.path().file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            #[cfg(target_arch = "wasm32")]
            let data = file.bytes_async().await;
            #[cfg(not(target_arch = "wasm32"))]
            let data = file.bytes();
            let e = match data {
                Ok(data) => Event::Opened { name, data },
                Err(e) => Event::Failed(format!("Could not read {name}: {e}")),
            };
            let _ = tx.send(e);
            ctx.request_repaint();
        };
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || pollster::block_on(task()));
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(task());
    }

    /// Asks where to save (desktop) or starts a download (browser).
    pub fn save(&self, name: String, data: Vec<u8>, design: bool) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        run(async move {
            let file = rfd::AsyncFileDialog::new().set_file_name(&name).save_file().await;
            if let Some(f) = file {
                let e = match f.write(&data).await {
                    Ok(()) => Event::Saved { design, name: f.file_name() },
                    Err(e) => Event::Failed(format!("Could not save {name}: {e}")),
                };
                let _ = tx.send(e);
                ctx.request_repaint();
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn run(f: impl std::future::Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || pollster::block_on(f));
}

#[cfg(target_arch = "wasm32")]
fn run(f: impl std::future::Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(f);
}

/// Safe file name from a design's name.
pub fn file_name(name: &str, extension: &str) -> String {
    let mut s: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).take(80).collect();
    if s.trim().is_empty() {
        s = "design".into();
    }
    format!("{}.{extension}", s.trim())
}
