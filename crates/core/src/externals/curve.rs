//! Curves with a direction: ornament is designed along a straight strip and bent along these.

use kurbo::{Affine, BezPath, CubicBez, ParamCurve, PathEl, PathSeg, Point, Rect, Shape, Vec2};

/// A curve sampled at equal steps of arc length.
#[derive(Clone, Debug)]
pub struct Spine {
    pts: Vec<Point>,
    pub len: f64,
}

const SAMPLES: usize = 96;

impl Spine {
    /// Resamples a polyline evenly. Needs at least one point.
    pub fn from_points(raw: &[Point]) -> Spine {
        let mut cum = vec![0.0];
        for w in raw.windows(2) {
            cum.push(cum[cum.len() - 1] + w[0].distance(w[1]));
        }
        let len = cum[cum.len() - 1].max(1e-6);
        let mut pts = Vec::with_capacity(SAMPLES + 1);
        let mut i = 0;
        for k in 0..=SAMPLES {
            let s = len * k as f64 / SAMPLES as f64;
            while i + 2 < cum.len() && cum[i + 1] < s {
                i += 1;
            }
            let (a, b) = (raw[i], raw[(i + 1).min(raw.len() - 1)]);
            let span = cum.get(i + 1).map_or(0.0, |c| c - cum[i]);
            pts.push(a.lerp(b, if span > 1e-9 { ((s - cum[i]) / span).clamp(0.0, 1.0) } else { 0.0 }));
        }
        Spine { pts, len }
    }

    pub fn from_path(p: &BezPath) -> Spine {
        let mut raw = vec![];
        for seg in p.segments() {
            let n = if matches!(seg, PathSeg::Line(_)) { 1 } else { 40 };
            if raw.is_empty() {
                raw.push(seg.eval(0.0));
            }
            raw.extend((1..=n).map(|i| seg.eval(i as f64 / n as f64)));
        }
        if raw.is_empty() {
            raw.push(Point::ORIGIN);
        }
        Spine::from_points(&raw)
    }

    /// Smooth curve through points.
    pub fn through(points: &[Point]) -> Spine {
        Spine::from_path(&smooth(points, false))
    }

    /// Grows from `start` towards `heading` (degrees, 0 = right, 90 = down). `turn` lists how
    /// sharply the curve bends, in degrees per whole length, at evenly spaced stations; values in
    /// between are interpolated, which gives the spirals of real scrollwork.
    pub fn grow(start: Point, heading: f64, len: f64, turn: &[f64]) -> Spine {
        let n = 160;
        let mut raw = vec![start];
        let mut a = heading;
        let mut p = start;
        for i in 0..n {
            let t = (i as f64 + 0.5) / n as f64 * (turn.len().max(2) - 1) as f64;
            let k = (t.floor() as usize).min(turn.len().max(2) - 2);
            let at = |i: usize| turn.get(i).copied().unwrap_or(0.0);
            a += (at(k) + (at(k + 1) - at(k)) * (t - k as f64)) / n as f64;
            p += Vec2::from_angle(a.to_radians()) * (len / n as f64);
            raw.push(p);
        }
        Spine::from_points(&raw)
    }

    /// Point and unit tangent at a fraction of the length; continues straight beyond the ends.
    pub fn at(&self, u: f64) -> (Point, Vec2) {
        let n = self.pts.len() - 1;
        let x = u * n as f64;
        let i = x.floor().clamp(0.0, n as f64 - 1.0) as usize;
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        let dir = |i: usize| {
            let v = self.pts[(i + 1).min(n)] - self.pts[i.saturating_sub(1)];
            if v.hypot() > 1e-9 { v.normalize() } else { Vec2::new(1.0, 0.0) }
        };
        let f = x - i as f64;
        let t = dir(i).lerp(dir(i + 1), f.clamp(0.0, 1.0));
        let t = if t.hypot() > 1e-9 { t.normalize() } else { Vec2::new(1.0, 0.0) };
        let p = if f < 0.0 {
            a + t * (f * self.len / n as f64)
        } else if f > 1.0 {
            b + t * ((f - 1.0) * self.len / n as f64)
        } else {
            a.lerp(b, f)
        };
        (p, t)
    }

    pub fn point(&self, u: f64) -> Point {
        self.at(u).0
    }

    /// Direction in degrees at a fraction of the length.
    pub fn heading(&self, u: f64) -> f64 {
        self.at(u).1.atan2().to_degrees()
    }

    /// `u` along, `v` across in user units; positive `v` is to the right of the direction of travel.
    pub fn map(&self, u: f64, v: f64) -> Point {
        let (p, t) = self.at(u);
        p + Vec2::new(-t.y, t.x) * v
    }

