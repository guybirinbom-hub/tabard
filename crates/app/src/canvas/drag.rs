//! Moving, resizing, turning and thickening things with the pointer.

use super::frame::{self, Frame};
use super::{extent, layer_box, pick, snap, thick, Map};
use crate::app::App;
use crate::controls::turn;
use crate::panels::place;
use crate::several::{coat_geom, free_ways};
use crate::studio::Selection;
use eframe::egui::{pos2, vec2, CursorIcon, Modifiers, Pos2, Rect};
use tabard_core::kurbo::{self, Affine, Point, Vec2};
use tabard_core::render::Place;
use tabard_core::{arrange, ChargeGroup, CoatStep, Geom, Layer, LayerKind, Transform};

/// How near the pointer has to be to a handle, in screen pixels.
const GRAB: f32 = 11.0;
/// Space between a thing and the frame drawn around it.
const PAD: f32 = 5.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Move,
    /// Corner, counted clockwise from the top left.
    Corner(usize),
    /// Side, counted clockwise from the top.
    Side(usize),
    Rotate,
    Thick(thick::Grip),
}

/// A gesture in progress. Everything is worked out from the start, so nothing accumulates.
pub struct Drag {
    pub mode: Mode,
    from: Point,
    before: Vec<Layer>,
    /// The layers are copies made by this gesture.
    copied: bool,
    /// The frame around the selection at the start, in document coordinates.
    quad: [Point; 4],
    pub frame: Frame,
    /// Upright box of the selection and the point it hangs on, in the field's axes.
    area: kurbo::Rect,
    origin: Point,
    /// Directions in which moving makes a difference.
    free: (bool, bool),
    /// The same for each layer.
    each: Vec<(bool, bool)>,
    lines: snap::Lines,
    /// The arms worked on and what was selected in them before the press.
    was: (Vec<CoatStep>, Selection, Vec<u64>),
    /// What is happening, in numbers, to show beside the pointer.
    pub note: String,
}

/// The selection's frame: corners in document coordinates, and what can be done with it.
pub struct Outfit {
    pub quad: [Point; 4],
    pub corners: bool,
    pub sides: bool,
    /// The part of the canvas where handles can be reached.
    room: Rect,
}

/// The corners of mirrored arms are mirrored too, but their handles stay where they always are.
pub fn unmirrored(l: &Layer, quad: [Point; 4]) -> [Point; 4] {
    let LayerKind::Inset(i) = &l.kind else { return quad };
    let [a, b, c, d] = quad;
    match (i.transform.flip_x, i.transform.flip_y) {
        (false, false) => quad,
        (true, false) => [b, a, d, c],
        (false, true) => [d, c, b, a],
        (true, true) => [c, d, a, b],
    }
}

pub fn outfit(app: &App) -> Option<Outfit> {
    if !matches!(app.studio.selection, Selection::Layer(_)) {
        return None;
    }
    let layers = app.studio.selected_layers();
    if let [l] = layers.as_slice() {
        let b = layer_box(app, l.id)?;
        let corners = l.transform().is_some() && !l.locked;
        let single = !matches!(&l.kind, LayerKind::Charges(g) if g.arrangement.kind != "single");
        return Some(Outfit { quad: unmirrored(l, b.quad), corners, sides: corners && single, room: app.canvas.room });
    }
    let boxes: Vec<_> = layers.iter().filter_map(|l| layer_box(app, l.id)).collect();
    let all = boxes.iter().map(extent).reduce(|a, b| a.union(b))?;
    let quad = [(all.x0, all.y0), (all.x1, all.y0), (all.x1, all.y1), (all.x0, all.y1)].map(|p| boxes[0].to_doc * Point::from(p));
    Some(Outfit { quad, corners: layers.iter().any(|l| l.transform().is_some() && !l.locked), sides: false, room: app.canvas.room })
}

