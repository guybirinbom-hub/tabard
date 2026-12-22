//! Smooth curves through many points: traced outlines, freehand strokes, combined figures.
//!
//! Corners are found first; between them, cubics are fitted by least squares (Schneider, "An
//! algorithm for automatically fitting digitized curves", Graphics Gems, 1990).

use crate::model::{Contour, Node};
use kurbo::{Point, Vec2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// Largest distance between the points and the curve.
    pub tolerance: f64,
    /// A turn sharper than this many degrees is kept as a corner.
    pub corner: f64,
    /// Turns are measured over this length on both sides, so that jitter is not taken for corners.
    pub reach: f64,
}

/// Longest input that is looked at.
const MAX_POINTS: usize = 20_000;

/// Nodes of a curve close to `points`; none when there are fewer than two different ones.
pub fn fit(points: &[Point], closed: bool, o: &Fit) -> Contour {
    let mut pts = distinct(points, o.tolerance.max(1e-9) * 0.02);
    if closed {
        while pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) < 1e-9 {
            pts.pop();
        }
    }
    if pts.len() < 2 {
        return Contour::default();
    }
    if closed && pts.len() > 2 { ring(pts, o) } else { strand(&pts, o) }
}

fn distinct(points: &[Point], least: f64) -> Vec<Point> {
    let mut out: Vec<Point> = vec![];
    for p in points.iter().filter(|p| p.is_finite()).take(MAX_POINTS) {
        if out.last().is_none_or(|q| q.distance(*p) > least) {
            out.push(*p);
        }
    }
    out
}

fn strand(pts: &[Point], o: &Fit) -> Contour {
    let last = pts.len() - 1;
    let mut stops = vec![0];
    stops.extend(corners(pts, false, o).into_iter().filter(|&i| i > 0 && i < last));
    stops.push(last);
    let mut b = Builder::new(pts[0]);
    for w in stops.windows(2) {
        let span = &pts[w[0]..=w[1]];
        b.span(span, heading(span, o.reach), -heading_back(span, o.reach), o.tolerance);
        b.corner();
    }
    Contour { nodes: b.nodes, closed: false }
}

fn ring(mut pts: Vec<Point>, o: &Fit) -> Contour {
    let mut stops = corners(&pts, true, o);
    let seamless = stops.is_empty();
    if seamless {
        stops.push(0);
    }
    pts.rotate_left(stops[0]);
    let first = stops[0];
    let mut stops: Vec<usize> = stops.iter().map(|s| s - first).collect();
    pts.push(pts[0]);
    stops.push(pts.len() - 1);
    let n = pts.len();
    let seam = unit(ahead(&pts, 0, o.reach) - behind(&pts[..n - 1], n - 1, o.reach, pts[n - 1]));
    let mut b = Builder::new(pts[0]);
    for w in stops.windows(2) {
        let span = &pts[w[0]..=w[1]];
        let (from, to) = if seamless { (seam, -seam) } else { (heading(span, o.reach), -heading_back(span, o.reach)) };
        b.span(span, from, to, o.tolerance);
        b.corner();
    }
    // The end is the beginning again.
    let mut nodes = b.nodes;
    if nodes.len() > 1 {
        let end = nodes.pop().expect("has two");
        nodes[0].before = end.before;
        nodes[0].smooth = seamless;
    }
    Contour { nodes, closed: true }
}

/// Points where the direction turns sharply, in order.
fn corners(pts: &[Point], closed: bool, o: &Fit) -> Vec<usize> {
    let n = pts.len();
    let limit = o.corner.clamp(1.0, 180.0).to_radians();
    let along = arc_lengths(pts, closed);
    let total = along[along.len() - 1];
    let reach = o.reach.min(total / 4.0).max(1e-9);
    let turn = |i: usize| {
        let (s, p) = (along[i], pts[i]);
        if !closed && (s < reach * 0.5 || total - s < reach * 0.5) {
            return 0.0;
        }
        let a = p - at_length(pts, &along, s - reach, closed);
        let b = at_length(pts, &along, s + reach, closed) - p;
        a.cross(b).atan2(a.dot(b)).abs()
    };
    let turns: Vec<f64> = (0..n).map(turn).collect();
    let mut order: Vec<usize> = (0..n).filter(|&i| turns[i] > limit).collect();
    order.sort_by(|&a, &b| turns[b].total_cmp(&turns[a]));
    // The sharpest point of each bend wins over its neighbours.
    let mut out: Vec<usize> = vec![];
    for i in order {
        let near = |&j: &usize| {
            let d = (along[i] - along[j]).abs();
            d.min(if closed { total - d } else { d }) < reach
        };
        if !out.iter().any(near) {
            out.push(i);
        }
    }
    out.sort_unstable();
    out
}

fn arc_lengths(pts: &[Point], closed: bool) -> Vec<f64> {
    let mut s = 0.0;
    let mut out = vec![0.0];
    for w in pts.windows(2) {
        s += w[0].distance(w[1]);
        out.push(s);
    }
    if closed {
        out.push(s + pts[pts.len() - 1].distance(pts[0]));
    }
    out
}

