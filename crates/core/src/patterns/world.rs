//! Ornament from around the world, geometry and surfaces.

use super::fur::staggered;
use super::tile::{at, closed_curve, deeper, dot, fill, inked, lighter, rect, stroke, Tile, Tones};
use super::{entry, Entry};
use crate::color::Rgb;
use crate::color::Tincture::*;
use crate::geom::{polygon, star};
use crate::svg::d;
use crate::util::Rng;
use kurbo::{Point, Vec2};
use std::f64::consts::TAU;

const ORNAMENT: &str = "World ornament";
const GEOMETRY: &str = "Geometric";
const SURFACE: &str = "Surfaces";

pub(super) const ENTRIES: &[Entry] = &[
    entry("seigaiha", "Waves (seigaiha)", ORNAMENT, (Azure, Argent), seigaiha),
    entry("asanoha", "Hemp leaf (asanoha)", ORNAMENT, (Purpure, Argent), asanoha),
    entry("shippo", "Linked circles (shippo)", ORNAMENT, (Gules, Argent), shippo),
    entry("moorish_star", "Moorish star and cross", ORNAMENT, (Teal, Argent), moorish),
    entry("zellige", "Moorish girih", ORNAMENT, (Azure, Or), girih),
    entry("greek_key", "Greek key", ORNAMENT, (Tenne, Sable), greek_key),
    entry("celtic_rings", "Celtic interlace", ORNAMENT, (Vert, Or), celtic),
    entry("celtic_knot", "Celtic plait", ORNAMENT, (Navy, Or), plait),
    entry("triangles", "Triangles", GEOMETRY, (Argent, Azure), triangles),
    entry("hexagons", "Hexagons", GEOMETRY, (Argent, Azure), hexagons),
    entry("cubes", "Tumbling blocks", GEOMETRY, (Argent, Azure), cubes),
    entry("halftone", "Halftone", GEOMETRY, (Argent, Gules), halftone),
    entry("polka", "Small dots", GEOMETRY, (Argent, Azure), |t| staggered(&dot(0.0, 0.0, 7.0, t.b), 50.0, 50.0, 0.06)),
    entry("fans", "Fans", GEOMETRY, (Or, Teal), fans),
    entry("brick", "Brickwork", SURFACE, (Tenne, Buff), brick),
    entry("wood", "Wood grain", SURFACE, (Buff, Brunatre), wood),
    entry("camouflage", "Camouflage", SURFACE, (Buff, Vert), camouflage),
    entry("damascus", "Watered steel", SURFACE, (Cendree, Sable), damascus),
];

/// Overlapping fans hanging from their rows, lower rows in front.
fn fan_rows(art: &str, size: f64) -> Tile {
    let mut tile = Tile::new(100.0, 50.0, size);
    for (x, y) in tile.wrapped(80.0, &[(0.0, 0.0), (50.0, 25.0)]) {
        tile.add(&at(art, x, y, 0.0, 1.0));
    }
    tile
}

fn seigaiha(t: &Tones) -> Tile {
    let rings: String = [(50.0, t.b), (46.0, t.a), (37.0, t.b), (31.5, t.a), (22.5, t.b), (17.0, t.a), (8.5, t.b)]
        .iter()
        .map(|&(r, c)| dot(0.0, 0.0, r, c))
        .collect();
    fan_rows(&rings, 0.17)
}

fn fans(t: &Tones) -> Tile {
    let ribs: String = (0..9)
        .map(|i| {
            let a = (-90.0 + (i as f64 - 4.0) * 20.0_f64).to_radians();
            format!("M{:.2} {:.2}L{:.2} {:.2}", 12.0 * a.cos(), 12.0 * a.sin(), 42.0 * a.cos(), 42.0 * a.sin())
        })
        .collect();
    let art = dot(0.0, 0.0, 50.0, t.b) + &dot(0.0, 0.0, 47.5, t.a) + &dot(0.0, 0.0, 44.0, t.b) + &stroke(&ribs, t.a, 2.0) + &dot(0.0, 0.0, 12.0, t.a) + &dot(0.0, 0.0, 8.5, t.b);
    fan_rows(&art, 0.15)
}

fn at_angle(c: Point, deg: f64, r: f64) -> Point {
    c + Vec2::from_angle(deg.to_radians()) * r
}

