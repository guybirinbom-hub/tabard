//! Reading and writing blazon.

use crate::app::App;
use crate::widgets::{heading, primary};
use eframe::egui::{self, Ui};
use tabard_core::{blazon, Document};

#[derive(Default)]
pub struct State {
    text: String,
    notes: Vec<String>,
}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "This design");
    ui.label(blazon::describe(&app.studio.doc));
    heading(ui, "Draw from a blazon");
    let s = &mut app.panels.blazon;
    ui.add(egui::TextEdit::multiline(&mut s.text).hint_text("Azure, a bend Or between two mullets Argent").desired_width(f32::INFINITY));
    if primary(ui, "Draw it").clicked() {
        match blazon::parse(&s.text) {
            Ok(p) => {
                s.notes = p.notes;
                let doc = Document { coat: p.coat, ..app.studio.doc.clone() };
                app.studio.replace(doc);
            }
            Err(e) => s.notes = vec![e],
        }
    }
    for n in &app.panels.blazon.notes {
        ui.weak(n);
    }
}

/// One line under the canvas.
pub fn status(app: &mut App, ui: &mut Ui) {
    ui.add(egui::Label::new(egui::RichText::new(blazon::describe(&app.studio.doc)).weak()).truncate());
}
