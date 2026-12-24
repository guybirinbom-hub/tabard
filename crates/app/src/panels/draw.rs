//! Drawing one's own figures: pen, brush, basic shapes, combining, and keeping them as charges.

use super::charges::{on_field, small_tile};
use super::import::choice;
use crate::app::App;
use crate::carry::{self, What};
use crate::library::{asset, free_place, with_site, Livery, DROPPED};
use crate::pen::{self, Brush};
use crate::theme::{self, tones};
use crate::widgets::{heading, ink_button, primary, row, section, slider, tile};
use crate::icons;
use eframe::egui::{self, vec2, Align2, RichText, Sense, Ui};
use tabard_core::geom::BoolOp;
use tabard_core::{draw, ChargeGroup, Coat, CustomArt, Drawing, Figure, Fill, Geom, Layer, LayerKind, Rgb, Stroke};

const LOCKED: &str = "This is locked. Unlock it to change it here.";

#[derive(Default)]
pub struct State {
    /// Name for the next saved charge.
    name: String,
    swap: bool,
}

/// Ready figures; the flag tells whether they are lines rather than areas.
fn figures() -> [(&'static str, Figure, bool); 12] {
    use Figure::*;
    [
        ("Rectangle", Rect { aspect: 1.5, round: 0.0 }, false),
        ("Circle", Ellipse { aspect: 1.0 }, false),
        ("Triangle", Polygon { sides: 3 }, false),
        ("Lozenge", Polygon { sides: 4 }, false),
        ("Hexagon", Polygon { sides: 6 }, false),
        ("Star", Star { points: 8, inner: 0.5 }, false),
        ("Ring", Arc { sweep: 360.0, width: 0.3 }, false),
        ("Arc", Arc { sweep: 180.0, width: 0.3 }, false),
        ("Ribbon", Ribbon { bend: 0.35, tail: 0.6 }, false),
        ("Line", Path { points: vec![(-0.5, 0.0), (0.5, 0.0)], closed: false, smooth: false }, true),
        ("Curve", Path { points: vec![(-0.5, 0.15), (-0.17, -0.15), (0.17, 0.15), (0.5, -0.15)], closed: false, smooth: true }, true),
        ("Hollow circle", Ellipse { aspect: 1.0 }, true),
    ]
}

fn figure(shape: Figure, line: bool, fill: Fill) -> Drawing {
    let stroke = if line { Stroke { ink: fill.main_ink(), width: 0.03 } } else { Stroke::default() };
    Drawing { figure: shape, fill: (!line).then_some(fill), stroke, ..Default::default() }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Draw");
    tools(app, ui);
    if app.pen.is_freehand() || app.pen.is_drawing_lines() {
        let mut ink = pen::ink(app);
        let palette = app.studio.doc.palette.clone();
        if row(ui, "Colour", |ui| ink_button(ui, &palette, &mut ink)) {
            app.pen.ink = Some(ink);
        }
    }
    if app.pen.is_freehand() {
        brush(app, ui);
    }
    let (selected, locked) = match app.studio.selected_layer().map(|l| (l.id, &l.kind, l.locked)) {
        Some((id, LayerKind::Drawing(_), locked)) => (Some(id), locked),
        _ => (None, false),
    };
    if let Some(id) = selected {
        if !app.pen.is_on() {
            let r = ui.add_enabled_ui(!locked, |ui| primary(ui, format!("{}  Edit the points", icons::BEZIER_CURVE))).inner;
            if r.on_hover_text("Or double-click the drawing").on_disabled_hover_text(LOCKED).clicked() {
                app.pen.edit(id);
            }
        }
        section(ui, "Combine with the figure below", true, |ui| combine(app, ui, id));
    }
    section(ui, "Ready figures", true, |ui| ready(app, ui));
    if drawings(app).next().is_some() {
        section(ui, "Keep as a charge", true, |ui| keep(app, ui, selected));
    }
    section(ui, "Arms within arms", false, |ui| small_shields(app, ui));
}

/// Large button with an icon above its name.
fn big_button(ui: &mut Ui, icon: &str, name: &str, tip: &str, width: f32, on: bool) -> bool {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 62.0), Sense::click());
    let (fill, ink) = if on { (t.accent, t.on_accent) } else if resp.hovered() { (t.raised, t.text) } else { (t.sunken, t.text) };
    ui.painter().rect(rect, 8.0, fill, egui::Stroke::new(1.0, t.line), egui::StrokeKind::Inside);
    ui.painter().text(rect.center() - vec2(0.0, 9.0), Align2::CENTER_CENTER, icon, theme::icon(25.0), ink);
    ui.painter().text(rect.center() + vec2(0.0, 18.0), Align2::CENTER_CENTER, name, egui::FontId::proportional(14.0), ink);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, name));
    resp.on_hover_text(tip).on_disabled_hover_text(LOCKED).clicked()
}