/// Places of the handles on the screen: corners, middles of sides (from the top), and the one for turning.
pub struct Handles {
    pub corners: [Pos2; 4],
    pub sides: [Pos2; 4],
    pub rotate: Pos2,
}

pub fn handles(o: &Outfit, map: Map) -> Handles {
    let q = o.quad.map(|p| map.screen(p));
    let unit = |v: eframe::egui::Vec2| if v.length() > 0.1 { v.normalized() } else { vec2(1.0, 0.0) };
    let u = unit(q[1] - q[0]) * PAD;
    let v = unit(q[3] - q[0]);
    let v = if (q[3] - q[0]).length() > 0.1 { v } else { vec2(0.0, 1.0) } * PAD;
    let corners = [q[0] - u - v, q[1] + u - v, q[2] + u + v, q[3] - u + v];
    let sides = [0, 1, 2, 3].map(|i| corners[i] + (corners[(i + 1) % 4] - corners[i]) / 2.0);
    // Below, where the toolbar is not in the way; or else inside or beside the frame, if below lies
    // under the bar or out of view.
    let (across, down) = (u / PAD * 24.0, v / PAD * 24.0);
    let tall = (corners[3] - corners[0]).length() > 72.0;
    let inside = if tall { sides[2] - down } else { sides[2] + down };
    let spots = [sides[2] + down, inside, sides[1] + across, sides[3] - across];
    let rotate = spots.into_iter().find(|s| o.room.shrink(8.0).contains(*s)).unwrap_or(spots[0]);
    Handles { corners, sides, rotate }
}

/// The handle under the pointer.
fn grab(app: &mut App, at: Pos2, map: Map) -> Option<Mode> {
    let o = outfit(app)?;
    if o.corners {
        let h = handles(&o, map);
        if h.rotate.distance(at) < GRAB {
            return Some(Mode::Rotate);
        }
        if let Some(i) = h.corners.iter().position(|c| c.distance(at) < GRAB) {
            return Some(Mode::Corner(i));
        }
        // Small things have no room for handles on their sides.
        if o.sides && roomy(&h) {
            if let Some(i) = h.sides.iter().position(|c| c.distance(at) < GRAB) {
                return Some(Mode::Side(i));
            }
        }
    }
    let f = frame::active(app)?;
    let grips = thick::grips(app, &f);
    grips.into_iter().find(|g| map.screen(f.to_doc * g.at).distance(at) < GRAB).map(Mode::Thick)
}

/// The layer that a gesture begun here would select first. `None` if it would go on with what is
/// selected, or if there is nothing to move.
pub fn reach_for(app: &mut App, at: Pos2, map: Map) -> Option<u64> {
    if grab(app, at, map).is_some() {
        return None;
    }
    let things = pick::things_at(app, map.doc(at));
    if things.iter().any(|t| matches!(t, pick::Thing::Layer(id) if app.studio.is_selected(*id))) {
        return None;
    }
    match things.first() {
        Some(pick::Thing::Layer(id)) => Some(*id),
        _ => None,
    }
}

pub fn roomy(h: &Handles) -> bool {
    h.corners[0].distance(h.corners[1]) > 44.0 && h.corners[0].distance(h.corners[3]) > 44.0
}

/// Starts a gesture at the pressed point. False when nothing there can be dragged.
pub fn start(app: &mut App, at: Pos2, map: Map, m: Modifiers) -> bool {
    let was = (app.studio.path.clone(), app.studio.selection, app.studio.several.clone());
    let mode = match grab(app, at, map) {
        Some(mode) => mode,
        None => {
            let things = pick::things_at(app, map.doc(at));
            let own = things.iter().any(|t| matches!(t, pick::Thing::Layer(id) if app.studio.is_selected(*id)));
            if !own {
                let Some(t @ pick::Thing::Layer(_)) = things.first() else { return false };
                pick::select(app, t);
            }
            Mode::Move
        }
    };
    let begun = begin(app, mode, map.doc(at), m);
    if let Some(d) = &mut app.canvas.drag {
        d.was = was;
    }
    begun
}

