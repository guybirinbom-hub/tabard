//! Drawing kit for the ornament: materials with highlights and shadows, tone-on-tone lines.

use super::curve::*;
use crate::color::{Ink, Rgb};
use crate::model::Fill;
use crate::render::Ctx;
use crate::style;
use crate::svg::{d, num};
use kurbo::{Affine, BezPath, ParamCurve, Rect, Shape};

/// A paint with its family of tones.
#[derive(Clone, Debug)]
pub struct Mat {
    /// SVG paint of the untouched material.
    paint: String,
    rgb: Rgb,
    /// Outline colour: a dark relative of the material.
    pub line: Rgb,
    /// Metals get stronger contrast than cloth.
    metal: bool,
}

impl Mat {
    /// Lighter (`t` > 0) or darker (`t` < 0) relative, -1..1.
    pub fn tone(&self, t: f64) -> Rgb {
        let (h, s, l) = self.rgb.to_hsl();
        if t >= 0.0 {
            let glow = if s > 0.25 && self.metal { Rgb::hex(0xfff6d2) } else { Rgb::hex(0xfffaf0) };
            self.rgb.mix(glow, t * if self.metal { 0.85 } else { 0.5 })
        } else {
            let warm = if (20.0..70.0).contains(&h) { h - 14.0 } else { h };
            let deep = Rgb::from_hsl(warm, (s * 1.15).min(1.0), l * 0.26);
            self.rgb.mix(deep, -t)
        }
    }

    pub fn plain(&self) -> bool {
        self.paint.starts_with('#')
    }
}

/// How light falls over a shape: stops of (offset, tone), and the direction across its box.
#[derive(Clone, Copy, Debug)]
pub struct Shade(pub &'static str, &'static [(f64, f64)], Dir);

#[derive(Clone, Copy, Debug)]
enum Dir {
    Line(f64, f64, f64, f64),
    Ball,
}

/// Upright cylinder lit from the left.
pub const CYL: Shade = Shade(
    "cyl",
    &[(0.0, -0.45), (0.12, 0.0), (0.3, 0.75), (0.45, 0.2), (0.72, -0.45), (0.93, -0.8), (1.0, -0.5)],
    Dir::Line(0.0, 0.0, 1.0, 0.0),
);
/// Softer cylinder, for limbs and cloth.
pub const ROUND: Shade = Shade(
    "round",
    &[(0.0, -0.25), (0.3, 0.3), (0.6, -0.1), (1.0, -0.6)],
    Dir::Line(0.0, 0.0, 1.0, 0.15),
);
/// Bar lying down, light on its upper side.
pub const BAR: Shade = Shade(
    "bar",
    &[(0.0, 0.1), (0.25, 0.7), (0.5, 0.0), (0.85, -0.6), (1.0, -0.35)],
    Dir::Line(0.0, 0.0, 0.0, 1.0),
);
/// Light at the upper left, shade at the lower right.
pub const LIT: Shade =
    Shade("lit", &[(0.0, 0.55), (0.4, 0.05), (1.0, -0.6)], Dir::Line(0.1, 0.0, 0.75, 1.0));
/// Light above, dark below.
pub const FALL: Shade = Shade("fall", &[(0.0, 0.3), (0.45, 0.0), (1.0, -0.55)], Dir::Line(0.0, 0.0, 0.0, 1.0));
/// Dark above, light below: hollows and undersides.
pub const HOLLOW: Shade = Shade("hollow", &[(0.0, -0.9), (0.6, -0.55), (1.0, -0.2)], Dir::Line(0.0, 0.0, 0.0, 1.0));
pub const BALL: Shade = Shade("ball", &[(0.0, 0.95), (0.35, 0.25), (0.75, -0.35), (1.0, -0.7)], Dir::Ball);
pub const FLAT: Shade = Shade("flat", &[], Dir::Ball);

