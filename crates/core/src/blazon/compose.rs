//! Turns what a blazon says into a coat, choosing places and sizes as a draughtsman would: each
//! group as large as the space left for it allows.

use super::ast::*;
use super::write::{CROSSED, EACH};
use crate::geom::{boolean, inset, polygon, BoolOp, Geom};
use crate::model::*;
use crate::render::{corners, quad_of, Place as Spotted};
use crate::{arrange, charges, divisions, ordinaries, text};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _, Vec2};

/// Charges are drawn no larger than this share of the field.
const LARGEST: f64 = 0.94;

pub fn coat(arms: &Arms, geom: &Geom) -> Coat {
    let mut out = Coat::default();
    if arms.parts.is_empty() {
        out.parts = vec![Part::from(arms.fill.clone())];
    } else {
        out.division = arms.division.clone();
        let regions = divisions::regions(&out.division, geom);
        let mut parts: Vec<&Arms> = arms.parts.iter().collect();
        out.parts = vec![Part::default(); parts.len()];
        if parts.len() == 2 && regions.len() > 2 && regions.len() <= 24 && !arms.parts.iter().all(Arms::is_plain) && uneven(&regions, geom) {
            // Quarters of different form are laid out one by one.
            parts = regions.iter().map(|r| &arms.parts[out.part_index(r.index, r.slot, regions.len())]).collect();
            out.parts = vec![Part::default(); parts.len()];
        }
        out.parts = parts.iter().enumerate().map(|(i, a)| part(a, i, &out, &regions, geom)).collect();
    }
    Board::new(geom).lay(&arms.items, &mut out.layers);
    out
}

fn uneven(regions: &[divisions::Region], geom: &Geom) -> bool {
    let sizes: Vec<f64> = regions.iter().map(|r| boolean(&r.path, &geom.path, BoolOp::Intersect).area().abs()).collect();
    let most = sizes.iter().copied().fold(0.0, f64::max);
    sizes.iter().any(|s| *s < most * 0.92)
}

fn part(a: &Arms, i: usize, coat: &Coat, regions: &[divisions::Region], geom: &Geom) -> Part {
    if a.is_plain() {
        return Part::from(a.fill.clone());
    }
    let region = regions.iter().find(|r| coat.part_index(r.index, r.slot, regions.len()) == i);
    let path = region.map(|r| boolean(&r.path, &geom.path, BoolOp::Intersect)).filter(|p| !p.elements().is_empty());
    let inner = path.map_or_else(|| geom.clone(), |p| Geom::new(p, None));
    Part { fill: main_fill(a), coat: Some(Box::new(self::coat(a, &inner))) }
}

/// Colour that stands for a coat where only one can be shown.
fn main_fill(a: &Arms) -> Fill {
    a.parts.first().map_or_else(|| a.fill.clone(), main_fill)
}

/// The field while things are being put on it.
struct Board<'a> {
    geom: &'a Geom,
    /// The outline less a small margin for the frame.
    field: BezPath,
    /// Outlines that keep other charges away, with whether they lie through the middle.
    taken: Vec<(BezPath, bool)>,
}

/// Width of a band laid along another, as a share of it.
const NARROW: f64 = 0.36;

/// Cells across the longer side of the field when measuring free space.
pub const CELLS: usize = 90;

/// Free space as a grid of cells.
struct Mask {
    origin: Point,
    cell: f64,
    w: usize,
    free: Vec<bool>,
    /// Middle of the free space.
    centroid: Point,
}

impl Mask {
    /// Cells inside all of `within` and none of `without`.
    fn new(rect: Rect, zone: Option<Rect>, within: &[&BezPath], without: &[&BezPath], avoid: &[Rect]) -> Mask {
        let cell = rect.width().max(rect.height()) / CELLS as f64;
        let (w, h) = ((rect.width() / cell).ceil() as usize + 1, (rect.height() / cell).ceil() as usize + 1);
        let origin = Point::new(rect.x0, rect.y0);
        let at = |i: usize| origin + Vec2::new((i % w) as f64 + 0.5, (i / w) as f64 + 0.5) * cell;
        let mut free = vec![true; w * h];
        for (path, keep) in within.iter().map(|p| (p, true)).chain(without.iter().map(|p| (p, false))) {
            let inside = covered(path, origin, cell, w, h);
            free.iter_mut().zip(inside).for_each(|(f, i)| *f &= i == keep);
        }
        for (i, f) in free.iter_mut().enumerate().filter(|(_, f)| **f) {
            *f = zone.is_none_or(|z| z.contains(at(i))) && !avoid.iter().any(|a| a.contains(at(i)));
        }
        let (n, sum) = free.iter().enumerate().filter(|(_, f)| **f).fold((0, Vec2::ZERO), |(n, s), (i, _)| (n + 1, s + at(i).to_vec2()));
        let centroid = if n > 0 { (sum / n as f64).to_point() } else { rect.center() };
        Mask { origin, cell, w, free, centroid }
    }

    /// The free cells that are also in some part of the field.
    fn part(&self, keep: impl Fn(Point) -> bool) -> Mask {
        let at = |i: usize| self.origin + Vec2::new((i % self.w) as f64 + 0.5, (i / self.w) as f64 + 0.5) * self.cell;
        let free: Vec<bool> = self.free.iter().enumerate().map(|(i, f)| *f && keep(at(i))).collect();
        let (n, sum) = free.iter().enumerate().filter(|(_, f)| **f).fold((0, Vec2::ZERO), |(n, s), (i, _)| (n + 1, s + at(i).to_vec2()));
        let centroid = if n > 0 { (sum / n as f64).to_point() } else { self.centroid };
        Mask { origin: self.origin, cell: self.cell, w: self.w, free, centroid }
    }

    /// The connected parts of the free space, from the top down, without slivers.
    fn pieces(&self) -> Vec<Mask> {
        let mut left = self.free.clone();
        let total = left.iter().filter(|f| **f).count();
        let mut out = vec![];
        while let Some(first) = left.iter().position(|f| *f) {
            let mut free = vec![false; left.len()];
            let mut stack = vec![first];
            left[first] = false;
            let (mut n, mut sum) = (0, Vec2::ZERO);
            while let Some(i) = stack.pop() {
                free[i] = true;
                n += 1;
                sum += Vec2::new((i % self.w) as f64 + 0.5, (i / self.w) as f64 + 0.5);
                for j in [i.wrapping_sub(1), i + 1, i.wrapping_sub(self.w), i + self.w] {
                    if left.get(j).copied().unwrap_or(false) {
                        left[j] = false;
                        stack.push(j);
                    }
                }
            }
            if n * 12 >= total {
                let centroid = self.origin + sum / n as f64 * self.cell;
                out.push(Mask { origin: self.origin, cell: self.cell, w: self.w, free, centroid });
            }
        }
        out.sort_by(|a, b| a.centroid.y.total_cmp(&b.centroid.y));
        out
    }

