//! The drawing area: shows the design; selects, moves, resizes and rotates things in it.

mod bars;
mod drag;
mod drop;
mod frame;
mod menu;
mod overlay;
mod pick;
mod snap;
#[cfg(test)]
mod sweep;
mod thick;

pub use drag::{follows, take_back};
pub use menu::layer_menu;

use crate::app::App;
use crate::preview::{Ask, Hold};
use crate::studio::Selection;
use crate::theme::tones;
use crate::{carry, inks, styles};
use eframe::egui::{self, vec2, Color32, CursorIcon, Key, KeyboardShortcut, Modifiers, PointerButton, Pos2, Rect, Sense, Vec2};
use tabard_core::kurbo::{self, Point};
use tabard_core::render::LayerBox;
use tabard_core::{CoatStep, Ink, LayerKind};

/// Height kept free below the design for the paint pots and the view controls.
pub const BAR: f32 = 44.0;
pub const RULER: f32 = 20.0;
/// Height taken above the design by the way back from nested arms.
pub const CRUMBS: f32 = 46.0;

pub struct Canvas {
    /// 1 = design fits the window.
    pub zoom: f32,
    pub pan: Vec2,
    pub snap: bool,
    pub grid: bool,
    pub rulers: bool,
    drag: Option<drag::Drag>,
    /// Corners of the rectangle being drawn to select what it touches, on the screen.
    marquee: Option<(Pos2, Pos2)>,
    guides: Vec<snap::Guide>,
    /// Screen pixels per document unit in the last frame.
    scale: f32,
    /// Text layer being edited in place, and whether it has had the keyboard yet.
    pub typing: Option<(u64, bool)>,
    /// A click on a design that was not drawn yet, answered as soon as it is.
    early: Option<(Pos2, Modifiers)>,
    /// What lies under the open right-click menu.
    beneath: Vec<pick::Thing>,
    outlines: pick::Outlines,
    grips: thick::Cache,
    /// Two fingers are or were down since the last press, so lifting them is no click.
    pub pinched: bool,
    /// The part of the canvas where handles can be reached.
    room: Rect,
    /// The bar and strips that lay over the design in the last frame.
    covered: Vec<Rect>,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas {
            zoom: 1.0,
            pan: Vec2::ZERO,
            snap: true,
            grid: false,
            rulers: false,
            drag: None,
            marquee: None,
            guides: vec![],
            scale: 1.0,
            typing: None,
            early: None,
            beneath: vec![],
            outlines: Default::default(),
            grips: Default::default(),
            pinched: false,
            room: Rect::EVERYTHING,
            covered: vec![],
        }
    }
}

/// Document ↔ screen.
#[derive(Clone, Copy)]
pub struct Map {
    origin: Pos2,
    pub scale: f32,
    view: kurbo::Rect,
}

impl Map {
    pub fn screen(&self, p: Point) -> Pos2 {
        self.origin + vec2((p.x - self.view.x0) as f32, (p.y - self.view.y0) as f32) * self.scale
    }

    pub fn doc(&self, p: Pos2) -> Point {
        let v = (p - self.origin) / self.scale;
        Point::new(v.x as f64 + self.view.x0, v.y as f64 + self.view.y0)
    }

    pub fn rect(&self) -> Rect {
        Rect::from_min_size(self.origin, vec2(self.view.width() as f32, self.view.height() as f32) * self.scale)
    }

    fn screen_rect(&self, r: kurbo::Rect) -> Rect {
        Rect::from_two_pos(self.screen(r.origin()), self.screen(Point::new(r.x1, r.y1)))
    }
}

impl Canvas {
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// A rectangle is being drawn to select what it touches.
    pub fn is_selecting(&self) -> bool {
        self.marquee.is_some()
    }

    /// Gives up the rectangle being drawn to select things.
    pub fn drop_marquee(&mut self) {
        self.marquee = None;
    }

