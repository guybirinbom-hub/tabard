//! Where layers go when they are moved, resized or turned, without drawing anything: for editors
//! that move a picture of the layers (see [`crate::render::Lift`]) instead of drawing a new one.

use crate::geom::{boolean, polygon, BoolOp, Geom};
use crate::model::*;
use crate::render::{corners, figure_outline, quad_of, turn_about, LayerBox, Place};
use crate::{arrange, charges, divisions, draw, ordinaries, shapes, text};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};

/// Deeper fields than this are not drawn; see [`crate::render`].
const MAX_DEPTH: usize = 6;
/// More copies than this move as one.
const MAX_COPIES: usize = 64;
/// Two places are the same if they lie nearer than this share of the field.
const SAME: f64 = 1.5e-3;

/// A field that shows the coat at some path. Quarters may show the same coat several times.
#[derive(Clone, Debug)]
pub struct Site {
    pub geom: Geom,
    pub to_doc: Affine,
    /// The field is seen only inside all of these outlines. Document coordinates.
    pub cut: Vec<BezPath>,
}

/// All fields that show the coat at `path`, in the order in which they are drawn.
pub fn sites(doc: &Document, path: &[CoatStep]) -> Vec<Site> {
    let geom = shapes::geom(&doc.shape);
    let cut = vec![geom.path.clone()];
    let mut out = vec![];
    walk(&doc.coat, Site { geom, to_doc: Affine::IDENTITY, cut }, path, 0, &mut out);
    out
}

fn walk(coat: &Coat, at: Site, path: &[CoatStep], depth: usize, out: &mut Vec<Site>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Some((step, rest)) = path.split_first() else {
        out.push(at);
        return;
    };
    match step {
        CoatStep::Part(part) => {
            let Some(inner) = coat.parts.get(*part).and_then(|p| p.coat.as_deref()) else { return };
            let regions = divisions::regions(&coat.division, &at.geom);
            let n = regions.len();
            for r in regions.iter().filter(|r| coat.part_index(r.index, r.slot, n) == *part) {
                let (exact, center) = if n == 1 { (at.geom.path.clone(), Some(at.geom.center)) } else { (boolean(&r.path, &at.geom.path, BoolOp::Intersect), None) };
                if exact.elements().is_empty() {
                    continue;
                }
                let mut cut = at.cut.clone();
                // The region lies inside its field, so it takes that one's place.
                cut.pop();
                cut.push(at.to_doc * exact.clone());
                walk(inner, Site { geom: Geom::new(exact, center), to_doc: at.to_doc, cut }, rest, depth + 1, out);
            }
        }
        CoatStep::Inset(id) => {
            let Some(layer) = coat.layers.iter().find(|l| l.id == *id && l.visible) else { return };
            let LayerKind::Inset(i) = &layer.kind else { return };
            let (g, spin) = inset(i, &at.geom);
            let to_doc = at.to_doc * spin;
            let mut cut = at.cut;
            cut.push(to_doc * g.path.clone());
            walk(&i.coat, Site { geom: g, to_doc, cut }, rest, depth + 1, out);
        }
    }
}

/// The field of an inset before it is turned and mirrored, and what does that.
fn inset(i: &Inset, geom: &Geom) -> (Geom, Affine) {
    let base = shapes::geom(&i.shape);
    let c = geom.at(i.transform.x, i.transform.y);
    (base.transformed(inset_place(i, &base, geom)), turn_about(&i.transform, c))
}

fn inset_place(i: &Inset, base: &Geom, geom: &Geom) -> Affine {
    let t = &i.transform;
    let k = (t.size.clamp(0.01, 4.0) * geom.unit) / base.rect.width().max(base.rect.height());
    Affine::translate(geom.at(t.x, t.y).to_vec2())
        * Affine::scale_non_uniform(k * t.stretch.clamp(0.1, 10.0), k)
        * Affine::translate(-base.rect.center().to_vec2())
}

