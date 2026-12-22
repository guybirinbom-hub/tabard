//! Window layout, menus, shortcuts and files.

use crate::canvas::{self, Canvas};
use crate::commands::{self, Action, Menu};
use crate::session::{self, Session, Versions};
use crate::settings::{self, Settings};
use crate::{finder, help};
use crate::panels::{self, Tool};
use crate::platform::{self, Files};
use crate::preview::{Preview, Thumbs};
use crate::recent::{self, Recents};
use crate::studio::Studio;
use crate::theme::{self, tones};
use crate::widgets::{heading, icon_button_if, primary, Kit};
use crate::icons;
use crate::{library::Library, pen::{self, Pen}};
use eframe::egui::{self, vec2, Frame, Key, Margin, Modifiers, Panel, Rect, RichText, Stroke, ViewportCommand};
use std::path::PathBuf;
use tabard_core::{externals, Coat, Document, Layer};

pub struct App {
    pub studio: Studio,
    pub preview: Preview,
    pub thumbs: Thumbs,
    pub canvas: Canvas,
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
    pub tour: Option<usize>,
    pub tool_open: bool,
    pub side_open: bool,
    pub places: Places,
    /// Too narrow for both side panels at once.
    narrow: bool,
    pub library: Library,
    pub pen: Pen,
    message: Option<Message>,
    /// Design being written to its file, and what waits for that.
    saving: Option<Document>,
    /// That was not asked for, so nothing is said about it.
    quietly: bool,
    after_saving: Option<Next>,
    /// The user has agreed to close the window.
    leaving: bool,
    title: String,
    /// When the last version was kept.
    kept: u64,
}

/// Window in front of everything else.
pub enum Dialog {
    /// Asks what to do with unsaved work first.
    Leave(Next),
    Settings,
    Versions,
    Shortcuts,
    About,
    Find(finder::State),
}

/// What happens after the unsaved design is dealt with.
pub enum Next {
    Open(Box<Document>, Option<PathBuf>),
    Close,
}

