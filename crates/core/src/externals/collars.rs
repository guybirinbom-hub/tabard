//! Collars of orders, ribbons and straps laid around the field.

use super::art::*;
use super::curve::*;
use super::figure;
use crate::geom::Geom;
use crate::model::{Collar, Figurine, Fill};
use crate::text;
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};

pub const COLLARS: &[Info] = &[
    Info::new("chain", "Chain", "Collars"),
    Info::new("roses", "Roses and knots", "Collars"),
    Info::new("fleur_de_lis", "Fleurs-de-lis", "Collars"),
    Info::new("firesteels", "Firesteels and flints", "Collars"),
    Info::new("escallops", "Escallops and knots", "Collars"),
    Info::new("pearls", "Pearl chaplet", "Beads"),
    Info::new("rosary", "Rosary", "Beads"),
    Info::new("ribbon", "Ribbon with badge", "Ribbons"),
    Info::new("riband", "Broad riband", "Ribbons"),
    Info::new("garter", "Buckled garter with text", "Ribbons"),
];

#[derive(Default)]
pub struct Wrap {
    pub back: String,
    pub front: String,
    /// Boxes taken up, for placing what comes below and beside.
    pub boxes: Vec<Rect>,
}

/// `clear` is the half width hidden at the top by a helm or crown.
pub fn draw(a: &mut Art, c: &Collar, g: &Geom, rim: f64, clear: f64) -> Wrap {
    let u = g.unit;
    let k = u / 1000.0;
    let mut w = Wrap::default();
    let metal = a.metal(c.metal);
    let enamel = a.dye(c.enamel);
    let before = a.bounds.take();
    if c.kind == "garter" {
        let hang = garter(a, c, g, rim, clear, &metal, &enamel);
        w.back = a.take();
        badge(a, c, hang, u);
    } else {
        // Follows the field from one shoulder round the base to the other, its ends tucked behind.
        let gap = rim + if matches!(c.kind.as_str(), "riband" | "ribbon") { 0.045 } else { 0.052 } * u;
        let ring = ring_around(g, gap);
        let n = ring.len();
        let reach = n * 40 / 100;
        let centre = g.rect.center();
        // The ends glide in behind the field.
        let tuck = |i: usize| {
            let k = reach - i.abs_diff(reach);
            (1.0 - k as f64 / 15.0).max(0.0).powi(2)
        };
        let pts: Vec<Point> = (0..=2 * reach).map(|i| ring[(n + reach - i) % n].lerp(centre, 0.34 * tuck(i))).collect();
        let s = Spine::through(&pts);
        a.raised(|a| match c.kind.as_str() {
            "pearls" => pearls(a, &s, k, &metal, &enamel),
            "rosary" => rosary(a, &s, k, &metal, &enamel),
            "ribbon" => riband(a, &s, 20.0 * k, k, &metal, &enamel, false),
            "riband" => riband(a, &s, 31.0 * k, k, &metal, &enamel, true),
            "roses" | "fleur_de_lis" | "firesteels" | "escallops" => links(a, &s, &c.kind, k, &metal, &enamel),
            _ => chain(a, &s, k, &metal),
        });
        w.back = a.take();
        // Below the bow, where there is one.
        let drop = if matches!(c.kind.as_str(), "ribbon" | "riband") { 74.0 } else { 22.0 };
        badge(a, c, s.point(0.5) + Vec2::new(0.0, drop * k), u);
    }
    w.front = a.take();
    if let Some(b) = a.bounds {
        let mid = Rect::new(b.center().x - 0.16 * u, b.y0, b.center().x + 0.16 * u, b.y1);
        w.boxes = vec![Rect::new(b.x0, b.y0, b.x1, g.rect.y0 + 0.5 * g.rect.height()), Rect::new(b.x0 + 0.2 * b.width(), b.y0, b.x1 - 0.2 * b.width(), g.rect.y1 + rim + 0.08 * u), mid];
        a.grow(before.unwrap_or(b));
    }
    w
}

