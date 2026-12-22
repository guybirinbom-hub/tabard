//! Geometry of a field: its outline plus measurements that divisions, ordinaries and charge
//! arrangements need.

use kurbo::common::{solve_cubic, solve_quadratic};
use kurbo::{Affine, BezPath, ParamCurve, ParamCurveExtrema, PathEl, PathSeg, Point, Rect, Shape};

/// Size of the shorter side of a top-level field, in SVG user units.
pub const UNIT: f64 = 1000.0;

/// Nothing that can be seen lies further out than this.
const MOST: f64 = 1e8;

/// Outline of a field (or of one region of a divided field) with derived measurements.
#[derive(Clone, Debug)]
pub struct Geom {
    pub path: BezPath,
    /// Bounding box of `path`.
    pub rect: Rect,
    /// Where a single central charge looks centred: the box centre for flags, somewhat higher for
    /// shields that taper towards the base. Crosses, saltires and per-cross divisions meet here.
    pub center: Point,
    /// Shorter side of `rect`; sizes are fractions of this.
    pub unit: f64,
    /// `path` flattened to closed polygons, for measuring.
    pub polys: Vec<Vec<Point>>,
}

impl Geom {
    pub fn new(path: BezPath, center: Option<Point>) -> Geom {
        let rect = path.bounding_box();
        let polys = flatten(&path, 0.5);
        Geom { center: center.unwrap_or(rect.center()), unit: rect.width().min(rect.height()).max(1e-6), rect, path, polys }
    }

    pub fn rect(r: Rect) -> Geom {
        Geom::new(r.to_path(0.1), None)
    }

    /// Point at fractions of the bounding box.
    pub fn at(&self, fx: f64, fy: f64) -> Point {
        Point::new(self.rect.x0 + self.rect.width() * fx, self.rect.y0 + self.rect.height() * fy)
    }

    /// Bounding box grown by 10% of its larger side. Regions that reach the field's edge should
    /// extend to here so that no hairline shows; the renderer clips them to the outline.
    pub fn over(&self) -> Rect {
        let m = self.rect.width().max(self.rect.height()) * 0.1;
        self.rect.inflate(m, m)
    }

    /// Leftmost and rightmost x inside the outline at height `y`.
    pub fn span_at_y(&self, y: f64) -> Option<(f64, f64)> {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for p in &self.polys {
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.y <= y) != (b.y <= y) {
                    let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
                    lo = lo.min(x);
                    hi = hi.max(x);
                }
            }
        }
        (lo < hi).then_some((lo, hi))
    }

    /// Topmost and bottommost y inside the outline at `x`.
    pub fn span_at_x(&self, x: f64) -> Option<(f64, f64)> {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for p in &self.polys {
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.x <= x) != (b.x <= x) {
                    let y = a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x);
                    lo = lo.min(y);
                    hi = hi.max(y);
                }
            }
        }
        (lo < hi).then_some((lo, hi))
    }

    pub fn contains(&self, p: Point) -> bool {
        self.path.winding(p) != 0
    }

    pub fn transformed(&self, a: Affine) -> Geom {
        Geom::new(a * self.path.clone(), Some(a * self.center))
    }
}

/// Tells whether points lie inside an outline, for asking many times: much faster than
/// [`Shape::winding`], since whatever can be worked out once is.
#[derive(Clone, Debug)]
pub struct Inside {
    /// Pieces that only rise or only fall, with the box around their control points.
    pieces: Vec<(PathSeg, Rect)>,
}

impl Inside {
    pub fn of(path: &BezPath) -> Inside {
        let parts = |s: PathSeg| s.extrema_ranges().into_iter().map(move |r| s.subsegment(r));
        let boxed = |s: PathSeg| {
            let ends = Rect::from_points(s.start(), s.end());
            let all = match s {
                PathSeg::Line(_) => ends,
                PathSeg::Quad(q) => ends.union_pt(q.p1),
                PathSeg::Cubic(c) => ends.union_pt(c.p1).union_pt(c.p2),
            };
            (s, Rect::new(all.x0, ends.y0, all.x1, ends.y1))
        };
        Inside { pieces: path.segments().flat_map(parts).map(boxed).collect() }
    }

    pub fn contains(&self, p: Point) -> bool {
        // The outline is counted that a line from the point to the left crosses.
        let crossed = self.pieces.iter().filter(|(_, b)| p.y >= b.y0 && p.y < b.y1 && p.x >= b.x0);
        let turns = |(s, b): &(PathSeg, Rect)| match p.x >= b.x1 || p.x >= x_at(s, p.y) {
            false => 0,
            true if s.end().y > s.start().y => -1,
            true => 1,
        };
        crossed.map(turns).sum::<i32>() != 0
    }
}

/// Where a piece that only rises or only falls passes a height. Worked out just as kurbo does it for
/// [`Shape::winding`], so that both always agree.
fn x_at(s: &PathSeg, y: f64) -> f64 {
    let (start, end) = (s.start(), s.end());
    let nearer = if (start.y - y).abs() <= (end.y - y).abs() { 0.0 } else { 1.0 };
    let valid = |t: &f64| (0.0..=1.0).contains(t);
    let t = match s {
        PathSeg::Line(_) => return start.x + (end.x - start.x) * (y - start.y) / (end.y - start.y),
        PathSeg::Quad(q) => solve_quadratic(start.y - y, 2.0 * (q.p1.y - start.y), end.y - 2.0 * q.p1.y + start.y).into_iter().find(valid),
        PathSeg::Cubic(c) => {
            let (p1, p2) = (c.p1, c.p2);
            let (a, b) = (end.y - 3.0 * p2.y + 3.0 * p1.y - start.y, 3.0 * (p2.y - 2.0 * p1.y + start.y));
            solve_cubic(start.y - y, 3.0 * (p1.y - start.y), b, a).into_iter().find(valid)
        }
    };
    s.eval(t.unwrap_or(nearer)).x
}

