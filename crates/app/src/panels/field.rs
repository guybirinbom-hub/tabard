//! Division of the field, and ordinaries laid over it.

use super::{add, sample};
use crate::app::App;
use crate::studio::Selection;
use crate::widgets::{count, fill_editor, heading, kind_grid, kind_picker, section, slider, Kit};
use crate::icons;
use eframe::egui::Ui;
use tabard_core::{divisions, lines, ordinaries as ord, Coat, CoatStep, Division, Document, Fill, Layer, Line, Part};

const PAIR: [&str; 6] = ["gules", "argent", "azure", "or", "vert", "sable"];

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Field");
    parts(app, ui);
    section(ui, "Division", true, |ui| {
        let kind = app.studio.coat().division.kind.clone();
        let base = sample(app, Coat::default());
        let make = |id: &str| Document {
            coat: Coat::divided(id, PAIR[..2].iter().map(|c| Fill::from(*c)).collect()),
            ..base.clone()
        };
        let (studio, mut kit) = app.split();
        division_options(ui, &mut kit, &mut studio.coat_mut().division);
        let salt = format!("division:{}", base.shape.kind);
        if let Some(id) = kind_grid(ui, &mut kit, &salt, divisions::ALL, &kind, &make) {
            set_division(studio.coat_mut(), id);
        }
    });
}

fn division_options(ui: &mut Ui, kit: &mut Kit, d: &mut Division) {
    if d.kind == "plain" {
        return;
    }
    line_editor(ui, kit, &mut d.line);
    count(ui, "Pieces", &mut d.count, 2..=24);
    slider(ui, "Shift", &mut d.offset, -1.0..=1.0, 0.0);
}

/// Changes the division, adding colours when it needs more than there are.
fn set_division(coat: &mut Coat, id: String) {
    coat.division.kind = id;
    let wanted = if coat.division.kind == "plain" { 1 } else { 2 };
    while coat.parts.len() < wanted {
        let used: Vec<_> = coat.parts.iter().map(|p| p.fill.main_ink()).collect();
        let next = PAIR.iter().find(|c| !used.contains(&(**c).into())).unwrap_or(&"or");
        coat.parts.push(Part::from(Fill::from(*next)));
    }
}

/// Colours of the parts, each of which can become a coat of its own.
fn parts(app: &mut App, ui: &mut Ui) {
    let selected = super::is_part_selected(app);
    let mut enter = None;
    let mut remove = None;
    let (studio, mut kit) = app.split();
    let coat = studio.coat_mut();
    let n = coat.parts.len();
    for (i, p) in coat.parts.iter_mut().enumerate() {
        let label = if n == 1 { "Colour".into() } else if selected == Some(i) { format!("Part {} ◂", i + 1) } else { format!("Part {}", i + 1) };
        ui.push_id(i, |ui| {
            if p.coat.is_some() {
                ui.horizontal(|ui| {
                    ui.label(&label);
                    if ui.button("Edit its arms").clicked() {
                        enter = Some(i);
                    }
                    if ui.button("Back to a colour").clicked() {
                        p.coat = None;
                    }
                });
                return;
            }
            fill_editor(ui, &mut kit, &label, &mut p.fill);
            if n > 1 {
                ui.horizontal(|ui| {
                    if ui.small_button("Give it its own arms").clicked() {
                        p.coat = Some(Box::new(Coat::plain(p.fill.clone())));
                        enter = Some(i);
                    }
                    if n > 2 && ui.small_button("Remove").clicked() {
                        remove = Some(i);
                    }
                });
            }
        });
    }
    if let Some(i) = remove {
        coat.parts.remove(i);
    }
    if coat.division.kind != "plain" && n < 24 && ui.button(format!("{}  Add a colour", icons::PLUS)).clicked() {
        coat.parts.push(Part::from(Fill::from("or")));
        studio.selection = Selection::Part(n);
    }
    if let Some(i) = enter {
        studio.enter(CoatStep::Part(i));
    }
}

pub fn line_editor(ui: &mut Ui, kit: &mut Kit, line: &mut Line) {
    kind_picker(ui, kit, "Edge", lines::ALL, &mut line.kind, &|id| {
        Document::new(id, "square", Coat::divided("per_fess", vec![Fill::from("gules"), Fill::from("argent")]).line(id))
    });
    if line.kind != "plain" {
        slider(ui, "Edge size", &mut line.scale, 0.3..=3.0, 1.0);
        slider(ui, "Edge depth", &mut line.depth, 0.0..=2.5, 1.0);
    }
}

pub fn ordinaries(app: &mut App, ui: &mut Ui) {
    heading(ui, "Bands and borders");
    ui.weak("Click to lay one over the field.");
    let base = sample(app, Coat::default());
    let make = |id: &str| Document { coat: Coat::plain("azure").with(Layer::ordinary(id, "or")), ..base.clone() };
    let salt = format!("ordinary:{}", base.shape.kind);
    let (_, mut kit) = app.split();
    if let Some(id) = kind_grid(ui, &mut kit, &salt, ord::ALL, "", &make) {
        add(app, Layer::ordinary(&id, "or"));
    }
}
