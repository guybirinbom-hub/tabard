//! Window layout, menus, shortcuts and files.

use crate::canvas::{self, Canvas};
use crate::commands::{self, Action, Menu};
use crate::session::{self, Session, Versions};
use crate::settings::{self, Settings};
use crate::{finder, help, inks};
use crate::panels::{self, Tool};
use crate::platform::{self, Files};
use crate::preview::{Preview, Thumbs};
use crate::recent::{self, Recents};
use crate::studio::{new_design, Studio};
use crate::theme::{self, tones};
use crate::widgets::{heading, icon_button_if, primary, Kit};
use crate::icons;
use crate::{library::Library, pen::{self, Pen}};
use eframe::egui::{self, vec2, Frame, Key, Margin, Modifiers, Panel, Rect, RichText, Stroke, ViewportCommand};
use std::path::{Path, PathBuf};
use tabard_core::{externals, Coat, Document, Layer};

pub struct App {
    pub studio: Studio,
    pub preview: Preview,
    pub thumbs: Thumbs,
    pub canvas: Canvas,
    gestures: crate::gestures::Gestures,
    pub styles: crate::styles::State,
    pub files: Files,
    pub tool: Tool,
    pub show_transparency: bool,
    /// State that individual panels keep between frames.
    pub panels: panels::State,
    pub in_use: crate::mockups::State,
    pub vision: crate::vision::State,
    pub recents: Recents,
    pub settings: Settings,
    pub versions: Versions,
    pub dialog: Option<Dialog>,
    /// Tip shown to newcomers.
    pub tour: Option<help::Tour>,
    pub tool_open: bool,
    pub side_open: bool,
    pub places: Places,
    /// Too narrow for both side panels at once.
    narrow: bool,
    pub library: Library,
    pub pen: Pen,
    message: Option<Message>,
    /// What is being written to files of its own, oldest first, and what waits for that.
    saving: Vec<Saving>,
    after_saving: Option<Next>,
    /// Last design that came by [`App::swap`], and whether it is only there to be looked at: not
    /// one of the user's own unless it is changed.
    swapped: Option<(Document, bool)>,
    /// The user has agreed to close the window.
    leaving: bool,
    /// The unsaved design was small enough to be kept among the earlier versions.
    kept_whole: bool,
    #[cfg(not(target_arch = "wasm32"))]
    others: crate::store::Others,
    /// Where the window was when it could last be seen.
    #[cfg(not(target_arch = "wasm32"))]
    window: Option<crate::store::Window>,
    #[cfg(target_arch = "wasm32")]
    tabs: crate::tabs::Tabs,
    title: String,
    /// When the last version was kept.
    kept: u64,
    /// What all windows share, as it was last read or stored by this one.
    known: Known,
    /// Another window has changed the collection, which has to go into this one's storage too.
    adopted: bool,
    /// Another window has changed the settings, and they are not applied yet.
    resettle: bool,
    /// The collection did not fit into the storage, which has been said.
    no_room: bool,
    /// Something this long did not fit into the storage even without the earlier versions.
    too_large: usize,
    /// Something to complain about in the next frame.
    trouble: Option<String>,
    /// A file that is not saved to by itself, as somebody else has changed it. That has been said.
    skipped: Option<PathBuf>,
    /// A file that could not be written, which has been said. Saving to it by itself is still tried,
    /// as a cloud folder or a virus scanner may hold on to it only for a while.
    refused: Option<PathBuf>,
    /// Version of the design in the last safety copy, and the session it was written with.
    copied: Option<(u64, String)>,
    /// The same for the copy that belongs to this browser tab alone.
    in_tab: Option<(u64, String)>,
    /// A text field had the keyboard at the end of the last frame.
    pub was_typing: bool,
}

struct Known {
    library: Library,
    styles: crate::styles::library::Library,
    settings: Settings,
}

/// Window in front of everything else.
pub enum Dialog {
    /// Asks what to do with unsaved work first.
    Leave(Next),
    /// Somebody else has changed the file that the design is to be saved to.
    #[cfg(not(target_arch = "wasm32"))]
    Changed(PathBuf),
    Settings,
    Versions,
    Shortcuts,
    About,
    Find(finder::State),
}

/// What happens after the unsaved design is dealt with.
pub enum Next {
    Open(Box<Opening>),
    /// Goes on with [`App::swap`]: the design, and its number.
    Swap(Box<Document>, u64),
    Close,
}

/// A design on its way to the canvas.
pub struct Opening {
    doc: Document,
    /// Its number, if it has one already.
    design: Option<u64>,
    /// Name of the file it was read from, and the hash of what was in it.
    file: Option<(String, u64)>,
    path: Option<PathBuf>,
}

/// A design on its way to a file.
struct Saving {
    doc: Document,
    design: u64,
    /// Hash of what is written.
    data: u64,
    /// Not known while the user is asked for it.
    path: Option<PathBuf>,
    /// Nobody asked for it, so nothing is said about it.
    quiet: bool,
}

/// Where things were drawn in the last frame, for the tour.
pub struct Places {
    pub canvas: Rect,
    pub rail: Rect,
    pub style: Rect,
    pub finder: Rect,
    /// The design without its margin.
    #[cfg(test)]
    pub design: Rect,
}

struct Message {
    text: String,
    error: bool,
    until: f64,
}

const AUTOSAVE: &str = "autosave";
const SESSION: &str = "session";
const SETTINGS: &str = "settings";
const VERSIONS: &str = "versions";
/// Where the page of an older Tabard put a design away that may have made it stop.
#[cfg(target_arch = "wasm32")]
const SET_ASIDE: &str = "set-aside";

/// Below this width the side panels take turns.
const NARROW: f32 = 1000.0;
/// Below this one even a single panel leaves no canvas to speak of.
const TINY: f32 = 640.0;

/// From this one on the side panels start out wider.
const WIDE: f32 = 2200.0;

