//! Helpers for writing designs down in the units their official descriptions use.

use crate::arrange;
use crate::charges;
use crate::model::*;
use crate::shapes;
use crate::{Ink, Rgb};
use std::f64::consts::TAU;

/// A fixed colour, for flags whose shade is prescribed.
pub fn hex(rgb: u32) -> Ink {
    Ink::Custom(Rgb::hex(rgb))
}

pub fn solid(rgb: u32) -> Coat {
    Coat::plain(hex(rgb))
}

fn stripes(few: [&str; 2], many: &str, list: &[(f64, u32)]) -> Coat {
    let equal = list.iter().all(|s| s.0 == list[0].0);
    let kind = match list.len() {
        2 if equal => few[0],
        3 => few[1],
        _ => many,
    };
    let mut c = Coat::striped(kind, list.len() as u32, list.iter().map(|s| hex(s.1).into()).collect());
    if !equal {
        c.division.weights = list.iter().map(|s| s.0).collect();
    }
    c
}

/// Horizontal stripes from top to bottom: relative height and colour.
pub fn fesses(list: &[(f64, u32)]) -> Coat {
    stripes(["per_fess", "tierced_per_fess"], "barry", list)
}

/// Vertical stripes from the hoist: relative width and colour.
pub fn pales(list: &[(f64, u32)]) -> Coat {
    stripes(["per_pale", "tierced_per_pale"], "paly", list)
}

/// A rectangular field measured in the units of the flag's own construction sheet, y down from
/// the top of the hoist.
pub struct Cloth {
    w: f64,
    h: f64,
    coat: Coat,
}

type P = (f64, f64);

impl Cloth {
    pub fn new(w: f64, h: f64, coat: Coat) -> Cloth {
        Cloth { w, h, coat }
    }

    pub fn done(self, name: &str) -> Document {
        let ratio = self.w / self.h;
        Document::flag(name, ratio, self.coat)
    }

    /// The bare coat, for use inside another flag.
    pub fn coat(self) -> Coat {
        self.coat
    }

    fn unit(&self) -> f64 {
        self.w.min(self.h)
    }

    fn fx(&self, p: P) -> P {
        (p.0 / self.w, p.1 / self.h)
    }

    pub fn with(mut self, layer: Layer) -> Cloth {
        self.coat.layers.push(layer);
        self
    }

    /// Adds an ordinary whose normal thickness is `usual` units at size 1.
    fn band(self, kind: &str, t: f64, usual: f64, center: P, fill: impl Into<Fill>) -> Cloth {
        let (x, y) = self.fx(center);
        let size = t / self.unit() / usual;
        self.with(Layer::ordinary(kind, fill).ord(|o| {
            o.size = size;
            o.offset = (x - 0.5, y - 0.5);
        }))
    }

    pub fn fess(self, (y0, y1): P, fill: impl Into<Fill>) -> Cloth {
        let x = self.w / 2.0;
        self.band("fess", y1 - y0, 0.29, (x, (y0 + y1) / 2.0), fill)
    }

    /// An upright cross through `center`.
    pub fn cross(self, center: P, t: f64, fill: impl Into<Fill>) -> Cloth {
        self.band("st_george_cross", t, 0.2, center, fill)
    }

    /// A Scandinavian cross. `x` is where the middle of its upright stands.
    pub fn nordic(self, x: f64, t: f64, fill: impl Into<Fill>) -> Cloth {
        // The ordinary's own place for the upright.
        let home = (0.5 * self.h).min(0.42 * self.w);
        let at = (self.w / 2.0 + x - home, self.h / 2.0);
        self.band("nordic_cross", t, 1.0 / 7.0, at, fill)
    }

    pub fn saltire(self, t: f64, fill: impl Into<Fill>) -> Cloth {
        let c = (self.w / 2.0, self.h / 2.0);
        self.band("saltire", t, 0.2, c, fill)
    }

    /// A band along the rising diagonal.
    pub fn rising_band(self, t: f64, fill: impl Into<Fill>) -> Cloth {
        let c = (self.w / 2.0, self.h / 2.0);
        self.band("bend_sinister", t, 0.23, c, fill)
    }

    /// Triangle on the whole hoist, reaching `long` towards the fly.
    pub fn triangle(self, long: f64, fill: impl Into<Fill>) -> Cloth {
        // Size 1 exactly would mean "whatever suits the flag".
        let size = long / (1.732 * 0.5 * self.h) + 1e-9;
        self.with(Layer::ordinary("hoist_triangle", fill).ord(|o| o.size = size))
    }

