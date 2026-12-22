//! The ground that supporters stand on.

use super::art::M::*;
use super::art::Op::*;
use super::art::*;
use super::curve::*;
use crate::color::Ink;
use crate::model::Compartment;
use crate::util::{Info, Rng};
use kurbo::{Affine, BezPath, Point};

pub const COMPARTMENTS: &[Info] = &[
    Info::new("grassy_mound", "Grassy mound", "Land"),
    Info::new("flowers", "Flowering meadow", "Land"),
    Info::new("rocky_mount", "Rocky mount", "Land"),
    Info::new("desert", "Desert dunes", "Land"),
    Info::new("snow", "Snow", "Land"),
    Info::new("waves", "Waves", "Water and sky"),
    Info::new("cloud", "Clouds", "Water and sky"),
    Info::new("castle_wall", "Castle wall", "Built"),
    Info::new("ironwork", "Scrolled ironwork", "Built"),
    Info::new("wooden", "Wooden stage", "Built"),
    Info::new("bar", "Moulded plinth", "Built"),
];

/// Ink usual for a kind (ground, second), for pickers and templates.
pub fn compartment_inks(kind: &str) -> (Ink, Ink) {
    let (a, b) = match kind {
        "rocky_mount" | "castle_wall" => ("cendree", "vert"),
        "desert" => ("buff", "tenne"),
        "snow" | "cloud" => ("argent", "celeste"),
        "waves" => ("azure", "argent"),
        "ironwork" | "bar" => ("or", "gules"),
        "wooden" => ("brunatre", "or"),
        "flowers" => ("vert", "gules"),
        _ => ("vert", "or"),
    };
    (a.into(), b.into())
}

#[derive(Default)]
pub struct Ground {
    /// Behind the field.
    pub back: String,
    /// In front of the field, behind the supporters.
    pub front: String,
    /// In front of the supporters' feet.
    pub over: String,
    /// How far it reaches below the line the supporters stand on.
    pub depth: f64,
}

/// Works in thousandths of the field: the standing line is y = 0, the ground spans ±`w`.
struct Site<'x> {
    w: f64,
    main: &'x Mat,
    second: &'x Mat,
    rng: Rng,
}

/// `hem` is half the width of the field's lower edge that must stay uncovered.
pub fn draw(a: &mut Art, c: &Compartment, at: Point, half: f64, hem: f64, u: f64) -> Ground {
    let main = match c.kind.as_str() {
        "castle_wall" | "ironwork" | "bar" => a.metal_fill(&c.fill),
        _ => a.cloth(&c.fill),
    };
    let second = a.dye(c.second);
    // Wide ground is built bigger, not just longer.
    let k = u / 1000.0 * (half / (0.95 * u)).clamp(0.6, 1.7);
    let mut s = Site { w: (half / k).clamp(200.0, 6000.0), main: &main, second: &second, rng: Rng::new(7) };
    let mut g = Ground::default();
    a.with(Affine::translate(at.to_vec2()) * Affine::scale(k), |a| {
        let before = a.bounds.take();
        a.raised(|a| match c.kind.as_str() {
            "rocky_mount" => rocks(a, &mut s),
            "desert" => dunes(a, &mut s, true),
            "snow" => dunes(a, &mut s, false),
            "waves" => waves(a, &mut s),
            "cloud" => clouds(a, &mut s),
            "castle_wall" => wall(a, &mut s),
            "ironwork" => ironwork(a, &mut s),
            "wooden" => stage(a, &mut s),
            "bar" => plinth(a, &mut s),
            "flowers" => meadow(a, &mut s, true),
            _ => meadow(a, &mut s, false),
        });
        g.back = a.take();
        g.depth = a.bounds.map_or(0.0, |b| (b.y1 - at.y).max(0.0));
        if let Some(b) = before {
            a.grow(b);
        }
        // A little growth or spray over the feet plants the supporters on the ground.
        if matches!(c.kind.as_str(), "grassy_mound" | "flowers" | "") {
            let n = (s.w / 120.0) as usize;
            for i in 0..=2 * n {
                let x = -s.w * 0.92 + 1.84 * s.w * i as f64 / (2 * n).max(1) as f64;
                if x.abs() * k < hem + 0.04 * u {
                    continue;
                }
                tuft(a, x + s.rng.range(-18.0, 18.0), 16.0 + 26.0 * (x / s.w).powi(2), s.rng.range(0.62, 0.9), &main, &mut s.rng);
            }
        }
        g.over = a.take();
    });
    g
}