fn tools(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
        let (lines, free) = (app.pen.is_drawing_lines(), app.pen.is_freehand());
        if big_button(ui, icons::PEN_NIB, "Pen", "Click for corners, drag for curves. Click the first point to close the shape.", w, lines) {
            if lines { pen::leave(app) } else { app.pen.start_lines() }
        }
        if big_button(ui, icons::PAINT_BRUSH, "Brush", "Draw freely. The line is smoothed into curves.", w, free) {
            pen::leave(app);
            if !free { app.pen.start_freehand() }
        }
        if big_button(ui, icons::FLIP_HORIZONTAL, "Symmetrical", "Draw one half beside the middle line. The other half follows.", w, app.pen.mirror) {
            app.pen.mirror = !app.pen.mirror;
        }
    });
}

fn brush(app: &mut App, ui: &mut Ui) {
    choice(ui, &mut app.pen.brush, &[
        (Brush::Swell, "Quill", "The stroke swells in the middle and runs out thin"),
        (Brush::Even, "Even line", "The same width everywhere. You can change it later"),
        (Brush::Filled, "Filled", "The outline you draw is closed and filled"),
    ]);
    if app.pen.brush != Brush::Filled {
        slider(ui, "Width", &mut app.pen.width, 0.004..=0.15, 0.03);
    }
    slider(ui, "Smoothness", &mut app.pen.smooth, 0.0..=1.0, 0.4);
}

fn ready(app: &mut App, ui: &mut Ui) {
    let livery = Livery::of(app);
    let gap = 6.0;
    let size = (ui.available_width() - 3.0 * gap) / 4.0;
    for row in figures().chunks(4) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (name, shape, line) in row {
                let tex = on_field(app, &format!("figure:{name}"), 150, &livery, |ink| {
                    let mut d = figure(shape.clone(), *line, ink.into());
                    d.transform.size = 0.66;
                    d.stroke.width *= 1.6;
                    vec![Layer::new(LayerKind::Drawing(d))]
                });
                let resp = small_tile(ui, tex.as_ref(), size, false).on_hover_text(*name);
                if resp.drag_started() {
                    pen::leave(app);
                }
                carry::offer(&resp, tex, || What::Layer(Box::new(Layer::new(LayerKind::Drawing(figure(shape.clone(), *line, "or".into()))).at(0.5, 0.5, DROPPED))));
                if resp.clicked() {
                    pen::leave(app);
                    let (spot, ink) = free_place(app);
                    let d = figure(shape.clone(), *line, ink.into());
                    app.studio.add(Layer::new(LayerKind::Drawing(d)).at(spot.x, spot.y, spot.size));
                }
            }
        });
    }
}

fn drawings(app: &App) -> impl Iterator<Item = (u64, &Drawing)> {
    app.studio.coat().layers.iter().filter(|l| l.visible).filter_map(|l| match &l.kind {
        LayerKind::Drawing(d) => Some((l.id, d)),
        _ => None,
    })
}

fn geom(app: &App) -> Option<Geom> {
    with_site(app, |s| Geom::rect(s.field))
}

