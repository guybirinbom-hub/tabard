//! Wreaths of branches around the field.

use super::art::*;
use super::curve::*;
use crate::color::Ink;
use crate::geom::Geom;
use crate::model::{Fill, Wreath};
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Vec2};

pub const WREATHS: &[Info] = &[
    Info::new("laurel", "Laurel", "Leaves"),
    Info::new("oak", "Oak with acorns", "Leaves"),
    Info::new("laurel_and_oak", "Laurel and oak", "Leaves"),
    Info::new("olive", "Olive", "Leaves"),
    Info::new("palm", "Palm", "Leaves"),
    Info::new("holly", "Holly", "Leaves"),
    Info::new("wheat", "Ears of wheat", "Harvest"),
    Info::new("vine", "Vine with grapes", "Harvest"),
    Info::new("roses", "Roses", "Flowers"),
    Info::new("thistle", "Thistles", "Flowers"),
];

const LAUREL_LEAF: &str = "M0 0C14 -30 52 -34 100 0C54 26 16 24 0 0Z";
const OLIVE_LEAF: &str = "M0 0C20 -17 60 -20 100 -2C62 15 22 15 0 0Z";
const OAK_LEAF: &str = "M0 0C6 -10 14 -12 20 -8C18 -26 34 -34 42 -20C44 -40 64 -44 68 -26C76 -40 92 -34 88 -18C98 -20 108 -10 104 0C108 10 98 20 88 18C92 34 76 40 68 26C64 44 44 40 42 20C34 34 18 26 20 8C14 12 6 10 0 0Z";
const HOLLY_LEAF: &str = "M0 0C10 -6 16 -14 18 -30C28 -20 36 -18 46 -34C52 -22 62 -20 76 -28C78 -14 88 -6 108 0C88 6 78 14 76 28C62 20 52 22 46 34C36 18 28 20 18 30C16 14 10 6 0 0Z";
const VINE_LEAF: &str = "M0 0C-6 -14 2 -34 22 -40C22 -52 36 -60 48 -52C60 -48 62 -40 60 -32C78 -36 96 -22 108 0C96 22 78 36 60 32C62 40 60 48 48 52C36 60 22 52 22 40C2 34 -6 14 0 0Z";
const ROSE_LEAF: &str = "M0 0C16 -28 50 -36 96 0C50 36 16 28 0 0Z";

fn leaf(a: &mut Art, at: Affine, shape: &str, m: &Mat, veins: bool) {
    a.with(at, |a| {
        let body = pd(shape);
        a.fill(&body, m, LIT);
        a.inside(&body, |a| {
            a.tint(&pd("M-4 0C30 2 70 2 112 0L112 60L-4 60Z"), m, -0.38);
            a.tint(&sliver((14.0, -8.0), (34.0, -20.0), (60.0, -20.0), (84.0, -8.0), 9.0), m, 0.5);
            if veins {
                let mut v = BezPath::new();
                for x in [18.0, 36.0, 54.0, 70.0] {
                    for s in [-1.0, 1.0] {
                        v.extend(sliver((x, 0.0), (x + 8.0, s * 6.0), (x + 14.0, s * 12.0), (x + 20.0, s * 20.0), 1.8).iter());
                    }
                }
                a.ink(&v, m);
            }
        });
        a.ink(&sliver((-6.0, 0.0), (30.0, -2.0), (60.0, -2.0), (94.0, 0.0), 3.4), m);
    });
}

fn acorn(a: &mut Art, at: Affine, m: &Mat, cup: &Mat) {
    a.with(at, |a| {
        a.fill(&pd("M14 -13C34 -16 50 -10 58 0C50 10 34 16 14 13Z"), m, BALL);
        a.fill(&pd("M-2 -3C2 -16 12 -20 22 -17C25 -8 25 8 22 17C12 20 2 16 -2 3Z"), cup, LIT);
        a.line(&pd("M8 -14C11 -5 11 5 8 14M16 -16C19 -5 19 5 16 16"), cup, 0.5);
    });
}

fn ear(a: &mut Art, at: Affine, m: &Mat) {
    a.with(at, |a| {
        a.line(&pd("M60 0L150 -10M60 0L156 8M40 0L140 -30M40 0L142 30"), m, 0.55);
        for i in (0..5).rev() {
            let x = i as f64 * 17.0;
            for s in [-1.0, 1.0] {
                a.fill(&(Affine::translate((x, s * 4.0)) * Affine::rotate(s * 0.42) * pd("M0 0C8 -11 26 -12 36 0C26 9 8 9 0 0Z")), m, LIT);
            }
        }
        a.fill(&pd("M78 0C86 -9 100 -8 112 0C100 8 86 9 78 0Z"), m, LIT);
    });
}