/// Outline of a flat-topped island: gently uneven above, tapering below.
fn island(w: f64, top: f64, depth: f64, bumps: &mut Rng) -> BezPath {
    let n = ((w / 110.0) as usize).clamp(4, 40);
    let mut upper: Vec<Point> = (0..=n).map(|i| {
        let t = -1.0 + 2.0 * i as f64 / n as f64;
        Point::new(t * w, top + 34.0 * t.powi(6) + bumps.range(-9.0, 9.0))
    }).collect();
    let lower = (0..=n).map(|i| {
        let t = 1.0 - 2.0 * i as f64 / n as f64;
        Point::new(t * w * 0.985, top + 34.0 * t.powi(6) + 20.0 + (depth - 20.0) * (1.0 - t.powi(2)).max(0.0).powf(0.6) + bumps.range(-6.0, 6.0))
    });
    upper.extend(lower);
    smooth(&upper, true)
}

fn tuft(a: &mut Art, x: f64, y: f64, k: f64, m: &Mat, rng: &mut Rng) {
    a.with(Affine::translate((x, y)) * Affine::scale(k), |a| {
        let mut dark = BezPath::new();
        let mut light = BezPath::new();
        for i in -4i32..=4 {
            let t = i as f64 / 4.0;
            let lean = t * 40.0 + rng.range(-8.0, 8.0);
            let h = 74.0 * (1.0 - 0.45 * t.abs()) * rng.range(0.8, 1.15);
            let blade = |w: f64, dx: f64| sliver((t * 16.0 + dx, 4.0), (t * 16.0 + dx, -h * 0.4), (lean * 0.7 + dx, -h * 0.8), (lean * 1.2 + dx, -h), w);
            dark.extend(blade(12.0, 0.0).iter());
            light.extend(blade(6.0, -1.0).iter());
        }
        a.fill(&dark, m, FALL);
        a.tint(&light, m, 0.45);
    });
}

fn meadow(a: &mut Art, s: &mut Site, blooms: bool) {
    let body = island(s.w, -8.0, 165.0, &mut s.rng);
    let n = (s.w / 58.0) as usize;
    for i in 0..=2 * n {
        let t = -1.0 + i as f64 / n as f64;
        let k = s.rng.range(0.7, 1.05);
        tuft(a, t * s.w * 0.97, 10.0 + 34.0 * t.powi(6), k, s.main, &mut s.rng);
    }
    a.fill(&body, s.main, FALL);
    a.glaze(&body, s.main, (0.0, 0.0, 0.0, 1.0), &[(0.0, 0.35), (0.35, 0.1), (0.7, -0.35), (1.0, -0.8)]);
    // Banks of turf: each step is a soft edge of blades over the shade below it.
    for row in 0..4 {
        let y = 50.0 + 38.0 * row as f64;
        // Up to the lower rim, so that the outline is grass as well.
        let reach = s.w * (1.0 - ((y - 22.0) / 152.0).clamp(0.0, 1.0).powf(1.67)).max(0.0).sqrt();
        let m = (reach / 32.0) as usize;
        for i in 0..=2 * m {
            let t = -1.0 + i as f64 / m.max(1) as f64;
            let wave = 13.0 * (t * reach / 95.0 + row as f64 * 1.9).sin();
            let k = s.rng.range(0.42, 0.74);
            tuft(a, t * reach + s.rng.range(-9.0, 9.0), y - 26.0 * t * t + 0.6 * wave, k, s.main, &mut s.rng);
        }
    }
    if blooms {
        let m = (s.w / 92.0) as usize;
        for i in 0..=2 * m {
            let t = -1.0 + i as f64 / m as f64;
            let y = 26.0 + s.rng.range(0.0, 1.0) * 118.0 * (1.0 - t * t) + 20.0 * t.powi(4);
            let x = t * s.w * 0.94 + s.rng.range(-16.0, 16.0);
            bloom(a, x, y, s.rng.range(0.95, 1.4), s.second, s.rng.f64() * 72.0);
        }
    }
}