    fn clear(&self, p: Point) -> bool {
        let v = (p - self.origin) / self.cell;
        if v.x < 0.0 || v.y < 0.0 || v.x >= self.w as f64 {
            return false;
        }
        self.free.get(v.y as usize * self.w + v.x as usize).copied().unwrap_or(false)
    }

    /// Largest common size at which every copy is clear of everything and of its neighbours.
    fn largest(&self, places: &[Spotted], aspect: f64, limit: f64) -> f64 {
        if places.is_empty() || !places.iter().all(|p| self.clear(p.center)) {
            return 0.0;
        }
        let (w, h) = (aspect.min(1.0), 1.0 / aspect.max(1.0));
        let mut most = limit;
        for (i, p) in places.iter().enumerate().take(60) {
            for q in places[i + 1..].iter().take(60) {
                let d = Affine::rotate(-p.rotate.to_radians()) * (q.center - p.center).to_point();
                most = most.min((d.x.abs() / w).max(d.y.abs() / h) / 1.12);
            }
        }
        // Charges seldom fill the corners of their box.
        const RIM: [(f64, f64); 12] = [
            (0.5, 0.0), (0.5, 0.26), (0.41, 0.41), (0.26, 0.5), (0.0, 0.5), (-0.26, 0.5),
            (-0.41, 0.41), (-0.5, 0.26), (-0.5, 0.0), (0.5, -0.26), (0.0, -0.5), (0.26, -0.5),
        ];
        for p in places {
            let turn = Affine::translate(p.center.to_vec2()) * Affine::rotate(p.rotate.to_radians());
            let fits = |s: f64| {
                let ok = |x: f64, y: f64, k: f64| self.clear(turn * Point::new(x * w * s * k, y * h * s * k));
                RIM.iter().all(|&(x, y)| ok(x, y, 1.0) && ok(-x, -y, 1.0) && ok(-x, y, 1.0) && ok(x, -y, 0.6))
            };
            if fits(most) {
                continue;
            }
            let (mut lo, mut hi) = (0.0, most);
            for _ in 0..7 {
                let mid = (lo + hi) / 2.0;
                if fits(mid) { lo = mid } else { hi = mid }
            }
            most = lo;
        }
        most
    }
}

/// Which cells of a grid have their centre inside a path: row by row, from where the outline
/// crosses, which is far cheaper than asking for every cell.
pub fn covered(path: &BezPath, origin: Point, cell: f64, w: usize, h: usize) -> Vec<bool> {
    let mut lines: Vec<(Point, Point)> = vec![];
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    kurbo::flatten(path.iter(), cell * 0.1, |el| match el {
        PathEl::MoveTo(p) => {
            lines.push((last, start));
            (start, last) = (p, p);
        }
        PathEl::LineTo(p) => {
            lines.push((last, p));
            last = p;
        }
        PathEl::ClosePath => {
            lines.push((last, start));
            last = start;
        }
        _ => {}
    });
    lines.push((last, start));
    let mut out = vec![false; w * h];
    let mut crossings: Vec<(f64, i32)> = vec![];
    for row in 0..h {
        let y = origin.y + (row as f64 + 0.5) * cell;
        crossings.clear();
        crossings.extend(lines.iter().filter(|(a, b)| (a.y <= y) != (b.y <= y)).map(|(a, b)| (a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x), if a.y < b.y { 1 } else { -1 })));
        crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut winding, mut next) = (0, 0);
        for col in 0..w {
            let x = origin.x + (col as f64 + 0.5) * cell;
            while next < crossings.len() && crossings[next].0 <= x {
                winding += crossings[next].1;
                next += 1;
            }
            out[row * w + col] = winding != 0;
        }
    }
    out
}

/// A way of laying out a group that is worth trying, and how much it is preferred.
pub struct Try {
    pub kind: &'static str,
    pub rows: Vec<u32>,
    follow: bool,
    phase: f64,
    /// Turns the whole layout, copies included.
    turn: f64,
    /// Brings a ring nearer to the edge.
    tight: f64,
    favour: f64,
}

impl Try {
    fn of(kind: &'static str) -> Try {
        Try { kind, rows: vec![], follow: false, phase: 0.0, turn: 0.0, tight: 1.0, favour: 1.0 }
    }

    fn rows(rows: Vec<u32>) -> Try {
        Try { rows, ..Try::of("rows") }
    }

    fn weak(self, favour: f64) -> Try {
        Try { favour, ..self }
    }

    fn follow(self) -> Try {
        Try { follow: true, ..self }
    }

    fn turn(self, turn: f64) -> Try {
        Try { turn, ..self }
    }

    fn tight(self, tight: f64) -> Try {
        Try { tight, ..self }
    }

    fn phase(self, phase: f64) -> Try {
        Try { phase, ..self }
    }
}

/// Where a group may go.
struct Site<'a> {
    mask: &'a Mask,
    tries: Vec<Try>,
    /// Points the arrangement may be centred on, best first.
    centers: Vec<Point>,
    largest: f64,
    /// The copies have to stand on different sides of this.
    around: Option<&'a BezPath>,
}

