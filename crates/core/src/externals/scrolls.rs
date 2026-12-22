//! Motto scrolls. A ribbon is a curve swept straight down by its height: wherever the curve turns
//! back on itself the ribbon shows its other face, which gives real folds and rolled ends.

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
    cap: f64,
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
    // Other alphabets have no capital H to measure.
    let caps = if text::writes(&m.font).is_some() { text::cap_height(&m.font) } else { text::outline(doc, "H", &m.font, 1.0, 0.0).0.bounding_box().height() };
    let text = Affine::scale(em) * Affine::translate((-width / 2.0 - 0.02, caps / 2.0)) * unit;
    Fit { height, em, panel, cap: caps * em, text }
}

/// Lays text (centred on the origin) along the middle of a spine.
fn letter(a: &mut Art, f: &Fit, s: &Spine, ink: &Mat) {
    if f.em <= 0.0 || f.text.elements().is_empty() {
        return;
    }
    let half = s.len / 2.0;
    let bent = warp(&f.text, 0.4 * f.em, |p| s.map((p.x + half) / s.len, p.y));
    a.lettering(f.cap, |a| a.face(&bent, ink, FLAT));
}

/// Draws a scroll centred on x = 0, moved down until its upper edge clears `floor(x)` everywhere.
/// `height` is the wanted height of the ribbon, `room` the greatest total width.
pub fn draw(a: &mut Art, m: &Motto, height: f64, room: f64, floor: &dyn Fn(f64) -> f64) {
    // Shape and size are the same wherever it hangs, so the first pass just measures.
    let measured = {
        let edge = a.ctx.trial(|ctx| upper_edge(&mut Art::new(ctx, height), m, height, room));
        edge.iter().map(|p| floor(p.x) - p.y).fold(f64::NEG_INFINITY, f64::max)
    };
    let y = if measured.is_finite() { measured } else { 0.0 };
    a.with(Affine::translate((0.0, y)), |a| paint(a, m, height, room));
}

/// Points along the top of the scroll.
fn upper_edge(a: &mut Art, m: &Motto, height: f64, room: f64) -> Vec<Point> {
    let k = kind(&m.kind);
    let (f, reach) = ribbon_fit(a, m, height, room, &k);
    match m.kind.as_str() {
        "parchment" | "strap" | "plaque" | "tablet" => {
            paint(a, m, height, room);
            let b = a.bounds.unwrap_or_default();
            let sag = if m.kind == "strap" { b.height() * 0.5 } else { 0.0 };
            (-10..=10).map(|i| i as f64 / 10.0).map(|t| Point::new(b.width() / 2.0 * t, b.y0 + sag * (1.0 - t * t))).collect()
        }
        _ => {
            let half = f.panel / 2.0;
            let mut v: Vec<Point> = (-12..=12).map(|i| panel_edge(&k, f.panel, half * i as f64 / 12.0)).collect();
            for side in [-1.0, 1.0] {
                let end = panel_edge(&k, f.panel, side * half);
                let tail = reach * f.height;
                v.extend([0.25, 0.5, 0.75, 1.0].map(|t| Point::new(end.x + side * tail * t, end.y - if k.tail[0].0 { 0.0 } else { 0.25 * f.height })));
            }
            v
        }
    }
}

fn paint(a: &mut Art, m: &Motto, height: f64, room: f64) {
    let ink = a.print(m.ink);
    match m.kind.as_str() {
        "parchment" => parchment(a, m, height, room, &ink),
        "strap" => strap(a, m, height, room, &ink),
        "plaque" | "tablet" => plate(a, m, height, room, &ink),
        _ => ribbon(a, m, height, room, &ink),
    }
}

/// Size of a ribbon, and how far its tails stick out relative to its height.
fn ribbon_fit(a: &Art, m: &Motto, height: f64, room: f64, k: &Kind) -> (Fit, f64) {
    let reach = k.tail.iter().map(|t| pd(t.1).bounding_box().x1).fold(0.0, f64::max) / 100.0;
    (fit(a, m, height, room - 2.0 * reach * height, k.letter), reach)
}

/// Upper edge of the text panel.
fn panel_edge(k: &Kind, panel: f64, x: f64) -> Point {
    let t = 2.0 * x / panel;
    Point::new(x, -k.sag * panel * t * t * (1.0 - 0.12 * t * t) + k.wave * panel * (t * std::f64::consts::PI).sin())
}