/// Jewel hanging from the lowest point.
fn badge(a: &mut Art, c: &Collar, at: Point, u: f64) {
    if c.badge.is_empty() {
        return;
    }
    let gold = a.metal(c.metal);
    let k = u / 1000.0;
    a.raised(|a| {
        a.rod(&circle(at.x, at.y + 6.0 * k, 11.0 * k), &gold, 5.0 * k);
        a.bead(at.x, at.y - 10.0 * k, 10.0 * k, &gold);
    });
    // Enamel set in metal: the same art a little larger below.
    let foot = at + Vec2::new(0.0, 160.0 * k);
    for (ink, size, dy) in [(c.metal, 146.0, 0.0), (c.enamel, 118.0, -14.0)] {
        let f = Figurine { charge: c.badge.clone(), fill: Fill::from(ink), second: Some(c.metal), ..Default::default() };
        let fig = figure(a.ctx, &f, foot + Vec2::new(0.0, dy * k), (size * k, size * k), false, u);
        a.out.push_str(&fig.markup);
        a.grow(fig.rect);
    }
}

/// Calls `f` at evenly spaced places along the spine, an odd number so one sits at the base.
fn along(a: &mut Art, s: &Spine, pitch: f64, mut f: impl FnMut(&mut Art, usize, f64)) {
    let half = ((s.len / pitch / 2.0) as usize).clamp(2, 80);
    let n = 2 * half;
    for i in 0..=n {
        // Counted from the base, so both sides match.
        f(a, i.abs_diff(half), i as f64 / n as f64);
    }
}

fn chain(a: &mut Art, s: &Spine, k: f64, m: &Mat) {
    let pitch = 37.0 * k;
    let link = pd("M-27 0C-27 -19 -13 -17 0 -17C13 -17 27 -19 27 0C27 19 13 17 0 17C-13 17 -27 19 -27 0Z");
    for pass in [1, 0] {
        along(a, s, pitch, |a, i, u| {
            if i % 2 != pass {
                return;
            }
            a.with(s.frame(u) * Affine::scale(k), |a| {
                if pass == 1 {
                    a.rod(&pd("M-25 0L25 0"), m, 12.0);
                } else {
                    a.rod(&link, m, 9.0);
                }
            });
        });
    }
}

const KNOT: &str = "M-34 0C-26 -20 -6 -20 0 -4C6 12 26 14 30 0C26 -14 6 -12 0 4C-6 20 -26 20 -34 0Z";
const FLEUR: &str = "M0 -34C9 -24 13 -12 8 0C10 -12 22 -20 30 -10C36 0 26 10 18 6C22 2 18 -2 14 4L11 9L11 14L6 14C8 22 12 26 18 30C10 30 4 34 0 40C-4 34 -10 30 -18 30C-12 26 -8 22 -6 14L-11 14L-11 9L-14 4C-18 -2 -22 2 -18 6C-26 10 -36 0 -30 -10C-22 -20 -10 -12 -8 0C-13 -12 -9 -24 0 -34Z";
const SHELL: &str = "M0 30C-6 26 -10 24 -16 24L-14 16C-30 8 -38 -8 -32 -22C-28 -24 -24 -22 -22 -24C-18 -32 -10 -32 -7 -30C-4 -36 4 -36 7 -30C10 -32 18 -32 22 -24C24 -22 28 -24 32 -22C38 -8 30 8 14 16L16 24C10 24 6 26 0 30Z";