impl<'a> Board<'a> {
    fn new(geom: &'a Geom) -> Board<'a> {
        let trimmed = inset(&geom.path, geom.unit * 0.022);
        let field = if trimmed.elements().is_empty() { geom.path.clone() } else { trimmed };
        Board { geom, field, taken: vec![] }
    }

    fn lay(&mut self, items: &[Item], out: &mut Vec<Layer>) {
        // Everything with a fixed place comes first, because charges make room for it.
        let mut ordinaries: Vec<Option<Ordinary>> = items.iter().map(|i| i.ordinary().map(|o| self.adjusted(o, i, items))).collect();
        for i in items.iter().filter(|i| canton(i)) {
            let What::Shield(inset, arms) = &i.what else { continue };
            let outline = self.shield(inset, arms, i, items).1;
            self.taken.push((if i.place == Place::Spot("base") { outline } else { self.yielding(&outline) }, false));
        }
        for (o, i) in ordinaries.iter().zip(items).filter_map(|(o, i)| Some((o.as_ref()?, i))) {
            if i.place != Place::OverAll && !matches!(o.kind.as_str(), "fretty") {
                let outline = ordinaries::outline(o, self.geom);
                let corner = matches!(o.kind.as_str(), "canton" | "canton_sinister" | "quarter" | "gyron");
                self.taken.push((if corner { self.yielding(&outline) } else { outline }, CENTRAL.contains(&o.kind.as_str())));
            }
        }
        let reserved: Vec<Rect> = items
            .iter()
            .filter(|i| i.ordinary().is_none() && !canton(i))
            .filter_map(|i| match i.place {
                Place::Spot(s) => Some(self.reserve(s)),
                _ => None,
            })
            .collect();
        let central = self.taken.iter().any(|t| t.1);
        let mut loose: Vec<usize> = (0..items.len()).filter(|i| self.is_loose(&items[*i], central)).collect();
        let many = |i: &usize| items[*i].charges().is_some_and(|g| g.arrangement.count > 1);
        // One figure followed by groups: they go around it.
        if loose.first().is_some_and(|i| !many(i)) && loose[1..].iter().all(many) {
            loose.clear();
        }
        // Words round the edge leave less room for the rest.
        let ringed = items.iter().any(ringed);
        let mut pivot: Option<BezPath> = None;
        let mut band = String::new();
        for (n, i) in items.iter().enumerate() {
            let layer = match &i.what {
                What::Ordinary(_) => {
                    let o = ordinaries[n].take().expect("made above");
                    pivot = Some(ordinaries::outline(&o, self.geom));
                    band = o.kind.clone();
                    if let Some(f) = &i.cotises {
                        // The model has one colour for both, so the band is drawn over a cotised one.
                        out.push(Layer::new(LayerKind::Ordinary(Ordinary { fill: f.clone(), ..o.clone() })));
                        Layer::new(LayerKind::Ordinary(Ordinary { cotises: 0, ..o }))
                    } else {
                        Layer::new(LayerKind::Ordinary(o))
                    }
                }
                What::Text(t) => Layer::new(LayerKind::Text(self.placed_text(t, i.place, items.len() == 1))),
                What::Drawn(..) => continue,
                What::Charges(g) if g.arrangement.kind == "semy" => Layer::new(LayerKind::Charges(strewn(g))),
                What::Charges(g) if g.arrangement.kind == CROSSED => {
                    // The two mirror each other: the wards of keys and the blades of axes look outwards.
                    let mut one = self.crossed(g, i.place, &reserved);
                    let mut other = one.clone();
                    one.transform.flip_x = !one.transform.flip_x;
                    other.transform.rotate = -one.transform.rotate;
                    self.taken.push((outline_of(&one, self.geom), true));
                    out.push(Layer::new(LayerKind::Charges(one)));
                    Layer::new(LayerKind::Charges(other))
                }
                What::Charges(g) => {
                    let nth = loose.iter().position(|l| *l == n).filter(|_| loose.len() > 1).map(|p| (p, loose.len()));
                    let free = g.arrangement.kind.is_empty() && nth.is_none();
                    let mut g = self.group(g, i.place, pivot.as_ref(), &reserved, nth);
                    if ringed && i.place == Place::Between && g.arrangement.count == 2 {
                        // Between the beginnings and the ends of the words.
                        g.arrangement = Arrangement::of("in_fess", 2);
                        g.transform = Transform { x: 0.5, y: 0.5, size: 0.9, ..g.transform };
                        g.arrangement.item = 0.26;
                        out.push(Layer::new(LayerKind::Charges(g)));
                        continue;
                    }
                    if free && matches!(i.place, Place::Field | Place::Between) {
                        if let Some(mut sides) = self.flanks(&g, &band, pivot.as_ref(), &reserved) {
                            g = sides.pop().expect("one for each side");
                            out.extend(sides.into_iter().map(|g| Layer::new(LayerKind::Charges(g))));
                        }
                    }
                    // Leave room for what goes around it.
                    if items.get(n + 1).is_some_and(|x| x.place == Place::Between) && g.arrangement.count <= 1 {
                        g.transform.size = g.transform.size.min(match aspect(&g) {
                            _ if g.charge.starts_with("cross_") => 0.7,
                            a if a < 0.55 => 0.8,
                            _ => 0.46,
                        });
                    }
                    if ringed && i.place == Place::Field {
                        g.transform.size *= if g.arrangement.count <= 1 { 0.56 } else { 0.7 };
                        g.transform.y = 0.5;
                    }
                    let outline = outline_of(&g, self.geom);
                    // A lone figure in the middle is what a following "between" refers to.
                    if g.arrangement.count <= 1 && matches!(i.place, Place::Field) {
                        self.taken.push((outline.clone(), true));
                        pivot = Some(outline);
                        band.clear();
                    } else if matches!(i.place, Place::Spot(_)) || g.arrangement.kind == "in_orle" {
                        self.taken.push((outline, false));
                    }
                    if let Some(shields) = self.little_shields(&g, &i.on) {
                        out.extend(shields.into_iter().map(|s| Layer::new(LayerKind::Inset(s))));
                        continue;
                    }
                    Layer::new(LayerKind::Charges(g))
                }
                What::Shield(inset, arms) => {
                    let (inset, outline) = self.shield(inset, arms, i, items);
                    if i.place == Place::Field {
                        pivot = Some(outline.clone());
                        band.clear();
                    }
                    if !canton(i) {
                        self.taken.push((outline, false));
                    }
                    Layer::new(LayerKind::Inset(inset))
                }
            };
            out.push(layer);
            if !i.on.is_empty() {
                let under = out.last().expect("just pushed").kind.clone();
                let host = match &under {
                    LayerKind::Charges(g) => outline_of(g, self.geom),
                    _ => pivot.clone().unwrap_or_default(),
                };
                self.carry(&under, &host, &i.on, out);
            }
        }
    }

    /// A canton less its inner edge, which may cover a little of what is on the field.
    fn yielding(&self, canton: &BezPath) -> BezPath {
        let (b, r) = (canton.bounding_box(), self.geom.rect);
        let corner = Point::new(if b.center().x < r.center().x { b.x0 } else { b.x1 }, b.y0);
        let shrink = Affine::translate(corner.to_vec2()) * Affine::scale(0.7) * Affine::translate(-corner.to_vec2());
        shrink * canton.clone()
    }

    /// An ordinary with room made for what surrounds it.
    fn adjusted(&self, o: &Ordinary, i: &Item, all: &[Item]) -> Ordinary {
        let mut o = o.clone();
        let chief = all.iter().any(|x| x.is(&["chief", "chief_enarched", "chief_triangular"]));
        if chief && o.offset == (0.0, 0.0) && matches!(o.kind.as_str(), "fess" | "chevron" | "cross" | "saltire" | "bar" | "chevronel") {
            o.offset.1 = 0.1;
        }
        if o.kind == "sun_disc" && o.size == 1.0 && all.iter().any(ringed) {
            o.size = 0.8;
        }
        // Thin bands get a little wider when something has to fit on them.
        if !i.on.is_empty() && o.size == 1.0 && o.count <= 1 {
            o.size = match o.kind.as_str() {
                "chevron" | "saltire" | "cross" => 1.25,
                "bend" | "bend_sinister" => 1.15,
                "bordure" => 1.7,
                _ => 1.0,
            };
        }
        o
    }

    /// A group with nothing said about where it goes, while nothing through the middle settles it.
    fn is_loose(&self, i: &Item, central: bool) -> bool {
        i.place == Place::Field && !central && i.charges().is_some_and(|g| g.arrangement.kind != "semy")
    }

    /// The part of the field a named position stands for.
    fn zone(&self, spot: &str, wide: bool) -> Rect {
        let (r, c) = (self.geom.rect, self.geom.center);
        let (up, down) = if wide { (c.y - 0.02 * r.height(), c.y + 0.02 * r.height()) } else { (r.y0 + 0.31 * r.height(), r.y0 + 0.66 * r.height()) };
        let (left, right) = if spot.contains('_') { (c.x - 0.06 * r.width(), c.x + 0.06 * r.width()) } else { (r.x0 + 0.33 * r.width(), r.x1 - 0.33 * r.width()) };
        let mut z = r;
        if spot.starts_with("dexter") {
            z.x1 = left;
        } else if spot.starts_with("sinister") {
            z.x0 = right;
        }
        if spot.ends_with("chief") {
            z.y1 = if spot.contains('_') { up.max(r.y0 + 0.36 * r.height()) } else { up };
        } else if spot.ends_with("base") {
            z.y0 = if spot.contains('_') { down.min(r.y0 + 0.6 * r.height()) } else { down };
        }
        z
    }

    /// The part of a zone that the main figures keep clear of. A corner only gets what is left.
    fn reserve(&self, spot: &str) -> Rect {
        let (z, r) = (self.zone(spot, false), self.geom.rect);
        if !spot.contains('_') {
            return z;
        }
        let (w, h) = (r.width() * 0.3, r.height() * 0.26);
        let x = if spot.starts_with("dexter") { r.x0 } else { r.x1 - w };
        let y = if spot.ends_with("chief") { r.y0 } else { r.y1 - h };
        Rect::new(x, y, x + w, y + h)
    }

    fn free(&self, zone: Option<Rect>, avoid: &[Rect], through: bool) -> Mask {
        let blocked: Vec<&BezPath> = self.taken.iter().filter(|(_, central)| !(through && *central)).map(|t| &t.0).collect();
        Mask::new(self.geom.rect, zone, &[&self.field], &blocked, avoid)
    }

    fn group(&self, g: &ChargeGroup, place: Place, pivot: Option<&BezPath>, reserved: &[Rect], nth: Option<(usize, usize)>) -> ChargeGroup {
        let g = &self.gridded(g);
        let central = self.taken.iter().any(|t| t.1);
        let n = g.arrangement.count.max(1);
        let middle = self.geom.center;
        let mut around = None;
        // A ring only has to leave the middle of a side to something else.
        let ring = matches!(g.arrangement.kind.as_str(), "in_orle" | "circle");
        let (r, side) = (self.geom.rect, self.geom.rect.width() * 0.38);
        let narrow = |z: &Rect| if ring && z.width() > 2.0 * side { Rect::new(r.x0 + side, z.y0, r.x1 - side, z.y1) } else { *z };
        let reserved = &reserved.iter().map(narrow).collect::<Vec<_>>();
        let mask = match place {
            Place::Spot(s) => self.free(Some(self.zone(s, central)), &[], false),
            Place::OverAll => self.free(None, &[], true),
            Place::Between => {
                around = pivot;
                self.free(None, reserved, false)
            }
            Place::Field if central && n > 1 && nth.is_none() => {
                around = pivot;
                self.free(None, reserved, false)
            }
            // Several figures without a word about their places share the field from top to bottom.
            Place::Field => {
                let zone = nth.map(|(i, all)| {
                    let r = self.geom.rect;
                    let h = r.height() / all as f64;
                    Rect::new(r.x0, r.y0 + h * i as f64, r.x1, r.y0 + h * (i + 1) as f64)
                });
                self.free(zone, reserved, true)
            }
        };
        let aspect = aspect(g);
        let settled = matches!(place, Place::Spot(_)) || nth.is_some();
        let site = Site {
            tries: match around {
                _ if !g.arrangement.kind.is_empty() => {
                    let mut tries = said(&g.arrangement);
                    // An odd number round the edge leaves the top free if something else is to go there.
                    if tries.len() > 1 && n % 2 == 1 && reserved.iter().any(|r| r.y0 <= self.geom.rect.y0 && r.contains(Point::new(middle.x, r.center().y))) {
                        tries.remove(0);
                    }
                    tries
                }
                Some(_) => surrounding(n),
                None => usual(n, aspect, place),
            },
            centers: if settled || (n > 1 && self.lopsided(&mask)) { spread_around(mask.centroid, self.geom, 0.12) } else { down_the_middle(middle, self.geom) },
            largest: LARGEST,
            around,
            mask: &mask,
        };
        self.best(g, &site)
    }

    /// The model counts the columns of a grid, a blazon the charges.
    fn gridded(&self, g: &ChargeGroup) -> ChargeGroup {
        let mut g = g.clone();
        if g.arrangement.kind == "grid" {
            let wanted = g.arrangement.count.max(1) as usize;
            let made = |n: u32| arrange::places(&Arrangement::of("grid", n), &g.transform, self.geom, aspect(&g)).len();
            g.arrangement.count = (1..=24).min_by_key(|n| made(*n).abs_diff(wanted)).unwrap_or(1);
        }
        g
    }

    /// Whether the middle of the free space is off to one side, as in the lower quarters.
    fn lopsided(&self, m: &Mask) -> bool {
        (m.centroid.x - self.geom.center.x).abs() > 0.05 * self.geom.rect.width()
    }

    /// The lower of two charges laid across each other.
    fn crossed(&self, g: &ChargeGroup, place: Place, reserved: &[Rect]) -> ChargeGroup {
        let mut one = g.clone();
        one.arrangement = Arrangement::default();
        // Room for the pair is room for something as wide as it is high.
        let square = ChargeGroup { charge: "roundel".into(), params: ChargeParams::default(), ..one.clone() };
        let place = self.group(&square, place, None, reserved, None);
        one.transform = Transform { rotate: 45.0, size: (place.transform.size * 1.25).min(1.2), ..place.transform };
        one
    }

    /// A group for each side of a band, where that shows the charges clearly larger than `g`, one
    /// group around it.
    fn flanks(&self, g: &ChargeGroup, band: &str, pivot: Option<&BezPath>, reserved: &[Rect]) -> Option<Vec<ChargeGroup>> {
        let n = g.arrangement.count;
        if n < 2 {
            return None;
        }
        let size = |g: &ChargeGroup| arrange::places(&g.arrangement, &g.transform, self.geom, aspect(g)).first().map_or(0.0, |p| p.size);
        let free = self.free(None, reserved, false);
        let (masks, counts) = if band.is_empty() {
            // Above and below a single figure.
            let y = pivot?.bounding_box().center().y;
            if !(3..=8).contains(&n) {
                return None;
            }
            (vec![free.part(|p| p.y < y), free.part(|p| p.y > y)], vec![n.div_ceil(2), n / 2])
        } else if band == "pile" && n % 2 == 0 {
            // A pile need not reach the point of the shield, but its sides are still two.
            let x = self.geom.center.x;
            (vec![free.part(|p| p.x < x), free.part(|p| p.x > x)], vec![n / 2; 2])
        } else {
            let masks = free.pieces();
            let counts = split(band, n, masks.len())?;
            (masks, counts)
        };
        let mut groups: Vec<ChargeGroup> = masks
            .iter()
            .zip(counts)
            .filter(|(_, n)| *n > 0)
            .map(|(mask, n)| {
                let mut part = g.clone();
                part.arrangement = Arrangement { count: n, ..Default::default() };
                let (tries, centers) = (beside(band, n), spread_around(mask.centroid, self.geom, 0.07));
                self.best(&part, &Site { mask, tries, centers, largest: LARGEST, around: None })
            })
            .collect();
        // One size for all.
        let least = groups.iter().map(size).fold(f64::MAX, f64::min);
        for g in &mut groups {
            let k = least / size(g).max(1e-9);
            if g.arrangement.kind == "single" { g.transform.size *= k } else { g.arrangement.item *= k }
        }
        let around = arrange::places(&g.arrangement, &g.transform, self.geom, aspect(g));
        let fits = around.iter().all(|p| masks.iter().any(|m| m.clear(p.center)));
        // Two above and one below is what one expects around a figure.
        let classic = band.is_empty() && n == 3 && size(g) < least * 1.5 || (band, n) == ("chevron", 2);
        (!fits || classic || size(g) < least * 0.85).then(|| groups.into_iter().map(rounded).collect())
    }

    /// Tries the layouts in several sizes and places and keeps the one with the largest charges:
    /// first roughly, then around the most promising ones.
    fn best(&self, g: &ChargeGroup, site: &Site) -> ChargeGroup {
        const SIZES: [f64; 8] = [0.55, 0.8, 0.35, 0.22, 0.45, 0.68, 0.95, 1.1];
        const SPREADS: [f64; 5] = [1.0, 1.3, 1.6, 1.15, 0.85];
        let mut found: Vec<(f64, usize, usize, f64, ChargeGroup)> = vec![];
        let look = |t: usize, c: usize, size: f64, spread: f64, found: &mut Vec<_>| {
            if let Some((score, h)) = self.attempt(g, site, &site.tries[t], site.centers[c], size, spread) {
                found.push((score, t, c, size, h));
            }
        };
        let rank = |found: &mut Vec<(f64, usize, usize, f64, ChargeGroup)>| {
            found.sort_by(|a, b| b.0.total_cmp(&a.0));
            found.truncate(6);
        };
        for t in 0..site.tries.len() {
            for c in 0..site.centers.len().min(3) {
                for (size, spread) in [(0.55, 1.0), (0.8, 1.0), (0.35, 1.3)] {
                    look(t, c, size, spread, &mut found);
                }
            }
        }
        if found.is_empty() {
            // An awkward space: look everywhere.
            for t in 0..site.tries.len().min(6) {
                for c in 0..site.centers.len() {
                    SIZES.iter().take(5).for_each(|s| look(t, c, *s, 1.0, &mut found));
                }
            }
        }
        rank(&mut found);
        for (_, t, _, size, _) in found.clone().into_iter().take(2) {
            (0..site.centers.len()).for_each(|c| look(t, c, size, 1.0, &mut found));
        }
        rank(&mut found);
        if let Some((_, t, c, ..)) = found.first().cloned() {
            for size in SIZES {
                SPREADS.iter().for_each(|k| look(t, c, size, *k, &mut found));
            }
        }
        rank(&mut found);
        found.into_iter().next().map_or_else(|| self.squeezed(g, site), |f| rounded(f.4))
    }

    /// One way of laying out a group, with a score that is mostly the size of its charges.
    fn attempt(&self, g: &ChargeGroup, site: &Site, t: &Try, c: Point, size: f64, spread: f64) -> Option<(f64, ChargeGroup)> {
        let (r, unit) = (self.geom.rect, self.geom.unit);
        let single = t.kind == "single";
        let mut h = g.clone();
        h.arrangement = Arrangement {
            kind: t.kind.into(),
            count: g.arrangement.count.max(1),
            rows: t.rows.clone(),
            item: 1.0,
            spread: spread * t.tight,
            follow: t.follow,
            phase: t.phase,
        };
        h.transform.x = (c.x - r.x0) / r.width();
        h.transform.y = (c.y - r.y0) / r.height();
        h.transform.size = size;
        h.transform.rotate += t.turn;
        let aspect = aspect(g);
        let places = arrange::places(&h.arrangement, &h.transform, self.geom, aspect);
        let auto = places.first().map(|p| p.size).filter(|s| *s > 0.0)?;
        let s = site.mask.largest(&places, aspect, site.largest * unit);
        if s <= 0.0 || site.around.is_some_and(|o| !apart(o, &places)) {
            return None;
        }
        if single {
            h.transform.size = s / unit;
        } else {
            h.arrangement.item = (s / auto).clamp(0.05, 6.0);
        }
        // Nearer to the preferred centre wins between nearly equal sizes.
        let off = (c - site.centers[0]).hypot() / unit;
        Some((s / unit * t.favour * (1.0 - 0.35 * off) * (1.0 - 0.03 * (spread - 1.0).abs()), h))
    }

    /// Nothing fits: small, in the middle of what is free.
    fn squeezed(&self, g: &ChargeGroup, site: &Site) -> ChargeGroup {
        let mut h = g.clone();
        let n = g.arrangement.count.max(1);
        let t = site.tries.first();
        h.arrangement.kind = t.map_or(if n == 1 { "single" } else { "rows" }, |t| t.kind).into();
        h.arrangement.rows = t.map_or_else(Vec::new, |t| t.rows.clone());
        h.arrangement.phase = t.map_or(0.0, |t| t.phase);
        let r = self.geom.rect;
        h.transform.x = (site.mask.centroid.x - r.x0) / r.width();
        h.transform.y = (site.mask.centroid.y - r.y0) / r.height();
        h.transform.size = if n == 1 { 0.12 } else { 0.4 };
        rounded(h)
    }

    /// Charges on an ordinary or on another charge.
    fn carry(&self, under: &LayerKind, host: &BezPath, on: &[Item], out: &mut Vec<Layer>) {
        let kind = if let LayerKind::Ordinary(o) = under { o.kind.as_str() } else { "" };
        let body = boolean(host, &self.field, BoolOp::Intersect);
        // On a beast's shoulder there is less room than its box suggests.
        let largest = match under {
            LayerKind::Charges(g) => 0.4 * arrange::places(&g.arrangement, &g.transform, self.geom, aspect(g)).first().map_or(1.0, |p| p.size) / self.geom.unit,
            _ => LARGEST,
        };
        let mut taken: Vec<BezPath> = vec![];
        let round = matches!(kind, "" | "sun_disc");
        let upright = matches!(kind, "pale" | "pallet" | "canadian_pale" | "hoist_band" | "fly_band" | "pile" | "pile_reversed" | "endorse");
        let share = on.iter().filter(|i| i.place == Place::Field && i.charges().is_some()).count();
        let mut nth = 0;
        for i in on {
            if let (What::Ordinary(o), LayerKind::Ordinary(h)) = (&i.what, under) {
                out.push(Layer::new(LayerKind::Ordinary(Ordinary { size: h.size * NARROW, offset: h.offset, ..o.clone() })));
                continue;
            }
            let What::Charges(g) = &i.what else {
                if let What::Text(t) = &i.what {
                    out.push(Layer::new(LayerKind::Text(self.text_on(t, &body))));
                }
                continue;
            };
            if let (EACH, LayerKind::Charges(h)) = (g.arrangement.kind.as_str(), under) {
                out.push(Layer::new(LayerKind::Charges(on_each(g, h))));
                continue;
            }
            let b = body.bounding_box();
            let zone = (share > 1 && i.place == Place::Field).then(|| {
                let (k, n) = (nth as f64, share as f64);
                nth += 1;
                if upright {
                    Rect::new(b.x0, b.y0 + b.height() * k / n, b.x1, b.y0 + b.height() * (k + 1.0) / n)
                } else {
                    Rect::new(b.x0 + b.width() * k / n, b.y0, b.x0 + b.width() * (k + 1.0) / n, b.y1)
                }
            });
            let mask = Mask::new(self.geom.rect, zone, &[&body], &taken.iter().collect::<Vec<_>>(), &[]);
            let n = g.arrangement.count.max(1);
            let between = i.place == Place::Between && !taken.is_empty();
            let site = Site {
                tries: if g.arrangement.kind.is_empty() { along(kind, n, aspect(g)) } else { said(&g.arrangement) },
                centers: self.on_centers(kind, mask.centroid, zone.is_some()),
                largest,
                around: if between { taken.last() } else { None },
                mask: &mask,
            };
            let mut g = if between && round { ring(g, &body, self.geom) } else { self.best(g, &site) };
            // The first figure leaves room for those around it.
            if i.place == Place::Field && round && on.iter().any(|x| x.place == Place::Between) {
                g.transform.size *= 0.66;
            }
            // Leave a rim of the ordinary showing.
            if g.arrangement.kind == "single" { g.transform.size *= 0.92 } else { g.arrangement.item *= 0.92 }
            taken.push(outline_of(&g, self.geom));
            out.push(Layer::new(LayerKind::Charges(rounded(g))));
        }
    }

    fn on_centers(&self, kind: &str, centroid: Point, part: bool) -> Vec<Point> {
        if part {
            return spread_around(centroid, self.geom, 0.05);
        }
        match kind {
            // Figures that are symmetrical about the point where their arms meet.
            "cross" | "saltire" | "nordic_cross" | "bend" | "bend_sinister" | "chevron" | "bordure" | "pall" | "pall_reversed" => {
                let x = if kind == "nordic_cross" { centroid.x } else { self.geom.center.x };
                let mut v = down_the_middle(Point::new(x, self.geom.center.y), self.geom);
                v.push(centroid);
                v
            }
            _ => spread_around(centroid, self.geom, 0.05),
        }
    }

    fn text_on(&self, t: &TextItem, body: &BezPath) -> TextItem {
        let b = body.bounding_box();
        self.text_at(t, b.center(), b.width().min(b.height() * 6.0))
    }

    /// Lettering goes to the place named for it or below everything else, and round the edge if it
    /// follows a circle.
    fn placed_text(&self, t: &TextItem, place: Place, alone: bool) -> TextItem {
        let (r, c) = (self.geom.rect, self.geom.center);
        if t.path.starts_with("circle") {
            let mut t = self.text_at(t, r.center(), f64::MAX);
            t.bend = 0.4;
            // The letters of a circle need a third of it at most.
            let wide = self.width(&TextItem { path: "straight".into(), ..t.clone() }) / self.geom.unit;
            let room = if t.path == "circle_full" { 2.3 } else { 1.1 };
            t.transform.size = (t.transform.size * (room / wide.max(1e-6)).min(1.0)).min(0.075);
            return t;
        }
        let c = match place {
            Place::Spot(s) => self.zone(s, false).center(),
            _ if alone => c,
            _ => Point::new(c.x, r.y0 + 0.86 * r.height()),
        };
        let (left, right) = self.geom.span_at_y(c.y).unwrap_or((r.x0, r.x1));
        self.text_at(t, c, 0.84 * 2.0 * (c.x - left).min(right - c.x))
    }

    fn text_at(&self, t: &TextItem, c: Point, most: f64) -> TextItem {
        let mut t = t.clone();
        t.transform.x = (c.x - self.geom.rect.x0) / self.geom.rect.width();
        t.transform.y = (c.y - self.geom.rect.y0) / self.geom.rect.height();
        t.transform.size *= (most / self.width(&t).max(1e-6)).min(1.0);
        t
    }

    fn width(&self, t: &TextItem) -> f64 {
        text::layout(&Document::default(), t, self.geom).path.bounding_box().width()
    }

    /// A small coat: in the middle, or filling a canton.
    fn shield(&self, inset: &Inset, arms: &Arms, i: &Item, all: &[Item]) -> (Inset, BezPath) {
        let mut inset = inset.clone();
        let base = crate::shapes::geom(&inset.shape);
        let r = self.geom.rect;
        if canton(i) {
            // A shape of the size of the canton ordinary, bled over the edge of the field.
            let kind = match i.place {
                Place::Spot("sinister_chief") => "canton_sinister",
                Place::Spot("base") => "base",
                _ => "canton",
            };
            let o = Ordinary { kind: kind.into(), ..Default::default() };
            let b = ordinaries::outline(&o, self.geom).bounding_box().intersect(r);
            inset.shape.ratio = b.width() / b.height().max(1e-9);
            inset.transform.size = b.width().max(b.height()) / self.geom.unit;
            inset.transform.x = (b.center().x - r.x0) / r.width();
            inset.transform.y = (b.center().y - r.y0) / r.height();
        } else {
            // On its own it is the main figure; over a divided field it stays small.
            let alone = all.len() == 1 && i.place == Place::Field;
            let aspect = base.rect.width() / base.rect.height().max(1e-9);
            inset.transform.size = if alone { 0.44 } else { 0.38 };
            let c = match i.place {
                Place::Spot(s) => {
                    let zone = self.zone(s, false);
                    let mask = self.free(Some(zone), &[], false);
                    let c = mask.centroid;
                    let p = Spotted { center: c, size: 1.0, stretch: 1.0, rotate: 0.0, flip_x: false, flip_y: false };
                    inset.transform.size = (mask.largest(&[p], aspect, 0.4 * self.geom.unit) / self.geom.unit).max(0.1);
                    c
                }
                _ => self.geom.center,
            };
            inset.transform.x = (c.x - r.x0) / r.width();
            inset.transform.y = (c.y - r.y0) / r.height();
        }
        let t = &inset.transform;
        let size = t.size * self.geom.unit;
        let p = Spotted { center: self.geom.at(t.x, t.y), size, stretch: 1.0, rotate: 0.0, flip_x: false, flip_y: false };
        let quad = quad_of(&p, base.rect.width() / base.rect.height().max(1e-9));
        let inner = crate::shapes::geom(&inset.shape);
        inset.coat = Box::new(coat(arms, &inner));
        (inset, polygon(&quad))
    }
}

impl Board<'_> {
    /// Small shields that carry several charges each: a coat of its own for every one of them.
    fn little_shields(&self, g: &ChargeGroup, on: &[Item]) -> Option<Vec<Inset>> {
        let [i] = on else { return None };
        if g.charge != "escutcheon" || !i.charges().is_some_and(|x| x.arrangement.kind == EACH && x.arrangement.count > 1) {
            return None;
        }
        let mut i = i.clone();
        if let What::Charges(x) = &mut i.what {
            x.arrangement.kind = if x.arrangement.count == 5 { "in_saltire".into() } else { String::new() };
        }
        let arms = Arms { fill: g.fill.clone(), items: vec![i], ..Default::default() };
        let inner = coat(&arms, &crate::shapes::geom(&Shape::default()));
        let r = self.geom.rect;
        let one = |p: Spotted| Inset {
            transform: Transform { x: (p.center.x - r.x0) / r.width(), y: (p.center.y - r.y0) / r.height(), size: p.size / self.geom.unit, ..Default::default() },
            coat: Box::new(inner.clone()),
            ..Default::default()
        };
        Some(arrange::places(&g.arrangement, &g.transform, self.geom, aspect(g)).into_iter().map(one).collect())
    }
}