fn rose(a: &mut Art, at: Affine, m: &Mat, heart: &Mat) {
    a.with(at, |a| {
        for (r, k, turn) in [(1.0, 1.0, 0.0), (0.6, 0.62, 36.0f64)] {
            for i in 0..5 {
                let p = Affine::rotate((72.0 * i as f64 + turn).to_radians()) * Affine::scale(k);
                a.fill(&(p * pd("M0 0C-20 -8 -30 -26 -20 -40C-14 -48 -6 -46 0 -40C6 -46 14 -48 20 -40C30 -26 20 -8 0 0Z")), m, if r > 0.9 { LIT } else { FALL });
            }
        }
        a.bead(0.0, 0.0, 9.0, heart);
    });
}

fn thistle_head(a: &mut Art, at: Affine, m: &Mat, bulb: &Mat) {
    a.with(at, |a| {
        a.fill(&pd("M20 -14C34 -30 52 -36 74 -34C66 -26 66 -22 78 -18C68 -12 68 -8 82 -4C70 0 70 4 82 8C70 10 68 14 78 20C66 22 66 28 72 36C52 36 34 30 20 14Z"), m, LIT);
        a.line(&pd("M30 -10L62 -22M32 0L70 -2M30 10L62 24"), m, 0.6);
        a.fill(&pd("M-2 0C2 -20 20 -26 34 -16C38 -6 38 6 34 16C20 26 2 20 -2 0Z"), bulb, BALL);
        a.line(&pd("M8 -14L28 14M18 -18L34 6M4 2L18 20M8 14L28 -14M18 18L34 -6M4 -2L18 -20"), bulb, 0.5);
    });
}

fn grapes(a: &mut Art, at: Affine, m: &Mat) {
    let c = at * Point::ORIGIN;
    let k = at.determinant().abs().sqrt();
    // Bunches always hang down.
    let sx = if at.as_coeffs()[0] * at.as_coeffs()[3] < 0.0 { -1.0 } else { 1.0 };
    a.with(Affine::translate(c.to_vec2()) * Affine::scale_non_uniform(sx * k, k), |a| {
        for (row, n) in [(0, 3), (1, 4), (2, 3), (3, 2), (4, 1)] {
            for i in 0..n {
                a.bead((i as f64 - (n - 1) as f64 / 2.0) * 16.0, 12.0 + row as f64 * 14.0, 9.6, m);
            }
        }
    });
}

/// One branch growing along `s`. `size` is the length of a leaf in local units; `fill_to` is how far
/// along the spine leaves go.
pub fn branch(a: &mut Art, kind: &str, s: &Spine, fill: &Fill, second: Ink, size: f64, fill_to: f64) {
    let m = a.cloth(fill);
    let fruit = a.metal(second);
    let k = size / 100.0;
    let pitch = match kind {
        "olive" => 0.46,
        "palm" => 0.20,
        "wheat" => 0.52,
        "vine" => 0.80,
        "oak" | "holly" => 0.62,
        "roses" | "thistle" => 0.6,
        _ => 0.40,
    } * size;
    let stem = if kind == "wheat" { &fruit } else { &m };
    a.rod(&s.part(0.0, fill_to, 0.0), stem, 7.0 * k);
    let n = ((s.len * fill_to / pitch) as usize).clamp(3, 90);
    let last = n - 1;
    for i in (0..n).rev() {
        let t = i as f64 / last as f64;
        let u = 0.015 + (fill_to - 0.02) * t;
        // Leaves get smaller towards the tip.
        let taper = k * (1.0 - 0.34 * t) * (0.72 + 0.28 * (t * 9.0).min(1.0));
        let side = |sign: f64, spread: f64, scale: f64| {
            s.frame(u) * Affine::scale_non_uniform(1.0, sign) * Affine::rotate((spread * (1.0 - 0.25 * t)).to_radians()) * Affine::scale(taper * scale)
        };
        // Which piece of a repeating group this is.
        let beat = i % 3;
        match kind {
            "oak" | "holly" | "vine" | "roses" | "thistle" => {
                let shape = match kind {
                    "oak" => OAK_LEAF,
                    "holly" => HOLLY_LEAF,
                    "vine" => VINE_LEAF,
                    "roses" => ROSE_LEAF,
                    _ => HOLLY_LEAF,
                };
                for sign in [-1.0, 1.0] {
                    leaf(a, side(sign, 46.0, 1.0), shape, &m, kind != "holly");
                }
                let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                match (kind, beat) {
                    ("oak", 0 | 1) => acorn(a, side(-sign, 12.0, 0.8), &fruit, &m),
                    ("holly", _) => {
                        for (x, y) in [(-6.0, -8.0), (8.0, 4.0), (-8.0, 9.0)] {
                            let p = side(1.0, 0.0, 1.0) * Point::new(x, y);
                            a.bead(p.x, p.y, 10.0 * taper, &fruit);
                        }
                    }
                    ("roses", 1) => rose(a, side(1.0, 0.0, 1.0), &fruit, &m),
                    ("thistle", 1) => thistle_head(a, side(-sign, 34.0, 1.25), &fruit, &m),
                    _ => {}
                }
            }
            "palm" => {
                for sign in [-1.0, 1.0] {
                    let blade = side(sign, 34.0, 1.35) * pd("M0 0C24 -12 64 -12 100 6C64 4 28 8 0 6Z");
                    a.fill(&blade, &m, LIT);
                    a.ink(&(side(sign, 34.0, 1.35) * sliver((4.0, 2.0), (32.0, -4.0), (62.0, -3.0), (92.0, 4.0), 2.6)), &m);
                }
            }
            "wheat" => {
                for sign in [-1.0, 1.0] {
                    ear(a, side(sign, 24.0, 0.82), &fruit);
                }
                if beat == 0 {
                    let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                    a.fill(&(side(sign, 40.0, 1.2) * pd("M0 0C30 -26 74 -30 116 4C80 -10 40 -6 0 6Z")), &m, LIT);
                }
            }
            _ => {
                let shape = if kind == "olive" { OLIVE_LEAF } else { LAUREL_LEAF };
                for sign in [-1.0, 1.0] {
                    leaf(a, side(sign, 32.0, 1.0), shape, &m, false);
                }
                if beat == 1 {
                    let p = side(if i % 2 == 0 { 1.0 } else { -1.0 }, 60.0, 1.0) * Point::new(30.0, 0.0);
                    a.bead(p.x, p.y, 10.0 * taper, &fruit);
                }
            }
        }
    }
    if kind == "vine" {
        // Bunches hang over the leaves.
        for i in (1..n).step_by(3) {
            let t = i as f64 / last as f64;
            let at = s.frame(0.015 + (fill_to - 0.02) * t) * Affine::scale(k * (1.5 - 0.4 * t));
            grapes(a, at, &fruit);
        }
    }
    // A last leaf closes the branch.
    let end = s.frame(fill_to) * Affine::scale(k * 0.66);
    match kind {
        "wheat" => ear(a, end, &fruit),
        "palm" => a.fill(&(end * pd("M0 -4C40 -14 100 -8 150 0C100 8 40 14 0 4Z")), &m, LIT),
        "oak" => leaf(a, end, OAK_LEAF, &m, true),
        "holly" | "thistle" => leaf(a, end, HOLLY_LEAF, &m, false),
        "vine" => leaf(a, end, VINE_LEAF, &m, true),
        "olive" => leaf(a, end, OLIVE_LEAF, &m, false),
        "roses" => leaf(a, end, ROSE_LEAF, &m, true),
        _ => leaf(a, end, LAUREL_LEAF, &m, false),
    }
}

