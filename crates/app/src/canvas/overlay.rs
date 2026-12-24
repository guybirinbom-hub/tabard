//! What is drawn over the design: selection, handles, guides, grid and rulers.

use super::{drag, extent, frame, ink_at, layer_box, pick, snap, thick, Map, RULER};
use crate::app::App;
use crate::studio::Selection;
use crate::theme::{self, tones, Tones};
use crate::{inks, widgets};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CursorIcon, Painter, Pos2, Rect, Response, Shape, Stroke, StrokeKind, Ui};
use tabard_core::kurbo::{self, BezPath, PathEl, Point};
use tabard_core::{geom, Ink, LayerKind};

/// Outlines and guides, in a colour that no tincture comes near.
pub const HINT: Color32 = Color32::from_rgb(96, 208, 240);

pub fn show(app: &mut App, ui: &mut Ui, resp: &Response, p: &Painter, map: Map) {
    let t = tones(ui);
    if app.canvas.grid {
        grid(app, p, map, HINT.gamma_multiply(0.55));
    }
    let busy = app.canvas.drag.is_some() || app.canvas.marquee.is_some() || resp.is_pointer_button_down_on();
    if !busy {
        if let Some(at) = resp.hover_pos() {
            hover(app, p, map, at);
        }
    }
    if app.studio.selection == Selection::None {
        for r in crate::panels::around::marked(app) {
            dual(p, tabard_core::render::corners(r).map(|q| map.screen(q)).to_vec(), true);
        }
    }
    workplace(app, p, map);
    selection(app, p, map, &t);
    if let Some(d) = &app.canvas.drag {
        guides(app, d, p, map, &t);
        if let (Some(at), false) = (ui.ctx().pointer_latest_pos(), d.note.is_empty()) {
            pill(p, at + vec2(18.0, 20.0), Align2::LEFT_TOP, &d.note, &t);
        }
    }
    if let Some((a, b)) = app.canvas.marquee {
        p.rect(Rect::from_two_pos(a, b), 2.0, t.accent.gamma_multiply(0.15), Stroke::new(1.0, t.accent), StrokeKind::Middle);
    }
    type_text(app, ui, map);
}

/// Two-tone lines stay visible on any colour.
fn dual(p: &Painter, pts: Vec<Pos2>, closed: bool) {
    for (w, c) in [(3.2, Color32::from_black_alpha(140)), (1.5, Color32::from_rgb(255, 252, 240))] {
        let s = Stroke::new(w, c);
        p.add(if closed { Shape::closed_line(pts.clone(), s) } else { Shape::line(pts.clone(), s) });
    }
}

/// Small label on a dark ground.
pub fn pill(p: &Painter, at: Pos2, align: Align2, text: &str, t: &Tones) {
    let g = p.layout_no_wrap(text.to_owned(), theme::bold(13.0), t.panel);
    let r = align.anchor_size(at, g.size() + vec2(14.0, 6.0));
    let r = r.translate((p.clip_rect().max - r.max).min(egui::Vec2::ZERO));
    p.rect_filled(r, 6.0, t.text);
    p.galley(r.min + vec2(7.0, 3.0), g, t.panel);
}

fn outline(p: &Painter, map: Map, path: &BezPath, draw: impl Fn(&Painter, Vec<Pos2>)) {
    for poly in geom::flatten(path, 0.6 / f64::from(map.scale)) {
        if poly.len() > 1 {
            draw(p, poly.iter().map(|q| map.screen(*q)).collect());
        }
    }
}

/// Whether a layer is a drawing of lines alone, which enclose nothing.
pub fn is_line(app: &App, id: u64) -> bool {
    app.studio.doc.find_layer(id).is_some_and(|(_, l)| matches!(&l.kind, LayerKind::Drawing(d) if d.fill.is_none()))
}

/// The lines of such a drawing on the screen, open where they are.
pub fn lines(path: &BezPath, map: Map) -> Vec<Vec<Pos2>> {
    let mut out: Vec<Vec<Pos2>> = vec![];
    kurbo::flatten(path, 0.6 / f64::from(map.scale), |e| match (e, out.last_mut()) {
        (PathEl::MoveTo(q), _) => out.push(vec![map.screen(q)]),
        (PathEl::LineTo(q), Some(l)) => l.push(map.screen(q)),
        (PathEl::ClosePath, Some(l)) => l.push(l[0]),
        _ => {}
    });
    out
}

