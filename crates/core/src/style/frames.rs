//! Decorative frames that follow any outline.
//!
//! Ornament is laid out on a [`Strip`]: the band between two offsets of the outline. It is cut into
//! sides at the corners and every side takes a whole number of repeats, so patterns meet neatly.

use super::shading::stitches;
use super::{line_for, sane, tint, tone};
use crate::color::Rgb;
use crate::geom::{flatten, inset, Geom};
use crate::render::Ctx;
use crate::svg::{d, num, parse_d};
use crate::util::Info;
use kurbo::{Affine, BezPath, PathEl, Point, Vec2};

/// A frame: how far it reaches outside the outline in its own units, how many thousandths of the
/// field such a unit is, and how to draw it.
type Entry = (Info, f64, f64, fn(&mut Pen));

const TABLE: &[Entry] = &[
    (Info::new("auto", "Match the style", "Frame"), 0.0, 1.0, |_| {}),
    (Info::new("none", "None", "Frame"), 0.0, 1.0, |_| {}),
    (Info::new("line", "Thin line", "Lines"), 4.0, 1.0, line),
    (Info::new("double_line", "Double line", "Lines"), 13.0, 1.0, double_line),
    (Info::new("triple_line", "Triple line", "Lines"), 24.0, 1.0, triple_line),
    (Info::new("rule", "Double rule", "Lines"), 4.0, 1.0, rule),
    (Info::new("thick", "Thick border", "Lines"), 22.0, 1.0, thick),
    (Info::new("wire", "Fine wire", "Lines"), 6.0, 1.0, wire),
    (Info::new("moulding", "Gilt moulding", "Mouldings"), 14.0, 1.0, moulding),
    (Info::new("picture", "Picture frame", "Mouldings"), 66.0, 1.25, picture),
    (Info::new("deco", "Art Deco steps", "Mouldings"), 52.0, 1.4, deco),
    (Info::new("egg_dart", "Egg and dart", "Mouldings"), 46.0, 1.5, egg_dart),
    (Info::new("lead", "Lead came", "Mouldings"), 14.0, 1.0, lead),
    (Info::new("merrowed", "Merrowed edge", "Cords and chains"), 20.0, 1.2, merrowed),
    (Info::new("rope", "Rope", "Cords and chains"), 24.0, 1.5, rope),
    (Info::new("chain", "Chain", "Cords and chains"), 26.0, 1.5, chain),
    (Info::new("beaded", "Beads", "Cords and chains"), 26.0, 1.4, beaded),
    (Info::new("ribbon", "Wound ribbon", "Cords and chains"), 26.0, 1.35, ribbon),
    (Info::new("stitched", "Stitched", "Cords and chains"), 4.0, 1.0, stitched),
    (Info::new("hem", "Sewn hem", "Cords and chains"), 2.0, 1.0, hem),
    (Info::new("studded", "Studded band", "Metalwork"), 34.0, 1.35, studded),
    (Info::new("jewelled", "Jewelled", "Metalwork"), 42.0, 1.45, jewelled),
    (Info::new("filigree", "Filigree", "Metalwork"), 44.0, 1.5, filigree),
    (Info::new("gear", "Gear teeth", "Metalwork"), 48.0, 1.35, gear),
    (Info::new("barbed", "Barbed wire", "Metalwork"), 26.0, 1.4, barbed),
    (Info::new("greek_key", "Greek key", "Patterned"), 44.0, 1.4, greek_key),
    (Info::new("celtic", "Celtic plait", "Patterned"), 44.0, 1.45, celtic),
    (Info::new("scalloped", "Scalloped", "Patterned"), 34.0, 1.5, scalloped),
    (Info::new("wavy", "Waves", "Patterned"), 30.0, 1.5, wavy),
    (Info::new("embattled", "Embattled", "Patterned"), 40.0, 1.45, embattled),
    (Info::new("laurel", "Laurel", "Foliage"), 52.0, 1.5, laurel),
    (Info::new("thorn_vine", "Thorned vine", "Foliage"), 54.0, 1.5, thorn_vine),
    (Info::new("baroque", "Baroque scrolls", "Foliage"), 72.0, 1.4, baroque),
    (Info::new("gothic", "Gothic cresting", "Foliage"), 80.0, 1.35, gothic),
    (Info::new("sunrays", "Glory of rays", "Special"), 118.0, 1.25, sunrays),
    (Info::new("neon", "Neon tube", "Special"), 60.0, 1.0, neon),
];

pub const ALL: &[Info] = &{
    let mut out = [TABLE[0].0; TABLE.len()];
    let mut i = 0;
    while i < TABLE.len() {
        out[i] = TABLE[i].0;
        i += 1;
    }
    out
};

/// The entry to draw, with `auto` replaced by what the style wants.
fn entry(ctx: &Ctx) -> &'static Entry {
    let find = |id: &str| TABLE.iter().find(|t| t.0.id == id);
    let k = super::kind(ctx);
    match ctx.doc.style.frame.as_str() {
        "none" => &TABLE[1],
        "auto" => find(if ctx.plan.cloth { k.rim.1 } else { k.rim.0 }).unwrap_or(&TABLE[1]),
        id => find(id).unwrap_or(&TABLE[1]),
    }
}

/// How far the document's frame reaches outside the outline, in thousandths of the unit.
pub fn outset(ctx: &Ctx) -> f64 {
    let e = entry(ctx);
    e.1 * e.2
}

pub fn draw(ctx: &mut Ctx, geom: &Geom) -> String {
    let e = entry(ctx);
    let k = super::kind(ctx);
    let ink = ctx.doc.style.frame_ink;
    let base = tone(ctx, ink);
    let line = line_for(ctx, ink);
    let mut pen = Pen {
        u: geom.unit / 1000.0 * e.2,
        cell: super::env(ctx, geom.unit).cell / e.2,
        geom,
        moulded: k.moulded && !ctx.opts.draft,
        shaded: k.moulded,
        base,
        light: if k.moulded { tint::bright(base, 0.8) } else { base },
        dark: if k.moulded { tint::deep(base, 0.42) } else { base.mix(line, 0.55) },
        ground: if k.moulded { tint::deep(base, 0.74) } else { line },
        line,
        gilt: String::new(),
        out: String::new(),
        ctx,
    };
    pen.gilt = pen.make_gilt();
    (e.3)(&mut pen);
    pen.out
}

struct Pen<'a, 'b, 'c> {
    ctx: &'a mut Ctx<'b>,
    geom: &'c Geom,
    /// Size of the frame's unit of length.
    u: f64,
    /// Side of the cells the style draws in, 0 if any detail shows.
    cell: f64,
    /// Cast in relief with a filter.
    moulded: bool,
    /// Uses light and dark shades.
    shaded: bool,
    base: Rgb,
    light: Rgb,
    dark: Rgb,
    /// Recessed background behind ornament.
    ground: Rgb,
    line: Rgb,
    /// Paint of the metal: a gradient across the whole frame.
    gilt: String,
    out: String,
}

