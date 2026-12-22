//! Motto scrolls. A ribbon is a curve swept straight down by its height: wherever the curve turns
//! back on itself the ribbon shows its other face, which gives real folds and rolled ends.

use super::art::M::*;
use super::art::Op::*;
use super::art::*;
use super::curve::*;
use crate::model::Motto;
use crate::text;
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Shape as _};

pub const SCROLLS: &[Info] = &[
    Info::new("classic", "Classic, folded", "Ribbons"),
    Info::new("double_fold", "Double fold", "Ribbons"),
    Info::new("straight", "Straight, folded", "Ribbons"),
    Info::new("arc_down", "Arc, ends up", "Ribbons"),
    Info::new("arc_up", "Arc, ends down", "Ribbons"),
    Info::new("swallow", "Swallow-tailed", "Ribbons"),
    Info::new("wave", "Waving ribbon", "Ribbons"),
    Info::new("banderole", "Medieval banderole", "Scrolls"),
    Info::new("baroque", "Baroque curls", "Scrolls"),
    Info::new("parchment", "Parchment", "Scrolls"),
    Info::new("strap", "Buckled strap", "Plaques"),
    Info::new("plaque", "Metal plaque", "Plaques"),
    Info::new("tablet", "Roman tablet", "Plaques"),
];

/// Pieces of the right-hand end, as cubics for the ribbon's upper edge relative to where the text
/// panel ends, in units of 1/100 of the ribbon's height. `true` = the back of the ribbon shows.
type Tail = &'static [(bool, &'static str)];

struct Kind {
    /// Sag of the text panel relative to its length; positive = ends higher than the middle.
    sag: f64,
    /// Amplitude of one full wave along the panel, relative to its length.
    wave: f64,
    tail: Tail,
    /// Cut of the outermost end.
    swallow: bool,
    /// How much of the height the lettering takes.
    letter: f64,
}

const FOLD: Tail = &[
    (true, "M0 0C16 3 20 14 6 20C-10 27 -34 26 -62 34"),
    (false, "M-62 34C-88 42 -84 56 -56 58C-10 62 40 36 116 50"),
];
const TWO_FOLDS: Tail = &[
    (true, "M0 0C16 3 20 14 6 20C-10 27 -34 26 -60 32"),
    (false, "M-60 32C-84 38 -82 50 -56 52C-16 56 20 42 74 44"),
    (true, "M74 44C94 46 98 58 82 62C64 68 40 66 14 72"),
    (false, "M14 72C-8 78 -4 92 20 92C64 92 100 70 168 80"),
];
const LEVEL_FOLD: Tail = &[
    (true, "M0 0C14 2 18 10 6 14C-8 20 -34 20 -60 24"),
    (false, "M-60 24C-82 28 -80 38 -54 38C-6 38 44 32 104 32"),
];
const ROLLED: Tail = &[
    (false, "M0 0C40 -10 74 -18 104 -6"),
    (true, "M104 -6C128 4 130 26 108 30C92 33 78 24 80 12"),
    (false, "M80 12C82 2 98 2 104 10"),
];
const CURLS: Tail = &[
    (true, "M0 0C20 4 24 18 8 24C-10 32 -36 30 -64 40"),
    (false, "M-64 40C-90 50 -84 66 -54 66C0 66 50 26 112 34"),
    (true, "M112 34C142 40 146 66 120 72C100 76 84 64 88 50"),
    (false, "M88 50C92 38 110 40 114 50"),
];
const SHORT: Tail = &[(false, "M0 0C20 -1 34 0 50 2")];
const FLUTTER: Tail = &[(false, "M0 0C40 14 70 20 100 6C120 -4 140 -8 160 -2")];

fn kind(id: &str) -> Kind {
    let base = Kind { sag: 0.10, wave: 0.0, tail: FOLD, swallow: true, letter: 0.62 };
    match id {
        "double_fold" => Kind { sag: 0.09, tail: TWO_FOLDS, ..base },
        "straight" => Kind { sag: 0.0, tail: LEVEL_FOLD, ..base },
        "arc_down" => Kind { sag: 0.17, tail: SHORT, ..base },
        "arc_up" => Kind { sag: -0.17, tail: SHORT, ..base },
        "swallow" => Kind { sag: 0.0, tail: SHORT, ..base },
        "wave" => Kind { sag: 0.0, wave: 0.045, tail: FLUTTER, ..base },
        "banderole" => Kind { sag: -0.04, wave: 0.03, tail: ROLLED, swallow: false, ..base },
        "baroque" => Kind { sag: 0.12, tail: CURLS, swallow: false, ..base },
        _ => base,
    }
}

/// Lettering size and panel length for a text, given the room there is.
struct Fit {
    height: f64,
    em: f64,
    panel: f64,
    text: BezPath,
}

