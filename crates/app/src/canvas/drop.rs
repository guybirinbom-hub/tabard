//! Taking things that are dragged from the panels.

use super::{frame, layer_box, pick, Map};
use crate::app::App;
use crate::carry::{self, What};
use crate::{inks, library};
use crate::panels::{self, field::band_ink};
use crate::several::coat_geom;
use crate::studio::Selection;
use eframe::egui::{Painter, Response, Shape, Stroke, Ui};
use tabard_core::kurbo::{Point, Rect, Shape as _};
use tabard_core::render::{RegionBox, RenderOutput};
use tabard_core::suggest::Spot;
use tabard_core::{arrange, geom, ordinaries, Arrangement, CoatStep, Figure, Fill, Ink, Layer, LayerKind, Transform};

pub fn show(app: &mut App, ui: &Ui, resp: &Response, p: &Painter, map: Map) {
    let Some(at) = ui.ctx().pointer_latest_pos() else { return };
    if app.canvas.covered.iter().any(|r| r.contains(at)) {
        // Nobody sees what lies behind the bar and the strips, so nothing is dropped on it.
        let _ = carry::dropped(resp);
        return;
    }
    let at = map.doc(at);
    if let Some(cargo) = carry::dropped(resp) {
        if is_shut(app, at, &cargo.what) {
            app.say(ui.ctx(), super::bars::LOCKED);
            return;
        }
        match &cargo.what {
            What::Fill(f) => paint(app, at, f),
            What::Layer(l) => lay(app, at, (**l).clone()),
            What::Charge(pick, layout) => {
                if let Some(spot) = charge_spot(app, at, layout) {
                    let id = pick.clone().into_id(app);
                    library::place_charge(app, &id, layout, Some(spot));
                }
            }
        }
        return;
    }
    let Some(cargo) = carry::over(resp) else { return };
    if is_shut(app, at, &cargo.what) {
        return;
    }
    let line = Stroke::new(2.5, super::overlay::HINT);
    let show = |path: &tabard_core::kurbo::BezPath| {
        for poly in geom::flatten(path, 0.6 / f64::from(map.scale)) {
            // Piece by piece, as the corners of one long line shoot out as spikes where they are sharp.
            let points: Vec<_> = poly.iter().map(|q| map.screen(*q)).collect();
            p.extend((0..points.len()).map(|i| Shape::line_segment([points[i], points[(i + 1) % points.len()]], line)));
        }
    };
    match &cargo.what {
        What::Fill(_) => match target(app, at) {
            Some(pick::Thing::Layer(id)) => {
                if let Some(b) = layer_box(app, id) {
                    if super::overlay::is_line(app, id) {
                        for l in super::overlay::lines(&b.hit, map) {
                            p.extend(l.windows(2).map(|w| Shape::line_segment([w[0], w[1]], line)));
                        }
                    } else {
                        show(&b.hit);
                    }
                }
            }
            Some(pick::Thing::Part(coat, i)) => {
                if let Some(pic) = &app.preview.picture {
                    pic.output.regions.iter().filter(|r| r.coat == coat && r.part == i).for_each(|r| show(&r.path));
                }
            }
            None => {
                let boxes = app.preview.picture.as_ref().map(|pic| &pic.output.pieces);
                if let (Some(piece), Some(boxes)) = (panels::around::piece_at(app, at).filter(|_| inks::shows(&app.studio.doc.style.kind, false)), boxes) {
                    boxes.iter().filter(|b| b.piece == piece).for_each(|b| show(&b.rect.to_path(0.1)));
                }
            }
        },
        What::Layer(l) => {
            let Some((path, area)) = place(app, at, l) else { return };
            match (&l.kind, frame::of(app, &path)) {
                (LayerKind::Ordinary(o), Some(f)) => {
                    let geom = coat_geom(&app.studio.doc, &path);
                    let body = geom::boolean(&ordinaries::outline(o, &geom), &geom.path, geom::BoolOp::Intersect);
                    show(&(f.to_doc * f.from_geom(&geom) * body));
                }
                _ => show(&area.to_path(0.1)),
            }
        }
        What::Charge(pick, layout) => {
            let Some((path, spot)) = charge_spot(app, at, layout) else { return };
            let Some(f) = frame::of(app, &path) else { return };
            let geom = coat_geom(&app.studio.doc, &path);
            let t = Transform { x: spot.x, y: spot.y, size: spot.size, ..Default::default() };
            let (area, art) = pick.outline();
            for one in arrange::places(layout, &t, &geom, area.width() / area.height().max(1e-6)) {
                show(&(f.to_doc * f.from_geom(&geom) * one.affine(area) * art.clone()));
            }
        }
    }
}

/// Whether what is dropped here would go into locked arms. Those being worked on are open.
fn is_shut(app: &mut App, at: Point, what: &What) -> bool {
    let coat = match what {
        What::Fill(_) => target(app, at).map(|t| pick::coat_of(app, &t)),
        _ => app.preview.picture.as_ref().and_then(|pic| region_at(&pic.output, at)).map(|r| r.coat.clone()),
    };
    let coat = coat.unwrap_or_default();
    coat.iter().enumerate().any(|(i, step)| match step {
        CoatStep::Inset(id) => !app.studio.path.starts_with(&coat[..=i]) && app.studio.doc.find_layer(*id).is_some_and(|(_, l)| l.locked),
        CoatStep::Part(_) => false,
    })
}