/// Builds markup in local coordinates, keeping track of its box.
pub struct Art<'c, 'd> {
    pub ctx: &'c mut Ctx<'d>,
    pub out: String,
    pub bounds: Option<Rect>,
    /// Local coordinates → document coordinates. Baked into the paths, so light and line widths
    /// stay the same when art is mirrored or scaled.
    pub at: Affine,
    /// Line width multiplier.
    pub weight: f64,
    /// Field unit in document coordinates, for pattern scale.
    unit: f64,
    /// Strength of highlights and shadows, 0 for flat styles.
    depth: f64,
}

impl<'c, 'd> Art<'c, 'd> {
    pub fn new(ctx: &'c mut Ctx<'d>, unit: f64) -> Art<'c, 'd> {
        let depth = style::modelling(ctx);
        Art { ctx, out: String::new(), bounds: None, at: Affine::IDENTITY, weight: 1.0, unit, depth }
    }

    /// Runs `f` with `a` applied on top of the current transform.
    pub fn with<R>(&mut self, a: Affine, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = self.at;
        self.at = saved * a;
        let r = f(self);
        self.at = saved;
        r
    }

    /// Runs `f` once as is and once mirrored left to right.
    pub fn twice(&mut self, mut f: impl FnMut(&mut Self)) {
        f(self);
        self.with(Affine::scale_non_uniform(-1.0, 1.0), f);
    }

    /// Limits what `f` draws to the inside of `p`.
    pub fn inside(&mut self, p: &BezPath, f: impl FnOnce(&mut Self)) {
        let outer = std::mem::take(&mut self.out);
        let bounds = self.bounds;
        f(self);
        self.bounds = bounds;
        let inner = std::mem::replace(&mut self.out, outer);
        if !inner.is_empty() {
            let q = self.at * p.clone();
            let id = self.ctx.clip(&q);
            self.out.push_str(&format!("<g clip-path=\"url(#{id})\">{inner}</g>"));
        }
    }

