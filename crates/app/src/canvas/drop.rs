//! Taking things that are dragged from the panels.

use super::{frame, layer_box, pick, Map};
use crate::app::App;
use crate::carry::{self, What};
use crate::panels;
use crate::several::coat_geom;
use crate::studio::Selection;
use eframe::egui::{Painter, Response, Shape, Stroke, Ui};
use tabard_core::kurbo::{Point, Rect, Shape as _};
use tabard_core::{geom, ordinaries, CoatStep, Fill, Layer, LayerKind};

pub fn show(app: &mut App, ui: &Ui, resp: &Response, p: &Painter, map: Map) {
    let Some(at) = ui.ctx().pointer_latest_pos().map(|q| map.doc(q)) else { return };
    if let Some(what) = carry::dropped(resp) {
        match what {
            What::Fill(f) => paint(app, at, f),
            What::Layer(l) => lay(app, at, *l),
        }
        return;
    }
    let Some(what) = carry::over(resp) else { return };
    let line = Stroke::new(2.5, super::overlay::HINT);
    let show = |path: &tabard_core::kurbo::BezPath| {
        for poly in geom::flatten(path, 0.6 / f64::from(map.scale)) {
            p.add(Shape::closed_line(poly.iter().map(|q| map.screen(*q)).collect(), line));
        }
    };
    match what {
        What::Fill(_) => match target(app, at) {
            Some(pick::Thing::Layer(id)) => {
                if let Some(b) = layer_box(app, id) {
                    show(&b.hit);
                }
            }
            Some(pick::Thing::Part(coat, i)) => {
                if let Some(pic) = &app.preview.picture {
                    pic.output.regions.iter().filter(|r| r.coat == coat && r.part == i).for_each(|r| show(&r.path));
                }
            }
            None => {}
        },
        What::Layer(l) => {
            let Some((path, area)) = place(app, at, &l) else { return };
            match (&l.kind, frame::of(app, &path)) {
                (LayerKind::Ordinary(o), Some(f)) => {
                    let geom = coat_geom(&app.studio.doc, &path);
                    let body = geom::boolean(&ordinaries::outline(o, &geom), &geom.path, geom::BoolOp::Intersect);
                    show(&(f.to_doc * f.from_geom(&geom) * body));
                }
                _ => show(&area.to_path(0.1)),
            }
        }
    }
}

/// What a colour dropped here would paint: the topmost thing, however deeply nested.
fn target(app: &mut App, at: Point) -> Option<pick::Thing> {
    let things = pick::all_at(app, at);
    things.into_iter().find(|t| match t {
        // Arms have no colour of their own; what is in them does.
        pick::Thing::Layer(id) => app.studio.doc.find_layer(*id).is_some_and(|(_, l)| !matches!(l.kind, LayerKind::Inset(_))),
        pick::Thing::Part(..) => true,
    })
}

fn paint(app: &mut App, at: Point, fill: Fill) {
    let Some(t) = target(app, at) else { return };
    pick::select(app, &t);
    paint_selection(app, &fill);
}

/// Gives everything selected a fill. False when nothing selected can take one.
pub fn paint_selection(app: &mut App, fill: &Fill) -> bool {
    match app.studio.selection {
        Selection::Part(i) => match app.studio.coat_mut().parts.get_mut(i).filter(|p| p.coat.is_none()) {
            Some(p) => {
                p.fill = fill.clone();
                true
            }
            None => false,
        },
        Selection::Layer(_) => {
            app.studio.each_selected(|l| paint_layer(l, fill));
            true
        }
        Selection::None => false,
    }
}

fn paint_layer(l: &mut Layer, fill: &Fill) {
    match &mut l.kind {
        LayerKind::Ordinary(o) => {
            o.fill = fill.clone();
            o.counterchanged = false;
        }
        LayerKind::Charges(g) => {
            g.fill = fill.clone();
            (g.proper, g.counterchanged) = (false, false);
        }
        LayerKind::Text(t) => t.ink = fill.main_ink(),
        LayerKind::Drawing(d) if d.fill.is_none() && d.stroke.width > 0.0 => d.stroke.ink = fill.main_ink(),
        LayerKind::Drawing(d) => d.fill = Some(fill.clone()),
        LayerKind::Inset(i) => {
            if let Some(p) = i.coat.parts.first_mut().filter(|p| p.coat.is_none()) {
                p.fill = fill.clone();
            }
        }
    }
}

/// Coat a layer dropped here goes to, and the area it would take in the document.
///
/// Arms inside a part take what is dropped on them. On a divided field things settle in the
/// middle of the piece they are dropped on, at a size that fits it.
fn place(app: &App, at: Point, l: &Layer) -> Option<(Vec<CoatStep>, Rect)> {
    let pic = app.preview.picture.as_ref()?;
    let region = pic.output.regions.iter().rev().find(|r| r.path.winding(at) != 0);
    let path = match region {
        Some(r) if r.coat.starts_with(&app.studio.path) => r.coat.clone(),
        _ => app.studio.path.clone(),
    };
    let f = frame::of(app, &path)?;
    let whole = f.to_doc.transform_rect_bbox(f.field);
    if matches!(l.kind, LayerKind::Ordinary(_)) {
        return Some((path, whole));
    }
    let piece = region.filter(|r| r.coat == path).map(|r| r.path.bounding_box()).filter(|b| b.area() < whole.area() * 0.7);
    let size = l.transform().map_or(0.5, |t| t.size) * whole.width().min(whole.height());
    let Some(b) = piece else {
        let near = (at - whole.center()).hypot() < whole.width().min(whole.height()) * 0.05;
        let c = if near { whole.center() } else { at };
        return Some((path, Rect::from_center_size(c, (size, size))));
    };
    let size = size.min(b.width().min(b.height()) * 0.72);
    let c = if (at - b.center()).hypot() < size * 0.4 { b.center() } else { at };
    Some((path, Rect::from_center_size(c, (size, size))))
}

fn lay(app: &mut App, at: Point, mut l: Layer) {
    let Some((path, area)) = place(app, at, &l) else { return };
    let Some(f) = frame::of(app, &path) else { return };
    let unit = f.to_doc.transform_rect_bbox(f.field);
    if let Some(t) = l.transform_mut() {
        (t.x, t.y) = f.share(area.center());
        t.size = area.width() / unit.width().min(unit.height()).max(1e-6);
    }
    if app.studio.path != path {
        app.studio.path = path;
        app.studio.selection = Selection::None;
    }
    panels::add(app, l);
}
