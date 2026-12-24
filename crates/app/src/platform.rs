//! Opening and saving files, on the desktop and in the browser.

#[cfg(target_arch = "wasm32")]
use crate::web::dialog as rfd;
use eframe::egui;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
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
    /// The design could not be written to its own file. `text` says so.
    #[cfg(not(target_arch = "wasm32"))]
    NotSaved { path: PathBuf, text: String },
}

/// File dialogs never block the interface: results arrive later through [`Files::poll`].
pub struct Files {
    tx: Sender<Event>,
    rx: Receiver<Event>,
    ctx: egui::Context,
    /// Files on their way out. In a browser that may take as long as its question is not answered.
    saving: Arc<AtomicUsize>,
    /// What every dialog starts from.
    dialog: rfd::AsyncFileDialog,
}

impl Files {
    pub fn new(ctx: egui::Context) -> Files {
        let (tx, rx) = channel();
        Files { tx, rx, ctx, saving: Arc::default(), dialog: rfd::AsyncFileDialog::new() }
    }

    /// Keeps the dialogs in front of the window. Otherwise a click beside one hides it, and it
    /// seems as if nothing had happened.
    #[cfg(windows)]
    pub fn over(self, window: &eframe::CreationContext<'_>) -> Files {
        Files { dialog: self.dialog.set_parent(window), ..self }
    }

    pub fn poll(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }

    pub fn is_saving(&self) -> bool {
        self.saving.load(Ordering::Relaxed) > 0
    }

    /// Shows a dialog to open a design or SVG.
    pub fn open(&self) {
        let (tx, ctx, dialog) = (self.tx.clone(), self.ctx.clone(), self.dialog.clone());
        run(async move {
            let clock = Clock::start();
            let file = dialog.add_filter("Designs and artwork", &["tabard", "json", "svg", "png", "jpg", "jpeg", "webp", "gif"]).pick_file().await;
            let e = match file {
                Some(f) => match read(&f).await {
                    Ok(data) => Event::Opened { name: f.file_name(), data, path: path_of(&f) },
                    Err(e) => Event::Failed(format!("Could not open {}: {e}", f.file_name())),
                },
                None if clock.at_once() => Event::Failed(NO_DIALOG.into()),
                None => return,
            };
            let _ = tx.send(e);
            ctx.request_repaint();
        });
    }