/// Charges in a circle just inside the edge of a disc.
fn ring(g: &ChargeGroup, disc: &BezPath, geom: &Geom) -> ChargeGroup {
    let (b, r) = (disc.bounding_box(), geom.rect);
    let mut g = g.clone();
    g.arrangement = Arrangement::of("circle", g.arrangement.count);
    let c = b.center();
    g.transform = Transform { x: (c.x - r.x0) / r.width(), y: (c.y - r.y0) / r.height(), size: 0.94 * b.width().min(b.height()) / geom.unit, ..g.transform };
    g
}

/// A charge on every copy of a group.
fn on_each(g: &ChargeGroup, host: &ChargeGroup) -> ChargeGroup {
    let mut g = g.clone();
    let k = 0.5 * (aspect(host).min(1.0 / aspect(host)) / aspect(&g).min(1.0 / aspect(&g))).clamp(0.6, 1.5);
    g.arrangement = host.arrangement.clone();
    g.transform = Transform { stretch: 1.0, rotate: 0.0, flip_x: false, flip_y: false, ..host.transform };
    if host.arrangement.count <= 1 { g.transform.size *= k } else { g.arrangement.item *= k }
    rounded(g)
}

/// How many of `n` charges go to each side of a band, from the top down.
fn split(kind: &str, n: u32, sides: usize) -> Option<Vec<u32>> {
    let halves = |top: u32| Some(vec![top, n - top]);
    match (kind, sides) {
        ("chevron" | "chevronel" | "chevron_couped", 2) if n > 3 => halves((n * 3).div_ceil(5)),
        ("chevron", 2) if n == 2 => halves(2),
        ("chevron_inverted", 2) if n > 3 => halves(n * 2 / 5),
        ("fess" | "bar" | "barrulet" | "bars_gemel" | "bend" | "bend_sinister" | "bendlet" | "bendlet_sinister" | "pale" | "pallet" | "wave_band", 2) if n > 1 => halves(n.div_ceil(2)),
        ("cross" | "saltire" | "fillet_cross" | "fillet_saltire", 4) if n > 4 && n % 4 == 0 => Some(vec![n / 4; 4]),
        _ => None,
    }
}