fn begin(app: &mut App, mode: Mode, from: Point, m: Modifiers) -> bool {
    let (Some(o), Some(mut frame)) = (outfit(app), frame::active(app)) else { return false };
    let ids = app.studio.selected_ids();
    let inv = frame.to_doc.inverse();
    let q = o.quad.map(|p| inv * p);
    let area = q[1..].iter().fold(kurbo::Rect::from_points(q[0], q[2]), |r, p| r.union_pt(*p));
    let geom = coat_geom(&app.studio.doc, &app.studio.path);
    frame.field = geom.rect;
    let others: Vec<_> = match &app.preview.picture {
        Some(p) => p.output.layers.iter().filter(|b| b.coat == app.studio.path && !ids.contains(&b.id)).map(|b| {
            let q = b.quad.map(|p| inv * p);
            q[1..].iter().fold(kurbo::Rect::from_points(q[0], q[2]), |r, p| r.union_pt(*p))
        }).collect(),
        None => vec![],
    };
    let copied = mode == Mode::Move && m.alt;
    if copied {
        let copies = app.studio.selected_layers().into_iter().cloned().collect();
        app.studio.add_copies(copies);
    }
    let before: Vec<Layer> = app.studio.selected_layers().into_iter().filter(|l| !l.locked).cloned().collect();
    if before.is_empty() {
        return true; // Locked: hold it in place instead of drawing a selection rectangle.
    }
    let mut lines = snap::lines(&geom, &others);
    if app.canvas.grid {
        lines.add_grid(geom.rect);
    }
    let each: Vec<_> = before.iter().map(|l| free_ways(&app.studio.doc, &geom, l)).collect();
    let (mut origin, mut free) = (area.center(), (each.iter().any(|f| f.0), each.iter().any(|f| f.1)));
    if let [l] = before.as_slice() {
        if let LayerKind::Ordinary(o) = &l.kind {
            free = place::moves(o, &geom);
            // Bands also click back to where they belong.
            let home = |at: f64, by: f64| snap::Line { at: at - by, from: 0.0, to: 0.0, strong: true };
            lines.xs.push(home(origin.x, o.offset.0 * geom.rect.width()));
            lines.ys.push(home(origin.y, o.offset.1 * geom.rect.height()));
        } else if let Some(t) = l.transform() {
            origin = Point::new(geom.rect.x0 + t.x * geom.rect.width(), geom.rect.y0 + t.y * geom.rect.height());
            if let LayerKind::Charges(g) = &l.kind {
                free = follows(g, tabard_core::charges::aspect(&app.studio.doc, &g.charge, &g.params), &geom);
            }
        }
    }
    app.canvas.drag = Some(Drag { mode, from, before, copied, quad: o.quad, frame, area, origin, free, each, lines, was: Default::default(), note: String::new() });
    true
}

/// Directions in which a group of charges can be moved. Some arrangements, such as those strewn over
/// the whole field, stay where they are.
pub fn follows(g: &ChargeGroup, aspect: f64, geom: &Geom) -> (bool, bool) {
    let places = |dx: f64, dy: f64| {
        let t = Transform { x: g.transform.x + dx, y: g.transform.y + dy, ..g.transform.clone() };
        arrange::places(&g.arrangement, &t, geom, aspect)
    };
    let here = places(0.0, 0.0);
    let differs = |there: Vec<Place>| there.len() != here.len() || there.iter().zip(&here).any(|(a, b)| a.center.distance(b.center) > geom.unit * 1e-3);
    (differs(places(0.05, 0.0)), differs(places(0.0, 0.05)))
}

/// Ends the gesture and puts everything back where it was.
pub fn take_back(app: &mut App) {
    let Some(d) = app.canvas.drag.take() else { return };
    app.canvas.guides.clear();
    if d.copied {
        app.studio.delete_selected();
    } else {
        put(app, d.before);
    }
    (app.studio.path, app.studio.selection, app.studio.several) = d.was;
}

