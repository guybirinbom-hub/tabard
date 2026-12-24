//! The browser version: what the page around the canvas does for the app, and the other way round.
//!
//! The counterpart in JavaScript is `web/tabard.js`, which puts its side in `window.tabard`.

pub mod dialog;
pub mod errand;

use crate::app::App;
use crate::clip;
use crate::studio::Selection;
use eframe::egui::{self, Event, RawInput};
use std::cell::RefCell;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use tabard_core::Layer;
use wasm_bindgen::prelude::*;

/// Services of the page.
pub mod page {
    use super::*;

    #[wasm_bindgen]
    extern "C" {
        /// The first picture is there: the loading screen can go.
        #[wasm_bindgen(js_namespace = tabard)]
        pub fn ready();
        /// Something went wrong for good.
        #[wasm_bindgen(js_namespace = tabard)]
        pub fn failed(message: &str);
        /// "dark", "light", or empty when the page does not say.
        #[wasm_bindgen(js_namespace = tabard)]
        pub fn theme() -> String;
        #[wasm_bindgen(js_namespace = tabard, js_name = setTheme)]
        pub fn set_theme(dark: bool);
        /// Calls back with a name and bytes for pasted files, and with nothing when the theme of
        /// the page has changed.
        #[wasm_bindgen(js_namespace = tabard)]
        pub fn listen(tell: &Closure<dyn FnMut(Option<String>, Option<Vec<u8>>)>);

        /// From a worker: how much of an errand is done. The page itself ignores it.
        #[wasm_bindgen(js_namespace = tabard)]
        pub fn report(share: f32);

        #[wasm_bindgen(js_namespace = tabard, catch)]
        pub async fn pick(accept: &str) -> Result<JsValue, JsValue>;
        /// The name a file will get, since the host of the page accepts only some endings.
        #[wasm_bindgen(js_namespace = tabard, js_name = nameFor)]
        pub fn name_for(name: &str) -> String;
        #[wasm_bindgen(js_namespace = tabard, catch)]
        pub async fn save(name: &str, data: &[u8]) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(js_namespace = performance)]
        pub fn now() -> f64;
    }

    /// A file chosen by the user.
    #[wasm_bindgen]
    extern "C" {
        pub type Picked;
        #[wasm_bindgen(method, getter)]
        pub fn name(this: &Picked) -> String;
        #[wasm_bindgen(method, getter)]
        pub fn data(this: &Picked) -> Vec<u8>;
    }
}

/// Starts the app in the page. The same module also runs in the drawing workers, which have no
/// window and only call the functions exported by `preview::worker` and `errand`.
pub fn start() {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else { return };
    eframe::WebLogger::init(log::LevelFilter::Warn).ok();
    std::panic::set_hook(Box::new(|info| page::failed(&info.to_string())));
    wasm_bindgen_futures::spawn_local(async move {
        let canvas = document.get_element_by_id("tabard").and_then(|c| c.dyn_into::<web_sys::HtmlCanvasElement>().ok());
        let Some(canvas) = canvas else { return page::failed("the page has no canvas") };
        let make: eframe::AppCreator<'static> = Box::new(|cc| Ok(Box::new(Shell::new(cc))));
        if let Err(e) = eframe::WebRunner::new().start(canvas, eframe::WebOptions::default(), make).await {
            page::failed(&e.as_string().unwrap_or_else(|| format!("{e:?}")));
        }
    });
}

/// Seconds between the last change and the copy in the browser's storage.
const SETTLE: f64 = 0.6;

/// Wraps the app with what only a page in a browser needs.
struct Shell {
    app: App,
    pasted: Rc<RefCell<Vec<Pasted>>>,
    /// The layer that was last handed to the system clipboard.
    copied: Vec<Layer>,
    dark: Option<bool>,
    stored: Stored,
    _listener: Closure<dyn FnMut(Option<String>, Option<Vec<u8>>)>,
}

struct Stored {
    doc: tabard_core::Document,
    changed: Option<f64>,
    warned: bool,
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Shell {
        let app = App::new(cc);
        let pasted = Rc::new(RefCell::new(vec![]));
        let (inbox, ctx) = (pasted.clone(), cc.egui_ctx.clone());
        let listener = Closure::new(move |name: Option<String>, data: Option<Vec<u8>>| {
            if let (Some(name), Some(data)) = (name, data) {
                inbox.borrow_mut().push(Pasted { path: name.into(), data });
            }
            ctx.request_repaint();
        });
        page::listen(&listener);
        let stored = Stored { doc: app.studio.doc.clone(), changed: None, warned: false };
        Shell { app, pasted, copied: vec![], dark: None, stored, _listener: listener }
    }