impl Pen<'_, '_, '_> {
    fn make_gilt(&mut self) -> String {
        if !self.shaded {
            return self.base.css();
        }
        let c = self.base;
        let stops = super::paint::stop_list(&[
            (0.0, tint::bright(c, 1.0)),
            (0.22, c),
            (0.36, tint::deep(c, 0.2)),
            (0.52, tint::bright(c, 0.62)),
            (0.74, tint::deep(c, 0.2)),
            (0.9, tint::deep(c, 0.3)),
            (1.0, tint::bright(c, 0.35)),
        ]);
        let r = self.geom.rect;
        let id = self.ctx.def(&format!("gilt:{c}"), |id| {
            format!(
                "<linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">{stops}</linearGradient>",
                num(r.x0), num(r.y0), num(r.x1), num(r.y1)
            )
        });
        format!("url(#{id})")
    }

    /// The outline moved outwards by `t` thousandths.
    fn ring(&self, t: f64) -> BezPath {
        if t == 0.0 { self.geom.path.clone() } else { inset(&self.geom.path, -t * self.u) }
    }

    /// A line along the outline at offset `t`.
    fn stroke(&self, t: f64, width: f64, paint: &str) -> String {
        self.stroke_path(&self.ring(t), width, paint)
    }

    fn stroke_path(&self, p: &BezPath, width: f64, paint: &str) -> String {
        format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{paint}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
            d(p), num(width * self.u)
        )
    }

    fn fill(&self, p: &BezPath, paint: &str) -> String {
        format!("<path d=\"{}\" fill=\"{paint}\"/>", d(p))
    }

    /// Filled shape with a thin dark contour.
    fn piece(&self, p: &BezPath, paint: &str, contour: f64) -> String {
        format!(
            "<path d=\"{}\" fill=\"{paint}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
            d(p), self.line, num(contour * self.u)
        )
    }

    /// Adds markup drawn flat.
    fn flat(&mut self, s: String) {
        self.out.push_str(&s);
    }

    /// Adds markup in relief: rounded edges, highlights and a contact shadow.
    fn cast(&mut self, s: String) {
        self.cast_as(s, 2.4, 5.0);
    }

    fn cast_as(&mut self, s: String, soft: f64, depth: f64) {
        if !self.moulded {
            self.out.push_str(&s);
            return;
        }
        let u = self.u;
        let area = self.geom.rect.inflate(150.0 * u, 150.0 * u);
        let id = self.ctx.def(&format!("cast:{soft}:{depth}"), |id| {
            let mut fx = super::fx::Fx::new(u, 0);
            use super::fx::In;
            let h = fx.height(0.3, soft);
            let lit = fx.relief(In::Source, h, depth, 1.15);
            let lit = fx.shine(lit, h, depth, 20.0, 0.5, Rgb::hex(0xfff3d2));
            let lit = fx.comp("in", lit, In::Alpha);
            let sh = fx.shadow(In::Alpha, 4.0, 2.6, 4.6, Rgb::hex(0x0e0504), 0.6);
            fx.merge(&[sh, lit]);
            fx.finish(id, area)
        });
        self.out.push_str(&format!("<g filter=\"url(#{id})\">{s}</g>"));
    }

    /// Recessed band between two raised rods, the bed for most ornaments.
    fn bed(&mut self, from: f64, to: f64) {
        let (mid, w) = ((from + to) / 2.0, to - from);
        let ground = if self.shaded { self.ground } else { self.base.mix(self.line, 0.86) };
        self.flat(self.stroke(mid, w + 5.0, &self.line.css()) + &self.stroke(mid, w, &ground.css()));
    }

    fn rods(&mut self, from: f64, to: f64, w: f64) {
        let g = self.gilt.clone();
        self.cast(self.stroke(from, w, &g) + &self.stroke(to, w, &g));
    }

    fn strip(&self, from: f64, to: f64) -> Strip {
        Strip::new(&self.ring(from), &self.ring(to), (to - from) * self.u, self.u)
    }

    /// Repeats a motif along a band. Motif coordinates: x 0..`w` along the outline, y 0..`h` from
    /// the inner edge outwards.
    fn repeat(&self, s: &Strip, pitch: f64, w: f64, h: f64, art: &str) -> BezPath {
        let art = parse_d(art);
        let mut out = BezPath::new();
        for side in &s.sides {
            let n = s.count(side, pitch * self.u);
            for i in 0..n {
                warp(&art, &mut out, |x, y| side.at((i as f64 + x / w) / n as f64, y / h));
            }
        }
        out
    }

    /// Places rigid copies of `art` (centred on the origin, y up = outwards) at each step.
    fn place(&self, spots: &[Spot], art: &str) -> BezPath {
        let art = parse_d(art);
        let mut out = BezPath::new();
        for s in spots {
            let a = Affine::translate(s.at.to_vec2()) * Affine::rotate(s.turn) * Affine::scale(self.u);
            out.extend((a * art.clone()).iter());
        }
        out
    }
}

/// Position on the strip's centre line; `turn` makes "up" point outwards.
#[derive(Clone, Copy)]
struct Spot {
    at: Point,
    turn: f64,
}

/// One stretch between corners (or a whole smooth loop): matching runs of points on the inner and
/// outer edge of the band.
struct Side {
    inner: Run,
    outer: Run,
    /// How much longer the outer edge is because of the mitre at either end. Only motifs within
    /// `zone` of a corner lean into it; the rest stand upright.
    mitre: (f64, f64),
    zone: f64,
}

/// Points with their distance along the line.
struct Run {
    pts: Vec<Point>,
    dist: Vec<f64>,
}

impl Run {
    fn new(pts: Vec<Point>) -> Run {
        let mut dist = Vec::with_capacity(pts.len());
        let mut sum = 0.0;
        for (i, p) in pts.iter().enumerate() {
            if i > 0 {
                sum += p.distance(pts[i - 1]);
            }
            dist.push(sum);
        }
        Run { pts, dist }
    }

    fn len(&self) -> f64 {
        *self.dist.last().unwrap_or(&0.0)
    }

    /// Point at a fraction of the length.
    fn at(&self, f: f64) -> Point {
        let s = sane(f, 0.0, 1.0, 0.0) * self.len();
        let i = self.dist.partition_point(|d| *d < s).clamp(1, self.pts.len() - 1);
        let (a, b) = (self.dist[i - 1], self.dist[i]);
        self.pts[i - 1].lerp(self.pts[i], if b > a { ((s - a) / (b - a)).clamp(0.0, 1.0) } else { 0.0 })
    }
}

impl Side {
    /// `f` along the side, `t` from the inner (0) to the outer edge (1).
    fn at(&self, f: f64, t: f64) -> Point {
        let a = self.inner.at(f);
        a + (self.outer.at(self.across(f)) - a) * t
    }

