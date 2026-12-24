//! What lies under the pointer, and what a click on it selects.
//!
//! Clicks stay on the level of the arms being worked on: a click on a lion in the first quarter
//! selects the quarter. Double click goes in; Ctrl+click goes straight to the thing itself.

use super::Map;
use crate::app::App;
use crate::studio::{layer_label, Selection};
use eframe::egui::{Modifiers, Pos2};
use std::collections::HashMap;
use std::sync::Arc;
use tabard_core::kurbo::{BezPath, ParamCurveNearest as _, PathEl, Point, Rect, Shape as _, Vec2};
use tabard_core::render::{LayerBox, RegionBox};
use tabard_core::{charges, CoatStep, Drawing, LayerKind};

/// How near the pointer has to be to a thin charge, in screen pixels.
const REACH: f64 = 7.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Thing {
    Layer(u64),
    Part(Vec<CoatStep>, usize),
}

type Outline = Arc<(Rect, Vec<BezPath>)>;

/// Outlines of charges, parsed once.
#[derive(Default)]
pub struct Outlines(HashMap<String, Option<Outline>>);

impl Outlines {
    fn get(&mut self, g: &tabard_core::ChargeGroup) -> Option<Outline> {
        let key = format!("{}:{:?}", g.charge, g.params);
        self.0.entry(key).or_insert_with(|| charges::outlines(&g.charge, &g.params).map(Arc::new)).clone()
    }
}

/// Everything at a point, topmost first, including what lies inside other arms.
pub fn all_at(app: &mut App, p: Point) -> Vec<Thing> {
    let reach = REACH / f64::from(app.canvas.scale);
    let Some(pic) = &app.preview.picture else { return vec![] };
    let (doc, outlines) = (&app.studio.doc, &mut app.canvas.outlines);
    let mut exact = vec![];
    let mut near = vec![];
    for b in pic.output.layers.iter().rev() {
        let Some((_, l)) = doc.find_layer(b.id).filter(|(_, l)| !l.locked) else { continue };
        let outline = match &l.kind {
            LayerKind::Charges(g) => outlines.get(g).map(|o| (o, g.transform.flip_x, g.transform.flip_y)),
            _ => None,
        };
        let hit = match outline {
            Some((o, fx, fy)) => on_charge(b, &o, (fx, fy), p, reach),
            None => match &l.kind {
                LayerKind::Drawing(d) => on_drawing(b, d, p, reach),
                _ => (b.hit.winding(p) != 0).then_some(0.0),
            },
        };
        match hit {
            Some(d) if d <= 0.0 => exact.push(Thing::Layer(b.id)),
            Some(_) => near.push(Thing::Layer(b.id)),
            None => {}
        }
    }
    exact.extend(near);
    stacked(exact, &pic.output.regions, p)
}

/// Distance from what is painted of a drawing, 0 on it. What has no fill is only its line, which may
/// be thin and is found from as far as `reach`; `None` beyond that.
fn on_drawing(b: &LayerBox, d: &Drawing, p: Point, reach: f64) -> Option<f64> {
    let filled = d.fill.is_some();
    let half = d.stroke.width.clamp(0.0, 1.0) * b.field.width().min(b.field.height()) * b.to_doc.determinant().abs().sqrt() / 2.0;
    let most = if filled { half } else { half + reach };
    if !b.hit.control_box().inflate(most, most).contains(p) {
        return None;
    }
    if filled && closed(&b.hit).winding(p) != 0 {
        return Some(0.0);
    }
    let far = b.hit.segments().map(|s| s.nearest(p, 0.1).distance_sq).fold(f64::INFINITY, f64::min).sqrt();
    (far <= most).then_some((far - half).max(0.0))
}

/// The area a fill covers: it runs straight from the end of an open line back to its start.
fn closed(path: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    for e in path.elements() {
        if matches!(e, PathEl::MoveTo(_)) && !matches!(out.elements().last(), None | Some(PathEl::ClosePath)) {
            out.close_path();
        }
        out.push(*e);
    }
    if !matches!(out.elements().last(), None | Some(PathEl::ClosePath)) {
        out.close_path();
    }
    out
}

/// Puts the parts of fields at `p` in their places among the layers there.
fn stacked(mut exact: Vec<Thing>, regions: &[RegionBox], p: Point) -> Vec<Thing> {
    for r in regions.iter().rev().filter(|r| r.path.winding(p) != 0) {
        // The field of an inset lies on the inset, not under it.
        let inset = r.coat.iter().rev().find_map(|s| match s {
            CoatStep::Inset(id) => exact.iter().position(|t| *t == Thing::Layer(*id)),
            CoatStep::Part(_) => None,
        });
        exact.insert(inset.unwrap_or(exact.len()), Thing::Part(r.coat.clone(), r.part));
    }
    exact
}