/// A part of the lifted picture and what moves it.
#[derive(Clone, Debug)]
pub struct Step {
    /// Which field it is seen in, by index into the sites.
    pub site: usize,
    /// The part, or everything. In document coordinates of the lifted picture.
    pub cell: Option<Rect>,
    pub by: Affine,
}

/// How layers have moved between two states of a design.
#[derive(Clone, Debug)]
pub struct Motion {
    pub steps: Vec<Step>,
    /// Not quite where they belong, or something else about them has changed.
    pub rough: bool,
    /// Where each of the layers is now, once per site: the site, the box, and how its inside moved.
    pub boxes: Vec<(usize, LayerBox, Affine)>,
}

/// How the layers `ids` of the coat at `path` get from where they are in `was` to where they are
/// in `now`. `None` if the two differ in anything else that is drawn.
pub fn between(was: &Document, now: &Document, path: &[CoatStep], ids: &[u64], sites: &[Site]) -> Option<Motion> {
    if !alike(was, now, path, ids) {
        return None;
    }
    let (from, to) = (was.coat_at(path)?, now.coat_at(path)?);
    let mut out = Motion { steps: vec![], rough: false, boxes: vec![] };
    for (n, site) in sites.iter().enumerate() {
        // Moves of single copies in the field's own axes, with the place each copy came from.
        let mut moves: Vec<(Rect, Affine)> = vec![];
        for (a, b) in from.layers.iter().zip(&to.layers).filter(|(a, _)| ids.contains(&a.id) && a.visible) {
            let (own, fits) = moved(was, now, a, b, from, to, &site.geom);
            out.rough |= !fits;
            let (quad, hit) = outline(now, b, to, &site.geom);
            let whole = own.first().map_or(Affine::IDENTITY, |m| m.1);
            let d = site.to_doc;
            let b = LayerBox { id: b.id, coat: path.to_vec(), quad: quad.map(|p| d * p), hit: d * hit, field: site.geom.rect, to_doc: d };
            out.boxes.push((n, b, d * whole * d.inverse()));
            moves.extend(own);
        }
        let Some(first) = moves.first().copied() else { continue };
        let near = SAME * site.geom.unit;
        let whole = |r: Rect| site.to_doc.transform_rect_bbox(r);
        let step = |cell, by| Step { site: n, cell, by: site.to_doc * by * site.to_doc.inverse() };
        if moves.iter().all(|(r, by)| corners(*r).iter().all(|p| (*by * *p).distance(first.1 * *p) < near)) {
            out.steps.push(step(None, first.1));
            continue;
        }
        let cells: Vec<Rect> = moves.iter().map(|m| whole(m.0)).collect();
        match room(&cells, 0.05 * site.geom.unit).filter(|_| moves.len() <= MAX_COPIES) {
            Some(room) => out.steps.extend(cells.iter().zip(&moves).map(|(c, m)| step(Some(c.inflate(room, room)), m.1))),
            None => {
                out.rough = true;
                out.steps.push(step(None, first.1));
            }
        }
    }
    // Several fields must not show what overflows from each other.
    if sites.len() > 1 && out.steps.iter().all(|s| s.cell.is_none()) {
        let cells: Vec<Option<Rect>> = out.steps.iter().map(|s| {
            let own = from.layers.iter().filter(|l| ids.contains(&l.id) && l.visible);
            own.map(|l| (sites[s.site].to_doc * polygon(&outline(was, l, from, &sites[s.site].geom).0)).bounding_box()).reduce(|a, b| a.union(b))
        }).collect();
        if let Some(cells) = cells.into_iter().collect::<Option<Vec<_>>>() {
            if let Some(room) = room(&cells, 0.05 * sites[0].geom.unit) {
                out.steps.iter_mut().zip(cells).for_each(|(s, c)| s.cell = Some(c.inflate(room, room)));
            }
        }
    }
    Some(out)
}

/// By how much boxes can grow, up to `most`, without touching. `None` if they overlap already.
fn room(cells: &[Rect], most: f64) -> Option<f64> {
    let mut free = most * 2.0;
    for (i, a) in cells.iter().enumerate() {
        for b in &cells[..i] {
            let x = (a.x0 - b.x1).max(b.x0 - a.x1);
            let y = (a.y0 - b.y1).max(b.y0 - a.y1);
            free = free.min(x.max(y));
        }
    }
    (free > 0.0).then_some(free / 2.0)
}