/// Where things were drawn in the last frame, for the tour.
pub struct Places {
    pub canvas: Rect,
    pub style: Rect,
    pub finder: Rect,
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

/// Below this width the side panels take turns.
const NARROW: f32 = 1000.0;

/// Below this width the bar at the top uses pictures instead of words, and below `PHONE` only the most needed.
const SLIM: f32 = 960.0;
const PHONE: f32 = 560.0;

/// Seconds of work after which a version is kept.
const VERSION_EVERY: u64 = 600;

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        theme::install(&cc.egui_ctx);
        let stored = |key| cc.storage.and_then(|s| s.get_string(key));
        let settings = Settings::load(stored(SETTINGS));
        settings.apply(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let session: Session = stored(SESSION).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let restored = stored(AUTOSAVE).and_then(|s| Document::from_json(&s).ok());
        let mut versions = Versions::load(stored(VERSIONS));
        let mut studio = Studio::new(restored.clone().unwrap_or_else(welcome));
        let mut message = None;
        if let Some(doc) = &restored {
            versions.keep(doc, session::now());
            studio.file = session.path.map(PathBuf::from);
            if session.unsaved {
                studio.mark_unsaved();
                if !session.closed && cfg!(not(target_arch = "wasm32")) {
                    message = Some(Message { text: format!("“{}” is back, with your unsaved changes.", doc.name), error: false, until: 10.0 });
                }
            }
        }
        // Only those who left something on the desk go straight back to it.
        let tool = if restored.is_some() { Tool::Look } else { Tool::Start };
        let mut recents = Recents::load(stored(recent::STORE));
        recents.opened(&studio.doc);
        let mut canvas = Canvas::default();
        (canvas.snap, canvas.grid) = (settings.snap, settings.grid);
        let files = Files::new(cc.egui_ctx.clone());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = std::env::args_os().nth(1) {
            files.open_path(path.into());
        }
        App {
            studio,
            preview: Preview::new(&cc.egui_ctx),
            thumbs: Thumbs::new(&cc.egui_ctx),
            canvas,
            styles: crate::styles::State::load(cc.storage),
            files,
            tool,
            show_transparency: settings.checkerboard,
            panels: Default::default(),
            library: Library::load(cc.storage),
            pen: Pen::default(),
            in_use: Default::default(),
            vision: Default::default(),
            recents,
            tour: (!settings.tour_done).then_some(0),
            settings,
            versions,
            dialog: None,
            tool_open: true,
            side_open: true,
            places: Places { canvas: Rect::ZERO, style: Rect::ZERO, finder: Rect::ZERO },
            narrow: false,
            message,
            saving: None,
            quietly: false,
            after_saving: None,
            leaving: false,
            title: String::new(),
            kept: session::now(),
        }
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

    /// Opens a document, asking first if there are unsaved changes.
    pub fn open(&mut self, doc: Document) {
        self.open_from(doc, None);
    }

    fn open_from(&mut self, doc: Document, path: Option<PathBuf>) {
        let next = Next::Open(Box::new(doc), path);
        if self.studio.is_dirty() {
            self.recents.keep(&self.studio.doc, None);
            self.dialog = Some(Dialog::Leave(next));
        } else {
            self.proceed(next);
        }
    }

    fn proceed(&mut self, next: Next) {
        self.keep_version();
        match next {
            Next::Open(doc, path) => {
                self.studio.open(*doc);
                self.studio.file = path;
                self.recents.opened(&self.studio.doc);
                self.canvas.fit();
                panels::start::leave(self);
            }
            Next::Close => self.leaving = true,
        }
    }

    pub fn start_new(&mut self) {
        self.show_tool(Tool::Start);
    }

    /// The question about unsaved work is on screen.
    pub fn is_asking(&self) -> bool {
        matches!(self.dialog, Some(Dialog::Leave(_)))
    }

    /// Something else covers the canvas, so nothing on it should change unseen.
    pub fn is_covered(&self) -> bool {
        self.in_use.open || self.panels.export_open || self.tool == Tool::Start
    }

    fn keep_version(&mut self) {
        self.kept = session::now();
        self.versions.keep(&self.studio.doc, self.kept);
    }

    /// Writes to the design's own file, or asks for one.
    pub fn save(&mut self) {
        self.quietly = false;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = self.studio.file.clone() {
            self.saving = Some(self.studio.doc.clone());
            self.files.save_to(path, self.file_content());
            return;
        }
        self.save_as();
    }

    pub fn save_as(&mut self) {
        let name = platform::file_name(&self.studio.doc.name, "tabard");
        self.saving = Some(self.studio.doc.clone());
        self.files.save(name, self.file_content(), true);
    }

    fn file_content(&self) -> Vec<u8> {
        self.styles.library.attach(&self.studio.doc).into_bytes()
    }

    /// Leaves the file as it is and goes on in a design of its own.
    pub fn continue_in_copy(&mut self, ctx: &egui::Context) {
        self.keep_version();
        self.studio.doc.name += " copy";
        self.studio.file = None;
        self.studio.mark_unsaved();
        self.say(ctx, "This is a copy now. The original stays as it was.");
    }

    fn saved(&mut self, ctx: &egui::Context, name: String, path: Option<PathBuf>) {
        let Some(doc) = self.saving.take() else { return };
        if !self.quietly {
            self.versions.keep(&doc, session::now());
            self.recents.keep(&doc, Some(name.clone()));
            self.say(ctx, format!("Saved {name}"));
        }
        self.studio.mark_saved(doc);
        if let Some(p) = path {
            self.settings.note_recent(&p);
            self.studio.file = Some(p);
        }
        if let Some(next) = self.after_saving.take() {
            self.proceed(next);
        }
    }

    // ---- Panels ----

    pub fn show_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.show_tool_panel(true);
    }

    /// In a narrow window a second click folds the panel away again.
    pub fn click_tool(&mut self, tool: Tool) {
        if self.narrow && self.tool_open && self.tool == tool {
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
            // It would cover the whole design on a phone.
            self.tool_open = width >= PHONE;
        }
    }