/// Distance from the painted parts of a charge, 0 on it; `None` beyond `reach`.
fn on_charge(b: &LayerBox, art: &(Rect, Vec<BezPath>), flip: (bool, bool), p: Point, reach: f64) -> Option<f64> {
    corners(&b.hit).into_iter().filter_map(|q| on_copy(&q, art, flip, p, reach)).min_by(f64::total_cmp)
}

/// Corners of each copy; the renderer records them as closed polygons one after the other.
fn corners(hit: &BezPath) -> Vec<[Point; 4]> {
    let mut out = vec![];
    let mut now = vec![];
    for e in hit.elements() {
        match e {
            PathEl::MoveTo(p) => now = vec![*p],
            PathEl::LineTo(p) => now.push(*p),
            _ => {}
        }
        if let Ok(q) = <[Point; 4]>::try_from(now.as_slice()) {
            out.push(q);
            now.clear();
        }
    }
    out
}

fn on_copy(q: &[Point; 4], (area, art): &(Rect, Vec<BezPath>), (fx, fy): (bool, bool), p: Point, reach: f64) -> Option<f64> {
    let (across, down) = (q[1] - q[0], q[3] - q[0]);
    let (w, h) = (across.hypot2().max(1e-9), down.hypot2().max(1e-9));
    let inside = |p: Point| {
        let v = p - q[0];
        let (u, v) = (v.dot(across) / w, v.dot(down) / h);
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return false;
        }
        let (u, v) = (if fx { 1.0 - u } else { u }, if fy { 1.0 - v } else { v });
        let at = Point::new(area.x0 + u * area.width(), area.y0 + v * area.height());
        art.iter().any(|s| s.winding(at) != 0)
    };
    if inside(p) {
        return Some(0.0);
    }
    [0.5, 1.0].into_iter().map(|k| k * reach).find(|r| (0..12).any(|i| inside(p + Vec2::from_angle(f64::from(i) * std::f64::consts::FRAC_PI_6) * *r)))
}

/// What a click on `thing` means while working in the arms at `active`.
fn on_level(active: &[CoatStep], coat: &[CoatStep], thing: Thing) -> Thing {
    let shared = active.iter().zip(coat).take_while(|(a, b)| a == b).count();
    match coat.get(shared) {
        None => thing,
        Some(CoatStep::Inset(id)) => Thing::Layer(*id),
        Some(CoatStep::Part(i)) => Thing::Part(coat[..shared].to_vec(), *i),
    }
}

pub fn coat_of(app: &App, t: &Thing) -> Vec<CoatStep> {
    match t {
        Thing::Layer(id) => app.studio.doc.find_layer(*id).map(|f| f.0).unwrap_or_default(),
        Thing::Part(path, _) => path.clone(),
    }
}