/// Whether two designs look the same but for the layers `ids` of the coat at `path`.
pub fn alike(a: &Document, b: &Document, path: &[CoatStep], ids: &[u64]) -> bool {
    a.shape == b.shape
        && a.achievement == b.achievement
        && a.style == b.style
        && a.palette == b.palette
        && a.background == b.background
        && same_coat(&a.coat, &b.coat, path, ids)
        && same_art(a, b)
}

/// Imported artwork never changes under its key.
fn same_art(a: &Document, b: &Document) -> bool {
    a.assets.len() == b.assets.len() && a.assets.iter().zip(&b.assets).all(|((k, x), (l, y))| k == l && x.body.len() == y.body.len() && x.tintable == y.tintable && x.tints == y.tints && x.bbox == y.bbox)
}

fn same_coat(a: &Coat, b: &Coat, path: &[CoatStep], ids: &[u64]) -> bool {
    if a.division != b.division || a.parts.len() != b.parts.len() || a.layers.len() != b.layers.len() {
        return false;
    }
    let (step, rest) = (path.first(), path.get(1..).unwrap_or_default());
    let parts = a.parts.iter().zip(&b.parts).enumerate().all(|(i, (x, y))| match (step, &x.coat, &y.coat) {
        (Some(CoatStep::Part(p)), Some(c), Some(d)) if *p == i => x.fill == y.fill && same_coat(c, d, rest, ids),
        _ => x == y,
    });
    parts && a.layers.iter().zip(&b.layers).all(|(x, y)| match (step, &x.kind, &y.kind) {
        (None, ..) if ids.contains(&x.id) => x.id == y.id && x.visible == y.visible,
        (Some(CoatStep::Inset(id)), LayerKind::Inset(i), LayerKind::Inset(j)) if *id == x.id => {
            let bare = |l: &Layer, i: &Inset| (l.id, l.visible, l.opacity, l.shadow, i.shape.clone(), i.transform.clone(), i.edge.clone());
            bare(x, i) == bare(y, j) && same_coat(&i.coat, &j.coat, rest, ids)
        }
        _ => x == y,
    })
}

/// Box corners and area of a layer in the axes of its field, as the renderer reports them.
pub fn outline(doc: &Document, l: &Layer, coat: &Coat, geom: &Geom) -> ([Point; 4], BezPath) {
    match &l.kind {
        LayerKind::Ordinary(o) => {
            let exact = boolean(&ordinaries::outline(o, geom), &geom.path, BoolOp::Intersect);
            (corners(exact.bounding_box()), exact)
        }
        LayerKind::Charges(g) => {
            let (aspect, places) = copies(doc, g, geom);
            let hit = places.iter().flat_map(|p| polygon(&quad_of(p, aspect))).collect();
            let quad = if places.len() == 1 { quad_of(&places[0], aspect) } else { arrange::frame(&g.arrangement, &g.transform, geom, &places) };
            (quad, hit)
        }
        LayerKind::Text(t) => {
            let art = text::layout_among(doc, t, &coat.layers, geom);
            (art.quad, art.hit)
        }
        LayerKind::Drawing(d) => {
            let (outline, quad) = figure_outline(d, geom);
            (quad, outline)
        }
        LayerKind::Inset(i) => {
            let (g, spin) = inset(i, geom);
            (corners(g.rect).map(|p| spin * p), spin * g.path)
        }
    }
}

fn copies(doc: &Document, g: &ChargeGroup, geom: &Geom) -> (f64, Vec<Place>) {
    let aspect = charges::aspect(doc, &g.charge, &g.params);
    (aspect, arrange::places(&g.arrangement, &g.transform, geom, aspect))
}