    /// Bends a path given in strip coordinates (x = fraction of length, y = across × `width`).
    pub fn warp(&self, p: &BezPath, width: f64) -> BezPath {
        warp(p, 0.06, |q| self.map(q.x, q.y * width))
    }

    /// Transform that puts the origin at `u` with x along the curve.
    pub fn frame(&self, u: f64) -> Affine {
        let (p, t) = self.at(u);
        Affine::translate(p.to_vec2()) * Affine::rotate(t.atan2())
    }

    pub fn path(&self) -> BezPath {
        self.part(0.0, 1.0, 0.0)
    }

    /// The stretch from `a` to `b`, moved `v` to the right.
    pub fn part(&self, a: f64, b: f64, v: f64) -> BezPath {
        let n = (((b - a).abs() * 28.0).ceil() as usize).max(3);
        let pts: Vec<Point> = (0..=n).map(|i| self.map(a + (b - a) * i as f64 / n as f64, v)).collect();
        smooth(&pts, false)
    }

    /// Closed band between two offsets.
    pub fn band(&self, a: f64, b: f64, v0: f64, v1: f64) -> BezPath {
        join(self.part(a, b, v0), self.part(b, a, v1))
    }

    pub fn moved(&self, a: Affine) -> Spine {
        let pts: Vec<Point> = self.pts.iter().map(|p| a * *p).collect();
        Spine::from_points(&pts)
    }
}

/// First path, a line to the start of the second, second path, closed.
pub fn join(mut a: BezPath, b: BezPath) -> BezPath {
    append(&mut a, &b);
    a.close_path();
    a
}

/// Continues `a` with `b`, connecting with a line.
pub fn append(a: &mut BezPath, b: &BezPath) {
    for el in b.elements() {
        match *el {
            PathEl::MoveTo(p) if !a.elements().is_empty() => a.line_to(p),
            el => a.push(el),
        }
    }
}

/// Catmull-Rom curve through points.
pub fn smooth(pts: &[Point], closed: bool) -> BezPath {
    let n = pts.len();
    let mut p = BezPath::new();
    if n == 0 {
        return p;
    }
    p.move_to(pts[0]);
    let at = |i: isize| -> Point {
        if closed { pts[i.rem_euclid(n as isize) as usize] } else { pts[i.clamp(0, n as isize - 1) as usize] }
    };
    for i in 0..(if closed { n } else { n - 1 }) as isize {
        let (a, b) = (at(i), at(i + 1));
        p.curve_to(a + (b - at(i - 1)) / 6.0, b - (at(i + 2) - a) / 6.0, b);
    }
    if closed {
        p.close_path();
    }
    p
}

/// Moves every point through `f`, first cutting segments so that none spans more than `step` in x.
pub fn warp(p: &BezPath, step: f64, f: impl Fn(Point) -> Point) -> BezPath {
    let mut out = BezPath::new();
    let mut start = Point::ORIGIN;
    let mut cur = Point::ORIGIN;
    let cubic = |out: &mut BezPath, c: CubicBez| {
        let b = c.bounding_box();
        let n = ((b.width() / step.max(1e-9)).ceil()).clamp(1.0, 40.0) as usize;
        for i in 0..n {
            let s = c.subsegment(i as f64 / n as f64..(i + 1) as f64 / n as f64);
            out.curve_to(f(s.p1), f(s.p2), f(s.p3));
        }
    };
    let line = |a: Point, b: Point| CubicBez::new(a, a.lerp(b, 1.0 / 3.0), a.lerp(b, 2.0 / 3.0), b);
    for el in p.elements() {
        match *el {
            PathEl::MoveTo(a) => {
                out.move_to(f(a));
                (start, cur) = (a, a);
            }
            PathEl::LineTo(b) => {
                cubic(&mut out, line(cur, b));
                cur = b;
            }
            PathEl::QuadTo(a, b) => {
                cubic(&mut out, kurbo::QuadBez::new(cur, a, b).raise());
                cur = b;
            }
            PathEl::CurveTo(a, b, c) => {
                cubic(&mut out, CubicBez::new(cur, a, b, c));
                cur = c;
            }
            PathEl::ClosePath => {
                if cur.distance(start) > 1e-9 {
                    cubic(&mut out, line(cur, start));
                }
                out.close_path();
                cur = start;
            }
        }
    }
    out
}