fn at_length(pts: &[Point], along: &[f64], s: f64, closed: bool) -> Point {
    let total = along[along.len() - 1];
    let s = if closed { s.rem_euclid(total) } else { s.clamp(0.0, total) };
    let i = along.partition_point(|&a| a <= s).clamp(1, along.len() - 1);
    let (a, b) = (pts[i - 1], pts[i % pts.len()]);
    let len = along[i] - along[i - 1];
    if len > 0.0 { a.lerp(b, (s - along[i - 1]) / len) } else { a }
}

/// First point at least `reach` after `i`, or the last one.
fn ahead(pts: &[Point], i: usize, reach: f64) -> Point {
    pts[i..].iter().copied().find(|p| p.distance(pts[i]) >= reach).unwrap_or(pts[pts.len() - 1])
}

fn behind(pts: &[Point], i: usize, reach: f64, from: Point) -> Point {
    pts[..i].iter().rev().copied().find(|p| p.distance(from) >= reach).unwrap_or(pts[0])
}

/// Direction at the start of a span: the chord over half the reach, straightened a little by what
/// follows, because a chord lags behind the tangent of a curve.
fn heading(span: &[Point], reach: f64) -> Vec2 {
    let near = unit(ahead(span, 0, reach * 0.5) - span[0]);
    let far = unit(ahead(span, 0, reach) - span[0]);
    let v = near * 2.0 - far;
    if v.hypot() > 0.1 { unit(v) } else { near }
}

fn heading_back(span: &[Point], reach: f64) -> Vec2 {
    let back: Vec<Point> = span.iter().rev().copied().take(400).collect();
    -heading(&back, reach)
}

fn unit(v: Vec2) -> Vec2 {
    let l = v.hypot();
    if l > 1e-12 { v / l } else { Vec2::ZERO }
}

struct Builder {
    nodes: Vec<Node>,
}

impl Builder {
    fn new(start: Point) -> Builder {
        Builder { nodes: vec![Node { at: (start.x, start.y), ..Default::default() }] }
    }

    fn curve(&mut self, a: Vec2, b: Vec2, to: Point) {
        if let Some(n) = self.nodes.last_mut() {
            n.after = (a.x, a.y);
        }
        self.nodes.push(Node { at: (to.x, to.y), before: (b.x, b.y), after: (0.0, 0.0), smooth: true });
    }

    /// The node just added is a corner.
    fn corner(&mut self) {
        if let Some(n) = self.nodes.last_mut() {
            n.smooth = false;
        }
    }

    /// Curves through `pts`, leaving in direction `from` and arriving against direction `to`.
    fn span(&mut self, pts: &[Point], from: Vec2, to: Vec2, tolerance: f64) {
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        let off = |p: &Point| distance_to_line(*p, a, b);
        if pts.len() == 2 || (a.distance(b) > 1e-9 && pts.iter().map(off).fold(0.0, f64::max) <= tolerance * 0.8) {
            self.curve(Vec2::ZERO, Vec2::ZERO, b);
            return;
        }
        let mut u = chord_parameters(pts);
        let mut best = bezier(pts, &u, from, to);
        let (mut err, mut worst) = largest_error(pts, &u, &best);
        for _ in 0..6 {
            if err <= tolerance || err > tolerance * 12.0 {
                break;
            }
            improve(pts, &mut u, &best);
            best = bezier(pts, &u, from, to);
            (err, worst) = largest_error(pts, &u, &best);
        }
        if err <= tolerance {
            self.curve(best[1] - best[0], best[2] - best[3], b);
            return;
        }
        // Keeping away from the ends bounds the depth of the recursion.
        let n = pts.len();
        let edge = (n / 8).max(1);
        let split = worst.clamp(edge, n - 1 - edge);
        let k = (n / 12).clamp(1, 6).min(split).min(n - 1 - split);
        let mut dir = unit(pts[split + k] - pts[split - k]);
        if dir == Vec2::ZERO {
            dir = unit(b - a);
        }
        self.span(&pts[..=split], from, -dir, tolerance);
        self.span(&pts[split..], dir, to, tolerance);
    }
}

fn distance_to_line(p: Point, a: Point, b: Point) -> f64 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.hypot2().max(1e-18)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

fn chord_parameters(pts: &[Point]) -> Vec<f64> {
    let s = arc_lengths(pts, false);
    let total = s[s.len() - 1].max(1e-12);
    s.iter().map(|v| v / total).collect()
}

fn eval(c: &[Point; 4], t: f64) -> Point {
    let s = 1.0 - t;
    let v = c[0].to_vec2() * (s * s * s) + c[1].to_vec2() * (3.0 * s * s * t) + c[2].to_vec2() * (3.0 * s * t * t) + c[3].to_vec2() * (t * t * t);
    v.to_point()
}