/// Layouts for the space on one side of a band.
fn beside(kind: &str, n: u32) -> Vec<Try> {
    if n == 1 {
        return vec![Try::of("single")];
    }
    let line = |k: &'static str| Try::of(k).weak(if (k == "in_bend") == kind.starts_with("bend") && k != "in_pale" { 1.1 } else { 0.95 });
    let mut v: Vec<Try> = ["in_fess", "in_pale", "in_bend", "in_bend_sinister"].into_iter().map(line).collect();
    let mut rows = vec![usual_rows(n)];
    rows.push(usual_rows(n).into_iter().rev().collect());
    match n {
        4 => rows.extend([vec![3, 1], vec![1, 3], vec![1, 2, 1]]),
        6 => rows.extend([vec![4, 2], vec![3, 3], vec![2, 4]]),
        n if n > 4 => rows.push(vec![n.div_ceil(2), n / 2]),
        _ => {}
    }
    v.extend(rows.into_iter().map(Try::rows));
    v
}

/// A small coat that fills a corner of the field.
/// Words round the edge.
fn ringed(i: &Item) -> bool {
    matches!(&i.what, What::Text(t) if t.path.starts_with("circle"))
}

/// A field of its own in the place of a canton or a base.
fn canton(i: &Item) -> bool {
    matches!(&i.what, What::Shield(s, _) if crate::shapes::resizable(&s.shape.kind)) && matches!(i.place, Place::Spot("dexter_chief" | "sinister_chief" | "base"))
}

