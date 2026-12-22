//! Flags (hoist at the viewer's left) and hanging banners.

use super::{arc_to, draw, rounded, Drawn, Entry, Size};
use crate::geom::poly;
use kurbo::{BezPath, Point, Shape as _};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const FLAGS: &str = "Flags";
const BANNERS: &str = "Banners";

pub(super) const ENTRIES: &[Entry] = &[
    draw("flag", "Rectangle", FLAGS, Some(1.5), None, |s| (poly(&[(0.0, 0.0), (s.w, 0.0), (s.w, s.h), (0.0, s.h)]), None)),
    draw("square", "Square", FLAGS, None, None, |s| (poly(&[(0.0, 0.0), (s.w, 0.0), (s.w, s.h), (0.0, s.h)]), None)),
    draw("rounded_flag", "Rounded rectangle", FLAGS, Some(1.5), Some("Corner radius"), rounded_flag),
    draw("waving", "Waving", FLAGS, Some(1.6), Some("Wave height"), waving),
    draw("swallowtail", "Swallowtail", FLAGS, Some(1.6), Some("Cut depth"), swallowtail),
    draw("splittail", "Nordic splittail", FLAGS, Some(1.9), Some("Cut depth"), splittail),
    draw("swallowtail_tongue", "Swallowtail with tongue", FLAGS, Some(1.7), Some("Cut depth"), three_tails),
    draw("nordic_tongue", "Nordic state flag, tongued", FLAGS, Some(1.7), Some("Cut depth"), nordic_tongue),
    draw("pennant", "Pennant", FLAGS, Some(1.6), Some("Side curve"), pennant),
    draw("burgee", "Burgee", FLAGS, Some(1.5), Some("Cut depth"), |s| tapered(s, 0.56, 0.44)),
    draw("ohio_burgee", "Ohio burgee", FLAGS, Some(1.625), Some("Cut depth"), |s| tapered(s, 0.8, 0.46)),
    draw("guidon", "Guidon", FLAGS, Some(1.35), Some("Cut depth"), guidon),
    draw("pennon", "Lance pennon", FLAGS, Some(2.2), Some("Cut depth"), pennon),
    draw("standard", "Heraldic standard", FLAGS, Some(3.6), Some("Taper"), standard),
    draw("streamer", "Streamer", FLAGS, Some(4.5), Some("Wave height"), streamer),
    draw("schwenkel", "Schwenkel", FLAGS, Some(1.9), Some("Tail length"), schwenkel),
    draw("oriflamme", "Oriflamme", FLAGS, Some(1.9), Some("Flame length"), oriflamme),
    draw("banderole", "Banderole", FLAGS, Some(3.2), Some("Cut depth"), banderole),
    draw("ribbon", "Ribbon", FLAGS, Some(4.0), Some("Curve"), ribbon),
    draw("tongued_flag", "Rounded fly", FLAGS, Some(1.6), Some("Roundness"), rounded_fly),
    draw("scalloped_flag", "Scalloped fly", FLAGS, Some(1.5), Some("Number of scallops"), scalloped_fly),
    draw("nepal", "Nepalese double pennon", FLAGS, None, None, nepal),
    draw("banner", "Hanging banner", BANNERS, Some(0.6), None, |s| (poly(&[(0.0, 0.0), (s.w, 0.0), (s.w, s.h), (0.0, s.h)]), None)),
    draw("banner_pointed", "Pointed banner", BANNERS, Some(0.55), Some("Point depth"), banner_pointed),
    draw("banner_ogee", "Ogee banner", BANNERS, Some(0.55), Some("Point depth"), banner_ogee),
    draw("banner_swallowtail", "Swallowtail banner", BANNERS, Some(0.55), Some("Cut depth"), banner_swallowtail),
    draw("banner_round", "Round-footed banner", BANNERS, Some(0.6), Some("Roundness"), banner_round),
    draw("gonfalon", "Gonfalon", BANNERS, Some(0.65), Some("Tail length"), gonfalon),
    draw("gonfanon", "Pointed gonfalon", BANNERS, Some(0.62), Some("Tail length"), gonfanon),
    draw("banner_scalloped", "Scalloped banner", BANNERS, Some(0.65), Some("Number of scallops"), banner_scalloped),
    draw("banner_dagged", "Dagged banner", BANNERS, Some(0.65), Some("Number of dags"), banner_dagged),
    draw("vertical_pennon", "Vertical pennon", BANNERS, Some(0.4), Some("Side curve"), vertical_pennon),
    draw("tabard", "Herald's tabard", BANNERS, None, Some("Sleeve length"), tabard),
];