/// Brings the document to where the gesture has got to.
pub fn apply(app: &mut App, now: Point, m: Modifiers) {
    let Some(mut d) = app.canvas.drag.take() else { return };
    let snapping = app.canvas.snap && !m.command;
    let reach = 7.0 / f64::from(app.canvas.scale) / d.frame.to_doc.determinant().abs().sqrt().max(1e-6);
    app.canvas.guides.clear();
    let mut layers = d.before.clone();
    match d.mode {
        Mode::Move => app.canvas.guides = shift(&mut d, &mut layers, now, m.shift, snapping.then_some(reach)),
        Mode::Corner(i) => scale(&mut d, &mut layers, now, i, m.alt, m.shift),
        Mode::Side(i) => {
            let reach = if snapping { reach } else { 0.0 };
            stretch(&mut d, &mut layers, now, i, m.shift, reach);
        }
        Mode::Rotate => rotate(&mut d, &mut layers, now, m.shift, snapping),
        Mode::Thick(g) => thicken(&mut d, &mut layers, now, g, snapping),
    }
    hold_still(&d, &mut layers);
    put(app, layers);
    app.canvas.drag = Some(d);
}

fn put(app: &mut App, layers: Vec<Layer>) {
    for l in layers {
        if let Some(to) = app.studio.coat_mut().layers.iter_mut().find(|x| x.id == l.id) {
            *to = l;
        }
    }
}

/// Keeps layers from being moved where it would not show, as that would come to light much later.
fn hold_still(d: &Drag, layers: &mut [Layer]) {
    for ((l, was), free) in layers.iter_mut().zip(&d.before).zip(&d.each) {
        let (at, old) = match (&mut l.kind, &was.kind) {
            (LayerKind::Ordinary(o), LayerKind::Ordinary(old)) => ((&mut o.offset.0, &mut o.offset.1), old.offset),
            _ => match (l.transform_mut(), was.transform()) {
                (Some(t), Some(old)) => ((&mut t.x, &mut t.y), (old.x, old.y)),
                _ => continue,
            },
        };
        if !free.0 { *at.0 = old.0 }
        if !free.1 { *at.1 = old.1 }
    }
}

fn percent(v: f64) -> String {
    format!("{:.0} %", v * 100.0)
}

fn shift(d: &mut Drag, layers: &mut [Layer], now: Point, straight: bool, reach: Option<f64>) -> Vec<snap::Guide> {
    // Work in the field's own axes, so moving inside a tilted inset feels natural.
    let inv = d.frame.to_doc.inverse();
    let mut by = inv * now - inv * d.from;
    if straight {
        if by.x.abs() > by.y.abs() { by.y = 0.0 } else { by.x = 0.0 }
    }
    if !d.free.0 { by.x = 0.0 }
    if !d.free.1 { by.y = 0.0 }
    let mut guides = vec![];
    if let Some(reach) = reach {
        let mut lines = d.lines.clone();
        if !d.free.0 || (straight && by.x == 0.0) { lines.xs.clear() }
        if !d.free.1 || (straight && by.y == 0.0) { lines.ys.clear() }
        let (extra, found) = snap::settle(d.area + by, d.origin + by, &lines, reach);
        by += extra;
        guides = found;
    }
    let f = d.frame.field;
    let (dx, dy) = (by.x / f.width(), by.y / f.height());
    for l in layers.iter_mut() {
        crate::several::shift(l, dx, dy);
    }
    d.note = match layers {
        [l] if l.transform().is_some() && d.free == (false, false) => "These fill the field and stay in place".into(),
        [l] if l.transform().is_some() => l.transform().map_or(String::new(), |t| format!("{} across, {} down", percent(t.x), percent(t.y))),
        [_, _, ..] if d.free == (false, false) => "These have fixed places".into(),
        _ if d.free == (false, false) => "This band has a fixed place".into(),
        _ if !d.free.0 => format!("{:+.0} % down", dy * 100.0),
        _ if !d.free.1 => format!("{:+.0} % across", dx * 100.0),
        _ => format!("{:+.0} % across, {:+.0} % down", dx * 100.0, dy * 100.0),
    };
    guides
}