fn asanoha(t: &Tones) -> Tile {
    let (w, h) = (100.0, 173.205);
    let mut tile = Tile::new(w, h, 0.17);
    let mut lines = String::new();
    // Six triangles around a lattice point, each with spokes from its middle.
    for i in 0..6 {
        let a = i as f64 * 60.0;
        let (p, q) = (at_angle(Point::ORIGIN, a, w), at_angle(Point::ORIGIN, a + 60.0, w));
        let m = at_angle(Point::ORIGIN, a + 30.0, w / 3f64.sqrt());
        for (from, to) in [(Point::ORIGIN, p), (Point::ORIGIN, m), (p, m), (q, m)] {
            lines.push_str(&format!("M{:.2} {:.2}L{:.2} {:.2}", from.x, from.y, to.x, to.y));
        }
    }
    tile.stamp(&stroke(&lines, t.b, 2.6), 104.0, &[(0.0, 0.0), (w / 2.0, h / 2.0)]);
    tile
}

fn shippo(t: &Tones) -> Tile {
    // Lenses where the circles overlap.
    let lens = "M0 0C13.8 -13.8 36.2 -13.8 50 0C36.2 13.8 13.8 13.8 0 0Z";
    let lenses: String = (0..4).map(|i| at(&(fill(lens, t.b) + &fill("M9 0C18 -6 32 -6 41 0C32 6 18 6 9 0Z", lighter(t.b, 0.12))), 0.0, 0.0, 45.0 + 90.0 * i as f64, 1.0)).collect();
    let gem = fill("M0 -9L9 0L0 9L-9 0Z", t.mix(0.6));
    let mut tile = Tile::new(70.711, 70.711, 0.13);
    tile.stamp(&lenses, 52.0, &[(0.0, 0.0), (35.355, 35.355)]);
    tile.stamp(&gem, 10.0, &[(35.355, 0.0), (0.0, 35.355)]);
    tile
}

fn eight(r: f64) -> String {
    d(&star(Point::ORIGIN, r, 8, 0.765_4))
}

/// Eight-pointed stars; the crosses between them are the ground.
fn moorish(t: &Tones) -> Tile {
    let petal = "M0 -6C-6 -12 -6 -19 0 -27C6 -19 6 -12 0 -6Z";
    let flower = |c: Rgb, k: f64, n: u32| -> String { (0..n).map(|i| at(&fill(petal, c), 0.0, 0.0, 360.0 / n as f64 * i as f64, k)).collect() };
    let art = fill(&eight(50.0), deeper(t.a, 0.35))
        + &fill(&eight(47.5), t.b)
        + &fill(&eight(40.0), t.mix(0.35))
        + &fill(&eight(38.0), t.b)
        + &flower(t.a, 1.08, 8)
        + &dot(0.0, 0.0, 4.6, t.a);
    let arm = "M0 -5C-8 -14 -7 -26 0 -40C7 -26 8 -14 0 -5Z";
    let cross: String = (0..4).map(|i| at(&fill(arm, t.mix(0.5)), 0.0, 0.0, 90.0 * i as f64, 0.86)).collect();
    let mut tile = Tile::new(100.0, 100.0, 0.2);
    tile.stamp(&art, 51.0, &[(0.0, 0.0)]);
    tile.stamp(&(cross + &dot(0.0, 0.0, 3.4, t.b)), 40.0, &[(50.0, 50.0)]);
    tile
}

/// Straps forming stars, octagons and kites.
fn girih(t: &Tones) -> Tile {
    let ring = d(&star(Point::ORIGIN, 34.0, 8, 0.765_4));
    let links = "M0 -34V-50M34 0H50M0 34V50M-34 0H-50M24.04 -24.04L36 -36M24.04 24.04L36 36M-24.04 24.04L-36 36M-24.04 -24.04L-36 -36";
    let square = "M50 36L64 50L50 64L36 50Z";
    let mut tile = Tile::new(100.0, 100.0, 0.19);
    tile.stamp(&(fill(&ring, t.mix(0.22)) + &fill(&eight(15.0), t.b)), 60.0, &[(0.0, 0.0)]);
    let straps = |c: Rgb, w: f64| stroke(&ring, c, w) + &stroke(links, c, w) + &stroke(square, c, w);
    for (c, w) in [(deeper(t.b, 0.6), 7.4), (t.b, 5.6), (lighter(t.b, 0.3), 1.3)] {
        tile.stamp(&straps(c, w), 90.0, &[(0.0, 0.0)]);
    }
    tile
}