/// Depth of a fly cut: `typical` × width at param 0.5, up to twice that.
fn cut(s: Size, typical: f64) -> f64 {
    (s.w * typical * s.param * 2.0).min(s.w * 0.85)
}

/// Centre of the uncut part of a flag, never far from the middle.
fn fly_center(s: Size, cut: f64) -> Option<Point> {
    Some(Point::new((s.w - cut * 0.6) / 2.0, s.h / 2.0))
}

/// Path from a start point and cubic segments.
fn curves(start: (f64, f64), segments: &[[(f64, f64); 3]]) -> BezPath {
    let mut p = BezPath::new();
    p.move_to(start);
    for [a, b, c] in segments {
        p.curve_to(*a, *b, *c);
    }
    p.close_path();
    p
}

fn rounded_flag(s: Size) -> Drawn {
    let r = s.w.min(s.h) * 0.24 * s.param;
    (kurbo::RoundedRect::new(0.0, 0.0, s.w, s.h, r).to_path(0.05), None)
}

/// Both long edges follow one and a quarter waves that grow towards the fly.
fn waving(s: Size) -> Drawn {
    let amp = s.w.min(s.h) * 0.11 * s.param;
    let steps = 10;
    let at = |t: f64| Point::new(t * s.w, -amp * (0.45 + 0.55 * t) * (t * TAU * 1.2).sin());
    let edge: Vec<Point> = (0..=steps).map(|i| at(i as f64 / steps as f64)).collect();
    let mut p = smooth(&edge);
    let lower: Vec<Point> = edge.iter().rev().map(|q| Point::new(q.x, q.y + s.h)).collect();
    p.line_to(lower[0]);
    p.extend(smooth(&lower).elements()[1..].iter().copied());
    p.close_path();
    (p, Some(Point::new(s.w / 2.0, at(0.5).y + s.h / 2.0)))
}

/// Open Catmull-Rom curve through points.
fn smooth(v: &[Point]) -> BezPath {
    let at = |i: isize| v[i.clamp(0, v.len() as isize - 1) as usize];
    let mut p = BezPath::new();
    p.move_to(v[0]);
    for i in 0..v.len() as isize - 1 {
        let (a, b) = (at(i), at(i + 1));
        p.curve_to(a + (b - at(i - 1)) / 6.0, b - (at(i + 2) - a) / 6.0, b);
    }
    p
}

fn swallowtail(s: Size) -> Drawn {
    let c = cut(s, 0.26);
    (poly(&[(0.0, 0.0), (s.w, 0.0), (s.w - c, s.h / 2.0), (s.w, s.h), (0.0, s.h)]), fly_center(s, c))
}

/// Danish proportions: tails a third of the length, with straight outer edges.
fn splittail(s: Size) -> Drawn {
    swallowtail(Size { param: (s.param * 1.38).min(1.0), ..s })
}

fn three_tails(s: Size) -> Drawn {
    let c = cut(s, 0.28);
    let x = s.w - c;
    (poly(&[(0.0, 0.0), (s.w, 0.0), (x, s.h * 0.36), (s.w, s.h / 2.0), (x, s.h * 0.64), (s.w, s.h), (0.0, s.h)]), fly_center(s, c))
}

/// The tongue ends square, as wide as the arm of the cross (Norwegian state flag).
fn nordic_tongue(s: Size) -> Drawn {
    let c = cut(s, 0.34);
    let x = s.w - c;
    let (t, b) = (s.h * 0.375, s.h * 0.625);
    (poly(&[(0.0, 0.0), (s.w, 0.0), (x, t), (s.w, t), (s.w, b), (x, b), (s.w, s.h), (0.0, s.h)]), fly_center(s, c))
}

fn pennant(s: Size) -> Drawn {
    // Hollow sides must not meet before the tip.
    let most = if s.param < 0.5 { 0.24 } else { 0.5 };
    let bulge = (s.param - 0.5) * s.w.min(s.h) * most;
    let (w, h) = (s.w, s.h);
    let p = curves((0.0, 0.0), &[
        [(w / 3.0, h / 6.0 - bulge), (w * 2.0 / 3.0, h / 3.0 - bulge), (w, h / 2.0)],
        [(w * 2.0 / 3.0, h * 2.0 / 3.0 + bulge), (w / 3.0, h * 5.0 / 6.0 + bulge), (0.0, h)],
    ]);
    (p, Some(Point::new(w * 0.34, h / 2.0)))
}