/// Flattens to closed polygons (without repeating the first point). An outline that is absurdly
/// large, which only a broken file can ask for, gives none: the curves would take endless pieces.
pub fn flatten(p: &BezPath, tolerance: f64) -> Vec<Vec<Point>> {
    let b = p.control_box();
    if ![b.x0, b.y0, b.x1, b.y1].iter().all(|v| v.abs() < MOST) {
        return vec![];
    }
    let mut out: Vec<Vec<Point>> = vec![];
    kurbo::flatten(p, tolerance, |el| match el {
        PathEl::MoveTo(a) => out.push(vec![a]),
        PathEl::LineTo(a) => {
            if let Some(l) = out.last_mut() {
                l.push(a)
            }
        }
        _ => {}
    });
    for poly in &mut out {
        while poly.len() > 1 && poly[0].distance(poly[poly.len() - 1]) < 1e-9 {
            poly.pop();
        }
    }
    out.retain(|p| p.len() > 2);
    out
}

/// Closed polygon path.
pub fn polygon(points: &[Point]) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in points.iter().enumerate() {
        if i == 0 { p.move_to(*q) } else { p.line_to(*q) }
    }
    if !points.is_empty() {
        p.close_path();
    }
    p
}

/// Polygon from coordinate pairs.
pub fn poly(points: &[(f64, f64)]) -> BezPath {
    polygon(&points.iter().map(|&(x, y)| Point::new(x, y)).collect::<Vec<_>>())
}

/// Regular star: `points` tips at radius `r`, notches at `r * inner`, first tip pointing up.
pub fn star(c: Point, r: f64, points: u32, inner: f64) -> BezPath {
    let n = points.clamp(2, 200) * 2;
    let v: Vec<Point> = (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / n as f64 - std::f64::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { r } else { r * inner };
            Point::new(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    polygon(&v)
}

/// Outline moved inwards (`by` > 0) or outwards (`by` < 0), as polygons.
pub fn inset(p: &BezPath, by: f64) -> BezPath {
    use i_overlay::mesh::float::outline::offset::OutlineOffset;
    use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};
    let polys = normalised(p);
    if polys.is_empty() {
        return BezPath::new();
    }
    let style = OutlineStyle::new(-by).line_join(LineJoin::Miter(0.6));
    from_shapes(&polys.outline(&style))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoolOp {
    Union,
    Intersect,
    /// First minus second.
    Subtract,
    Xor,
}

/// Boolean combination of two filled (non-zero) outlines, as polygons.
pub fn boolean(a: &BezPath, b: &BezPath, op: BoolOp) -> BezPath {
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::core::overlay_rule::OverlayRule;
    use i_overlay::float::single::SingleFloatOverlay;
    let rule = match op {
        BoolOp::Union => OverlayRule::Union,
        BoolOp::Intersect => OverlayRule::Intersect,
        BoolOp::Subtract => OverlayRule::Difference,
        BoolOp::Xor => OverlayRule::Xor,
    };
    from_shapes(&raw(a).overlay(&raw(b), rule, FillRule::NonZero))
}

fn raw(p: &BezPath) -> Vec<Vec<[f64; 2]>> {
    flatten(p, 0.3).iter().map(|c| c.iter().map(|q| [q.x, q.y]).collect()).collect()
}

/// Self-union: fixes winding so offsetting goes the right way.
fn normalised(p: &BezPath) -> Vec<Vec<Vec<[f64; 2]>>> {
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::float::simplify::SimplifyShape;
    raw(p).simplify_shape(FillRule::NonZero)
}

fn from_shapes(shapes: &[Vec<Vec<[f64; 2]>>]) -> BezPath {
    let mut out = BezPath::new();
    for c in shapes.iter().flatten() {
        let v: Vec<Point> = c.iter().map(|q| Point::new(q[0], q[1])).collect();
        out.extend(polygon(&v));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside_agrees_with_the_path() {
        for i in crate::shapes::ALL {
            let g = crate::shapes::geom(&crate::Shape::of(i.id));
            let inside = Inside::of(&g.path);
            let r = g.over();
            for k in 0..4000 {
                // Spread evenly, and never quite on a corner.
                let p = Point::new(r.x0 + r.width() * (k as f64 * 0.754877666).fract(), r.y0 + r.height() * (k as f64 * 0.569840291).fract());
                assert_eq!(inside.contains(p), g.contains(p), "{} at {p:?}", i.id);
            }
        }
    }

    #[test]
    fn inset_shrinks_and_grows() {
        let r = Rect::new(0.0, 0.0, 100.0, 60.0).to_path(0.1);
        let a = inset(&r, 10.0).bounding_box();
        assert!((a.width() - 80.0).abs() < 0.1 && (a.height() - 40.0).abs() < 0.1, "{a:?}");
        let b = inset(&r, -10.0).bounding_box();
        assert!((b.width() - 120.0).abs() < 0.1, "{b:?}");
    }

    #[test]
    fn subtract_leaves_the_rest() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0).to_path(0.1);
        let b = Rect::new(5.0, -1.0, 20.0, 20.0).to_path(0.1);
        assert!((boolean(&a, &b, BoolOp::Subtract).area().abs() - 50.0).abs() < 0.01);
    }

    #[test]
    fn spans() {
        let g = Geom::new(poly(&[(0.0, 0.0), (100.0, 0.0), (50.0, 100.0)]), None);
        let (a, b) = g.span_at_y(50.0).unwrap();
        assert!((a - 25.0).abs() < 0.1 && (b - 75.0).abs() < 0.1);
    }
}