/// Outline of whatever a click would select.
fn hover(app: &mut App, p: &Painter, map: Map, at: Pos2) {
    let Some(thing) = pick::things_at(app, map.doc(at)).into_iter().next() else { return };
    let line = |p: &Painter, pts: Vec<Pos2>| {
        p.add(Shape::closed_line(pts.clone(), Stroke::new(3.6, Color32::from_black_alpha(110))));
        p.add(Shape::closed_line(pts, Stroke::new(1.8, HINT)));
    };
    match thing {
        pick::Thing::Layer(id) if !app.studio.is_selected(id) => {
            let (Some(b), Some((_, l))) = (layer_box(app, id), app.studio.doc.find_layer(id)) else { return };
            if is_line(app, id) {
                for pts in lines(&b.hit, map) {
                    p.add(Shape::line(pts.clone(), Stroke::new(3.6, Color32::from_black_alpha(110))));
                    p.add(Shape::line(pts, Stroke::new(1.8, HINT)));
                }
            } else if matches!(l.kind, LayerKind::Ordinary(_) | LayerKind::Inset(_) | LayerKind::Drawing(_)) {
                outline(p, map, &b.hit, line);
            } else {
                line(p, b.quad.map(|q| map.screen(q)).to_vec());
            }
        }
        pick::Thing::Part(path, i) if app.studio.coat().division.kind != "plain" && (path != app.studio.path || app.studio.selection != Selection::Part(i)) => {
            regions(app, &path, i, |r| outline(p, map, r, line));
        }
        _ => {}
    }
}

/// Calls `f` with the outline of every region that shows part `i`, or the arms inside it.
fn regions(app: &App, path: &[tabard_core::CoatStep], i: usize, f: impl Fn(&BezPath)) {
    let Some(pic) = &app.preview.picture else { return };
    let mut inside = path.to_vec();
    inside.push(tabard_core::CoatStep::Part(i));
    let own = pic.output.regions.iter().filter(|r| (r.part == i && r.coat == path) || r.coat.starts_with(&inside));
    own.for_each(|r| f(&r.path));
}

/// Outline of the arms being worked on, so that it is clear where new things go.
fn workplace(app: &App, p: &Painter, map: Map) {
    let Some((step, outside)) = app.studio.path.split_last() else { return };
    let line = |p: &Painter, pts| {
        p.add(Shape::closed_line(pts, Stroke::new(1.2, HINT.gamma_multiply(0.8))));
    };
    match step {
        tabard_core::CoatStep::Part(i) => regions(app, outside, *i, |r| outline(p, map, r, line)),
        tabard_core::CoatStep::Inset(id) => {
            if let Some(b) = layer_box(app, *id) {
                outline(p, map, &b.hit, line);
            }
        }
    }
}

fn selection(app: &mut App, p: &Painter, map: Map, t: &Tones) {
    match app.studio.selection {
        Selection::Layer(_) => {
            for id in app.studio.selected_ids() {
                if let (Some(b), true) = (layer_box(app, id), app.studio.selected_ids().len() > 1) {
                    p.add(Shape::closed_line(b.quad.map(|q| map.screen(q)).to_vec(), Stroke::new(1.2, HINT)));
                }
            }
            layer_frame(app, p, map, t);
        }
        Selection::Part(i) if app.studio.coat().division.kind != "plain" => {
            regions(app, &app.studio.path, i, |r| outline(p, map, r, |p, pts| dual(p, pts, true)));
        }
        _ => {}
    }
}