    /// Fraction along the outer edge opposite fraction `f` of the inner one.
    fn across(&self, f: f64) -> f64 {
        let (inner, outer) = (self.inner.len(), self.outer.len());
        let (m0, m1) = self.mitre;
        let rest = outer - m0 - m1;
        if inner <= 0.0 || outer <= 0.0 || rest <= 0.1 * outer {
            return f;
        }
        let from = |f: f64, mitre: f64| mitre * (f * inner / self.zone.max(1e-9)).min(1.0) + f * rest;
        (if f <= 0.5 { from(f, m0) } else { outer - from(1.0 - f, m1) }) / outer
    }

    fn len(&self) -> f64 {
        (self.inner.len() + self.outer.len()) / 2.0
    }

    fn spot(&self, f: f64) -> Spot {
        let e = 0.004_f64.min(4.0 / self.len().max(1.0)).max(1e-5);
        let along = self.at((f + e).min(1.0), 0.5) - self.at((f - e).max(0.0), 0.5);
        Spot { at: self.at(f, 0.5), turn: along.atan2() }
    }
}

struct Strip {
    sides: Vec<Side>,
    /// Bisector direction at each corner, empty for smooth loops.
    corners: Vec<Spot>,
}

/// Turn that counts as a corner, radians.
const CORNER: f64 = 0.55;
/// More repeats than this per side are never drawn.
const MAX_REPEATS: usize = 900;

impl Strip {
    fn new(inner: &BezPath, outer: &BezPath, width: f64, u: f64) -> Strip {
        let mut s = Strip { sides: vec![], corners: vec![] };
        let (a, b) = (loops(inner, u), loops(outer, u));
        for (i, l) in a.iter().enumerate() {
            let twin = b.get(i).filter(|_| a.len() == b.len());
            s.add(l, twin, width, u);
        }
        s
    }

    fn add(&mut self, inner: &[Point], outer: Option<&Vec<Point>>, width: f64, u: f64) {
        let cuts = corners(inner, u);
        // Corners of the two edges pair up by nearness; if they do not, offset the inner edge.
        let pairs: Option<Vec<usize>> = outer.and_then(|o| {
            let there = corners(o, u);
            if there.len() != cuts.len() {
                return None;
            }
            cuts.iter()
                .map(|&c| there.iter().copied().min_by(|a, b| o[*a].distance(inner[c]).total_cmp(&o[*b].distance(inner[c]))))
                .collect()
        });
        let runs = |poly: &[Point], cuts: &[usize]| -> Vec<Run> {
            let n = poly.len();
            if cuts.is_empty() {
                return vec![Run::new((0..=n).map(|i| poly[i % n]).collect())];
            }
            (0..cuts.len())
                .map(|i| {
                    let (a, b) = (cuts[i], cuts[(i + 1) % cuts.len()]);
                    let steps = (b + n - a) % n;
                    Run::new((0..=if steps == 0 { n } else { steps }).map(|k| poly[(a + k) % n]).collect())
                })
                .collect()
        };
        let ins = runs(inner, &cuts);
        let outs = match (outer, pairs) {
            (Some(o), Some(p)) if !p.is_empty() => runs(o, &p),
            (Some(o), Some(_)) => {
                // Smooth loop: start the outer edge next to the inner one's start.
                let from = (0..o.len()).min_by(|a, b| o[*a].distance(inner[0]).total_cmp(&o[*b].distance(inner[0]))).unwrap_or(0);
                vec![Run::new((0..=o.len()).map(|i| o[(from + i) % o.len()]).collect())]
            }
            _ => ins.iter().map(|r| offset_run(r, width)).collect(),
        };
        for (inner, outer) in ins.into_iter().zip(outs) {
            if inner.pts.len() > 1 && outer.pts.len() > 1 {
                let zone = (1.5 * width).min(0.5 * inner.len());
                self.sides.push(Side { inner, outer, mitre: (0.0, 0.0), zone });
            }
        }
        if !cuts.is_empty() {
            let n = self.sides.len();
            let first = n - cuts.len().min(n);
            for i in first..n {
                let prev = if i == first { n - 1 } else { i - 1 };
                let (a, b) = (self.sides[prev].spot(1.0).turn, self.sides[i].spot(0.0).turn);
                let miter = width * ((b - a).sin().atan2((b - a).cos()) / 2.0).tan().clamp(-3.0, 3.0);
                self.sides[prev].mitre.1 = miter;
                self.sides[i].mitre.0 = miter;
                let mid = (Vec2::from_angle(a) + Vec2::from_angle(b)).atan2();
                self.corners.push(Spot { at: self.sides[i].at(0.0, 0.5), turn: mid });
            }
        }
    }

    fn count(&self, side: &Side, pitch: f64) -> usize {
        ((side.len() / pitch.max(1e-6)).round() as usize).clamp(1, MAX_REPEATS)
    }

    /// Evenly spaced spots; `phase` 0 puts one on each corner, 0.5 keeps clear of them.
    fn spots(&self, pitch: f64, phase: f64) -> Vec<Spot> {
        let mut out = vec![];
        for s in &self.sides {
            let n = self.count(s, pitch);
            for i in 0..n {
                let f = (i as f64 + phase) / n as f64;
                let corner = f == 0.0 && !self.corners.is_empty();
                out.push(if corner { Spot { at: s.at(0.0, 0.5), ..s.spot(0.0) } } else { s.spot(f) });
            }
        }
        out
    }
}

/// Outline as polygons, all running clockwise on screen, with even point spacing.
fn loops(p: &BezPath, u: f64) -> Vec<Vec<Point>> {
    let mut out = vec![];
    for mut poly in flatten(p, 0.12 * u) {
        let area: f64 = (0..poly.len()).map(|i| poly[i].to_vec2().cross(poly[(i + 1) % poly.len()].to_vec2())).sum();
        if area.abs() < 900.0 * u * u {
            continue;
        }
        if area < 0.0 {
            poly.reverse();
        }
        poly.dedup_by(|a, b| a.distance(*b) < 0.05 * u);
        if poly.len() > 2 {
            out.push(poly);
        }
    }
    out
}

/// Indices of the vertices where the direction changes sharply within a few thousandths.
fn corners(poly: &[Point], u: f64) -> Vec<usize> {
    let n = poly.len();
    let reach = 7.0 * u;
    let walk = |from: usize, step: usize| {
        let (mut i, mut left) = (from, reach);
        loop {
            let j = (i + step) % n;
            let l = poly[i].distance(poly[j]);
            if l >= left || j == from {
                return poly[i].lerp(poly[j], if l > 0.0 { (left / l).min(1.0) } else { 0.0 });
            }
            left -= l;
            i = j;
        }
    };
    let turn: Vec<f64> = (0..n)
        .map(|i| {
            let (a, b) = (poly[i] - walk(i, n - 1), walk(i, 1) - poly[i]);
            a.cross(b).atan2(a.dot(b)).abs()
        })
        .collect();
    let mut out: Vec<usize> = vec![];
    for i in 0..n {
        if turn[i] < CORNER {
            continue;
        }
        // Of several vertices describing one corner keep the sharpest.
        match out.last().copied() {
            Some(l) if poly[l].distance(poly[i]) < 2.0 * reach => {
                if turn[i] > turn[l] {
                    *out.last_mut().expect("just seen") = i;
                }
            }
            _ => out.push(i),
        }
    }
    if out.len() > 1 && poly[out[0]].distance(poly[out[out.len() - 1]]) < 2.0 * reach {
        let drop_first = turn[out[0]] < turn[out[out.len() - 1]];
        if drop_first { out.remove(0); } else { out.pop(); }
    }
    out
}