fn bloom(a: &mut Art, x: f64, y: f64, k: f64, m: &Mat, turn: f64) {
    let heart = a.metal("or".into());
    a.with(Affine::translate((x, y)) * Affine::rotate(turn.to_radians()) * Affine::scale(k), |a| {
        for i in 0..5 {
            let p = Affine::rotate((72.0 * i as f64).to_radians()) * pd("M0 0C-15 -5 -18 -20 -10 -27C-6 -31 -2 -29 0 -25C2 -29 6 -31 10 -27C18 -20 15 -5 0 0Z");
            a.fill(&p, m, LIT);
        }
        a.bead(0.0, 0.0, 6.5, &heart);
    });
}

fn rocks(a: &mut Art, s: &mut Site) {
    let ledge = island(s.w, 6.0, 170.0, &mut s.rng);
    a.fill(&ledge, s.main, HOLLOW);
    for (row, size, y) in [(0, 1.0, 58.0), (1, 0.9, 112.0), (2, 0.72, 158.0)] {
        let reach = s.w * (0.97 - 0.2 * row as f64);
        let n = (reach / (72.0 * size)).max(2.0) as usize;
        for i in 0..=2 * n {
            let t = -1.0 + i as f64 / n as f64;
            let x = t * reach + s.rng.range(-12.0, 12.0);
            // Flat enough on top to stand on.
            let k = size * s.rng.range(0.85, 1.2);
            rock(a, x, y + 30.0 * t.powi(6) + s.rng.range(-6.0, 6.0), k, s.main, &mut s.rng);
        }
    }
    let n = (s.w / 210.0) as usize;
    for i in 0..=2 * n {
        let x = -s.w * 0.9 + 1.8 * s.w * i as f64 / (2 * n).max(1) as f64 + s.rng.range(-30.0, 30.0);
        tuft(a, x, 34.0 + s.rng.range(0.0, 60.0), 0.45, s.second, &mut s.rng);
    }
}

/// Faceted boulder standing on (x, y).
fn rock(a: &mut Art, x: f64, y: f64, k: f64, m: &Mat, rng: &mut Rng) {
    let mut p = |bx: f64, by: f64| Point::new(x + k * (bx + rng.range(-9.0, 9.0)), y + k * (by + rng.range(-6.0, 6.0)));
    let (l0, l1, t0, t1, r1, r0, b) = (p(-58.0, 8.0), p(-46.0, -34.0), p(-20.0, -60.0), p(24.0, -58.0), p(50.0, -30.0), p(58.0, 10.0), p(4.0, 26.0));
    let (c0, c1) = (p(-10.0, -24.0), p(20.0, -18.0));
    let face = |v: &[Point]| crate::geom::polygon(v);
    a.fill(&face(&[l0, l1, t0, t1, r1, r0, b]), m, LIT);
    a.tint(&face(&[t0, t1, c1, c0]), m, 0.6);
    a.tint(&face(&[l1, t0, c0]), m, 0.3);
    a.tint(&face(&[t1, r1, r0, c1]), m, -0.35);
    a.tint(&face(&[c0, c1, r0, b, l0]), m, -0.5);
    let mut cracks = BezPath::new();
    for (p, q) in [(l1, c0), (t0, c0), (c0, c1), (c1, t1), (c1, r0), (c0, b)] {
        cracks.extend(sliver((p.x, p.y), (p.x * 0.7 + q.x * 0.3, p.y * 0.7 + q.y * 0.3), (p.x * 0.3 + q.x * 0.7, p.y * 0.3 + q.y * 0.7), (q.x, q.y), 3.4).iter());
    }
    a.ink(&cracks, m);
}