/// A stroke that swells in the middle and ends in points: a pen line along the cubic a-b-c-d.
pub fn sliver(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64), w: f64) -> BezPath {
    let (a, b, c, d) = (Point::from(a), Point::from(b), Point::from(c), Point::from(d));
    let t = d - a;
    let n = if t.hypot() > 1e-9 { Vec2::new(-t.y, t.x).normalize() * (w * 0.67) } else { Vec2::ZERO };
    let mut p = BezPath::new();
    p.move_to(a);
    p.curve_to(b + n, c + n, d);
    p.curve_to(c - n, b - n, a);
    p.close_path();
    p
}

/// Parses path data written in this module's art; mistakes show up as missing art, not panics.
pub fn pd(s: &str) -> BezPath {
    crate::svg::parse_d(s)
}

pub fn mirror(p: &BezPath) -> BezPath {
    Affine::scale_non_uniform(-1.0, 1.0) * p.clone()
}

/// Closes a half outline (drawn from the axis x = 0 round to the axis again) with its mirror image.
pub fn sym(half: &str) -> BezPath {
    let h = pd(half);
    let back = mirror(&h).reverse_subpaths();
    join(h, back)
}

/// Both a path and its mirror image.
pub fn both(p: &BezPath) -> BezPath {
    let mut q = p.clone();
    q.extend(mirror(p).iter());
    q
}

pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    Rect::new(x0, y0, x1, y1).to_path(0.01)
}

pub fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> BezPath {
    kurbo::Ellipse::new((cx, cy), (rx, ry), 0.0).to_path(0.01)
}

pub fn circle(cx: f64, cy: f64, r: f64) -> BezPath {
    ellipse(cx, cy, r, r)
}

impl Spine {
    /// Closed shape around the spine whose half width at each fraction is `w(u)`.
    pub fn swell(&self, w: impl Fn(f64) -> f64) -> BezPath {
        let n = 26;
        let side = |sign: f64| -> Vec<Point> {
            (0..=n).map(|i| i as f64 / n as f64).map(|u| self.map(u, sign * w(u))).collect()
        };
        let back: Vec<Point> = side(1.0).into_iter().rev().collect();
        join(smooth(&side(-1.0), false), smooth(&back, false))
    }
}

/// Smooth closed curve around a field at a distance of at least about `gap`. Points run clockwise
/// from the bottom centre.
pub fn ring_around(g: &crate::geom::Geom, gap: f64) -> Vec<Point> {
    const N: usize = 180;
    let c = g.rect.center();
    // Notches are bridged, and both sides are treated alike.
    let hull = hull(g.polys.iter().flatten().flat_map(|p| [*p, Point::new(2.0 * c.x - p.x, p.y)]).collect());
    let far = |a: f64| -> f64 {
        let dir = Vec2::from_angle(a);
        let mut best: f64 = 0.0;
        for i in 0..hull.len() {
            let (a, b) = (hull[i] - c, hull[(i + 1) % hull.len()] - c);
            let e = b - a;
            let den = dir.cross(e);
            if den.abs() > 1e-9 {
                let (t, s) = (a.cross(e) / den, a.cross(dir) / den);
                if (0.0..=1.0).contains(&s) {
                    best = best.max(t);
                }
            }
        }
        best
    };
    let step = std::f64::consts::TAU / N as f64;
    let angle = |i: usize| std::f64::consts::FRAC_PI_2 + step * i as f64;
    let raw: Vec<f64> = (0..N).map(|i| far(angle(i))).collect();
    let mut r = raw.clone();
    for _ in 0..3 {
        r = (0..N).map(|i| {
            let (mut sum, mut total) = (0.0, 0.0);
            for k in -9i32..=9 {
                let w = (-(k * k) as f64 / 34.0).exp();
                sum += w * r[(i as i32 + k).rem_euclid(N as i32) as usize];
                total += w;
            }
            sum / total
        }).collect();
    }
    // Smoothing cuts corners: grow until every point clears the field again.
    let short = (0..N).map(|i| (raw[i] + 0.7 * gap) / r[i].max(1e-6)).fold(1.0, f64::max);
    (0..N).map(|i| c + Vec2::from_angle(angle(i)) * (r[i] * short).max(raw[i] + gap)).collect()
}

/// Convex hull, by monotone chain.
fn hull(mut pts: Vec<Point>) -> Vec<Point> {
    pts.retain(|p| p.is_finite());
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let chain = |pts: &mut dyn Iterator<Item = Point>| {
        let mut h: Vec<Point> = vec![];
        for p in pts {
            while h.len() > 1 && (h[h.len() - 1] - h[h.len() - 2]).cross(p - h[h.len() - 1]) <= 0.0 {
                h.pop();
            }
            h.push(p);
        }
        h.pop();
        h
    };
    let mut lower = chain(&mut pts.iter().copied());
    lower.extend(chain(&mut pts.iter().rev().copied()));
    lower
}