fn combine(app: &mut App, ui: &mut Ui, id: u64) {
    let below = drawings(app).take_while(|d| d.0 != id).last().map(|(id, d)| (id, d.clone()));
    let above = drawings(app).find(|d| d.0 == id).map(|d| d.1.clone());
    let (Some((lower_id, lower)), Some(upper)) = (below, above) else {
        ui.label(RichText::new("Put another figure under this one, then join them, cut one out of the other, or keep only what they share.").color(tones(ui).weak));
        return;
    };
    let locked = app.studio.coat().layers.iter().any(|l| l.locked && (l.id == id || l.id == lower_id));
    ui.add_enabled_ui(!locked, |ui| ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let w = (ui.available_width() - 12.0) / 4.0;
        let ops = [
            (icons::UNITE, "Join", "One shape out of both", BoolOp::Union),
            (icons::SUBTRACT, "Cut out", "Cut this figure out of the one below", BoolOp::Subtract),
            (icons::INTERSECT, "Shared", "Keep only where they overlap", BoolOp::Intersect),
            (icons::EXCLUDE, "Except", "Leave out where they overlap", BoolOp::Xor),
        ];
        for (icon, name, tip, op) in ops {
            if big_button(ui, icon, name, tip, w, false) {
                let Some(g) = geom(app) else { return };
                let Some(new) = draw::combine(&lower, &upper, op, &g) else {
                    app.say(ui.ctx(), nothing_left(op));
                    return;
                };
                pen::leave(app);
                if let Some(l) = app.studio.coat_mut().layers.iter_mut().find(|l| l.id == lower_id) {
                    l.kind = LayerKind::Drawing(new);
                }
                app.studio.coat_mut().layers.retain(|l| l.id != id);
                app.studio.select_layer(lower_id);
            }
        }
    }));
}

/// Why two figures cannot be combined.
fn nothing_left(op: BoolOp) -> &'static str {
    match op {
        BoolOp::Subtract => "Nothing would be left: this figure covers the whole of the one below.",
        BoolOp::Xor => "Nothing would be left: the figures are the same.",
        BoolOp::Intersect | BoolOp::Union => "Nothing would be left: the figures do not overlap.",
    }
}

fn keep(app: &mut App, ui: &mut Ui, selected: Option<u64>) {
    let all: Vec<u64> = drawings(app).map(|d| d.0).collect();
    ui.label(RichText::new("Store the drawing under “My own” in Charges. There it can be coloured, repeated and used in other designs.").color(tones(ui).weak));
    ui.add(egui::TextEdit::singleline(&mut app.panels.draw.name).hint_text("Name of the charge").desired_width(f32::INFINITY));
    ui.checkbox(&mut app.panels.draw.swap, "Also turn it into a charge here");
    let mut ids = None;
    if let Some(id) = selected.or(all.first().copied().filter(|_| all.len() == 1)) {
        if ui.button(format!("{}  Keep this drawing", icons::FLOPPY_DISK)).clicked() {
            ids = Some(vec![id]);
        }
    }
    if all.len() > 1 && ui.button(format!("{}  Keep all {} together", icons::STACK, all.len())).clicked() {
        ids = Some(all);
    }
    if let Some(ids) = ids {
        let ctx = ui.ctx().clone();
        let locked = app.panels.draw.swap && any_locked(app, &ids);
        match store(app, &ids) {
            Ok(name) if locked => app.say(&ctx, format!("“{name}” is now under “My own” in Charges. The drawing is locked and stays as it is.")),
            Ok(name) => app.say(&ctx, format!("“{name}” is now under “My own” in Charges")),
            Err(e) => app.complain(&ctx, e),
        }
    }
}

fn any_locked(app: &App, ids: &[u64]) -> bool {
    app.studio.coat().layers.iter().any(|l| l.locked && ids.contains(&l.id))
}

fn store(app: &mut App, ids: &[u64]) -> Result<String, String> {
    let g = geom(app).ok_or("The design is still being drawn. Please try again.")?;
    let name = match app.panels.draw.name.trim() {
        "" => format!("Drawing {}", app.library.mine.len() + 1),
        n => n.chars().take(80).collect(),
    };
    let palette = app.studio.doc.palette.clone();
    let parts: Vec<Drawing> = drawings(app).filter(|d| ids.contains(&d.0)).map(|d| d.1.clone()).collect();
    let color = |d: &Drawing| d.fill.as_ref().map_or_else(|| palette.resolve(d.stroke.ink), |f| palette.resolve(f.main_ink()));
    let list: Vec<(&Drawing, Rgb, Rgb)> = parts.iter().map(|d| (d, color(d), palette.resolve(d.stroke.ink))).collect();
    let art = draw::to_art(&name, &list, &g)?;
    let swap = app.panels.draw.swap && !any_locked(app, ids);
    let kept = app.library.keep(&art);
    if !kept && !swap {
        return Err("There is no room for it under “My own”. Remove something there first.".into());
    }
    if swap {
        turn_into_charge(app, ids, &parts, &art, &g);
    }
    app.panels.draw.name.clear();
    if !kept {
        return Err(format!("“{name}” is a charge in this design only: there is no room for it under “My own”."));
    }
    Ok(name)
}