fn dunes(a: &mut Art, s: &mut Site, sand: bool) {
    let layers = [(1.0, -10.0, 150.0), (0.9, 38.0, 128.0), (0.72, 84.0, 98.0)];
    for (k, y, depth) in layers {
        let w = s.w * k;
        let n = 6;
        let phase = s.rng.range(0.0, 3.0);
        let mut top: Vec<Point> = (0..=n).map(|i| {
            let t = -1.0 + 2.0 * i as f64 / n as f64;
            Point::new(t * w, y + 30.0 * t.powi(4) + 15.0 * (i as f64 * 2.4 + phase).sin() * (1.0 - t.abs()).min(0.4) / 0.4)
        }).collect();
        let crest = smooth(&top, false);
        for i in 1..n {
            let t = 1.0 - 2.0 * i as f64 / n as f64;
            top.push(Point::new(t * w * 0.94, y + 26.0 + (depth - 26.0) * (1.0 - t * t).powf(0.6)));
        }
        let body = smooth(&top, true);
        a.fill(&body, s.main, FALL);
        a.inside(&body, |a| {
            let c = Spine::from_path(&crest);
            if sand {
                for r in 1..5 {
                    let mut ripple = BezPath::new();
                    for i in 0..14 {
                        let u0 = 0.04 + i as f64 * 0.068 + if r % 2 == 0 { 0.03 } else { 0.0 };
                        let q = |u: f64, v: f64| { let p = c.point(u); (p.x, p.y + v) };
                        let v = r as f64 * 17.0;
                        ripple.extend(sliver(q(u0, v), q(u0 + 0.015, v + 7.0), q(u0 + 0.03, v + 7.0), q(u0 + 0.05, v), 4.0).iter());
                    }
                    a.ink(&ripple, s.main);
                }
            } else {
                a.tint(&c.band(0.0, 1.0, 34.0, 200.0), s.second, 0.0);
            }
            a.glaze(&body, if sand { s.main } else { s.second }, (0.0, 0.0, 0.25, 1.0), &[(0.0, 0.4), (0.3, 0.0), (0.6, -0.2), (1.0, -0.55)]);
        });
    }
    if !sand {
        for _ in 0..(s.w / 60.0) as usize {
            let (x, y) = (s.rng.range(-0.85, 0.85) * s.w, s.rng.range(20.0, 90.0));
            let k = s.rng.range(0.5, 1.0);
            a.tint(&(Affine::translate((x, y)) * Affine::scale(k) * pd("M0 -11C1.500 -3 3 -1.500 11 0C3 1.500 1.500 3 0 11C-1.500 3 -3 1.500 -11 0C-3 -1.500 -1.500 -3 0 -11Z")), s.second, -0.5);
        }
    }
}