/// `l` with the place of `at`: equal to `at` if nothing but the place differs.
fn put(l: &Layer, at: &Layer) -> Layer {
    let mut l = l.clone();
    match (&mut l.kind, &at.kind) {
        (LayerKind::Ordinary(a), LayerKind::Ordinary(b)) => a.offset = b.offset,
        _ => {
            if let (Some(a), Some(b)) = (l.transform_mut(), at.transform()) {
                *a = b.clone();
            }
            // The size of a ring of letters.
            if let (LayerKind::Text(a), LayerKind::Text(b)) = (&mut l.kind, &at.kind) {
                if a.path == b.path && a.path.starts_with("circle") {
                    a.bend = b.bend;
                }
            }
        }
    }
    l
}

/// Moves of the copies of a layer, each with the box it came from, in the axes of the field, and
/// whether that is exactly what a new picture would show.
fn moved(was: &Document, now: &Document, a: &Layer, b: &Layer, from: &Coat, to: &Coat, geom: &Geom) -> (Vec<(Rect, Affine)>, bool) {
    let bounds = |q: [Point; 4]| polygon(&q).bounding_box();
    let stay = |l: &Layer, doc: &Document, coat: &Coat| bounds(outline(doc, l, coat, geom).0);
    if a == b {
        return (vec![(stay(a, was, from), Affine::IDENTITY)], true);
    }
    // Of the layer as it was, moved; what else has changed needs drawing.
    let alike = put(a, b) == *b;
    match (&a.kind, &b.kind) {
        (LayerKind::Ordinary(o), LayerKind::Ordinary(p)) => {
            let moves = ordinaries::supports(&o.kind).offset;
            let by = if moves { Vec2::new((p.offset.0 - o.offset.0) * geom.rect.width(), (p.offset.1 - o.offset.1) * geom.rect.height()) } else { Vec2::ZERO };
            // Bands run on to the edge, so they never just move.
            (vec![(stay(a, was, from), Affine::translate(by))], alike && by == Vec2::ZERO)
        }
        (LayerKind::Charges(g), LayerKind::Charges(h)) => {
            let counter = h.counterchanged;
            let ((aspect, p), (_, q)) = (copies(was, g, geom), copies(now, h, geom));
            let unit = Rect::from_center_size(Point::ORIGIN, (aspect.min(1.0), 1.0 / aspect.max(1.0)));
            let by = |p: &Place, q: &Place| q.affine(unit) * inverse(p.affine(unit));
            if p.len() == q.len() && !p.is_empty() {
                return (p.iter().zip(&q).map(|(p, q)| (bounds(quad_of(p, aspect)), by(p, q))).collect(), alike && !counter);
            }
            let as_one = drift(&g.transform, &h.transform, geom);
            (vec![(stay(a, was, from), as_one)], false)
        }
        (LayerKind::Text(t), LayerKind::Text(u)) => {
            let (x, y) = (text::layout_among(was, t, &from.layers, geom), text::layout_among(now, u, &to.layers, geom));
            // Letters on a circle can grow while the circle stays, so there it is the whole that counts.
            let long = |a: &text::TextArt, t: &Transform| if t.stretch > 0.0 { (a.quad[3] - a.quad[0]).hypot() } else { 1.0 };
            let k = if t.path.starts_with("circle") { long(&y, &u.transform) / long(&x, &t.transform).max(1e-9) } else { y.cap / x.cap.max(1e-9) };
            let place = |t: &Transform, k: f64| {
                Affine::translate(geom.at(t.x, t.y).to_vec2())
                    * Affine::rotate(t.rotate.to_radians())
                    * Affine::scale_non_uniform(t.stretch.max(0.05) * if t.flip_x { -k } else { k }, if t.flip_y { -k } else { k })
            };
            let by = place(&u.transform, k) * inverse(place(&t.transform, 1.0));
            let near = SAME * geom.unit;
            let fits = x.quad.iter().zip(&y.quad).all(|(p, q)| (by * *p).distance(*q) < near)
                && x.hit.elements().len() == y.hit.elements().len()
                && points(&x.hit).zip(points(&y.hit)).all(|(p, q)| (by * p).distance(q) < near);
            (vec![(bounds(x.quad).union(x.hit.bounding_box()), by)], alike && fits)
        }
        (LayerKind::Drawing(d), LayerKind::Drawing(e)) => {
            let by = draw::placement(&e.transform, geom) * inverse(draw::placement(&d.transform, geom));
            (vec![(stay(a, was, from), by)], alike)
        }
        (LayerKind::Inset(i), LayerKind::Inset(j)) => {
            let (base, other) = (shapes::geom(&i.shape), shapes::geom(&j.shape));
            let (c, e) = (geom.at(i.transform.x, i.transform.y), geom.at(j.transform.x, j.transform.y));
            let by = turn_about(&j.transform, e) * inset_place(j, &other, geom) * inverse(turn_about(&i.transform, c) * inset_place(i, &base, geom));
            // What is in it does not just stretch.
            (vec![(stay(a, was, from), by)], alike && (i.transform.stretch - j.transform.stretch).abs() < 1e-3)
        }
        _ => (vec![(stay(a, was, from), Affine::IDENTITY)], false),
    }
}