fn greek_key(t: &Tones) -> Tile {
    let mut tile = Tile::new(45.0, 70.0, 0.11);
    let key = "M-10 47.5H55M2.5 47.5V12.5H37.5V37.5H17.5V25H27.5";
    let line = |d: &str, w: f64| format!("<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{w}\"/>", t.b);
    tile.stamp(&line(key, 5.0), 72.0, &[(0.0, 0.0)]);
    tile.add(&line("M-10 0H55M-10 60H55M-10 70H55", 2.2));
    tile
}

/// A strand drawn as cord: dark edge, body, light along the middle.
fn cord(path: &str, t: &Tones, w: f64) -> String {
    let butt = |c: Rgb, w: f64| format!("<path d=\"{path}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{w}\"/>");
    butt(deeper(t.b, 0.65), w + 4.0) + &butt(t.b, w) + &butt(deeper(t.b, 0.3), w * 0.32) + &butt(t.b, w * 0.18)
}

fn arc(c: Point, r: f64, from: f64, to: f64) -> String {
    let (p, q) = (at_angle(c, from, r), at_angle(c, to, r));
    format!("M{:.3} {:.3}A{r} {r} 0 0 1 {:.3} {:.3}", p.x, p.y, q.x, q.y)
}

/// Rings woven over and under their four neighbours.
fn celtic(t: &Tones) -> Tile {
    let r = 58.0;
    let near = (50.0_f64 / r).acos().to_degrees();
    let w = 9.0;
    let ring = cord(&format!("M{r} 0A{r} {r} 0 1 1 -{r} 0A{r} {r} 0 1 1 {r} 0Z"), t, w);
    let over: String = (0..4).map(|i| cord(&arc(Point::ORIGIN, r, near - 9.0 + 90.0 * i as f64, near + 9.0 + 90.0 * i as f64), t, w)).collect();
    let boss = fill("M0 -13C3 -5 5 -3 13 0C5 3 3 5 0 13C-3 5 -5 3 -13 0C-5 -3 -3 -5 0 -13Z", t.b);
    let mut tile = Tile::new(100.0, 100.0, 0.19);
    tile.stamp(&ring, 66.0, &[(0.0, 0.0)]);
    tile.stamp(&over, 66.0, &[(0.0, 0.0)]);
    tile.stamp(&boss, 14.0, &[(0.0, 0.0)]);
    tile
}

/// Wavy strands crossing over and under.
fn plait(t: &Tones) -> Tile {
    let w = 13.0;
    // Two mirrored waves, crossing at (0, 0) and (50, 50).
    let down = "M-100 -100C-72 -100 -78 -50 -50 -50C-22 -50 -28 0 0 0C28 0 22 50 50 50C78 50 72 100 100 100C128 100 122 150 150 150C178 150 172 200 200 200";
    let up = "M-100 200C-72 200 -78 150 -50 150C-22 150 -28 100 0 100C28 100 22 50 50 50C78 50 72 0 100 0C128 0 122 -50 150 -50C178 -50 172 -100 200 -100";
    let mut tile = Tile::new(100.0, 100.0, 0.18);
    let set = |p: &str| -> String { [-100.0, 0.0, 100.0].iter().map(|x| at(&cord(p, t, w), *x, 0.0, 0.0, 1.0)).collect() };
    tile.add(&(set(down) + &set(up)));
    tile.stamp(&cord("M-13 -5C-8 -1.5 -4 0 0 0C4 0 8 1.5 13 5", t, w), 24.0, &[(0.0, 0.0)]);
    tile
}

fn triangles(t: &Tones) -> Tile {
    let mut tile = Tile::new(100.0, 173.2, 0.17);
    let up = |c: Rgb| fill("M0 -57.735L50 28.868H-50Z", c);
    let art = up(t.b) + &fill("M0 -44L38.5 22.4H0Z", lighter(t.b, 0.09)) + &fill("M0 -44L-38.5 22.4H0Z", deeper(t.b, 0.09));
    tile.stamp(&art, 60.0, &[(0.0, 57.735), (50.0, 144.335)]);
    tile
}