    /// Gives what `f` draws the style's relief and contact shadow, as one separate object.
    pub fn raised<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = std::mem::take(&mut self.out);
        let bounds = self.bounds.take();
        let r = f(self);
        let inner = std::mem::replace(&mut self.out, outer);
        if let Some(b) = self.bounds {
            let raised = style::relief(self.ctx, &inner, b, self.unit);
            self.out.push_str(&raised);
        } else {
            self.out.push_str(&inner);
        }
        self.bounds = match (bounds, self.bounds) {
            (Some(a), Some(b)) => Some(a.union(b)),
            (a, b) => a.or(b),
        };
        r
    }

    /// Marks what `f` draws as lettering; see [`Ctx::lettering`].
    pub fn lettering(&mut self, cap: f64, f: impl FnOnce(&mut Self)) {
        let outer = std::mem::take(&mut self.out);
        f(self);
        let inner = std::mem::replace(&mut self.out, outer);
        let scale = self.at.determinant().abs().sqrt();
        let inner = self.ctx.lettering(cap * scale, inner);
        self.out.push_str(&inner);
    }

    pub fn metal(&mut self, ink: Ink) -> Mat {
        self.mat(&Fill::Solid { ink }, true)
    }

    /// Lettering: stays readable in styles that show no colours.
    pub fn print(&mut self, ink: Ink) -> Mat {
        let paint = self.ctx.painting(style::Surface::Text, ink, |ctx| ctx.ink(ink, self.unit));
        let plain = self.mat(&Fill::Solid { ink }, false);
        // Hatching would eat small letters, and styles that hatch may show dark inks as bare paper.
        let bleached = self.ctx.rgb(ink).luminance() < 0.35 && plain.rgb.luminance() > 0.35;
        let paint = match paint.starts_with("url") {
            true if bleached => plain.line.css(),
            true => plain.rgb.css(),
            false => paint,
        };
        Mat { paint, ..plain }
    }

    pub fn metal_fill(&mut self, fill: &Fill) -> Mat {
        self.mat(fill, true)
    }

    pub fn cloth(&mut self, fill: &Fill) -> Mat {
        self.mat(fill, false)
    }

    pub fn dye(&mut self, ink: Ink) -> Mat {
        self.mat(&Fill::Solid { ink }, false)
    }

    fn mat(&mut self, fill: &Fill, metal: bool) -> Mat {
        let ink = fill.main_ink();
        let rgb = style::tone(self.ctx, ink);
        // Where the style models its charges with a sheen, this module's own shading replaces it.
        let paint = match fill {
            Fill::Solid { .. } if self.depth > 0.0 => rgb.css(),
            Fill::Solid { .. } => self.ctx.paint(fill, self.unit),
            // Fur and brocade on cloth repeat finer than on the field.
            _ => self.ctx.paint(fill, 0.55 * self.unit),
        };
        Mat { paint, rgb, line: style::line_for(self.ctx, ink), metal }
    }

    /// Paint for `m` under `s`; `None` when the shading has to be laid over the paint instead.
    fn shaded(&mut self, m: &Mat, s: Shade) -> Option<String> {
        if s.1.is_empty() || self.depth <= 0.0 {
            return Some(m.paint.clone());
        }
        if !m.plain() {
            return None;
        }
        let k = self.depth * if m.metal { 1.0 } else { 0.62 };
        let css: Vec<(f64, String)> = s.1.iter().map(|&(o, t)| (o, format!("stop-color=\"{}\"", m.tone(t * k).css()))).collect();
        Some(self.gradient(&format!("{}:{}:{}:{k}", s.0, m.rgb, m.metal), s.2, &css))
    }

    fn gradient(&mut self, key: &str, dir: Dir, stops: &[(f64, String)]) -> String {
        let body: String = stops.iter().map(|(o, c)| format!("<stop offset=\"{}\" {c}/>", num(*o))).collect();
        let id = self.ctx.def(&format!("ext:{key}"), |id| match dir {
            Dir::Line(x1, y1, x2, y2) => format!(
                "<linearGradient id=\"{id}\" x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\">{body}</linearGradient>"
            ),
            Dir::Ball => format!("<radialGradient id=\"{id}\" cx=\".5\" cy=\".5\" r=\".62\" fx=\".36\" fy=\".3\">{body}</radialGradient>"),
        });
        format!("url(#{id})")
    }

    /// Filled shape with its outline.
    pub fn fill(&mut self, p: &BezPath, m: &Mat, s: Shade) {
        self.draw(p, m, s, 1.0);
    }

    /// Filled shape without a line.
    pub fn face(&mut self, p: &BezPath, m: &Mat, s: Shade) {
        self.draw(p, m, s, 0.0);
    }

    fn draw(&mut self, p: &BezPath, m: &Mat, s: Shade, line: f64) {
        let q = self.at * p.clone();
        if q.elements().is_empty() || !q.is_finite() {
            return;
        }
        let w = self.width() * line;
        self.grow(q.bounding_box().inflate(w / 2.0, w / 2.0));
        let data = d(&q);
        let stroke = if w > 0.0 {
            format!(" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"", m.line.css(), num(w))
        } else {
            String::new()
        };
        match self.shaded(m, s) {
            Some(paint) => self.out.push_str(&format!("<path d=\"{data}\" fill=\"{paint}\"{stroke}/>")),
            None => {
                let k = self.depth * 0.6;
                let stops: Vec<(f64, String)> = s.1.iter().map(|&(o, t)| {
                    let c = if t >= 0.0 { "#fff8e8" } else { "#140a06" };
                    let a = t.abs() * k * if t >= 0.0 { 0.5 } else { 1.0 };
                    (o, format!("stop-color=\"{c}\" stop-opacity=\"{}\"", num(a)))
                }).collect();
                let over = self.gradient(&format!("over:{}:{k}", s.0), s.2, &stops);
                self.out.push_str(&format!(
                    "<path d=\"{data}\" fill=\"{}\"/><path d=\"{data}\" fill=\"{over}\"{stroke}/>", m.paint
                ));
            }
        }
    }

    /// Soft light and shadow across a shape: `stops` are (offset, strength), strength as in
    /// [`Art::tint`]. The direction is a line across the shape's box.
    pub fn glaze(&mut self, p: &BezPath, m: &Mat, line: (f64, f64, f64, f64), stops: &[(f64, f64)]) {
        let q = self.at * p.clone();
        if self.depth <= 0.0 || !q.is_finite() || q.elements().is_empty() {
            return;
        }
        let css: Vec<(f64, String)> = stops.iter().map(|&(o, t)| {
            let c = m.tone(if t < 0.0 { -0.95 } else { 0.95 });
            (o, format!("stop-color=\"{}\" stop-opacity=\"{}\"", c.css(), num((t.abs() * self.depth).min(1.0))))
        }).collect();
        let key = format!("glaze:{}:{}:{line:?}:{stops:?}", m.rgb, m.metal);
        let paint = self.gradient(&key, Dir::Line(line.0, line.1, line.2, line.3), &css);
        self.out.push_str(&format!("<path d=\"{}\" fill=\"{paint}\"/>", d(&q)));
    }

    fn width(&self) -> f64 {
        self.ctx.line().1 * self.weight
    }

    /// Patch of light (`t` > 0) or shadow (`t` < 0) laid over material `m`.
    pub fn tint(&mut self, p: &BezPath, m: &Mat, t: f64) {
        let q = self.at * p.clone();
        if self.depth <= 0.0 || !q.is_finite() || q.elements().is_empty() {
            return;
        }
        let c = m.tone(t.signum() * 0.95);
        self.out.push_str(&format!(
            "<path d=\"{}\" fill=\"{}\" fill-opacity=\"{}\"/>", d(&q), c.css(), num((t.abs() * self.depth).min(1.0))
        ));
    }

    /// Solid line art (slivers, small marks) in the material's line colour.
    pub fn ink(&mut self, p: &BezPath, m: &Mat) {
        let q = self.at * p.clone();
        if self.width() > 0.0 && q.is_finite() && !q.elements().is_empty() {
            self.out.push_str(&format!("<path d=\"{}\" fill=\"{}\"/>", d(&q), m.line.css()));
        }
    }

    /// Engraved line; `w` is relative to the normal line width.
    pub fn line(&mut self, p: &BezPath, m: &Mat, w: f64) {
        let q = self.at * p.clone();
        let w = w * self.width();
        if w <= 0.0 || !q.is_finite() || q.elements().is_empty() {
            return;
        }
        self.out.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            d(&q), m.line.css(), num(w)
        ));
    }

    /// Round bar of thickness `w` (local units) along a path, with an edge line and a glint.
    pub fn rod(&mut self, p: &BezPath, m: &Mat, w: f64) {
        let q = self.at * p.clone();
        if !q.is_finite() || q.elements().is_empty() {
            return;
        }
        let k = self.at.determinant().abs().sqrt();
        let w = w * k;
        self.grow(q.bounding_box().inflate(w / 2.0, w / 2.0));
        let data = d(&q);
        let lw = self.width() * 0.8;
        let glint = Affine::translate((-w * 0.14, -w * 0.16)) * q;
        let layer = |c: Rgb, w: f64, data: &str| {
            format!(
                "<path d=\"{data}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                c.css(), num(w)
            )
        };
        let mut s = layer(m.line, w + lw * 1.6, &data);
        s.push_str(&layer(m.tone(-0.4 * self.depth), w, &data));
        if self.depth > 0.0 {
            s.push_str(&layer(m.tone(0.05), w * 0.68, &d(&(Affine::translate((-w * 0.06, -w * 0.07)) * (self.at * p.clone())))));
            s.push_str(&layer(m.tone(0.7), w * 0.24, &d(&glint)));
        }
        self.out.push_str(&s);
    }

    /// Bead, pearl or rivet.
    pub fn bead(&mut self, x: f64, y: f64, r: f64, m: &Mat) {
        // Balls stay round when the art around them is foreshortened.
        let c = self.at.as_coeffs();
        let p = self.at * kurbo::Point::new(x, y);
        let r = r * c[2].hypot(c[3]);
        let saved = std::mem::replace(&mut self.at, Affine::IDENTITY);
        self.fill(&circle(p.x, p.y, r), m, BALL);
        self.at = saved;
    }

    /// Runs `f` and tells which box it filled.
    pub fn measured<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> (R, Option<Rect>) {
        let before = self.bounds.take();
        let r = f(self);
        let own = self.bounds;
        self.bounds = match (before, own) {
            (Some(a), Some(b)) => Some(a.union(b)),
            (a, b) => a.or(b),
        };
        (r, own)
    }

    pub fn grow(&mut self, r: Rect) {
        self.bounds = Some(self.bounds.map_or(r, |b| b.union(r)));
    }

    /// Takes the finished markup, leaving an empty canvas (bounds are kept).
    pub fn take(&mut self) -> String {
        std::mem::take(&mut self.out)
    }
}