fn fit(a: &Art, m: &Motto, height: f64, room: f64, letter: f64) -> Fit {
    let doc = a.ctx.doc;
    // Extremely long texts would be unreadable anyway.
    let line: String = m.text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(240).collect();
    let (unit, width) = text::outline(doc, line.trim(), &m.font, 1.0, 0.04);
    let width = if width.is_finite() { width.max(0.0) } else { 0.0 };
    let pad = 0.95;
    let height = height.min(room / (letter * width + pad)).max(height * 0.42);
    let em = (height * letter).min((room - pad * height).max(height * 0.1) / width.max(1e-6));
    let panel = (width * em + pad * height).clamp(height * 3.2, room.max(height * 3.2));
    let caps = text::outline(doc, "H", &m.font, 1.0, 0.0).0.bounding_box().height();
    let text = Affine::scale(em) * Affine::translate((-width / 2.0 - 0.02, caps / 2.0)) * unit;
    Fit { height, em, panel, text }
}

/// Lays text (centred on the origin) along the middle of a spine.
fn letter(a: &mut Art, f: &Fit, s: &Spine, ink: &Mat) {
    if f.em <= 0.0 || f.text.elements().is_empty() {
        return;
    }
    let half = s.len / 2.0;
    let bent = warp(&f.text, 0.4 * f.em, |p| s.map((p.x + half) / s.len, p.y));
    a.face(&bent, ink, FLAT);
}

/// Draws a scroll whose text panel is centred on x = 0 with its upper edge near y = 0. `height` is
/// the wanted height of the ribbon, `room` the greatest total width.
pub fn draw(a: &mut Art, m: &Motto, height: f64, room: f64) {
    let ink = a.dye(m.ink);
    match m.kind.as_str() {
        "parchment" => parchment(a, m, height, room, &ink),
        "strap" => strap(a, m, height, room, &ink),
        "plaque" | "tablet" => plate(a, m, height, room, &ink),
        _ => ribbon(a, m, height, room, &ink),
    }
}

fn ribbon(a: &mut Art, m: &Motto, height: f64, room: f64, ink: &Mat) {
    let k = kind(&m.kind);
    let reach = k.tail.iter().flat_map(|t| pd(t.1).segments().map(|s| kurbo::ParamCurve::end(&s).x).collect::<Vec<_>>()).fold(0.0, f64::max) / 100.0;
    let f = fit(a, m, height, room - 2.0 * reach * height, k.letter);
    let h = f.height;
    let half = f.panel / 2.0;
    let face = a.dye(m.scroll);
    let back = a.dye(m.back);
    let edge = |x: f64| {
        let t = x / half;
        Point::new(x, -k.sag * f.panel * t * t * (1.0 - 0.12 * t * t) + k.wave * f.panel * (t * std::f64::consts::PI).sin())
    };
    let top = Spine::through(&(-12..=12).map(|i| edge(half * i as f64 / 12.0)).collect::<Vec<_>>());
    for side in [1.0, -1.0] {
        let end = edge(half * side);
        // Tails lean with the panel's end.
        let lean = (top.heading(if side > 0.0 { 1.0 } else { 0.0 }) * 0.55).to_radians();
        let to = Affine::translate(end.to_vec2()) * Affine::rotate(lean) * Affine::scale_non_uniform(side * h / 100.0, h / 100.0);
        let n = k.tail.len();
        for (i, (is_back, p)) in k.tail.iter().enumerate().rev() {
            let curve = to * pd(p);
            let cut = i + 1 == n && k.swallow;
            // Rolled ends curl towards the viewer: draw them after what they cover.
            strip(a, &curve, h, if *is_back { &back } else { &face }, *is_back, cut);
        }
    }
    let mut panel = top.path();
    panel_body(a, &mut panel, h, &face, &back);
    let middle = Spine::from_path(&(Affine::translate((0.0, h / 2.0)) * top.path()));
    letter(a, &f, &middle, ink);
}

/// Area swept by moving a curve down by `h`.
fn swept(curve: &BezPath, h: f64, cut: bool) -> BezPath {
    let low = (Affine::translate((0.0, h)) * curve.clone()).reverse_subpaths();
    let mut p = curve.clone();
    if cut {
        let s = Spine::from_path(curve);
        let (e, t) = s.at(1.0);
        p.line_to(e - t * (h * 0.36) + kurbo::Vec2::new(0.0, h / 2.0));
    }
    join(p, low)
}

fn strip(a: &mut Art, curve: &BezPath, h: f64, m: &Mat, back: bool, cut: bool) {
    let body = swept(curve, h, cut);
    a.fill(&body, m, if back { HOLLOW } else { FALL });
    let s = Spine::from_path(curve);
    a.inside(&body, |a| {
        // Dark where the ribbon turns away.
        let near = swept(&s.part(0.0, 0.3, 0.0), h, false);
        a.tint(&near, m, if back { -0.35 } else { -0.4 });
        a.tint(&swept(&s.part(0.0, 0.14, 0.0), h, false), m, -0.4);
        if !back {
            a.tint(&swept(&s.part(0.42, 0.7, 0.0), h, false), m, 0.4);
        }
        borders(a, &s, h, m);
    });
}