/// Swallowtail narrowing to `fly` × height; the cut is `depth` × that height at param 0.5.
fn tapered(s: Size, fly: f64, depth: f64) -> Drawn {
    let c = (s.h * fly * depth * 1.6 * s.param).min(s.w * 0.6);
    let (t, b) = (s.h * (1.0 - fly) / 2.0, s.h * (1.0 + fly) / 2.0);
    (poly(&[(0.0, 0.0), (s.w, t), (s.w - c, s.h / 2.0), (s.w, b), (0.0, s.h)]), Some(Point::new(s.w * 0.5 - c * 0.3, s.h / 2.0)))
}

/// Cavalry guidon: each half of the fly is a rounded lobe.
fn guidon(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let c = cut(s, 0.3);
    let x = w - c.max(h * 0.05);
    let lobe = |y0: f64, y1: f64, out: bool| {
        let (a, b) = if out { (0.62, 0.98) } else { (0.98, 0.62) };
        let dx = w - x;
        let dy = y1 - y0;
        [
            [(x + dx * 0.55, y0), (w, y0 + dy * (1.0 - a) * 0.4), (w, y0 + dy * 0.44)],
            [(w, y0 + dy * (0.5 + b * 0.2)), (x + dx * 0.5, y0 + dy * 0.95), (x, y1)],
        ]
    };
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.line_to((x, 0.0));
    for [a, b, c] in lobe(0.0, h / 2.0, true) {
        p.curve_to(a, b, c);
    }
    // The lower lobe mirrors the upper one.
    let flip = |q: (f64, f64)| (q.0, h - q.1);
    let up = lobe(0.0, h / 2.0, true);
    p.curve_to(flip(up[1][1]), flip(up[1][0]), flip(up[0][2]));
    p.curve_to(flip(up[0][1]), flip(up[0][0]), (x, h));
    p.line_to((0.0, h));
    p.close_path();
    (p, Some(Point::new(x / 2.0 + (w - x) * 0.1, h / 2.0)))
}

/// Long and tapering with two curved points.
fn pennon(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let c = cut(s, 0.36);
    let p = curves((0.0, 0.0), &[
        [(w * 0.3, h * 0.03), (w * 0.72, h * 0.06), (w, h * 0.2)],
        [(w - c * 0.4, h * 0.23), (w - c * 0.85, h * 0.36), (w - c, h * 0.5)],
        [(w - c * 0.85, h * 0.64), (w - c * 0.4, h * 0.77), (w, h * 0.8)],
        [(w * 0.72, h * 0.94), (w * 0.3, h * 0.97), (0.0, h)],
    ]);
    (p, Some(Point::new(w * 0.42 - c * 0.33, h / 2.0)))
}

/// Tudor standard: tapering, split into two rounded ends.
fn standard(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let end = (h * (0.85 - 0.6 * s.param)).min(w);
    let gap = end * 0.07;
    let (t, r) = ((h - end) / 2.0, end / 4.0 - gap / 2.0);
    let x = w - r;
    let split = (h * 0.55).min(w * 0.3);
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.line_to((x, t));
    arc_to(&mut p, Point::new(x, t + r), r, -FRAC_PI_2, PI);
    p.quad_to((x - split * 0.4, h / 2.0 - gap * 0.6), (x - split, h / 2.0));
    p.quad_to((x - split * 0.4, h / 2.0 + gap * 0.6), (x, h / 2.0 + gap));
    arc_to(&mut p, Point::new(x, h - t - r), r, -FRAC_PI_2, PI);
    p.line_to((0.0, h));
    p.close_path();
    (p, Some(Point::new(w * 0.36, h / 2.0)))
}

