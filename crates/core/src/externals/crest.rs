//! Crests: the figure on the helm and what flanks it. Drawn standing on (0, 0); surrounds are
//! about 520 high.

use super::art::*;
use super::crowns::feather;
use super::curve::*;
use crate::model::Fill;
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Vec2};

/// Things a crest can sit between.
pub const CREST_SURROUNDS: &[Info] = &[
    Info::new("wings", "Pair of wings", "Wings"),
    Info::new("wing_single", "Single wing", "Wings"),
    Info::new("horns", "Buffalo horns", "Horns"),
    Info::new("bull_horns", "Bull's horns", "Horns"),
    Info::new("antlers", "Stag's antlers", "Horns"),
    Info::new("ostrich_plumes", "Ostrich plumes", "Feathers"),
    Info::new("peacock_feathers", "Peacock feathers", "Feathers"),
    Info::new("flags", "Two flags", "Other"),
    Info::new("flames", "Flames", "Other"),
    Info::new("laurel", "Laurel branches", "Other"),
    Info::new("rays", "Rays of glory", "Other"),
];

fn usual_fill(kind: &str) -> Fill {
    match kind {
        "horns" => Fill::from("gules"),
        "bull_horns" | "antlers" | "ostrich_plumes" => Fill::from("argent"),
        "peacock_feathers" | "laurel" => Fill::from("vert"),
        "flags" => Fill::from("azure"),
        "flames" => Fill::from("gules"),
        _ => Fill::from("or"),
    }
}

/// Room in the middle for the crest itself: half width and height it should keep to.
pub fn gap(kind: &str) -> (f64, f64) {
    match kind {
        "" => (300.0, 480.0),
        "wings" | "wing_single" => (150.0, 380.0),
        "antlers" => (120.0, 380.0),
        "flags" => (160.0, 420.0),
        "laurel" => (195.0, 420.0),
        _ => (165.0, 400.0),
    }
}

/// Whether a charge is as wide at its foot as anywhere else.
pub fn is_broad(charge: &str) -> bool {
    crate::charges::get(charge).is_some_and(|c| matches!(c.group.as_str(), "Buildings" | "Ships" | "Vehicles" | "Household"))
}

pub fn surround(a: &mut Art, kind: &str, fill: Option<&Fill>) {
    let fill = fill.cloned().unwrap_or_else(|| usual_fill(kind));
    match kind {
        "wings" => a.twice(|a| wing(a, &fill)),
        "wing_single" => {
            let lean = Affine::translate((-90.0, 0.0)) * Affine::scale_non_uniform(1.0, 1.0);
            a.with(lean, |a| wing(a, &fill));
        }
        "horns" => a.twice(|a| buffalo_horn(a, &fill)),
        "bull_horns" => a.twice(|a| bull_horn(a, &fill)),
        "antlers" => a.twice(|a| antler(a, &fill)),
        "ostrich_plumes" => plumes(a, &fill),
        "peacock_feathers" => peacock(a, &fill),
        "flags" => a.twice(|a| flag(a, &fill)),
        "flames" => flames(a, &fill),
        "laurel" => a.twice(|a| super::wreaths::branch(a, "laurel", &sprig(), &fill, "or".into(), 74.0, 0.93)),
        "rays" => rays(a, &fill),
        _ => {}
    }
}

fn sprig() -> Spine {
    Spine::from_path(&pd("M6 -4C110 -20 214 -110 226 -240C232 -330 196 -420 130 -480"))
}

