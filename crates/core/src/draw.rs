//! Freely drawn figures: outlines, editing, mirroring and combining.
//!
//! Figures live in a box from -0.5 to 0.5 (see [`Figure`]). Editors work on [`Contour`]s; any other
//! kind of figure can be turned into them with [`contours`].

use crate::fit::{fit, Fit};
use crate::geom::{boolean, flatten, BoolOp, Geom};
use crate::import::{Art, Paint, Piece};
use crate::model::{Contour, CustomArt, Drawing, Fill, Figure, Node, Tint, Transform};
use crate::render::figure_outline;
use kurbo::{Affine, BezPath, ParamCurve, ParamCurveNearest, PathEl, PathSeg, Point, Rect, Shape as _, Vec2};

/// Most nodes that are drawn, over all contours of a figure.
pub const MAX_NODES: usize = 5000;

fn point(p: (f64, f64)) -> Point {
    Point::new(p.0, p.1)
}

fn vec2(p: (f64, f64)) -> Vec2 {
    Vec2::new(p.0, p.1)
}

fn pair(v: Vec2) -> (f64, f64) {
    (v.x, v.y)
}

impl Node {
    pub fn corner(p: Point) -> Node {
        Node { at: (p.x, p.y), ..Default::default() }
    }

    /// Smooth node whose handles mirror each other.
    pub fn curve(p: Point, after: Vec2) -> Node {
        Node { at: (p.x, p.y), before: pair(-after), after: pair(after), smooth: true }
    }

    pub fn point(&self) -> Point {
        point(self.at)
    }

    pub fn map(&self, a: Affine) -> Node {
        let p = a * self.point();
        let v = |h: (f64, f64)| pair(a * (self.point() + vec2(h)) - p);
        Node { at: (p.x, p.y), before: v(self.before), after: v(self.after), smooth: self.smooth }
    }

    fn finite(&self) -> bool {
        [self.at, self.before, self.after].iter().all(|p| p.0.is_finite() && p.1.is_finite() && p.0.abs().max(p.1.abs()) < 1e6)
    }

    fn reversed(&self) -> Node {
        Node { before: self.after, after: self.before, ..*self }
    }
}

impl Contour {
    pub fn map(&self, a: Affine) -> Contour {
        Contour { nodes: self.nodes.iter().map(|n| n.map(a)).collect(), closed: self.closed }
    }

    /// The side from node `i` to the next one.
    pub fn side(&self, i: usize) -> Option<PathSeg> {
        let n = self.nodes.len();
        if i >= n || (i + 1 == n && !self.closed) || n < 2 {
            return None;
        }
        Some(side(&self.nodes[i], &self.nodes[(i + 1) % n]))
    }

