//! Reading and writing blazon: the design in words, words into a design, and what the words mean.

mod editor;
mod ink;
mod tray;

use crate::app::App;
use crate::panels::Tool;
use crate::theme::{self, tones};
use crate::widgets::icon_button;
use crate::icons;
use std::cell::OnceCell;
use eframe::egui::{self, vec2, Frame, Margin, RichText, Sense, Ui};
use tabard_core::blazon::{self, Word};
use tabard_core::Document;

#[derive(Default)]
pub struct State {
    /// Whether the design is described in everyday words.
    plain: bool,
    live: Option<Live>,
    pub editor: editor::State,
    tray: tray::State,
}

/// The design in words, kept until the design changes.
struct Live {
    /// Version of the design.
    version: u64,
    heraldic: String,
    /// These two take a while, and are only looked at in the panel.
    words: OnceCell<Vec<Word>>,
    plain: OnceCell<String>,
}

impl Live {
    fn new(doc: &Document, version: u64) -> Live {
        Live { version, heraldic: blazon::describe(doc), words: OnceCell::new(), plain: OnceCell::new() }
    }

    fn text(&self, doc: &Document, plain: bool) -> &str {
        if plain { self.plain.get_or_init(|| blazon::describe_plain(doc)) } else { &self.heraldic }
    }

    /// What the words mean, as far as heralds are concerned.
    fn words(&self, plain: bool) -> &[Word] {
        if plain { &[] } else { self.words.get_or_init(|| blazon::words_of(&self.heraldic)) }
    }
}

/// Brings the description up to date, but not in the middle of a drag.
fn refresh(app: &mut App, ui: &Ui) {
    let busy = ui.input(|i| i.pointer.any_down()) || app.thumbs.is_design_changing();
    let version = app.thumbs.design();
    let live = &mut app.panels.blazon.live;
    let stale = match live {
        Some(l) => !busy && l.version != version,
        None => true,
    };
    if stale {
        *live = Some(Live::new(&app.studio.doc, version));
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    refresh(app, ui);
    this_design(app, ui);
    editor::show(app, ui);
    tray::show(app, ui);
}

fn this_design(app: &mut App, ui: &mut Ui) {
    let mut copied = false;
    let mut edit = false;
    titled(ui, "This design", |ui| {
        copied = icon_button(ui, icons::COPY, "Copy these words").clicked();
        edit = icon_button(ui, icons::PENCIL_SIMPLE, "Change these words below").clicked();
    });
    choice(ui, &mut app.panels.blazon.plain, &[(false, "Blazon", "In the language of heralds"), (true, "Plain English", "For people who do not read blazon")]);
    let state = &app.panels.blazon;
    let Some(live) = &state.live else { return };
    let (text, words) = (live.text(&app.studio.doc, state.plain), live.words(state.plain));
    let t = tones(ui);
    let r = Frame::new().fill(t.sunken).corner_radius(8.0).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        egui::ScrollArea::vertical().id_salt("live blazon").max_height(118.0).show(ui, |ui| ink::label(ui, &mut app.thumbs, text, words, 16.0));
    });
    // A red edge, as on a page of a roll of arms.
    let edge = egui::Rect::from_min_size(r.response.rect.min, vec2(3.0, r.response.rect.height()));
    ui.painter().rect_filled(edge, egui::CornerRadius { nw: 8, sw: 8, ne: 0, se: 0 }, t.accent);
    if copied {
        ui.ctx().copy_text(text.to_string());
        app.say(ui.ctx(), "Copied");
    } else if edit {
        // Only blazon can be read back.
        let text = live.heraldic.clone();
        app.panels.blazon.editor.set(text);
    }
}

/// Heading with buttons at the right end of its line.
fn titled(ui: &mut Ui, title: &str, buttons: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.label(RichText::new(title).font(theme::heading(18.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            buttons(ui);
        });
    });
}

/// Two or three alternatives side by side, one of them lit.
fn choice<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, options: &[(T, &str, &str)]) {
    let t = tones(ui);
    let gap = 3.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    ui.painter().rect_filled(rect, 7.0, t.sunken);
    let w = (rect.width() - gap) / options.len() as f32;
    for (i, (v, name, tip)) in options.iter().enumerate() {
        let r = egui::Rect::from_min_size(rect.min + vec2(gap + w * i as f32, gap), vec2(w - gap, rect.height() - 2.0 * gap));
        let on = value == v;
        let resp = ui.interact(r, ui.scope_id().with(("choice", name)), Sense::click()).on_hover_text(*tip);
        if on || resp.hovered() {
            ui.painter().rect_filled(r, 5.0, if on { t.raised } else { t.panel });
        }
        let font = if on { theme::bold(14.5) } else { egui::FontId::proportional(14.5) };
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, name, font, if on { t.text } else { t.weak });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, *name));
        if resp.clicked() {
            *value = *v;
        }
    }
}

/// One line under the canvas; a click opens this panel.
pub fn status(app: &mut App, ui: &mut Ui) {
    refresh(app, ui);
    let state = &app.panels.blazon;
    let Some(live) = &state.live else { return };
    let row = egui::Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 20.0));
    let r = ui.interact(row, ui.scope_id().with("status"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.horizontal(|ui| {
        let ink = if r.hovered() { tones(ui).text } else { tones(ui).weak };
        ui.label(RichText::new(icons::SCROLL).font(theme::icon(16.0)).color(ink));
        // Lettering may have several lines; here there is room for one.
        let text = live.text(&app.studio.doc, state.plain).replace('\n', " ");
        ui.add(egui::Label::new(RichText::new(text).color(ink)).truncate().selectable(false));
    });
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Open the blazon"));
    if r.clicked() {
        app.show_tool(Tool::Blazon);
    }
}
