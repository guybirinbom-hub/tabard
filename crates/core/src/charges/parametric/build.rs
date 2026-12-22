//! Drawing helpers: planes, swelling strokes, leaves, woven bands.

use crate::charges::{Drawn, Role, Shape};
use crate::geom::{boolean, polygon, BoolOp};
use crate::svg::d;
use kurbo::{Affine, BezPath, Circle, Point, Rect, Shape as _, Vec2};
use std::f64::consts::TAU;

/// Ink line around shapes, in art units.
pub const LINE: f64 = 4.2;
/// Direction the light comes from.
const LIGHT: Vec2 = Vec2::new(-0.6, -0.8);

#[derive(Default)]
pub struct Build {
    shapes: Vec<Shape>,
    bbox: Option<Rect>,
}

impl Build {
    fn push(&mut self, p: &BezPath, fill: Role, alpha: f64, stroke: f64) {
        if p.elements().is_empty() {
            return;
        }
        let solid = matches!(fill, Role::Main | Role::Second | Role::Third);
        if solid || (fill == Role::None && self.bbox.is_none()) {
            let b = p.bounding_box();
            self.bbox = Some(self.bbox.map_or(b, |x| x.union(b)));
        }
        self.shapes.push(Shape { d: d(p).into(), fill, alpha, stroke, even_odd: false, edge: false });
    }

    /// Filled with the main colour and outlined.
    pub fn main(&mut self, p: &BezPath) {
        self.push(p, Role::Main, 1.0, LINE);
    }

    pub fn second(&mut self, p: &BezPath) {
        self.push(p, Role::Second, 1.0, LINE);
    }

    pub fn third(&mut self, p: &BezPath) {
        self.push(p, Role::Third, 1.0, LINE);
    }

    pub fn fill(&mut self, p: &BezPath, role: Role) {
        self.push(p, role, 1.0, 0.0);
    }

    /// Engraved line.
    pub fn line(&mut self, p: &BezPath, width: f64) {
        self.push(p, Role::None, 1.0, width);
    }

    /// The outline drawn again over planes that would cover its inner half.
    pub fn edge(&mut self, p: &BezPath) {
        self.push(p, Role::None, 1.0, LINE);
        if let Some(s) = self.shapes.last_mut() {
            s.edge = true;
        }
    }

    /// A flat plane whose surface leans towards `normal`: lit or in shade accordingly.
    pub fn plane(&mut self, p: &BezPath, normal: Vec2) {
        let b = normal.normalize().dot(LIGHT);
        if b.is_finite() {
            self.push(p, if b > 0.0 { Role::Light } else { Role::Shade }, b.abs().max(0.06), 0.0);
        }
    }

    /// Body with planes: fill, planes, then the outline on top.
    pub fn carved(&mut self, body: &BezPath, planes: &[(BezPath, Vec2)]) {
        self.fill(body, Role::Main);
        for (p, n) in planes {
            self.plane(p, *n);
        }
        self.edge(body);
    }

    pub fn finish(self) -> Drawn {
        let b = self.bbox.unwrap_or(Rect::new(-500.0, -500.0, 500.0, 500.0));
        Drawn::new(b, self.shapes)
    }
}

/// Point at a distance and an angle in degrees, clockwise from up.
pub fn polar(r: f64, deg: f64) -> Point {
    let a = deg.to_radians();
    Point::new(r * a.sin(), -r * a.cos())
}