/// The wing on the right, tip up, its bone on the inside.
fn wing(a: &mut Art, fill: &Fill) {
    let m = a.cloth(fill);
    let bone = Spine::from_path(&pd("M70 10C52 -80 58 -190 100 -280C124 -334 162 -366 214 -372"));
    // Flight feathers, then two rows of coverts, each overlapping the one before.
    let rows: [(usize, f64, f64, f64, f64); 3] = [(13, 200.0, 300.0, 24.0, 0.0), (12, 124.0, 168.0, 21.0, 5.0), (11, 72.0, 96.0, 17.0, 9.0)];
    for (row, (n, low, high, w, inset)) in rows.into_iter().enumerate() {
        for i in 0..n {
            let t = i as f64 / (n - 1) as f64;
            let root = bone.map(0.03 + 0.93 * t, inset);
            // All sweep upwards; the lowest lean out, the last ones point at the sky.
            let heading = -20.0 - 62.0 * t;
            let len = low + (high - low) * (t * 1.3).min(1.0) - 0.16 * high * ((t - 0.75) / 0.25).max(0.0);
            let s = Spine::grow(root, heading, len, &[-8.0, -14.0, 30.0]);
            if row == 0 {
                feather(a, &s, w, &m, &m, None);
            } else {
                covert(a, &s, w, &m);
            }
        }
    }
    let arm = bone.swell(|u| 9.0 + 26.0 * (u * std::f64::consts::PI).sin().powf(0.6) * (1.0 - 0.35 * u));
    a.fill(&arm, &m, LIT);
    a.inside(&arm, |a| {
        // Down on the shoulder.
        let mut scales = BezPath::new();
        for i in 0..26 {
            for k in -2..=2 {
                let u = 0.03 + i as f64 * 0.038 + if k % 2 == 0 { 0.0 } else { 0.019 };
                let p = bone.map(u, k as f64 * 11.0);
                scales.extend((Affine::translate(p.to_vec2()) * Affine::rotate((bone.heading(u) + 60.0).to_radians()) * pd("M-9 -5C-4 8 6 8 11 -5C6 3 -3 3 -9 -5Z")).iter());
            }
        }
        a.ink(&scales, &m);
    });
    // Curled terminal.
    let p = bone.point(1.0);
    a.with(Affine::translate(p.to_vec2()), |a| {
        a.fill(&pd("M-26 -14C-8 -30 26 -26 34 -2C40 20 18 38 0 30C-14 22 -10 4 4 6C-2 -4 -18 0 -30 12Z"), &m, LIT);
    });
}

/// Short overlapping feather without visible barbs.
fn covert(a: &mut Art, s: &Spine, w: f64, m: &Mat) {
    let shape = s.warp(&pd("M0 0C.05 -.7 .3 -1 .6 -1C.86 -1 1 -.55 1.01 0C1 .55 .86 1 .6 1C.3 1 .05 .7 0 0Z"), w);
    a.fill(&shape, m, LIT);
    a.inside(&shape, |a| {
        a.tint(&s.warp(&pd("M0 .1L1.02 0L1.02 1.1L0 1.1Z"), w), m, -0.35);
        a.tint(&s.warp(&sliver((0.3, -0.5), (0.5, -0.66), (0.75, -0.6), (0.94, -0.2), 0.3), w), m, 0.45);
    });
    a.ink(&s.warp(&sliver((0.1, 0.0), (0.4, 0.02), (0.7, 0.02), (0.92, 0.0), 0.09), w), m);
}

/// Shading that runs round a horn whatever way it bends.
fn round_horn(a: &mut Art, s: &Spine, w: &dyn Fn(f64) -> f64, m: &Mat) {
    let body = s.swell(w);
    a.fill(&body, m, ROUND);
    a.inside(&body, |a| {
        let side = |v0: f64, v1: f64| {
            let pts = |v: f64| -> Vec<Point> { (0..=24).map(|i| i as f64 / 24.0).map(|u| s.map(u, v * w(u))).collect() };
            join(smooth(&pts(v0), false), smooth(&pts(v1), false).reverse_subpaths())
        };
        a.tint(&side(0.35, 1.05), m, -0.4);
        a.tint(&side(0.7, 1.05), m, -0.35);
        a.tint(&side(-0.62, -0.22), m, 0.55);
    });
}

fn bands(a: &mut Art, s: &Spine, w: &dyn Fn(f64) -> f64, at: &[f64], m: &Mat) {
    for &u in at {
        let r = w(u) * 1.12;
        let dv = 7.0 / s.len;
        let band = |v0: f64, v1: f64| {
            let mut p = BezPath::new();
            p.move_to(s.map(u - dv, v0));
            p.quad_to(s.map(u + 1.4 * dv, 0.0), s.map(u - dv, v1));
            p.line_to(s.map(u + dv, v1));
            p.quad_to(s.map(u + 3.4 * dv, 0.0), s.map(u + dv, v0));
            p.close_path();
            p
        };
        a.fill(&band(-r, r), m, CYL);
    }
}

/// The open-ended horns of German crests.
fn buffalo_horn(a: &mut Art, fill: &Fill) {
    let m = a.cloth(fill);
    let gold = a.metal("or".into());
    let s = Spine::from_path(&pd("M62 8C110 -10 214 -70 226 -200C236 -300 150 -344 140 -430C136 -470 152 -500 176 -520"));
    let w = |u: f64| 46.0 * (1.0 - 0.52 * u) * (0.8 + 0.2 * (u * 4.0).min(1.0));
    round_horn(a, &s, &w, &m);
    bands(a, &s, &w, &[0.04, 0.955], &gold);
    let f = s.frame(1.0);
    a.with(f, |a| {
        a.fill(&ellipse(0.0, 0.0, 9.0, 27.0), &gold, LIT);
        a.fill(&ellipse(1.5, 0.0, 5.5, 20.0), &gold, HOLLOW);
    });
}