fn waves(a: &mut Art, s: &mut Site) {
    // Rolling crests with curling tips, row over row.
    for row in 0..4 {
        let w = s.w * (1.0 - 0.045 * row as f64 * row as f64);
        let y = -14.0 + 46.0 * row as f64;
        let n = ((w / 62.0) as usize).max(4);
        let step = 2.0 * w / n as f64;
        let mut top = BezPath::new();
        let mut foam = BezPath::new();
        let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
        for i in 0..n {
            let t = (i as f64 + shift) / n as f64;
            let x0 = -w + t * 2.0 * w;
            let dy = y + 26.0 * (2.0 * t - 1.0).powi(4);
            let at = |x: f64, v: f64| (x0 + x * step, dy + v);
            if i == 0 {
                top.move_to((-w, dy + 22.0));
                top.line_to(at(0.0, 22.0));
            }
            top.curve_to(at(0.28, 20.0), at(0.36, -20.0), at(0.62, -22.0));
            top.curve_to(at(0.82, -24.0), at(0.96, -8.0), at(0.86, 4.0));
            top.curve_to(at(0.80, 10.0), at(0.70, 6.0), at(0.72, -2.0));
            top.curve_to(at(0.66, 14.0), at(0.80, 24.0), at(1.0, 22.0));
            foam.extend(sliver(at(0.08, 30.0), at(0.32, 26.0), at(0.42, -8.0), at(0.66, -10.0), 7.0).iter());
            foam.extend(sliver(at(0.24, 42.0), at(0.44, 36.0), at(0.50, 10.0), at(0.62, 6.0), 4.5).iter());
        }
        let end = top.segments().last().map_or(Point::ORIGIN, |s| kurbo::ParamCurve::end(&s));
        top.line_to((w.max(end.x), end.y));
        let low = y + 74.0;
        top.curve_to((w * 0.98, low + 24.0), (w * 0.4, low + 34.0), (0.0, low + 34.0));
        top.curve_to((-w * 0.4, low + 34.0), (-w * 0.98, low + 24.0), (-w, y + 48.0));
        top.close_path();
        a.fill(&top, s.main, FALL);
        a.inside(&top, |a| a.face(&foam, s.second, FLAT));
    }
}

fn clouds(a: &mut Art, s: &mut Site) {
    // Big billows at the back, smaller curls in front; every puff carries an engraved curl.
    for (y, r, reach) in [(34.0, 88.0, 0.97), (92.0, 76.0, 0.84), (140.0, 58.0, 0.62)] {
        let w = s.w * reach;
        let n = ((w / (1.25 * r)).round() as usize).max(1);
        for i in 0..=2 * n {
            let j = if i % 2 == 0 { i / 2 } else { 2 * n - i / 2 };
            let t = -1.0 + j as f64 / n as f64;
            let r = r * s.rng.range(0.88, 1.12) * (1.0 - 0.34 * t.powi(4));
            let (x, y) = (t * w * 0.94, y + 16.0 * t.powi(4) + s.rng.range(-5.0, 5.0));
            let puff = Affine::translate((x, y)) * Affine::scale_non_uniform(if t < 0.0 { r } else { -r }, r * 0.86);
            let body = puff * circle(0.0, 0.0, 1.0);
            a.fill(&body, s.main, LIT);
            a.glaze(&body, s.second, (0.0, 0.0, 0.25, 1.0), &[(0.0, 0.0), (0.45, 0.0), (1.0, -0.55)]);
            let mut curl = BezPath::new();
            for (p0, p1, p2, p3, w) in [
                ((-0.74, 0.22), (-0.72, -0.46), (0.06, -0.78), (0.36, -0.22), 0.075),
                ((0.36, -0.22), (0.50, 0.16), (0.10, 0.40), (-0.12, 0.14), 0.075),
                ((-0.12, 0.14), (-0.22, -0.06), (0.02, -0.16), (0.10, -0.02), 0.06),
                ((-0.86, 0.10), (-0.80, 0.44), (-0.60, 0.62), (-0.34, 0.70), 0.05),
            ] {
                curl.extend((puff * sliver(p0, p1, p2, p3, w)).iter());
            }
            a.ink(&curl, s.main);
        }
    }
}