fn hex(r: f64) -> String {
    let v: Vec<Point> = (0..6).map(|i| at_angle(Point::ORIGIN, 30.0 + 60.0 * i as f64, r)).collect();
    d(&polygon(&v))
}

fn hexagons(t: &Tones) -> Tile {
    let art = fill(&hex(55.0), t.b) + &fill(&hex(42.0), t.a) + &fill(&hex(38.0), t.b) + &fill(&hex(14.0), t.a);
    staggered(&art, 100.0, 173.205, 0.15)
}

fn cubes(t: &Tones) -> Tile {
    let face = |c: Rgb, turn: f64| {
        let v = [Point::ORIGIN, at_angle(Point::ORIGIN, turn, 57.735), at_angle(Point::ORIGIN, turn + 60.0, 57.735), at_angle(Point::ORIGIN, turn + 120.0, 57.735)];
        inked(&d(&polygon(&[v[0], v[1], v[2], v[3]])), c, c, 0.5)
    };
    // Top light, left middle, right dark.
    let art = face(t.a, -150.0) + &face(t.mix(0.52), 90.0) + &face(t.b, -30.0);
    staggered(&art, 100.0, 173.205, 0.14)
}

/// Dots that swell and shrink in slow bands.
fn halftone(t: &Tones) -> Tile {
    let rows = 16;
    let mut tile = Tile::new(20.0, rows as f64 * 10.0, 0.042);
    for i in 0..rows {
        let phase = TAU * i as f64 / rows as f64;
        let r = 4.3 - 3.0 * phase.cos();
        tile.stamp(&dot(0.0, 0.0, r, t.b), 9.0, &[(if i % 2 == 0 { 0.0 } else { 10.0 }, i as f64 * 10.0)]);
    }
    tile
}

fn brick(t: &Tones) -> Tile {
    let mut rng = Rng::new(5);
    let (bw, bh) = (48.0, 18.0);
    let mut tile = Tile::new(bw * 4.0, bh * 6.0, 0.42);
    tile.add(&rect(-bw * 4.0, -bh * 6.0, bw * 12.0, bh * 18.0, t.b));
    for row in 0..6 {
        for col in 0..4 {
            let k = rng.range(-0.2, 0.16);
            let c = if k > 0.0 { lighter(t.a, k) } else { deeper(t.a, -k) };
            let brick = "M2 1.8C15 1.2 32 1.9 46.5 1.4C46.9 6 46.2 12 46.7 16.3C32 16.9 16 16 1.6 16.5C1.9 11 1.3 6 2 1.8Z";
            let art = inked(brick, c, deeper(c, 0.3), 0.7) + &stroke("M3.5 14V3.3H45", lighter(c, 0.2), 0.8);
            let x = col as f64 * bw + if row % 2 == 0 { 0.0 } else { bw / 2.0 };
            tile.stamp(&at(&art, -bw / 2.0, -bh / 2.0, 0.0, 1.0), 26.0, &[(x, (row as f64 + 0.5) * bh)]);
        }
    }
    tile
}

/// Periodic sum of sines, for wavering lines that meet at the tile's edges.
fn waver(rng: &mut Rng, size: f64) -> impl Fn(f64) -> f64 {
    let parts: Vec<(f64, f64, f64)> = (1..5).map(|k| (k as f64, rng.range(0.0, TAU), rng.range(0.4, 1.0) / k as f64)).collect();
    move |x| parts.iter().map(|&(k, phase, a)| a * (TAU * k * x / size + phase).sin()).sum()
}