/// Seconds of work after which a version is kept.
const VERSION_EVERY: u64 = 600;

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        theme::install(&cc.egui_ctx);
        let stored = |key| cc.storage.and_then(|s| s.get_string(key));
        let settings = Settings::load(stored(SETTINGS));
        settings.apply(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        #[cfg(not(target_arch = "wasm32"))]
        let alone = crate::store::is_alone();
        // In a browser, tabs share what is stored and nothing else.
        #[cfg(target_arch = "wasm32")]
        let alone = true;
        // What was in this tab comes before what was changed last in any of them.
        #[cfg(target_arch = "wasm32")]
        let desk = |key| {
            let tab = crate::web::OfTab;
            if eframe::Storage::get_string(&tab, AUTOSAVE).is_some() { eframe::Storage::get_string(&tab, key) } else { stored(key) }
        };
        #[cfg(not(target_arch = "wasm32"))]
        let desk = stored;
        #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
        let mut session: Session = desk(SESSION).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
        let mut restored = desk(AUTOSAVE).filter(|_| alone).and_then(|s| Document::from_json(&s).ok());
        let mut versions = Versions::load(stored(VERSIONS));
        #[cfg(target_arch = "wasm32")]
        if let Some(doc) = stored(SET_ASIDE).and_then(|s| Document::from_json(&s).ok()) {
            versions.keep_of(&doc, session::now(), 0);
        }
        let mut recents = Recents::load(stored(recent::STORE));
        recents.adopt_forgotten(stored(recent::FORGOTTEN));
        let mut message = None;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((doc, suspect)) = crate::crash::take_rescued(alone) {
            if suspect && recents.keep(&doc, None) {
                versions.keep(&doc, session::now());
                (restored, session) = (None, Session::default());
                message = Some(Message { text: format!("Tabard broke off last time. “{}” is safe, here under Your designs.", doc.name), error: false, until: 15.0 });
            } else if restored.as_ref() != Some(&doc) {
                // It need not be the design that was put by last, whose file must not be written over.
                session = Session { unsaved: true, ..Session::default() };
                if let Some(other) = restored.replace(doc) {
                    versions.keep(&other, session::now());
                }
            }
        }
        let mut studio = Studio::new(restored.clone().unwrap_or_else(welcome));
        if let Some(doc) = &restored {
            versions.keep_of(doc, session::now(), session.design);
            studio.file = session.path.map(PathBuf::from);
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(path) = studio.file.clone() {
                // An older Tabard knew it only for the designs on the list.
                let listed = recents.get(session.design).filter(|r| r.path.as_deref() == path.to_str()).map(|r| r.written);
                let known = Some(session.written).filter(|w| *w != 0).or(listed.filter(|w| *w != 0));
                if let Some(hash) = known {
                    studio.note_written(studio.design(), path.clone(), hash);
                }
                // The file may have been changed or removed since.
                let now = std::fs::read(path).ok().map(|d| recent::hash(&d));
                if now.is_none() || known.is_some_and(|k| now != Some(k)) {
                    studio.mark_unsaved();
                }
            }
            if session.unsaved {
                studio.mark_unsaved();
                if !session.closed && cfg!(not(target_arch = "wasm32")) {
                    message = Some(Message { text: format!("“{}” is back, with your unsaved changes.", doc.name), error: false, until: 10.0 });
                }
            }
        }
        // Only those who left something on the desk go straight back to it.
        let tool = if restored.is_some() { Tool::Look } else { Tool::Start };
        // After changes that were not to be saved, those are on the list under the old number.
        let is_same = |r: &recent::Recent| r.doc == studio.doc;
        if restored.is_some() && session.design != 0 && recents.get(session.design).is_none_or(is_same) {
            recents.turn_to(session.design);
        } else {
            recents.opened(&studio.doc);
        }
        studio.begin(recents.design());
        let mut canvas = Canvas::default();
        (canvas.snap, canvas.grid) = (settings.snap, settings.grid);
        #[cfg(not(target_arch = "wasm32"))]
        crate::preview::return_memory();
        // The first look into the vocabulary of blazon takes longer than a frame may.
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(|| {
            use tabard_core::blazon;
            let text = blazon::describe(&welcome());
            (blazon::words_of(&text), blazon::parse(&text).is_ok())
        });
        let files = Files::new(cc.egui_ctx.clone());
        #[cfg(windows)]
        let files = files.over(cc);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = std::env::args_os().nth(1) {
            files.open_path(path.into());
        }
        let library = Library::load(cc.storage);
        let styles = crate::styles::State::load(cc.storage);
        let known = Known { library: library.clone(), styles: styles.library.clone(), settings: settings.clone() };
        #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
        let mut app = App {
            studio,
            preview: Preview::new(&cc.egui_ctx).with_glass(cc.gl.as_deref().and_then(crate::preview::Glass::new)),
            thumbs: Thumbs::new(&cc.egui_ctx),
            canvas,
            styles,
            files,
            tool,
            show_transparency: settings.checkerboard,
            panels: Default::default(),
            library,
            pen: Pen::default(),
            in_use: Default::default(),
            vision: Default::default(),
            recents,
            tour: None,
            settings,
            versions,
            dialog: None,
            tool_open: true,
            side_open: true,
            gestures: Default::default(),
            places: Places { canvas: Rect::ZERO, rail: Rect::ZERO, style: Rect::ZERO, finder: Rect::ZERO, #[cfg(test)] design: Rect::ZERO },
            narrow: false,
            message,
            saving: vec![],
            after_saving: None,
            swapped: None,
            leaving: false,
            kept_whole: true,
            #[cfg(target_arch = "wasm32")]
            tabs: crate::tabs::Tabs::new(cc.storage, &[VERSIONS, recent::STORE, recent::FORGOTTEN, SETTINGS, crate::styles::STORAGE_KEY, crate::library::STORE]),
            #[cfg(not(target_arch = "wasm32"))]
            window: crate::store::stored_window(cc.storage),
            #[cfg(not(target_arch = "wasm32"))]
            others: crate::store::Others::new(
                cc.storage,
                &[AUTOSAVE, SESSION, VERSIONS, recent::STORE, recent::FORGOTTEN, SETTINGS, crate::styles::STORAGE_KEY, crate::library::STORE],
                &[],
            ),
            title: String::new(),
            kept: session::now(),
            known,
            adopted: false,
            resettle: false,
            no_room: false,
            too_large: usize::MAX,
            trouble: None,
            skipped: None,
            refused: None,
            copied: None,
            in_tab: None,
            was_typing: false,
        };
        #[cfg(target_arch = "wasm32")]
        app.begin_as_stored();
        app
    }

    /// Tabs share one safety copy, for the next tab. It belongs to the one in which something was done
    /// last, so what this one has started with is no reason to write it.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn begin_as_stored(&mut self) {
        self.copied = Some((self.studio.version(), self.session().text(false)));
    }

    /// The document for editing, and what pickers need, at the same time.
    pub fn split(&mut self) -> (&mut Studio, Kit<'_>) {
        let palette = self.studio.doc.palette.clone();
        (&mut self.studio, Kit { thumbs: &mut self.thumbs, palette })
    }

    pub fn say(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.notify(ctx, text.into(), false);
    }

    pub fn complain(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.notify(ctx, text.into(), true);
    }

    fn notify(&mut self, ctx: &egui::Context, text: String, error: bool) {
        let until = ctx.input(|i| i.time) + if error { 8.0 } else { 3.5 };
        self.message = Some(Message { text, error, until });
    }

    /// Opens a design, asking first if there are unsaved changes. `design` is its number if it is one
    /// of the user's own.
    pub fn open(&mut self, doc: Document, design: Option<u64>) {
        self.leave_for(Next::Open(Box::new(Opening { doc, design, file: None, path: None })));
    }

    fn leave_for(&mut self, next: Next) {
        pen::leave(self);
        if self.studio.is_dirty() {
            self.ask(next);
        } else {
            self.proceed(next);
        }
    }

    /// Asks what to do with the unsaved changes.
    fn ask(&mut self, next: Next) {
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(self.dialog, Some(Dialog::Changed(_))) {
            self.after_saving = None;
        }
        self.keep_entry();
        self.kept_whole = self.keep_version();
        self.dialog = Some(Dialog::Leave(next));
    }

    /// Keeps the design on the canvas among the user's designs. False if it is too large.
    pub fn keep_entry(&mut self) -> bool {
        self.recents.turn_to(self.studio.design());
        self.recents.keep(&self.studio.doc, None)
    }

    fn proceed(&mut self, next: Next) {
        self.keep_version();
        match next {
            Next::Open(o) => {
                self.after_saving = None;
                let Opening { doc, design, file, path } = *o;
                let data = file.as_ref().map(|f| f.1);
                match (file, design) {
                    (Some((name, data)), _) => self.recents.open_file(&doc, name, path.as_deref(), data),
                    (None, design) => self.recents.turn_to(design.unwrap_or_else(new_design)),
                }
                let design = self.recents.design();
                self.studio.open(doc);
                self.studio.begin(design);
                if let (Some(path), Some(data)) = (&path, data) {
                    self.studio.note_written(design, path.clone(), data);
                }
                self.studio.file = path;
                #[cfg(not(target_arch = "wasm32"))]
                if self.studio.file.is_none() {
                    if let Some((path, saved)) = self.recents.own_file(design) {
                        self.studio.saved_to(design, saved, Some(path.clone()));
                        if let Some(r) = self.recents.get(design) {
                            self.studio.note_written(design, path, r.written);
                        }
                    }
                }
                self.canvas.fit();
                self.styles.forget_view();
                self.styles.close_views();
                self.preview.clear();
                panels::start::leave(self);
            }
            Next::Swap(doc, design) => {
                self.exchange(*doc, design, false);
                self.canvas.fit();
            }
            Next::Close => self.leaving = true,
        }
    }

    /// Puts another design on the canvas as a step that can be undone. What was there stays among the
    /// user's designs, unless it came this way too and was not touched since. `design` says which one it
    /// is a state of; without that it is a new one. Asks first if there is no room to keep what was there.
    pub fn swap(&mut self, doc: Document, design: Option<u64>) {
        pen::leave(self);
        let touched = self.swapped.as_ref().is_none_or(|s| s.0 != self.studio.doc);
        let visitor = !touched && self.swapped.as_ref().is_some_and(|s| s.1);
        let mut kept = !touched || self.keep_version();
        // An earlier state of another design does not take the place of what has become of that one.
        let here = self.studio.design();
        let is_free = |d: &u64| *d == here || self.recents.get(*d).is_none_or(|r| r.doc == doc);
        let design = design.filter(is_free).unwrap_or_else(new_design);
        if design != here && !visitor && self.studio.is_dirty() {
            kept |= self.keep_entry();
            if !kept {
                self.kept_whole = false;
                self.dialog = Some(Dialog::Leave(Next::Swap(Box::new(doc), design)));
                return;
            }
        }
        self.exchange(doc, design, visitor);
    }

    /// The second half of [`App::swap`]. `visitor`: what is on the canvas was only looked at.
    fn exchange(&mut self, doc: Document, design: u64, mut visitor: bool) {
        if design != self.studio.design() {
            if visitor {
                self.recents.turn_to(self.studio.design());
                self.recents.forget_current();
            }
            visitor = self.recents.get(design).is_none();
            self.after_saving = None;
        }
        self.studio.replace_by(doc, design);
        self.swapped = Some((self.studio.doc.clone(), visitor));
    }

    pub fn start_new(&mut self) {
        // The designs would stay hidden behind these.
        self.uncover();
        self.show_tool(Tool::Start);
    }

    /// A window that has to be answered or closed first is on screen.
    pub fn has_dialog(&self) -> bool {
        self.dialog.is_some() || self.panels.export_open || self.panels.import.is_some() || self.panels.charges.credits_open
    }

    /// Puts away everything that hides the canvas, so that what happens on it next is seen.
    pub fn uncover(&mut self) {
        panels::start::leave(self);
        self.in_use.open = false;
        self.panels.export_open = false;
        self.styles.close_sheet();
    }

    /// Something else covers the canvas, so nothing on it should change unseen.
    pub fn is_covered(&self) -> bool {
        self.has_dialog() || self.in_use.open || self.tool == Tool::Start
    }

    /// Leaves out ready-made designs that were only looked at. False if the design is too large.
    fn keep_version(&mut self) -> bool {
        self.kept = session::now();
        if !self.studio.is_dirty() && !self.studio.can_undo() && self.studio.file.is_none() {
            return true;
        }
        self.versions.keep_of(&self.studio.doc, self.kept, self.studio.design())
    }

    /// Writes to the design's own file, or asks for one.
    pub fn save(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = self.studio.file.clone() {
            if self.is_foreign(&path) {
                self.dialog = Some(Dialog::Changed(path));
            } else {
                self.write_to(path, false);
            }
            return;
        }
        self.save_as();
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn write_to(&mut self, path: PathBuf, quiet: bool) {
        let content = self.begin_saving(Some(path.clone()), quiet);
        self.files.save_to(path, content);
    }

    /// The design's own file is not as it was when it was last read or written here.
    #[cfg(not(target_arch = "wasm32"))]
    fn is_foreign(&self, path: &Path) -> bool {
        let Some(known) = self.studio.file_hash() else { return false };
        // Nothing is lost by writing it again if it is gone.
        let Ok(data) = std::fs::read(path) else { return false };
        let now = recent::hash(&data);
        // It may be on its way there from here.
        now != known && !self.saving.iter().any(|s| s.data == now && s.path.as_deref() == Some(path))
    }

    #[cfg(test)]
    pub fn is_saving(&self) -> bool {
        !self.saving.is_empty()
    }

    /// The error on screen, which is taken off it.
    #[cfg(test)]
    pub fn take_error(&mut self) -> Option<String> {
        self.message.take().filter(|m| m.error).map(|m| m.text)
    }

    pub fn save_as(&mut self) {
        let name = platform::file_name(&self.studio.doc.name, "tabard");
        // Another window for this takes the place of the one before.
        self.saving.retain(|s| s.path.is_some());
        let content = self.begin_saving(None, false);
        self.files.save(name, content, true);
    }

    /// Gives the content of the file.
    fn begin_saving(&mut self, path: Option<PathBuf>, quiet: bool) -> Vec<u8> {
        let content = self.styles.library.attach(&crate::library::for_file(&self.studio.doc)).into_bytes();
        self.saving.push(Saving { doc: self.studio.doc.clone(), design: self.studio.design(), data: recent::hash(&content), path, quiet });
        content
    }

    /// Leaves the file as it is and goes on in a design of its own.
    pub fn continue_in_copy(&mut self, ctx: &egui::Context) {
        self.keep_version();
        if self.studio.is_dirty() {
            self.keep_entry();
        }
        self.studio.split_off();
        self.studio.doc.name += " copy";
        self.after_saving = None;
        self.say(ctx, "This is a copy now. The original stays as it was.");
    }

    fn saved(&mut self, ctx: &egui::Context, name: String, path: Option<PathBuf>) {
        // Another design may have been saved elsewhere meanwhile, and this file is not that one's.
        let ours = self.saving.iter().position(|s| s.path.is_some() && s.path == path).or(self.saving.iter().position(|s| s.path.is_none()));
        let ours = ours.map(|i| self.saving.remove(i));
        if ours.as_ref().is_none_or(|s| !s.quiet) {
            self.say(ctx, format!("Saved {name}"));
        }
        let Some(Saving { doc, design, data, quiet, .. }) = ours else { return };
        (self.skipped, self.refused) = (None, None);
        if !quiet {
            self.versions.keep_of(&doc, session::now(), design);
        }
        // Undo may have led to another design meanwhile.
        let is_here = design == self.studio.design();
        self.recents.turn_to(design);
        // What has been left behind may have changed after it was saved.
        let is_listed = (!is_here && self.recents.get(design).is_some()) || self.recents.keep(&doc, None);
        // One too large for the list may still be there as it was when it was smaller. That is not
        // what the file holds, and must not be saved over it later.
        if is_listed {
            self.recents.note_file(name, path.as_deref(), data);
        }
        if let Some(p) = &path {
            self.settings.note_recent(p);
        }
        if is_here && doc == self.studio.doc {
            // Whatever it came from, it is one of the user's own now.
            self.swapped = None;
        } else if self.studio.is_dirty() {
            self.keep_entry();
        }
        self.studio.saved_to(design, doc, path.clone());
        if let Some(p) = &path {
            self.studio.note_written(design, p.clone(), data);
        }
        if self.saving.iter().any(|s| s.design == design) {
            return;
        }
        let Some(next) = self.after_saving.take().filter(|_| is_here) else { return };
        match (next, path) {
            // What was read from this file before is out of date.
            (Next::Open(o), Some(p)) if o.path.as_ref().is_some_and(|o| is_same_file(o, &p)) => panels::start::leave(self),
            // Asks again if the design was changed while a place for it was being chosen.
            (next, _) => self.leave_for(next),
        }
    }

    // ---- Panels ----

    pub fn show_tool(&mut self, tool: Tool) {
        // It would open unseen behind that.
        self.in_use.open = false;
        self.tool = tool;
        self.show_tool_panel(true);
    }

    /// A second click folds the panel away again, which leaves the room to the design.
    pub fn click_tool(&mut self, tool: Tool) {
        if self.tool == tool && tool == Tool::Start {
            panels::start::leave(self);
        } else if self.tool == tool && self.tool_open {
            self.tool_open = false;
        } else {
            self.show_tool(tool);
        }
    }

    pub fn show_tool_panel(&mut self, on: bool) {
        self.tool_open = on;
        self.side_open &= !(on && self.narrow);
    }

    pub fn show_side_panel(&mut self, on: bool) {
        self.side_open = on;
        self.tool_open &= !(on && self.narrow);
    }

    fn adapt(&mut self, width: f32) {
        let narrow = width < NARROW;
        if narrow != self.narrow {
            self.narrow = narrow;
            self.side_open = !narrow;
            self.tool_open = width >= TINY;
        }
    }

    fn receive_files(&mut self, ctx: &egui::Context) {
        while let Some(event) = self.files.poll() {
            match event {
                platform::Event::Opened { name, data, path } => self.load(ctx, &name, &data, path),
                platform::Event::Saved { design: true, name, path } => self.saved(ctx, name, path),
                platform::Event::Saved { name, .. } => self.say(ctx, format!("Saved {name}")),
                platform::Event::Cancelled => {
                    self.saving.retain(|s| s.path.is_some());
                    self.after_saving = None;
                }
                platform::Event::Failed(e) => {
                    (self.saving, self.after_saving) = (vec![], None);
                    self.complain(ctx, e);
                }
                #[cfg(not(target_arch = "wasm32"))]
                platform::Event::NotSaved { path, text } => {
                    let quiet = self.saving.iter().find(|s| s.path.as_ref() == Some(&path)).is_some_and(|s| s.quiet);
                    (self.saving, self.after_saving) = (vec![], None);
                    // Once is enough, unless the user has asked for it.
                    if !quiet || self.refused.as_ref() != Some(&path) {
                        self.complain(ctx, text);
                    }
                    self.refused = Some(path);
                }
            }
        }
        for f in ctx.input(|i| i.raw.dropped_files.clone()) {
            self.files.read(f);
        }
    }

    /// Opens a design, or starts the import of artwork.
    fn load(&mut self, ctx: &egui::Context, name: &str, data: &[u8], path: Option<PathBuf>) {
        if panels::import::wants(name, data) {
            panels::import::open(self, ctx, name, data);
            return;
        }
        let text = std::str::from_utf8(data).ok().filter(|t| t.trim_start().starts_with('{')).unwrap_or_default();
        // Every part of a design may be missing, but without a coat it is some other kind of JSON.
        if !text.contains("\"coat\"") {
            if text.contains("\"looks\"") {
                return crate::styles::open_file(self, ctx, name, data);
            }
            self.complain(ctx, format!("{name} is not a Tabard design, an SVG file or a picture."));
            return;
        }
        match Document::from_json(text) {
            Ok(d) => {
                if let Some(p) = &path {
                    self.settings.note_recent(p);
                }
                let file = Some((name.into(), recent::hash(data)));
                self.leave_for(Next::Open(Box::new(Opening { doc: d, design: None, file, path })));
                if self.styles.library.detach(text) > 0 {
                    self.say(ctx, format!("{name} brought its own looks and palettes along"));
                }
            }
            Err(e) => self.complain(ctx, format!("Could not open {name}: {}.", e.lines().next().unwrap_or_default())),
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.canvas.is_dragging() {
            // Nothing else may change the design under the pointer.
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                canvas::take_back(self);
            }
            return;
        }
        let escape = |ctx: &egui::Context| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if inks::is_probing(ctx) {
            if escape(ctx) || self.is_covered() {
                inks::finish_probe(ctx, None);
            } else {
                // The selection waits for its colour, so nothing may change it.
                commands::shortcuts(self, ctx, true);
            }
            return;
        }
        // egui has already taken the keyboard from a field that Escape was pressed in. That is all
        // the key does then, and the field itself still has to see it.
        if self.was_typing && ctx.input(|i| i.key_pressed(Key::Escape)) {
            return;
        }
        if self.canvas.is_selecting() && escape(ctx) {
            self.canvas.drop_marquee();
            return;
        }
        let typing = ctx.text_edit_focused();
        let drawing = !typing && !self.is_covered() && !self.styles.sheet_open() && pen::shortcuts(self, ctx);
        // Before the plain keys, which do not mind an extra Alt.
        for (key, (tool, ..)) in TOOL_KEYS.into_iter().zip(panels::TOOLS) {
            // "See it in use" hides the tools.
            if !self.has_dialog() && !self.in_use.open && ctx.input_mut(|i| i.consume_key(Modifiers::ALT, key)) {
                self.show_tool(*tool);
            }
        }
        commands::shortcuts(self, ctx, drawing);
        // While typing, the rest belongs to the text field.
        if typing || drawing {
            return;
        }
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Text(t) if t == "?"))) {
            commands::run(self, ctx, Action::Shortcuts);
        }
        if self.is_covered() {
            return;
        }
        crate::styles::plain_keys(self, ctx);
        if self.styles.sheet_open() {
            // The canvas is not to be seen.
            return;
        }
        // Escape puts the eyedropper away, not the selection.
        let taken = commands::keys_taken(ctx) || inks::is_probing(ctx);
        let s = &mut self.studio;
        // Copy and paste arrive as events, not key presses.
        let (copy, cut, paste) = ctx.input(|i| {
            let has = |f: fn(&egui::Event) -> bool| i.events.iter().any(f);
            (has(|e| matches!(e, egui::Event::Copy)), has(|e| matches!(e, egui::Event::Cut)), has(|e| matches!(e, egui::Event::Paste(_))))
        });
        if copy || cut {
            commands::copy(s, ctx);
        }
        if cut {
            s.delete_selected();
        }
        if paste {
            s.paste();
        }
        if taken {
            return;
        }
        let key = |k| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if key(Key::Backspace) {
            s.delete_selected();
        }
        if self.tour.is_some() && key(Key::Escape) {
            help::end_tour(self);
        } else if key(Key::Escape) {
            let s = &mut self.studio;
            if s.selection == Default::default() {
                s.path.pop();
            }
            s.selection = Default::default();
        }
        for (k, dx, dy) in [(Key::ArrowLeft, -1.0, 0.0), (Key::ArrowRight, 1.0, 0.0), (Key::ArrowUp, 0.0, -1.0), (Key::ArrowDown, 0.0, 1.0)] {
            // Shift first: egui ignores an extra Shift when matching the plain key.
            for (m, step) in [(Modifiers::SHIFT, 0.05), (Modifiers::NONE, 0.005)] {
                let presses = ctx.input_mut(|i| i.count_and_consume_key(m, k)) as f64;
                if presses > 0.0 {
                    self.studio.nudge(dx * step * presses, dy * step * presses);
                }
            }
        }
    }

    /// In narrow windows the bar gives up what can be reached another way, least important first.
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let t = tones(ui);
        let ctx = ui.ctx().clone();
        let width = ui.available_width();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if width >= 520.0 {
                help::app_icon(self, ui, 32.0);
            }
            if width >= 1240.0 {
                ui.label(RichText::new("Tabard").font(theme::heading(25.0)));
                ui.add_space(4.0);
            }
            ui.add_space(if width >= 1240.0 { 4.0 } else { 0.0 });
            self.menus(ui, width >= 1000.0);
            if width >= 480.0 {
                ui.separator();
                for a in [Action::Undo, Action::Redo] {
                    if icon_button_if(ui, commands::get(a).icon, &commands::tip(&ctx, a), commands::enabled(self, a)).clicked() {
                        commands::run(self, &ctx, a);
                    }
                }
                ui.separator();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if width >= 640.0 { format!("{}  Export", icons::EXPORT) } else { icons::EXPORT.into() };
                if primary(ui, label).on_hover_text(commands::tip(&ctx, Action::Export)).clicked() {
                    commands::run(self, &ctx, Action::Export);
                }
                crate::mockups::button(self, ui, width >= 1180.0);
                let find = icon_button_if(ui, icons::MAGNIFYING_GLASS, &commands::tip(&ctx, Action::Find), true);
                self.places.finder = find.rect;
                if find.clicked() {
                    commands::run(self, &ctx, Action::Find);
                }
                if width >= 860.0 {
                    let icon = if ui.visuals().dark_mode { icons::SUN } else { icons::MOON };
                    if icon_button_if(ui, icon, "Light or dark workshop", true).clicked() {
                        commands::run(self, &ctx, Action::Theme);
                    }
                }
                if ui.available_width() > 90.0 {
                    ui.separator();
                    self.name_field(ui);
                }
            });
        });
        // A gilt line under the bar, as on a book's spine.
        let r = ui.max_rect().expand2(vec2(14.0, 6.0));
        ui.painter().with_clip_rect(r.expand(4.0)).hline(r.x_range(), r.max.y - 1.5, Stroke::new(1.0, t.gilt.gamma_multiply(0.75)));
    }

    /// The four menus side by side, or behind one button.
    fn menus(&mut self, ui: &mut egui::Ui, apart: bool) {
        const MENUS: [(Menu, &str); 4] = [(Menu::File, "File"), (Menu::Edit, "Edit"), (Menu::View, "View"), (Menu::Help, "Help")];
        let button = |text: RichText| egui::containers::menu::MenuButton::from_button(egui::Button::new(text).frame_when_inactive(false));
        if apart {
            for (menu, name) in MENUS {
                button(name.into()).ui(ui, |ui| commands::menu(self, ui, menu));
            }
            return;
        }
        let list = RichText::new(icons::LIST).font(theme::icon(20.0));
        button(list).ui(ui, |ui| {
            ui.set_width(130.0);
            for (menu, name) in MENUS {
                ui.menu_button(name, |ui| commands::menu(self, ui, menu));
            }
        });
    }

    /// The name takes what is left of the bar, up to a point.
    fn name_field(&mut self, ui: &mut egui::Ui) {
        let t = tones(ui);
        let (state, tip) = self.saved_state();
        let space = ui.available_width();
        let shown = if self.studio.doc.name.is_empty() { "Name this design" } else { &self.studio.doc.name };
        let written = ui.fonts_mut(|f| f.layout_no_wrap(shown.into(), theme::bold(16.0), t.text)).size().x + 20.0;
        const DOT: &str = "   ";
        // Only a dot for what is not saved, where the word would cut the name short.
        let note = match state {
            _ if space > written + 78.0 || space > 400.0 => state,
            "Unsaved" => DOT,
            _ => "",
        };
        let room = space - if note.is_empty() { 8.0 } else if note == state { 78.0 } else { 24.0 };
        let rest = ui.available_rect_before_wrap();
        ui.scope_builder(egui::UiBuilder::new().max_rect(rest).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
            let name = egui::TextEdit::singleline(&mut self.studio.doc.name).id(name_id()).font(theme::bold(16.0)).frame(Frame::NONE).margin(Margin::symmetric(8, 5)).align(egui::Align2::LEFT_CENTER);
            let r = ui.add(name.desired_width(written.min(room)).hint_text("Name this design"));
            let line = if r.has_focus() { t.gilt } else if r.hovered() { t.weak } else { egui::Color32::TRANSPARENT };
            ui.painter().hline(r.rect.x_range().shrink(8.0), r.rect.max.y - 2.0, Stroke::new(1.0, line));
            if written > room && !r.has_focus() {
                // Runs out softly instead of ending in half a letter.
                let end = Rect::from_min_max(r.rect.right_top() - vec2(36.0, 0.0), r.rect.right_bottom());
                let mut fade = egui::Mesh::default();
                for (at, k) in [(end.left_top(), 0.0), (end.right_top(), 1.0), (end.left_bottom(), 0.0), (end.right_bottom(), 1.0)] {
                    fade.colored_vertex(at, t.panel.gamma_multiply(k));
                }
                fade.add_triangle(0, 1, 2);
                fade.add_triangle(1, 2, 3);
                ui.painter().add(fade);
            }
            r.on_hover_text("Name of the design");
            if !note.is_empty() {
                let tip = if note == state { tip } else { format!("{state}. {tip}") };
                let r = ui.weak(note);
                if note == DOT {
                    ui.painter().circle_filled(r.rect.center(), 3.5, t.gilt);
                }
                r.on_hover_text(tip);
            }
        });
    }

    /// Short note beside the name, and the longer one for its tooltip.
    fn saved_state(&self) -> (&'static str, String) {
        let place = self.studio.file.as_ref().map(|p| p.display().to_string());
        match (self.studio.is_dirty(), place) {
            (true, Some(p)) => ("Unsaved", format!("Changed since it was saved to {p}")),
            (true, None) => ("Unsaved", "Not in a file of its own yet. A safety copy is kept meanwhile.".into()),
            (false, Some(p)) => ("Saved", p),
            (false, None) => ("", String::new()),
        }
    }

    /// What stands in for the right panel while it is folded away.
    fn side_strip(&mut self, ui: &mut egui::Ui) {
        for (icon, tip) in [(icons::STACK, "Layers"), (icons::SLIDERS_HORIZONTAL, "Details of what is selected")] {
            if icon_button_if(ui, icon, tip, true).clicked() {
                self.show_side_panel(true);
            }
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(mut dialog) = self.dialog.take() {
            let id = egui::Id::unique(("dialog", std::mem::discriminant(&dialog)));
            let frame = Frame::window(&ctx.global_style()).inner_margin(Margin::symmetric(20, 16));
            let mut modal = egui::Modal::new(id).frame(frame);
            if matches!(dialog, Dialog::Find(_)) {
                modal = modal.area(egui::Modal::default_area(id).anchor(egui::Align2::CENTER_TOP, vec2(0.0, 70.0)));
            }
            let r = modal.show(ctx, |ui| match &mut dialog {
                Dialog::Leave(next) => self.leave_window(ui, next),
                #[cfg(not(target_arch = "wasm32"))]
                Dialog::Changed(path) => self.changed_window(ui, path),
                Dialog::Settings => settings::window(self, ui),
                Dialog::Versions => session::window(self, ui),
                Dialog::Shortcuts => help::shortcuts(ui),
                Dialog::About => help::about(self, ui),
                Dialog::Find(state) => finder::window(self, ui, state),
            });
            // Something chosen in it may have opened the next one.
            if !r.inner && !r.should_close() && self.dialog.is_none() {
                self.dialog = Some(dialog);
            } else if !r.inner {
                // Put away without an answer.
                #[cfg(not(target_arch = "wasm32"))]
                if matches!(dialog, Dialog::Changed(_)) {
                    self.after_saving = None;
                }
            }
        } else if !self.is_covered() {
            if self.tour.is_none() && !self.settings.tour_done {
                self.tour = Some(help::Tour::new(&self.studio.doc));
            }
            help::tour(self, ctx);
        }
        let now = ctx.input(|i| i.time);
        if self.message.as_ref().is_some_and(|m| m.until < now) {
            self.message = None;
        }
        let note = self.message.as_ref().map(|m| (m.text.as_str(), m.error));
        if let Some((text, error)) = note.or(self.files.is_saving().then_some(("Saving…", false))) {
            let place = self.places.canvas.center_bottom() - vec2(0.0, 18.0);
            egui::Area::new(egui::Id::unique(("message", text))).default_width(480.0).pivot(egui::Align2::CENTER_BOTTOM).fixed_pos(place).order(egui::Order::Tooltip).show(ctx, |ui| {
                let t = tones(ui);
                let (fill, ink) = if error { (t.accent, t.on_accent) } else { (t.text, t.panel) };
                Frame::new().fill(fill).corner_radius(8.0).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                    ui.label(RichText::new(text).color(ink));
                });
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

impl App {
    /// Save, throw away or stay. True when the question is settled.
    fn leave_window(&mut self, ui: &mut egui::Ui, next: &mut Next) -> bool {
        ui.set_width((ui.ctx().content_rect().width() - 60.0).min(380.0));
        heading(ui, "Save your changes?");
        ui.label(format!("“{}” has changes that are not in a file yet.", self.studio.doc.name));
        if self.kept_whole {
            ui.weak("If you don’t save, the design is still kept under File, Earlier versions.");
        } else {
            ui.label("It is too large to be kept under Earlier versions. If you don’t save, these changes are lost.");
        }
        ui.add_space(10.0);
        let plain = |ui: &mut egui::Ui, text| ui.add(egui::Button::new(text).min_size(vec2(0.0, 32.0))).clicked();
        let mut done = false;
        let enter = ui.memory(|m| m.focused().is_none()) && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            if primary(ui, "Save").clicked() || enter {
                self.after_saving = Some(std::mem::replace(next, Next::Close));
                self.save();
                done = true;
            }
            if plain(ui, "Don’t save") {
                self.proceed(std::mem::replace(next, Next::Close));
                done = true;
            }
            done |= plain(ui, "Keep working");
        });
        done
    }

    /// Asks before somebody else's changes to the file are written over. True when that is settled.
    #[cfg(not(target_arch = "wasm32"))]
    fn changed_window(&mut self, ui: &mut egui::Ui, path: &Path) -> bool {
        ui.set_width((ui.ctx().content_rect().width() - 60.0).min(420.0));
        heading(ui, "Replace the file?");
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        ui.label(format!("“{name}” has been changed since Tabard last read or saved it here, perhaps in another window or on another computer."));
        ui.label("If you replace it, those changes are lost.");
        ui.add_space(10.0);
        let plain = |ui: &mut egui::Ui, text| ui.add(egui::Button::new(text).min_size(vec2(0.0, 32.0))).clicked();
        let mut done = false;
        ui.horizontal_wrapped(|ui| {
            if primary(ui, "Save as another file").clicked() {
                self.save_as();
                done = true;
            }
            if plain(ui, "Replace it") {
                self.write_to(path.into(), false);
                done = true;
            }
            if plain(ui, "Keep working") {
                self.after_saving = None;
                done = true;
            }
        });
        done
    }

    /// Asks before the window closes over unsaved work.
    fn guard_closing(&mut self, ctx: &egui::Context) {
        if !cfg!(not(target_arch = "wasm32")) {
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.leaving {
            pen::leave(self);
            if self.studio.is_dirty() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.ask(Next::Close);
            } else {
                self.leaving = true;
            }
        } else if self.leaving {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn name_window(&mut self, ctx: &egui::Context) {
        let mark = if self.studio.is_dirty() { "• " } else { "" };
        let title = format!("{mark}{} – Tabard", self.studio.doc.name.trim());
        if title != self.title {
            platform::name_window(ctx, &title);
            self.title = title;
        }
    }
}

/// Pressing anywhere else ends typing. By itself egui waits for a whole click, so that after a drag
/// the keyboard would still belong to the text.
fn leave_text(ctx: &egui::Context) {
    let Some(at) = ctx.input(|i| i.pointer.press_origin().filter(|_| i.pointer.any_pressed())) else { return };
    if let Some(id) = ctx.memory(|m| m.focused()).filter(|_| ctx.text_edit_focused()) {
        if ctx.read_response(id).is_some_and(|r| !r.rect.contains(at)) {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
    }
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    a == b || a.canonicalize().is_ok_and(|a| b.canonicalize().is_ok_and(|b| a == b))
}

/// Whether the storage has taken the value. A browser's may be full.
fn fits(storage: &mut dyn eframe::Storage, key: &str, value: &str) -> bool {
    storage.set_string(key, value.into());
    storage.get_string(key).as_deref() == Some(value)
}

/// Keeps what is on the canvas for when this tab is loaded again.
fn store_in_tab(tab: &mut dyn eframe::Storage, doc: Option<&str>, session: &str) {
    if !doc.is_some_and(|d| fits(tab, AUTOSAVE, d) && fits(tab, SESSION, session)) {
        // Better the copy that all tabs share than an old state.
        tab.remove_string(AUTOSAVE);
        tab.remove_string(SESSION);
    }
}

/// The field for the design's name in the top bar.
pub fn name_id() -> egui::Id {
    egui::Id::unique("design name")
}

/// What a newcomer sees first.
fn welcome() -> Document {
    let coat = Coat::divided("per_pale", vec!["gules".into(), "azure".into()]).with(Layer::charge("lion_rampant", "or").at(0.5, 0.5, 0.8));
    let mut doc = Document::new("My arms", "heater", coat);
    externals::apply_set(&mut doc, "knight");
    doc
}

const TOOL_KEYS: [Key; 10] =
    [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9, Key::Num0];

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.gestures.portion(ctx, input);
    }

    /// A window that is hidden or minimised is not drawn, but may be closed all the same.
    #[cfg(not(target_arch = "wasm32"))]
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().visible()) != Some(false) {
            return;
        }
        self.guard_closing(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && !self.leaving {
            // Nobody would see the question.
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        crate::crash::rescuing(self, |app| app.everything(ui), |app| &app.studio.doc);
        self.was_typing = ui.ctx().text_edit_focused();
    }

    #[cfg(target_arch = "wasm32")]
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.everything(ui);
        self.was_typing = ui.ctx().text_edit_focused();
    }

    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.settings.safety.into())
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            crate::store::keep_window(storage, &mut self.window);
            let mut news = self.others.news();
            self.take_in(&mut |key| news.remove(key));
            self.store(storage, None);
            self.others.spare_theirs(storage, news);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let mut tabs = std::mem::take(&mut self.tabs);
            self.take_in(&mut |key| tabs.news(storage, key));
            self.store(&mut tabs.sharing(storage), Some(&mut crate::web::OfTab));
            self.tabs = tabs;
        }
    }
}

