//! Outline of the field.

use crate::app::App;
use crate::widgets::{heading, kind_grid, slider};
use eframe::egui::Ui;
use tabard_core::{shapes, Coat, Document, Fill, Shape};

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Shape");
    let (studio, mut kit) = app.split();
    let shape = &mut studio.doc.shape;
    if shapes::resizable(&shape.kind) {
        slider(ui, "Proportion", &mut shape.ratio, 0.3..=3.0, 1.5);
        ui.horizontal_wrapped(|ui| {
            for (name, r) in [("1:1", 1.0), ("4:3", 4.0 / 3.0), ("3:2", 1.5), ("5:3", 5.0 / 3.0), ("2:1", 2.0), ("8:11", 8.0 / 11.0)] {
                if ui.selectable_label((shape.ratio - r).abs() < 1e-3, name).clicked() {
                    shape.ratio = r;
                }
            }
        });
    }
    slider(ui, "Detail", &mut shape.param, 0.0..=1.0, 0.5);
    let make = |id: &str| Document::new(id, id, Coat::divided("per_pale", vec![Fill::from("gules"), Fill::from("or")]));
    if let Some(id) = kind_grid(ui, &mut kit, "shape", shapes::ALL, &shape.kind, &make) {
        *shape = Shape::of(&id);
        app.canvas.fit();
    }
}
