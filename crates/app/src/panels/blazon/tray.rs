//! Examples to try, and the illustrated glossary.

use super::{choice, editor, ink};
use crate::app::App;
use crate::theme::{self, tones};
use crate::widgets::{matches, search_box, tile};
use crate::icons;
use eframe::egui::{self, vec2, Rect, RichText, Sense, Ui};
use tabard_core::blazon::glossary::{self, Chapter, Entry};
use tabard_core::blazon::{self, roll::ROLL};
use tabard_core::Document;

#[derive(Clone, Copy, PartialEq, Default)]
enum Page {
    #[default]
    Examples,
    Glossary,
}

pub struct State {
    page: Page,
    chapter: Chapter,
}

impl Default for State {
    fn default() -> State {
        State { page: Page::default(), chapter: Chapter::Ordinaries }
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    ui.add_space(8.0);
    choice(ui, &mut app.panels.blazon.tray.page, &[(Page::Examples, "Famous arms", "Real coats of arms to start from"), (Page::Glossary, "Glossary", "What the words mean")]);
    // The rest of the panel scrolls by itself, so that the words above stay in sight.
    let room = ui.clip_rect().max.y - ui.cursor().min.y - 8.0;
    egui::ScrollArea::vertical().id_salt(("tray", app.panels.blazon.tray.page as u8)).max_height(room.max(280.0)).auto_shrink([false, false]).show(ui, |ui| {
        // Room for the scroll bar.
        ui.set_width(ui.available_width() - 6.0);
        match app.panels.blazon.tray.page {
            Page::Examples => examples(app, ui),
            Page::Glossary => words(app, ui),
        }
    });
}

fn examples(app: &mut App, ui: &mut Ui) {
    let query = search_box(ui, "roll");
    let hits: Vec<_> = ROLL.iter().filter(|e| matches(&query, &[e.name, e.blazon])).collect();
    if hits.is_empty() {
        ui.weak("No arms with that name or those words.");
    }
    let gap = 6.0;
    let cols = ((ui.available_width() + gap) / 92.0).floor().max(2.0);
    let size = (ui.available_width() + gap) / cols - gap;
    ui.spacing_mut().item_spacing = vec2(gap, 6.0);
    for row in hits.chunks(cols as usize) {
        ui.horizontal(|ui| {
            for e in row {
                // Reading a hundred blazons takes a moment, so only those in sight are, and once.
                let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                let tex = seen.then(|| app.thumbs.live(&format!("roll:{}", e.name), 0, 150, || example(e.blazon))).flatten();
                let editor = &mut app.panels.blazon.editor;
                let r = tile(ui, tex.as_ref(), e.name, size, editor.is(e.blazon)).on_hover_text(e.blazon);
                if r.clicked() {
                    editor.set(e.blazon.into());
                }
            }
        });
    }
}

fn example(text: &str) -> Document {
    let mut d = Document { coat: blazon::parse(text).map(|p| p.coat).unwrap_or_default(), ..Default::default() };
    d.background.margin = 0.02;
    d
}

fn words(app: &mut App, ui: &mut Ui) {
    let query = search_box(ui, "glossary");
    let asked = !query.trim().is_empty();
    if !asked {
        chapters(ui, &mut app.panels.blazon.tray.chapter);
    }
    let chapter = app.panels.blazon.tray.chapter;
    let hits: Vec<&Entry> = glossary::all().iter().filter(|e| if asked { e.matches(&query) } else { e.chapter == chapter }).collect();
    if hits.is_empty() {
        ui.weak("Nothing found. Try an everyday word, such as “cross”, “wavy” or “red”.");
    }
    for e in hits {
        if entry(app, ui, e) {
            let s = &mut app.panels.blazon.editor;
            match e.chapter {
                Chapter::Divisions => s.set_field(&e.insert),
                c => s.insert(&e.insert, c == Chapter::Ordinaries),
            }
            editor::focus(ui.ctx(), s);
        }
    }
}

fn chapters(ui: &mut Ui, current: &mut Chapter) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for c in Chapter::ALL {
            if ui.add(egui::Button::new(c.name()).selected(*current == c)).clicked() {
                *current = c;
            }
        }
    });
    ui.weak(current.about());
    ui.add_space(2.0);
}

/// Picture, word and meaning; true when it was chosen.
fn entry(app: &mut App, ui: &mut Ui, e: &Entry) -> bool {
    let t = tones(ui);
    let back = ui.painter().add(egui::Shape::Noop);
    let inner = ui.horizontal_top(|ui| {
        ui.add_space(4.0);
        ink::picture(ui, &mut app.thumbs, &e.picture_name(), &e.picture, 50.0);
        ui.vertical(|ui| {
            // Leaves room for the plus sign.
            ui.set_width(ui.available_width() - 24.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(egui::Label::new(RichText::new(&e.word).font(theme::bold(15.5))).selectable(false));
            ui.add(egui::Label::new(RichText::new(&e.plain).color(t.weak).size(14.0)).wrap().selectable(false));
        });
        ui.set_min_width(ui.available_width());
    });
    let rect = inner.response.rect.expand2(vec2(0.0, 2.0));
    let r = ui.interact(rect, ui.scope_id().with(("entry", e.chapter as u8, &e.id)), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &e.word));
    if r.hovered() {
        ui.painter().set(back, egui::Shape::rect_filled(rect, 6.0, t.raised));
        ui.painter().text(rect.right_center() - vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, icons::PLUS, theme::icon(16.0), t.text);
    }
    let tip = if e.chapter == Chapter::Divisions { format!("Make the field “{}”", e.insert) } else { format!("Add “{}” to your words", e.insert) };
    r.on_hover_text(tip).clicked()
}