    /// A free outline.
    pub fn poly(self, points: &[P], fill: impl Into<Fill>) -> Cloth {
        self.drawing(points, |d| d.fill = Some(fill.into()))
    }

    /// A line along `points`, open or closed.
    pub fn stroke(self, points: &[P], closed: bool, width: f64, ink: Ink) -> Cloth {
        let width = width / self.unit();
        self.drawing(points, |d| {
            d.fill = None;
            d.stroke = Stroke { ink, width };
            if let Figure::Path { closed: c, .. } = &mut d.figure {
                *c = closed;
            }
        })
    }

    fn drawing(self, points: &[P], edit: impl FnOnce(&mut Drawing)) -> Cloth {
        let span = |f: fn(&P) -> f64| {
            points.iter().map(f).fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
        };
        let ((x0, x1), (y0, y1)) = (span(|p| p.0), span(|p| p.1));
        let (c, size) = (((x0 + x1) / 2.0, (y0 + y1) / 2.0), (x1 - x0).max(y1 - y0));
        let points = points.iter().map(|p| ((p.0 - c.0) / size, (p.1 - c.1) / size)).collect();
        let mut d = Drawing { figure: Figure::Path { points, closed: true, smooth: false }, ..Default::default() };
        edit(&mut d);
        let (x, y) = self.fx(c);
        let size = size / self.unit();
        self.with(Layer::new(LayerKind::Drawing(d)).at(x, y, size))
    }

    /// Says what the last outline shows.
    pub fn named(mut self, name: &str) -> Cloth {
        self.coat.layers.last_mut().expect("follows an outline").name = name.into();
        self
    }

    pub fn rect(self, (x0, y0): P, (x1, y1): P, fill: impl Into<Fill>) -> Cloth {
        self.poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], fill)
    }

    pub fn disc(self, c: P, r: f64, fill: impl Into<Fill>) -> Cloth {
        let (x, y) = self.fx(c);
        let size = 2.0 * r / self.unit();
        let d = Drawing { figure: Figure::Ellipse { aspect: 1.0 }, fill: Some(fill.into()), ..Default::default() };
        self.with(Layer::new(LayerKind::Drawing(d)).at(x, y, size))
    }

    /// Any charge, `long` along its longer side.
    pub fn charge(self, id: &str, c: P, long: f64, fill: impl Into<Fill>, edit: impl FnOnce(&mut ChargeGroup)) -> Cloth {
        let (x, y) = self.fx(c);
        let size = long / self.unit();
        self.with(Layer::charge(id, fill).at(x, y, size).grp(edit))
    }

    /// A star with straight sides around `c`, one point up, then turned clockwise.
    pub fn star(self, s: Star, c: P, turn: f64, fill: impl Into<Fill>) -> Cloth {
        let (long, drop) = s.extent();
        let a = turn.to_radians();
        let c = (c.0 - drop * a.sin(), c.1 + drop * a.cos());
        self.charge("star", c, long, fill, |g| {
            g.params = s.params();
            g.transform.rotate = turn;
        })
    }

    /// `n` equal stars on a circle around `c`, the first one straight above it.
    pub fn stars_round(self, s: Star, n: u32, c: P, radius: f64, fill: impl Into<Fill>) -> Cloth {
        let (long, drop) = s.extent();
        let mut g = ChargeGroup { charge: "star".into(), fill: fill.into(), params: s.params(), ..Default::default() };
        (g.transform.x, g.transform.y) = self.fx((c.0, c.1 + drop));
        g.arrangement = Arrangement::of("circle", n);
        let u = self.unit();
        g.transform.size = 2.2 * radius / u;
        self.tuned(g, |t, k| t.size *= k, radius / u, long / u)
    }

    /// Like [`Cloth::stars_round`], each star with a point away from the middle.
    pub fn stars_turned(self, s: Star, n: u32, c: P, radius: f64, fill: impl Into<Fill> + Clone) -> Cloth {
        (0..n).fold(self, |cloth, i| {
            let turn = 360.0 * i as f64 / n as f64;
            let a = turn.to_radians();
            cloth.star(s, (c.0 + radius * a.sin(), c.1 - radius * a.cos()), turn, fill.clone())
        })
    }

    /// Lines of stars filling the field, like the fifty of the United States.
    pub fn star_field(self, s: Star, n: u32, fill: impl Into<Fill>) -> Cloth {
        let long = s.extent().0 / self.unit();
        let mut g = ChargeGroup { charge: "star".into(), fill: fill.into(), params: s.params(), ..Default::default() };
        g.arrangement = Arrangement::of("star_field", n);
        g.transform.size = 0.7;
        self.tuned(g, |_, _| (), 0.0, long)
    }

    /// Adjusts an arrangement until its copies have exactly the size asked for, and the first one
    /// the distance from the middle.
    fn tuned(self, mut g: ChargeGroup, widen: fn(&mut Transform, f64), radius: f64, long: f64) -> Cloth {
        let geom = shapes::geom(&Shape { ratio: self.w / self.h, ..Shape::of("flag") });
        let aspect = charges::aspect(&Document::default(), &g.charge, &g.params);
        for _ in 0..6 {
            let Some(first) = arrange::places(&g.arrangement, &g.transform, &geom, aspect).first().copied() else { break };
            let c = geom.at(g.transform.x, g.transform.y);
            widen(&mut g.transform, radius * geom.unit / (first.center - c).hypot().max(1e-6));
            g.arrangement.item *= long * geom.unit / first.size;
        }
        self.with(Layer::new(LayerKind::Charges(g)))
    }

    /// Another flag laid over a rectangle of this one.
    pub fn inset(self, (x0, y0): P, (x1, y1): P, coat: Coat) -> Cloth {
        let (x, y) = self.fx(((x0 + x1) / 2.0, (y0 + y1) / 2.0));
        let size = (x1 - x0).max(y1 - y0) / self.unit();
        let shape = Shape { ratio: (x1 - x0) / (y1 - y0), ..Shape::of("flag") };
        let i = Inset { shape, coat: Box::new(coat), ..Default::default() };
        self.with(Layer::new(LayerKind::Inset(i)).at(x, y, size))
    }

    /// Lettering with capitals `cap` high.
    pub fn text(self, text: &str, c: P, cap: f64, ink: Ink, edit: impl FnOnce(&mut TextItem)) -> Cloth {
        let (x, y) = self.fx(c);
        let size = cap / self.unit();
        self.with(Layer::text(text, ink).at(x, y, size).txt(edit))
    }
}