fn ribbon(a: &mut Art, m: &Motto, height: f64, room: f64, ink: &Mat) {
    let k = kind(&m.kind);
    let (f, _) = ribbon_fit(a, m, height, room, &k);
    let h = f.height;
    let half = f.panel / 2.0;
    let face = a.dye(m.scroll);
    let back = a.dye(m.back);
    let edge = |x: f64| panel_edge(&k, f.panel, x);
    let top = Spine::through(&(-12..=12).map(|i| edge(half * i as f64 / 12.0)).collect::<Vec<_>>());
    // Tails lean with the panel's end.
    let placed = |side: f64, p: &str| {
        let lean = (top.heading(if side > 0.0 { 1.0 } else { 0.0 }) * 0.55).to_radians();
        Affine::translate(edge(half * side).to_vec2()) * Affine::rotate(if k.tail[0].0 { lean } else { lean / 0.55 }) * Affine::scale_non_uniform(side * h / 100.0, h / 100.0) * pd(p)
    };
    // Without a fold the first piece simply continues the panel.
    let flowing = !k.tail[0].0;
    let n = k.tail.len();
    for side in [1.0, -1.0] {
        for (i, (is_back, p)) in k.tail.iter().enumerate().skip(flowing as usize).rev() {
            strip(a, &placed(side, p), h, if *is_back { &back } else { &face }, *is_back, i + 1 == n && k.swallow);
        }
    }
    let mut upper = top.path();
    if flowing {
        upper = placed(-1.0, k.tail[0].1).reverse_subpaths();
        append(&mut upper, &top.path());
        append(&mut upper, &placed(1.0, k.tail[0].1));
    }
    let cut = flowing && n == 1 && k.swallow;
    let body = ends_cut(&upper, h, cut);
    a.fill(&body, &face, FALL);
    a.glaze(&body, &face, (0.0, 0.0, 1.0, 0.0), if flowing {
        &[(0.0, 0.1), (0.1, -0.3), (0.2, 0.0), (0.3, 0.45), (0.45, 0.0), (0.62, -0.12), (0.76, 0.3), (0.88, -0.35), (0.96, 0.1), (1.0, -0.25)]
    } else {
        &[(0.0, -0.75), (0.05, -0.35), (0.14, 0.0), (0.26, 0.5), (0.42, 0.0), (0.84, 0.0), (0.94, -0.4), (1.0, -0.8)]
    });
    a.inside(&body, |a| {
        for y in [0.075, 0.925] {
            a.line(&(Affine::translate((0.0, h * y)) * upper.clone()), &back, 0.7);
        }
        if !flowing {
            creases(a, &top, h, &face);
        }
    });
    let middle = Spine::from_path(&(Affine::translate((0.0, h / 2.0)) * top.path()));
    letter(a, &f, &middle, ink);
}

/// Short pen strokes where the cloth bunches at the folds.
fn creases(a: &mut Art, s: &Spine, h: f64, face: &Mat) {
    for (u, d, l) in [(0.012, 1.0, 0.62), (0.03, 1.0, 0.4), (0.988, -1.0, 0.62), (0.97, -1.0, 0.4)] {
        let p = s.point(u);
        a.ink(&sliver((p.x, p.y), (p.x + d * h * 0.05, p.y + h * 0.2 * l), (p.x + d * h * 0.06, p.y + h * 0.6 * l), (p.x + d * h * 0.02, p.y + h * l), h * 0.02), face);
    }
}

/// Swept area with a notch at both ends.
fn ends_cut(curve: &BezPath, h: f64, cut: bool) -> BezPath {
    let mut p = swept(curve, h, cut);
    if cut {
        let (e, t) = Spine::from_path(curve).at(0.0);
        p.pop();
        p.line_to(e + t * (h * 0.36) + kurbo::Vec2::new(0.0, h / 2.0));
        p.close_path();
    }
    p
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
    let toward = if s.point(1.0).x >= s.point(0.0).x { (0.0, 0.0, 1.0, 0.0) } else { (1.0, 0.0, 0.0, 0.0) };
    // Dark where the ribbon turns away.
    a.glaze(&body, m, toward, if back { &[(0.0, -0.7), (0.5, -0.3), (1.0, -0.8)] } else { &[(0.0, -0.8), (0.18, -0.45), (0.42, 0.0), (0.62, 0.4), (0.8, 0.0), (1.0, -0.15)] });
    a.inside(&body, |a| borders(a, &s, h, m));
}

fn borders(a: &mut Art, s: &Spine, h: f64, m: &Mat) {
    for y in [0.09, 0.91] {
        a.line(&(Affine::translate((0.0, h * y)) * s.path()), m, 0.45);
    }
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
    a.glaze(&sheet, &face, (0.0, 0.0, 1.0, 0.0), &[(0.0, -0.8), (0.06, -0.3), (0.14, 0.0), (0.3, 0.45), (0.5, 0.0), (0.88, 0.0), (0.95, -0.35), (1.0, -0.8)]);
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
    a.glaze(&plate, &face, (0.0, 0.0, 1.0, 0.35), &[(0.0, -0.2), (0.2, 0.1), (0.3, 0.7), (0.36, 0.1), (0.7, -0.15), (0.8, 0.35), (1.0, -0.4)]);
    let x = if roman { w + 0.24 * h } else { w + 0.02 * h };
    for side in [-1.0, 1.0] {
        a.bead(side * x, h / 2.0, h * 0.065, &mats.a);
    }
    letter(a, &f, &Spine::from_points(&[Point::new(-w, h / 2.0), Point::new(w, h / 2.0)]), ink);
}