    pub fn fit(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    /// Changes the zoom, keeping the point at `anchor` (relative to the middle) in place.
    pub fn zoom_by(&mut self, factor: f32, anchor: Vec2) {
        let new = (self.zoom * factor).clamp(0.2, 24.0);
        let k = new / self.zoom;
        self.pan -= (anchor - self.pan) * (k - 1.0);
        self.zoom = new;
    }

    /// Pixels that the longer side of the page takes on the screen.
    fn wanted_pixels(&self, view: kurbo::Rect, ppp: f32) -> u32 {
        (view.width().max(view.height()) as f32 * self.scale * ppp).round().max(1.0) as u32
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if styles::sheet(app, ui) {
        return;
    }
    let t = tones(ui);
    let area = ui.available_rect_before_wrap();
    let free_of_popover = styles::free_area(app, ui.ctx(), area);
    let resp = ui.allocate_rect(area, Sense::click_and_drag());
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, app.settings.desk(t));
    inks::refresh(ui.ctx(), &app.studio.doc);
    keys(app, ui);

    let view = app.preview.picture.as_ref().map_or(kurbo::Rect::new(0.0, 0.0, 1000.0, 1200.0), |p| p.output.view);
    let map = place(app, free_of_popover, view);
    navigate(app, ui, &resp, middle(app, free_of_popover));
    let map = if resp.hovered() || resp.dragged() { place(app, free_of_popover, view) } else { map };
    let echo = crate::pen::begin(app, &resp);
    let (drawing, probing) = (crate::pen::is_busy(app), inks::is_probing(ui.ctx()));
    if !drawing && !probing && !echo {
        // Before the picture is asked for: what the hand does shows in the same frame.
        interact(app, ui, &resp, map);
    }
    let doc = styles::shown(app);

    let long_side = app.canvas.wanted_pixels(view, ui.ctx().pixels_per_point());
    let opts = tabard_core::RenderOptions::default();
    let page = map.rect();
    let row = |y: f32| (y - page.min.y) / page.height().max(1.0);
    let ask = Ask {
        doc: &doc,
        opts: &opts,
        long_side,
        seen: row(area.min.y)..row(area.max.y),
        hold: hold(app, &resp, map),
        pressed: resp.is_pointer_button_down_on(),
        dragging: app.canvas.is_dragging(),
    };
    app.preview.follow(ui.ctx(), ask.clone());
    let map = match app.preview.picture.as_ref().map(|p| p.output.view) {
        // Another page has just arrived: it would show at the size of the last one.
        Some(now) if now != view => {
            ui.ctx().request_repaint();
            place(app, free_of_popover, now)
        }
        _ => map,
    };

    #[cfg(test)]
    {
        app.places.design = map.screen_rect(content(app, map.view));
    }
    if doc.background.fill.is_none() && app.show_transparency {
        checkerboard(&painter, map.rect().intersect(area), t.sunken, t.panel);
    }
    app.preview.paint(&painter, |p| map.screen(p), map.scale, 1.0 / ui.ctx().pixels_per_point());
    styles::over_canvas(app, ui, area, &map, ask);
    // The eyedropper goes first, or it would add points instead of taking a colour.
    if probing {
        overlay::probe(app, ui, &resp, &painter, map);
    } else if crate::pen::take_over(app, ui, &resp, map) {
        // The pen does its own drawing, but what is carried here is still taken.
        let path = app.studio.path.clone();
        drop::show(app, ui, &resp, &painter, map);
        if app.pen.is_drawing_lines() {
            // The line goes on where it was begun.
            app.studio.work_in(path);
        }
    } else {
        overlay::show(app, ui, &resp, &painter, map);
        drop::show(app, ui, &resp, &painter, map);
        menu::context(app, &resp, map);
    }
    if app.canvas.rulers {
        overlay::rulers(app, ui, &resp, &painter, map, area);
    }
    bars::show(app, ui, area, map);
    carry::show(ui, &app.studio.doc.palette);
}

/// Where the design lies on the screen since the last frame.
#[cfg(test)]
pub fn map_of(app: &App) -> Map {
    let view = app.preview.picture.as_ref().expect("a picture").output.view;
    let (c, scale) = (content(app, view), app.canvas.scale);
    Map { origin: app.places.design.min - vec2((c.x0 - view.x0) as f32, (c.y0 - view.y0) as f32) * scale, scale, view }
}

/// Handles of what is selected, the one for turning last, and what lies over the design.
#[cfg(test)]
pub fn handles_of(app: &App) -> (Vec<Pos2>, Vec<Rect>) {
    let h = drag::handles(&drag::outfit(app).expect("something selected"), map_of(app));
    (h.corners.into_iter().chain(h.sides).chain([h.rotate]).collect(), app.canvas.covered.clone())
}

/// The layers that are being moved, or are the likeliest to be moved next: those that a gesture
/// under the pointer would move, or else those that are selected.
fn hold(app: &mut App, resp: &egui::Response, map: Map) -> Option<Hold> {
    let of = |app: &App, ids: Vec<u64>| (!ids.is_empty()).then(|| Hold { path: app.studio.path.clone(), ids });
    let own = of(app, app.studio.selected_layers().iter().filter(|l| l.visible && !l.locked).map(|l| l.id).collect());
    if app.canvas.is_dragging() || app.canvas.marquee.is_some() {
        return own;
    }
    // The press, since the pointer may have moved on.
    let at = if resp.is_pointer_button_down_on() { resp.ctx.input(|i| i.pointer.press_origin()) } else { resp.hover_pos() };
    let Some(at) = at else { return own };
    match drag::reach_for(app, at, map) {
        Some(id) => of(app, vec![id]),
        None => own,
    }
}

/// Middle of the part of the canvas that nothing else covers.
fn middle(app: &App, area: Rect) -> Pos2 {
    free(app, area).center()
}

fn free(app: &App, area: Rect) -> Rect {
    let ruler = if app.canvas.rulers { RULER } else { 0.0 };
    Rect::from_min_max(area.min + vec2(ruler, ruler), area.max - vec2(0.0, BAR))
}

/// Works out where the design goes: as large as fits, times the zoom.
fn place(app: &mut App, area: Rect, view: kurbo::Rect) -> Map {
    let content = content(app, view);
    app.canvas.room = free(app, area);
    let room = app.canvas.room.shrink(18.0);
    let fit = (room.width() / content.width() as f32).min(room.height() / content.height() as f32).max(0.01);
    let scale = fit * app.canvas.zoom;
    app.canvas.scale = scale;
    let half = vec2(content.width() as f32, content.height() as f32) * scale / 2.0;
    let corner = vec2((content.x0 - view.x0) as f32, (content.y0 - view.y0) as f32) * scale;
    Map { origin: room.center() + app.canvas.pan - half - corner, scale, view }
}

/// The part of the page worth fitting to the window: without the empty margin, unless the page
/// itself is painted.
fn content(app: &App, view: kurbo::Rect) -> kurbo::Rect {
    let b = &app.studio.doc.background;
    if b.fill.is_some() || !b.margin.is_finite() {
        return view;
    }
    let m = b.margin.clamp(0.0, 1.0);
    let edge = view.width().max(view.height()) * m / (1.0 + 2.0 * m);
    view.inflate(-edge, -edge)
}

fn navigate(app: &mut App, ui: &egui::Ui, resp: &egui::Response, middle: Pos2) {
    let c = &mut app.canvas;
    let space = ui.input(|i| i.key_down(Key::Space)) && !ui.ctx().text_edit_focused();
    if resp.dragged_by(PointerButton::Middle) || (resp.dragged_by(PointerButton::Primary) && space) {
        c.pan += resp.drag_delta();
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if space && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }
    two_fingers(app, ui, resp);
    let c = &mut app.canvas;
    let Some(pointer) = resp.hover_pos() else { return };
    let (zoom, scroll, shift) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta(), i.modifiers.shift));
    if shift || scroll.x.abs() > scroll.y.abs() {
        c.pan.x += scroll.x + if shift { scroll.y } else { 0.0 };
    }
    let factor = zoom * if shift { 1.0 } else { (scroll.y * 0.0022).exp() };
    if (factor - 1.0).abs() > 1e-4 {
        c.zoom_by(factor, pointer - middle);
    }
}

