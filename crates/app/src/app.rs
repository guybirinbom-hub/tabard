//! Window layout, menus, shortcuts and files.

use crate::canvas::{self, Canvas};
use crate::panels::{self, Tool};
use crate::platform::{self, Files};
use crate::preview::{Preview, Thumbs};
use crate::recent::{self, Recents};
use crate::studio::Studio;
use crate::theme::{self, tones};
use crate::widgets::{icon_button_if, menu_item, toggle, Kit};
use crate::icons;
use eframe::egui::{self, vec2, Frame, Key, KeyboardShortcut, Margin, Modifiers, Panel, RichText, Stroke};
use tabard_core::{templates, Document};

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
    message: Option<Message>,
    /// Asks before throwing away unsaved work.
    confirm: Option<Document>,
}

struct Message {
    text: String,
    error: bool,
    until: f64,
}

const AUTOSAVE: &str = "autosave";

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        theme::install(&cc.egui_ctx);
        let restored = cc
            .storage
            .and_then(|s| s.get_string(AUTOSAVE))
            .and_then(|s| Document::from_json(&s).ok());
        // Only those who left something on the desk go straight back to it.
        let tool = if restored.is_some() { Tool::Look } else { Tool::Start };
        let doc = restored.unwrap_or_else(|| (templates::all()[0].build)());
        let mut recents = Recents::load(cc.storage.and_then(|s| s.get_string(recent::STORE)));
        recents.opened(&doc);
        App {
            studio: Studio::new(doc),
            preview: Preview::new(&cc.egui_ctx),
            thumbs: Thumbs::new(&cc.egui_ctx),
            canvas: Canvas::default(),
            styles: crate::styles::State::load(cc.storage),
            files: Files::new(cc.egui_ctx.clone()),
            tool,
            show_transparency: true,
            panels: Default::default(),
            in_use: Default::default(),
            vision: Default::default(),
            recents,
            message: None,
            confirm: None,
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
        if self.studio.is_dirty() {
            self.recents.keep(&self.studio.doc, None);
            self.confirm = Some(doc);
        } else {
            self.put_on_canvas(doc);
        }
    }

    fn put_on_canvas(&mut self, doc: Document) {
        self.studio.open(doc);
        self.recents.opened(&self.studio.doc);
        self.canvas.fit();
        panels::start::leave(self);
    }

    pub fn is_asking(&self) -> bool {
        self.confirm.is_some()
    }

    pub fn save(&mut self) {
        let name = platform::file_name(&self.studio.doc.name, "tabard");
        self.files.save(name, self.styles.library.attach(&self.studio.doc).into_bytes(), true);
    }

    fn receive_files(&mut self, ctx: &egui::Context) {
        while let Some(event) = self.files.poll() {
            match event {
                platform::Event::Opened { name, data } => self.load(ctx, &name, &data),
                platform::Event::Saved { design, name } => {
                    if design {
                        self.studio.mark_saved();
                        self.recents.keep(&self.studio.doc, Some(name.clone()));
                    }
                    self.say(ctx, format!("Saved {name}"));
                }
                platform::Event::Failed(e) => self.complain(ctx, e),
            }
        }
        for f in ctx.input(|i| i.raw.dropped_files.clone()) {
            self.files.read(f);
        }
    }

    /// Opens a design, or adds an SVG as a charge.
    fn load(&mut self, ctx: &egui::Context, name: &str, data: &[u8]) {
        let Ok(text) = std::str::from_utf8(data) else {
            self.complain(ctx, format!("{name} is not a Tabard design or SVG file."));
            return;
        };
        if name.to_lowercase().ends_with(".svg") {
            match tabard_core::import::svg(name, text) {
                Ok(art) => panels::add_art(self, art),
                Err(e) => self.complain(ctx, format!("Could not import {name}: {e}")),
            }
            return;
        }
        match Document::from_json(text) {
            Ok(d) => {
                self.recents.add(&d, name.into());
                self.open(d);
                if self.styles.library.detach(text) > 0 {
                    self.say(ctx, format!("{name} brought its own looks and palettes along"));
                }
            }
            Err(e) => self.complain(ctx, format!("Could not open {name}: {e}")),
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let cmd = |k| KeyboardShortcut::new(Modifiers::COMMAND, k);
        let hit = |s: KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(&s));
        if hit(cmd(Key::S)) {
            self.save();
        }
        if hit(cmd(Key::O)) {
            self.files.open();
        }
        // While typing, these belong to the text field; elsewhere the design is out of reach.
        if ctx.text_edit_focused() || self.in_use.open || self.panels.export_open || self.tool == Tool::Start {
            return;
        }
        crate::styles::plain_keys(self, ctx);
        let s = &mut self.studio;
        if hit(KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)) || hit(cmd(Key::Y)) {
            s.redo();
        }
        if hit(cmd(Key::Z)) {
            s.undo();
        }
        if hit(cmd(Key::D)) {
            s.duplicate_selected();
        }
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
        let key = |k| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if key(Key::Delete) || key(Key::Backspace) {
            s.delete_selected();
        }
        // Menus close themselves with Escape, but only if they get to see it.
        if !egui::Popup::is_any_open(ctx) && key(Key::Escape) {
            if s.selection != Default::default() { s.selection = Default::default() } else { s.path.pop(); }
        }
        if key(Key::CloseBracket) {
            s.restack(1);
        }
        if key(Key::OpenBracket) {
            s.restack(-1);
        }
        if key(Key::Num0) {
            self.canvas.fit();
        }
        for (k, dx, dy) in [(Key::ArrowLeft, -1.0, 0.0), (Key::ArrowRight, 1.0, 0.0), (Key::ArrowUp, 0.0, -1.0), (Key::ArrowDown, 0.0, 1.0)] {
            // Shift first: egui ignores an extra Shift when matching the plain key.
            for (m, step) in [(Modifiers::SHIFT, 0.05), (Modifiers::NONE, 0.005)] {
                if ctx.input_mut(|i| i.consume_key(m, k)) {
                    self.nudge(dx * step, dy * step);
                }
            }
        }
    }

    fn nudge(&mut self, dx: f64, dy: f64) {
        let Some(l) = self.studio.selected_layer_mut().filter(|l| !l.locked) else { return };
        if let tabard_core::LayerKind::Ordinary(o) = &mut l.kind {
            o.offset = (o.offset.0 + dx, o.offset.1 + dy);
        } else if let Some(t) = l.transform_mut() {
            t.x += dx;
            t.y += dy;
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.label(RichText::new("Tabard").font(theme::heading(24.0)));
            ui.add_space(6.0);
            ui.menu_button("File", |ui| self.file_menu(ui));
            ui.separator();
            if icon_button_if(ui, icons::ARROW_U_UP_LEFT, "Undo (Ctrl+Z)", self.studio.can_undo()).clicked() {
                self.studio.undo();
            }
            if icon_button_if(ui, icons::ARROW_U_UP_RIGHT, "Redo (Ctrl+Shift+Z)", self.studio.can_redo()).clicked() {
                self.studio.redo();
            }
            ui.separator();
            ui.scope(|ui| crate::styles::top_button(self, ui));
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.studio.doc.name).desired_width(200.0).hint_text("Name this design"));
            if self.studio.is_dirty() {
                ui.weak("Unsaved");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::widgets::primary(ui, format!("{}  Export", icons::EXPORT)).clicked() {
                    self.panels.export_open = true;
                }
                crate::mockups::button(self, ui);
                let dark = ui.visuals().dark_mode;
                let (icon, tip) = if dark { (icons::SUN, "Light workshop") } else { (icons::MOON, "Dark workshop") };
                if icon_button_if(ui, icon, tip, true).clicked() {
                    ui.ctx().set_theme(if dark { egui::Theme::Light } else { egui::Theme::Dark });
                }
                if self.in_use.open {
                    return;
                }
                crate::vision::button(self, ui);
                toggle(ui, &mut self.canvas.snap, icons::MAGNET, "Snap to centre");
                toggle(ui, &mut self.canvas.grid, icons::GRID_FOUR, "Grid");
                if icon_button_if(ui, icons::CORNERS_OUT, "Fit to window (0)", true).clicked() {
                    self.canvas.fit();
                }
                if ui.available_width() > 60.0 {
                    ui.weak(format!("{:.0}%", self.canvas.zoom * 100.0));
                }
            });
        });
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(200.0);
        if menu_item(ui, icons::FILE_PLUS, "New", true) {
            self.tool = Tool::Start;
        }
        if menu_item(ui, icons::FOLDER_OPEN, "Open…  (Ctrl+O)", true) {
            self.files.open();
        }
        if menu_item(ui, icons::FLOPPY_DISK, "Save…  (Ctrl+S)", true) {
            self.save();
        }
        ui.separator();
        if menu_item(ui, icons::UPLOAD_SIMPLE, "Import SVG as charge…", true) {
            self.files.open();
        }
        if menu_item(ui, icons::EXPORT, "Export…", true) {
            self.panels.export_open = true;
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.confirm.is_some() {
            let mut choice = None;
            let r = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
                ui.set_width(340.0);
                crate::widgets::heading(ui, "Replace this design?");
                ui.label(format!("“{}” has changes that are not saved to a file.", self.studio.doc.name));
                if self.recents.list.first().is_some_and(|r| r.doc == self.studio.doc) {
                    ui.weak("You will find it again under “Your designs”.");
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if crate::widgets::primary(ui, "Replace").clicked() {
                        choice = Some(true);
                    }
                    if ui.add(egui::Button::new("Keep working").min_size(vec2(0.0, 32.0))).clicked() {
                        choice = Some(false);
                    }
                });
            });
            if r.should_close() {
                choice = Some(false);
            }
            if let Some(yes) = choice {
                if let Some(d) = self.confirm.take().filter(|_| yes) {
                    self.put_on_canvas(d);
                }
            }
        }
        let now = ctx.input(|i| i.time);
        if self.message.as_ref().is_some_and(|m| m.until < now) {
            self.message = None;
        }
        if let Some(m) = &self.message {
            egui::Area::new(egui::Id::unique(("message", &m.text))).default_width(480.0).anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -60.0)).order(egui::Order::Tooltip).show(ctx, |ui| {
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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.receive_files(&ctx);
        crate::styles::begin(self, &ctx);
        self.shortcuts(&ctx);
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
        if self.tool == Tool::Start {
            Panel::left("rail").exact_size(74.0).resizable(false).frame(bar(Margin::symmetric(4, 8))).show(ui, |ui| panels::rail(self, ui));
            egui::CentralPanel::default().frame(Frame::new().fill(t.desk)).show(ui, |ui| panels::start::show(self, ui));
        } else {
            panels::start::closed(self);
            Panel::bottom("status").frame(bar(Margin::symmetric(14, 6))).show(ui, |ui| panels::status(self, ui));
            Panel::left("rail").exact_size(74.0).resizable(false).frame(bar(Margin::symmetric(4, 8))).show(ui, |ui| panels::rail(self, ui));
            Panel::left("tool").default_size(320.0).size_range(270.0..=520.0).resizable(true).frame(bar(Margin::same(12))).show(ui, |ui| panels::tool(self, ui));
            Panel::right("side").default_size(310.0).size_range(270.0..=460.0).resizable(true).frame(bar(Margin::same(12))).show(ui, |ui| panels::side(self, ui));
            egui::CentralPanel::default().frame(Frame::new().fill(t.desk)).show(ui, |ui| canvas::show(self, ui));
        }
        panels::export::show(self, &ctx);
        crate::styles::show(self, &ctx);
        self.dialogs(&ctx);

        self.studio.check();
        // One undo step per gesture or finished edit, not per frame of a drag.
        if !ctx.input(|i| i.pointer.any_down()) {
            self.studio.record();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(AUTOSAVE, self.studio.doc.to_json());
        self.styles.save(storage);
        if self.studio.is_dirty() {
            self.recents.keep(&self.studio.doc, None);
        }
        storage.set_string(recent::STORE, self.recents.save());
    }
}