fn layer_frame(app: &mut App, p: &Painter, map: Map, t: &Tones) {
    let Some(o) = drag::outfit(app) else { return };
    let band = match (app.studio.selected_ids().as_slice(), app.studio.selected_layer().map(|l| &l.kind)) {
        ([id], Some(LayerKind::Ordinary(_))) => layer_box(app, *id),
        _ => None,
    };
    if let Some(b) = band {
        outline(&p.with_clip_rect(p.clip_rect()), map, &b.hit, |p, pts| dual(p, pts, true));
        if app.canvas.drag.is_none() {
            if let Some(f) = frame::active(app) {
                for g in thick::grips(app, &f) {
                    let (at, d) = (map.screen(f.to_doc * g.at), g.dir);
                    let across = vec2(-d.y as f32, d.x as f32) * 9.0;
                    p.line_segment([at - across, at + across], Stroke::new(7.0, t.accent));
                    p.line_segment([at - across * 0.85, at + across * 0.85], Stroke::new(4.0, t.on_accent));
                }
            }
        }
        return;
    }
    let h = drag::handles(&o, map);
    dual(p, h.corners.to_vec(), true);
    if !o.corners || app.canvas.drag.is_some() {
        return;
    }
    dual(p, vec![h.sides[2], h.rotate], false);
    let knob = |c: Pos2, s: f32| {
        p.rect(Rect::from_center_size(c, vec2(s, s)), 2.5, t.on_accent, Stroke::new(1.6, t.accent), StrokeKind::Middle);
    };
    if o.sides && drag::roomy(&h) {
        h.sides.iter().for_each(|c| knob(*c, 7.0));
    }
    h.corners.iter().for_each(|c| knob(*c, 10.0));
    p.circle(h.rotate, 6.0, t.on_accent, Stroke::new(1.6, t.accent));
}

fn guides(app: &App, d: &drag::Drag, p: &Painter, map: Map, t: &Tones) {
    let at = |q: Point| map.screen(d.frame.to_doc * q);
    for g in &app.canvas.guides {
        p.line_segment([at(g.a), at(g.b)], Stroke::new(3.0, Color32::from_black_alpha(90)));
        p.line_segment([at(g.a), at(g.b)], Stroke::new(1.5, HINT));
        let Some((from, to)) = g.gap else { continue };
        let upright = (g.a.x - g.b.x).abs() < 1e-6;
        let (mid, size) = ((from + to) / 2.0, if upright { d.frame.field.height() } else { d.frame.field.width() });
        let q = if upright { Point::new(g.a.x, mid) } else { Point::new(mid, g.a.y) };
        let text = format!("{:.0} %", (to - from) / size * 100.0);
        if text != "0 %" {
            pill(p, at(q), Align2::CENTER_CENTER, &text, t);
        }
    }
}

/// Twelfths of the field, the halves and thirds heavier.
fn grid(app: &App, p: &Painter, map: Map, color: Color32) {
    let Some(f) = frame::active(app) else { return };
    let r = f.field;
    for i in 0..=snap::GRID {
        let k = f64::from(i) / f64::from(snap::GRID);
        let w = if i % 6 == 0 { 1.6 } else if i % 4 == 0 { 1.1 } else { 0.6 };
        let line = |a, b| p.line_segment([map.screen(f.to_doc * a), map.screen(f.to_doc * b)], Stroke::new(w, color));
        let (x, y) = (r.x0 + r.width() * k, r.y0 + r.height() * k);
        line(Point::new(x, r.y0), Point::new(x, r.y1));
        line(Point::new(r.x0, y), Point::new(r.x1, y));
    }
}

