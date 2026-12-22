//! Opening and saving files, on the desktop and in the browser.

#[cfg(target_arch = "wasm32")]
use crate::web::dialog as rfd;
use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{channel, Receiver, Sender};

pub enum Event {
    /// `path` is known on the desktop, for saving in place later.
    Opened { name: String, data: Vec<u8>, path: Option<PathBuf> },
    /// `design`: it was the design file itself, not an export.
    Saved { design: bool, name: String, path: Option<PathBuf> },
    /// The dialog for saving the design was closed without choosing.
    Cancelled,
    Failed(String),
}

/// File dialogs never block the interface: results arrive later through [`Files::poll`].
pub struct Files {
    tx: Sender<Event>,
    rx: Receiver<Event>,
    ctx: egui::Context,
}

impl Files {
    pub fn new(ctx: egui::Context) -> Files {
        let (tx, rx) = channel();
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
                let _ = tx.send(Event::Opened { name: f.file_name(), data: f.read().await, path: path_of(&f) });
                ctx.request_repaint();
            }
        });
    }

    /// Shows a dialog for one particular purpose; name and content arrive on the returned channel.
    pub fn pick(&self, what: &'static str, extensions: &'static [&'static str]) -> Receiver<(String, Vec<u8>)> {
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        run(async move {
            if let Some(f) = rfd::AsyncFileDialog::new().add_filter(what, extensions).pick_file().await {
                let _ = tx.send((f.file_name(), f.read().await));
                ctx.request_repaint();
            }
        });
        rx
    }

    /// Reads a file whose place is known.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_path(&self, path: std::path::PathBuf) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let e = match std::fs::read(&path) {
                Ok(data) => Event::Opened { name, data, path: Some(path) },
                Err(e) => Event::Failed(format!("Could not open {name}: {e}")),
            };
            let _ = tx.send(e);
            ctx.request_repaint();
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
            let path = Some(file.path().to_path_buf()).filter(|p| p.is_absolute());
            let e = match data {
                Ok(data) => Event::Opened { name, data, path },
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
            let mut dialog = rfd::AsyncFileDialog::new().set_file_name(&name);
            if design {
                dialog = dialog.add_filter("Tabard designs", &["tabard"]);
            }
            let file = dialog.save_file().await.map(|f| with_extension(f, &name));
            let e = match file {
                Some(f) => match f.write(&data).await {
                    Ok(()) => Event::Saved { design, name: f.file_name(), path: path_of(&f) },
                    // Browsers ask only now. A no is no error.
                    Err(e) if e.to_string() == "declined" => match design {
                        true => Event::Cancelled,
                        false => return,
                    },
                    Err(e) => Event::Failed(format!("Could not save {name}: {e}")),
                },
                None if design => Event::Cancelled,
                None => return,
            };
            let _ = tx.send(e);
            ctx.request_repaint();
        });
    }

    /// Writes the design to a file whose place is known.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to(&self, path: PathBuf, data: Vec<u8>) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let e = match std::fs::write(&path, data) {
                Ok(()) => Event::Saved { design: true, name, path: Some(path) },
                Err(e) => Event::Failed(format!("Could not save {name}: {e}")),
            };
            let _ = tx.send(e);
            ctx.request_repaint();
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

#[cfg(not(target_arch = "wasm32"))]
fn path_of(f: &rfd::FileHandle) -> Option<PathBuf> {
    Some(f.path().to_path_buf())
}

/// Adds the ending of the suggested name if the user typed none and the result is a new file.
#[cfg(not(target_arch = "wasm32"))]
fn with_extension(f: rfd::FileHandle, name: &str) -> rfd::FileHandle {
    let Some(ending) = std::path::Path::new(name).extension().filter(|_| f.path().extension().is_none()) else { return f };
    let longer = f.path().with_extension(ending);
    if longer.exists() { f } else { longer.into() }
}

#[cfg(target_arch = "wasm32")]
fn with_extension(f: rfd::FileHandle, _: &str) -> rfd::FileHandle {
    f
}

#[cfg(target_arch = "wasm32")]
fn path_of(_: &rfd::FileHandle) -> Option<PathBuf> {
    None
}

/// Title of the window, or of the browser's tab.
#[cfg(not(target_arch = "wasm32"))]
pub fn name_window(ctx: &egui::Context, title: &str) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.into()));
}

#[cfg(target_arch = "wasm32")]
pub fn name_window(_: &egui::Context, title: &str) {
    if let Some(d) = web_sys::window().and_then(|w| w.document()) {
        d.set_title(title);
    }
}

/// Safe file name from a design's name.
pub fn file_name(name: &str, extension: &str) -> String {
    let mut s: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).take(80).collect();
    if s.trim().is_empty() {
        s = "design".into();
    }
    format!("{}.{extension}", s.trim())
}
