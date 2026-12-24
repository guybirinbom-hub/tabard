//! Laying out copies of a charge.
//!
//! An arrangement first produces slots: spots on the field with the room each copy may take. The
//! copies then share one size, as large as every slot, their neighbours and the field allow.

use crate::geom::{flatten, inset, Geom, Inside};
use crate::model::{Arrangement, Transform};
use crate::render::{quad_of, Place};
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Rect, Vec2};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::f64::consts::TAU;
use std::rc::Rc;

/// More copies than this are never drawn, whatever a document says.
const MAX: u32 = 400;
/// The size, a share of the field's unit, at which an arrangement fills the field.
const FULL: f64 = 0.7;

pub const ALL: &[Info] = &[
    Info::new("single", "Single", "Basic"),
    Info::new("in_pale", "In pale", "In line"),
    Info::new("in_fess", "In fess", "In line"),
    Info::new("in_bend", "In bend", "In line"),
    Info::new("in_bend_sinister", "In bend sinister", "In line"),
    Info::new("in_chief", "In chief", "In line"),
    Info::new("in_base", "In base", "In line"),
    Info::new("column_pairs", "Two columns", "In line"),
    Info::new("rows", "Rows, two and one", "Heraldic"),
    Info::new("in_chevron", "In chevron", "Heraldic"),
    Info::new("in_chevron_inverted", "In chevron inverted", "Heraldic"),
    Info::new("in_cross", "In cross", "Heraldic"),
    Info::new("in_saltire", "In saltire", "Heraldic"),
    Info::new("in_pall", "In pall", "Heraldic"),
    Info::new("in_pile", "In pile", "Heraldic"),
    Info::new("in_orle", "In orle", "Heraldic"),
    Info::new("semy", "Semy", "Heraldic"),
    Info::new("respectant", "Facing each other", "Pairs"),
    Info::new("addorsed", "Back to back", "Pairs"),
    Info::new("flanking", "Flanking", "Pairs"),
    Info::new("corners", "In the corners", "Pairs"),
    Info::new("circle", "Circle", "Flags"),
    Info::new("star_field", "Star field", "Flags"),
    Info::new("arc", "Arc", "Flags"),
    Info::new("triangle", "Triangle", "Flags"),
    Info::new("grid", "Grid", "Flags"),
    Info::new("scatter", "Scattered", "Free"),
    Info::new("spiral", "Spiral", "Free"),
    Info::new("sunburst", "Sunburst", "Free"),
];

/// One copy before it is sized.
struct Slot {
    /// Relative to the centre of the arrangement, in user units.
    at: Vec2,
    /// Extra turn of this copy in degrees.
    turn: f64,
    mirror: bool,
    /// Size relative to the other copies.
    scale: f64,
}

impl Slot {
    fn new(x: f64, y: f64) -> Slot {
        Slot { at: Vec2::new(x, y), turn: 0.0, mirror: false, scale: 1.0 }
    }

    fn turned(mut self, deg: f64) -> Slot {
        self.turn = deg;
        self
    }

    fn mirrored(mut self, yes: bool) -> Slot {
        self.mirror = yes;
        self
    }
}

/// How the copies relate to the field.
#[derive(PartialEq)]
enum Fit {
    /// Every copy stays inside the outline, and the layout may tighten to make them larger.
    Snug,
    /// Every copy stays inside the outline.
    Inside,
    /// Copies are cut off by the edge.
    Cut,
}

/// Everything a layout may look at. Lengths are in user units.
struct Area<'a> {
    geom: &'a Geom,
    inside: Inside,
    center: Point,
    /// Size of the arrangement.
    side: f64,
    /// Half width and height available around the centre when the arrangement fills the field.
    half: Vec2,
    n: u32,
    /// Width / height of a copy, stretching included.
    aspect: f64,
    /// Half width and height of a copy of size one.
    copy: Vec2,
    spread: f64,
    follow: bool,
}

impl Area<'_> {
    /// 1.0 = fills the field.
    fn scale(&self) -> f64 {
        self.side / self.geom.unit / FULL
    }

    /// Distance from a point to the outline in a direction.
    fn free(&self, from: Point, dir: Vec2) -> f64 {
        let step = (self.geom.rect.width() + self.geom.rect.height()) / 200.0;
        (1..200).take_while(|i| self.inside.contains(from + dir * (*i as f64 * step))).count() as f64 * step
    }

    /// Room in some directions around the centre of the arrangement; see [`room`].
    fn arm(&self, dir: Vec2) -> f64 {
        let own = self.free(self.geom.center, dir) * self.scale();
        own.min(self.free(self.center, dir)).max(self.side * 0.1)
    }
}