fn offset_run(r: &Run, by: f64) -> Run {
    let n = r.pts.len();
    let pts = (0..n)
        .map(|i| {
            let t = (r.pts[(i + 1).min(n - 1)] - r.pts[i.saturating_sub(1)]).normalize();
            let normal = Vec2::new(t.y, -t.x);
            if normal.is_finite() { r.pts[i] + normal * by } else { r.pts[i] }
        })
        .collect();
    Run::new(pts)
}

/// Bends a path through `map`, subdividing so that straight lines follow the bend.
fn warp(art: &BezPath, out: &mut BezPath, map: impl Fn(f64, f64) -> Point) {
    let m = |p: Point| map(p.x, p.y);
    let mut last = Point::ZERO;
    let mut start = Point::ZERO;
    for el in art.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                out.move_to(m(p));
                (last, start) = (p, p);
            }
            PathEl::LineTo(p) => {
                for i in 1..=5 {
                    out.line_to(m(last.lerp(p, i as f64 / 5.0)));
                }
                last = p;
            }
            PathEl::QuadTo(a, p) => {
                out.quad_to(m(a), m(p));
                last = p;
            }
            PathEl::CurveTo(a, b, p) => {
                out.curve_to(m(a), m(b), m(p));
                last = p;
            }
            PathEl::ClosePath => {
                for i in 1..=5 {
                    out.line_to(m(last.lerp(start, i as f64 / 5.0)));
                }
                out.close_path();
                last = start;
            }
        }
    }
}

fn circle(r: f64) -> String {
    format!("M{r} 0A{r} {r} 0 1 1 -{r} 0A{r} {r} 0 1 1 {r} 0Z")
}

// Lines

fn line(p: &mut Pen) {
    let w = if p.ctx.plan.line_width > 0.0 { (p.ctx.plan.line_width / p.u).max(0.5) * 1.6 } else { 0.0 };
    let c = super::line_for(p.ctx, p.ctx.doc.coat.parts.first().map_or("azure".into(), |x| x.fill.main_ink()));
    if w > 0.0 {
        p.flat(p.stroke(0.0, w, &c.css()));
    }
}

fn double_line(p: &mut Pen) {
    let (c, g) = (p.line.css(), p.gilt.clone());
    p.flat(p.stroke(2.0, 21.0, &c));
    p.cast_as(p.stroke(8.0, 5.5, &g) + &p.stroke(-4.0, 5.5, &g), 1.1, 4.0);
}

fn triple_line(p: &mut Pen) {
    let (c, g) = (p.line.css(), p.gilt.clone());
    p.flat(p.stroke(6.0, 35.0, &c));
    p.cast_as(p.stroke(18.5, 5.0, &g) + &p.stroke(6.0, 9.0, &g) + &p.stroke(-6.5, 5.0, &g), 1.3, 4.0);
}

/// Thick and thin line inside the edge, the printer's plain border.
fn rule(p: &mut Pen) {
    let c = p.line.css();
    p.flat(p.stroke(-1.5, 7.5, &c) + &p.stroke(-13.0, 1.9, &c));
}

/// Grey lead with a rounded face.
fn lead(p: &mut Pen) {
    p.flat(p.stroke(3.0, 24.0, "#0f0f11"));
    p.cast_as(p.stroke(3.0, 21.0, "#4b4d52"), 3.6, 6.0);
}

/// Dense overlock stitches wrapped round the edge of a patch.
fn merrowed(p: &mut Pen) {
    let (c, k) = (p.base.css(), p.line.css());
    p.flat(p.stroke(1.0, 36.0, &k));
    p.cast_as(p.stroke(1.0, 33.0, &c), 6.0, 9.0);
    let s = p.strip(-16.0, 18.0);
    let gaps = p.repeat(&s, 7.0, 7.0, 34.0, "M0 1C1.2 12 3.2 22 5 33");
    let shine = p.repeat(&s, 7.0, 7.0, 34.0, "M3 6C4.2 13 5.6 20 7 27");
    let faint = |s: String, o: &str| s.replace("/>", &format!(" stroke-opacity=\"{o}\"/>"));
    let lines = faint(p.stroke_path(&gaps, 1.7, &k), ".55") + &faint(p.stroke_path(&shine, 1.5, &tint::bright(p.base, 0.9).css()), ".45");
    p.flat(lines);
}

fn thick(p: &mut Pen) {
    let (c, g) = (p.line.css(), p.gilt.clone());
    // A line finer than the style's grid would come out as dots.
    p.flat(p.stroke(4.0, 27.0 + 2.0 * p.cell.max(3.5), &c));
    p.cast(p.stroke(4.0, 27.0, &g));
}

fn wire(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    p.flat(p.stroke(0.0, 9.0, &c));
    p.cast_as(p.stroke(0.0, 6.0, &g), 1.2, 4.0);
}

// Mouldings

/// Rounded gilt rim with a turned groove, and a hair-thin fillet inside it.
fn moulding(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    p.flat(p.stroke(1.0, 25.0, &c));
    p.cast(p.stroke(1.0, 22.0, &g));
    let (deep, lit) = (p.dark.mix(p.ground, 0.5).css(), p.light.css());
    p.flat(p.stroke(5.2, 1.7, &deep) + &p.stroke(3.8, 0.9, &lit));
    // Spiky outlines have no room for a second line.
    if p.strip(-1.0, 1.0).corners.len() > 9 {
        return;
    }
    // Drawn, not cast: too thin for a filter at small sizes.
    p.flat(p.stroke(-32.0, 8.4, &c) + &p.stroke(-31.0, 5.0, &g) + &p.stroke(-30.2, 1.6, &lit));
}

/// Wide frame: quirk, hollow, torus and an outer lip.
fn picture(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let (dark, mid) = (p.dark.css(), p.dark.mix(p.base, 0.5).css());
    p.flat(p.stroke(27.0, 78.0, &c));
    p.cast_as(p.stroke(27.0, 74.0, &g), 5.0, 9.0);
    p.flat(p.stroke(20.0, 24.0, &dark) + &p.stroke(18.0, 17.0, &mid));
    p.cast_as(p.stroke(-6.0, 9.0, &g), 1.8, 5.0);
    p.cast_as(p.stroke(41.0, 17.0, &g), 4.0, 9.0);
    let beads = p.place(&p.strip(13.0, 25.0).spots(13.0 * p.u, 0.0), &circle(4.6));
    p.cast_as(p.fill(&beads, &g), 1.4, 4.0);
}