/// Long ribbon-like pennant that ripples and ends in two points.
fn streamer(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let amp = h * 0.3 * s.param;
    let steps = 14;
    let mid = |t: f64| amp * t.sqrt() * (t * TAU * 1.35).sin();
    let half = |t: f64| h * (0.5 - 0.27 * t);
    let edge = |sign: f64| -> Vec<Point> {
        (0..=steps).map(|i| i as f64 / steps as f64).map(|t| Point::new(w * t, mid(t) + sign * half(t))).collect()
    };
    let mut p = smooth(&edge(-1.0));
    let notch = Point::new(w * 0.86, mid(0.86));
    p.line_to(notch);
    let lower: Vec<Point> = edge(1.0).into_iter().rev().collect();
    p.line_to(lower[0]);
    p.extend(smooth(&lower).elements()[1..].iter().copied());
    p.close_path();
    (p, Some(Point::new(w * 0.36, mid(0.36))))
}

/// Banner with a long tail streaming from the upper fly corner.
fn schwenkel(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let tail = (w * 0.45 * s.param * 2.0).min(w * 0.8);
    let x = w - tail;
    let t = h * 0.2;
    let p = {
        let mut p = BezPath::new();
        p.move_to((0.0, 0.0));
        p.line_to((x, 0.0));
        p.curve_to((x + tail * 0.4, 0.0), (x + tail * 0.7, h * 0.02), (w, h * 0.14));
        p.curve_to((x + tail * 0.75, h * 0.13), (x + tail * 0.5, t * 0.98), (x + h * 0.06, t));
        p.quad_to((x, t), (x, t + h * 0.06));
        p.line_to((x, h));
        p.line_to((0.0, h));
        p.close_path();
        p
    };
    (p, Some(Point::new(x / 2.0, h / 2.0)))
}

/// Five licking flames at the fly, the middle one longest.
fn oriflamme(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let len = (w * 0.42 * s.param * 2.0).clamp(h * 0.08, w * 0.75);
    let x = w - len;
    let tips = [0.72, 0.9, 1.0, 0.9, 0.72];
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.line_to((x, 0.0));
    let step = h / tips.len() as f64;
    for (i, reach) in tips.iter().enumerate() {
        let (y0, y1) = (i as f64 * step, (i + 1) as f64 * step);
        let tip = (x + len * reach, y0 + step * 0.42);
        let deep = |last: bool| if last { x } else { x + len * 0.04 };
        p.curve_to((x + len * reach * 0.35, y0 - step * 0.02), (x + len * reach * 0.62, y0 + step * 0.72), tip);
        p.curve_to((x + len * reach * 0.68, y0 + step * 1.02), (x + len * reach * 0.38, y0 + step * 0.86), (deep(i + 1 == tips.len()), y1));
    }
    p.line_to((0.0, h));
    p.close_path();
    (p, Some(Point::new(x / 2.0 + len * 0.1, h / 2.0)))
}

/// Narrow flag with a deep ogee cleft.
fn banderole(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let c = (h * 1.1 * s.param).min(w * 0.7);
    let x = w - c;
    let p = {
        let mut p = BezPath::new();
        p.move_to((0.0, 0.0));
        p.line_to((x, 0.0));
        p.curve_to((x + c * 0.45, 0.0), (x + c * 0.7, h * 0.02), (w, h * 0.1));
        p.curve_to((x + c * 0.7, h * 0.16), (x + c * 0.65, h * 0.5), (x, h * 0.5));
        p.curve_to((x + c * 0.65, h * 0.5), (x + c * 0.7, h * 0.84), (w, h * 0.9));
        p.curve_to((x + c * 0.7, h * 0.98), (x + c * 0.45, h), (x, h));
        p.line_to((0.0, h));
        p.close_path();
        p
    };
    (p, Some(Point::new(x / 2.0 + c * 0.15, h / 2.0)))
}

/// Swallow-tailed at both ends, arched by `param` (0.5 = a gentle rise).
fn ribbon(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let c = (h * 0.38).min(w * 0.2);
    let rise = (h * 0.44 * s.param).min(h * 0.4);
    let band = h - rise;
    let k = rise * 4.0 / 3.0;
    let p = {
        let mut p = BezPath::new();
        p.move_to((0.0, rise));
        p.curve_to((w / 3.0, rise - k), (w * 2.0 / 3.0, rise - k), (w, rise));
        p.line_to((w - c, rise + band * 0.42));
        p.line_to((w, h));
        p.curve_to((w * 2.0 / 3.0, h - k), (w / 3.0, h - k), (0.0, h));
        p.line_to((c, rise + band * 0.42));
        p.close_path();
        p
    };
    (p, Some(Point::new(w / 2.0, band / 2.0)))
}

