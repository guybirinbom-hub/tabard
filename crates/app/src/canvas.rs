//! The drawing area: shows the design; selects, moves, resizes and rotates things in it.

use crate::app::App;
use crate::studio::{layer_label, Selection};
use crate::theme::{self, tones};
use crate::{icons, styles, widgets};
use eframe::egui::{self, pos2, vec2, Color32, CursorIcon, Key, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2};
use tabard_core::kurbo::{self, Affine, Point, Shape as _};
use tabard_core::render::LayerBox;
use tabard_core::{Layer, LayerKind};

pub struct Canvas {
    /// 1 = design fits the window.
    pub zoom: f32,
    pub pan: Vec2,
    pub snap: bool,
    pub grid: bool,
    drag: Option<Drag>,
    /// Screen pixels per document unit in the last frame.
    scale: f32,
    /// Guides to show: snapped to the vertical / horizontal centre.
    guides: (bool, bool),
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas { zoom: 1.0, pan: Vec2::ZERO, snap: true, grid: false, drag: None, scale: 1.0, guides: (false, false) }
    }
}

#[derive(Clone)]
struct Drag {
    mode: Mode,
    layer: u64,
    /// Pointer and layer at the start, both used to compute the result from scratch each frame.
    from: Point,
    before: Layer,
    center: Point,
    field: kurbo::Rect,
    to_doc: Affine,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Move,
    Resize,
    Rotate,
}

/// Document ↔ screen.
#[derive(Clone, Copy)]
pub struct Map {
    origin: Pos2,
    scale: f32,
    view: kurbo::Rect,
}

impl Map {
    pub fn screen(&self, p: Point) -> Pos2 {
        self.origin + vec2((p.x - self.view.x0) as f32, (p.y - self.view.y0) as f32) * self.scale
    }

    fn doc(&self, p: Pos2) -> Point {
        let v = (p - self.origin) / self.scale;
        Point::new(v.x as f64 + self.view.x0, v.y as f64 + self.view.y0)
    }

    pub fn rect(&self) -> Rect {
        Rect::from_min_size(self.origin, vec2(self.view.width() as f32, self.view.height() as f32) * self.scale)
    }
}