fn deco(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let k = p.ground.css();
    p.flat(p.stroke(21.0, 58.0, &c));
    p.flat(p.stroke(21.0, 54.0, &k));
    for (t, w) in [(-3.0, 5.0), (7.0, 3.0), (43.0, 9.0)] {
        p.cast_as(p.stroke(t, w, &g), 1.2, 4.0);
    }
    // Fans of three bars, a speciality of the period.
    let s = p.strip(11.0, 38.0);
    let fans = p.repeat(&s, 62.0, 62.0, 27.0, "M27 0L29 27H33L35 0ZM15 0L6 27H12L21 0ZM47 0L56 27H50L41 0Z");
    p.cast_as(p.fill(&fans, &g), 1.0, 3.0);
}

fn egg_dart(p: &mut Pen) {
    p.bed(-6.0, 38.0);
    let g = p.gilt.clone();
    let s = p.strip(-1.0, 32.0);
    let shell = p.repeat(&s, 44.0, 44.0, 33.0, "M4 33C2 12 12 1 22 1C32 1 42 12 40 33H36C37 14 30 6 22 6C14 6 7 14 8 33Z");
    let egg = p.repeat(&s, 44.0, 44.0, 33.0, "M22 9C29 9 34 18 34 33H10C10 18 15 9 22 9Z");
    let dart = p.repeat(&s, 44.0, 44.0, 33.0, "M0 0L3.5 10L1.5 12V33H-1.5V12L-3.5 10Z");
    p.cast_as(p.fill(&shell, &g) + &p.fill(&dart, &g), 1.4, 4.0);
    p.cast_as(p.fill(&egg, &g), 3.6, 9.0);
    p.rods(-6.0, 38.0, 8.0);
}

// Cords and chains

fn rope(p: &mut Pen) {
    let c = p.line.css();
    p.flat(p.stroke(7.0, 29.0, &c));
    p.flat(p.stroke(7.0, 25.0, &p.dark.css()));
    let g = p.gilt.clone();
    let s = p.strip(-6.0, 20.0);
    let strand = p.repeat(&s, 21.0, 21.0, 26.0, "M-9 3C-6 -1 0 -1 5 2C14 7 20 17 28 21C30 23 30 26 26 26C18 27 11 25 5 19C-1 13 -5 8 -9 3Z");
    p.cast_as(p.piece(&strand, &g, 1.4), 2.6, 6.0);
    let fibre = p.repeat(&s, 21.0, 21.0, 26.0, "M-4 3C4 5 13 17 22 22M1 2.5C9 7 17 18 26 23");
    p.flat(p.stroke_path(&fibre, 0.9, &p.dark.mix(p.line, 0.35).css()));
}

fn chain(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(-8.0, 22.0);
    let flat = s.spots(43.0 * p.u, 0.0);
    let edge = s.spots(43.0 * p.u, 0.5);
    // Links seen face on alternate with links seen from the side.
    let oval = "M-17 0C-17 -9 -9 -12 0 -12C9 -12 17 -9 17 0C17 9 9 12 0 12C-9 12 -17 9 -17 0Z";
    let ring = p.place(&flat, oval);
    p.cast_as(p.stroke_path(&ring, 9.0, &c) + &p.stroke_path(&ring, 6.4, &g), 1.8, 5.0);
    let bar = p.place(&edge, "M-15 -3.4H15A3.4 3.4 0 0 1 15 3.4H-15A3.4 3.4 0 0 1 -15 -3.4Z");
    p.cast_as(p.piece(&bar, &g, 1.6), 1.6, 5.0);
}

fn beaded(p: &mut Pen) {
    p.bed(-5.0, 19.0);
    let g = p.gilt.clone();
    p.rods(-5.0, 19.0, 4.5);
    let s = p.strip(-5.0, 19.0);
    let beads = p.place(&s.spots(19.5 * p.u, 0.0), &circle(8.2));
    p.cast_as(p.fill(&beads, &g), 2.8, 7.0);
}

fn ribbon(p: &mut Pen) {
    let c = p.line.css();
    p.flat(p.stroke(8.0, 26.0, &c));
    let g = p.gilt.clone();
    p.cast_as(p.stroke(8.0, 21.0, &g), 3.0, 6.0);
    let s = p.strip(-4.5, 20.5);
    let band = p.repeat(&s, 62.0, 62.0, 25.0, "M4 -1.5L32 -1.5C40 8 46 17 56 26.5L28 26.5C18 17 12 8 4 -1.5Z");
    let cloth = tone(p.ctx, "gules".into());
    let (hi, lo) = (tint::bright(cloth, 0.35).css(), line_for(p.ctx, "gules".into()));
    let paint = if p.shaded { cloth } else { p.line.mix(p.base, 0.12) };
    p.cast_as(
        format!("<path d=\"{}\" fill=\"{paint}\" stroke=\"{lo}\" stroke-width=\"{}\"/>", d(&band), num(1.5 * p.u)),
        2.2,
        5.0,
    );
    if p.shaded {
        let edge = p.repeat(&s, 62.0, 62.0, 25.0, "M10 1C18 9 24 17 33 24M27 1C35 9 41 17 50 24");
        p.flat(p.stroke_path(&edge, 1.3, &hi));
    }
}

fn stitched(p: &mut Pen) {
    let c = p.line.css();
    p.flat(p.stroke(0.0, 4.5, &c));
    let data = d(&p.ring(-15.0));
    let (dash, gap) = (num(15.0 * p.u), num(9.0 * p.u));
    let thread = |o: f64, w: f64, paint: &str| {
        format!(
            "<path d=\"{data}\" transform=\"translate({0} {0})\" fill=\"none\" stroke=\"{paint}\" stroke-width=\"{1}\" \
             stroke-dasharray=\"{dash} {gap}\" stroke-linecap=\"round\"/>",
            num(o * p.u), num(w * p.u)
        )
    };
    let s = thread(1.6, 6.4, &c) + &thread(0.0, 5.0, &p.base.css());
    let s = if p.shaded { s + &thread(-0.9, 1.4, &p.light.css()) } else { s };
    p.flat(s);
}

/// Doubled edge of a flag, held by two rows of stitches.
fn hem(p: &mut Pen) {
    let band = p.ring(-22.0);
    let shade = |t: f64, w: f64, c: &str, o: f64| {
        p.stroke(t, w, c).replace("/>", &format!(" stroke-opacity=\"{}\"/>", num(o)))
    };
    let mut s = String::new();
    // The turned-in edge casts a thin shadow on the single layer of cloth.
    s.push_str(&shade(-24.5, 4.0, "#0b0710", 0.2));
    s.push_str(&p.stroke_path(&band, 1.6, "#fff8e8").replace("/>", " stroke-opacity=\".2\"/>"));
    s.push_str(&shade(-2.6, 6.0, "#0b0710", 0.17));
    s.push_str(&shade(-0.8, 1.8, "#0b0710", 0.5));
    for t in [-6.5, -18.0] {
        s.push_str(&stitches(&d(&p.ring(t)), p.u, 0.85));
    }
    p.flat(s);
}