/// A path and its mirror image, as one path if they meet on the axis.
fn joined(p: &BezPath) -> Vec<BezPath> {
    let single = p.elements().iter().filter(|e| matches!(e, kurbo::PathEl::MoveTo(_))).count() == 1;
    if !single {
        return vec![p.clone(), mirror(p)];
    }
    let ends = p.segments().fold(None, |e: Option<(f64, f64)>, s| Some((e.map_or(s.start().x, |e| e.0), s.end().x)));
    match ends {
        Some((_, x)) if x.abs() < 0.5 => {
            let mut q = p.clone();
            append(&mut q, &mirror(p).reverse_subpaths());
            vec![q]
        }
        Some((x, _)) if x.abs() < 0.5 => {
            let mut q = mirror(p).reverse_subpaths();
            append(&mut q, p);
            vec![q]
        }
        _ => vec![p.clone(), mirror(p)],
    }
}

/// Which material a drawing step uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum M {
    /// Main material.
    A,
    /// Trim.
    B,
    /// Accent: cap, gems, plume.
    C,
    /// Dark inside of something.
    Void,
}

/// One step of a drawing given as data. Paths are in the drawing's own coordinates; the `Sym`
/// variants take the right half of an outline, the `2` variants also draw the mirror image.
#[derive(Clone, Copy, Debug)]
pub enum Op {
    Fill(M, Shade, &'static str),
    Sym(M, Shade, &'static str),
    Fill2(M, Shade, &'static str),
    /// Light (positive) or shadow (negative).
    Tint(M, f64, &'static str),
    TintSym(M, f64, &'static str),
    Tint2(M, f64, &'static str),
    Line(M, f64, &'static str),
    Line2(M, f64, &'static str),
    /// Round bar of the given thickness.
    Rod(M, f64, &'static str),
    Rod2(M, f64, &'static str),
    /// Beads of a radius at each point.
    Dots(M, f64, &'static [(f64, f64)]),
    Dots2(M, f64, &'static [(f64, f64)]),
    /// Chain mail filling an outline.
    Mail(M, &'static str),
    MailSym(M, &'static str),
    /// Steps limited to an outline.
    In(&'static str, &'static [Op]),
    InSym(&'static str, &'static [Op]),
}

/// The materials that [`Op`]s refer to.
pub struct Mats {
    pub a: Mat,
    pub b: Mat,
    pub c: Mat,
    void: Mat,
}

impl Art<'_, '_> {
    pub fn mats(&mut self, a: Mat, b: Mat, c: Mat) -> Mats {
        let dark = a.tone(-1.0).mix(Rgb::hex(0x0d0a09), 0.6);
        let void = Mat { paint: dark.css(), rgb: dark, line: dark.mix(Rgb::BLACK, 0.4), metal: false };
        Mats { a, b, c, void }
    }

    pub fn play(&mut self, ops: &[Op], m: &Mats) {
        for op in ops {
            self.step(op, m);
        }
    }

    fn step(&mut self, op: &Op, m: &Mats) {
        let mat = |k: M| match k {
            M::A => &m.a,
            M::B => &m.b,
            M::C => &m.c,
            M::Void => &m.void,
        };
        match *op {
            Op::Fill(k, s, p) => self.fill(&pd(p), mat(k), s),
            Op::Sym(k, s, p) => self.fill(&sym(p), mat(k), s),
            Op::Fill2(k, s, p) => {
                self.fill(&pd(p), mat(k), s);
                self.fill(&mirror(&pd(p)), mat(k), s);
            }
            Op::Tint(k, t, p) => self.tint(&pd(p), mat(k), t),
            Op::TintSym(k, t, p) => self.tint(&sym(p), mat(k), t),
            Op::Tint2(k, t, p) => self.tint(&both(&pd(p)), mat(k), t),
            Op::Line(k, w, p) => self.line(&pd(p), mat(k), w),
            Op::Line2(k, w, p) => joined(&pd(p)).iter().for_each(|q| self.line(q, mat(k), w)),
            Op::Rod(k, w, p) => self.rod(&pd(p), mat(k), w),
            Op::Rod2(k, w, p) => {
                for q in joined(&pd(p)) {
                    self.rod(&q, mat(k), w);
                }
            }
            Op::Dots(k, r, at) => at.iter().for_each(|&(x, y)| self.bead(x, y, r, mat(k))),
            Op::Dots2(k, r, at) => at.iter().for_each(|&(x, y)| {
                self.bead(x, y, r, mat(k));
                self.bead(-x, y, r, mat(k));
            }),
            Op::Mail(k, p) => self.mail(&pd(p), mat(k)),
            Op::MailSym(k, p) => self.mail(&sym(p), mat(k)),
            Op::In(p, ops) => self.inside(&pd(p), |a| a.play(ops, m)),
            Op::InSym(p, ops) => self.inside(&sym(p), |a| a.play(ops, m)),
        }
    }

    /// Chain mail: rows of overlapping rings.
    fn mail(&mut self, p: &BezPath, m: &Mat) {
        self.fill(p, m, FALL);
        let b = p.bounding_box();
        let (w, h) = (17.0, 11.0);
        let (mut dark, mut light) = (BezPath::new(), BezPath::new());
        let rows = ((b.height() / h).ceil() as usize).min(60);
        let cols = ((b.width() / w).ceil() as usize + 1).min(60);
        for r in 0..rows {
            for c in 0..cols {
                let x = b.x0 + (c as f64 - if r % 2 == 0 { 0.0 } else { 0.5 }) * w;
                let y = b.y0 + r as f64 * h;
                dark.extend(pd("M0 0C0 9 4 13 8.5 13C13 13 17 9 17 0C15 6 12 8.5 8.5 8.5C5 8.5 2 6 0 0Z").iter().map(|e| Affine::translate((x, y)) * e));
                light.extend(pd("M2 1C3 6 5.5 8 8.5 8C10 8 12 7 13.5 5C12 6 10.5 6.2 8.5 6C6 5.6 4 4 2 1Z").iter().map(|e| Affine::translate((x, y)) * e));
            }
        }
        self.inside(p, |a| {
            a.tint(&rect(b.x0, b.y0, b.x1, b.y1), m, -0.25);
            a.tint(&dark, m, -0.75);
            a.tint(&light, m, 0.6);
        });
        self.line(p, m, 1.0);
    }
}