impl App {
    /// Takes in what other windows have stored under each key since this one last looked. What cannot
    /// be read is left alone: it must not count as everything being thrown away.
    pub fn take_in(&mut self, news: &mut dyn FnMut(&'static str) -> Option<String>) {
        // What was switched in this very frame counts too.
        (self.settings.snap, self.settings.grid, self.settings.checkerboard) = (self.canvas.snap, self.canvas.grid, self.show_transparency);
        self.recents.turn_to(self.studio.design());
        if let Some(theirs) = news(VERSIONS) {
            self.versions.adopt(Some(theirs));
        }
        if let Some(theirs) = news(recent::FORGOTTEN) {
            self.recents.adopt_forgotten(Some(theirs));
        }
        if let Some(theirs) = news(recent::STORE) {
            self.recents.adopt(Some(theirs));
        }
        self.renumber();
        let known = &mut self.known;
        if let Some(theirs) = news(crate::library::STORE).and_then(|s| Library::from_json(&s)).filter(|t| *t != known.library) {
            self.library.merge(&known.library, &theirs);
            known.library = theirs;
            self.adopted = true;
        }
        if let Some(theirs) = news(crate::styles::STORAGE_KEY).and_then(|s| serde_json::from_str::<crate::styles::library::Library>(&s).ok()).filter(|t| *t != known.styles) {
            self.styles.take_in(&known.styles, &theirs);
            known.styles = theirs;
        }
        if let Some(theirs) = news(SETTINGS).filter(|s| serde_json::from_str::<Settings>(s).is_ok()).map(|s| Settings::load(Some(s))).filter(|t| *t != known.settings) {
            self.settings.merge(&known.settings, theirs.clone());
            known.settings = theirs;
            (self.canvas.snap, self.canvas.grid, self.show_transparency) = (self.settings.snap, self.settings.grid, self.settings.checkerboard);
            self.resettle = true;
        }
    }

    fn session(&self) -> Session {
        Session {
            path: self.studio.file.as_ref().map(|p| p.to_string_lossy().into_owned()),
            unsaved: self.studio.is_dirty() && !self.leaving,
            closed: self.leaving,
            design: self.studio.design(),
            written: self.studio.file_hash().unwrap_or(0),
        }
    }

    /// Stores what has changed, the most important first. `tab` is a storage that this window has
    /// for itself, where there is one.
    pub fn store(&mut self, storage: &mut dyn eframe::Storage, tab: Option<&mut dyn eframe::Storage>) {
        if self.studio.is_dirty() && session::now().saturating_sub(self.kept) > VERSION_EVERY {
            self.keep_version();
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.save_quietly();
        let session = self.session();
        let version = self.studio.version();
        let state = (version, session.text(true));
        // Tabs share the copy. That another one has made this design go on under another number is no
        // reason to replace what is there.
        let shared = (version, session.text(tab.is_none()));
        let (for_tab, for_all) = (tab.is_some() && self.in_tab.as_ref() != Some(&state), self.copied.as_ref() != Some(&shared));
        // Writing out a large design takes a while, so only when there is something new.
        if for_tab || for_all {
            // Changes the user chose not to save do not come back by themselves.
            let doc = if self.leaving { self.studio.last_saved() } else { Some(&self.studio.doc) };
            let doc = doc.map(|d| d.to_json());
            if let Some(tab) = tab.filter(|_| for_tab) {
                store_in_tab(tab, doc.as_deref(), &state.1);
                self.in_tab = Some(state.clone());
            }
            if for_all {
                let done = match doc {
                    Some(d) => self.put(storage, AUTOSAVE, d),
                    None => {
                        storage.remove_string(AUTOSAVE);
                        true
                    }
                };
                self.copied = (done && self.put(storage, SESSION, state.1)).then_some(shared);
                if session.unsaved {
                    self.keep_entry();
                }
            }
        }
        if self.put(storage, SETTINGS, self.settings.save()) {
            self.known.settings = self.settings.clone();
        }
        if self.put(storage, crate::styles::STORAGE_KEY, self.styles.library.to_json()) && self.known.styles != self.styles.library {
            self.known.styles = self.styles.library.clone();
        }
        if self.adopted || self.known.library != self.library {
            // What was used last is not worth a word, and storage that is switched off is no full one.
            let matters = self.known.library.mine != self.library.mine || self.known.library.favourites != self.library.favourites;
            if self.put(storage, crate::library::STORE, self.library.to_json()) {
                self.known.library = self.library.clone();
                (self.adopted, self.no_room) = (false, false);
                // It may have become smaller, which leaves more room for the rest.
                self.too_large = usize::MAX;
            } else if matters && storage.get_string(SETTINGS).is_some() && !std::mem::replace(&mut self.no_room, true) {
                self.trouble = Some("This browser has no room left for your own collection. What you added last, such as artwork under “My own”, is gone when you leave unless you make room there.".into());
            }
        }
        if self.recents.changed {
            let done = self.put(storage, recent::STORE, self.recents.save());
            self.recents.changed = !(done && self.put(storage, recent::FORGOTTEN, self.recents.save_forgotten()));
            if !self.recents.changed {
                self.recents.stored();
                self.too_large = usize::MAX;
            }
        }
        self.store_versions(storage);
        #[cfg(target_arch = "wasm32")]
        if !self.versions.changed && storage.get_string(SET_ASIDE).is_some() {
            storage.remove_string(SET_ASIDE);
        }
    }

    /// Writes changes to the design's own file by itself, if the user wants that.
    #[cfg(not(target_arch = "wasm32"))]
    fn save_quietly(&mut self) {
        // Whoever is being asked, or has said no, does not want it in the file.
        let refused = self.leaving || matches!(self.dialog, Some(Dialog::Leave(_) | Dialog::Changed(_)));
        if !self.settings.save_file || refused || !self.studio.is_dirty() || !self.saving.is_empty() {
            return;
        }
        let Some(path) = self.studio.file.clone() else { return };
        // Whoever has moved or deleted it does not want it back unasked.
        if path.exists() && !self.is_foreign(&path) {
            self.write_to(path, true);
        } else if self.skipped.as_ref() != Some(&path) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            self.trouble = Some(format!("“{name}” was changed, moved or deleted elsewhere, so your changes no longer go there by themselves. Choose Save to decide."));
            self.skipped = Some(path);
        }
    }

    /// Stores a value, and says whether it is there. If there is no room, the earlier versions make
    /// some, the oldest first.
    fn put(&mut self, storage: &mut dyn eframe::Storage, key: &str, value: String) -> bool {
        if fits(storage, key, &value) {
            return true;
        }
        // Without any versions there the storage may just as well be switched off.
        if value.len() >= self.too_large || storage.get_string(VERSIONS).is_none() {
            return false;
        }
        let all = self.versions.clone();
        while self.versions.drop_oldest() {
            let rest = self.versions.save();
            storage.set_string(VERSIONS, rest);
            if fits(storage, key, &value) {
                return true;
            }
        }
        // They need not have gone, and come back below.
        self.too_large = value.len();
        self.versions = all;
        self.versions.changed = true;
        false
    }

    fn store_versions(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.versions.changed || fits(storage, VERSIONS, &self.versions.save()) {
            return;
        }
        let all = self.versions.clone();
        while storage.get_string(VERSIONS).is_some() && self.versions.len() > 1 && self.versions.drop_oldest() {
            if fits(storage, VERSIONS, &self.versions.save()) {
                return;
            }
        }
        // Next time, perhaps.
        self.versions = all;
        self.versions.changed = true;
    }

    /// If another window works on the same design, this one goes on under another number, so that
    /// neither replaces what the other has.
    fn renumber(&mut self) {
        let (old, new) = (self.studio.design(), self.recents.design());
        if old != new {
            self.studio.renumber(new);
            self.saving.iter_mut().filter(|s| s.design == old).for_each(|s| s.design = new);
        }
    }

    /// Everything there is to see, once per frame.
    fn everything(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if std::mem::take(&mut self.resettle) {
            self.settings.apply(&ctx);
        }
        if let Some(text) = self.trouble.take() {
            self.complain(&ctx, text);
        }
        self.receive_files(&ctx);
        crate::mockups::receive(self, &ctx);
        self.guard_closing(&ctx);
        crate::styles::begin(self, &ctx);
        leave_text(&ctx);
        inks::cover(&ctx, self.is_covered() || self.styles.sheet_open());
        // Keys must not change the design behind a dialog.
        if self.dialog.is_none() && self.panels.import.is_none() && !self.panels.charges.credits_open {
            self.shortcuts(&ctx);
        }
        // The gallery has no canvas that would see to it.
        pen::keep_to_tool(self);
        (self.settings.snap, self.settings.grid, self.settings.checkerboard) = (self.canvas.snap, self.canvas.grid, self.show_transparency);
        self.adapt(ctx.content_rect().width());
        let version = self.studio.version();
        // Behind the gallery nobody waits for the canvas.
        let canvas_busy = !self.is_covered() && self.preview.is_working();
        self.thumbs.update(&ctx, version, canvas_busy);

        let t = tones(ui);
        let bar = |m: Margin| Frame::new().fill(t.panel).inner_margin(m);
        Panel::top("bar").exact_size(50.0).frame(bar(Margin::symmetric(14, 6)).stroke(Stroke::new(1.0, t.line))).show(ui, |ui| self.top_bar(ui));
        if self.in_use.open {
            crate::mockups::show(self, ui);
            panels::export::show(self, &ctx);
            panels::import::show(self, &ctx);
            panels::charges::windows(self, &ctx);
            self.dialogs(&ctx);
            return;
        }
        let tool = self.tool;
        let from_gallery = tool == Tool::Start && ctx.content_rect().width() < TINY;
        if from_gallery {
            // A phone shows the chosen design first, not a panel over it.
            self.tool_open = false;
        }
        if tool == Tool::Start {
            Panel::left("rail").exact_size(74.0).resizable(false).frame(bar(Margin::symmetric(4, 8))).show(ui, |ui| panels::rail(self, ui));
            egui::CentralPanel::default().frame(Frame::new().fill(t.desk)).show(ui, |ui| {
                self.places.canvas = ui.max_rect();
                panels::start::show(self, ui);
            });
        } else {
            panels::start::closed(self);
            let style = self.studio.doc.style.clone();
            Panel::bottom("status").frame(bar(Margin::symmetric(14, 6))).show(ui, |ui| panels::status(self, ui));
            Panel::left("rail").exact_size(74.0).resizable(false).frame(bar(Margin::symmetric(4, 8))).show(ui, |ui| panels::rail(self, ui));
            // On a phone a panel takes all the room: a strip of the canvas beside it is of no use.
            let sized = |p: Panel, widest: f32, ui: &egui::Ui| {
                let room = ui.available_rect_before_wrap().width();
                if room < 420.0 { p.exact_size(room).resizable(false) } else { p.size_range(270.0..=widest).resizable(true) }
            };
            // There a design leaves much room beside it. The panels have a size of their own then.
            let (tool_panel, side_panel) = if ui.max_rect().width() >= WIDE { (("tool, wide", 408.0), ("side, wide", 370.0)) } else { (("tool", 320.0), ("side", 310.0)) };
            if self.tool_open {
                sized(Panel::left(tool_panel.0).default_size(tool_panel.1), 520.0, ui).frame(bar(Margin::same(12))).show(ui, |ui| inks::in_style(ui, Some(&style), |ui| panels::tool(self, ui)));
            }
            if self.side_open {
                sized(Panel::right(side_panel.0).default_size(side_panel.1), 460.0, ui).frame(bar(Margin::same(12))).show(ui, |ui| {
                    // Laid out from the right: a button past the edge would widen the panel with every frame.
                    let corner = Rect::from_min_size(ui.max_rect().right_top() - vec2(40.0, 0.0), vec2(40.0, 30.0));
                    let corner = egui::UiBuilder::new().max_rect(corner).layout(egui::Layout::right_to_left(egui::Align::Min));
                    inks::in_style(ui, Some(&style), |ui| panels::side(self, ui));
                    if self.narrow && ui.scope_builder(corner, |ui| icon_button_if(ui, icons::X, "Back to the design", true)).inner.clicked() {
                        self.side_open = false;
                    }
                });
            } else {
                Panel::right("strip").exact_size(44.0).resizable(false).frame(bar(Margin::symmetric(7, 10))).show(ui, |ui| self.side_strip(ui));
            }
            egui::CentralPanel::default().frame(Frame::new().fill(t.desk)).show(ui, |ui| {
                self.places.canvas = ui.max_rect();
                inks::in_style(ui, Some(&style), |ui| canvas::show(self, ui));
            });
        }
        if self.tool != tool && !from_gallery {
            // Something in the design or a list leads to another tool.
            self.show_tool_panel(tool != Tool::Start || ctx.content_rect().width() >= TINY);
        }
        panels::export::show(self, &ctx);
        panels::import::show(self, &ctx);
        panels::charges::windows(self, &ctx);
        crate::styles::show(self, &ctx);
        self.dialogs(&ctx);

        self.studio.check();
        panels::around::follow_arms(self);
        // One undo step per gesture or finished edit, not per frame of a drag, letter or key repeat.
        let arrows = [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown];
        let busy = ctx.text_edit_focused() || ctx.input(|i| i.pointer.any_down() || arrows.iter().any(|k| i.key_down(*k)));
        if !busy {
            self.studio.record();
        }
        if self.studio.version() != version {
            // What came after the canvas, such as a colour dropped on it, shows in the next frame.
            ctx.request_repaint();
        }
        self.name_window(&ctx);
        // The storage is only written after a frame, and an idle window draws none.
        ctx.request_repaint_after(eframe::App::auto_save_interval(self));
    }
}