/// Replaces drawings by the charge made of them, in the same place and size.
fn turn_into_charge(app: &mut App, ids: &[u64], parts: &[Drawing], art: &CustomArt, g: &Geom) {
    let Some(b) = draw::bounds(parts, g) else { return };
    let charge = asset(&mut app.studio.doc, art);
    let first = &parts[0];
    let mut c = ChargeGroup { charge, fill: first.fill.clone().unwrap_or(first.stroke.ink.into()), ..Default::default() };
    let Some(at) = with_site(app, |s| s.fraction(s.to_doc * b.center())) else { return };
    (c.transform.x, c.transform.y, c.transform.size) = (at.0, at.1, b.width().max(b.height()) / g.unit);
    let others = art.tints.iter().skip(1).map(|t| t.0);
    let named = |rgb: Rgb| parts.iter().flat_map(|d| d.fill.iter().map(Fill::main_ink).chain([d.stroke.ink])).find(|i| app.studio.doc.palette.resolve(*i) == rgb);
    let mut others = others.map(named);
    (c.second, c.third) = (others.next().flatten(), others.next().flatten());
    pen::leave(app);
    let coat = app.studio.coat_mut();
    // It takes the place of the topmost drawing, so that what lay over that one still does.
    let Some(top) = coat.layers.iter_mut().rfind(|l| ids.contains(&l.id)) else { return };
    let id = top.id;
    *top = Layer { id, ..Layer::new(LayerKind::Charges(c)).named(&art.name) };
    coat.layers.retain(|l| l.id == id || !ids.contains(&l.id));
    app.studio.select_layer(id);
}

fn small_shields(app: &mut App, ui: &mut Ui) {
    ui.label(RichText::new("A small shield on the big one: a marriage, an office, a claim. Double-click it to change its arms.").color(tones(ui).weak));
    let livery = Livery::of(app);
    let gap = 6.0;
    let size = (ui.available_width() - 3.0 * gap) / 4.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (shape, name) in [("heater", "Shield"), ("oval", "Oval"), ("lozenge", "Lozenge"), ("circle", "Round")] {
            let inset = |ink| Layer::inset(shape, Coat::plain(ink));
            let tex = on_field(app, &format!("inset:{shape}"), 150, &livery, |ink| vec![inset(ink).at(0.5, 0.5, 0.7)]);
            let resp = tile(ui, tex.as_ref(), name, size, false);
            if resp.drag_started() || resp.clicked() {
                pen::leave(app);
            }
            carry::offer(&resp, tex, || What::Layer(Box::new(inset("or".into()).at(0.5, 0.5, DROPPED))));
            if resp.clicked() {
                let (spot, ink) = free_place(app);
                app.studio.add(inset(ink).at(spot.x, spot.y, spot.size.min(0.45)));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_figures_have_outlines() {
        let g = Geom::rect(tabard_core::kurbo::Rect::new(0.0, 0.0, 1000.0, 1200.0));
        for (name, shape, line) in figures() {
            let d = figure(shape, line, "or".into());
            assert!(draw::bounds(&[d], &g).is_some_and(|b| b.width() > 100.0), "{name}");
        }
    }

    #[test]
    fn every_way_of_combining_says_why_nothing_is_left() {
        let g = Geom::rect(tabard_core::kurbo::Rect::new(0.0, 0.0, 1000.0, 1200.0));
        let sized = |size: f64, x: f64| {
            let mut d = figure(Figure::Rect { aspect: 1.0, round: 0.0 }, false, "or".into());
            (d.transform.size, d.transform.x) = (size, x);
            d
        };
        assert!(draw::combine(&sized(0.2, 0.5), &sized(0.6, 0.5), BoolOp::Subtract, &g).is_none());
        assert!(nothing_left(BoolOp::Subtract).contains("covers"));
        assert!(draw::combine(&sized(0.2, 0.2), &sized(0.2, 0.8), BoolOp::Intersect, &g).is_none());
        assert!(nothing_left(BoolOp::Intersect).contains("do not overlap"));
        assert!(draw::combine(&sized(0.2, 0.5), &sized(0.2, 0.5), BoolOp::Xor, &g).is_none());
        assert!(nothing_left(BoolOp::Xor).contains("the same"));
    }
}