// Metalwork

fn studded(p: &mut Pen) {
    let g = p.gilt.clone();
    let (c, k) = (p.line.css(), p.ground.css());
    p.flat(p.stroke(10.0, 45.0, &c));
    p.cast_as(p.stroke(10.0, 41.0, &if p.shaded { p.dark.css() } else { k }), 2.6, 6.0);
    p.rods(-7.0, 27.0, 3.4);
    let s = p.strip(-10.0, 30.0);
    let studs = p.place(&s.spots(46.0 * p.u, 0.0), &circle(10.0));
    p.flat(p.fill(&p.place(&s.spots(46.0 * p.u, 0.0), &circle(12.6)), &c));
    p.cast_as(p.fill(&studs, &g), 3.8, 9.0);
    let pins = p.place(&s.spots(46.0 * p.u, 0.5), &circle(3.2));
    p.cast_as(p.fill(&pins, &g), 1.4, 5.0);
}

fn jewelled(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    p.flat(p.stroke(14.0, 56.0, &c));
    p.cast_as(p.stroke(14.0, 52.0, &g), 3.0, 6.0);
    p.flat(p.stroke(14.0, 33.0, &p.dark.css()));
    let s = p.strip(-8.0, 36.0);
    let pearl = p.place(&s.spots(58.0 * p.u, 0.5), "M5 -8A5 5 0 1 1 -5 -8A5 5 0 1 1 5 -8ZM5 8A5 5 0 1 1 -5 8A5 5 0 1 1 5 8Z");
    p.cast_as(p.piece(&pearl, if p.shaded { "#f3ece0" } else { "#fff" }, 0.8), 2.0, 5.0);
    let spots = s.spots(58.0 * p.u, 0.0);
    // Cabochons in turned settings, ruby and sapphire by turns.
    let oval = |rx: f64, ry: f64| format!("M{rx} 0A{rx} {ry} 0 1 1 -{rx} 0A{rx} {ry} 0 1 1 {rx} 0Z");
    p.cast_as(p.piece(&p.place(&spots, &oval(18.5, 14.5)), &g, 1.2), 1.6, 5.0);
    for (i, ink) in ["gules", "azure"].into_iter().enumerate() {
        let some: Vec<Spot> = spots.iter().copied().skip(i).step_by(2).collect();
        let gem = tone(p.ctx, ink.into());
        let edge = line_for(p.ctx, ink.into());
        let set = p.place(&some, &oval(13.5, 9.8));
        p.flat(format!("<path d=\"{}\" fill=\"{gem}\" stroke=\"{edge}\" stroke-width=\"{}\"/>", d(&set), num(1.6 * p.u)));
        if p.shaded {
            // Light glows through the far side and glints on the near one.
            let glow = p.place(&some, "M-9 3C-5 9 5 9 10 2C6 5 -4 6 -9 3Z");
            p.flat(p.fill(&glow, &tint::bright(gem, 0.9).css()).replace("/>", " fill-opacity=\".75\"/>"));
            let glint = p.place(&some, "M-9 -2C-7 -6 -3 -7.4 1 -7.2C-3 -5 -6 -3.6 -9 -2Z");
            p.flat(p.fill(&glint, "#fff").replace("/>", " fill-opacity=\".85\"/>"));
        }
    }
}