pub fn pt(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

pub fn circle(c: Point, r: f64) -> BezPath {
    Circle::new(c, r).to_path(0.05)
}

/// Turned clockwise about the origin.
pub fn turn(p: &BezPath, deg: f64) -> BezPath {
    Affine::rotate(deg.to_radians()) * p.clone()
}

pub fn moved(p: &BezPath, by: Point) -> BezPath {
    Affine::translate(by.to_vec2()) * p.clone()
}

/// Mirrored left to right.
pub fn mirror(p: &BezPath) -> BezPath {
    Affine::scale_non_uniform(-1.0, 1.0) * p.clone()
}

pub fn cut(a: &BezPath, b: &BezPath) -> BezPath {
    boolean(a, b, BoolOp::Subtract)
}

pub fn join(a: &BezPath, b: &BezPath) -> BezPath {
    boolean(a, b, BoolOp::Union)
}

pub fn common(a: &BezPath, b: &BezPath) -> BezPath {
    boolean(a, b, BoolOp::Intersect)
}

pub fn path(d: &str) -> BezPath {
    crate::svg::parse_d(d)
}

/// Smooth curve through points; closed curves have no seam.
pub fn smooth(pts: &[Point], closed: bool) -> BezPath {
    let mut p = BezPath::new();
    if pts.len() < 2 {
        return p;
    }
    p.move_to(pts[0]);
    curve_on(&mut p, pts, closed);
    if closed {
        p.close_path();
    }
    p
}

/// Appends a Catmull-Rom curve from the first point (where the path already is) to the last.
fn curve_on(p: &mut BezPath, pts: &[Point], closed: bool) {
    let n = pts.len() as isize;
    let at = |i: isize| pts[if closed { i.rem_euclid(n) } else { i.clamp(0, n - 1) } as usize];
    for i in 0..if closed { n } else { n - 1 } {
        let (a, b) = (at(i), at(i + 1));
        p.curve_to(a + (b - at(i - 1)) / 6.0, b - (at(i + 2) - a) / 6.0, b);
    }
}

/// A stroke along a curve whose half width varies: `width(t)` for t from 0 to 1.
pub fn swell(center: &[Point], width: impl Fn(f64) -> f64) -> BezPath {
    let n = center.len();
    if n < 2 {
        return BezPath::new();
    }
    let (mut left, mut right) = (vec![], vec![]);
    for i in 0..n {
        let dir = (center[(i + 1).min(n - 1)] - center[i.saturating_sub(1)]).normalize();
        let side = Vec2::new(-dir.y, dir.x) * width(i as f64 / (n - 1) as f64);
        left.push(center[i] + side);
        right.push(center[i] - side);
    }
    right.reverse();
    let mut p = BezPath::new();
    p.move_to(left[0]);
    curve_on(&mut p, &left, false);
    p.line_to(right[0]);
    curve_on(&mut p, &right, false);
    p.close_path();
    p
}

/// Samples of a curve given as a function of 0..1.
pub fn sample(n: usize, f: impl Fn(f64) -> Point) -> Vec<Point> {
    (0..=n).map(|i| f(i as f64 / n as f64)).collect()
}

/// Outline between two radii.
pub fn ring(outer: f64, inner: f64) -> BezPath {
    let mut p = circle(Point::ORIGIN, outer);
    p.extend(circle(Point::ORIGIN, inner).reverse_subpaths());
    p
}

/// A leaf from the origin upwards: pointed tip, waist near the stem, given length and half width.
pub fn leaf(len: f64, half: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.curve_to((half * 0.55, -len * 0.08), (half * 1.25, -len * 0.42), (half * 0.86, -len * 0.62));
    p.curve_to((half * 0.6, -len * 0.8), (half * 0.12, -len * 0.92), (0.0, -len));
    p.curve_to((-half * 0.12, -len * 0.92), (-half * 0.6, -len * 0.8), (-half * 0.86, -len * 0.62));
    p.curve_to((-half * 1.25, -len * 0.42), (-half * 0.55, -len * 0.08), (0.0, 0.0));
    p.close_path();
    p
}

/// Wedge used to split a shape lying along an axis from the origin (degrees) into its two sides.
pub fn half_plane(deg: f64, right: bool) -> BezPath {
    let s = if right { 1.0 } else { -1.0 };
    turn(&polygon(&[pt(0.0, -4000.0), pt(4000.0 * s, -4000.0), pt(4000.0 * s, 4000.0), pt(0.0, 4000.0)]), deg)
}

/// Unit vector pointing `deg` degrees clockwise from up.
pub fn heading(deg: f64) -> Vec2 {
    polar(1.0, deg).to_vec2()
}

/// Bands that pass over and under each other, like a Celtic knot.
///
/// Each strand is a closed curve; crossings are found and woven alternately.
pub fn weave(b: &mut Build, strands: &[Vec<Point>], half: f64, role: Role) {
    struct Pass {
        strand: usize,
        /// Position along the strand, in segments.
        at: f64,
        crossing: usize,
    }
    let mut passes: Vec<Pass> = vec![];
    let mut crossings = 0;
    for (i, a) in strands.iter().enumerate() {
        for (j, c) in strands.iter().enumerate().skip(i) {
            for s in 0..a.len() {
                let first = if i == j { s + 2 } else { 0 };
                for t in first..c.len() {
                    if i == j && s == 0 && t == a.len() - 1 {
                        continue;
                    }
                    let (p, q) = ((a[s], a[(s + 1) % a.len()]), (c[t], c[(t + 1) % c.len()]));
                    if let Some((u, v)) = intersect(p, q) {
                        passes.push(Pass { strand: i, at: s as f64 + u, crossing: crossings });
                        passes.push(Pass { strand: j, at: t as f64 + v, crossing: crossings });
                        crossings += 1;
                    }
                }
            }
        }
    }
    passes.sort_by(|a, b| a.strand.cmp(&b.strand).then(a.at.total_cmp(&b.at)));
    // Over/under alternates along every strand, and the two passes of a crossing are opposite.
    let mut over: Vec<Option<bool>> = vec![None; passes.len()];
    let twin = |i: usize| (0..passes.len()).find(|&k| k != i && passes[k].crossing == passes[i].crossing);
    let next = |i: usize| {
        let s = passes[i].strand;
        if i + 1 < passes.len() && passes[i + 1].strand == s { i + 1 } else { passes.iter().position(|p| p.strand == s).unwrap_or(i) }
    };
    for start in 0..passes.len() {
        if over[start].is_some() {
            continue;
        }
        over[start] = Some(true);
        let mut open = vec![start];
        while let Some(i) = open.pop() {
            for k in [Some(next(i)), twin(i)].into_iter().flatten() {
                if over[k].is_none() {
                    over[k] = over[i].map(|o| !o);
                    open.push(k);
                }
            }
        }
    }
    let line = |b: &mut Build, pts: &[Point], closed: bool| b.line(&polyline(pts, closed), LINE);
    for s in strands {
        let (l, r) = sides(s, half, true);
        let mut band = polyline(&l, true);
        band.extend(polyline(&r, true).reverse_subpaths());
        b.fill(&band, role);
        line(b, &l, true);
        line(b, &r, true);
    }
    for (i, p) in passes.iter().enumerate().filter(|(i, _)| over[*i] == Some(true)) {
        let s = &strands[p.strand];
        // Just far enough to cover the band underneath.
        let other = twin(i).map_or(p.strand, |k| passes[k].strand);
        let ang = twin(i).map_or(1.0, |k| crossing_sine(s, p.at, &strands[other], passes[k].at));
        let reach = half * (1.0 / ang.max(0.35)) * 1.12 + LINE;
        let piece = section(s, p.at, reach);
        let (l, r) = sides(&piece, half, false);
        let mut quad = l.clone();
        quad.extend(r.iter().rev());
        b.fill(&polygon(&quad), role);
        line(b, &l, false);
        line(b, &r, false);
    }
}

fn polyline(pts: &[Point], closed: bool) -> BezPath {
    let mut p = polygon(pts);
    if !closed && p.elements().last() == Some(&kurbo::PathEl::ClosePath) {
        p.pop();
    }
    p
}

fn intersect(p: (Point, Point), q: (Point, Point)) -> Option<(f64, f64)> {
    let (r, s) = (p.1 - p.0, q.1 - q.0);
    let den = r.cross(s);
    if den.abs() < 1e-9 {
        return None;
    }
    let u = (q.0 - p.0).cross(s) / den;
    let v = (q.0 - p.0).cross(r) / den;
    ((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v)).then_some((u, v))
}

fn crossing_sine(a: &[Point], at: f64, b: &[Point], bt: f64) -> f64 {
    let dir = |s: &[Point], t: f64| {
        let i = t as usize % s.len();
        (s[(i + 1) % s.len()] - s[i]).normalize()
    };
    dir(a, at).cross(dir(b, bt)).abs()
}

/// Part of a closed polyline within `reach` of a position.
fn section(s: &[Point], at: f64, reach: f64) -> Vec<Point> {
    let n = s.len();
    let i = at as usize % n;
    let mid = s[i].lerp(s[(i + 1) % n], at.fract());
    let walk = |step: isize| {
        let mut out = vec![];
        let (mut from, mut left) = (mid, reach);
        let mut k = if step > 0 { (i + 1) % n } else { i };
        for _ in 0..n {
            let len = from.distance(s[k]);
            if len >= left {
                out.push(from.lerp(s[k], left / len.max(1e-9)));
                break;
            }
            left -= len;
            from = s[k];
            out.push(from);
            k = (k as isize + step).rem_euclid(n as isize) as usize;
        }
        out
    };
    let mut v = walk(-1);
    v.reverse();
    v.push(mid);
    v.extend(walk(1));
    v.dedup_by(|a, b| a.distance(*b) < 1e-6);
    v
}

/// Lines at a distance either side of a polyline, mitred at corners.
pub fn sides(s: &[Point], half: f64, closed: bool) -> (Vec<Point>, Vec<Point>) {
    let n = s.len();
    let mut out = (vec![], vec![]);
    for i in 0..n {
        let prev = if closed { s[(i + n - 1) % n] } else { s[i.saturating_sub(1)] };
        let next = if closed { s[(i + 1) % n] } else { s[(i + 1).min(n - 1)] };
        let (a, b) = ((s[i] - prev), (next - s[i]));
        let (a, b) = match (a.hypot() < 1e-9, b.hypot() < 1e-9) {
            (true, _) => (b.normalize(), b.normalize()),
            (_, true) => (a.normalize(), a.normalize()),
            _ => (a.normalize(), b.normalize()),
        };
        let mid = (a + b).normalize();
        let normal = Vec2::new(-mid.y, mid.x);
        let k = half / normal.dot(Vec2::new(-a.y, a.x)).max(0.2);
        out.0.push(s[i] + normal * k);
        out.1.push(s[i] - normal * k);
    }
    out
}

/// Evenly spaced angles in degrees, starting from up.
pub fn around(n: u32) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| 360.0 * i as f64 / n as f64)
}

/// Closed curve sampled over one turn.
pub fn closed(n: usize, f: impl Fn(f64) -> Point) -> Vec<Point> {
    (0..n).map(|i| f(TAU * i as f64 / n as f64)).collect()
}