fn bull_horn(a: &mut Art, fill: &Fill) {
    let m = a.cloth(fill);
    let s = Spine::from_path(&pd("M78 30C120 -20 252 -60 262 -190C270 -290 214 -350 230 -450C234 -478 246 -500 262 -516"));
    let w = |u: f64| 2.0 + 48.0 * (1.0 - u).powf(0.72);
    round_horn(a, &s, &w, &m);
    let mut rings = BezPath::new();
    for i in 0..9 {
        let u = 0.05 + i as f64 * 0.045;
        rings.extend(sliver(tuple(s.map(u, -w(u))), tuple(s.map(u + 0.03, -w(u) * 0.4)), tuple(s.map(u + 0.03, w(u) * 0.4)), tuple(s.map(u, w(u))), 5.0).iter());
    }
    a.ink(&rings, &m);
    let tip = s.part(0.8, 1.0, 0.0);
    let t = Spine::from_path(&tip);
    let dark = a.dye("sable".into());
    a.fill(&t.swell(|u| w(0.8 + 0.2 * u)), &dark, ROUND);
}

fn tuple(p: Point) -> (f64, f64) {
    (p.x, p.y)
}

fn antler(a: &mut Art, fill: &Fill) {
    let m = a.cloth(fill);
    let beam = Spine::from_path(&pd("M34 6C44 -60 84 -110 146 -160C214 -214 244 -290 226 -390C222 -424 214 -450 196 -476"));
    let tines: [(f64, &str, f64); 6] = [
        (0.08, "M44 -50C60 -96 110 -110 150 -84C166 -74 172 -58 176 -40", 15.0),
        (0.22, "M80 -110C66 -160 74 -210 60 -262", 15.0),
        (0.46, "M176 -188C220 -200 262 -230 280 -286", 15.0),
        (0.62, "M224 -262C200 -300 176 -330 168 -384", 14.0),
        (0.8, "M230 -350C258 -380 284 -400 292 -450", 13.0),
        (0.92, "M220 -430C190 -444 158 -460 144 -500", 11.0),
    ];
    let taper = |w: f64| move |u: f64| 1.0 + w * (1.0 - u).powf(0.7);
    for (_, p, w) in tines {
        round_horn(a, &Spine::from_path(&pd(p)), &taper(w), &m);
    }
    round_horn(a, &beam, &taper(21.0), &m);
    let mut grain = BezPath::new();
    for (u0, v) in [(0.04, -6.0), (0.1, 5.0), (0.24, -4.0), (0.34, 5.0), (0.5, -3.0), (0.6, 4.0)] {
        let p = |u: f64| tuple(beam.map(u, v));
        grain.extend(sliver(p(u0), p(u0 + 0.05), p(u0 + 0.1), p(u0 + 0.16), 2.6).iter());
    }
    a.ink(&grain, &m);
    // Burr at the base.
    for (x, y, r) in [(20.0, -4.0, 9.0), (34.0, 2.0, 10.0), (48.0, -2.0, 9.0)] {
        a.bead(x, y, r, &m);
    }
}