/// Keys that belong to the canvas; the rest are in `commands`.
fn keys(app: &mut App, ui: &egui::Ui) {
    let ctx = ui.ctx();
    if ctx.text_edit_focused() || app.canvas.typing.is_some() || app.is_covered() || app.panels.import.is_some() || app.panels.charges.credits_open {
        return;
    }
    let hit = |k| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, k)));
    // Plus without Shift.
    if hit(Key::Equals) {
        app.canvas.zoom_by(1.25, Vec2::ZERO);
    }
    // Enter presses a focused button first, and is not for the design while colours are chosen.
    if !crate::commands::keys_taken(ctx) && !inks::is_probing(ctx) && hit(Key::Enter) {
        open_selection(app);
    }
}

pub(crate) fn flip(l: &mut tabard_core::Layer, across: bool) {
    if let Some(t) = l.transform_mut() {
        let f = if across { &mut t.flip_x } else { &mut t.flip_y };
        *f = !*f;
    }
}

/// Goes into the selected arms, or starts typing in the selected text.
fn open_selection(app: &mut App) {
    match app.studio.selection {
        Selection::Layer(id) => match app.studio.selected_layer().map(|l| &l.kind) {
            Some(LayerKind::Inset(_)) => app.studio.enter(CoatStep::Inset(id)),
            Some(LayerKind::Text(_)) => type_in(app, id),
            _ => {}
        },
        Selection::Part(i) if app.studio.coat().parts.get(i).is_some_and(|p| p.coat.is_some()) => app.studio.enter_part(i),
        _ => {}
    }
}

