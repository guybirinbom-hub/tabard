//! Building one repeat of a pattern.

use crate::color::Rgb;
use crate::shapes::mirrored;
use crate::svg::{d, num, parse_d};
use kurbo::{Affine, BezPath, ParamCurve as _, PathEl, Point, Vec2};
use std::fmt::Write;

/// The two colours of a pattern and quiet relatives of them, so that drawn detail stays
/// tone-on-tone in every palette and style.
pub struct Tones {
    /// Ground.
    pub a: Rgb,
    /// Figure.
    pub b: Rgb,
    /// Ink line around figures.
    pub line: Rgb,
}

impl Tones {
    pub fn new(a: Rgb, b: Rgb) -> Tones {
        Tones { a, b, line: deeper(b, 0.45) }
    }

    /// Between ground (0) and figure (1).
    pub fn mix(&self, t: f64) -> Rgb {
        self.a.mix(self.b, t)
    }
}

/// A warm shadow of a colour.
pub fn deeper(c: Rgb, t: f64) -> Rgb {
    c.mix(Rgb::hex(0x160b06), t)
}

/// A warm light on a colour.
pub fn lighter(c: Rgb, t: f64) -> Rgb {
    c.mix(Rgb::hex(0xfff3da), t)
}

pub struct Tile {
    pub w: f64,
    pub h: f64,
    /// Width of the tile as a fraction of the field's unit at scale 1.
    pub size: f64,
    pub body: String,
}

impl Tile {
    pub fn new(w: f64, h: f64, size: f64) -> Tile {
        Tile { w, h, size, body: String::new() }
    }

    /// Draws `art` (centred on the origin, reaching `reach` from it) at each place, repeated on
    /// the other side wherever it crosses an edge of the tile.
    pub fn stamp(&mut self, art: &str, reach: f64, places: &[(f64, f64)]) {
        for (x, y) in self.wrapped(reach, places) {
            let _ = write!(self.body, "<g transform=\"translate({} {})\">{art}</g>", num(x), num(y));
        }
    }

    /// [`Tile::stamp`] for chaining.
    pub fn with(mut self, art: &str, reach: f64, places: &[(f64, f64)]) -> Tile {
        self.stamp(art, reach, places);
        self
    }

    /// Places plus their repeats whose surroundings touch the tile, top to bottom.
    pub fn wrapped(&self, reach: f64, places: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let (nx, ny) = ((reach / self.w).ceil() as i32 + 1, (reach / self.h).ceil() as i32 + 1);
        let mut out = vec![];
        for j in -ny..=ny {
            for &(x, y) in places {
                for i in -nx..=nx {
                    let (x, y) = (x + i as f64 * self.w, y + j as f64 * self.h);
                    if x > -reach && x < self.w + reach && y > -reach && y < self.h + reach {
                        out.push((x, y));
                    }
                }
            }
        }
        out.sort_by(|p, q| p.1.total_cmp(&q.1).then(p.0.total_cmp(&q.0)));
        out
    }

    /// Draws markup that already covers the tile and its surroundings.
    pub fn add(&mut self, art: &str) {
        self.body.push_str(art);
    }
}

/// Filled path.
pub fn fill(d: &str, c: Rgb) -> String {
    format!("<path d=\"{d}\" fill=\"{c}\"/>")
}

/// Filled path with a line around it.
pub fn inked(d: &str, c: Rgb, line: Rgb, width: f64) -> String {
    format!("<path d=\"{d}\" fill=\"{c}\" stroke=\"{line}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>", num(width))
}

/// Line with round ends.
pub fn stroke(d: &str, c: Rgb, width: f64) -> String {
    format!(
        "<path d=\"{d}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
        num(width)
    )
}

pub fn dot(x: f64, y: f64, r: f64, c: Rgb) -> String {
    format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{c}\"/>", num(x), num(y), num(r))
}

pub fn rect(x: f64, y: f64, w: f64, h: f64, c: Rgb) -> String {
    format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{c}\"/>", num(x), num(y), num(w), num(h))
}

/// `art` moved, turned and scaled.
pub fn at(art: &str, x: f64, y: f64, degrees: f64, scale: f64) -> String {
    format!("<g transform=\"translate({} {}) rotate({}) scale({})\">{art}</g>", num(x), num(y), num(degrees), num(scale))
}

fn subpaths(p: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = vec![];
    for e in p.elements() {
        if matches!(e, PathEl::MoveTo(_)) {
            out.push(BezPath::new());
        }
        if let Some(l) = out.last_mut() {
            l.push(*e);
        }
    }
    out
}

/// Completes a drawing given by its right half: subpaths that start on the axis x = 0 are joined
/// to their mirror image, the others get a mirrored copy.
pub fn symmetric(right: &str) -> BezPath {
    let mut out = BezPath::new();
    for s in subpaths(&parse_d(right)) {
        let on_axis = matches!(s.elements()[0], PathEl::MoveTo(p) if p.x == 0.0);
        if on_axis && s.elements().last() != Some(&PathEl::ClosePath) {
            out.extend(mirrored(&s));
        } else {
            out.extend((Affine::scale_non_uniform(-1.0, 1.0) * s.clone()).elements().iter().copied());
            out.extend(s);
        }
    }
    out
}

/// [`symmetric`] as path data.
pub fn sym(right: &str) -> String {
    d(&symmetric(right))
}

/// Pen strokes along open curves: thin at both ends, swelling to `width` in between.
pub fn swash(paths: &str, width: f64) -> BezPath {
    let mut out = BezPath::new();
    for s in subpaths(&parse_d(paths)) {
        let mut line: Vec<Point> = vec![];
        for seg in s.segments() {
            line.extend((0..7).map(|i| seg.eval(i as f64 / 7.0)));
        }
        if let Some(PathEl::CurveTo(_, _, e) | PathEl::LineTo(e)) = s.elements().last() {
            line.push(*e);
        }
        if line.len() < 3 {
            continue;
        }
        let n = line.len() - 1;
        let side = |sign: f64| -> Vec<Point> {
            (0..=n)
                .map(|i| {
                    let along = (line[(i + 1).min(n)] - line[i.saturating_sub(1)]).normalize();
                    let t = i as f64 / n as f64;
                    let half = width * (0.16 + 0.34 * (std::f64::consts::PI * t.powf(0.8)).sin());
                    line[i] + Vec2::new(-along.y, along.x) * (half * sign)
                })
                .collect()
        };
        let mut points = side(1.0);
        points.extend(side(-1.0).into_iter().rev());
        out.extend(closed_curve(&points));
    }
    out
}

/// Right half of a symmetrical set of pen strokes, completed.
pub fn sym_swash(right: &str, width: f64) -> String {
    let p = swash(right, width);
    let mut both = Affine::scale_non_uniform(-1.0, 1.0) * p.clone();
    both.extend(p);
    d(&both)
}

/// Smooth closed curve through points.
pub fn closed_curve(v: &[Point]) -> BezPath {
    let n = v.len();
    let mut p = BezPath::new();
    p.move_to(v[0]);
    for i in 0..n {
        let (z, a, b, c) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n], v[(i + 2) % n]);
        p.curve_to(a + (b - z) / 6.0, b - (c - a) / 6.0, b);
    }
    p.close_path();
    p
}