/// Places for each copy, back to front. `aspect` is the charge's width / height.
pub fn places(arr: &Arrangement, t: &Transform, geom: &Geom, aspect: f64) -> Vec<Place> {
    let t = &sane(t);
    let aspect = tidy(aspect, 1.0, 0.05, 20.0);
    // What belongs to the field turns and flips about the middle of that, wherever it stood before.
    let center = if moves(&arr.kind) { geom.at(t.x, t.y) } else { geom.at(0.5, 0.5) };
    let one = Place {
        center,
        size: t.size * geom.unit,
        stretch: t.stretch,
        rotate: t.rotate,
        flip_x: t.flip_x,
        flip_y: t.flip_y,
    };
    if arr.kind == "single" || !ALL.iter().any(|i| i.id == arr.kind) {
        return vec![one];
    }
    let area = Area {
        geom,
        inside: Inside::of(&geom.path),
        center,
        side: one.size,
        half: room(geom, center, t.size),
        n: arr.count.clamp(1, MAX),
        aspect: (aspect * t.stretch).clamp(0.02, 50.0),
        copy: Vec2::new(0.5 * aspect.min(1.0) * t.stretch, 0.5 / aspect.max(1.0)),
        spread: tidy(arr.spread, 1.0, 0.05, 5.0),
        follow: arr.follow,
    };
    let (mut slots, fit) = slots(arr, &area);
    slots.truncate(MAX as usize);
    let size = match fit {
        Fit::Cut => free_size(&slots, &area) * 0.62,
        Fit::Inside => {
            draw_in(&mut slots, &area);
            edge_size(&slots, 1.0, free_size(&slots, &area) * 0.94, &area)
        }
        Fit::Snug => snug(&mut slots, &area),
    };
    let size = size * tidy(arr.item, 1.0, 0.02, 10.0);
    // The arrangement turns as a whole; flags like Bosnia's rely on it.
    let whole = Affine::rotate(t.rotate.to_radians());
    let flip = |v: Vec2| Vec2::new(if t.flip_x { -v.x } else { v.x }, if t.flip_y { -v.y } else { v.y });
    let inside = |p: Point| fit != Fit::Cut || touches(geom, p, size);
    slots
        .iter()
        .map(|s| {
            let at = whole * flip(s.at).to_point();
            Place {
                center: center + at.to_vec2(),
                size: (size * s.scale).max(1e-3),
                stretch: t.stretch,
                rotate: t.rotate + if t.flip_x != t.flip_y { -s.turn } else { s.turn },
                flip_x: t.flip_x != s.mirror,
                flip_y: t.flip_y,
            }
        })
        .filter(|p| inside(p.center))
        .collect()
}

fn tidy(v: f64, or: f64, lo: f64, hi: f64) -> f64 {
    if v.is_finite() { v.clamp(lo, hi) } else { or }
}

fn sane(t: &Transform) -> Transform {
    Transform {
        x: tidy(t.x, 0.5, -10.0, 10.0),
        y: tidy(t.y, 0.5, -10.0, 10.0),
        size: tidy(t.size, 0.8, 1e-3, 20.0),
        stretch: tidy(t.stretch, 1.0, 0.05, 20.0),
        rotate: tidy(t.rotate, 0.0, -1e6, 1e6) % 360.0,
        flip_x: t.flip_x,
        flip_y: t.flip_y,
    }
}

/// Room around the centre of an arrangement: a share of what the middle of the field offers, less
/// where the edge is near. So a small group keeps its form until it is dragged against the edge.
fn room(geom: &Geom, c: Point, size: f64) -> Vec2 {
    let (full, here) = (reach(geom, geom.center) * (size / FULL), reach(geom, c));
    Vec2::new(full.x.min(here.x), full.y.min(here.y))
}

/// Distances from a point to the outline, to the sides and up and down: the smaller of each pair.
fn reach(geom: &Geom, c: Point) -> Vec2 {
    let r = geom.rect;
    let pair = |span: Option<(f64, f64)>, v: f64, full: f64| {
        let d = span.map_or(-full, |(a, b)| (v - a).min(b - v));
        // Going over the edge, it opens up again rather than closing: without a leap.
        if d < full * 0.1 { full * 0.1 + (full * 0.1 - d).min(full * 0.2) } else { d }
    };
    Vec2::new(pair(geom.span_at_y(c.y), c.x, r.width()), pair(geom.span_at_x(c.x), c.y, r.height()))
}

fn touches(geom: &Geom, p: Point, size: f64) -> bool {
    geom.contains(p) || (0..12).any(|i| geom.contains(p + Vec2::from_angle(TAU * i as f64 / 12.0) * size * 0.5))
}

fn slots(arr: &Arrangement, a: &Area) -> (Vec<Slot>, Fit) {
    let v = match arr.kind.as_str() {
        "in_pale" => line(a, Vec2::new(0.0, 1.0)),
        "in_fess" => line(a, Vec2::new(1.0, 0.0)),
        "in_bend" => line(a, a.half),
        "in_bend_sinister" => line(a, Vec2::new(-a.half.x, a.half.y)),
        "in_chief" => return (band(a, 0.19), Fit::Inside),
        "in_base" => return (band(a, 0.76), Fit::Inside),
        "column_pairs" => columns(a),
        "in_chevron" => chevron(a, 1.0),
        "in_chevron_inverted" => chevron(a, -1.0),
        "in_cross" => arms(a, &[0.0, 90.0, 180.0, 270.0], true),
        "in_saltire" => arms(a, &saltire_angles(a), true),
        "in_pall" => arms(a, &[180.0, -corner_angle(a), corner_angle(a)], false),
        "in_pile" => rows(a, &descending(a.n)),
        "rows" => rows(a, &row_counts(arr, a)),
        "in_orle" => return (orle(arr, a), Fit::Inside),
        "semy" => return (semy(a), Fit::Cut),
        "respectant" => pair(a, true),
        "addorsed" => pair(a, false),
        "flanking" => flanking(a),
        "corners" => return (corners(a), Fit::Inside),
        "circle" => circle(arr, a),
        "star_field" => star_field(a),
        "arc" => arc(arr, a),
        "triangle" => triangle(a),
        "grid" => grid(a),
        "scatter" => return (scatter(a), Fit::Inside),
        "spiral" => spiral(a),
        _ => sunburst(arr, a),
    };
    (v, Fit::Snug)
}