impl Canvas {
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn fit(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    /// Pixels to render the design at, in steps so that zooming does not redraw continuously.
    fn wanted_pixels(&self, view: kurbo::Rect, ppp: f32) -> u32 {
        let px = view.width().max(view.height()) as f32 * self.scale * ppp;
        ((px / 256.0).ceil() * 256.0).clamp(256.0, 3072.0) as u32
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if styles::sheet(app, ui) {
        return;
    }
    let t = tones(ui);
    let area = ui.available_rect_before_wrap();
    let free = styles::free_area(app, ui.ctx(), area);
    let doc = styles::shown(app);
    let resp = ui.allocate_rect(area, Sense::click_and_drag());
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, t.desk);

    let view = app.preview.picture.as_ref().map_or(kurbo::Rect::new(0.0, 0.0, 1000.0, 1200.0), |p| p.output.view);
    let fit_area = free.shrink(28.0);
    let fit = (fit_area.width() / view.width() as f32).min(fit_area.height() / view.height() as f32).max(0.01);
    navigate(app, ui, &resp, free);
    let scale = fit * app.canvas.zoom;
    app.canvas.scale = scale;
    let size = vec2(view.width() as f32, view.height() as f32) * scale;
    let map = Map { origin: free.center() + app.canvas.pan - size / 2.0, scale, view };

    let long_side = app.canvas.wanted_pixels(view, ui.ctx().pixels_per_point());
    let opts = tabard_core::RenderOptions { draft: app.canvas.is_dragging(), ..Default::default() };
    app.preview.update(ui.ctx(), &doc, &opts, long_side);

    if doc.background.fill.is_none() && app.show_transparency {
        checkerboard(&painter, map.rect().intersect(area), t.sunken, t.panel);
    }
    if let Some(p) = &app.preview.picture {
        painter.image(p.texture.id(), map.rect(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    styles::over_canvas(app, ui, area, &map, &opts, long_side);
    if app.canvas.grid {
        draw_grid(app, &painter, map, t.text.gamma_multiply(0.22));
    }
    interact(app, ui, &resp, map);
    overlay(app, ui, &painter, map);
    context_menu(app, &resp);
    crate::vision::reminder(app, ui, area);
}

fn navigate(app: &mut App, ui: &egui::Ui, resp: &egui::Response, area: Rect) {
    let c = &mut app.canvas;
    if resp.dragged_by(egui::PointerButton::Middle)
        || (resp.dragged_by(egui::PointerButton::Primary) && ui.input(|i| i.key_down(Key::Space)))
    {
        c.pan += resp.drag_delta();
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    two_fingers(app, ui, resp);
    let c = &mut app.canvas;
    let Some(pointer) = resp.hover_pos() else { return };
    let (zoom, scroll) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta()));
    let factor = zoom * (scroll.y * 0.0022).exp();
    if (factor - 1.0).abs() > 1e-4 {
        let new = (c.zoom * factor).clamp(0.2, 24.0);
        let k = new / c.zoom;
        // Keep the point under the pointer in place.
        let from_center = pointer - area.center() - c.pan;
        c.pan -= from_center * (k - 1.0);
        c.zoom = new;
    }
}

/// Two fingers move the view. The first one may have begun to move a layer: that is taken back.
fn two_fingers(app: &mut App, ui: &egui::Ui, resp: &egui::Response) {
    let Some(touch) = ui.input(|i| i.multi_touch()).filter(|_| resp.is_pointer_button_down_on()) else { return };
    app.canvas.pan += touch.translation_delta;
    if let Some(d) = app.canvas.drag.take() {
        if let Some(l) = app.studio.selected_layer_mut().filter(|l| l.id == d.layer) {
            *l = d.before;
        }
    }
}

pub fn checkerboard(p: &egui::Painter, r: Rect, a: Color32, b: Color32) {
    p.rect_filled(r, 0.0, a);
    let s = 10.0;
    let clip = p.with_clip_rect(r);
    for iy in 0..(r.height() / s).ceil() as i32 {
        for ix in (iy % 2..(r.width() / s).ceil() as i32).step_by(2) {
            clip.rect_filled(Rect::from_min_size(r.min + vec2(ix as f32, iy as f32) * s, vec2(s, s)), 0.0, b);
        }
    }
}

fn draw_grid(app: &App, p: &egui::Painter, map: Map, color: Color32) {
    let Some(pic) = &app.preview.picture else { return };
    let f = pic.output.field;
    for i in 0..=12 {
        let k = i as f64 / 12.0;
        let w = if i % 6 == 0 { 1.5 } else if i % 3 == 0 { 1.0 } else { 0.5 };
        let (x, y) = (f.x0 + f.width() * k, f.y0 + f.height() * k);
        let line = |a, b| p.line_segment([map.screen(a), map.screen(b)], Stroke::new(w, color));
        line(Point::new(x, f.y0), Point::new(x, f.y1));
        line(Point::new(f.x0, y), Point::new(f.x1, y));
    }
}

fn selected_box(app: &App) -> Option<LayerBox> {
    let Selection::Layer(id) = app.studio.selection else { return None };
    app.preview.picture.as_ref()?.output.layers.iter().find(|b| b.id == id).cloned()
}

/// Topmost layer at a point; layers of the active coat win over those of coats around it.
fn hit(app: &App, p: Point) -> Option<u64> {
    let out = &app.preview.picture.as_ref()?.output;
    out.layers
        .iter()
        .rev()
        .find(|b| b.hit.winding(p) != 0 && app.studio.doc.find_layer(b.id).is_some_and(|(_, l)| !l.locked))
        .map(|b| b.id)
}

fn handles(b: &LayerBox, map: Map) -> ([Pos2; 4], Pos2) {
    let q = b.quad.map(|p| map.screen(p));
    let top = q[0] + (q[1] - q[0]) / 2.0;
    let bottom = q[3] + (q[2] - q[3]) / 2.0;
    let up = (top - bottom).normalized();
    (q, top + if up.is_finite() { up } else { vec2(0.0, -1.0) } * 26.0)
}

fn interact(app: &mut App, ui: &egui::Ui, resp: &egui::Response, map: Map) {
    let panning = ui.input(|i| i.key_down(Key::Space));
    let pointer = resp.interact_pointer_pos().or(resp.hover_pos());

    if resp.clicked() && !panning {
        if let Some(p) = pointer {
            click(app, map.doc(p));
        }
    }
    if resp.double_clicked() {
        if let Some(id) = pointer.and_then(|p| hit(app, map.doc(p))) {
            app.studio.select_layer(id);
            if matches!(app.studio.selected_layer().map(|l| &l.kind), Some(LayerKind::Inset(_))) {
                app.studio.enter(tabard_core::CoatStep::Inset(id));
            }
        }
    }

    let sel = selected_box(app);
    if resp.drag_started_by(egui::PointerButton::Primary) && !panning {
        // The press, not the current position: the pointer has already moved past the threshold.
        if let Some(at) = ui.input(|i| i.pointer.press_origin()) {
            start_drag(app, sel.as_ref(), at, map);
        }
    }
    if let (Some(d), Some(p)) = (app.canvas.drag.clone(), pointer) {
        let shift = ui.input(|i| i.modifiers.shift);
        let free = ui.input(|i| i.modifiers.command);
        apply_drag(app, &d, map.doc(p), shift, free);
        ui.ctx().set_cursor_icon(match d.mode {
            Mode::Move => CursorIcon::Grabbing,
            Mode::Resize => CursorIcon::ResizeNwSe,
            Mode::Rotate => CursorIcon::Alias,
        });
    }
    if !resp.dragged() {
        app.canvas.drag = None;
        app.canvas.guides = (false, false);
    }
    if app.canvas.drag.is_none() && resp.hovered() {
        if let (Some(b), Some(p)) = (&sel, resp.hover_pos()) {
            let (q, rot) = handles(b, map);
            if rot.distance(p) < 10.0 {
                ui.ctx().set_cursor_icon(CursorIcon::Alias);
            } else if q.iter().any(|c| c.distance(p) < 10.0) {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe);
            }
        }
    }
}

fn click(app: &mut App, p: Point) {
    if let Some(id) = hit(app, p) {
        app.studio.select_layer(id);
        return;
    }
    let region = app.preview.picture.as_ref().and_then(|pic| {
        pic.output.regions.iter().rev().find(|r| r.path.winding(p) != 0).map(|r| (r.coat.clone(), r.part))
    });
    match region {
        Some((path, part)) => app.studio.select_part(path, part),
        None => {
            app.studio.selection = Selection::None;
            app.studio.path.clear();
        }
    }
}

fn start_drag(app: &mut App, sel: Option<&LayerBox>, at: Pos2, map: Map) {
    let mut mode = Mode::Move;
    let mut target = sel.cloned();
    if let Some(b) = sel {
        let (q, rot) = handles(b, map);
        let transformable = app.studio.selected_layer().is_some_and(|l| l.transform().is_some());
        if transformable && rot.distance(at) < 12.0 {
            mode = Mode::Rotate;
        } else if transformable && q.iter().any(|c| c.distance(at) < 12.0) {
            mode = Mode::Resize;
        } else if b.hit.winding(map.doc(at)) == 0 {
            target = None;
        }
    }
    if target.is_none() {
        let Some(id) = hit(app, map.doc(at)) else { return };
        app.studio.select_layer(id);
        target = selected_box(app);
    }
    let (Some(b), Some(before)) = (target, app.studio.selected_layer().cloned()) else { return };
    if before.locked {
        return;
    }
    let center = b.quad.iter().fold(kurbo::Vec2::ZERO, |s, p| s + p.to_vec2()) / 4.0;
    app.canvas.drag = Some(Drag {
        mode,
        layer: b.id,
        from: map.doc(at),
        before,
        center: center.to_point(),
        field: b.field,
        to_doc: b.to_doc,
    });
}

fn apply_drag(app: &mut App, d: &Drag, now: Point, shift: bool, free: bool) {
    let snap = app.canvas.snap && !free;
    let reach = 7.0 / app.canvas.scale as f64;
    let mut guides = (false, false);
    let Some(layer) = app.studio.selected_layer_mut().filter(|l| l.id == d.layer) else { return };
    // Work in the field's own axes, so moving inside a tilted inset feels natural.
    let inv = d.to_doc.inverse();
    let mut delta = inv * now - inv * d.from;
    if shift && d.mode == Mode::Move {
        if delta.x.abs() > delta.y.abs() { delta.y = 0.0 } else { delta.x = 0.0 }
    }
    let (fx, fy) = (delta.x / d.field.width(), delta.y / d.field.height());
    match d.mode {
        Mode::Move => {
            let mut place = |x0: f64, y0: f64, home: f64| {
                let (mut x, mut y) = (x0 + fx, y0 + fy);
                if snap {
                    if (x - home).abs() * d.field.width() < reach { x = home; guides.0 = true; }
                    if (y - home).abs() * d.field.height() < reach { y = home; guides.1 = true; }
                }
                (x.clamp(-1.0, 2.0), y.clamp(-1.0, 2.0))
            };
            if let LayerKind::Ordinary(before) = &d.before.kind {
                let p = place(before.offset.0, before.offset.1, 0.0);
                if let LayerKind::Ordinary(o) = &mut layer.kind {
                    o.offset = p;
                }
            } else if let (Some(before), Some(t)) = (d.before.transform(), layer.transform_mut()) {
                (t.x, t.y) = place(before.x, before.y, 0.5);
            }
        }
        Mode::Resize => {
            if let (Some(before), Some(t)) = (d.before.transform(), layer.transform_mut()) {
                let k = now.distance(d.center) / d.from.distance(d.center).max(1e-6);
                t.size = (before.size * k).clamp(0.01, 5.0);
            }
        }
        Mode::Rotate => {
            if let (Some(before), Some(t)) = (d.before.transform(), layer.transform_mut()) {
                let angle = |p: Point| (p - d.center).atan2().to_degrees();
                let mut r = before.rotate + angle(now) - angle(d.from);
                if shift || snap {
                    let step = if shift { 15.0 } else { 45.0 };
                    let near = (r / step).round() * step;
                    if shift || (r - near).abs() < 3.0 {
                        r = near;
                    }
                }
                t.rotate = (r + 180.0).rem_euclid(360.0) - 180.0;
            }
        }
    }
    app.canvas.guides = guides;
}

fn overlay(app: &App, ui: &egui::Ui, p: &egui::Painter, map: Map) {
    let t = tones(ui);
    // Two-tone lines stay visible on any colour.
    let dual = |pts: Vec<Pos2>, closed: bool| {
        for (w, c) in [(3.0, Color32::from_black_alpha(130)), (1.4, t.on_accent)] {
            let s = Stroke::new(w, c);
            p.add(if closed { Shape::closed_line(pts.clone(), s) } else { Shape::line(pts.clone(), s) });
        }
    };
    if let Some(d) = &app.canvas.drag {
        let f = d.field;
        let ends = |a: Point, b: Point| vec![map.screen(d.to_doc * a), map.screen(d.to_doc * b)];
        let c = f.center();
        if app.canvas.guides.0 {
            p.add(Shape::line(ends(Point::new(c.x, f.y0), Point::new(c.x, f.y1)), Stroke::new(1.5, t.accent)));
        }
        if app.canvas.guides.1 {
            p.add(Shape::line(ends(Point::new(f.x0, c.y), Point::new(f.x1, c.y)), Stroke::new(1.5, t.accent)));
        }
    }
    match app.studio.selection {
        Selection::Layer(_) => {
            let Some(b) = selected_box(app) else { return };
            let (q, rot) = handles(&b, map);
            dual(q.to_vec(), true);
            if app.studio.selected_layer().is_some_and(|l| l.transform().is_some() && !l.locked) {
                let top = q[0] + (q[1] - q[0]) / 2.0;
                dual(vec![top, rot], false);
                for c in q {
                    let r = Rect::from_center_size(c, vec2(10.0, 10.0));
                    p.rect(r, 2.0, t.on_accent, Stroke::new(1.5, t.accent), StrokeKind::Middle);
                }
                p.circle(rot, 6.0, t.on_accent, Stroke::new(1.5, t.accent));
            }
        }
        Selection::Part(i) => {
            let Some(pic) = &app.preview.picture else { return };
            for r in pic.output.regions.iter().filter(|r| r.part == i && r.coat == app.studio.path) {
                for poly in tabard_core::geom::flatten(&r.path, 1.0) {
                    dual(poly.iter().map(|q| map.screen(*q)).collect(), true);
                }
            }
        }
        Selection::None => {}
    }
}

fn context_menu(app: &mut App, resp: &egui::Response) {
    if resp.secondary_clicked() {
        if let (Some(p), Some(pic)) = (resp.interact_pointer_pos(), &app.preview.picture) {
            let view = pic.output.view;
            let size = vec2(view.width() as f32, view.height() as f32) * app.canvas.scale;
            let map = Map { origin: resp.rect.center() + app.canvas.pan - size / 2.0, scale: app.canvas.scale, view };
            click(app, map.doc(p));
        }
    }
    resp.context_menu(|ui| layer_menu(app, ui));
}

/// Commands for the selected layer, shared with the layer list.
pub fn layer_menu(app: &mut App, ui: &mut egui::Ui) {
    ui.set_min_width(190.0);
    let s = &mut app.studio;
    let Some(label) = s.selected_layer().map(layer_label) else {
        if widgets::menu_item(ui, icons::CLIPBOARD, "Paste", s.can_paste()) {
            s.paste();
        }
        return;
    };
    ui.label(egui::RichText::new(label).font(theme::bold(14.0)));
    ui.separator();
    if widgets::menu_item(ui, icons::COPY, "Duplicate", true) {
        s.duplicate_selected();
    }
    if widgets::menu_item(ui, icons::CLIPBOARD, "Copy", true) {
        s.copy_selected();
    }
    if widgets::menu_item(ui, icons::CLIPBOARD, "Paste", s.can_paste()) {
        s.paste();
    }
    ui.separator();
    if widgets::menu_item(ui, icons::ARROW_UP, "Bring forward", true) {
        s.restack(1);
    }
    if widgets::menu_item(ui, icons::ARROW_DOWN, "Send backward", true) {
        s.restack(-1);
    }
    if let Some(l) = s.selected_layer_mut() {
        if let Some(t) = l.transform_mut() {
            ui.separator();
            if widgets::menu_item(ui, icons::FLIP_HORIZONTAL, "Flip left to right", true) {
                t.flip_x = !t.flip_x;
            }
            if widgets::menu_item(ui, icons::FRAME_CORNERS, "Centre", true) {
                (t.x, t.y) = (0.5, 0.5);
            }
        }
        ui.separator();
        let (icon, text) = if l.visible { (icons::EYE_SLASH, "Hide") } else { (icons::EYE, "Show") };
        if widgets::menu_item(ui, icon, text, true) {
            l.visible = !l.visible;
        }
        let (icon, text) = if l.locked { (icons::LOCK_SIMPLE_OPEN, "Unlock") } else { (icons::LOCK_SIMPLE, "Lock") };
        if widgets::menu_item(ui, icon, text, true) {
            l.locked = !l.locked;
        }
    }
    if widgets::menu_item(ui, icons::TRASH, "Delete", true) {
        s.delete_selected();
    }
}