fn middle(q: &[Point; 4]) -> Point {
    q[0].midpoint(q[2])
}

/// The number that resizing a layer changes.
fn extent_of(l: &Layer) -> f64 {
    match &l.kind {
        LayerKind::Charges(g) if arrange::fills_field(&g.arrangement.kind) => g.arrangement.item,
        _ => l.transform().map_or(1.0, |t| t.size),
    }
}

/// Scales about the middle, or with Alt about the opposite corner.
fn scale(d: &mut Drag, layers: &mut [Layer], now: Point, corner: usize, anchored: bool, stepped: bool) {
    let fixed = if anchored { d.quad[(corner + 2) % 4] } else { middle(&d.quad) };
    // From the corner itself and not the handle a little outside it, or small things lag behind.
    let arm = d.quad[corner] - fixed;
    let arm = if arm.hypot() * 4.0 > (d.from - fixed).hypot() { arm } else { d.from - fixed };
    let mut k = (1.0 + (now - d.from).dot(arm) / arm.hypot2().max(1e-9)).clamp(0.02, 50.0);
    if stepped && d.before.len() == 1 {
        // Steps of 5 % of what the size was, so that small things do not leap.
        k = (k * 20.0).round().max(1.0) / 20.0;
    }
    let (inv, f) = (d.frame.to_doc.inverse(), d.frame.field);
    let fixed = inv * fixed;
    let alone = layers.len() == 1;
    for l in layers.iter_mut() {
        let k = l.resize(k);
        let Some(t) = l.transform_mut() else { continue };
        if !alone || anchored {
            t.x = (fixed.x + (f.x0 + t.x * f.width() - fixed.x) * k - f.x0) / f.width();
            t.y = (fixed.y + (f.y0 + t.y * f.height() - fixed.y) * k - f.y0) / f.height();
        }
    }
    d.note = match layers {
        [l] => format!("Size {}", percent(extent_of(l))),
        _ => format!("× {k:.2}"),
    };
}

/// Pulls one side, keeping the middle where it is: sideways changes the width only, up and down
/// the height only.
fn stretch(d: &mut Drag, layers: &mut [Layer], now: Point, side: usize, stepped: bool, reach: f64) {
    let c = middle(&d.quad);
    let edge = d.quad[side].midpoint(d.quad[(side + 1) % 4]);
    let arm = edge - c;
    let size = d.frame.to_doc.determinant().abs().sqrt();
    // Near its natural width it clicks into place, by as many pixels as anything else does.
    let wide = d.quad[0].distance(d.quad[1]) / 2.0 / d.before.first().and_then(|l| l.transform()).map_or(1.0, |t| t.stretch.max(1e-6));
    let near = reach * size / wide.max(1e-6);
    let k = (1.0 + (now - d.from).dot(arm) / arm.hypot2().max(1e-9)).clamp(0.05, 20.0);
    let Some(l) = layers.first_mut() else { return };
    let by = if side % 2 == 1 { 1.0 } else { l.resize(k) };
    let Some(t) = l.transform_mut() else { return };
    let snap = |v: f64| if stepped { (v * 10.0).round() / 10.0 } else if (v - 1.0).abs() < near { 1.0 } else { v }.clamp(0.1, 10.0);
    if side % 2 == 1 {
        t.stretch = snap(t.stretch * k);
    } else {
        t.stretch = snap(t.stretch / by);
    }
    d.note = format!("Width × {:.2}, size {}", t.stretch, percent(t.size));
}

