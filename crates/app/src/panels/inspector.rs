//! Settings of whatever is selected.

use super::field::line_editor;
use crate::app::App;
use crate::studio::{layer_label, Selection};
use crate::widgets::{count, fill_editor, ink_button, kind_picker, optional_ink, row, section, slider, Kit};
use eframe::egui::{self, Ui};
use tabard_core::*;

pub fn show(app: &mut App, ui: &mut Ui) {
    let Selection::Layer(id) = app.studio.selection else {
        ui.weak("Select something on the canvas to change it.");
        return;
    };
    let mut enter = false;
    let (studio, mut kit) = app.split();
    let Some(layer) = studio.selected_layer_mut() else { return };
    ui.push_id(id, |ui| {
        let hint = layer_label(&Layer { name: String::new(), ..layer.clone() });
        ui.add(egui::TextEdit::singleline(&mut layer.name).hint_text(hint).desired_width(f32::INFINITY));
        match &mut layer.kind {
            LayerKind::Ordinary(o) => ordinary(ui, &mut kit, o),
            LayerKind::Charges(g) => charge(ui, &mut kit, g),
            LayerKind::Text(t) => text_item(ui, &mut kit, t),
            LayerKind::Inset(i) => {
                enter = crate::widgets::primary(ui, "Edit these arms").clicked();
                kind_picker(ui, &mut kit, "Shape", shapes::ALL, &mut i.shape.kind, &|id| Document::new(id, id, Coat::plain("gules")));
                stroke(ui, &mut kit, "Edge", &mut i.edge);
            }
            LayerKind::Drawing(d) => drawing(ui, &mut kit, d),
        }
        if let Some(t) = layer.transform_mut() {
            section(ui, "Position", true, |ui| transform(ui, t));
        }
        section(ui, "Effects", false, |ui| {
            slider(ui, "Opacity", &mut layer.opacity, 0.0..=1.0, 1.0);
            slider(ui, "Shadow", &mut layer.shadow, 0.0..=1.0, 0.0);
        });
    });
    if enter {
        studio.enter(CoatStep::Inset(id));
    }
}

fn stroke(ui: &mut Ui, kit: &mut Kit, label: &str, s: &mut Stroke) {
    row(ui, label, |ui| {
        ink_button(ui, &kit.palette, &mut s.ink);
        ui.spacing_mut().slider_width = (ui.available_width() - 62.0).max(50.0);
        ui.add(egui::Slider::new(&mut s.width, 0.0..=0.06).max_decimals(3));
    });
}

fn transform(ui: &mut Ui, t: &mut Transform) {
    slider(ui, "Size", &mut t.size, 0.02..=2.0, 0.7);
    slider(ui, "Across", &mut t.x, 0.0..=1.0, 0.5);
    slider(ui, "Down", &mut t.y, 0.0..=1.0, 0.5);
    slider(ui, "Rotate", &mut t.rotate, -180.0..=180.0, 0.0);
    slider(ui, "Stretch", &mut t.stretch, 0.3..=3.0, 1.0);
    ui.horizontal(|ui| {
        ui.checkbox(&mut t.flip_x, "Mirror");
        ui.checkbox(&mut t.flip_y, "Upside down");
    });
}

fn ordinary(ui: &mut Ui, kit: &mut Kit, o: &mut Ordinary) {
    kind_picker(ui, kit, "Kind", ordinaries::ALL, &mut o.kind, &|id| Document::new(id, "heater", Coat::plain("azure").with(Layer::ordinary(id, "or"))));
    ui.checkbox(&mut o.counterchanged, "Counterchanged");
    if !o.counterchanged {
        fill_editor(ui, kit, "Colour", &mut o.fill);
    }
    slider(ui, "Thickness", &mut o.size, 0.1..=3.0, 1.0);
    line_editor(ui, kit, &mut o.line);
    count(ui, "How many", &mut o.count, 1..=12);
    if o.count > 1 {
        slider(ui, "Spacing", &mut o.gap, 0.2..=3.0, 1.0);
    }
    stroke(ui, kit, "Edging", &mut o.edge);
    count(ui, "Cotises", &mut o.cotises, 0..=2);
    ui.checkbox(&mut o.voided, "Voided");
}