/// Tightens a layout until all copies have their centre well inside the outline.
fn draw_in(slots: &mut [Slot], a: &Area) {
    if !a.inside.contains(a.center) {
        return;
    }
    let inside = |k: f64| slots.iter().all(|s| a.inside.contains(a.center + s.at * k * 1.1));
    let k = (0..18).map(|i| 1.0 - 0.05 * i as f64).find(|k| inside(*k)).unwrap_or(0.1);
    // Exactly up to there, or a group that is resized would go in steps.
    let k = if k < 1.0 { largest(k, k + 0.05, inside) } else { k };
    slots.iter_mut().for_each(|s| s.at *= k);
}

/// The largest number for which something holds, knowing that it does for `lo` and not for `hi`.
fn largest(mut lo: f64, mut hi: f64, holds: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..12 {
        let mid = (lo + hi) / 2.0;
        if holds(mid) { lo = mid } else { hi = mid }
    }
    lo
}

/// Arrangements that belong to the field: their own size makes no difference, only that of the copies.
pub fn fills_field(kind: &str) -> bool {
    matches!(kind, "semy" | "scatter" | "in_orle" | "corners")
}

/// Whether a layout goes where its transform says. The others take their places from the field.
pub fn moves(kind: &str) -> bool {
    !fills_field(kind) && !matches!(kind, "in_chief" | "in_base")
}

/// The size beyond which a group grows no further, as the edge of the field holds it back.
pub fn most_size(kind: &str) -> f64 {
    match kind {
        "single" | "circle" | "arc" | "sunburst" | "spiral" | "triangle" | "star_field" | "grid" => f64::INFINITY,
        _ => FULL * 1.1,
    }
}

/// `n` numbers centred on zero, one apart.
fn centred(n: u32) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| i as f64 - (n as f64 - 1.0) / 2.0)
}

/// Evenly along a line through the centre, spaced as if the copies were packed end to end.
fn line(a: &Area, dir: Vec2) -> Vec<Slot> {
    let dir = dir.normalize();
    // Room along the line until it leaves the outline, on the shorter side.
    let (ahead, behind) = (a.arm(dir), a.arm(-dir));
    let room = (ahead + behind).min(ahead.min(behind) * 2.4) * a.spread;
    // Use the longer side too, without quite leaving the centre.
    let shift = (ahead - behind).clamp(-0.4 * behind, 0.4 * ahead) * 0.4;
    // Bendwise charges have their tops towards the chief end of the bend.
    let oblique = dir.x != 0.0 && dir.y != 0.0;
    let turn = if a.follow && oblique { (-dir.x).atan2(dir.y).to_degrees() } else { 0.0 };
    // Ends of an oblique line are where the outline closes in, so keep further from them.
    let share = if dir.x == 0.0 || dir.y == 0.0 { a.n as f64 } else { a.n as f64 + 0.25 };
    // Wide charges in a pale, and tall ones in a fess, need less than the whole pitch.
    let long = if a.aspect >= 1.0 { (1.0, 1.0 / a.aspect) } else { (a.aspect, 1.0) };
    let depth = if dir.x == 0.0 { long.1 } else if dir.y == 0.0 { long.0 } else { 1.0 };
    let across = if dir.x == 0.0 { a.half.x } else { a.half.y } * 2.0 * 0.8;
    let snug = across * depth / if dir.x == 0.0 { long.0 } else { long.1 } * 1.18;
    let pitch = if dir.x == 0.0 || dir.y == 0.0 { (room / share).min(snug * a.spread) } else { room / share };
    centred(a.n).map(|i| { let v = dir * (i * pitch + shift); Slot::new(v.x, v.y).turned(turn) }).collect()
}

/// A row high or low on the field, as wide as the field is there.
fn band(a: &Area, fy: f64) -> Vec<Slot> {
    let r = a.geom.rect;
    let wide = |y: &f64| a.geom.span_at_y(*y).is_some_and(|(x0, x1)| x1 - x0 > r.width() * 0.55);
    // Lozenges and pennons narrow towards the edge: keep to where there is room.
    let y = (0..12).map(|i| r.y0 + r.height() * (fy + (0.5 - fy) * i as f64 / 12.0)).find(wide).unwrap_or(r.center().y);
    let (x0, x1) = a.geom.span_at_y(y).unwrap_or((a.geom.rect.x0, a.geom.rect.x1));
    let pitch = (x1 - x0) * 0.94 / a.n as f64 * a.spread * a.scale().min(1.1);
    centred(a.n).map(|i| Slot::new((x0 + x1) / 2.0 - a.center.x + i * pitch, y - a.center.y)).collect()
}

fn columns(a: &Area) -> Vec<Slot> {
    let mut v = sides(a, 0.56, true);
    v.iter_mut().for_each(|s| s.mirror = false);
    v.truncate(a.n as usize);
    v
}

