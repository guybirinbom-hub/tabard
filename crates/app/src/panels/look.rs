//! Rendering style and palette.

use crate::app::App;
use crate::widgets::{all_palettes, heading, kind_grid, palette_strip, section, slider};
use eframe::egui::Ui;
use tabard_core::{style, Document};

#[derive(Default)]
pub struct State {}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Style");
    let base = Document { background: Default::default(), ..app.studio.doc.clone() };
    let key = format!("{}", app.studio.doc.name);
    let (studio, mut kit) = app.split();
    let s = &mut studio.doc.style;
    slider(ui, "Strength", &mut s.amount, 0.0..=1.0, 0.5);
    slider(ui, "Lines", &mut s.outline, 0.0..=3.0, 1.0);
    let make = |id: &str| {
        let mut d = base.clone();
        d.style.kind = id.into();
        d
    };
    if let Some(id) = kind_grid(ui, &mut kit, &format!("style:{key}"), style::ALL, &s.kind, &make) {
        s.kind = id;
    }
    section(ui, "Palette", true, |ui| {
        for p in all_palettes() {
            if palette_strip(ui, p, studio.doc.palette.name == p.name).clicked() {
                studio.doc.palette = p.clone();
            }
        }
    });
}