/// Curling plume with a soft, lobed edge. `k` is the size of one unit of fine detail.
pub fn plume(a: &mut Art, s: &Spine, w: f64, m: &Mat, k: f64) {
    let n = 15;
    let width = |u: f64| w * (0.35 + 0.65 * (u * 2.4).min(1.0)) * if u > 0.8 { 1.0 - 0.5 * ((u - 0.8) / 0.2).powi(2) } else { 1.0 };
    let edge = |sign: f64| {
        let mut p = BezPath::new();
        p.move_to(s.map(0.0, sign * 4.0 * k));
        for i in 0..n {
            let f = |i: f64| 0.06 + 0.92 * i / n as f64;
            let (u0, u1) = (f(i as f64), f(i as f64 + 1.0));
            let (w0, w1) = (width(u0), width(u1));
            p.curve_to(s.map(u0 - 0.01, sign * w0 * 0.9), s.map(u0 + 0.03, sign * w1 * 1.16), s.map(u1 + 0.018, sign * w1 * 1.02));
            p.quad_to(s.map(u1 + 0.012, sign * w1 * 0.86), s.map(u1, sign * w1 * 0.8));
        }
        p
    };
    let mut body = edge(-1.0);
    body.curve_to(s.map(1.05, -w * 0.5), s.map(1.05, w * 0.4), s.map(0.98, width(0.98) * 0.8));
    append(&mut body, &edge(1.0).reverse_subpaths());
    body.close_path();
    a.fill(&body, m, LIT);
    a.inside(&body, |a| {
        a.tint(&s.band(0.0, 1.0, 0.0, w * 1.3), m, -0.3);
        let mut barbs = BezPath::new();
        for i in 0..n {
            let u = 0.04 + 0.92 * i as f64 / n as f64;
            for sign in [-1.0, 1.0] {
                let q = |du: f64, k: f64| tuple(s.map(u + du, sign * w * k));
                barbs.extend(sliver(q(0.0, 0.04), q(0.02, 0.3), q(0.045, 0.62), q(0.085, 0.98), 3.4 * k).iter());
            }
        }
        a.ink(&barbs, m);
        a.tint(&s.band(0.1, 0.9, -w * 0.62, -w * 0.3), m, 0.35);
    });
    a.fill(&s.swell(|u| k * (4.5 * (1.0 - u) + 0.6)), m, FLAT);
}

fn plumes(a: &mut Art, fill: &Fill) {
    let m = a.cloth(fill);
    a.twice(|a| {
        plume(a, &Spine::from_path(&pd("M40 6C70 -90 150 -160 220 -190C290 -216 330 -170 306 -120")), 38.0, &m, 1.0);
        plume(a, &Spine::from_path(&pd("M24 6C40 -130 90 -270 170 -340C230 -388 286 -346 268 -290")), 44.0, &m, 1.0);
        plume(a, &Spine::from_path(&pd("M10 6C14 -180 34 -350 90 -440C124 -490 180 -470 176 -410")), 46.0, &m, 1.0);
    });
}

fn peacock(a: &mut Art, fill: &Fill) {
    let m = a.cloth(fill);
    let gold = a.metal("or".into());
    let blue = a.dye("azure".into());
    let teal = a.dye("teal".into());
    for i in [-4i32, 4, -3, 3, -2, 2, -1, 1, 0] {
        let t = i as f64 / 4.0;
        let len = 470.0 - 90.0 * t.abs();
        let s = Spine::grow(Point::new(t * 60.0, 6.0), -90.0 + t * 50.0, len, &[0.0, t * 16.0, t * 40.0]);
        // Loose barbs along the stem.
        let mut barbs = BezPath::new();
        for k in 0..20 {
            let u = 0.16 + k as f64 * 0.032;
            for sign in [-1.0, 1.0] {
                let q = |du: f64, v: f64| tuple(s.map(u + du, sign * v));
                barbs.extend(sliver(q(0.0, 0.0), q(0.02, 10.0), q(0.045, 20.0), q(0.075, 27.0), 5.0).iter());
            }
        }
        a.face(&barbs, &m, LIT);
        a.rod(&s.part(0.0, 0.86, 0.0), &gold, 5.0);
        a.with(s.frame(0.9) * Affine::rotate(std::f64::consts::FRAC_PI_2), |a| {
            let mut fringe = BezPath::new();
            for k in -6i32..=6 {
                let v = Vec2::from_angle((k as f64 * 20.0 - 90.0).to_radians());
                fringe.extend(sliver((v.x * 20.0, v.y * 26.0), (v.x * 36.0 - v.y * 6.0, v.y * 44.0), (v.x * 48.0, v.y * 56.0), (v.x * 56.0 + v.y * 6.0, v.y * 66.0), 9.0).iter());
            }
            a.face(&fringe, &m, LIT);
            a.fill(&pd("M0 -56C30 -52 46 -26 42 4C38 34 18 50 0 56C-18 50 -38 34 -42 4C-46 -26 -30 -52 0 -56Z"), &m, LIT);
            a.fill(&pd("M0 -42C22 -38 32 -20 30 2C28 24 14 36 0 40C-14 36 -28 24 -30 2C-32 -20 -22 -38 0 -42Z"), &gold, LIT);
            a.fill(&pd("M0 -30C16 -28 23 -14 21 2C19 18 10 26 0 28C-10 26 -19 18 -21 2C-23 -14 -16 -28 0 -30Z"), &teal, BALL);
            a.fill(&pd("M0 -20C10 -20 15 -10 14 2C13 14 6 16 0 10C-6 16 -13 14 -14 2C-15 -10 -10 -20 0 -20Z"), &blue, BALL);
        });
    }
}