/// Layouts that put copies on every side of something.
fn surrounding(n: u32) -> Vec<Try> {
    let half = n.div_ceil(2);
    let mut v = match n {
        2 => vec![Try::of("in_fess"), Try::of("in_pale"), Try::of("in_bend_sinister").weak(0.9), Try::of("in_bend").weak(0.9)],
        3 => vec![Try::rows(vec![2, 1]).weak(1.25), Try::rows(vec![1, 2])],
        4 => vec![Try::of("corners").weak(1.1), Try::rows(vec![2, 2]), Try::rows(vec![3, 1]), Try::of("in_cross").weak(1.05)],
        _ => vec![Try::rows(vec![half, n - half]), Try::rows(usual_rows(n))],
    };
    if n == 6 {
        v.push(Try::rows(vec![2, 2, 2]));
        v.push(Try::rows(vec![3, 2, 1]));
    }
    if n >= 3 {
        let step = 360.0 / n as f64;
        v.extend([0.0, 0.25, 0.5, 0.75].map(|k| Try::of("in_orle").phase(step * k).weak(0.8)));
    }
    v
}

/// Layouts that follow the shape of what carries the charges.
fn along(kind: &str, n: u32, aspect: f64) -> Vec<Try> {
    let line = |kind| vec![Try::of(kind)];
    // Things that lie, like walking beasts, go along a bend; the rest stand across it.
    let lying = |deg| vec![Try::of(if n == 1 { "single" } else { "in_fess" }).turn(deg)];
    match kind {
        "bend" | "bendlet" | "ribbon" if aspect > 1.25 => lying(45.0),
        "bend_sinister" | "bendlet_sinister" if aspect > 1.25 => lying(-45.0),
        "bend" | "bendlet" | "ribbon" => vec![Try::of("in_bend").follow()],
        "bend_sinister" | "bendlet_sinister" => vec![Try::of("in_bend_sinister").follow()],
        "bordure" | "orle" => {
            let step = 360.0 / n.max(1) as f64;
            [0.0, 0.5].map(|k| Try::of("in_orle").phase(step * k).tight(0.3)).into()
        }
        _ if n == 1 => line("single"),
        "chief" | "fess" | "base" | "bar" | "fess_couped" | "chief_enarched" | "base_arched" | "wave_band" => line("in_fess"),
        "pale" | "pallet" | "endorse" | "hoist_band" | "fly_band" | "pale_couped" => line("in_pale"),
        "chevron" | "chevronel" | "chevron_couped" | "chevron_throughout" => line("in_chevron"),
        "chevron_inverted" => line("in_chevron_inverted"),
        "cross" | "cross_couped" | "nordic_cross" | "st_george_cross" | "cross_formy" => line("in_cross"),
        "saltire" | "saltire_couped" => line("in_saltire"),
        "pall" => line("in_pall"),
        "pile" => vec![Try::rows(usual_rows(n)), Try::of("in_pale")],
        "canton" | "canton_sinister" | "quarter" if n > 10 => line("star_field"),
        _ if n == 2 && aspect > 1.3 => line("in_pale"),
        _ if n == 2 => line("in_fess"),
        _ if n > 16 => line("star_field"),
        _ => vec![Try::rows(usual_rows(n)), Try::of("in_pale").weak(0.7), Try::of("in_fess").weak(0.7)],
    }
}