fn filigree(p: &mut Pen) {
    p.bed(-7.0, 37.0);
    let g = p.gilt.clone();
    let s = p.strip(-3.0, 33.0);
    // Paired scrolls either side of a small palmette.
    let half = "M0 2C10 2 22 8 24 19C25 27 17 31 12 27C8 23 12 17 16 20M24 19C28 6 38 2 42 9C44 14 38 18 35 14M0 34C5 28 8 22 6 14";
    let mirrored: String = {
        let mut a = parse_d(half);
        a.apply_affine(Affine::new([-1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        d(&a)
    };
    let art = parse_d(&format!("{half}{mirrored}"));
    let shifted = d(&(Affine::translate((44.0, 0.0)) * art));
    let wire = p.repeat(&s, 88.0, 88.0, 36.0, &shifted);
    p.cast_as(p.stroke_path(&wire, 3.5, &g), 1.0, 4.0);
    let beads = p.repeat(&s, 88.0, 88.0, 36.0, "M44 25L48 31L44 36L40 31ZM0 0L4 6L0 12L-4 6ZM0 22L3 27L0 32L-3 27Z");
    p.cast_as(p.fill(&beads, &g), 1.0, 4.0);
    p.rods(-7.0, 37.0, 5.5);
}

fn gear(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(10.0, 44.0);
    let teeth = p.repeat(&s, 52.0, 52.0, 34.0, "M0 0V34H9L11 33C13 22 15 12 18 0ZM52 0V34H43L41 33C39 22 37 12 34 0Z");
    let all = p.stroke(3.0, 28.0, &c) + &p.piece(&teeth, &c, 6.0);
    p.flat(all);
    p.cast_as(p.fill(&teeth, &g) + &p.stroke(3.0, 23.0, &g), 2.6, 6.0);
    p.flat(p.stroke(3.0, 7.0, &p.dark.css()) + &p.stroke(3.0, 2.0, &p.ground.css()));
    let holes = p.place(&p.strip(-3.0, 9.0).spots(104.0 * p.u, 0.25), &circle(5.4));
    p.cast_as(p.piece(&holes, &g, 1.6), 1.6, 5.0);
}

fn barbed(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(-6.0, 6.0);
    // Two wires twisted round each other.
    let a = p.repeat(&s, 30.0, 30.0, 12.0, "M0 3C5 3 10 9 15 9C20 9 25 3 30 3");
    let b = p.repeat(&s, 30.0, 30.0, 12.0, "M0 9C5 9 10 3 15 3C20 3 25 9 30 9");
    for w in [&a, &b] {
        p.cast_as(p.stroke_path(w, 6.0, &c) + &p.stroke_path(w, 3.8, &g), 1.1, 4.0);
    }
    let spots = s.spots(92.0 * p.u, 0.5);
    let barbs = p.place(&spots, "M-3 -6L-13 -24L-8 -4ZM5 -7L15 -23L10 -5ZM-9 5L-17 21L-3 8ZM6 6L12 24L11 4Z");
    let coil = p.place(&spots, "M-9 -7C-6 -10 -4 -6 -5 0C-6 6 -8 9 -5 9M-3 -8C0 -11 2 -6 1 0C0 6 -2 9 1 9M3 -8C6 -11 8 -6 7 0C6 6 4 9 7 9");
    p.cast_as(p.piece(&barbs, &g, 1.8), 1.2, 4.0);
    p.cast_as(p.stroke_path(&coil, 5.6, &c) + &p.stroke_path(&coil, 3.6, &g), 1.0, 4.0);
}

// Patterned

fn greek_key(p: &mut Pen) {
    p.bed(-6.0, 36.0);
    let g = p.gilt.clone();
    let s = p.strip(-1.0, 31.0);
    let key = p.repeat(&s, 48.0, 48.0, 32.0, "M0 4H40V26H14V13H28M0 4V28M0 28H-8");
    let stroke = p.stroke_path(&key, 5.4, &g).replace("stroke-linejoin=\"round\" stroke-linecap=\"round\"", "stroke-linejoin=\"miter\" stroke-linecap=\"butt\"");
    p.cast_as(stroke, 1.0, 4.0);
    corner_blocks(p, &s, 23.0);
    p.rods(-6.0, 36.0, 5.0);
}

/// Square bosses with a rosette that cover where two runs of pattern meet.
fn corner_blocks(p: &mut Pen, s: &Strip, half: f64) {
    if s.corners.is_empty() {
        return;
    }
    let g = p.gilt.clone();
    let boss = format!("M0 -{h}L{h} 0L0 {h}L-{h} 0Z", h = half * 1.18);
    let turned: Vec<Spot> = s.corners.clone();
    p.cast_as(p.piece(&p.place(&turned, &boss), &p.dark.css(), 2.2), 2.0, 6.0);
    let petals = "M0 0C-7 -5 -6 -13 0 -16C6 -13 7 -5 0 0C5 -7 13 -6 16 0C13 6 5 7 0 0C7 5 6 13 0 16C-6 13 -7 5 0 0C-5 7 -13 6 -16 0C-13 -6 -5 -7 0 0Z";
    p.cast_as(p.fill(&p.place(&turned, petals), &g), 1.6, 5.0);
    p.cast_as(p.piece(&p.place(&turned, &circle(3.6)), &g, 1.0), 1.4, 5.0);
}

fn celtic(p: &mut Pen) {
    p.bed(-7.0, 37.0);
    let g = p.gilt.clone();
    let s = p.strip(-2.0, 32.0);
    let (edge, cord) = (p.ground.css(), g.clone());
    // Three strands; short pieces drawn last make the over-and-under of the plait.
    let strands = [
        "M0 4C9 4 15 11 21 17C27 23 33 30 42 30",
        "M0 17C6 23 12 30 21 30C30 30 36 23 42 17",
        "M0 30C9 30 15 23 21 17C27 11 33 4 42 4",
        "M0 17C6 11 12 4 21 4C30 4 36 11 42 17",
    ];
    let over = ["M15 11L27 23", "M36 23L42 17M0 17L3 14", "M9 11.2L13 7", "M6 23L12 28"];
    let run = |p: &Pen, a: &str| p.repeat(&s, 42.0, 42.0, 34.0, a);
    let mut art = String::new();
    for a in strands {
        let r = run(p, a);
        art.push_str(&(p.stroke_path(&r, 9.6, &edge) + &p.stroke_path(&r, 6.2, &cord)));
    }
    p.cast_as(art, 1.4, 5.0);
    let mut top = String::new();
    for a in &over[..1] {
        let r = run(p, a);
        top.push_str(&p.stroke_path(&r, 9.6, &edge).replace("\"round\"/>", "\"butt\"/>"));
        top.push_str(&p.stroke_path(&r, 6.2, &cord));
    }
    p.cast_as(top, 1.4, 5.0);
    corner_blocks(p, &s, 23.0);
    p.rods(-7.0, 37.0, 5.0);
}

fn scalloped(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(-2.0, 28.0);
    let shells = p.repeat(&s, 44.0, 44.0, 30.0, "M0 0C-3 14 6 29 22 29C38 29 47 14 44 0Z");
    p.cast_as(p.piece(&shells, &g, 3.4), 3.2, 7.0);
    let ribs = p.repeat(&s, 44.0, 44.0, 30.0, "M22 2V24M17 2C16 10 13 16 10 21M27 2C28 10 31 16 34 21");
    p.flat(p.stroke_path(&ribs, 1.7, &p.dark.css()));
    p.flat(p.stroke(-2.0, 14.0, &c));
    p.cast_as(p.stroke(-2.0, 10.0, &g), 2.0, 5.0);
}

fn wavy(p: &mut Pen) {
    p.bed(-6.0, 26.0);
    let g = p.gilt.clone();
    let s = p.strip(-3.0, 23.0);
    // Running dog: each wave curls over the next.
    let wave = p.repeat(&s, 48.0, 48.0, 26.0, "M-2 0H50C44 4 40 9 40 15C40 20 45 22 47 18C49 23 45 27 39 26C31 25 30 14 21 10C14 6 6 4 -2 4Z");
    p.cast_as(p.fill(&wave, &g), 1.5, 5.0);
    p.rods(-6.0, 26.0, 5.0);
}

fn embattled(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(4.0, 36.0);
    let merlons = p.repeat(&s, 56.0, 56.0, 32.0, "M0 0V32H19V29H16V0ZM56 0V32H37V29H40V0Z");
    p.flat(p.stroke(0.0, 22.0, &c) + &p.piece(&merlons, &c, 5.0));
    p.cast_as(p.fill(&merlons, &g) + &p.stroke(0.0, 17.0, &g), 1.8, 5.0);
    p.flat(p.stroke(4.0, 1.7, &p.dark.css()));
}

// Foliage

fn laurel(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(-12.0, 38.0);
    let stem = p.stroke(13.0, 5.0, &g);
    p.flat(p.stroke(13.0, 8.0, &c));
    p.cast_as(stem, 1.2, 4.0);
    // Overlapping pairs of leaves with a berry between.
    let out = "M-4 0C-2 -12 8 -23 28 -25C27 -10 14 0 -4 0Z";
    let inn = "M-4 0C-2 12 8 23 28 25C27 10 14 0 -4 0Z";
    let spots = s.spots(33.0 * p.u, 0.5);
    let leaves = p.place(&spots, &format!("{out}{inn}"));
    p.cast_as(p.piece(&leaves, &g, 2.0), 2.4, 6.0);
    let ribs = p.place(&spots, "M1 -3C10 -7 18 -13 25 -21M1 3C10 7 18 13 25 21");
    p.flat(p.stroke_path(&ribs, 1.4, &p.dark.mix(p.line, 0.3).css()));
    let tips = p.place(&spots, "M2 0C8 -6 19 -7 27 0C19 7 8 6 2 0Z");
    p.cast_as(p.piece(&tips, &g, 1.6), 2.0, 6.0);
    corner_blocks(p, &s, 20.0);
}

fn thorn_vine(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(-14.0, 34.0);
    let stem = "M0 12C16 12 24 36 45 36C66 36 74 12 90 12";
    let other = "M0 36C16 36 24 12 45 12C66 12 74 36 90 36";
    let run = |p: &Pen, a: &str| p.repeat(&s, 90.0, 90.0, 48.0, a);
    let (a, b) = (run(p, stem), run(p, other));
    let thorns = run(p, "M14 17L10 28L20 23ZM30 33L25 45L36 36ZM56 34L62 47L66 30ZM76 18L86 28L82 14ZM13 31L4 43L18 27ZM33 15L26 2L38 12ZM60 15L68 2L66 20Z");
    p.cast_as(p.piece(&thorns, &g, 1.6), 1.2, 4.0);
    for w in [&b, &a] {
        p.cast_as(p.stroke_path(w, 9.4, &c) + &p.stroke_path(w, 6.2, &g), 1.8, 5.0);
    }
    // The stems part around a small leaf.
    let leaves = run(p, "M36 24C40 15 50 15 56 24C50 33 40 33 36 24Z");
    p.cast_as(p.piece(&leaves, &g, 1.5), 2.0, 6.0);
    p.flat(p.stroke_path(&run(p, "M39 24H53"), 1.2, &p.dark.css()));
}

fn baroque(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(6.0, 66.0);
    // Two acanthus scrolls meeting at a shell.
    let half = "M88 0C74 1 60 4 50 14C40 25 42 42 56 45C67 47 73 36 66 29C61 25 54 29 57 35C48 34 48 22 57 18C70 12 84 22 82 38C80 52 66 60 50 58C54 62 60 65 66 66C52 69 38 64 32 54C24 58 14 56 8 49C16 49 22 46 25 40C16 42 7 38 3 30C12 32 20 29 24 23C15 22 8 16 6 8C16 13 28 12 38 5C32 3 26 1 20 0Z";
    let whole = {
        let a = parse_d(half);
        let m = Affine::new([-1.0, 0.0, 0.0, 1.0, 176.0, 0.0]) * a.clone();
        format!("{}{}", d(&a), d(&m))
    };
    let scrolls = p.repeat(&s, 176.0, 176.0, 66.0, &whole);
    p.cast_as(p.piece(&scrolls, &g, 2.0), 2.6, 7.0);
    let veins = {
        let a = parse_d("M34 9C44 6 58 3 74 2M12 34C22 36 28 32 32 26M18 52C28 52 32 48 33 42M12 13C20 18 28 18 36 13M58 62C72 60 82 50 84 38");
        let m = Affine::new([-1.0, 0.0, 0.0, 1.0, 176.0, 0.0]) * a.clone();
        format!("{}{}", d(&a), d(&m))
    };
    p.flat(p.stroke_path(&p.repeat(&s, 176.0, 176.0, 66.0, &veins), 1.4, &p.dark.mix(p.line, 0.3).css()));
    let shell = p.repeat(&s, 176.0, 176.0, 66.0, "M88 4C80 14 71 26 72 44C76 40 79 42 80 48C82 44 85 46 85 54C86 51 90 51 91 54C91 46 94 44 96 48C97 42 100 40 104 44C105 26 96 14 88 4Z");
    p.cast_as(p.piece(&shell, &g, 1.8), 2.2, 7.0);
    let ribs = p.repeat(&s, 176.0, 176.0, 66.0, "M88 10V48M85 12C80 22 77 32 76 40M91 12C96 22 99 32 100 40");
    p.flat(p.stroke_path(&ribs, 1.4, &p.dark.css()));
    p.flat(p.stroke(2.0, 23.0, &c));
    p.cast_as(p.stroke(2.0, 19.0, &g), 2.6, 6.0);
    p.flat(p.stroke(0.0, 3.0, &p.dark.css()));
}

fn gothic(p: &mut Pen) {
    let g = p.gilt.clone();
    let c = p.line.css();
    let s = p.strip(6.0, 78.0);
    // Cusped pointed arches with a fleuron on each point.
    let arch = "M0 0V22C2 36 12 46 26 54C40 46 50 36 52 22V0H46V20C45 24 42 25 39 23C40 30 34 34 30 32C30 38 28 42 26 45C24 42 22 38 22 32C18 34 12 30 13 23C10 25 7 24 6 20V0Z";
    let fleuron = "M26 52C22 56 16 54 16 60C19 58 22 59 23 62C22 66 23 70 26 74C29 70 30 66 29 62C30 59 33 58 36 60C36 54 30 56 26 52Z";
    let pin = "M0 0L-4 24L-2.4 26L0 40L2.4 26L4 24Z";
    let run = |p: &Pen, a: &str| p.repeat(&s, 52.0, 52.0, 72.0, a);
    p.flat(p.piece(&run(p, arch), &c, 3.0) + &p.piece(&run(p, fleuron), &c, 3.0));
    p.cast_as(p.fill(&run(p, arch), &g) + &p.fill(&run(p, fleuron), &g), 1.5, 5.0);
    p.cast_as(p.piece(&run(p, pin), &g, 1.2), 1.5, 5.0);
    p.flat(p.stroke(2.0, 22.0, &c));
    p.cast_as(p.stroke(2.0, 18.0, &g), 2.4, 6.0);
    p.flat(p.stroke(1.0, 2.2, &p.dark.css()));
}

// Special

fn sunrays(p: &mut Pen) {
    let g = p.gilt.clone();
    let s = p.strip(2.0, 116.0);
    // Straight and wavy rays by turns, as in a sun in splendour.
    let wavy = p.repeat(&s, 60.0, 60.0, 114.0, "M20 0C14 22 26 34 21 54C17 72 27 86 30 108C34 86 42 74 38 56C33 36 45 22 40 0Z");
    let straight = p.repeat(&s, 60.0, 60.0, 114.0, "M-9 0L0 80L9 0Z");
    p.cast_as(p.piece(&straight, &p.dark.mix(p.base, 0.45).css(), 2.0), 2.0, 5.0);
    p.cast_as(p.piece(&wavy, &g, 2.0), 2.4, 6.0);
    p.flat(p.stroke(2.0, 21.0, &p.line.css()));
    p.cast_as(p.stroke(2.0, 17.0, &g), 2.6, 6.0);
}

fn neon(p: &mut Pen) {
    let c = p.ctx.rgb(p.ctx.doc.style.frame_ink);
    let (h, s, _) = c.to_hsl();
    let glow = Rgb::from_hsl(h, s.max(0.75), 0.56);
    let area = p.geom.rect.inflate(140.0 * p.u, 140.0 * p.u);
    let u = p.u;
    let blur = |p: &mut Pen, by: f64| {
        p.ctx.def(&format!("neon-frame:{by}"), |id| {
            let mut fx = super::fx::Fx::new(u, 0);
            fx.blur(super::fx::In::Source, by);
            fx.finish(id, area)
        })
    };
    let (wide, near) = (blur(p, 17.0), blur(p, 5.0));
    let g = glow.css();
    p.flat(format!("<g filter=\"url(#{wide})\">{}</g>", p.stroke(10.0, 20.0, &g)));
    p.flat(format!("<g filter=\"url(#{near})\">{}</g>", p.stroke(10.0, 12.0, &g)));
    p.flat(p.stroke(10.0, 8.5, &glow.mix(Rgb::WHITE, 0.35).css()) + &p.stroke(10.0, 3.8, "#fffdf6"));
}