/// Everything at a point as seen from the active arms, topmost first, each once.
pub fn things_at(app: &mut App, p: Point) -> Vec<Thing> {
    let mut out: Vec<Thing> = vec![];
    for t in all_at(app, p) {
        let coat = coat_of(app, &t);
        let t = on_level(&app.studio.path, &coat, t);
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

pub fn select(app: &mut App, t: &Thing) {
    match t {
        Thing::Layer(id) => app.studio.select_layer(*id),
        Thing::Part(path, i) => app.studio.select_part(path.clone(), *i),
    }
}

fn is_selected(app: &App, t: &Thing) -> bool {
    match t {
        Thing::Layer(id) => app.studio.is_selected(*id),
        Thing::Part(path, i) => app.studio.path == *path && app.studio.selection == Selection::Part(*i),
    }
}

/// Shift adds to the selection, Alt goes to the next thing below, Ctrl reaches into nested arms.
pub fn click(app: &mut App, map: Map, at: Pos2, m: Modifiers) {
    let p = map.doc(at);
    let things = if m.command { all_at(app, p) } else { things_at(app, p) };
    let next = if m.alt {
        let now = things.iter().position(|t| is_selected(app, t));
        things.get(now.map_or(0, |i| (i + 1) % things.len().max(1)))
    } else {
        things.first()
    };
    match next {
        Some(Thing::Layer(id)) if m.shift => app.studio.toggle_selected(*id),
        Some(_) if m.shift => {}
        Some(t) => select(app, &t.clone()),
        None if crate::panels::around::point_at(app, p) => {}
        None => {
            app.studio.selection = Selection::None;
            app.studio.path.clear();
        }
    }
}

pub fn label(app: &App, t: &Thing) -> String {
    match t {
        Thing::Layer(id) => app.studio.doc.find_layer(*id).map_or("Layer".into(), |(_, l)| layer_label(l)),
        Thing::Part(path, i) => {
            let coat = app.studio.doc.coat_at(path).unwrap_or(&app.studio.doc.coat);
            crate::several::part_name(coat, *i)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::{render, Coat, Document, Layer, RenderOptions};

    fn hit(id: &str, at: Point) -> Option<f64> {
        let doc = Document::new("t", "square", Coat::plain("azure").with(Layer::charge(id, "or").at(0.5, 0.5, 0.8)));
        let out = render(&doc, &RenderOptions { draft: true, ..Default::default() });
        let art = charges::outlines(id, &Default::default()).unwrap();
        on_charge(&out.layers[0], &art, (false, false), at, 5.0)
    }

    #[test]
    fn clicks_beside_a_star_miss_it() {
        assert_eq!(hit("mullet", Point::new(500.0, 500.0)), Some(0.0));
        // Inside its box, between two points.
        assert_eq!(hit("mullet", Point::new(130.0, 130.0)), None);
    }

    #[test]
    fn the_field_of_an_inset_lies_on_top_of_it() {
        let inner = Coat::plain("or");
        let doc = Document::new("t", "square", Coat::plain("azure").with(Layer::inset("square", inner).at(0.5, 0.5, 0.5)));
        let out = render(&doc, &RenderOptions { draft: true, ..Default::default() });
        let (id, at) = (out.layers[0].id, Point::new(500.0, 500.0));
        let things = stacked(vec![Thing::Layer(id)], &out.regions, at);
        assert_eq!(things, [Thing::Part(vec![CoatStep::Inset(id)], 0), Thing::Layer(id), Thing::Part(vec![], 0)]);
    }

    #[test]
    fn a_ring_can_be_clicked_near_but_not_through() {
        assert_eq!(hit("annulet", Point::new(500.0, 500.0)), None);
    }

    #[test]
    fn clicks_stay_on_the_level_worked_on() {
        let (quarter, lion) = (CoatStep::Part(0), Thing::Layer(7));
        assert_eq!(on_level(&[], std::slice::from_ref(&quarter), lion.clone()), Thing::Part(vec![], 0));
        assert_eq!(on_level(std::slice::from_ref(&quarter), std::slice::from_ref(&quarter), lion.clone()), lion);
        assert_eq!(on_level(&[], &[CoatStep::Inset(3)], lion.clone()), Thing::Layer(3));
        // From one quarter straight to the next.
        assert_eq!(on_level(&[quarter], &[CoatStep::Part(1)], lion), Thing::Part(vec![], 1));
    }

    #[test]
    fn lines_are_hit_on_and_beside_their_stroke_only() {
        use tabard_core::{Contour, Figure, Node, Stroke};
        let hit = |figure: Figure, fill: Option<tabard_core::Fill>, at: (f64, f64)| {
            let d = Drawing { figure, fill, stroke: Stroke { ink: "or".into(), width: 0.03 }, transform: tabard_core::Transform { size: 0.4, ..Default::default() } };
            let doc = Document::new("t", "square", Coat::plain("azure").with(Layer::new(LayerKind::Drawing(d.clone()))));
            let out = render(&doc, &RenderOptions { draft: true, ..Default::default() });
            on_drawing(&out.layers[0], &d, Point::from(at), 5.0)
        };
        let line = || Figure::Path { points: vec![(-0.5, 0.0), (0.5, 0.0)], closed: false, smooth: false };
        assert_eq!(hit(line(), None, (450.0, 510.0)), Some(0.0));
        assert!(hit(line(), None, (450.0, 518.0)).is_some_and(|d| d > 0.0));
        assert_eq!(hit(line(), None, (450.0, 530.0)), None);
        assert_eq!(hit(line(), None, (800.0, 500.0)), None);
        let curve = || Figure::Path { points: vec![(-0.5, 0.15), (-0.17, -0.15), (0.17, 0.15), (0.5, -0.15)], closed: false, smooth: true };
        let shape = || Figure::Shape { contours: vec![Contour { nodes: [(0.0, -0.5), (0.0, 0.5)].map(|at| Node { at, ..Default::default() }).into(), closed: false }] };
        assert_eq!(hit(curve(), None, (900.0, 500.0)), None, "to the right of a curve");
        assert_eq!(hit(shape(), None, (900.0, 500.0)), None, "to the right of a stroke");
        assert_eq!(hit(shape(), None, (500.0, 450.0)), Some(0.0));
        // An open outline is filled as if a straight line closed it.
        let bow = || Figure::Path { points: vec![(-0.5, 0.0), (0.0, -0.5), (0.5, 0.0)], closed: false, smooth: false };
        assert_eq!(hit(bow(), Some("or".into()), (500.0, 450.0)), Some(0.0));
        assert_eq!(hit(bow(), None, (500.0, 480.0)), None);
        assert_eq!(hit(bow(), Some("or".into()), (900.0, 450.0)), None);
    }
}