fn points(p: &BezPath) -> impl Iterator<Item = Point> + '_ {
    p.elements().iter().filter_map(|e| e.end_point())
}

/// How far an arrangement moves when its copies do not match up one by one.
fn drift(a: &Transform, b: &Transform, geom: &Geom) -> Affine {
    Affine::translate(geom.at(b.x, b.y) - geom.at(a.x, a.y))
}

/// Inverse, or nothing at all for what has shrunk to a line.
fn inverse(a: Affine) -> Affine {
    if a.determinant().abs() > 1e-12 { a.inverse() } else { Affine::IDENTITY }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{render, templates, RenderOptions};

    fn quartered() -> (Document, Vec<CoatStep>) {
        let lion = Coat::plain("gules").with(Layer::charge("lion_rampant", "or").at(0.5, 0.5, 0.7));
        let mut d = Document::new("t", "heater", Coat::divided("quarterly", vec!["azure".into(), "or".into()]));
        d.coat.parts[0].coat = Some(Box::new(lion));
        d.assign_ids();
        (d, vec![CoatStep::Part(0)])
    }

    /// Every layer of every template lies where the renderer says.
    #[test]
    fn outlines_are_those_of_the_renderer() {
        for t in templates::all() {
            let mut doc = (t.build)();
            doc.assign_ids();
            let out = render(&doc, &RenderOptions::default());
            let mut paths: Vec<Vec<CoatStep>> = vec![];
            out.layers.iter().for_each(|b| if !paths.contains(&b.coat) { paths.push(b.coat.clone()) });
            for path in paths {
                let sites = sites(&doc, &path);
                let coat = doc.coat_at(&path).unwrap();
                for l in coat.layers.iter().filter(|l| l.visible) {
                    let seen: Vec<_> = out.layers.iter().filter(|b| b.coat == path && b.id == l.id).collect();
                    assert_eq!(seen.len(), sites.len(), "{} {path:?}", t.id);
                    for (b, s) in seen.iter().zip(&sites) {
                        let (quad, hit) = outline(&doc, l, coat, &s.geom);
                        let near = quad.iter().zip(&b.quad).all(|(p, q)| (s.to_doc * *p).distance(*q) < 1e-6);
                        assert!(near && s.to_doc * hit == b.hit && s.geom.rect == b.field, "{} {}", t.id, l.id);
                    }
                }
            }
        }
    }

    #[test]
    fn a_charge_moves_scales_and_turns_as_a_whole() {
        let mut a = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("lion_rampant", "or")));
        a.assign_ids();
        let id = a.coat.layers[0].id;
        let mut b = a.clone();
        let t = b.coat.layers[0].transform_mut().unwrap();
        (t.x, t.y, t.size, t.rotate, t.flip_x) = (0.3, 0.6, 0.4, 25.0, true);
        let s = sites(&a, &[]);
        let m = between(&a, &b, &[], &[id], &s).unwrap();
        assert!(!m.rough && m.steps.len() == 1);
        let (p, q) = (outline(&a, &a.coat.layers[0], &a.coat, &s[0].geom).0, outline(&b, &b.coat.layers[0], &b.coat, &s[0].geom).0);
        // Mirrored, the left corners come to lie on the right.
        assert!([1, 0, 3, 2].iter().zip(&p).all(|(i, p)| (m.steps[0].by * *p).distance(q[*i]) < 1e-6));
        b.coat.parts[0].fill = "gules".into();
        assert!(between(&a, &b, &[], &[id], &s).is_none());
    }

    #[test]
    fn copies_and_quarters_move_one_by_one() {
        let mut a = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("mullet", "or").grp(|g| g.arrangement = Arrangement::of("rows", 3))));
        a.assign_ids();
        let id = a.coat.layers[0].id;
        let mut b = a.clone();
        b.coat.layers[0].transform_mut().unwrap().rotate = 30.0;
        let m = between(&a, &b, &[], &[id], &sites(&a, &[])).unwrap();
        assert!(!m.rough && !m.steps.is_empty());

        let (a, path) = quartered();
        let id = a.coat_at(&path).unwrap().layers[0].id;
        let mut b = a.clone();
        b.coat_at_mut(&path).unwrap().layers[0].transform_mut().unwrap().x = 0.7;
        let s = sites(&a, &path);
        let m = between(&a, &b, &path, &[id], &s).unwrap();
        assert!(s.len() == 2 && m.steps.len() == 2 && !m.rough);
        assert!(m.steps.iter().all(|s| s.cell.is_some()));
    }

    #[test]
    fn other_changes_are_told_apart() {
        let mut a = Document::new("t", "heater", Coat::plain("azure").with(Layer::ordinary("bend", "or")).with(Layer::charge("mullet", "gules")));
        a.assign_ids();
        let (band, star) = (a.coat.layers[0].id, a.coat.layers[1].id);
        let s = sites(&a, &[]);
        let mut b = a.clone();
        crate::model::Layer::transform_mut(&mut b.coat.layers[1]).unwrap().x = 0.2;
        assert!(between(&a, &b, &[], &[band], &s).is_none());
        assert!(!between(&a, &b, &[], &[star], &s).unwrap().rough);
        // Another colour needs a new picture of the star, but not of the rest.
        if let LayerKind::Charges(g) = &mut b.coat.layers[1].kind {
            g.fill = "vert".into();
        }
        assert!(between(&a, &b, &[], &[star], &s).unwrap().rough);
    }

    #[test]
    fn mirrored_arms_show_their_contents_mirrored() {
        let inner = Coat::plain("gules").with(Layer::charge("mullet", "or").at(0.2, 0.3, 0.2));
        let mut a = Document::new("t", "square", Coat::plain("azure").with(Layer::inset("square", inner).at(0.5, 0.5, 0.5)));
        a.assign_ids();
        let id = a.coat.layers[0].id;
        let star = |d: &Document| {
            let out = render(d, &RenderOptions::default());
            let b = out.layers.iter().find(|b| b.coat == [CoatStep::Inset(id)]).unwrap().hit.bounding_box().center();
            let s = &sites(d, &[CoatStep::Inset(id)])[0];
            let own = outline(d, &d.coat_at(&[CoatStep::Inset(id)]).unwrap().layers[0], &d.coat, &s.geom).1;
            assert!((s.to_doc * own).bounding_box().center().distance(b) < 1e-6);
            b
        };
        let was = star(&a);
        for (x, y) in [(true, false), (false, true), (true, true)] {
            let mut b = a.clone();
            let t = b.coat.layers[0].transform_mut().unwrap();
            (t.flip_x, t.flip_y) = (x, y);
            let want = Point::new(if x { 1000.0 - was.x } else { was.x }, if y { 1000.0 - was.y } else { was.y });
            assert!(star(&b).distance(want) < 1e-6, "{x} {y}: {:?} not {want:?}", star(&b));
            let m = between(&a, &b, &[], &[id], &sites(&a, &[])).unwrap();
            assert!((m.steps[0].by * was).distance(want) < 1e-6);
        }
    }
}
