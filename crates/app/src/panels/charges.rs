//! The charge browser.

use super::add;
use crate::app::App;
use crate::widgets::{heading, search_box, tile};
use crate::icons;
use eframe::egui::{self, vec2, Rect, Ui};
use tabard_core::{charges, Coat, Document, Layer};

#[derive(Default)]
pub struct State {
    pub group: Option<String>,
}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Charges");
    let query = search_box(ui, "charges");
    if ui.button(format!("{}  Import your own SVG…", icons::UPLOAD_SIMPLE)).clicked() {
        app.files.open();
    }
    let list: Vec<_> = charges::all().iter().filter(|c| crate::widgets::matches(&query, &[&c.name, &c.tags, &c.group])).collect();
    let cols = ((ui.available_width() + 6.0) / 92.0).floor().max(2.0) as usize;
    let size = (ui.available_width() + 6.0) / cols as f32 - 6.0;
    let row_height = size + 20.0;
    let mut chosen = None;
    egui::ScrollArea::vertical().id_salt("charge grid").show_rows(ui, row_height, list.len().div_ceil(cols), |ui, rows| {
        for r in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for c in list.iter().skip(r * cols).take(cols) {
                    let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                    let tex = seen.then(|| app.thumbs.get(&format!("charge:{}", c.id), 160, || picture(&c.id))).flatten();
                    if tile(ui, tex.as_ref(), &c.name, size, false).clicked() {
                        chosen = Some(c.id.clone());
                    }
                }
            });
        }
    });
    if let Some(id) = chosen {
        add(app, Layer::charge(&id, "or"));
    }
}

fn picture(id: &str) -> Document {
    let mut d = Document::new(id, "square", Coat::plain("azure").with(Layer::charge(id, "or").at(0.5, 0.5, 0.86)));
    d.style.frame = "none".into();
    d.background.margin = 0.0;
    d
}