/// Rulers in hundredths of the field, along the top and the left edge.
pub fn rulers(app: &App, ui: &Ui, resp: &Response, p: &Painter, map: Map, area: Rect) {
    let Some(f) = frame::active(app) else { return };
    let t = tones(ui);
    let top = Rect::from_min_size(area.min, vec2(area.width(), RULER));
    let left = Rect::from_min_size(area.min, vec2(RULER, area.height()));
    p.rect_filled(top, 0.0, t.panel);
    p.rect_filled(left, 0.0, t.panel);
    let corners = [f.field.origin(), Point::new(f.field.x1, f.field.y1)].map(|q| map.screen(f.to_doc * q));
    let marks = |a: f32, b: f32| {
        // Labels at least 45 pixels apart.
        let step = [5, 10, 25, 50, 100].into_iter().find(|s| (b - a).abs() * *s as f32 / 100.0 > 45.0).unwrap_or(100);
        let minor = (step / 5).max(1);
        (-100 / minor..=200 / minor).map(move |i| i * minor).map(move |v| (v, a + (b - a) * v as f32 / 100.0, v % step == 0))
    };
    let small = theme::bold(10.5);
    for (v, x, big) in marks(corners[0].x, corners[1].x) {
        if x > area.min.x + RULER {
            p.vline(x, egui::Rangef::new(area.min.y + if big { 11.0 } else { 15.0 }, area.min.y + RULER), Stroke::new(1.0, t.weak));
            if big {
                p.text(pos2(x, area.min.y + 1.0), Align2::CENTER_TOP, v, small.clone(), t.weak);
            }
        }
    }
    for (v, y, big) in marks(corners[0].y, corners[1].y) {
        if y > area.min.y + RULER {
            p.hline(egui::Rangef::new(area.min.x + if big { 14.0 } else { 16.0 }, area.min.x + RULER), y, Stroke::new(1.0, t.weak));
            if big {
                p.text(pos2(area.min.x + 1.0, y), Align2::LEFT_BOTTOM, v, small.clone(), t.weak);
            }
        }
    }
    p.rect_filled(Rect::from_min_size(area.min, vec2(RULER, RULER)), 0.0, t.panel);
    if let Some(at) = resp.hover_pos() {
        p.vline(at.x, top.y_range(), Stroke::new(1.5, t.accent));
        p.hline(left.x_range(), at.y, Stroke::new(1.5, t.accent));
    }
}

/// Eyedropper: shows the colour under the pointer and takes it when clicked.
pub fn probe(app: &mut App, ui: &Ui, resp: &Response, p: &Painter, map: Map) {
    let t = tones(ui);
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        return inks::finish_probe(ui.ctx(), None);
    }
    let Some(at) = resp.hover_pos() else { return };
    ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
    let exact = ui.input(|i| i.modifiers.shift);
    let Some((own, seen)) = ink_at(app, map, at) else {
        pill(p, at + vec2(18.0, 18.0), Align2::LEFT_TOP, "Nothing here", &t);
        return;
    };
    let ink = if exact { Ink::Custom(seen) } else { own };
    let c = at + vec2(34.0, -34.0);
    p.circle(c, 24.0, widgets::color(app.studio.doc.palette.resolve(ink)), Stroke::new(3.0, t.on_accent));
    p.circle_stroke(c, 26.0, Stroke::new(1.0, Color32::from_black_alpha(150)));
    pill(p, at + vec2(18.0, 14.0), Align2::LEFT_TOP, &inks::describe(ink), &t);
    if resp.clicked() {
        inks::finish_probe(ui.ctx(), Some(ink));
    }
}

/// Field for typing over a text that was double-clicked.
fn type_text(app: &mut App, ui: &mut Ui, map: Map) {
    let Some((id, started)) = app.canvas.typing else { return };
    let area = layer_box(app, id).map(|b| {
        let r = map.screen_rect(b.to_doc.transform_rect_bbox(extent(&b)));
        Rect::from_center_size(pos2(r.center().x, r.max.y + 34.0), vec2(r.width().clamp(220.0, 420.0), 44.0))
    });
    let (before, text) = match app.studio.doc.find_layer_mut(id).map(|l| &mut l.kind) {
        Some(LayerKind::Text(t)) => (t.clone(), &mut t.text),
        _ => {
            app.canvas.typing = None;
            return;
        }
    };
    let Some(area) = area else {
        // It is hidden, or lies in arms that are. A field that nobody sees must not keep the keyboard.
        if app.preview.state().0 {
            app.canvas.typing = None;
        }
        return;
    };
    let area = area.translate((ui.clip_rect().max - vec2(8.0, 60.0) - area.max).min(egui::Vec2::ZERO));
    let t = tones(ui);
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(area));
    let edit = egui::TextEdit::multiline(text).desired_rows(1).font(theme::bold(18.0)).align(Align2::CENTER_CENTER).desired_width(f32::INFINITY);
    let out = egui::Frame::new().fill(t.panel).stroke(Stroke::new(1.5, t.accent)).corner_radius(8.0).inner_margin(6.0).show(&mut inner, |ui| ui.add(edit)).inner;
    if out.changed() {
        crate::panels::marks::keep_inside(app, id, &before);
    }
    if !started {
        out.request_focus();
        app.canvas.typing = Some((id, true));
    } else if out.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.canvas.typing = None;
    }
}