fn borders(a: &mut Art, s: &Spine, h: f64, m: &Mat) {
    for y in [0.09, 0.91] {
        a.line(&(Affine::translate((0.0, h * y)) * s.path()), m, 0.45);
    }
}

fn panel_body(a: &mut Art, top: &mut BezPath, h: f64, face: &Mat, back: &Mat) {
    let s = Spine::from_path(top);
    let body = swept(top, h, false);
    a.fill(&body, face, FALL);
    a.inside(&body, |a| {
        for (x0, x1, t) in [(0.0, 0.10, -0.26), (0.0, 0.045, -0.3), (0.90, 1.0, -0.3), (0.955, 1.0, -0.35), (0.16, 0.30, 0.45)] {
            a.tint(&swept(&s.part(x0, x1, 0.0), h, false), face, t);
        }
        for y in [0.075, 0.925] {
            a.line(&(Affine::translate((0.0, h * y)) * s.path()), back, 0.7);
        }
        // Short pen strokes where the cloth bunches at the folds.
        for (u, d) in [(0.012, 1.0), (0.03, 1.0), (0.988, -1.0), (0.97, -1.0)] {
            let p = s.point(u);
            let l = if (u - 0.5f64).abs() > 0.48 { 0.62 } else { 0.4 };
            a.ink(&sliver((p.x, p.y), (p.x + d * h * 0.05, p.y + h * 0.2 * l), (p.x + d * h * 0.06, p.y + h * 0.6 * l), (p.x + d * h * 0.02, p.y + h * l), h * 0.02), face);
        }
    });
}

fn parchment(a: &mut Art, m: &Motto, height: f64, room: f64, ink: &Mat) {
    let f = fit(a, m, height, room - height, 0.6);
    let (h, w) = (f.height * 1.25, f.panel / 2.0);
    let face = a.dye(m.scroll);
    let back = a.dye(m.back);
    let sheet = pd(&format!(
        "M{} {} C{} {} {} {} {} {} L{} {} C{} {} {} {} {} {}Z",
        -w, 0.05 * h, -w * 0.4, -0.05 * h, w * 0.4, 0.08 * h, w, 0.0, w, h, w * 0.4, 1.07 * h, -w * 0.4, 0.94 * h, -w, 1.04 * h
    ));
    a.fill(&sheet, &face, FALL);
    a.inside(&sheet, |a| {
        a.tint(&rect(-w, -h, -w + 0.42 * h, 2.0 * h), &face, -0.3);
        a.tint(&rect(w - 0.42 * h, -h, w, 2.0 * h), &face, -0.35);
        a.tint(&rect(-w * 0.55, -h, -w * 0.2, 2.0 * h), &face, 0.4);
    });
    // Rolled sides.
    for side in [-1.0, 1.0] {
        a.with(Affine::translate((side * w, 0.02 * h)) * Affine::scale_non_uniform(side * h, h), |a| {
            a.fill(&pd("M-.06 -.09C.10 -.13 .24 -.09 .25 .02L.25 1.0C.24 1.11 .10 1.15 -.06 1.1Z"), &face, CYL);
            a.fill(&pd("M-.06 -.09C.02 -.16 .20 -.16 .25 -.05C.28 .04 .16 .08 .08 .05C.02 .03 .04 -.03 .10 -.03C.02 -.06 -.04 -.04 -.06 -.09Z"), &back, LIT);
            a.fill(&pd("M-.06 1.1C.02 1.18 .22 1.16 .25 1.0C.22 1.06 .10 1.02 .04 1.06C0 1.08 -.03 1.09 -.06 1.1Z"), &back, HOLLOW);
        });
    }
    let mid = Spine::through(&[Point::new(-w, 0.54 * h), Point::new(-w * 0.3, 0.50 * h), Point::new(w * 0.3, 0.53 * h), Point::new(w, 0.5 * h)]);
    letter(a, &f, &mid, ink);
}