    /// Nearest place on the outline: side, position along it 0..1, distance.
    pub fn nearest(&self, p: Point) -> Option<(usize, f64, f64)> {
        (0..self.nodes.len())
            .filter_map(|i| {
                let near = self.side(i)?.nearest(p, 1e-6);
                Some((i, near.t, near.distance_sq.sqrt()))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// Adds a node on side `i` without changing the shape; gives its index.
    pub fn insert(&mut self, i: usize, t: f64) -> Option<usize> {
        let seg = self.side(i)?;
        let next = (i + 1) % self.nodes.len();
        let node = match seg {
            PathSeg::Cubic(c) => {
                let (a, b) = (c.subsegment(0.0..t), c.subsegment(t..1.0));
                self.nodes[i].after = pair(a.p1 - a.p0);
                self.nodes[next].before = pair(b.p2 - b.p3);
                Node { at: (a.p3.x, a.p3.y), before: pair(a.p2 - a.p3), after: pair(b.p1 - b.p0), smooth: true }
            }
            s => Node::corner(s.eval(t)),
        };
        self.nodes.insert(i + 1, node);
        Some(i + 1)
    }

    /// Turns a corner into a smooth node, with handles that follow its neighbours, or back.
    pub fn toggle_smooth(&mut self, i: usize) {
        let n = self.nodes.len();
        let Some(node) = self.nodes.get(i).copied() else { return };
        let neighbour = |step: usize| (self.closed || (i + step < n + 1 && i + step > 0)).then(|| self.nodes[(i + n + step - 1) % n].point());
        let (prev, next) = (neighbour(0), neighbour(2));
        let new = if node.smooth || node.before != (0.0, 0.0) || node.after != (0.0, 0.0) {
            Node::corner(node.point())
        } else {
            let p = node.point();
            let (a, b) = (prev.unwrap_or(p), next.unwrap_or(p));
            let dir = b - a;
            let dir = if dir.hypot() > 1e-9 { dir / dir.hypot() } else { Vec2::new(1.0, 0.0) };
            Node { at: node.at, before: pair(-dir * a.distance(p) / 3.0), after: pair(dir * b.distance(p) / 3.0), smooth: true }
        };
        self.nodes[i] = new;
    }

    fn reversed(&self) -> Contour {
        Contour { nodes: self.nodes.iter().rev().map(Node::reversed).collect(), closed: self.closed }
    }
}

fn side(a: &Node, b: &Node) -> PathSeg {
    let (p, q) = (a.point(), b.point());
    if a.after == (0.0, 0.0) && b.before == (0.0, 0.0) {
        return PathSeg::Line(kurbo::Line::new(p, q));
    }
    PathSeg::Cubic(kurbo::CubicBez::new(p, p + vec2(a.after), q + vec2(b.before), q))
}

pub fn contour_path(c: &Contour) -> BezPath {
    let mut out = BezPath::new();
    let Some(first) = c.nodes.first().filter(|_| c.nodes.len() > 1) else { return out };
    out.move_to(first.point());
    for i in 0..c.nodes.len() {
        match c.side(i) {
            Some(PathSeg::Line(l)) => out.line_to(l.p1),
            Some(PathSeg::Cubic(s)) => out.curve_to(s.p1, s.p2, s.p3),
            _ => {}
        }
    }
    if c.closed {
        out.close_path();
    }
    out
}

/// Outline of drawn contours. Damaged ones are left out.
pub fn path(contours: &[Contour]) -> BezPath {
    let mut budget = MAX_NODES;
    let mut out = BezPath::new();
    for c in contours {
        if c.nodes.len() > budget || !c.nodes.iter().all(Node::finite) {
            continue;
        }
        budget -= c.nodes.len();
        out.extend(contour_path(c));
    }
    out
}

/// The nodes of any outline.
pub fn from_path(p: &BezPath) -> Vec<Contour> {
    let mut out: Vec<Contour> = vec![];
    for el in p.elements() {
        let Some(c) = (match el {
            PathEl::MoveTo(p) => {
                out.push(Contour { nodes: vec![Node::corner(*p)], closed: false });
                continue;
            }
            _ => out.last_mut(),
        }) else {
            continue;
        };
        let from = c.nodes[c.nodes.len() - 1].point();
        let mut curve = |a: Point, b: Point, to: Point| {
            if let Some(n) = c.nodes.last_mut() {
                n.after = pair(a - from);
            }
            c.nodes.push(Node { before: pair(b - to), ..Node::corner(to) });
        };
        match *el {
            PathEl::LineTo(p) => c.nodes.push(Node::corner(p)),
            PathEl::QuadTo(q, p) => curve(from.lerp(q, 2.0 / 3.0), p.lerp(q, 2.0 / 3.0), p),
            PathEl::CurveTo(a, b, p) => curve(a, b, p),
            PathEl::ClosePath => {
                c.closed = true;
                let (first, last) = (c.nodes[0], c.nodes[c.nodes.len() - 1]);
                if c.nodes.len() > 1 && first.point().distance(last.point()) < 1e-4 {
                    c.nodes.pop();
                    c.nodes[0].before = last.before;
                }
            }
            PathEl::MoveTo(_) => {}
        }
    }
    // Sides without length, as at the corners of a rectangle that could be rounded but is not.
    out.iter_mut().for_each(|c| {
        c.nodes.dedup_by(|next, n| {
            let same = next.point().distance(n.point()) < 1e-6;
            if same {
                n.after = next.after;
            }
            same
        })
    });
    out.retain(|c| c.nodes.len() > 1);
    out.iter_mut().flat_map(|c| &mut c.nodes).for_each(|n| n.smooth = in_line(n));
    out
}

fn in_line(n: &Node) -> bool {
    let (a, b) = (vec2(n.before), vec2(n.after));
    let len = a.hypot() * b.hypot();
    len > 1e-12 && a.dot(b) / len < -0.9995
}

/// Any figure as contours, in the figure's own box.
pub fn contours(f: &Figure) -> Vec<Contour> {
    match f {
        Figure::Shape { contours } => contours.clone(),
        // Four points, as in any drawing program, and alike on both sides.
        Figure::Ellipse { .. } => {
            let b = base(f).bounding_box();
            let (rx, ry) = (b.width() / 2.0, b.height() / 2.0);
            let pull = 4.0 / 3.0 * (std::f64::consts::SQRT_2 - 1.0);
            let at = |x: f64, y: f64| Node::curve(b.center() + Vec2::new(x * rx, y * ry), Vec2::new(-y * rx, x * ry) * pull);
            vec![Contour { nodes: vec![at(0.0, -1.0), at(1.0, 0.0), at(0.0, 1.0), at(-1.0, 0.0)], closed: true }]
        }
        other => from_path(&base(other)),
    }
}

/// Outline of the kinds of figure that are not simple geometry.
pub(crate) fn base(f: &Figure) -> BezPath {
    match f {
        Figure::Shape { contours } => path(contours),
        Figure::Arc { sweep, width } => arc(*sweep, *width),
        Figure::Ribbon { bend, tail } => ribbon(*bend, *tail),
        simple => {
            // Unit box: the figure on a field of size 1 at size 1.
            let d = Drawing { figure: simple.clone(), transform: Transform { size: 1.0, ..Default::default() }, ..Default::default() };
            let g = Geom::rect(Rect::new(-0.5, -0.5, 0.5, 0.5));
            figure_outline(&d, &g).0
        }
    }
}

fn clean(v: f64, lo: f64, hi: f64, otherwise: f64) -> f64 {
    if v.is_nan() { otherwise } else { v.clamp(lo, hi) }
}

/// Opening downwards, centred on its own box.
fn arc(sweep: f64, width: f64) -> BezPath {
    let sweep = clean(sweep, 5.0, 360.0, 180.0).to_radians();
    let inner = 0.5 * (1.0 - clean(width, 0.02, 1.0, 0.3));
    let mut out = BezPath::new();
    let full = sweep > 359.0f64.to_radians();
    let start = -std::f64::consts::FRAC_PI_2 - sweep / 2.0;
    let round = |r: f64, from: f64, sweep: f64| kurbo::Arc::new(Point::ORIGIN, (r, r), from, sweep, 0.0);
    out.extend(round(0.5, start, sweep).path_elements(1e-4));
    if full {
        out.close_path();
        if inner > 0.001 {
            out.extend(round(inner, start + sweep, -sweep).path_elements(1e-4));
            out.close_path();
        }
        return out;
    }
    if inner > 0.001 {
        let back = round(inner, start + sweep, -sweep).to_path(1e-4);
        out.extend(back.elements().iter().map(|e| if let PathEl::MoveTo(p) = e { PathEl::LineTo(*p) } else { *e }));
    } else {
        out.line_to((0.0, 0.0));
    }
    out.close_path();
    let c = out.bounding_box().center();
    Affine::translate(-c.to_vec2()) * out
}

/// A band with ends that fold behind it. Narrow gaps take the place of the fold lines, as in a
/// stencil, so that it reads in a single colour.
fn ribbon(bend: f64, tail: f64) -> BezPath {
    let bend = clean(bend, -1.0, 1.0, 0.3);
    let tail = clean(tail, 0.0, 1.0, 0.5);
    let (half, height, drop) = (0.5 - 0.17 * tail, 0.15, 0.055);
    // Everything sits on the same flat arch, at any distance across it.
    let place = |x: f64, y: f64| Point::new(x, y + bend * 0.9 * (x * x - 0.08));
    let band = |x0: f64, x1: f64, y0: f64, y1: f64| {
        let mut p = BezPath::new();
        let edge = |p: &mut BezPath, from: f64, to: f64, y: f64, start: bool| {
            // The arch is a parabola, so one quadratic is exact.
            let (a, b) = (place(from, y), place(to, y));
            let mid = Point::new((from + to) / 2.0, a.y + bend * 0.9 * 2.0 * from * (to - from) / 2.0);
            if start { p.move_to(a) } else { p.line_to(a) }
            p.quad_to(mid, b);
        };
        edge(&mut p, x0, x1, y0, true);
        edge(&mut p, x1, x0, y1, false);
        p.close_path();
        p
    };
    let mut out = band(-half, half, -height / 2.0, height / 2.0);
    if tail < 0.02 {
        return out;
    }
    let gap = 0.008;
    let tuck = 0.07;
    let end = 0.5;
    for side in [-1.0, 1.0] {
        let p = |x: f64, y: f64| {
            let q = place(x, y);
            Point::new(q.x * side, q.y)
        };
        let (top, bottom) = (-height / 2.0 + drop, height / 2.0 + drop);
        let inside = half - tuck;
        // The free end, notched; its inner edge shows beside and below the band.
        let mut t = BezPath::new();
        t.move_to(p(half + gap, top));
        t.line_to(p(end, top));
        t.line_to(p(end - 0.045, (top + bottom) / 2.0));
        t.line_to(p(end, bottom));
        t.line_to(p(inside + gap * 1.5, bottom));
        t.line_to(p(half + gap, height / 2.0 + gap));
        t.close_path();
        out.extend(t);
        // The fold between band and end.
        let mut f = BezPath::new();
        f.move_to(p(inside, height / 2.0 + gap));
        f.line_to(p(half - gap, height / 2.0 + gap));
        f.line_to(p(inside, bottom - gap));
        f.close_path();
        out.extend(f);
    }
    out
}

/// From a figure's box to field coordinates.
pub fn placement(t: &Transform, geom: &Geom) -> Affine {
    let k = t.size.clamp(0.001, 10.0) * geom.unit;
    // A width of nothing could not be undone, and an endless one is too much for the rasteriser.
    let wide = t.stretch.abs().clamp(0.01, 100.0).copysign(t.stretch);
    Affine::translate(geom.at(t.x, t.y).to_vec2())
        * Affine::rotate(t.rotate.to_radians())
        * Affine::scale_non_uniform(if t.flip_x { -k } else { k } * wide, if t.flip_y { -k } else { k })
}

/// Moves the origin to the middle of the drawing and brings it to size 1, changing the transform so
/// that nothing moves on the field.
pub fn normalise(d: &mut Drawing, geom: &Geom) {
    let Figure::Shape { contours } = &mut d.figure else { return };
    let b = path(contours).bounding_box();
    let long = b.width().max(b.height());
    // Already so, give or take rounding, which would otherwise look like a change.
    let done = (long - 1.0).abs() < 1e-9 && b.center().to_vec2().hypot() < 1e-9;
    if !b.is_finite() || long < 1e-9 || done {
        return;
    }
    let to_unit = Affine::scale(1.0 / long) * Affine::translate(-b.center().to_vec2());
    let t = &mut d.transform;
    let place = placement(t, geom);
    let shift = place * b.center() - place * Point::ORIGIN;
    contours.iter_mut().for_each(|c| *c = c.map(to_unit));
    t.x += shift.x / geom.rect.width();
    t.y += shift.y / geom.rect.height();
    t.size *= long;
}

/// A new drawing from contours in field coordinates.
pub fn drawing(contours: Vec<Contour>, geom: &Geom) -> Drawing {
    let c = geom.rect.center();
    let to_box = Affine::scale(1.0 / geom.unit) * Affine::translate(-c.to_vec2());
    let mut d = Drawing {
        figure: Figure::Shape { contours: contours.iter().map(|c| c.map(to_box)).collect() },
        transform: Transform { size: 1.0, ..Default::default() },
        ..Default::default()
    };
    normalise(&mut d, geom);
    d
}

/// The same outline reflected in the vertical line at `x`. An open line that starts and ends on the
/// axis, or runs up to it, is joined with its reflection to one symmetrical outline.
pub fn mirrored(c: &Contour, x: f64, near: f64) -> Vec<Contour> {
    let flip = Affine::new([-1.0, 0.0, 0.0, 1.0, 2.0 * x, 0.0]);
    let other = c.map(flip).reversed();
    let on_axis = |n: Option<&Node>| n.is_some_and(|n| (n.at.0 - x).abs() <= near);
    if c.closed || c.nodes.len() < 2 {
        return vec![c.clone(), other];
    }
    let (starts, ends) = (on_axis(c.nodes.first()), on_axis(c.nodes.last()));
    let mut half = c.clone();
    let snap = |n: &mut Node| n.at.0 = x;
    if starts {
        snap(&mut half.nodes[0]);
    }
    if ends {
        let last = half.nodes.len() - 1;
        snap(&mut half.nodes[last]);
    }
    let back = half.map(flip).reversed();
    let join = |mut a: Contour, b: Contour| {
        // The last node of `a` and the first of `b` are the same point.
        let (Some(end), Some(first)) = (a.nodes.last_mut(), b.nodes.first()) else { return a };
        end.after = first.after;
        end.smooth = in_line(end);
        a.nodes.extend(b.nodes.into_iter().skip(1));
        a
    };
    match (starts, ends) {
        (true, true) => {
            let mut whole = join(half, back);
            if let Some(last) = whole.nodes.pop() {
                whole.nodes[0].before = last.before;
                whole.nodes[0].smooth = in_line(&whole.nodes[0]);
            }
            vec![Contour { closed: true, ..whole }]
        }
        (false, true) => vec![join(half, back)],
        (true, false) => vec![join(back, half)],
        (false, false) => vec![half, back],
    }
}

/// Combines two drawings on the same field; the first keeps its colours, and a line becomes an area
/// in its colour. `None` when nothing is left.
pub fn combine(a: &Drawing, b: &Drawing, op: BoolOp, geom: &Geom) -> Option<Drawing> {
    let shape = |d: &Drawing| solid(d, geom);
    let raw = boolean(&shape(a), &shape(b), op);
    // The flattened result has hundreds of points; bring back proper curves.
    let unit = geom.unit;
    let how = Fit { tolerance: unit * 0.0008, corner: 20.0, reach: unit * 0.006 };
    let contours: Vec<Contour> = flatten(&raw, 0.1)
        .iter()
        .filter(|p| crate::geom::polygon(p).area().abs() > unit * unit * 1e-6)
        .map(|p| fit(&dense(p, unit * 0.004), true, &how))
        .filter(|c| c.nodes.len() > 1)
        .collect();
    if contours.is_empty() {
        return None;
    }
    let mut d = drawing(contours, geom);
    if a.fill.is_none() && a.stroke.width > 0.0 {
        // The outline goes round the whole width of the line already.
        d.fill = Some(Fill::from(a.stroke.ink));
    } else {
        d.fill = a.fill.clone().or_else(|| b.fill.clone()).or(Some(Fill::from(a.stroke.ink)));
        d.stroke = a.stroke.clone();
    }
    Some(d)
}

/// The area a drawing covers; lines count with their width.
fn solid(d: &Drawing, geom: &Geom) -> BezPath {
    let outline = figure_outline(d, geom).0;
    if d.fill.is_some() || !(d.stroke.width > 0.0) {
        return outline;
    }
    let style = kurbo::Stroke::new(d.stroke.width.min(1.0) * geom.unit).with_caps(kurbo::Cap::Round).with_join(kurbo::Join::Round);
    kurbo::stroke(outline, &style, &kurbo::StrokeOpts::default(), geom.unit * 0.0005)
}

/// Extra points on long sides, which the search for corners needs.
fn dense(poly: &[Point], step: f64) -> Vec<Point> {
    let n = poly.len();
    (0..n)
        .flat_map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let k = (a.distance(b) / step).ceil().clamp(1.0, 500.0) as usize;
            (0..k).map(move |j| a.lerp(b, j as f64 / k as f64))
        })
        .collect()
}

/// Freehand input as an even line, or as a brush stroke that swells in the middle and tapers to
/// its ends. `smooth` 0..1.
pub fn freehand(points: &[Point], unit: f64, smooth: f64) -> Contour {
    let smooth = clean(smooth, 0.0, 1.0, 0.5);
    let how = Fit { tolerance: unit * (0.002 + 0.016 * smooth), corner: 55.0 + 60.0 * smooth, reach: unit * (0.02 + 0.03 * smooth) };
    let ends = points.first().zip(points.last());
    let closed = points.len() > 8 && ends.is_some_and(|(a, b)| a.distance(*b) < unit * 0.03);
    fit(points, closed, &how)
}

/// Width of a brush stroke at a place along it, 0..1, as a share of its widest.
pub fn swell(at: f64) -> f64 {
    (std::f64::consts::PI * at.clamp(0.0, 1.0).powf(0.8)).sin().max(0.0).powf(0.7).max(0.04)
}

/// Outline of a brush stroke along `line`, thin at its ends and `width` where it is widest.
pub fn swelling(line: &Contour, width: f64) -> Contour {
    let spine: Vec<Point> = flatten_open(&contour_path(line), width * 0.05);
    let total: f64 = spine.windows(2).map(|w| w[0].distance(w[1])).sum();
    if spine.len() < 2 || total <= 0.0 {
        return Contour::default();
    }
    let (mut left, mut right, mut s) = (vec![], vec![], 0.0);
    for i in 0..spine.len() {
        let dir = spine[(i + 1).min(spine.len() - 1)] - spine[i.saturating_sub(1)];
        s += if i > 0 { spine[i].distance(spine[i - 1]) } else { 0.0 };
        let half = width / 2.0 * swell(s / total);
        let n = Vec2::new(-dir.y, dir.x) / dir.hypot().max(1e-9) * half;
        left.push(spine[i] + n);
        right.push(spine[i] - n);
    }
    left.extend(right.into_iter().rev());
    fit(&left, true, &Fit { tolerance: width * 0.03, corner: 70.0, reach: width * 0.3 })
}

fn flatten_open(p: &BezPath, step: f64) -> Vec<Point> {
    let mut out: Vec<Point> = vec![];
    for seg in p.segments() {
        let len = kurbo::ParamCurveArclen::arclen(&seg, step.max(1e-6));
        let n = (len / step.max(1e-9)).ceil().clamp(1.0, 400.0) as usize;
        let from = usize::from(!out.is_empty());
        out.extend((from..=n).map(|i| seg.eval(i as f64 / n as f64)));
    }
    out
}

/// Box around drawings in field coordinates, with their lines.
pub fn bounds(drawings: &[Drawing], geom: &Geom) -> Option<Rect> {
    let one = |d: &Drawing| {
        let line = clean(d.stroke.width, 0.0, 1.0, 0.0) * geom.unit / 2.0;
        figure_outline(d, geom).0.bounding_box().inflate(line, line)
    };
    drawings.iter().map(one).reduce(|a, b| a.union(b))
}

/// Stores drawings as artwork that can be used like any charge. The first colour is that of the
/// first drawing; further colours become the second and third.
pub fn to_art(name: &str, drawings: &[(&Drawing, crate::Rgb, crate::Rgb)], geom: &Geom) -> Result<CustomArt, String> {
    let mut art = Art::default();
    for (d, fill, line) in drawings {
        let width = clean(d.stroke.width, 0.0, 1.0, 0.0) * geom.unit;
        art.pieces.push(Piece {
            path: figure_outline(d, geom).0,
            fill: if d.fill.is_some() { Paint::Solid(*fill) } else { Paint::None },
            fill_opacity: 1.0,
            even_odd: false,
            stroke: if width > 0.0 { Paint::Solid(*line) } else { Paint::None },
            stroke_opacity: 1.0,
            stroke_width: width,
            cap: "round",
            join: "round",
            clips: vec![],
        });
    }
    let mut out = crate::import::store(name, art)?;
    let tints = [Tint::First, Tint::Second, Tint::Third];
    let mut colors = vec![];
    for (d, fill, line) in drawings {
        for c in [d.fill.as_ref().map(|_| *fill), (d.stroke.width > 0.0).then_some(*line)].into_iter().flatten() {
            if !colors.contains(&c) {
                colors.push(c);
            }
        }
    }
    out.tints = colors.into_iter().enumerate().map(|(i, c)| (c, tints.get(i).copied().unwrap_or(Tint::Own(c)))).collect();
    out.tintable = true;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> Geom {
        Geom::rect(Rect::new(0.0, 0.0, 1000.0, 1200.0))
    }

    fn at(figure: Figure, x: f64, size: f64) -> Drawing {
        Drawing { figure, transform: Transform { x, size, ..Default::default() }, ..Default::default() }
    }

    #[test]
    fn combining_keeps_curves_and_corners() {
        let (a, b) = (at(Figure::Ellipse { aspect: 1.0 }, 0.5, 0.5), at(Figure::Rect { aspect: 1.0, round: 0.0 }, 0.7, 0.4));
        let area = |d: &Drawing| figure_outline(d, &field()).0.area().abs();
        let both = area(&combine(&a, &b, BoolOp::Union, &field()).unwrap());
        let shared = area(&combine(&a, &b, BoolOp::Intersect, &field()).unwrap());
        let rest = combine(&a, &b, BoolOp::Subtract, &field()).unwrap();
        let tol = area(&a) * 0.01;
        assert!((both + shared - area(&a) - area(&b)).abs() < tol, "{both} {shared}");
        assert!((area(&rest) + shared - area(&a)).abs() < tol);
        let Figure::Shape { contours } = &rest.figure else { panic!() };
        assert!(contours.len() == 1 && contours[0].nodes.len() < 12, "{contours:?}");
        assert!(combine(&a, &at(Figure::Ellipse { aspect: 1.0 }, 3.0, 0.1), BoolOp::Intersect, &field()).is_none());
    }

    #[test]
    fn normalising_moves_nothing() {
        let mut d = at(Figure::Shape { contours: from_path(&crate::geom::poly(&[(0.0, 0.0), (0.9, 0.1), (0.3, 0.7)])) }, 0.3, 0.4);
        d.transform.rotate = 40.0;
        d.transform.stretch = 1.3;
        d.transform.flip_x = true;
        let before = figure_outline(&d, &field()).0;
        normalise(&mut d, &field());
        let after = figure_outline(&d, &field()).0;
        for (a, b) in before.elements().iter().zip(after.elements()) {
            if let (Some(a), Some(b)) = (a.end_point(), b.end_point()) {
                assert!(a.distance(b) < 1e-6, "{a:?} {b:?}");
            }
        }
        let Figure::Shape { contours } = &d.figure else { panic!() };
        let b = path(contours).bounding_box();
        assert!((b.width().max(b.height()) - 1.0).abs() < 1e-9 && b.center().distance(Point::ORIGIN) < 1e-9);
    }

    #[test]
    fn half_a_figure_becomes_a_symmetrical_whole() {
        let half = Contour { nodes: vec![Node::corner(Point::new(1.0, 0.0)), Node::curve(Point::new(50.0, 40.0), Vec2::new(0.0, 20.0)), Node::corner(Point::new(-1.0, 100.0))], closed: false };
        let whole = mirrored(&half, 0.0, 3.0);
        assert_eq!(whole.len(), 1);
        assert!(whole[0].closed);
        assert_eq!(whole[0].nodes.len(), 4);
        let b = contour_path(&whole[0]).bounding_box();
        assert!((b.x0 + b.x1).abs() < 1e-9 && b.x1 > 49.0);
        let away = Contour { nodes: vec![Node::corner(Point::new(10.0, 0.0)), Node::corner(Point::new(20.0, 5.0))], closed: false };
        assert_eq!(mirrored(&away, 0.0, 3.0).len(), 2);
    }

    #[test]
    fn nodes_can_be_added_and_changed() {
        let mut c = contours(&Figure::Ellipse { aspect: 1.0 }).remove(0);
        let before = contour_path(&c).area();
        let (i, t, d) = c.nearest(Point::new(0.4, 0.4)).unwrap();
        assert!(d < 0.1);
        c.insert(i, t).unwrap();
        assert!((contour_path(&c).area() - before).abs() < 1e-6);
        for i in 0..c.nodes.len() {
            c.toggle_smooth(i);
        }
        assert!(c.nodes.iter().all(|n| !n.smooth && n.after == (0.0, 0.0)));
        c.toggle_smooth(0);
        assert!(c.nodes[0].smooth && c.nodes[0].after != (0.0, 0.0));
        let mut open = Contour { nodes: vec![Node::corner(Point::ORIGIN), Node::corner(Point::new(1.0, 0.0))], closed: false };
        open.toggle_smooth(0);
        open.toggle_smooth(1);
        open.toggle_smooth(9);
        assert!(contour_path(&open).is_finite());
    }

    #[test]
    fn every_figure_converts_and_odd_ones_are_harmless() {
        let odd = Contour { nodes: vec![Node { at: (f64::NAN, 1e300), ..Default::default() }; 3], closed: true };
        let many = Contour { nodes: vec![Node::corner(Point::ORIGIN); MAX_NODES + 1], closed: true };
        assert!(path(&[odd, many]).elements().is_empty());
        for v in [0.0, -5.0, 0.4, 1e9, f64::NAN, f64::INFINITY] {
            let back = placement(&Transform { stretch: v, size: v, rotate: v, ..Default::default() }, &field()).inverse();
            assert!(v.is_nan() || v.is_infinite() || back.is_finite() && back.determinant() != 0.0, "{v}");
            for f in [Figure::Arc { sweep: v, width: v }, Figure::Arc { sweep: 200.0, width: v }, Figure::Ribbon { bend: v, tail: v }] {
                let b = base(&f).bounding_box();
                assert!(b.is_finite() && b.width() <= 1.2 && b.width() > 0.01, "{f:?} {b:?}");
                assert!(!contours(&f).is_empty());
            }
        }
    }

    #[test]
    fn strokes_swell() {
        let pts: Vec<Point> = (0..60).map(|i| Point::new(i as f64 * 5.0, (i as f64 / 9.0).sin() * 30.0)).collect();
        let line = freehand(&pts, 1000.0, 0.5);
        let s = swelling(&line, 20.0);
        let b = contour_path(&s).bounding_box();
        assert!(s.closed && b.width() > 290.0 && b.height() > 60.0, "{b:?}");
        assert!(swelling(&Contour::default(), 20.0).nodes.is_empty());
    }

    #[test]
    fn drawings_become_artwork() {
        let d = at(Figure::Ribbon { bend: 0.4, tail: 0.5 }, 0.5, 0.8);
        let red = crate::Rgb(200, 0, 0);
        let art = to_art("Mine", &[(&d, red, crate::Rgb::BLACK)], &field()).unwrap();
        assert!(art.tintable && art.tints == vec![(red, Tint::First)] && art.bbox.2 > 999.0);
    }

    #[test]
    fn a_circle_has_four_smooth_points() {
        let c = contours(&Figure::Ellipse { aspect: 1.5 });
        assert!(c.len() == 1 && c[0].nodes.len() == 4 && c[0].nodes.iter().all(|n| n.smooth));
        let round = base(&Figure::Ellipse { aspect: 1.5 }).area().abs();
        assert!((contour_path(&c[0]).area().abs() / round - 1.0).abs() < 0.001);
        assert_eq!(contours(&Figure::Rect { aspect: 2.0, round: 0.0 })[0].nodes.len(), 4);
        assert!(contours(&Figure::Arc { sweep: 360.0, width: 0.3 }).iter().flat_map(|c| &c.nodes).all(|n| n.smooth));
    }

    #[test]
    fn lines_keep_their_width_and_colour_when_combined() {
        let mut line = at(Figure::Path { points: vec![(-0.5, 0.0), (0.5, 0.0)], closed: false, smooth: false }, 0.5, 0.8);
        line.fill = None;
        line.stroke = crate::Stroke { ink: "azure".into(), width: 0.03 };
        let mut other = at(Figure::Rect { aspect: 1.0, round: 0.0 }, 0.8, 0.3);
        other.fill = Some("gules".into());
        let cut = combine(&line, &other, BoolOp::Subtract, &field()).unwrap();
        assert_eq!((&cut.fill, cut.stroke.width), (&Some(Fill::from("azure")), 0.0));
        let height = bounds(&[cut], &field()).unwrap().height();
        assert!((height - 30.0).abs() < 1.5, "{height}");
        other.stroke = crate::Stroke { ink: "or".into(), width: 0.02 };
        let both = combine(&other, &line, BoolOp::Union, &field()).unwrap();
        assert_eq!((both.fill, both.stroke), (other.fill, other.stroke));
    }
}