    fn receive_files(&mut self, ctx: &egui::Context) {
        while let Some(event) = self.files.poll() {
            match event {
                platform::Event::Opened { name, data, path } => self.load(ctx, &name, &data, path),
                platform::Event::Saved { design: true, name, path } => self.saved(ctx, name, path),
                platform::Event::Saved { name, .. } => self.say(ctx, format!("Saved {name}")),
                platform::Event::Cancelled => (self.saving, self.after_saving) = (None, None),
                platform::Event::Failed(e) => {
                    (self.saving, self.after_saving) = (None, None);
                    self.complain(ctx, e);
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
        let Some(text) = std::str::from_utf8(data).ok().filter(|t| t.trim_start().starts_with('{')) else {
            self.complain(ctx, format!("{name} is not a Tabard design, an SVG file or a picture."));
            return;
        };
        match Document::from_json(text) {
            Ok(d) => {
                if let Some(p) = &path {
                    self.settings.note_recent(p);
                }
                self.recents.add(&d, name.into());
                self.open_from(d, path);
                if self.styles.library.detach(text) > 0 {
                    self.say(ctx, format!("{name} brought its own looks and palettes along"));
                }
            }
            Err(e) => self.complain(ctx, format!("Could not open {name}: {e}")),
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.text_edit_focused();
        let drawing = !typing && !self.is_covered() && pen::shortcuts(self, ctx);
        // Before the plain keys, which do not mind an extra Alt.
        for (key, (tool, ..)) in TOOL_KEYS.into_iter().zip(panels::TOOLS) {
            if !self.is_asking() && ctx.input_mut(|i| i.consume_key(Modifiers::ALT, key)) {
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
        let taken = commands::keys_taken(ctx);
        let s = &mut self.studio;
        // Copy and paste arrive as events, not key presses.
        let (copy, cut, paste) = ctx.input(|i| {
            let has = |f: fn(&egui::Event) -> bool| i.events.iter().any(f);
            (has(|e| matches!(e, egui::Event::Copy)), has(|e| matches!(e, egui::Event::Cut)), has(|e| matches!(e, egui::Event::Paste(_))))
        });
        if copy || cut {
            s.copy_selected();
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
            if s.selection != Default::default() { s.selection = Default::default() } else { { s.path.pop(); } }
        }
        for (k, dx, dy) in [(Key::ArrowLeft, -1.0, 0.0), (Key::ArrowRight, 1.0, 0.0), (Key::ArrowUp, 0.0, -1.0), (Key::ArrowDown, 0.0, 1.0)] {
            // Shift first: egui ignores an extra Shift when matching the plain key.
            for (m, step) in [(Modifiers::SHIFT, 0.05), (Modifiers::NONE, 0.005)] {
                if ctx.input_mut(|i| i.consume_key(m, k)) {
                    self.studio.nudge(dx * step, dy * step);
                }
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let t = tones(ui);
        let ctx = ui.ctx().clone();
        let width = ui.available_width();
        let (slim, phone) = (width < SLIM, width < PHONE);
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if !phone {
                help::app_icon(self, ui, 32.0);
            }
            if !slim {
                ui.label(RichText::new("Tabard").font(theme::heading(25.0)));
                ui.add_space(4.0);
            }
            let menus = [(Menu::File, "File"), (Menu::Edit, "Edit"), (Menu::View, "View"), (Menu::Help, "Help")];
            if phone {
                let button = egui::Button::new(RichText::new(icons::LIST).font(theme::icon(18.0))).frame_when_inactive(false).min_size(vec2(30.0, 30.0));
                let r = egui::containers::menu::MenuButton::from_button(button).ui(ui, |ui| {
                    for (menu, name) in menus {
                        ui.menu_button(name, |ui| commands::menu(self, ui, menu));
                    }
                });
                r.0.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Menu"));
            } else {
                for (menu, name) in menus {
                    let button = egui::Button::new(name).frame_when_inactive(false);
                    egui::containers::menu::MenuButton::from_button(button).ui(ui, |ui| commands::menu(self, ui, menu));
                }
                ui.separator();
            }
            for a in [Action::Undo, Action::Redo] {
                if icon_button_if(ui, commands::get(a).icon, &commands::tip(&ctx, a), commands::enabled(self, a)).clicked() {
                    commands::run(self, &ctx, a);
                }
            }
            ui.separator();
            ui.scope(|ui| crate::styles::top_button(self, ui, slim));
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary(ui, if slim { icons::EXPORT.into() } else { format!("{}  Export", icons::EXPORT) }).on_hover_text(commands::tip(&ctx, Action::Export)).clicked() {
                    commands::run(self, &ctx, Action::Export);
                }
                crate::mockups::button(self, ui, slim);
                self.view_buttons(ui, phone);
                ui.separator();
                // The name takes what is left, up to a point.
                let (state, tip) = self.saved_state();
                let room = (ui.available_width() - if phone { 0.0 } else { 86.0 }).max(40.0);
                let shown = if self.studio.doc.name.is_empty() { "Name this design" } else { &self.studio.doc.name };
                let written = ui.fonts_mut(|f| f.layout_no_wrap(shown.into(), theme::bold(16.0), t.text)).size().x + 20.0;
                let rest = ui.available_rect_before_wrap();
                ui.scope_builder(egui::UiBuilder::new().max_rect(rest).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                    let name = egui::TextEdit::singleline(&mut self.studio.doc.name).font(theme::bold(16.0)).frame(Frame::NONE).margin(Margin::symmetric(8, 5)).align(egui::Align2::LEFT_CENTER);
                    let r = ui.add(name.desired_width(written.min(room)).hint_text("Name this design"));
                    let line = if r.has_focus() { t.gilt } else if r.hovered() { t.weak } else { egui::Color32::TRANSPARENT };
                    ui.painter().hline(r.rect.x_range().shrink(8.0), r.rect.max.y - 2.0, Stroke::new(1.0, line));
                    r.on_hover_text("Name of the design");
                    if !phone {
                        ui.weak(state).on_hover_text(tip);
                    }
                });
            });
        });
        // A gilt line under the bar, as on a book's spine.
        let r = ui.max_rect().expand2(vec2(14.0, 6.0));
        ui.painter().with_clip_rect(r.expand(4.0)).hline(r.x_range(), r.max.y - 1.5, Stroke::new(1.0, t.gilt.gamma_multiply(0.75)));
    }

    /// Finding, light or dark, and other eyes. A phone finds the first two in the menu.
    fn view_buttons(&mut self, ui: &mut egui::Ui, phone: bool) {
        if phone {
            return;
        }
        let ctx = ui.ctx().clone();
        let find = icon_button_if(ui, icons::MAGNIFYING_GLASS, &commands::tip(&ctx, Action::Find), true);
        self.places.finder = find.rect;
        if find.clicked() {
            commands::run(self, &ctx, Action::Find);
        }
        let icon = if ui.visuals().dark_mode { icons::SUN } else { icons::MOON };
        if icon_button_if(ui, icon, "Light or dark workshop", true).clicked() {
            commands::run(self, &ctx, Action::Theme);
        }
        if !self.in_use.open {
            crate::vision::button(self, ui);
        }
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
                Dialog::Settings => settings::window(self, ui),
                Dialog::Versions => session::window(self, ui),
                Dialog::Shortcuts => help::shortcuts(ui),
                Dialog::About => help::about(self, ui),
                Dialog::Find(state) => finder::window(self, ui, state),
            });
            // Something chosen in it may have opened the next one.
            if !r.inner && !r.should_close() && self.dialog.is_none() {
                self.dialog = Some(dialog);
            }
        } else if !self.is_covered() {
            help::tour(self, ctx);
        }
        let now = ctx.input(|i| i.time);
        if self.message.as_ref().is_some_and(|m| m.until < now) {
            self.message = None;
        }
        if let Some(m) = &self.message {
            let place = self.places.canvas.center_bottom() - vec2(0.0, 18.0);
            egui::Area::new(egui::Id::unique(("message", &m.text))).default_width(480.0).pivot(egui::Align2::CENTER_BOTTOM).fixed_pos(place).order(egui::Order::Tooltip).show(ctx, |ui| {
                let t = tones(ui);
                let (fill, ink) = if m.error { (t.accent, t.on_accent) } else { (t.text, t.panel) };
                Frame::new().fill(fill).corner_radius(8.0).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                    ui.label(RichText::new(&m.text).color(ink));
                });
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

impl App {
    /// Save, throw away or stay. True when the question is settled.
    fn leave_window(&mut self, ui: &mut egui::Ui, next: &mut Next) -> bool {
        ui.set_width(380.0);
        heading(ui, "Save your changes?");
        ui.label(format!("“{}” has changes that are not in a file yet.", self.studio.doc.name));
        ui.weak("If you don’t save, the design is still kept under File, Earlier versions.");
        ui.add_space(10.0);
        let plain = |ui: &mut egui::Ui, text| ui.add(egui::Button::new(text).min_size(vec2(0.0, 32.0))).clicked();
        let mut done = false;
        ui.horizontal(|ui| {
            if primary(ui, "Save").clicked() {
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

    /// Asks before the window closes over unsaved work.
    fn guard_closing(&mut self, ctx: &egui::Context) {
        if !cfg!(not(target_arch = "wasm32")) {
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.leaving {
            if self.studio.is_dirty() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.dialog = Some(Dialog::Leave(Next::Close));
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
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.receive_files(&ctx);
        self.guard_closing(&ctx);
        crate::styles::begin(self, &ctx);
        // Keys must not change the design behind a dialog.
        if self.dialog.is_none() && self.panels.import.is_none() && !self.panels.charges.credits_open {
            self.shortcuts(&ctx);
        }
        (self.settings.snap, self.settings.grid, self.settings.checkerboard) = (self.canvas.snap, self.canvas.grid, self.show_transparency);
        self.adapt(ctx.content_rect().width());
        self.thumbs.update(&ctx);

        let t = tones(ui);
        let bar = |m: Margin| Frame::new().fill(t.panel).inner_margin(m);
        Panel::top("bar").exact_size(50.0).frame(bar(Margin::symmetric(14, 6)).stroke(Stroke::new(1.0, t.line))).show(ui, |ui| self.top_bar(ui));
        if self.in_use.open {
            crate::mockups::show(self, ui);
            panels::export::show(self, &ctx);
            self.dialogs(&ctx);
            return;
        }
        let tool = self.tool;
        let from_gallery = tool == Tool::Start && ctx.content_rect().width() < PHONE;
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
            Panel::bottom("status").frame(bar(Margin::symmetric(14, 6))).show(ui, |ui| panels::status(self, ui));
            Panel::left("rail").exact_size(74.0).resizable(false).frame(bar(Margin::symmetric(4, 8))).show(ui, |ui| panels::rail(self, ui));
            if self.tool_open {
                Panel::left("tool").default_size(320.0).size_range(270.0..=520.0).resizable(true).frame(bar(Margin::same(12))).show(ui, |ui| panels::tool(self, ui));
            }
            if self.side_open {
                Panel::right("side").default_size(310.0).size_range(270.0..=460.0).resizable(true).frame(bar(Margin::same(12))).show(ui, |ui| {
                    let corner = Rect::from_min_size(ui.max_rect().right_top() - vec2(30.0, 0.0), vec2(30.0, 30.0));
                    panels::side(self, ui);
                    if self.narrow && ui.scope_builder(egui::UiBuilder::new().max_rect(corner), |ui| icon_button_if(ui, icons::X, "Back to the design", true)).inner.clicked() {
                        self.side_open = false;
                    }
                });
            } else {
                Panel::right("strip").exact_size(44.0).resizable(false).frame(bar(Margin::symmetric(7, 10))).show(ui, |ui| self.side_strip(ui));
            }
            egui::CentralPanel::default().frame(Frame::new().fill(t.desk)).show(ui, |ui| {
                self.places.canvas = ui.max_rect();
                canvas::show(self, ui);
            });
        }
        if self.tool != tool && !from_gallery {
            // Something in the design or a list leads to another tool.
            self.show_tool_panel(true);
        }
        panels::export::show(self, &ctx);
        panels::import::show(self, &ctx);
        panels::charges::windows(self, &ctx);
        crate::styles::show(self, &ctx);
        self.dialogs(&ctx);

        self.studio.check();
        panels::around::follow_arms(self);
        // One undo step per gesture or finished edit, not per frame of a drag.
        if !ctx.input(|i| i.pointer.any_down()) {
            self.studio.record();
        }
        self.name_window(&ctx);
        if self.studio.is_dirty() {
            // Safety copies are only written after a frame, and an idle window draws none.
            ctx.request_repaint_after(self.auto_save_interval());
        }
    }

    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.settings.safety.into())
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.library.save(storage);
        if self.studio.is_dirty() && session::now().saturating_sub(self.kept) > VERSION_EVERY {
            self.keep_version();
        }
        if self.settings.save_file && self.studio.file.is_some() && self.studio.is_dirty() && self.saving.is_none() {
            self.save();
            self.quietly = true;
        }
        // Changes the user chose not to save do not come back by themselves.
        let doc = if self.leaving { self.studio.last_saved() } else { Some(&self.studio.doc) };
        match doc {
            Some(d) => storage.set_string(AUTOSAVE, d.to_json()),
            None => storage.remove_string(AUTOSAVE),
        }
        let session = Session {
            path: self.studio.file.as_ref().map(|p| p.to_string_lossy().into_owned()),
            unsaved: self.studio.is_dirty() && !self.leaving,
            closed: self.leaving,
        };
        storage.set_string(SESSION, serde_json::to_string(&session).unwrap_or_default());
        storage.set_string(SETTINGS, self.settings.save());
        self.styles.save(storage);
        if self.studio.is_dirty() && !self.leaving {
            self.recents.keep(&self.studio.doc, None);
        }
        storage.set_string(recent::STORE, self.recents.save());
        if self.versions.changed {
            storage.set_string(VERSIONS, self.versions.save());
        }
    }
}