/// A straight-sided star measured by the circles through its points and its notches.
#[derive(Clone, Copy)]
pub struct Star {
    points: u32,
    outer: f64,
    /// Notches as a share of `outer`.
    inner: f64,
}

/// The regular five-pointed star with points on a circle of radius `r`.
pub fn star5(r: f64) -> Star {
    star(5, r, 0.381966)
}

pub fn star(points: u32, outer: f64, inner: f64) -> Star {
    Star { points, outer, inner }
}

impl Star {
    fn params(&self) -> ChargeParams {
        ChargeParams { points: Some(self.points), inner: Some(self.inner), ..Default::default() }
    }

    /// Longer side of its box, and how far below its middle the centre of the box lies.
    fn extent(&self) -> (f64, f64) {
        let at = |i: u32| TAU * i as f64 / self.points as f64;
        let max = |f: fn(f64) -> f64| (0..self.points).map(|i| f(at(i))).fold(f64::MIN, f64::max);
        let (side, up, down) = (max(f64::sin), 1.0, max(|a| -a.cos()));
        ((2.0 * side).max(up + down) * self.outer, (down - up) / 2.0 * self.outer)
    }
}

/// Points on a circle from one angle to another, in degrees clockwise from the top.
pub fn arc(c: P, r: f64, from: f64, to: f64) -> Vec<P> {
    let n = ((to - from).abs() / 6.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = (from + (to - from) * i as f64 / n as f64).to_radians();
            (c.0 + r * a.sin(), c.1 - r * a.cos())
        })
        .collect()
}

/// A crescent: the disc around `a` without the disc around `b`. The horns point towards `b`.
pub fn crescent(a: P, ra: f64, b: P, rb: f64) -> Vec<P> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy);
    // Bearing of `b` as seen from `a`, clockwise from the top.
    let to = dx.atan2(-dy).to_degrees();
    // Angle, seen from the middle of one circle, between the other middle and a crossing point.
    let open = |r: f64, s: f64| ((d * d + r * r - s * s) / (2.0 * d * r)).clamp(-1.0, 1.0).acos().to_degrees();
    let (outer, bite) = (open(ra, rb), open(rb, ra));
    let mut v = arc(a, ra, to + outer, to + 360.0 - outer);
    v.extend(arc(b, rb, to + 180.0 + bite, to + 180.0 - bite));
    v
}