/// Layouts that suit a number of charges when the blazon leaves it open.
fn usual(n: u32, aspect: f64, place: Place) -> Vec<Try> {
    if n > 1 && n <= 6 && matches!(place, Place::Spot("chief" | "base")) {
        return vec![Try::of("in_fess")];
    }
    match n {
        1 => vec![Try::of("single")],
        2 if aspect > 1.3 => vec![Try::of("in_pale")],
        2 => vec![Try::of("in_fess")],
        _ if n > 16 => vec![Try::of("star_field")],
        _ => vec![Try::rows(usual_rows(n))],
    }
}

/// The layout the blazon asked for.
fn said(a: &Arrangement) -> Vec<Try> {
    let kind = arrange::ALL.iter().find(|i| i.id == a.kind).map_or("rows", |i| i.id);
    let one = |phase| Try { rows: a.rows.clone(), follow: a.follow, phase, ..Try::of(kind) };
    // A ring may be turned to make way for something else.
    let step = 360.0 / a.count.max(1) as f64;
    if matches!(kind, "in_orle" | "circle") { vec![one(a.phase), one(a.phase + step / 2.0)] } else { vec![one(a.phase)] }
}

/// Layouts one would choose without being told, for something in `place`, or on or around `host`.
pub fn expected(host: Option<&str>, place: Place, n: u32, aspect: f64) -> Vec<Try> {
    match (host, place) {
        (Some(kind), Place::Field) => along(kind, n, aspect),
        (_, Place::Between) => surrounding(n),
        (_, place) => usual(n, aspect, place),
    }
}