fn links(a: &mut Art, s: &Spine, kind: &str, k: f64, m: &Mat, enamel: &Mat) {
    a.rod(&s.part(0.0, 1.0, -7.0 * k), m, 4.5 * k);
    a.rod(&s.part(0.0, 1.0, 7.0 * k), m, 4.5 * k);
    along(a, s, 74.0 * k, |a, i, u| {
        let main = i % 2 == 1;
        // Emblems stand upright towards the field.
        let at = s.frame(u) * Affine::scale(k * 1.02);
        a.with(at, |a| match (kind, main) {
            ("roses", true) => {
                a.fill(&circle(0.0, 0.0, 33.0), m, LIT);
                for (n, r, mat) in [(5, 0.92, enamel), (5, 0.5, m)] {
                    for j in 0..n {
                        let turn = 72.0 * j as f64 + if r < 0.6 { 36.0 } else { 0.0 };
                        let p = Affine::rotate(turn.to_radians()) * Affine::scale(r) * pd("M0 0C-14 -6 -21 -18 -14 -28C-10 -34 -4 -32 0 -28C4 -32 10 -34 14 -28C21 -18 14 -6 0 0Z");
                        a.fill(&p, mat, LIT);
                    }
                }
                a.bead(0.0, 0.0, 6.5, m);
            }
            ("fleur_de_lis", true) => a.fill(&pd(FLEUR), m, LIT),
            ("fleur_de_lis", false) => {
                a.fill(&pd("M0 -25L21 0L0 25L-21 0Z"), m, LIT);
                a.fill(&pd("M0 -17L14 0L0 17L-14 0Z"), enamel, LIT);
                a.tint(&pd("M0 -15L-12 0L0 0Z"), enamel, 0.6);
            }
            ("escallops", true) => {
                a.fill(&pd(SHELL), m, LIT);
                let mut ribs = BezPath::new();
                for x in [-22.0, -13.0, -4.5, 4.5, 13.0, 22.0] {
                    ribs.extend(sliver((x * 0.3, 18.0), (x * 0.5, 6.0), (x * 0.9, -8.0), (x * 1.12, -22.0), 3.0).iter());
                }
                a.ink(&ribs, m);
            }
            ("firesteels", true) => {
                // Two steels back to back.
                for side in [-1.0, 1.0] {
                    a.rod(&(Affine::scale_non_uniform(side, 1.0) * pd("M4 0C10 -26 34 -28 34 -12C34 -4 24 -4 25 -11M4 0C10 26 34 28 34 12C34 4 24 4 25 11")), m, 7.5);
                }
                a.rod(&pd("M4 -17L4 17M-4 -17L-4 17"), m, 7.0);
            }
            ("firesteels", false) => {
                for j in 0..8 {
                    let p = Affine::rotate((45.0 * j as f64 + 22.0).to_radians()) * pd("M-5 -12C-8 -20 4 -26 -3 -37C9 -30 8 -20 5 -12Z");
                    a.fill(&p, m, LIT);
                }
                a.fill(&ellipse(0.0, 0.0, 17.0, 14.0), enamel, BALL);
            }
            _ => a.rod(&pd(KNOT), m, 7.0),
        });
    });
}

fn pearls(a: &mut Art, s: &Spine, k: f64, m: &Mat, enamel: &Mat) {
    let pearl = a.metal("argent".into());
    a.rod(&s.path(), m, 4.0 * k);
    along(a, s, 31.0 * k, |a, i, u| {
        let p = s.point(u);
        if i % 6 == 0 {
            a.with(s.frame(u) * Affine::scale(k), |a| {
                a.fill(&circle(0.0, 0.0, 23.0), m, LIT);
                a.fill(&circle(0.0, 0.0, 14.5), enamel, BALL);
                a.tint(&pd("M-9 -4C-8 -10 -2 -12 2 -11C-3 -8 -5 -5 -6 0Z"), enamel, 0.8);
            });
        } else {
            a.bead(p.x, p.y, 15.0 * k, &pearl);
        }
    });
}

fn rosary(a: &mut Art, s: &Spine, k: f64, m: &Mat, enamel: &Mat) {
    a.rod(&s.path(), m, 4.0 * k);
    along(a, s, 29.0 * k, |a, i, u| {
        let p = s.point(u);
        if i % 8 == 0 {
            a.bead(p.x, p.y, 20.0 * k, m);
        } else if !matches!(i % 8, 1 | 7) {
            a.bead(p.x, p.y, 12.5 * k, enamel);
        }
    });
}

fn riband(a: &mut Art, s: &Spine, half: f64, k: f64, m: &Mat, silk: &Mat, wide: bool) {
    let band = s.band(0.0, 1.0, -half, half);
    a.fill(&band, silk, LIT);
    a.inside(&band, |a| {
        if wide {
            for v in [-0.74, 0.74] {
                a.face(&s.band(0.0, 1.0, half * (v - 0.12), half * (v + 0.12)), m, FLAT);
            }
        }
        a.tint(&s.band(0.0, 1.0, half * 0.25, half * 1.1), silk, -0.22);
        // Watered silk.
        let mut moire = BezPath::new();
        let n = ((s.len / (26.0 * k)) as usize).min(160);
        for i in 0..n {
            let u = i as f64 / n as f64;
            let v = half * 0.5 * (i as f64 * 1.7).sin();
            let q = |du: f64, dv: f64| { let p = s.map(u + du * k * 40.0 / s.len, v + dv * half); (p.x, p.y) };
            moire.extend(sliver(q(0.0, -0.3), q(0.4, 0.0), q(0.6, 0.0), q(1.0, 0.3), 3.0 * k).iter());
        }
        a.tint(&moire, silk, 0.35);
    });
    // Crossing at the base.
    let p = s.point(0.5);
    a.with(Affine::translate(p.to_vec2()) * Affine::scale(k * if wide { 0.92 } else { 0.72 }), |a| super::wreaths::bow(a, silk));
}