/// Starts typing over a text. A hidden one is shown, or nobody would see what they type.
fn type_in(app: &mut App, id: u64) {
    if let Some(l) = app.studio.doc.find_layer_mut(id) {
        l.visible = true;
    }
    app.canvas.typing = Some((id, false));
}

/// Two fingers move the view. The first one may have begun to move a layer or to draw a selection
/// rectangle, or a line: that is taken back.
fn two_fingers(app: &mut App, ui: &egui::Ui, resp: &egui::Response) {
    let (touch, pressed) = ui.input(|i| (i.multi_touch(), i.pointer.any_pressed()));
    app.canvas.pinched = touch.is_some() || (app.canvas.pinched && !pressed);
    let Some(touch) = touch.filter(|_| resp.is_pointer_button_down_on()) else { return };
    app.canvas.pan += touch.translation_delta;
    drag::take_back(app);
    crate::pen::take_back(app);
    app.canvas.drop_marquee();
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

fn layer_box(app: &App, id: u64) -> Option<LayerBox> {
    app.preview.picture.as_ref()?.output.layers.iter().find(|b| b.id == id).cloned()
}

/// Upright extent of a layer in the axes of the field it lies on.
fn extent(b: &LayerBox) -> kurbo::Rect {
    let q = b.quad.map(|p| b.to_doc.inverse() * p);
    q[1..].iter().fold(kurbo::Rect::from_points(q[0], q[2]), |r, p| r.union_pt(*p))
}

/// [`extent`] in fractions of the field.
pub fn share_of_field(b: &LayerBox) -> kurbo::Rect {
    let (r, f) = (extent(b), b.field);
    let x = |v: f64| (v - f.x0) / f.width().max(1e-6);
    let y = |v: f64| (v - f.y0) / f.height().max(1e-6);
    kurbo::Rect::new(x(r.x0), y(r.y0), x(r.x1), y(r.y1))
}

fn interact(app: &mut App, ui: &egui::Ui, resp: &egui::Response, map: Map) {
    let panning = ui.input(|i| i.key_down(Key::Space)) && !ui.ctx().text_edit_focused();
    let pointer = resp.interact_pointer_pos().or(resp.hover_pos());
    let m = ui.input(|i| i.modifiers);
    let pinched = app.canvas.pinched;
    if resp.clicked() && !panning && !pinched {
        app.canvas.typing = None;
        app.canvas.early = pointer.map(|p| (p, m));
    }
    if app.preview.picture.is_some() {
        if let Some((p, m)) = app.canvas.early.take() {
            pick::click(app, map, p, m);
        }
    }
    if resp.double_clicked() && !panning && !pinched {
        if let Some(p) = pointer {
            go_in(app, map, p);
        }
    }
    if resp.drag_started_by(PointerButton::Primary) && !panning && !pinched {
        // The press, not the current position: the pointer has already moved past the threshold.
        if let Some(at) = ui.input(|i| i.pointer.press_origin()) {
            app.canvas.typing = None;
            if !drag::start(app, at, map, m) {
                app.canvas.marquee = Some((at, at));
            }
        }
    }
    if let Some(p) = pointer {
        if app.canvas.drag.is_some() {
            drag::apply(app, map.doc(p), m);
            ui.ctx().set_cursor_icon(drag::cursor(app));
        } else if let Some((from, _)) = app.canvas.marquee {
            app.canvas.marquee = Some((from, p));
        }
    }
    if !resp.dragged() {
        app.canvas.drag = None;
        app.canvas.guides.clear();
        if let Some((a, b)) = app.canvas.marquee.take() {
            select_touched(app, map, Rect::from_two_pos(a, b), m.shift);
        }
    }
    if app.canvas.drag.is_none() && resp.hovered() && !panning {
        if let Some(c) = resp.hover_pos().and_then(|p| drag::hover_cursor(app, p, map)) {
            ui.ctx().set_cursor_icon(c);
        }
    }
}

/// Double click: into the arms under the pointer, or the text for typing.
fn go_in(app: &mut App, map: Map, p: Pos2) {
    let before = app.studio.path.clone();
    open_selection(app);
    if app.studio.path != before {
        // Select what was under the pointer all along, one level further in.
        pick::click(app, map, p, Modifiers::NONE);
    } else if matches!(app.studio.selection, Selection::None) && crate::panels::around::point_at(app, map.doc(p)) {
        crate::panels::around::write_on(app);
    }
}

/// Selects the layers of the active coat whose box the rectangle touches.
fn select_touched(app: &mut App, map: Map, r: Rect, add: bool) {
    let mut ids = if add { app.studio.selected_ids() } else { vec![] };
    if let Some(pic) = &app.preview.picture {
        for b in pic.output.layers.iter().filter(|b| b.coat == app.studio.path && !ids.contains(&b.id)).collect::<Vec<_>>() {
            let q = b.quad.map(|p| map.screen(p));
            let touched = Rect::from_points(&q).intersects(r);
            let locked = app.studio.coat().layers.iter().any(|l| l.id == b.id && l.locked);
            // Bands that run right across would be caught by every rectangle.
            let band = app.studio.coat().layers.iter().any(|l| l.id == b.id && matches!(l.kind, LayerKind::Ordinary(_)));
            if touched && !locked && (!band || q.iter().all(|c| r.contains(*c))) {
                ids.push(b.id);
            }
        }
    }
    app.studio.select_many(ids);
}

/// The ink of the picture at a point: the design's own colour if it is close to one, and the
/// colour actually seen there.
fn ink_at(app: &App, map: Map, p: Pos2) -> Option<(Ink, tabard_core::Rgb)> {
    let pic = app.preview.picture.as_ref()?;
    let f = (p - map.rect().min) / map.rect().size();
    if !(0.0..1.0).contains(&f.x) || !(0.0..1.0).contains(&f.y) {
        return None;
    }
    let c = pic.color_at(f.x, f.y)?;
    if c.a() < 128 {
        return None;
    }
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    let seen = tabard_core::Rgb(r, g, b);
    let palette = &app.studio.doc.palette;
    let near = |i: &Ink| {
        // Light and shade change brightness more than hue, so hue counts double.
        let c = palette.resolve(*i);
        let (dr, dg, db) = (f64::from(c.0) - f64::from(r), f64::from(c.1) - f64::from(g), f64::from(c.2) - f64::from(b));
        let mean = (dr + dg + db) / 3.0;
        (dr - mean).powi(2) + (dg - mean).powi(2) + (db - mean).powi(2) + mean * mean * 0.5
    };
    let own = inks::used(&app.studio.doc).into_iter().map(|i| (near(&i), i)).min_by(|a, b| a.0.total_cmp(&b.0));
    Some((own.filter(|o| o.0 < 3000.0).map_or(Ink::Custom(seen), |o| o.1), seen))
}
