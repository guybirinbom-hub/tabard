//! What lies where on a coat, found out by sampling a few points instead of drawing.

use crate::color::Ink;
use crate::geom::{boolean, flatten, BoolOp, Geom, Inside};
use crate::model::*;
use crate::random::fit::half;
use crate::render::Place;
use crate::{arrange, charges, divisions, ordinaries, shapes, text};
use kurbo::{Affine, BezPath, Point, Vec2};

/// Copies of one group that are looked at.
const COPIES: usize = 16;

/// An ink under a layer and how much of the layer lies on it.
pub struct Seen {
    pub ink: Ink,
    pub share: f64,
    /// Fur or pattern, which counts as both metal and colour.
    pub neutral: bool,
}

enum Cover {
    Path(Inside),
    Copies(Vec<(Point, Vec2)>),
    Nothing,
}

struct Item {
    cover: Cover,
    /// `None` when the layer has no single fill (counterchanged, natural colours).
    fill: Option<Fill>,
    samples: Vec<Point>,
    places: Vec<Place>,
    aspect: f64,
    /// Hides what is behind it completely.
    solid: bool,
}

pub struct Look<'a> {
    geom: &'a Geom,
    field: Inside,
    coat: &'a Coat,
    regions: Vec<(usize, BezPath, Inside)>,
    items: Vec<Item>,
}

impl<'a> Look<'a> {
    pub fn new(doc: &Document, coat: &'a Coat, geom: &'a Geom) -> Look<'a> {
        let all = divisions::regions(&coat.division, geom);
        let n = all.len();
        let regions = all.into_iter().map(|r| (coat.part_index(r.index, r.slot, n), Inside::of(&r.path), r.path)).map(|(i, inside, path)| (i, path, inside)).collect();
        let items = coat.layers.iter().map(|l| item(doc, l, geom)).collect();
        Look { geom, field: Inside::of(&geom.path), coat, regions, items }
    }

    /// Outline of the first region that shows a part.
    pub fn region(&self, part: usize) -> Option<Geom> {
        let (_, p, _) = self.regions.iter().find(|r| r.0 == part)?;
        let exact = boolean(p, &self.geom.path, BoolOp::Intersect);
        (!exact.elements().is_empty()).then(|| Geom::new(exact, None))
    }

    fn inks_at(&self, p: Point, below: usize) -> Option<Fill> {
        for i in (0..below).rev() {
            let l = &self.coat.layers[i];
            if l.visible && l.opacity > 0.5 && self.items[i].covers(p) {
                return self.items[i].fill.clone();
            }
        }
        let (part, ..) = self.regions.iter().find(|r| r.2.contains(p))?;
        let part = self.coat.parts.get(*part)?;
        if part.coat.is_some() { None } else { Some(part.fill.clone()) }
    }

    /// Inks under a layer, by share of its area.
    pub fn beneath(&self, i: usize) -> Vec<Seen> {
        let mut v: Vec<Seen> = vec![];
        let samples: Vec<&Point> = self.items[i].samples.iter().filter(|p| self.field.contains(**p)).collect();
        let share = 1.0 / samples.len().max(1) as f64;
        for p in samples {
            let (ink, neutral) = match self.inks_at(*p, i) {
                Some(Fill::Solid { ink }) => (ink, false),
                Some(f) => (f.main_ink(), true),
                None => (Ink::default(), true),
            };
            match v.iter_mut().find(|s| s.ink == ink && s.neutral == neutral) {
                Some(s) => s.share += share,
                None => v.push(Seen { ink, share, neutral }),
            }
        }
        v
    }

    /// Whether opaque things in front hide the whole layer.
    pub fn covered(&self, i: usize) -> bool {
        let samples: Vec<&Point> = self.items[i].samples.iter().filter(|p| self.field.contains(**p)).collect();
        let hides = |k: usize, p: Point| {
            let l = &self.coat.layers[k];
            l.visible && l.opacity > 0.98 && self.items[k].solid && self.items[k].covers(p)
        };
        !samples.is_empty() && samples.iter().all(|p| (i + 1..self.items.len()).any(|k| hides(k, **p)))
    }

    /// Size of the smallest copy as a fraction of the field's unit.
    pub fn copy_size(&self, i: usize) -> Option<f64> {
        self.items[i].places.iter().map(|p| p.size / self.geom.unit).reduce(f64::min)
    }

    pub fn aspect(&self, i: usize) -> f64 {
        self.items[i].aspect
    }

    /// How many copies lie wholly inside the field, and how many only partly.
    pub fn inside(&self, i: usize) -> (usize, usize) {
        let item = &self.items[i];
        let (mut whole, mut partly) = (0, 0);
        for p in item.places.iter().take(COPIES * 4) {
            let h = half(item.aspect, p.stretch.abs().clamp(0.05, 20.0)) * p.size;
            let turn = Affine::rotate(p.rotate.to_radians());
            // Art rarely fills the corners of its box, nor quite reaches its sides.
            let rim = (0..12).map(|k| Vec2::from_angle(k as f64 * std::f64::consts::TAU / 12.0)).map(|v| p.center + (turn * Point::new(v.x * h.x * 0.9, v.y * h.y * 0.9)).to_vec2());
            match rim.filter(|q| self.field.contains(*q)).count() {
                12 => whole += 1,
                0 if !self.field.contains(p.center) => {}
                _ => partly += 1,
            }
        }
        (whole, partly)
    }
}