fn wall(a: &mut Art, s: &mut Site) {
    let w = s.w;
    let n = ((w / 95.0) as usize).max(3) * 2 + 1;
    let step = 2.0 * w / n as f64;
    let mut top = BezPath::new();
    top.move_to((-w, 170.0));
    for i in 0..n {
        let x = -w + i as f64 * step;
        let y = if i % 2 == 0 { -4.0 } else { 34.0 };
        top.line_to((x, y));
        top.line_to((x + step, y));
    }
    top.line_to((w, 170.0));
    top.close_path();
    a.fill(&top, s.main, FALL);
    a.inside(&top, |a| {
        let mut joints = BezPath::new();
        for (r, y) in [34.0, 68.0, 102.0, 136.0].into_iter().enumerate() {
            joints.extend(pd(&format!("M{} {y}L{} {y}", -w, w)).iter());
            let m = (2.0 * w / 74.0) as usize;
            for i in 0..=m {
                let x = -w + (i as f64 + if r % 2 == 0 { 0.5 } else { 0.0 }) * 2.0 * w / m as f64;
                joints.extend(pd(&format!("M{x} {y}L{x} {}", y + 34.0)).iter());
                if s.rng.chance(0.3) {
                    let t = s.rng.range(-0.3, 0.3);
                    a.tint(&rect(x, y, x + 2.0 * w / m as f64, y + 34.0), s.main, t);
                }
            }
        }
        a.line(&joints, s.main, 0.8);
        a.line(&(Affine::translate((-2.0, 2.0)) * joints), s.main, 0.3);
        // Shade below each merlon's coping, ivy here and there.
        for i in 0..n {
            if i % 2 == 0 {
                a.tint(&rect(-w + i as f64 * step, 6.0, -w + (i + 1) as f64 * step, 12.0), s.main, -0.5);
            }
        }
    });
    for i in 0..n {
        if i % 2 == 0 {
            let x = -w + i as f64 * step;
            a.fill(&rect(x - 5.0, -16.0, x + step + 5.0, 2.0), s.main, BAR);
        }
    }
    a.fill(&rect(-w - 14.0, 160.0, w + 14.0, 184.0), s.main, BAR);
}

fn ironwork(a: &mut Art, s: &mut Site) {
    // Repeating C and S scrolls with acanthus husks, mirrored about the middle.
    let w = s.w;
    a.twice(|a| {
        let n = ((w / 330.0).round() as usize).max(1);
        let step = (w - 60.0) / n as f64;
        for i in (0..n).rev() {
            let x = 30.0 + i as f64 * step;
            let e = x + step;
            let big = Spine::through(&[Point::new(x, 118.0), Point::new(x + 0.2 * step, 40.0), Point::new(x + 0.55 * step, 34.0), Point::new(e - 0.12 * step, 86.0), Point::new(e, 34.0)]);
            a.fill(&big.swell(|u| 7.0 + 12.0 * (std::f64::consts::PI * u).sin()), s.main, BAR);
            for (px, py, h, len, turn) in [
                (x + 0.02 * step, 112.0, 200.0, 190.0, -640.0),
                (e, 36.0, -80.0, 170.0, 640.0),
                (x + 0.45 * step, 38.0, 50.0, 230.0, 620.0),
                (x + 0.60 * step, 44.0, 120.0, 210.0, -600.0),
            ] {
                let c = Spine::grow(Point::new(px, py), h, len, &[turn * 0.3, turn, turn * 1.9]);
                a.fill(&c.swell(|u| 11.0 * (1.0 - 0.6 * u)), s.main, LIT);
                let p = c.point(1.0);
                a.bead(p.x, p.y, 12.0, s.main);
            }
            // Husk leaves where the scrolls part.
            for (px, py, r) in [(x + 0.45 * step, 40.0, 60.0), (x + 0.45 * step, 40.0, 116.0), (x + 0.3 * step, 40.0, 150.0)] {
                a.with(Affine::translate((px, py)) * Affine::rotate((r as f64).to_radians()) * Affine::scale(0.82), |a| {
                    a.fill(&pd("M0 0C20 -22 44 -20 52 -8C64 -20 86 -16 88 -4C100 -8 112 0 120 10C100 8 92 18 80 14C72 26 54 24 48 14C32 22 12 16 0 0Z"), s.main, LIT);
                    a.ink(&sliver((6.0, 0.0), (36.0, -4.0), (70.0, -2.0), (108.0, 7.0), 3.6), s.main);
                });
            }
        }
        a.fill(&Spine::grow(Point::new(w - 40.0, 30.0), 0.0, 230.0, &[60.0, 320.0, 1100.0]).swell(|u| 13.0 * (1.0 - 0.6 * u)), s.main, LIT);
    });
    a.fill(&pd(&format!("M{0} -6L{1} -6C{2} -4 {2} 24 {1} 26L{0} 26C{3} 24 {3} -4 {0} -6Z", -w, w, w + 20.0, -w - 20.0)), s.main, BAR);
    let m = a.mats(s.main.clone(), s.second.clone(), s.second.clone());
    a.play(&[
        Sym(A, LIT, "M0 20C30 24 56 50 52 84C48 122 24 150 0 176"),
        Sym(B, BALL, "M0 44C22 46 34 62 32 86C30 110 16 128 0 146"),
        Tint(B, 0.6, "M-6 54C-24 62 -26 86 -18 104C-14 86 -12 70 -6 54Z"),
    ], &m);
}