fn rounded_fly(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let r = (h * s.param).min(w * 0.8).max(1.0);
    let x = w - r;
    let p = curves((0.0, 0.0), &[
        [(0.0, 0.0), (x, 0.0), (x, 0.0)],
        [(x + r * 0.55, 0.0), (w, h * 0.224), (w, h / 2.0)],
        [(w, h * 0.776), (x + r * 0.55, h), (x, h)],
        [(x, h), (0.0, h), (0.0, h)],
    ]);
    (p, Some(Point::new(w / 2.0 - r * 0.08, h / 2.0)))
}

fn scalloped_fly(s: Size) -> Drawn {
    let n = 3 + (s.param * 8.0).round() as u32;
    let r = s.h / n as f64 / 2.0;
    let x = s.w - r;
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    for i in 0..n {
        arc_to(&mut p, Point::new(x, r * (2.0 * i as f64 + 1.0)), r, -FRAC_PI_2, PI);
    }
    p.line_to((0.0, s.h));
    p.close_path();
    (p, Some(Point::new(x / 2.0, s.h / 2.0)))
}

/// Built from the construction in schedule 1 of the constitution of Nepal (base 3, hoist 4),
/// including the blue border.
fn nepal(_: Size) -> Drawn {
    let half_root = std::f64::consts::FRAC_1_SQRT_2;
    let arm = 4.0 - 3.0 * half_root; // hoist left above the lower edge of the upper pennon
    let slope = arm / 3.0;
    // Border width that gives the official 1 : 1.21901 overall.
    let t = 0.129_12;
    let up = t * (1.0 + slope * slope).sqrt();
    let lower_edge = 3.0 * half_root - t;
    let diagonal = 3.0 + t * std::f64::consts::SQRT_2;
    let flag = [
        (-t, 4.0 + slope * t + up),
        ((4.0 + up - lower_edge) / slope, lower_edge),
        (diagonal - lower_edge, lower_edge),
        (diagonal + t, -t),
        (-t, -t),
    ];
    let p = poly(&flag.map(|(x, y)| (x, 4.0 - y)));
    (p, Some(Point::new(0.88, 2.05)))
}

fn foot(s: Size, typical: f64) -> f64 {
    (s.w * typical * s.param * 2.0).min(s.h * 0.6)
}

fn banner_pointed(s: Size) -> Drawn {
    let d = foot(s, 0.38);
    (poly(&[(0.0, 0.0), (s.w, 0.0), (s.w, s.h - d), (s.w / 2.0, s.h), (0.0, s.h - d)]), Some(Point::new(s.w / 2.0, (s.h - d * 0.45) / 2.0)))
}

fn banner_ogee(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let d = foot(s, 0.42).max(1.0);
    let y = h - d;
    let p = curves((0.0, 0.0), &[
        [(0.0, 0.0), (w, 0.0), (w, 0.0)],
        [(w, 0.0), (w, y), (w, y)],
        [(w, y + d * 0.62), (w * 0.58, y + d * 0.42), (w / 2.0, h)],
        [(w * 0.42, y + d * 0.42), (0.0, y + d * 0.62), (0.0, y)],
    ]);
    (p, Some(Point::new(w / 2.0, (h - d * 0.45) / 2.0)))
}

fn banner_swallowtail(s: Size) -> Drawn {
    let d = foot(s, 0.38);
    (poly(&[(0.0, 0.0), (s.w, 0.0), (s.w, s.h), (s.w / 2.0, s.h - d), (0.0, s.h)]), Some(Point::new(s.w / 2.0, (s.h - d * 0.6) / 2.0)))
}

fn banner_round(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let d = foot(s, 0.5).max(1.0);
    let y = h - d;
    let p = curves((0.0, 0.0), &[
        [(0.0, 0.0), (w, 0.0), (w, 0.0)],
        [(w, 0.0), (w, y), (w, y)],
        [(w, y + d * 0.552), (w * 0.776, h), (w / 2.0, h)],
        [(w * 0.224, h), (0.0, y + d * 0.552), (0.0, y)],
    ]);
    (p, Some(Point::new(w / 2.0, (h - d * 0.2) / 2.0)))
}