/// Along the two limbs of a chevron, one copy at the point when the number is odd.
fn chevron(a: &Area, up: f64) -> Vec<Slot> {
    let half = Vec2::new(a.half.x * 0.72, (a.half.x * 0.72).min(a.half.y * 0.62)) * a.spread;
    let slope = (half.y / half.x).atan().to_degrees();
    let odd = a.n % 2 == 1;
    let side = a.n / 2;
    centred(a.n)
        .map(|i| {
            let k = if odd { i / side.max(1) as f64 } else { i.signum() * (i.abs() + 0.25) / (side as f64 - 0.25) };
            let turn = if a.follow { slope * k.signum() * up * f64::from(k != 0.0) } else { 0.0 };
            Slot::new(k * half.x, up * half.y * (k.abs() - 0.5) - up * half.y * 0.1).turned(turn)
        })
        .collect()
}

fn corner_angle(a: &Area) -> f64 {
    a.half.x.atan2(a.half.y).to_degrees().clamp(35.0, 60.0)
}

fn saltire_angles(a: &Area) -> [f64; 4] {
    let c = corner_angle(a);
    [c, -c, 180.0 + c, 180.0 - c]
}

/// Copies out along arms (degrees clockwise from up), with one in the middle when the number asks
/// for it: five in cross are one and four.
fn arms(a: &Area, angles: &[f64], even: bool) -> Vec<Slot> {
    // Two or three stand in one line rather than round a corner.
    let straight = [angles[1], angles[angles.len() - 1]];
    let angles = if angles.len() == 4 && matches!(a.n, 2 | 3) { &straight } else { angles };
    let k = angles.len() as u32;
    let middle = a.n % k == 1 || a.n == 1;
    let outer = a.n - u32::from(middle);
    let per = outer.div_ceil(k).max(1);
    let heading = |deg: f64| Vec2::new(deg.to_radians().sin(), -deg.to_radians().cos());
    let shortest = angles.iter().map(|d| a.arm(heading(*d))).fold(f64::MAX, f64::min);
    let mut v: Vec<Slot> = if middle { vec![Slot::new(0.0, 0.0)] } else { vec![] };
    for i in 0..outer {
        let deg = angles[(i % k) as usize];
        let ring = (i / k + 1) as f64 / per as f64;
        let dir = heading(deg);
        let edge = if even { a.arm(dir).min(shortest * 1.25) } else { a.arm(dir) };
        let at = dir * (edge * 0.68 * a.spread * ring);
        v.push(Slot::new(at.x, at.y).turned(if a.follow { deg } else { 0.0 }));
    }
    v
}

/// 3 = 2-1, 6 = 3-2-1, 5 = 3-2, 7 = 4-3 …: rows shrinking downwards that add up to `n`.
fn descending(n: u32) -> Vec<u32> {
    let mut top = (1..).find(|k| k * (k + 1) / 2 >= n).unwrap_or(1);
    let mut left = n;
    let mut v = vec![];
    while left > 0 {
        let row = top.min(left).max(1);
        v.push(row);
        left -= row;
        top = (top - 1).max(1);
    }
    v.sort_by(|a, b| b.cmp(a));
    v
}

fn row_counts(arr: &Arrangement, a: &Area) -> Vec<u32> {
    let mut left = MAX;
    let given: Vec<u32> = arr
        .rows
        .iter()
        .take(40)
        .map(|&r| {
            let r = r.min(left);
            left -= r;
            r
        })
        .collect();
    if given.iter().any(|r| *r > 0) {
        return given;
    }
    // Fields that keep their width take even rows, tapering ones take fewer copies further down.
    let r = a.geom.rect;
    let width = |f: f64| a.geom.span_at_y(r.y0 + r.height() * f).map_or(0.0, |(a, b)| b - a);
    let tapers = width(0.85) < width(0.25) * 0.8;
    if tapers || a.n <= 3 {
        return descending(a.n);
    }
    let cols = ((a.n as f64 * a.half.x / a.half.y / a.aspect).sqrt().round() as u32).clamp(1, a.n);
    let full = a.n.div_ceil(cols);
    let mut v = vec![cols; full as usize];
    for i in shorter_rows(full, cols * full - a.n) {
        v[i as usize] -= 1;
    }
    v
}

/// Which of `rows` go one short, keeping the whole symmetrical where possible.
fn shorter_rows(rows: u32, short: u32) -> Vec<u32> {
    if rows % 2 == 0 {
        return (0..rows).rev().step_by(2).chain((0..rows - 1).rev().step_by(2)).take(short as usize).collect();
    }
    let middle = (short % 2 == 1).then_some(rows / 2);
    middle.into_iter().chain((0..short / 2).flat_map(|i| [i, rows - 1 - i])).collect()
}

fn rows(a: &Area, counts: &[u32]) -> Vec<Slot> {
    let widest = counts.iter().copied().max().unwrap_or(1).max(1) as f64;
    let n = counts.len() as f64;
    let dx = 2.0 * a.half.x * 0.9 / widest;
    let dy = 2.0 * a.half.y * 0.84 / n;
    // Keep the triangle compact: rows no further apart than the copies need.
    let dy = dy.min(dx / a.aspect * 1.25).max(dy * 0.55);
    let dx = dx.min(dy * a.aspect * 1.45).max(dx * 0.55);
    counts
        .iter()
        .enumerate()
        .flat_map(|(r, &c)| {
            let y = (r as f64 - (n - 1.0) / 2.0) * dy * a.spread;
            centred(c).map(move |i| Slot::new(i * dx * a.spread, y)).collect::<Vec<_>>()
        })
        .collect()
}