fn stage(a: &mut Art, s: &mut Site) {
    let w = s.w;
    a.fill(&rect(-w * 0.95, 60.0, w * 0.95, 150.0), s.main, HOLLOW);
    for i in 0..((w / 150.0) as usize * 2 + 1).max(3) {
        let n = ((w / 150.0) as usize * 2 + 1).max(3);
        let x = -w * 0.9 + 1.8 * w * i as f64 / (n - 1) as f64;
        a.fill(&rect(x - 24.0, 48.0, x + 24.0, 160.0), s.main, CYL);
    }
    a.fill(&rect(-w * 0.97, 128.0, w * 0.97, 152.0), s.main, BAR);
    for (y0, y1, over) in [(24.0, 66.0, 0.0), (-6.0, 26.0, 16.0)] {
        let plank = rect(-w - over, y0, w + over, y1);
        a.fill(&plank, s.main, BAR);
        let mut grain = BezPath::new();
        for _ in 0..(w / 22.0) as usize {
            let (x, y, l) = (s.rng.range(-w, w * 0.9), s.rng.range(y0 + 5.0, y1 - 5.0), s.rng.range(40.0, 190.0));
            grain.extend(sliver((x, y), (x + l * 0.3, y - 2.5), (x + l * 0.7, y + 2.5), (x + l, y), 2.0).iter());
        }
        a.inside(&plank, |a| a.ink(&grain, s.main));
    }
    let n = ((w / 160.0) as usize).max(2);
    for i in 0..=2 * n {
        a.bead(-w * 0.96 + 1.92 * w * i as f64 / (2 * n) as f64, 46.0, 9.0, s.second);
    }
}

fn plinth(a: &mut Art, s: &mut Site) {
    let w = s.w;
    a.fill(&rect(-w * 0.96, 30.0, w * 0.96, 84.0), s.main, BAR);
    let mut darts = BezPath::new();
    let n = ((w / 34.0) as usize).max(4);
    for i in 0..=2 * n {
        let x = -w * 0.93 + 1.86 * w * i as f64 / (2 * n) as f64;
        darts.extend(sliver((x, 38.0), (x - 13.0, 52.0), (x - 9.0, 72.0), (x, 78.0), 4.0).iter());
        darts.extend(sliver((x, 38.0), (x + 13.0, 52.0), (x + 9.0, 72.0), (x, 78.0), 4.0).iter());
    }
    a.ink(&darts, s.main);
    a.fill(&pd(&format!("M{} -8L{w} -8C{1} -6 {1} 14 {w} 16L{2} 34L{3} 34L{0} 16C{4} 14 {4} -6 {0} -8Z", -w, w + 14.0, w * 0.97, -w * 0.97, -w - 14.0).replace("M -", "M-")), s.main, BAR);
    a.fill(&rect(-w, 82.0, w, 104.0), s.main, BAR);
    for x in [-1.0, 1.0] {
        a.bead(x * w * 0.985, 57.0, 15.0, s.second);
    }
}