/// The innermost piece of a field under a point.
fn region_at(out: &RenderOutput, at: Point) -> Option<&RegionBox> {
    out.regions.iter().rev().find(|r| r.path.winding(at) != 0)
}

/// Where a charge dropped here goes: the arms and the place in them.
fn charge_spot(app: &App, at: Point, layout: &Arrangement) -> Option<(Vec<CoatStep>, Spot)> {
    // One charge has a size of its own, several share out the field.
    let size = if layout.kind == "single" { library::DROPPED } else { 0.7 };
    let (path, area) = place(app, at, &Layer::charge("", Ink::default()).at(0.5, 0.5, size))?;
    let (f, (x, y)) = share(app, &path, area)?;
    if layout.kind == "semy" {
        return Some((path, Spot { x: 0.5, y: 0.5, size: 0.9 }));
    }
    Some((path, Spot { x, y, size: f }))
}

/// Size and middle of an area as the coat at `path` measures them.
fn share(app: &App, path: &[CoatStep], area: Rect) -> Option<(f64, (f64, f64))> {
    let f = frame::of(app, path)?;
    let whole = f.to_doc.transform_rect_bbox(f.field);
    Some((area.width() / whole.width().min(whole.height()).max(1e-6), f.share(area.center())))
}

/// What a colour dropped here would paint: the topmost thing, however deeply nested.
fn target(app: &mut App, at: Point) -> Option<pick::Thing> {
    let things = pick::all_at(app, at);
    let kind = app.studio.doc.style.kind.clone();
    // Where a style colours only the field, paint goes past what lies on it.
    let things = things.into_iter().filter(|t| match t {
        pick::Thing::Layer(_) => inks::shows(&kind, false),
        pick::Thing::Part(coat, _) => inks::shows(&kind, inks::is_field(coat)),
    });
    things.into_iter().find(|t| match t {
        // Arms have no colour of their own; what is in them does.
        pick::Thing::Layer(id) => app.studio.doc.find_layer(*id).is_some_and(|(_, l)| !matches!(l.kind, LayerKind::Inset(_))),
        pick::Thing::Part(..) => true,
    })
}

fn paint(app: &mut App, at: Point, fill: &Fill) {
    let Some(t) = target(app, at) else {
        if let Some(piece) = panels::around::piece_at(app, at).filter(|_| inks::shows(&app.studio.doc.style.kind, false)) {
            piece.paint(&mut app.studio.doc.achievement, fill);
        }
        return;
    };
    pick::select(app, &t);
    paint_selection(app, fill);
}

/// Gives everything selected a fill. False when nothing selected can take one.
pub fn paint_selection(app: &mut App, fill: &Fill) -> bool {
    let field = matches!(app.studio.selection, Selection::Part(_)) && inks::is_field(&app.studio.path);
    if !inks::shows(&app.studio.doc.style.kind, field) {
        return false;
    }
    match app.studio.selection {
        // Arms in a part are coloured like a small shield: their field.
        Selection::Part(i) => match app.studio.coat_mut().parts.get_mut(i).and_then(|p| if p.coat.is_some() { p.coat.as_mut()?.parts.first_mut() } else { Some(p) }).filter(|p| p.coat.is_none()) {
            Some(p) => {
                p.fill = fill.clone();
                true
            }
            None => false,
        },
        Selection::Layer(_) => {
            app.studio.each_selected(|l| paint_layer(l, fill));
            app.studio.selected_layers().iter().any(|l| !l.locked && l.visible)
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
        // A line from one point to another has no inside to fill.
        LayerKind::Drawing(d) if (d.fill.is_none() || matches!(&d.figure, Figure::Path { points, .. } if points.len() < 3)) && d.stroke.width > 0.0 => d.stroke.ink = fill.main_ink(),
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
/// The innermost arms under the pointer take it, whichever are being worked on; beside the design
/// there is nothing to drop it on. On a divided field things settle in the middle of the piece they
/// are dropped on, at a size that fits it.
fn place(app: &App, at: Point, l: &Layer) -> Option<(Vec<CoatStep>, Rect)> {
    let pic = app.preview.picture.as_ref()?;
    let region = region_at(&pic.output, at)?;
    let path = region.coat.clone();
    let f = frame::of(app, &path)?;
    let whole = f.to_doc.transform_rect_bbox(f.field);
    if matches!(l.kind, LayerKind::Ordinary(_)) {
        return Some((path, whole));
    }
    let piece = Some(region.path.bounding_box()).filter(|b| b.area() < whole.area() * 0.7);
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
    let Some((size, (x, y))) = share(app, &path, area) else { return };
    app.studio.work_in(path);
    if let Some(t) = l.transform_mut() {
        (t.x, t.y, t.size) = (x, y, size);
    }
    // In a colour that shows here, which may not be the place the panel had in mind.
    if let LayerKind::Ordinary(o) = &mut l.kind {
        o.fill = band_ink(app.studio.coat(), &app.studio.doc.palette).into();
    } else if let Some(ink) = library::with_site(app, |s| s.ink_on(&s.under(x, y, size))) {
        paint_layer(&mut l, &ink.into());
    }
    panels::add(app, l);
}