    /// Shows a dialog for one particular purpose; name and content arrive on the returned channel.
    pub fn pick(&self, what: &'static str, extensions: &'static [&'static str]) -> Receiver<(String, Vec<u8>)> {
        let (tx, rx) = channel();
        let (events, ctx, dialog) = (self.tx.clone(), self.ctx.clone(), self.dialog.clone());
        run(async move {
            let clock = Clock::start();
            match dialog.add_filter(what, extensions).pick_file().await {
                Some(f) => match read(&f).await {
                    Ok(data) => drop(tx.send((f.file_name(), data))),
                    Err(e) => drop(events.send(Event::Failed(format!("Could not open {}: {e}", f.file_name())))),
                },
                None if clock.at_once() => drop(events.send(Event::Failed(NO_DIALOG.into()))),
                None => return,
            }
            ctx.request_repaint();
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
                Err(e) => Event::Failed(format!("Could not open {name}: {}", why(&e))),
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
        let (tx, ctx, saving) = (self.tx.clone(), self.ctx.clone(), self.saving.clone());
        let mut dialog = self.dialog.clone().set_file_name(&name);
        run(async move {
            let clock = Clock::start();
            if design {
                dialog = dialog.add_filter("Tabard designs", &["tabard"]);
            }
            let file = dialog.save_file().await.map(|f| with_extension(f, &name));
            let e = match file {
                Some(f) => {
                    saving.fetch_add(1, Ordering::Relaxed);
                    ctx.request_repaint();
                    let written = write(&f, &data).await;
                    saving.fetch_sub(1, Ordering::Relaxed);
                    match written {
                        Ok(()) => Event::Saved { design, name: f.file_name(), path: path_of(&f) },
                        // Browsers ask only now. A no is no error.
                        Err(e) if e == "declined" => match design {
                            true => Event::Cancelled,
                            false => return ctx.request_repaint(),
                        },
                        Err(e) => Event::Failed(format!("Could not save {}: {e}", f.file_name())),
                    }
                }
                None if clock.at_once() => Event::Failed(NO_DIALOG.into()),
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
            let e = match write_whole(&path, &data) {
                Ok(()) => Event::Saved { design: true, name, path: Some(path) },
                Err(e) => Event::NotSaved { path, text: format!("Could not save {name}: {}", why(&e)) },
            };
            let _ = tx.send(e);
            ctx.request_repaint();
        });
    }
}

const NO_DIALOG: &str = "Your system did not show a window for choosing files. On Linux, install “xdg-desktop-portal” or “zenity”.";

/// Tells a dialog that was closed from one that never appeared, which `rfd` reports alike.
#[cfg(not(target_arch = "wasm32"))]
struct Clock(std::time::Instant);

#[cfg(not(target_arch = "wasm32"))]
impl Clock {
    fn start() -> Clock {
        Clock(std::time::Instant::now())
    }

    /// Faster than anybody can close a window.
    fn at_once(&self) -> bool {
        self.0.elapsed().as_millis() < 200
    }
}

/// Browsers always show their dialog.
#[cfg(target_arch = "wasm32")]
struct Clock;

#[cfg(target_arch = "wasm32")]
impl Clock {
    fn start() -> Clock {
        Clock
    }

    fn at_once(&self) -> bool {
        false
    }
}

/// Unlike the handle's own `read`, this does not panic when the file cannot be read.
#[cfg(not(target_arch = "wasm32"))]
async fn read(f: &rfd::FileHandle) -> Result<Vec<u8>, String> {
    std::fs::read(f.path()).map_err(|e| why(&e))
}

#[cfg(target_arch = "wasm32")]
async fn read(f: &rfd::FileHandle) -> Result<Vec<u8>, String> {
    Ok(f.read().await)
}

#[cfg(not(target_arch = "wasm32"))]
async fn write(f: &rfd::FileHandle, data: &[u8]) -> Result<(), String> {
    write_whole(f.path(), data).map_err(|e| why(&e))
}

#[cfg(target_arch = "wasm32")]
async fn write(f: &rfd::FileHandle, data: &[u8]) -> Result<(), String> {
    f.write(data).await
}

/// Writes a file so that an interruption or a full disk leaves the old one as it was.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_whole(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::{ErrorKind, Write};
    // Two at once would share the temporary file.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turn = ONE.lock().unwrap_or_else(|e| e.into_inner());
    // A link stays one: what it leads to is replaced.
    let path = &path.canonicalize().unwrap_or_else(|_| path.into());
    let old = std::fs::metadata(path).ok().map(|m| m.permissions());
    if old.as_ref().is_some_and(|p| p.readonly()) {
        return Err(ErrorKind::PermissionDenied.into());
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".part");
    let part = path.with_file_name(name);
    let mut file = match std::fs::File::create(&part) {
        Ok(f) => f,
        // The folder takes no new files, but the old one may still be changed.
        Err(e) if e.kind() == ErrorKind::PermissionDenied && old.is_some() => return std::fs::write(path, data),
        Err(e) => return Err(e),
    };
    let done = file
        .write_all(data)
        .and_then(|()| file.sync_all())
        .and_then(|()| old.map_or(Ok(()), |p| file.set_permissions(p)))
        .and_then(|()| {
            drop(file);
            take_place(&part, path, data)
        });
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// Puts the new file where the old one is.
#[cfg(not(any(target_arch = "wasm32", windows)))]
fn take_place(new: &std::path::Path, old: &std::path::Path, _: &[u8]) -> std::io::Result<()> {
    std::fs::rename(new, old)
}

/// Windows refuses that while a virus scanner, a preview or a cloud folder looks at the old one.
/// Mostly this is over in a moment, and if not, the file may still be written to.
#[cfg(windows)]
fn take_place(new: &std::path::Path, old: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    for wait in [10, 50, 200, 500] {
        match std::fs::rename(new, old) {
            Ok(()) => return Ok(()),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(wait)),
        }
    }
    std::fs::rename(new, old).or_else(|_| {
        std::fs::write(old, data)?;
        let _ = std::fs::remove_file(new);
        Ok(())
    })
}

/// What went wrong with a file, in plain words.
#[cfg(not(target_arch = "wasm32"))]
fn why(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    // Windows: locked by another program.
    if cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33)) {
        return "another program is using it.".into();
    }
    match e.kind() {
        NotFound => "it is not there any more.".into(),
        PermissionDenied | ReadOnlyFilesystem => "you have no permission for that.".into(),
        StorageFull | QuotaExceeded => "the disk is full.".into(),
        _ => e.to_string(),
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
    match with_ending(f.path(), name) {
        Some(longer) if !longer.exists() => longer.into(),
        _ => f,
    }
}

/// The path with the ending of `name`, unless it has one. "St. Andrew" and "Version 1.2" have none.
#[cfg(not(target_arch = "wasm32"))]
fn with_ending(path: &std::path::Path, name: &str) -> Option<PathBuf> {
    let ending = std::path::Path::new(name).extension()?;
    let is_ending = |e: &str| e.chars().all(char::is_alphanumeric) && e.contains(char::is_alphabetic);
    if path.extension().is_some_and(|e| is_ending(&e.to_string_lossy())) {
        return None;
    }
    let mut longer = path.as_os_str().to_owned();
    longer.push(".");
    longer.push(ending);
    Some(longer.into())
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
    let mut s: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_,'&()!".contains(c) { c } else { '_' }).take(80).collect();
    if s.trim().is_empty() {
        s = "design".into();
    }
    // Windows keeps these names for itself, whatever the ending.
    let device = s.trim().to_lowercase();
    let numbered = |d: &str| device.strip_prefix(d).is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()));
    if ["con", "prn", "aux", "nul"].contains(&device.as_str()) || numbered("com") || numbered("lpt") {
        s = format!("{}_", s.trim());
    }
    format!("{}.{extension}", s.trim())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn files_are_replaced_whole() {
        let dir = std::env::temp_dir().join(format!("tabard-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.tabard");
        write_whole(&file, b"one").unwrap();
        write_whole(&file, b"two").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"two");
        let mut p = std::fs::metadata(&file).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&file, p).unwrap();
        assert!(write_whole(&file, b"three").is_err());
        assert!(write_whole(&dir.join("gone/b.tabard"), b"one").is_err());
        std::thread::scope(|s| {
            for i in 0..20 {
                let other = dir.join("b.tabard");
                s.spawn(move || write_whole(&other, &[b'0' + i; 100]).unwrap());
            }
        });
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn designs_have_names_that_windows_takes() {
        assert_eq!(file_name("Nul", "tabard"), "Nul_.tabard");
        assert_eq!(file_name("com1", "png"), "com1_.png");
        assert_eq!(file_name(" Герб: Сокол? ", "tabard"), "Герб_ Сокол_.tabard");
        assert_eq!(file_name("Azure, Smith & Sons' lion (2)", "png"), "Azure, Smith & Sons' lion (2).png");
        assert_eq!((file_name("Com", "tabard"), file_name("", "tabard")), ("Com.tabard".into(), "design.tabard".into()));
    }

    #[test]
    fn typed_names_get_an_ending() {
        let end = |typed: &str| with_ending(std::path::Path::new(typed), "arms.tabard").map(|p| p.to_string_lossy().into_owned());
        assert_eq!(end("/a.b/lion").as_deref(), Some("/a.b/lion.tabard"));
        assert_eq!(end("St. Andrew").as_deref(), Some("St. Andrew.tabard"));
        assert_eq!(end("Version 1.2").as_deref(), Some("Version 1.2.tabard"));
        assert_eq!((end("lion.tabard"), end("lion.json")), (None, None));
    }
}