/// Least-squares cubic with given end directions.
fn bezier(pts: &[Point], u: &[f64], from: Vec2, to: Vec2) -> [Point; 4] {
    let (p0, p3) = (pts[0], pts[pts.len() - 1]);
    let (mut c00, mut c01, mut c11, mut x0, mut x1) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (p, &t) in pts.iter().zip(u) {
        let s = 1.0 - t;
        let (b1, b2) = (3.0 * s * s * t, 3.0 * s * t * t);
        let (a0, a1) = (from * b1, to * b2);
        c00 += a0.dot(a0);
        c01 += a0.dot(a1);
        c11 += a1.dot(a1);
        let rest = *p - eval(&[p0, p0, p3, p3], t);
        x0 += a0.dot(rest);
        x1 += a1.dot(rest);
    }
    let chord = p0.distance(p3);
    let det = c00 * c11 - c01 * c01;
    let (mut l, mut r) = if det.abs() > 1e-12 { ((x0 * c11 - x1 * c01) / det, (c00 * x1 - c01 * x0) / det) } else { (0.0, 0.0) };
    let length: f64 = arc_lengths(pts, false).last().copied().unwrap_or(chord);
    // Wild solutions make loops; the usual third of the way is always sane.
    let sane = (chord * 1e-3)..=(length * 1.5).max(chord);
    if !sane.contains(&l) || !sane.contains(&r) {
        (l, r) = (length / 3.0, length / 3.0);
    }
    [p0, p0 + from * l, p3 + to * r, p3]
}

fn largest_error(pts: &[Point], u: &[f64], c: &[Point; 4]) -> (f64, usize) {
    let mut worst = (0.0, pts.len() / 2);
    for (i, (p, &t)) in pts.iter().zip(u).enumerate() {
        let d = eval(c, t).distance(*p);
        if d > worst.0 {
            worst = (d, i);
        }
    }
    worst
}

/// One Newton step towards the nearest point of the curve for every point.
fn improve(pts: &[Point], u: &mut [f64], c: &[Point; 4]) {
    let d = |i: usize| (c[i + 1] - c[i]) * 3.0;
    let (d0, d1, d2) = (d(0), d(1), d(2));
    for (p, t) in pts.iter().zip(u.iter_mut()) {
        let s = 1.0 - *t;
        let off = eval(c, *t) - *p;
        let first = d0 * (s * s) + d1 * (2.0 * s * *t) + d2 * (*t * *t);
        let second = (d1 - d0) * (2.0 * s) + (d2 - d1) * (2.0 * *t);
        let slope = first.dot(first) + off.dot(second);
        if slope.abs() > 1e-12 {
            *t = (*t - off.dot(first) / slope).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::contour_path;
    use kurbo::Shape as _;

    const FINE: Fit = Fit { tolerance: 0.5, corner: 40.0, reach: 6.0 };

    fn circle(n: usize) -> Vec<Point> {
        (0..n).map(|i| std::f64::consts::TAU * i as f64 / n as f64).map(|a| Point::new(100.0 * a.cos(), 100.0 * a.sin())).collect()
    }

    #[test]
    fn a_circle_needs_few_nodes_and_has_no_corner() {
        let c = fit(&circle(300), true, &FINE);
        assert!((3..=8).contains(&c.nodes.len()), "{}", c.nodes.len());
        assert!(c.nodes.iter().all(|n| n.smooth));
        let area = contour_path(&c).area().abs();
        assert!((area / (std::f64::consts::PI * 1e4) - 1.0).abs() < 0.01, "{area}");
    }

    #[test]
    fn a_square_keeps_its_corners() {
        let side = |a: Point, b: Point| (0..50).map(move |i| a.lerp(b, i as f64 / 50.0));
        let c: Vec<Point> = [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)].map(Point::from).to_vec();
        let pts: Vec<Point> = (0..4).flat_map(|i| side(c[i], c[(i + 1) % 4])).collect();
        let f = fit(&pts, true, &FINE);
        assert_eq!(f.nodes.len(), 4);
        assert!(f.nodes.iter().all(|n| !n.smooth && n.after == (0.0, 0.0)));
    }

    #[test]
    fn jitter_is_smoothed_away() {
        let mut rng = crate::Rng::new(1);
        let pts: Vec<Point> = (0..200).map(|i| Point::new(i as f64 * 2.0, 40.0 * (i as f64 / 30.0).sin() + rng.range(-0.6, 0.6))).collect();
        let c = fit(&pts, false, &Fit { tolerance: 2.0, corner: 60.0, reach: 20.0 });
        assert!(c.nodes.len() < 12 && !c.closed, "{}", c.nodes.len());
        assert_eq!((c.nodes[0].at, c.nodes[c.nodes.len() - 1].at.0), ((pts[0].x, pts[0].y), 398.0));
    }

    #[test]
    fn nonsense_is_harmless() {
        let p = |x: f64, y: f64| Point::new(x, y);
        for pts in [vec![], vec![p(1.0, 1.0)], vec![p(1.0, 1.0); 9], vec![p(f64::NAN, 0.0), p(1.0, 1.0)], vec![p(0.0, 0.0), p(1.0, 0.0), p(0.0, 0.0), p(1.0, 0.0)]] {
            for closed in [true, false] {
                let c = fit(&pts, closed, &FINE);
                assert!(c.nodes.iter().all(|n| n.at.0.is_finite() && n.after.0.is_finite() && n.before.1.is_finite()));
            }
        }
    }
}