/// Bow that ties two stems together, centred on the origin, about 200 wide.
pub fn bow(a: &mut Art, m: &Mat) {
    a.twice(|a| {
        a.fill(&pd("M4 6C30 30 40 70 34 116C48 104 58 100 74 104C76 66 56 24 14 -4Z"), m, LIT);
        a.fill(&pd("M0 0C20 -40 70 -58 96 -40C116 -22 108 14 80 22C52 28 22 16 0 0Z"), m, LIT);
        a.fill(&pd("M10 -4C34 -26 66 -34 82 -24C94 -12 88 6 70 10C48 12 26 6 10 -4Z"), m, HOLLOW);
        a.ink(&sliver((8.0, 0.0), (28.0, -12.0), (40.0, -20.0), (54.0, -40.0), 4.0), m);
        a.ink(&sliver((22.0, 20.0), (38.0, 46.0), (46.0, 70.0), (52.0, 96.0), 3.5), m);
    });
    a.fill(&pd("M-17 -16C-8 -21 8 -21 17 -16C21 -6 21 8 17 17C8 22 -8 22 -17 17C-21 8 -21 -6 -17 -16Z"), m, BALL);
}

/// How far the wreath stands off the field, as a fraction of its unit.
pub fn thickness(w: &Wreath) -> f64 {
    0.105 * w.scale.clamp(0.2, 3.0)
}

/// Returns the lowest point, where the bow hangs.
pub fn draw(a: &mut Art, w: &Wreath, g: &Geom, off: f64) -> Point {
    let size = 1.35 * thickness(w) * g.unit;
    let ring = ring_around(g, off + 0.45 * size);
    let n = ring.len();
    // Open at the top: each branch covers most of its half.
    let right: Vec<Point> = (0..=n * 41 / 100).map(|i| ring[(n - i) % n]).collect();
    let left: Vec<Point> = (0..=n * 41 / 100).map(|i| ring[i]).collect();
    let (one, two) = match w.kind.as_str() {
        "laurel_and_oak" => ("oak", "laurel"),
        k => (k, k),
    };
    let base = ring[0];
    for (pts, kind, x) in [(&right, one, 1.0), (&left, two, -1.0)] {
        // Stems cross under the bow.
        let mut pts = pts.clone();
        pts[0] = base + Vec2::new(-x * size * 0.55, size * 0.35);
        pts.remove(1);
        pts.remove(1);
        let s = Spine::through(&pts);
        branch(a, kind, &s, &w.fill, w.second, size, 0.97);
    }
    let ribbon = a.dye(w.second);
    let k = size / 100.0 * 0.95;
    a.with(Affine::translate(base.to_vec2()) * Affine::scale(k), |a| bow(a, &ribbon));
    base + Vec2::new(0.0, 116.0 * k)
}