impl Item {
    fn covers(&self, p: Point) -> bool {
        match &self.cover {
            Cover::Path(path) => path.contains(p),
            Cover::Copies(v) => v.iter().any(|(c, h)| {
                let d = p - *c;
                (d.x / h.x.max(1e-6)).powi(2) + (d.y / h.y.max(1e-6)).powi(2) < 0.7
            }),
            Cover::Nothing => false,
        }
    }
}

/// Points along an outline, and a few in its middle.
fn along(path: &BezPath) -> Vec<Point> {
    let mut v = vec![];
    for poly in flatten(path, 2.0).iter().take(24) {
        let step = (poly.len() / 24).max(1);
        v.extend(poly.iter().enumerate().step_by(step).flat_map(|(i, a)| {
            let b = poly[(i + 1) % poly.len()];
            [a.lerp(b, 0.25), a.lerp(b, 0.5), a.lerp(b, 0.75)]
        }));
    }
    v
}

fn item(doc: &Document, l: &Layer, geom: &Geom) -> Item {
    let none = Item { cover: Cover::Nothing, fill: None, samples: vec![], places: vec![], aspect: 1.0, solid: false };
    match &l.kind {
        LayerKind::Ordinary(o) => {
            let path = boolean(&ordinaries::outline(o, geom), &geom.path, BoolOp::Intersect);
            let mut samples = along(&path);
            // Points on the outline of the field itself say nothing.
            let inner = Inside::of(&crate::geom::inset(&geom.path, geom.unit * 0.004));
            samples.retain(|p| inner.contains(*p));
            Item { samples, solid: !o.voided && o.kind != "fretty" && o.kind != "tressure_flory", cover: Cover::Path(Inside::of(&path)), fill: (!o.counterchanged).then(|| o.fill.clone()), ..none }
        }
        LayerKind::Charges(g) => {
            let aspect = charges::aspect(doc, &g.charge, &g.params);
            let places = arrange::places(&g.arrangement, &g.transform, geom, aspect);
            let h = half(aspect, 1.0);
            let copies: Vec<(Point, Vec2)> = places.iter().map(|p| (p.center, Vec2::new(h.x * p.stretch.abs(), h.y) * p.size)).collect();
            let samples = copies.iter().take(COPIES).flat_map(|(c, h)| {
                [(0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5), (0.45, 0.45), (-0.45, 0.45), (0.45, -0.45), (-0.45, -0.45)].map(|(x, y)| *c + Vec2::new(h.x * x, h.y * y))
            }).collect();
            let fill = (!g.counterchanged && !g.proper).then(|| g.fill.clone());
            Item { cover: Cover::Copies(copies), fill, samples, places, aspect, solid: false }
        }
        LayerKind::Text(t) => {
            let art = text::layout(doc, t, geom);
            let letters = flatten(&art.hit, 2.0);
            let step = letters.len().div_ceil(40).max(1);
            let samples = letters.iter().step_by(step).map(|p| (p.iter().fold(Vec2::ZERO, |s, q| s + q.to_vec2()) / p.len().max(1) as f64).to_point()).collect();
            Item { samples, ..none }
        }
        LayerKind::Inset(i) => {
            let g = shapes::geom(&i.shape);
            let t = &i.transform;
            let k = t.size.clamp(0.01, 4.0) * geom.unit / g.rect.width().max(g.rect.height());
            let c = geom.at(t.x, t.y);
            let place = crate::render::turn_about(t, c) * Affine::translate(c.to_vec2())
                * Affine::scale_non_uniform(k * t.stretch.clamp(0.1, 10.0), k) * Affine::translate(-g.rect.center().to_vec2());
            let path = place * g.path;
            Item { samples: along(&path), solid: true, cover: Cover::Path(Inside::of(&path)), ..none }
        }
        LayerKind::Drawing(d) => {
            let path = crate::render::figure_outline(d, geom).0;
            Item { samples: along(&path), solid: d.fill.is_some(), cover: if d.fill.is_some() { Cover::Path(Inside::of(&path)) } else { Cover::Nothing }, fill: d.fill.clone(), ..none }
        }
    }
}