/// Straight planks of long grain with an occasional knot.
fn wood(t: &Tones) -> Tile {
    let mut rng = Rng::new(3);
    let (w, h, planks) = (300.0, 240.0, 3);
    let ph = h / planks as f64;
    let mut tile = Tile::new(w, h, 0.62);
    for plank in 0..planks {
        let top = plank as f64 * ph;
        let base = t.mix(rng.range(0.02, 0.2));
        tile.add(&rect(-w, top, w * 3.0, ph + 0.5, base));
        let wave = waver(&mut rng, w);
        let (kx, ky) = (rng.range(0.25, 0.75) * w, top + ph * rng.range(0.4, 0.6));
        let lines = 13;
        for i in 0..lines {
            let y0 = top + ph * (i as f64 + 0.5) / lines as f64;
            let mut points = String::new();
            for s in -1..=25 {
                let x = s as f64 * w / 24.0;
                let dx = (x - kx) / 26.0;
                // Grain parts around the knot.
                let push = 9.0 * (y0 - ky).signum() * (-dx * dx).exp() * (-((y0 - ky) / 14.0).powi(2)).exp();
                let y = (y0 + wave(x) * 1.9 + push).clamp(top + 1.0, top + ph - 1.0);
                points.push_str(&format!("{}{x:.1} {y:.2}", if s < 0 { "M" } else { "L" }));
            }
            let c = t.mix(rng.range(0.3, 0.62));
            tile.add(&stroke(&points, c, rng.range(0.5, 1.7)));
        }
        let knot: String = [(10.0, 5.4, 0.55), (7.2, 3.8, 0.35), (4.6, 2.4, 0.75)]
            .iter()
            .map(|&(rx, ry, k)| format!("<ellipse cx=\"{kx:.1}\" cy=\"{ky:.1}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"{}\"/>", t.mix(k)))
            .collect();
        tile.add(&knot);
        tile.add(&rect(-w, top - 0.9, w * 3.0, 1.8, deeper(t.b, 0.35)));
        tile.add(&rect(-w, top + 0.9, w * 3.0, 1.1, lighter(base, 0.3)));
        let joint = rng.range(0.1, 0.9) * w;
        tile.add(&rect(joint, top, 1.5, ph, deeper(t.b, 0.35)));
    }
    tile.add(&rect(-w, h - 0.9, w * 3.0, 1.8, deeper(t.b, 0.35)));
    tile
}

/// Soft-edged blotches in four related tones.
fn camouflage(t: &Tones) -> Tile {
    let mut rng = Rng::new(21);
    let (w, h) = (300.0, 300.0);
    let mut tile = Tile::new(w, h, 0.6);
    let tones = [t.mix(0.5), t.b, deeper(t.b, 0.6)];
    for (layer, (count, size)) in [(9, 46.0), (9, 38.0), (10, 24.0)].into_iter().enumerate() {
        for i in 0..count {
            let n = 11;
            let turn = rng.range(-0.5, 0.5);
            let v: Vec<Point> = (0..n)
                .map(|k| {
                    let a = TAU * k as f64 / n as f64;
                    let r = size * rng.range(0.5, 1.15);
                    let p = Vec2::new(a.cos() * r * 1.65, a.sin() * r * 0.72);
                    Point::new(p.x * turn.cos() - p.y * turn.sin(), p.x * turn.sin() + p.y * turn.cos())
                })
                .collect();
            // One blotch in each cell of a loose grid.
            let (col, row) = (i % 3, i / 3);
            let x = (col as f64 + rng.range(0.1, 0.9)) * w / 3.0 + layer as f64 * 40.0;
            let y = (row as f64 + rng.range(0.1, 0.9)) * h / 3.0 + layer as f64 * 25.0;
            tile.stamp(&fill(&d(&closed_curve(&v)), tones[layer]), 95.0, &[(x.rem_euclid(w), y.rem_euclid(h))]);
        }
    }
    tile
}

/// Pattern-welded steel: flowing contour lines.
fn damascus(t: &Tones) -> Tile {
    let mut rng = Rng::new(17);
    let (w, h, n) = (240.0, 240.0, 40);
    let mut tile = Tile::new(w, h, 0.5);
    let (one, two) = (waver(&mut rng, w), waver(&mut rng, w));
    for i in 0..n {
        let y0 = h * i as f64 / n as f64;
        let bend = (TAU * y0 / h).sin();
        let mut points = String::new();
        for s in -1..=49 {
            let x = s as f64 * w / 48.0;
            let y = y0 + one(x) * 9.0 + two(x) * 8.0 * bend + 3.0 * (TAU * (3.0 * x / w + 2.0 * y0 / h)).sin();
            points.push_str(&format!("{}{x:.1} {y:.2}", if s < 0 { "M" } else { "L" }));
        }
        let (c, width) = (t.mix(rng.range(0.12, 0.6)), rng.range(0.6, 3.0));
        for off in [-h, 0.0, h] {
            tile.add(&at(&stroke(&points, c, width), 0.0, off, 0.0, 1.0));
        }
    }
    tile
}