/// Papal gonfalon: three tails with rounded ends, parted by keyhole slits.
fn gonfalon(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let gap = w * 0.055;
    let tail = (w - 2.0 * gap) / 3.0;
    let len = foot(s, 0.42).max(tail * 0.6 + gap);
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.line_to((w, 0.0));
    for i in 0..3 {
        let x = w - i as f64 * (tail + gap);
        p.line_to((x, h - tail / 2.0));
        arc_to(&mut p, Point::new(x - tail / 2.0, h - tail / 2.0), tail / 2.0, 0.0, PI);
        if i < 2 {
            let c = Point::new(x - tail - gap / 2.0, h - len + gap / 2.0);
            arc_to(&mut p, c, gap / 2.0, 0.0, -PI);
        }
    }
    p.close_path();
    (p, Some(Point::new(w / 2.0, (h - len * 0.75) / 2.0)))
}

/// Three pointed tails, the middle one longest.
fn gonfanon(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let len = foot(s, 0.55).max(1.0);
    let y = h - len;
    let side = h - len * 0.28;
    let dip = y + len * 0.12;
    let p = curves((0.0, 0.0), &[
        [(0.0, 0.0), (w, 0.0), (w, 0.0)],
        [(w, 0.0), (w, side), (w, side)],
        [(w * 0.93, dip + len * 0.35), (w * 0.8, dip + len * 0.1), (w * 0.7, dip)],
        [(w * 0.68, dip + len * 0.35), (w * 0.58, h - len * 0.25), (w / 2.0, h)],
        [(w * 0.42, h - len * 0.25), (w * 0.32, dip + len * 0.35), (w * 0.3, dip)],
        [(w * 0.2, dip + len * 0.1), (w * 0.07, dip + len * 0.35), (0.0, side)],
    ]);
    (p, Some(Point::new(w / 2.0, (h - len * 0.65) / 2.0)))
}

fn banner_scalloped(s: Size) -> Drawn {
    let n = 2 + (s.param * 6.0).round() as u32;
    let r = s.w / n as f64 / 2.0;
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.line_to((s.w, 0.0));
    for i in 0..n {
        arc_to(&mut p, Point::new(s.w - r * (2.0 * i as f64 + 1.0), s.h - r), r, 0.0, PI);
    }
    p.close_path();
    (p, Some(Point::new(s.w / 2.0, (s.h - r) / 2.0)))
}

/// Leaf-shaped dags along the foot, as on 15th century trappings.
fn banner_dagged(s: Size) -> Drawn {
    let n = 2 + (s.param * 6.0).round() as u32;
    let step = s.w / n as f64;
    let len = (step * 1.05).min(s.h * 0.4);
    let y = s.h - len;
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.line_to((s.w, 0.0));
    p.line_to((s.w, y));
    for i in 0..n {
        let x = s.w - step * i as f64;
        p.curve_to((x + step * 0.02, y + len * 0.45), (x - step * 0.38, y + len * 0.6), (x - step / 2.0, s.h));
        p.curve_to((x - step * 0.62, y + len * 0.6), (x - step * 1.02, y + len * 0.45), (x - step, y));
    }
    p.close_path();
    (p, Some(Point::new(s.w / 2.0, (y + len * 0.2) / 2.0)))
}

fn vertical_pennon(s: Size) -> Drawn {
    let (w, h) = (s.w, s.h);
    let b = (s.param - 0.35) * w * 0.4;
    let p = curves((0.0, 0.0), &[
        [(0.0, 0.0), (w, 0.0), (w, 0.0)],
        [(w * 5.0 / 6.0 + b, h / 3.0), (w * 2.0 / 3.0 + b, h * 2.0 / 3.0), (w / 2.0, h)],
        [(w / 3.0 - b, h * 2.0 / 3.0), (w / 6.0 - b, h / 3.0), (0.0, 0.0)],
    ]);
    (p, Some(Point::new(w / 2.0, h * 0.34)))
}

/// The garment itself: body and spread sleeves around a square neck.
fn tabard(s: Size) -> Drawn {
    let sleeve = 34.0 + 32.0 * s.param;
    let points = [
        (13.0, 0.0), (30.0, 3.0), (34.0 + sleeve, 16.0), (32.0 + sleeve * 0.94, 58.0), (36.0, 54.0), (41.0, 128.0),
        (-41.0, 128.0), (-36.0, 54.0), (-32.0 - sleeve * 0.94, 58.0), (-34.0 - sleeve, 16.0), (-30.0, 3.0), (-13.0, 0.0),
        (-9.0, 11.0), (9.0, 11.0),
    ];
    (rounded(&points.map(Point::from), 3.0), Some(Point::new(0.0, 60.0)))
}
