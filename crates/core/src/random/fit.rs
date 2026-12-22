//! Finding room for charges: how large something can be at a spot without touching the edge of the
//! field or its neighbours. Shared with the design checks.

use crate::arrange;
use crate::geom::{Geom, Inside};
use crate::model::{Arrangement, ChargeGroup, Coat, Layer, LayerKind, Transform};
use crate::ordinaries;
use kurbo::{BezPath, Point, Shape as _, Vec2};

/// Space to keep to the edge of the field and to ordinaries, in fractions of the field's unit.
const EDGE: f64 = 0.05;
const NEIGHBOUR: f64 = 0.03;

/// Free area: inside some outlines and outside others.
pub struct Room {
    unit: f64,
    pub center: Point,
    rect: kurbo::Rect,
    inside: Vec<Inside>,
    outside: Vec<Inside>,
    /// Points on all boundaries with the distance to keep from them.
    edge: Vec<(Point, f64)>,
}

impl Room {
    /// The whole field.
    pub fn field(geom: &Geom) -> Room {
        let mut r = Room { unit: geom.unit, center: geom.center, rect: geom.rect, inside: vec![], outside: vec![], edge: vec![] };
        r.trace(&geom.polys, EDGE);
        r.inside.push(Inside::of(&geom.path));
        r
    }

    /// The field without what the ordinaries of a coat cover.
    pub fn free(geom: &Geom, coat: &Coat) -> Room {
        let mut r = Room::field(geom);
        for l in &coat.layers {
            if let LayerKind::Ordinary(o) = &l.kind {
                r.avoid(ordinaries::outline(o, geom));
            }
        }
        r
    }

    /// The part of the field that an ordinary covers.
    pub fn on(geom: &Geom, layer: &Layer) -> Room {
        match &layer.kind {
            LayerKind::Ordinary(o) => Room::field(geom).within(ordinaries::outline(o, geom)),
            _ => Room::field(geom),
        }
    }

    /// Limits the room to an outline.
    pub fn within(mut self, path: BezPath) -> Room {
        self.trace(&crate::geom::flatten(&path, 1.0), NEIGHBOUR);
        // Ordinaries reach past the field, so look for the middle of what can be seen.
        self.rect = self.rect.intersect(path.bounding_box());
        self.center = self.rect.center();
        self.inside.push(Inside::of(&path));
        self
    }

    pub fn avoid(&mut self, path: BezPath) {
        self.trace(&crate::geom::flatten(&path, 1.0), NEIGHBOUR);
        self.outside.push(Inside::of(&path));
    }

    /// Keeps clear of a copy of a charge.
    pub fn avoid_ellipse(&mut self, center: Point, half: Vec2) {
        self.avoid(kurbo::Ellipse::new(center, half, 0.0).to_path(1.0));
    }

    fn trace(&mut self, polys: &[Vec<Point>], margin: f64) {
        let step = self.unit * 0.05;
        for p in polys {
            for (i, a) in p.iter().enumerate() {
                let b = p[(i + 1) % p.len()];
                let n = ((b - *a).hypot() / step).ceil().clamp(1.0, 60.0) as usize;
                self.edge.extend((0..n).map(|k| (a.lerp(b, k as f64 / n as f64), margin * self.unit)));
            }
        }
    }

    pub fn contains(&self, p: Point) -> bool {
        self.inside.iter().all(|i| i.contains(p)) && self.outside.iter().all(|o| !o.contains(p))
    }

    /// Largest size of a copy centred on `p`; `half` is its half width and height at size one.
    /// Copies are taken to have rounded corners, as most art does.
    pub fn fits(&self, p: Point, half: Vec2) -> f64 {
        if !self.contains(p) {
            return 0.0;
        }
        self.edge
            .iter()
            .map(|(e, margin)| {
                let d = *e - p;
                let len = d.hypot().max(1e-6);
                let k = ((len - margin) / len).max(0.0);
                let v = Vec2::new(d.x * k / half.x.max(1e-3), d.y * k / half.y.max(1e-3));
                (v.x.abs().powi(3) + v.y.abs().powi(3)).cbrt()
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// The roomiest spot on the axis, or anywhere when `sideways`. Returns the centre and the size
    /// as fractions of the field's box and unit.
    pub fn best(&self, geom: &Geom, half: Vec2, sideways: bool) -> (f64, f64, f64) {
        let r = self.rect;
        let axis = self.center.x;
        let xs: Vec<f64> = if sideways { (1..16).map(|i| r.x0 + r.width() * i as f64 / 16.0).collect() } else { vec![axis] };
        let mut best = (self.center, 0.0, f64::MIN);
        for x in xs {
            for i in 1..30 {
                let p = Point::new(x, r.y0 + r.height() * i as f64 / 30.0);
                let size = self.fits(p, half);
                // Being central is worth a little size.
                let away = (p - self.center).hypot() / self.unit;
                let score = size / self.unit - 0.12 * away;
                if size > 0.0 && score > best.2 {
                    best = (p, size, score);
                }
            }
        }
        // Nearly central looks like a slip; go the whole way.
        let (mut p, mut size) = (best.0, best.1);
        let middle = Point::new(p.x, geom.center.y);
        if (p.y - middle.y).abs() < 0.025 * geom.rect.height() && self.fits(middle, half) > 0.9 * size {
            size = self.fits(middle, half);
            p = middle;
        }
        let (fx, fy) = fraction(geom, p);
        (fx, fy, size / geom.unit)
    }
}

/// Half width and height of a charge of size one.
pub fn half(aspect: f64, stretch: f64) -> Vec2 {
    let a = aspect.clamp(0.02, 50.0);
    Vec2::new(0.5 * a.min(1.0) * stretch, 0.5 / a.max(1.0))
}

pub fn fraction(geom: &Geom, p: Point) -> (f64, f64) {
    ((p.x - geom.rect.x0) / geom.rect.width().max(1e-6), (p.y - geom.rect.y0) / geom.rect.height().max(1e-6))
}

/// Tunes size and spread of a group so that its copies are as large as the room allows.
/// Returns the size of a copy as a fraction of the unit, 0 when there is no way.
pub fn settle(g: &mut ChargeGroup, geom: &Geom, room: &Room, aspect: f64) -> f64 {
    let start = g.transform.clone();
    let h = half(aspect, start.stretch);
    let mut best: (f64, Transform, Arrangement) = (0.0, start.clone(), g.arrangement.clone());
    for size in [0.62, 0.78, 0.92] {
        for spread in [0.75, 0.95, 1.2, 1.45] {
            for dy in [-0.05, 0.0, 0.05] {
                let t = Transform { size: size * start.size / 0.7, y: start.y + dy, ..start.clone() };
                let a = Arrangement { spread, item: 1.0, ..g.arrangement.clone() };
                let places = arrange::places(&a, &t, geom, aspect);
                let item = places.iter().map(|p| room.fits(p.center, h) / p.size).fold(0.92, f64::min);
                let copy = places.iter().map(|p| p.size).fold(f64::INFINITY, f64::min) * item / geom.unit;
                // A small preference for staying put.
                if copy.is_finite() && copy * (1.0 - dy.abs()) > best.0 {
                    best = (copy * (1.0 - dy.abs()), t, Arrangement { item, ..a });
                }
            }
        }
    }
    (g.transform, g.arrangement) = (best.1, best.2);
    best.0
}
