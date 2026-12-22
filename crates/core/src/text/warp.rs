//! Bending set lines along curves and into envelopes.

use super::shape::Unit;
use kurbo::{Affine, BezPath, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathEl, PathSeg, Point, Rect, Vec2};
use std::f64::consts::{PI, TAU};

/// A curve to write on: distance along it to position and unit tangent.
pub(super) type Rail<'a> = &'a dyn Fn(f64) -> (Point, Vec2);

/// Places letters on a rail: x 0 of their line at distance `start`.
///
/// Separate letters turn rigidly, as an engraver would set them. Connected ones bend, or the
/// joins would crack open.
pub(super) fn on_rail(units: &[Unit], rail: Rail, start: f64) -> Vec<BezPath> {
    units
        .iter()
        .map(|u| {
            if u.joined {
                return warp(&u.path, &|p| {
                    let (at, t) = rail(start + p.x);
                    at + Vec2::new(-t.y, t.x) * p.y
                });
            }
            let middle = u.x + u.advance / 2.0;
            let (at, t) = rail(start + middle);
            Affine::new([t.x, t.y, -t.y, t.x, at.x, at.y]) * Affine::translate((-middle, 0.0)) * u.path.clone()
        })
        .collect()
}

/// Rail on a circle around `c`: distances are measured at radius `measure`, from the top going
/// clockwise (`top`) or from the bottom going anticlockwise, so letters stay upright.
pub(super) fn circle(c: Point, radius: f64, measure: f64, top: bool) -> impl Fn(f64) -> (Point, Vec2) {
    let side = if top { -1.0 } else { 1.0 };
    move |s| {
        let (sin, cos) = (s / measure).sin_cos();
        (c + Vec2::new(radius * sin, side * radius * cos), Vec2::new(cos, -side * sin))
    }
}

/// Any path as a rail, measured by arc length.
pub(super) struct Track {
    /// Distance, position, unit tangent; distances never decrease.
    points: Vec<(f64, Point, Vec2)>,
    closed: bool,
}

impl Track {
    /// Uses the first subpath. Letters reach from `foot` to `head` above it; distances are
    /// measured between the parallel curves there, nearer to the shorter one, so that letters
    /// touch neither at their feet on hills nor at their heads in valleys.
    pub fn new(path: &BezPath, foot: f64, head: f64) -> Track {
        let mut points: Vec<(f64, Point, Vec2)> = vec![];
        let raised = |p: Point, t: Vec2, by: f64| p + Vec2::new(t.y, -t.x) * by;
        let mut s = 0.0;
        for seg in first_subpath(path).segments() {
            let steps = if matches!(seg, PathSeg::Line(_)) { 1 } else { 24 };
            for i in 0..=steps {
                let t = f64::from(i) / f64::from(steps);
                let (p, Some(dir)) = (seg.eval(t), tangent(&seg, t)) else { continue };
                if let Some(&(_, q, d)) = points.last() {
                    // Negative on the inside of a tight bend, where the parallel curve runs back.
                    let step = |by: f64| {
                        let v = raised(p, dir, by) - raised(q, d, by);
                        v.hypot().copysign(v.dot(dir))
                    };
                    let (a, b) = (step(foot), step(head));
                    s += a.min(b) * 0.7 + a.max(b) * 0.3;
                }
                let so_far = points.last().map_or(0.0, |l| l.0);
                points.push((s.max(so_far), p, dir));
            }
        }
        if points.is_empty() {
            points.push((0.0, Point::ORIGIN, Vec2::new(1.0, 0.0)));
        }
        let closed = matches!(path.elements().last(), Some(PathEl::ClosePath));
        Track { points, closed }
    }

    pub fn length(&self) -> f64 {
        self.points[self.points.len() - 1].0
    }

    /// Beyond the ends, open paths go straight on and closed ones go round again.
    pub fn at(&self, s: f64) -> (Point, Vec2) {
        let len = self.length();
        let s = if self.closed && len > 0.0 { s.rem_euclid(len) } else { s };
        let i = self.points.partition_point(|p| p.0 < s);
        if i == 0 || i == self.points.len() {
            let (s0, p, t) = self.points[i.min(self.points.len() - 1)];
            return (p + t * (s - s0), t);
        }
        let ((s0, p, t), (s1, q, u)) = (self.points[i - 1], self.points[i]);
        let k = (s - s0) / (s1 - s0).max(1e-9);
        let dir = t.lerp(u, k);
        (p.lerp(q, k), if dir.hypot() > 1e-6 { dir.normalize() } else { t })
    }
}

fn first_subpath(path: &BezPath) -> BezPath {
    let mut n = 0;
    path.iter()
        .take_while(|e| {
            n += usize::from(matches!(e, PathEl::MoveTo(_)));
            n < 2
        })
        .collect()
}

fn tangent(seg: &PathSeg, t: f64) -> Option<Vec2> {
    // Handles of zero length have no direction at the very end; look just inside instead.
    [t, t.clamp(0.02, 0.98)].iter().find_map(|&t| {
        let v = match seg {
            PathSeg::Line(l) => l.p1 - l.p0,
            PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
            PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
        };
        (v.hypot() > 1e-6 && v.is_finite()).then(|| v.normalize())
    })
}