/// Side by side in one or more ranks. Charges face the viewer's left, so to face its partner the
/// left one has to turn round.
fn pair(a: &Area, facing: bool) -> Vec<Slot> {
    sides(a, 0.46, facing)
}

/// Close to both edges, looking inwards.
fn flanking(a: &Area) -> Vec<Slot> {
    sides(a, 0.74, true)
}

fn sides(a: &Area, x: f64, facing: bool) -> Vec<Slot> {
    let ranks = a.n.div_ceil(2);
    let dy = 2.0 * a.half.y * 0.86 / ranks as f64;
    centred(ranks)
        .flat_map(|y| {
            // Narrower where the field is.
            let mid = a.center.y + y * dy;
            let (x0, x1) = a.geom.span_at_y(mid).unwrap_or((a.center.x, a.center.x));
            let half = ((x1 - a.center.x).min(a.center.x - x0) * 0.96).clamp(a.half.x * 0.3, a.half.x);
            [-1.0, 1.0].map(|s| Slot::new(s * half * x * a.spread, y * dy).mirrored((s < 0.0) == facing))
        })
        .collect()
}

fn corners(a: &Area) -> Vec<Slot> {
    let r = a.geom.rect;
    // At most to the middle, where they would change sides.
    let m = r.width().min(r.height()) * if a.spread < 1.0 { 0.2 + (1.0 - a.spread.max(0.2)) * 0.275 } else { 0.2 / a.spread };
    [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
        .into_iter()
        .take(a.n.clamp(1, 4) as usize)
        .map(|(fx, fy)| {
            // Move in until the copy is clear of a rounded or pointed corner.
            let corner = Point::new(r.x0 + m + fx * (r.width() - 2.0 * m), r.y0 + m + fy * (r.height() - 2.0 * m));
            let on_way = |k: f64| corner.lerp(r.center(), k);
            let most = r.width().min(r.height()) * 0.2;
            let clear = |k: f64| (0..8).all(|i| a.inside.contains(on_way(k) + Vec2::from_angle(TAU * i as f64 / 8.0) * m.min(most) * 0.72));
            let at = match (0..40).map(|i| i as f64 / 40.0).find(|k| clear(*k)) {
                // Exactly where it begins to fit.
                Some(k) if k > 0.0 => on_way(1.0 - largest(1.0 - k, 1.0 - k + 1.0 / 40.0, |k| clear(1.0 - k))),
                _ => corner,
            };
            Slot::new(at.x - a.center.x, at.y - a.center.y)
        })
        .collect()
}

fn on_circle(a: &Area, r: f64, deg: f64) -> Slot {
    let t = deg.to_radians();
    Slot::new(r * t.sin(), -r * t.cos()).turned(if a.follow { deg } else { 0.0 })
}

/// Radius at which copies on a circle stay within the arrangement's own size.
fn ring_radius(a: &Area) -> f64 {
    let pitch = (180.0 / a.n.max(2) as f64).to_radians().sin();
    a.side / 2.0 * a.spread / (1.0 + pitch * 0.72)
}

fn circle(arr: &Arrangement, a: &Area) -> Vec<Slot> {
    if a.n == 1 {
        return vec![Slot::new(0.0, 0.0)];
    }
    let phase = tidy(arr.phase, 0.0, -1e6, 1e6);
    (0..a.n).map(|i| on_circle(a, ring_radius(a), phase + 360.0 * i as f64 / a.n as f64)).collect()
}

fn arc(arr: &Arrangement, a: &Area) -> Vec<Slot> {
    let phase = tidy(arr.phase, 0.0, -1e6, 1e6);
    let span = (48.0 * (a.n - 1) as f64).min(150.0) * a.spread.min(2.0);
    let r = a.side * 0.52;
    centred(a.n)
        .map(|i| {
            let mut s = on_circle(a, r, phase + i * span / (a.n.max(2) - 1) as f64);
            // Balance the bow around the centre.
            s.at += Vec2::new(-phase.to_radians().sin(), phase.to_radians().cos()) * r * 0.55;
            s
        })
        .collect()
}

fn sunburst(arr: &Arrangement, a: &Area) -> Vec<Slot> {
    let phase = tidy(arr.phase, 0.0, -1e6, 1e6);
    (0..a.n).map(|i| {
        let deg = phase + 360.0 * i as f64 / a.n as f64;
        on_circle(a, a.side * 0.3 * a.spread, deg).turned(deg)
    })
    .collect()
}

/// Points of a triangular number, or along the sides of a triangle.
fn triangle(a: &Area) -> Vec<Slot> {
    let mut up = descending(a.n);
    up.reverse();
    let rows_n = up.len() as f64;
    let step = a.side * 0.92 / rows_n.max(1.5) * a.spread;
    let shift = if rows_n > 1.0 { step * 0.866 * (rows_n - 1.0) / 12.0 } else { 0.0 };
    up.iter()
        .enumerate()
        .flat_map(|(r, &c)| {
            let y = (r as f64 - (rows_n - 1.0) / 2.0) * step * 0.866 - shift;
            centred(c).map(move |i| Slot::new(i * step, y)).collect::<Vec<_>>()
        })
        .collect()
}

/// `n` is the number of columns; the rows follow from the field.
fn grid(a: &Area) -> Vec<Slot> {
    let cols = a.n.min(40);
    let r = a.geom.rect;
    let scale = a.scale();
    let dx = r.width() * 0.94 * scale / cols as f64;
    let rows = ((r.height() * 0.94 * scale / (dx / a.aspect.clamp(0.4, 2.5))).round() as u32).clamp(1, MAX / cols);
    let dy = r.height() * 0.94 * scale / rows as f64;
    centred(rows)
        .flat_map(|y| centred(cols).map(move |x| Slot::new(x * dx * a.spread, y * dy * a.spread)).collect::<Vec<_>>())
        .filter(|s| a.inside.contains(a.center + s.at))
        .collect()
}

/// Staggered rows as on the canton of the United States: every count gets an even, brick-like
/// layout, and fifty comes out as nine rows of six and five.
fn star_field(a: &Area) -> Vec<Slot> {
    let r = a.geom.rect;
    let scale = a.scale();
    let (w, h) = (r.width() * scale, r.height() * scale);
    let counts = star_rows(a.n, w / h);
    let widest = counts.iter().copied().max().unwrap_or(1);
    let staggered = counts.iter().any(|c| *c != widest);
    // Rows are offset by half a step, so a step is two half columns.
    let half_cols = 2 * widest;
    let dx = w / half_cols as f64 * a.spread;
    let dy = h / (counts.len() as f64 + 1.0) * a.spread;
    let dy = if counts.len() == 1 || !staggered { h / counts.len() as f64 * a.spread } else { dy };
    let mid = (counts.len() as f64 - 1.0) / 2.0;
    counts
        .iter()
        .enumerate()
        .flat_map(|(r, &c)| centred(c).map(move |i| Slot::new(i * 2.0 * dx, (r as f64 - mid) * dy)).collect::<Vec<_>>())
        .collect()
}

/// Rows for `n` stars on a field with the given width / height.
pub(crate) fn star_rows(n: u32, ratio: f64) -> Vec<u32> {
    let mut best = (f64::MAX, vec![n]);
    let mut consider = |rows: Vec<u32>, penalty: f64| {
        let widest = *rows.iter().max().unwrap_or(&1) as f64;
        let count = rows.len() as f64;
        let staggered = rows.windows(2).any(|w| w[0] != w[1]);
        // Horizontal and vertical distance between neighbours; a brick pattern packs twice as tight.
        let (dx, dy) = (ratio / widest, 1.0 / (count + if staggered { 1.0 } else { 0.0 }));
        let want = if staggered { 1.72 } else { 1.0 };
        let cost = (dx / dy / want).ln().abs() + penalty;
        if cost < best.0 {
            best = (cost, rows);
        }
    };
    for rows in 1..=n.min(40) {
        if n % rows == 0 {
            consider(vec![n / rows; rows as usize], 0.12);
        }
        // Alternating k and k-1, starting with either.
        let (long, short) = (rows.div_ceil(2), rows / 2);
        if rows > 1 {
            for (a, b, base) in [(long, short, short), (short, long, long)] {
                if (n + base) % rows == 0 {
                    let k = (n + base) / rows;
                    if k > 1 {
                        let first = a >= b && base == short;
                        consider((0..rows).map(|r| if (r % 2 == 0) == first { k } else { k - 1 }).collect(), 0.0);
                    }
                }
            }
        }
        // Anything else: nearly even rows, the odd ones spread symmetrically.
        if n % rows != 0 {
            let (k, extra) = (n / rows, n % rows);
            let mut v = vec![k; rows as usize];
            let mut order: Vec<usize> = (0..rows as usize).collect();
            order.sort_by_key(|i| (2 * *i as i64 - rows as i64 + 1).abs());
            order.iter().take(extra as usize).for_each(|i| v[*i] += 1);
            let even = v.iter().eq(v.iter().rev());
            consider(v, if even { 0.55 } else { 1.0 });
        }
    }
    best.1
}

/// Evenly along a line inside the edge, starting at the top centre.
fn orle(arr: &Arrangement, a: &Area) -> Vec<Slot> {
    let r = a.geom.rect;
    let around = 2.0 * (r.width() + r.height());
    let long = a.aspect.max(1.0 / a.aspect).min(1.6);
    // Copies are about as deep as the band, but never wider than their share of the way round.
    let room = (0.24 * a.geom.unit).min(around * 0.8 / a.n as f64 * long) * (0.8 + 0.2 * a.spread);
    let Some(ring) = track(&a.geom.path, room * 0.62) else {
        return circle(arr, a);
    };
    let total = length(&ring);
    let start = top_middle(&ring, a.geom.center.x) + tidy(arr.phase, 0.0, -1e6, 1e6) / 360.0 * total;
    (0..a.n)
        .map(|i| {
            let (p, dir) = walk(&ring, (start + total * i as f64 / a.n as f64).rem_euclid(total));
            let turn = if a.follow { dir.y.atan2(dir.x).to_degrees() } else { 0.0 };
            Slot::new(p.x - a.center.x, p.y - a.center.y).turned(turn)
        })
        .collect()
}

/// The longest closed line at a distance inside an outline. Moving things about asks for the same
/// one again and again, so the last few are remembered.
fn track(path: &BezPath, by: f64) -> Option<Rc<Vec<Point>>> {
    type Known = (BezPath, f64, Option<Rc<Vec<Point>>>);
    const MOST: usize = 24;
    thread_local!(static KNOWN: RefCell<VecDeque<Known>> = const { RefCell::new(VecDeque::new()) });
    KNOWN.with_borrow_mut(|known| {
        if let Some(k) = known.iter().find(|k| k.1 == by && k.0 == *path) {
            return k.2.clone();
        }
        let ring = flatten(&inset(path, by), 0.5).into_iter().max_by(|x, y| length(x).total_cmp(&length(y)));
        let ring = ring.filter(|p| p.len() > 2).map(|mut ring| {
            ring.dedup_by(|p, q| p.distance(*q) < 1e-6);
            if ring.first().zip(ring.last()).is_some_and(|(p, q)| p.distance(*q) > 1e-6) {
                ring.push(ring[0]);
            }
            Rc::new(ring)
        });
        known.truncate(MOST - 1);
        known.push_front((path.clone(), by, ring.clone()));
        ring
    })
}

fn length(p: &[Point]) -> f64 {
    p.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Way along a closed line to its highest crossing of `x`; the line must run to the right there.
fn top_middle(ring: &[Point], x: f64) -> f64 {
    let mut best = (f64::MAX, 0.0);
    let mut way = 0.0;
    for w in ring.windows(2) {
        if (w[0].x - x) * (w[1].x - x) <= 0.0 && w[0].x != w[1].x {
            let k = (x - w[0].x) / (w[1].x - w[0].x);
            let y = w[0].y + k * (w[1].y - w[0].y);
            if y < best.0 {
                best = (y, way + k * w[0].distance(w[1]));
            }
        }
        way += w[0].distance(w[1]);
    }
    best.1
}

fn walk(p: &[Point], mut way: f64) -> (Point, Vec2) {
    for w in p.windows(2) {
        let l = w[0].distance(w[1]);
        if way <= l && l > 0.0 {
            return (w[0].lerp(w[1], way / l), (w[1] - w[0]) / l);
        }
        way -= l;
    }
    (p[0], Vec2::new(1.0, 0.0))
}

/// Strewn in staggered rows across the whole field, whatever the transform's position.
fn semy(a: &Area) -> Vec<Slot> {
    let r = a.geom.rect;
    let cols = a.n.clamp(1, 24) as f64;
    let dx = r.width() / cols / a.spread.max(0.3);
    let dy = dx / a.aspect.clamp(0.6, 1.6).powf(0.8) * 0.9;
    // One copy sits at the centre, so that the pattern is symmetrical.
    let c = a.geom.center;
    let (nx, ny) = ((r.width() / dx).ceil() as i32 / 2 + 2, (r.height() / dy).ceil() as i32 / 2 + 2);
    let mut v = vec![];
    for y in -ny..=ny {
        for x in -nx..=nx {
            let off = if y.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
            let p = c + Vec2::new((x as f64 + off) * dx, y as f64 * dy);
            if touches(a.geom, p, dx.min(dy) * 0.8) {
                v.push(Slot::new(p.x - a.center.x, p.y - a.center.y));
            }
        }
    }
    // Farthest from the centre goes first when there are too many.
    v.sort_by(|p, q| (a.center + p.at).distance(c).total_cmp(&(a.center + q.at).distance(c)));
    v
}

/// Irregular but evenly filled: Halton points inside the field.
fn scatter(a: &Area) -> Vec<Slot> {
    let r = a.geom.rect;
    let halton = |mut i: u32, base: u32| {
        let (mut f, mut out) = (1.0, 0.0);
        while i > 0 {
            f /= base as f64;
            out += f * (i % base) as f64;
            i /= base;
        }
        out
    };
    let margin = 0.32 * (r.area() / a.n as f64).sqrt();
    let safe = |p: Point| (0..8).all(|k| a.inside.contains(p + Vec2::from_angle(TAU * k as f64 / 8.0) * margin.min(a.geom.unit * 0.2)));
    let mut kept: Vec<Point> = vec![];
    let mut gap = 0.92 * (r.area() / a.n as f64).sqrt();
    // Accept points far from the others, relaxing the distance until there are enough.
    for round in 0..14 {
        for i in 1..=600 {
            if kept.len() >= a.n as usize {
                break;
            }
            let k = i + round * 600;
            let p = Point::new(r.x0 + r.width() * halton(k, 2), r.y0 + r.height() * halton(k, 3));
            if safe(p) && kept.iter().all(|q| q.distance(p) > gap) {
                kept.push(p);
            }
        }
        gap *= 0.88;
    }
    let k = a.spread.min(1.5);
    kept.iter()
        .enumerate()
        .map(|(i, p)| {
            let v = (*p - a.geom.center) * k + (a.geom.center - a.center);
            Slot::new(v.x, v.y).turned(if a.follow { 360.0 * halton(i as u32 + 1, 5) } else { 0.0 })
        })
        .collect()
}

/// A sunflower head for many copies, a widening turn for few; sizes grow outwards.
fn spiral(a: &Area) -> Vec<Slot> {
    (0..a.n)
        .map(|i| {
            let k = ((i as f64 + 0.6) / a.n as f64).sqrt();
            let mut s = on_circle(a, a.side * 0.43 * a.spread * k, i as f64 * 137.508);
            s.scale = 0.55 + 0.45 * k;
            s
        })
        .collect()
}

/// Half extents of a copy of size one: its own, and those of its upright box after turning.
fn extents(a: &Area, turn: f64) -> (Vec2, Vec2) {
    let Vec2 { x: w, y: h } = a.copy;
    let (s, c) = turn.to_radians().sin_cos();
    (a.copy, Vec2::new((w * c).abs() + (h * s).abs(), (w * s).abs() + (h * c).abs()))
}

/// Largest size at which no copy touches another one.
fn free_size(slots: &[Slot], a: &Area) -> f64 {
    let half: Vec<_> = slots.iter().map(|s| extents(a, s.turn)).collect();
    let mut size = f64::MAX;
    for i in 0..slots.len() {
        for k in i + 1..slots.len() {
            size = size.min(clearance(&slots[i], &slots[k], half[i], half[k]));
        }
    }
    if size == f64::MAX { a.side } else { size }
}

/// The given size, reduced until every copy stays inside the outline when the layout is scaled by
/// `k`. A copy that the user pushed off the field does not make the others smaller.
fn edge_size(slots: &[Slot], k: f64, size: f64, a: &Area) -> f64 {
    const D: f64 = 0.72;
    // Corners of a bounding box are mostly empty, so test an octagon.
    const OCTAGON: [(f64, f64); 8] = [(1.0, 0.0), (D, D), (0.0, 1.0), (-D, D), (-1.0, 0.0), (-D, -D), (0.0, -1.0), (D, -D)];
    let inside = |s: &Slot, size: f64| {
        let e = extents(a, s.turn).1 * (size * s.scale * 1.04);
        OCTAGON.iter().all(|(x, y)| a.inside.contains(a.center + s.at * k + Vec2::new(e.x * x, e.y * y)))
    };
    let mut best = size;
    for s in slots.iter().filter(|s| a.inside.contains(a.center + s.at * k)) {
        if !inside(s, best) {
            // Copies about to leave the field let go of the others little by little.
            const LEAST: f64 = 0.35;
            let share = largest(0.0, 1.0, |k| inside(s, size * k));
            best = best.min(size * if share < LEAST { LEAST + (LEAST - share) / LEAST * (1.0 - LEAST) } else { share });
        }
    }
    best
}

/// Tightens the layout to where the copies can be largest, and returns that size.
fn snug(slots: &mut [Slot], a: &Area) -> f64 {
    draw_in(slots, a);
    let free = free_size(slots, a) * 0.94;
    let full = edge_size(slots, 1.0, free, a);
    // Many copies come out small and close to the edge anyway.
    if slots.len() > 60 || full >= free {
        return full;
    }
    let sized = |k: f64| (k, edge_size(slots, k, free * k, a));
    let worth = |p: &(f64, f64)| p.1 * (0.6 + 0.4 * p.0);
    let best = (0..12).map(|i| sized(1.0 - 0.04 * i as f64)).max_by(|p, q| worth(p).total_cmp(&worth(q))).unwrap_or((1.0, full));
    // Then the best place between its neighbours, so that groups grow evenly.
    let (mut lo, mut hi) = (best.0 - 0.04, (best.0 + 0.04).min(1.0));
    for _ in 0..10 {
        let (p, q) = (sized(lo + (hi - lo) / 3.0), sized(hi - (hi - lo) / 3.0));
        if worth(&p) < worth(&q) { lo = p.0 } else { hi = q.0 }
    }
    let (k, size) = [best, sized((lo + hi) / 2.0)].into_iter().max_by(|p, q| worth(p).total_cmp(&worth(q))).unwrap_or(best);
    slots.iter_mut().for_each(|s| s.at *= k);
    size
}

/// Size at which two copies would touch.
fn clearance(p: &Slot, q: &Slot, a: (Vec2, Vec2), b: (Vec2, Vec2)) -> f64 {
    let d = p.at - q.at;
    let round = |v: Vec2| v.hypot().min(v.x.max(v.y) * 1.08);
    // Upright boxes when neither is turned, discs otherwise.
    if (p.turn % 180.0).abs() < 1e-6 && (q.turn % 180.0).abs() < 1e-6 {
        let e = a.1 * p.scale + b.1 * q.scale;
        // Between box and ellipse: charges rarely fill their corners.
        let k = ((d.x / e.x).abs().powi(4) + (d.y / e.y).abs().powi(4)).powf(0.25);
        return k.max(1e-6);
    }
    (d.hypot() / (round(a.0) * p.scale + round(b.0) * q.scale)).max(1e-6)
}

/// Selection box around a multi-copy arrangement: snug, and turned with it.
pub fn frame(_arr: &Arrangement, t: &Transform, geom: &Geom, places: &[Place]) -> [Point; 4] {
    let Some(first) = places.first() else {
        let c = geom.at(tidy(t.x, 0.5, -10.0, 10.0), tidy(t.y, 0.5, -10.0, 10.0));
        return [c; 4];
    };
    if places.len() == 1 {
        return quad_of(first, 1.0);
    }
    let turned = Affine::rotate(tidy(t.rotate, 0.0, -1e6, 1e6).to_radians());
    let back = turned.inverse();
    let points = places.iter().flat_map(|p| quad_of(p, 1.0)).map(|q| back * q);
    let b = points.fold(None, |b: Option<Rect>, p| {
        let r = Rect::from_points(p, p);
        Some(b.map_or(r, |b| b.union(r)))
    });
    let b = b.unwrap_or_default();
    [(b.x0, b.y0), (b.x1, b.y0), (b.x1, b.y1), (b.x0, b.y1)].map(|c| turned * Point::from(c))
}

#[cfg(test)]
mod tests;