fn flag(a: &mut Art, fill: &Fill) {
    let m = a.cloth(fill);
    let gold = a.metal("or".into());
    let pole = Spine::from_points(&[Point::new(16.0, 10.0), Point::new(196.0, -520.0)]);
    waving(a, &pole, 0.52, 0.96, 230.0, &m);
    a.rod(&pole.path(), &gold, 9.0);
    a.with(pole.frame(1.0) * Affine::rotate(std::f64::consts::FRAC_PI_2), |a| {
        a.fill(&sym("M0 -62C6 -44 16 -34 14 -20C13 -10 6 -6 6 2L0 2"), &gold, LIT);
    });
}

/// Flag flying from a pole between two fractions of its length, to the right of travel.
pub fn waving(a: &mut Art, pole: &Spine, from: f64, to: f64, fly: f64, m: &Mat) {
    let (low, high) = (pole.point(from), pole.point(to));
    let up = high - low;
    let out = Vec2::new(-up.y, up.x) / up.hypot().max(1e-6);
    let droop = Vec2::new(0.0, fly * 0.34);
    let edge = |p: Point| {
        let at = |t: f64| p + out * (fly * t) + droop * (t * t) + up * (0.07 * (t * 7.0).sin());
        (0..=14).map(|i| at(i as f64 / 14.0)).collect::<Vec<_>>()
    };
    let (top, bottom) = (edge(high), edge(low));
    let back: Vec<Point> = bottom.iter().rev().copied().collect();
    let body = join(smooth(&top, false), smooth(&back, false));
    a.fill(&body, m, LIT);
    a.inside(&body, |a| {
        let fold = |i: usize, j: usize, t: f64, a: &mut Art| {
            let p = crate::geom::polygon(&[top[i], top[j], bottom[j], bottom[i]]);
            a.glaze(&p, m, (0.0, 0.0, 1.0, 0.25), &[(0.0, 0.0), (0.5, t), (1.0, 0.0)]);
        };
        fold(1, 5, 0.4, a);
        fold(4, 8, -0.6, a);
        fold(7, 11, 0.45, a);
        fold(10, 14, -0.6, a);
    });
}

fn flames(a: &mut Art, fill: &Fill) {
    let outer = a.cloth(fill);
    let mid = a.dye("orange".into());
    let core = a.dye("or".into());
    const TONGUE: &str = "M-52 10C-70 -60 -50 -120 -20 -170C2 -210 0 -260 -22 -310C40 -280 66 -220 58 -160C54 -130 62 -120 74 -140C96 -90 86 -30 52 10Z";
    for (x, k, flip) in [(-210.0, 0.86, -1.0), (210.0, 0.86, 1.0), (-128.0, 1.22, -1.0), (128.0, 1.22, 1.0), (-46.0, 1.5, 1.0), (52.0, 1.44, -1.0)] {
        for (m, s, y) in [(&outer, 1.0, 0.0), (&mid, 0.68, 4.0), (&core, 0.4, 6.0)] {
            let at = Affine::translate((x, y)) * Affine::rotate((x * 0.05f64).to_radians()) * Affine::scale_non_uniform(flip * k * s, k * s);
            a.fill(&(at * pd(TONGUE)), m, LIT);
        }
    }
}

fn rays(a: &mut Art, fill: &Fill) {
    let m = a.metal(match fill {
        Fill::Solid { ink } => *ink,
        f => f.main_ink(),
    });
    let n = 17;
    for pass in [1, 0] {
        for i in 0..n {
            if i % 2 != pass {
                continue;
            }
            let deg = -172.0 + 164.0 * i as f64 / (n - 1) as f64;
            let at = Affine::translate((0.0, -60.0)) * Affine::rotate((deg + 90.0).to_radians());
            let shape = if pass == 0 {
                sym("M0 -500L15 -60L0 0")
            } else {
                pd("M-13 -60C-30 -140 12 -200 -8 -280C-20 -330 0 -380 6 -430C4 -380 34 -330 20 -270C4 -200 40 -140 13 -60Z")
            };
            a.fill(&(at * shape), &m, LIT);
            if pass == 0 {
                a.tint(&(at * pd("M0 -490L0 -60L13 -60Z")), &m, -0.45);
            }
        }
    }
}