/// Maps an outline through a smooth deformation, keeping smooth joins smooth.
pub(super) fn warp(path: &BezPath, map: &dyn Fn(Point) -> Point) -> BezPath {
    let mut out = BezPath::new();
    let push = |out: &mut BezPath, seg: PathSeg| {
        let c = seg.to_cubic();
        // The deformation's derivative carries each handle along with its end point.
        let carry = |p: Point, handle: Vec2| {
            let e = 1e-3;
            map(p) + (map(p + handle * e) - map(p)) / e
        };
        out.curve_to(carry(c.p0, c.p1 - c.p0), carry(c.p3, c.p2 - c.p3), map(c.p3));
    };
    let mut start = Point::ORIGIN;
    let mut last = Point::ORIGIN;
    for el in path.elements() {
        let seg = match *el {
            PathEl::MoveTo(p) => {
                out.move_to(map(p));
                start = p;
                last = p;
                continue;
            }
            PathEl::LineTo(p) => PathSeg::Line(kurbo::Line::new(last, p)),
            PathEl::QuadTo(a, p) => PathSeg::Quad(kurbo::QuadBez::new(last, a, p)),
            PathEl::CurveTo(a, b, p) => PathSeg::Cubic(kurbo::CubicBez::new(last, a, b, p)),
            PathEl::ClosePath => {
                // The closing edge bends like any other.
                if start.distance(last) > 1e-6 {
                    split(PathSeg::Line(kurbo::Line::new(last, start)), 4).for_each(|s| push(&mut out, s));
                }
                out.close_path();
                last = start;
                continue;
            }
        };
        let pieces = if seg.arclen(1.0) > 1e-6 { 4 } else { 1 };
        split(seg, pieces).for_each(|s| push(&mut out, s));
        last = seg.end();
    }
    out
}

fn split(seg: PathSeg, n: u32) -> impl Iterator<Item = PathSeg> {
    (0..n).map(move |i| seg.subsegment(f64::from(i) / f64::from(n)..f64::from(i + 1) / f64::from(n)))
}

/// Deformations of a whole block of text by path id; `None` for ids that are not envelopes.
/// `area` is the block's box, centred on x 0; `bend` is -1 to 1.
pub(super) fn envelope(id: &str, area: Rect, bend: f64) -> Option<Box<dyn Fn(Point) -> Point>> {
    let half = (area.width() / 2.0).max(1e-6);
    let (top, bottom) = (area.y0, area.y1);
    let mid = (top + bottom) / 2.0;
    let height = (bottom - top).max(1e-6);
    // Heights are scaled around `anchor` by a factor running from the ends to the middle.
    let swell = move |anchor: f64, ends: f64, middle: f64, profile: fn(f64) -> f64| -> Box<dyn Fn(Point) -> Point> {
        Box::new(move |p| {
            let k = ends + (middle - ends) * profile((p.x / half).clamp(-1.0, 1.0));
            Point::new(p.x, anchor + (p.y - anchor) * k)
        })
    };
    let dome = |u: f64| 1.0 - u * u;
    let b = bend;
    Some(match id {
        "bulge" => swell(mid, 1.0 - 0.45 * b, 1.0 + 0.9 * b, dome),
        "pinch" => swell(mid, 1.0 + 0.9 * b, 1.0 - 0.45 * b, dome),
        "dome" => swell(bottom, 1.0 - 0.3 * b, 1.0 + 1.3 * b, dome),
        "bowl" => swell(top, 1.0 - 0.3 * b, 1.0 + 1.3 * b, dome),
        // Slightly rounded at the ridge so that a letter there does not get a crease.
        "diamond" => swell(mid, 1.0 - 0.6 * b, 1.0 + 1.2 * b, |u| 1.0 - ((u * u + 0.004).sqrt() - 0.063) / 0.939),
        "rise" => {
            let slope = (b * PI / 4.0).tan();
            Box::new(move |p| Point::new(p.x, p.y - p.x * slope))
        }
        "arch" => Box::new(move |p| Point::new(p.x, p.y - b * half * 0.8 * dome(p.x / half))),
        "valley" => Box::new(move |p| Point::new(p.x, p.y + b * half * 0.8 * dome(p.x / half))),
        "flag" => {
            // Cloth in the wind: one and a quarter waves, calmer near the pole.
            let sway = b * (0.12 * half + 0.25 * height);
            Box::new(move |p| {
                let u = (p.x / half + 1.0) / 2.0;
                Point::new(p.x, p.y + sway * (0.45 + 0.55 * u) * (TAU * 1.25 * u).sin())
            })
        }
        "perspective" => {
            let k = 0.4 * b / half;
            Box::new(move |p| {
                let w = (1.0 + k * p.x).max(0.2);
                Point::new(p.x / w, mid + (p.y - mid) / w)
            })
        }
        "receding" => {
            // How much narrower the far edge is; less on long lines, whose ends would lie flat.
            let narrower = 0.4 * b * (2.5 * height / half).min(1.0);
            let far = 1.0 / (1.0 - narrower);
            Box::new(move |p| {
                let w = (1.0 + (far - 1.0) * (bottom - p.y) / height).max(0.2);
                Point::new(p.x / w, bottom + (p.y - bottom) / w * far)
            })
        }
        _ => return None,
    })
}