fn strap(a: &mut Art, m: &Motto, height: f64, room: f64, ink: &Mat) {
    let f = fit(a, m, height, room - 2.6 * height, 0.56);
    let h = f.height;
    let half = f.panel / 2.0;
    let leather = a.dye(m.scroll);
    let gold = a.metal("or".into());
    let len = f.panel + 2.2 * h;
    let curve = |x: f64| Point::new(x, h * 0.5 - 0.09 * f.panel * (x / half).powi(2));
    let s = Spine::through(&(-14..=14).map(|i| curve(len / 2.0 * i as f64 / 14.0)).collect::<Vec<_>>());
    let e = 0.55 * h / s.len;
    let mut body = s.part(0.0, 1.0 - e, -h * 0.42);
    append(&mut body, &smooth(&[s.map(1.0 - e, -h * 0.42), s.map(1.0 - e * 0.4, -h * 0.34), s.map(1.0, 0.0), s.map(1.0 - e * 0.4, h * 0.34), s.map(1.0 - e, h * 0.42)], false));
    append(&mut body, &s.part(1.0 - e, 0.0, h * 0.42));
    body.close_path();
    a.fill(&body, &leather, FALL);
    a.inside(&body, |a| {
        a.tint(&s.band(0.0, 1.0, h * 0.18, h * 0.42), &leather, -0.3);
        a.tint(&s.band(0.0, 1.0, -h * 0.30, -h * 0.18), &leather, 0.3);
    });
    for v in [-0.33, 0.33] {
        a.rod(&s.part(0.03, 1.0 - e, h * v), &gold, h * 0.035);
    }
    // Buckle, keeper and eyelets.
    let at = |a: &mut Art, u: f64, f: &mut dyn FnMut(&mut Art)| a.with(s.frame(u) * Affine::scale(h), |a| f(a));
    at(a, 0.0, &mut |a| {
        a.rod(&pd("M.05 -.56C-.2 -.62 -.42 -.5 -.42 0C-.42 .5 -.2 .62 .05 .56C.12 .3 .12 -.3 .05 -.56Z"), &gold, 0.13);
        a.fill(&pd("M.16 -.07L-.40 -.045C-.48 -.02 -.48 .02 -.40 .045L.16 .07Z"), &gold, BAR);
        a.fill(&pd("M.14 -.14L.24 -.14L.24 .14L.14 .14Z"), &gold, BAR);
    });
    at(a, 0.62 * h / s.len, &mut |a| a.fill(&pd("M-.06 -.5L.08 -.5L.08 .5L-.06 .5Z"), &gold, BAR));
    for i in 0..3 {
        let p = s.map(1.0 - (0.5 + 0.28 * i as f64) * h / s.len, 0.0);
        a.bead(p.x, p.y, h * 0.055, &gold);
    }
    letter(a, &f, &s, ink);
}

fn plate(a: &mut Art, m: &Motto, height: f64, room: f64, ink: &Mat) {
    let roman = m.kind == "tablet";
    let f = fit(a, m, height, room - 1.5 * height, 0.56);
    let (h, w) = (f.height * 1.1, f.panel / 2.0);
    let face = a.metal(m.scroll);
    let trim = a.metal(m.back);
    let mats = a.mats(trim, face.clone(), face.clone());
    let (outer, inner) = if roman {
        let ear = |g: f64| format!(
            "M0 {t}L{x} {t}L{x} {u}L{e} {v}L{e} {b1}L{x} {b2}L{x} {b}L0 {b}",
            t = g, x = w - g, u = 0.34 * h + g, v = 0.12 * h + 1.8 * g, e = w + 0.55 * h - g * 1.2, b1 = 0.88 * h - 1.8 * g, b2 = 0.66 * h - g, b = h - g
        );
        (ear(0.0), ear(0.075 * h))
    } else {
        let cut = |g: f64| {
            let r = 0.24 * h;
            format!(
                "M0 {t}L{x1} {t}C{x1} {y1} {x2} {y2} {x} {y2}L{x} {y3}C{x2} {y3} {x1} {y4} {x1} {b}L0 {b}",
                t = g, x1 = w + 0.3 * h - r - g * 0.4, y1 = r * 0.55 + g, x2 = w + 0.3 * h - r * 0.55 - g * 0.6, x = w + 0.3 * h - g,
                y2 = r + g * 0.4, y3 = h - r - g * 0.4, y4 = h - r * 0.55 - g, b = h - g
            )
        };
        (cut(0.0), cut(0.075 * h))
    };
    a.fill(&sym(&outer), &mats.a, LIT);
    let plate = sym(&inner);
    a.fill(&plate, &face, FALL);
    a.inside(&plate, |a| {
        a.tint(&pd(&format!("M{} 0L{} 0L{} {h}L{} {h}Z", -w * 0.7, -w * 0.45, -w * 0.62, -w * 0.87)), &face, 0.4);
        a.tint(&rect(-2.0 * w, 0.0, 2.0 * w, 0.16 * h), &face, -0.25);
    });
    let x = if roman { w + 0.24 * h } else { w + 0.02 * h };
    for side in [-1.0, 1.0] {
        a.bead(side * x, h / 2.0, h * 0.065, &mats.a);
    }
    letter(a, &f, &Spine::from_points(&[Point::new(-w, h / 2.0), Point::new(w, h / 2.0)]), ink);
}