    /// Sorts out pasted text: layers go to the studio's clipboard, drawings and whole designs are
    /// opened like files.
    fn receive_paste(&mut self, input: &mut RawInput) {
        let mut files = vec![];
        input.events.retain(|e| {
            let Event::Paste(text) = e else { return true };
            if let Some(layers) = clip::unpack(text, &mut self.app.studio.doc) {
                self.app.studio.set_clipboard(layers.clone());
                self.copied = layers;
                return true;
            }
            let Some(name) = clip::file_name(text) else { return true };
            files.push(Pasted { path: name.into(), data: text.as_bytes().to_vec() });
            false
        });
        for f in files {
            input.dropped_files.push(Arc::new(f));
        }
    }

    fn send_copy(&mut self, ctx: &egui::Context) {
        let asked = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy | Event::Cut)));
        let again = asked && !ctx.text_edit_focused() && matches!(self.app.studio.selection, Selection::Layer(_));
        let layers = self.app.studio.clipboard();
        if layers.is_empty() {
            return;
        }
        if again || self.copied != layers {
            ctx.copy_text(clip::pack(layers, &self.app.studio.doc));
            self.copied = layers.to_vec();
        }
    }

    /// Browsers close pages without asking, so every finished change is stored soon after.
    fn autosave(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let s = &mut self.stored;
        let now = ctx.input(|i| i.time);
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        if s.doc != self.app.studio.doc {
            s.doc = self.app.studio.doc.clone();
            s.changed = Some(now);
        }
        let Some(since) = s.changed else { return };
        if now - since < SETTLE {
            ctx.request_repaint_after_secs((SETTLE - (now - since)) as f32 + 0.01);
            return;
        }
        s.changed = None;
        if let Some(storage) = frame.storage_mut() {
            eframe::App::save(&mut self.app, storage);
        }
        // Once, until there is room again.
        let fails = !is_stored(&self.stored.doc);
        let warned = std::mem::replace(&mut self.stored.warned, fails);
        if fails && !warned {
            self.app.complain(ctx, "This browser cannot keep a copy of your work here. Save the design as a file before you leave.");
            ctx.request_repaint();
        }
    }
}

/// The storage that belongs to this tab alone and lasts until it is closed.
pub struct OfTab;

impl OfTab {
    fn get(&self) -> Option<web_sys::Storage> {
        web_sys::window()?.session_storage().ok().flatten()
    }
}

impl eframe::Storage for OfTab {
    fn get_string(&self, key: &str) -> Option<String> {
        self.get()?.get_item(key).ok().flatten()
    }

    fn set_string(&mut self, key: &str, value: String) {
        // It may be full. Whoever writes looks whether it is there.
        let _ = self.get().map(|s| s.set_item(key, &value));
    }

    fn remove_string(&mut self, key: &str) {
        let _ = self.get().map(|s| s.remove_item(key));
    }

    fn flush(&mut self) {}
}

/// Whether the browser took the copy: its storage may be switched off or full.
fn is_stored(doc: &tabard_core::Document) -> bool {
    let storage = web_sys::window().and_then(|w| w.local_storage().ok().flatten());
    storage.and_then(|s| s.get_item("autosave").ok().flatten()).is_some_and(|s| s.len() == doc.to_json().len())
}

impl eframe::App for Shell {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut RawInput) {
        match page::theme().as_str() {
            "dark" => input.system_theme = Some(egui::Theme::Dark),
            "light" => input.system_theme = Some(egui::Theme::Light),
            _ => {}
        }
        for f in self.pasted.borrow_mut().drain(..) {
            input.dropped_files.push(Arc::new(f));
        }
        if !ctx.text_edit_focused() {
            self.receive_paste(input);
        }
        eframe::App::raw_input_hook(&mut self.app, ctx, input);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        let ctx = ui.ctx();
        self.send_copy(ctx);
        self.autosave(ctx, frame);
        let dark = ctx.theme() == egui::Theme::Dark;
        if self.dark.replace(dark) != Some(dark) {
            page::set_theme(dark);
        }
    }

    fn auto_save_interval(&self) -> std::time::Duration {
        self.app.auto_save_interval()
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::App::save(&mut self.app, storage);
    }
}

/// Something pasted, passed on as if it had been dropped on the window.
#[derive(Debug)]
struct Pasted {
    path: PathBuf,
    data: Vec<u8>,
}

impl egui::DroppedFile for Pasted {
    fn path(&self) -> &Path {
        &self.path
    }

    fn bytes_async(&self) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + '_>> {
        Box::pin(std::future::ready(Ok(self.data.clone())))
    }
}