fn aspect(g: &ChargeGroup) -> f64 {
    charges::aspect(&Document::default(), &g.charge, &g.params) * g.transform.stretch.clamp(0.1, 10.0)
}

fn outline_of(g: &ChargeGroup, geom: &Geom) -> BezPath {
    let a = aspect(g);
    let mut out = BezPath::new();
    for p in arrange::places(&g.arrangement, &g.transform, geom, a) {
        // Neighbours may come a little into the box, whose corners are mostly empty.
        out.extend(silhouette(&g.charge, &Spotted { size: p.size * 0.96, ..p }, a).iter());
    }
    out
}

/// Rough outline of a charge: its box, or for a cross the two beams.
pub fn silhouette(id: &str, p: &Spotted, aspect: f64) -> BezPath {
    let q = quad_of(p, aspect);
    if !id.starts_with("cross_") {
        return polygon(&q);
    }
    let beam = |[a, b, c, d]: [Point; 4]| {
        let (k, l) = (0.34, 0.66);
        polygon(&[a.lerp(b, k), a.lerp(b, l), d.lerp(c, l), d.lerp(c, k)])
    };
    let mut out = beam(q);
    out.extend(beam([q[1], q[2], q[3], q[0]]).iter());
    out
}

fn strewn(g: &ChargeGroup) -> ChargeGroup {
    let mut g = g.clone();
    g.arrangement = Arrangement { kind: "semy".into(), count: 5, ..Default::default() };
    g
}

/// Whether some copies are on one side of the outline and some on another.
fn apart(outline: &BezPath, places: &[Spotted]) -> bool {
    let first = places[0].center;
    places.iter().skip(1).any(|p| (1..20).any(|k| outline.winding(first.lerp(p.center, k as f64 / 20.0)) != 0))
}

fn down_the_middle(c: Point, geom: &Geom) -> Vec<Point> {
    let h = geom.rect.height();
    [0.0, -0.04, 0.04, -0.08, 0.08, 0.12, -0.12, 0.16, 0.2].iter().map(|k| c + Vec2::new(0.0, k * h)).collect()
}

fn spread_around(c: Point, geom: &Geom, reach: f64) -> Vec<Point> {
    let (w, h) = (geom.rect.width() * reach, geom.rect.height() * reach);
    let mut v = vec![c];
    v.extend(corners(Rect::from_center_size(c, (w, h))));
    v.extend([(0.0, -h), (0.0, h), (0.0, -h / 2.0), (0.0, h / 2.0), (-w, 0.0), (w, 0.0)].map(|o| c + Vec2::from(o)));
    v
}

/// Numbers people can read in the inspector.
fn rounded(mut g: ChargeGroup) -> ChargeGroup {
    let r = |v: f64| (v * 1000.0).round() / 1000.0;
    let t = &mut g.transform;
    (t.x, t.y, t.size) = (r(t.x), r(t.y), r(t.size));
    g.arrangement.item = r(g.arrangement.item);
    g
}