fn rotate(d: &mut Drag, layers: &mut [Layer], now: Point, hard: bool, soft: bool) {
    let c = middle(&d.quad);
    let angle = |p: Point| (p - c).atan2().to_degrees();
    let by = angle(now) - angle(d.from);
    // Inside mirrored arms, clockwise is the other way round.
    let by = if d.frame.to_doc.determinant() < 0.0 { -by } else { by };
    if let [l] = layers {
        if let Some(t) = l.transform_mut() {
            t.rotate = turn(snap::settle_angle(t.rotate + by, hard, soft));
            d.note = format!("{:.0}°", t.rotate);
        }
        return;
    }
    let by = turn(snap::settle_angle(by, hard, soft));
    let (inv, f) = (d.frame.to_doc.inverse(), d.frame.field);
    let around = Affine::rotate_about(by.to_radians(), inv * c);
    for l in layers.iter_mut() {
        if let Some(t) = l.transform_mut() {
            let p = around * Point::new(f.x0 + t.x * f.width(), f.y0 + t.y * f.height());
            (t.x, t.y) = ((p.x - f.x0) / f.width(), (p.y - f.y0) / f.height());
            t.rotate = turn(t.rotate + by);
        }
    }
    d.note = format!("{by:.0}°");
}

fn thicken(d: &mut Drag, layers: &mut [Layer], now: Point, g: thick::Grip, snapping: bool) {
    let inv = d.frame.to_doc.inverse();
    let by = (inv * now - inv * d.from).dot(g.dir);
    if let Some(LayerKind::Ordinary(o)) = layers.first_mut().map(|l| &mut l.kind) {
        o.size = (o.size + by / g.rate).clamp(0.1, 3.0);
        if snapping && (o.size - 1.0).abs() < 0.04 {
            o.size = 1.0;
        }
        d.note = format!("Size {}", percent(o.size));
    }
}

fn along(v: Vec2) -> CursorIcon {
    let a = v.atan2().to_degrees().rem_euclid(180.0);
    match a {
        a if !(22.5..157.5).contains(&a) => CursorIcon::ResizeHorizontal,
        a if a < 67.5 => CursorIcon::ResizeNwSe,
        a if a < 112.5 => CursorIcon::ResizeVertical,
        _ => CursorIcon::ResizeNeSw,
    }
}

fn cursor_for(mode: Mode, quad: &[Point; 4]) -> CursorIcon {
    let c = middle(quad);
    match mode {
        Mode::Move => CursorIcon::Grabbing,
        Mode::Rotate => CursorIcon::Alias,
        Mode::Corner(i) => along(quad[i] - c),
        Mode::Side(i) => along(quad[i].midpoint(quad[(i + 1) % 4]) - c),
        Mode::Thick(g) => along(g.dir),
    }
}

pub fn cursor(app: &App) -> CursorIcon {
    app.canvas.drag.as_ref().map_or(CursorIcon::Default, |d| cursor_for(d.mode, &d.quad))
}

/// Shape of the pointer over a handle, before anything is pressed.
pub fn hover_cursor(app: &mut App, at: Pos2, map: Map) -> Option<CursorIcon> {
    let mode = grab(app, at, map)?;
    Some(cursor_for(mode, &outfit(app)?.quad))
}

/// Upright screen box around the selection and its handles.
pub fn screen_box(app: &App, map: Map) -> Option<Rect> {
    let o = outfit(app)?;
    let h = handles(&o, map);
    let mut r = Rect::from_points(&h.corners);
    if o.corners {
        r.extend_with(h.rotate + vec2(0.0, 8.0));
    }
    Some(if r.is_finite() { r } else { Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::{shapes, Arrangement, Shape};

    #[test]
    fn strewn_charges_stay_in_place() {
        let geom = shapes::geom(&Shape::of("heater"));
        let free = |kind: &str| follows(&ChargeGroup { arrangement: Arrangement::of(kind, 6), ..Default::default() }, 1.0, &geom);
        assert_eq!(free("semy"), (false, false));
        for kind in ["single", "rows", "circle", "in_pale"] {
            assert_eq!(free(kind), (true, true), "{kind}");
        }
    }
}