fn charge(ui: &mut Ui, kit: &mut Kit, g: &mut ChargeGroup) {
    ui.checkbox(&mut g.counterchanged, "Counterchanged");
    if !g.counterchanged {
        fill_editor(ui, kit, "Colour", &mut g.fill);
    }
    row(ui, "Details", |ui| optional_ink(ui, &kit.palette, &mut g.second, "gules".into()));
    row(ui, "More", |ui| ui.push_id("3", |ui| optional_ink(ui, &kit.palette, &mut g.third, "azure".into())));
    ui.checkbox(&mut g.proper, "Natural colours");
    ui.checkbox(&mut g.detail, "Inner lines");
    stroke(ui, kit, "Outline", &mut g.outline);
    let id = g.charge.clone();
    section(ui, "Arrangement", true, |ui| {
        let a = &mut g.arrangement;
        let changed = kind_picker(ui, kit, "Layout", arrange::ALL, &mut a.kind, &|k| {
            Document::new(k, "heater", Coat::plain("azure").with(Layer::charge("mullet", "or").grp(|g| g.arrangement = Arrangement::of(k, 6))))
        });
        if changed && a.kind != "single" && a.count < 2 {
            a.count = 3;
        }
        if a.kind != "single" {
            count(ui, "How many", &mut a.count, 1..=60);
            slider(ui, "Each", &mut a.item, 0.2..=3.0, 1.0);
            slider(ui, "Spread", &mut a.spread, 0.2..=2.0, 1.0);
            ui.checkbox(&mut a.follow, "Turn with the arrangement");
        }
    });
    if charges::get(&id).is_some_and(|c| c.parametric) {
        let mut n = g.params.points.unwrap_or(5);
        if count(ui, "Points", &mut n, 2..=32) {
            g.params.points = Some(n);
        }
    }
}

fn text_item(ui: &mut Ui, kit: &mut Kit, t: &mut TextItem) {
    ui.add(egui::TextEdit::multiline(&mut t.text).desired_rows(2).desired_width(f32::INFINITY));
    kind_picker(ui, kit, "Font", text::FONTS, &mut t.font, &|id| {
        Document::new(id, "square", Coat::plain("argent").with(Layer::text("Abc", "sable").at(0.5, 0.5, 0.3).txt(|t| t.font = id.into())))
    });
    row(ui, "Colour", |ui| ink_button(ui, &kit.palette, &mut t.ink));
    stroke(ui, kit, "Outline", &mut t.outline);
    slider(ui, "Letter gap", &mut t.tracking, -0.1..=0.6, 0.02);
    kind_picker(ui, kit, "Follows", text::PATHS, &mut t.path, &|id| {
        Document::new(id, "square", Coat::plain("argent").with(Layer::text("ARMORIAL", "sable").at(0.5, 0.5, 0.14).txt(|t| t.path = id.into())))
    });
    if let Some(label) = text::bend_label(&t.path) {
        slider(ui, label, &mut t.bend, if label == "Radius" { 0.05..=0.8 } else { -1.0..=1.0 }, 0.4);
    }
}

fn drawing(ui: &mut Ui, kit: &mut Kit, d: &mut Drawing) {
    let mut filled = d.fill.is_some();
    if ui.checkbox(&mut filled, "Filled").changed() {
        d.fill = filled.then(|| Fill::from("gules"));
    }
    if let Some(f) = &mut d.fill {
        fill_editor(ui, kit, "Colour", f);
    }
    stroke(ui, kit, "Line", &mut d.stroke);
    match &mut d.figure {
        Figure::Rect { aspect, round } => {
            slider(ui, "Proportion", aspect, 0.1..=8.0, 1.0);
            slider(ui, "Corners", round, 0.0..=0.5, 0.0);
        }
        Figure::Ellipse { aspect } => {
            slider(ui, "Proportion", aspect, 0.1..=8.0, 1.0);
        }
        Figure::Polygon { sides } => {
            count(ui, "Sides", sides, 3..=16);
        }
        Figure::Star { points, inner } => {
            count(ui, "Points", points, 3..=32);
            slider(ui, "Depth", inner, 0.1..=0.95, 0.4);
        }
        Figure::Path { closed, smooth, .. } => {
            ui.checkbox(closed, "Closed");
            ui.checkbox(smooth, "Smooth");
        }
        Figure::Shape { .. } => {
            ui.weak("Double-click the drawing to move its points.");
        }
        Figure::Arc { sweep, width } => {
            slider(ui, "Length", sweep, 5.0..=360.0, 180.0);
            slider(ui, "Band width", width, 0.02..=1.0, 0.3);
        }
        Figure::Ribbon { bend, tail } => {
            slider(ui, "Bend", bend, -1.0..=1.0, 0.35);
            slider(ui, "Tails", tail, 0.0..=1.0, 0.6);
        }
    }
}