/// Strap round the whole field, buckled at the base. Returns where a badge can hang.
fn garter(a: &mut Art, c: &Collar, g: &Geom, rim: f64, clear: f64, gold: &Mat, strap: &Mat) -> Point {
    let k = g.unit / 1000.0;
    let half = 47.0 * k;
    let ring = ring_around(g, rim + half + 12.0 * k);
    let mut pts = ring.clone();
    pts.push(ring[0]);
    let s = Spine::through(&pts);
    a.raised(|a| {
        a.fill(&s.band(0.0, 1.0, -half, half), strap, LIT);
        for v in [-0.84, 0.84] {
            a.rod(&s.part(0.0, 1.0, half * v), gold, 7.0 * k);
        }
        let ink = a.print(c.metal);
        lettering(a, &s, &c.text, half, clear, &ink);
        // The free end passes through the buckle and hangs in a loop below.
        let base = s.point(0.0);
        a.with(Affine::translate(base.to_vec2()) * Affine::scale(k), |a| {
            let tail = Spine::from_path(&pd("M-60 -6C-40 60 -10 90 -8 150"));
            a.fill(&join(tail.part(0.0, 1.0, -36.0), smooth(&[tail.map(1.0, 36.0), tail.map(1.16, 4.0), tail.map(1.0, -36.0)], false).reverse_subpaths()), strap, LIT);
            a.rod(&tail.part(0.1, 0.98, -27.0), gold, 5.0);
            a.rod(&tail.part(0.1, 0.98, 27.0), gold, 5.0);
            for u in [0.55, 0.78, 1.0] {
                let p = tail.point(u);
                a.bead(p.x, p.y, 6.0, gold);
            }
            a.rod(&pd("M-48 -58C-60 -30 -60 30 -48 58L36 58C46 30 46 -30 36 -58Z"), gold, 13.0);
            a.rod(&pd("M-54 0L44 0"), gold, 9.0);
        });
    });
    s.point(0.0) + Vec2::new(-8.0 * k, 196.0 * k)
}


/// Text along a strap, read clockwise over the top. With something standing on the top the words
/// are shared out between the two sides.
fn lettering(a: &mut Art, s: &Spine, words: &str, half: f64, clear: f64, m: &Mat) {
    let line: String = words.chars().map(|c| if c.is_control() { ' ' } else { c }).take(160).collect();
    let line = line.trim();
    let middle = line.char_indices().filter(|(_, c)| c.is_whitespace()).map(|(i, _)| i).min_by_key(|i| i.abs_diff(line.len() / 2));
    let gap = (clear / s.len).min(0.2);
    // Each run of text with the stretch of the strap it may take.
    let runs: Vec<(&str, f64, f64)> = match middle {
        Some(i) if clear > 0.0 => vec![(line[..i].trim(), 0.09, 0.5 - gap), (line[i..].trim(), 0.5 + gap, 0.91)],
        _ if clear > 0.0 => vec![(line, 0.09, 0.5 - gap)],
        _ => vec![(line, 0.12, 0.88)],
    };
    let set: Vec<_> = runs.iter().map(|&(t, u0, u1)| (text::outline(a.ctx.doc, t, "cinzel", 1.0, 0.10), u0, u1)).collect();
    let em = set.iter().filter(|r| r.0 .1 > 0.0).map(|((_, w), u0, u1)| s.len * (u1 - u0) / w).fold(half * 1.62, f64::min);
    let caps = text::outline(a.ctx.doc, "H", "cinzel", 1.0, 0.0).0.bounding_box().height();
    for ((shape, width), u0, u1) in set {
        if width <= 0.0 || !em.is_finite() {
            continue;
        }
        let t = Affine::scale(em) * Affine::translate((-width / 2.0, caps / 2.0)) * shape;
        let mid = (u0 + u1) / 2.0;
        let bent = warp(&t, 0.4 * em, |p| s.map(mid + p.x / s.len, p.y));
        a.face(&bent, m, FLAT);
    }
}
