//! Diapering and damask: ornament that lets a large field breathe.

use super::fur::staggered;
use super::tile::{at, deeper, dot, fill, stroke, swash, sym, sym_swash, Tile, Tones};
use super::{entry, Entry};
use crate::color::Tincture::{self, *};
use crate::svg::d;

const GROUP: &str = "Diaper and damask";
const RED: (Tincture, Tincture) = (Gules, Sanguine);
const BLUE: (Tincture, Tincture) = (Azure, Navy);

pub(super) const ENTRIES: &[Entry] = &[
    entry("diaper", "Diaper, ogee", GROUP, RED, ogee),
    entry("damask", "Damask, pomegranate", GROUP, RED, pomegranate),
    entry("damask_palmette", "Damask, palmette", GROUP, BLUE, palmette),
    entry("diaper_scroll", "Diaper, scrolling vine", GROUP, BLUE, scrolls),
    entry("diaper_vine", "Diaper, trailing holly", GROUP, (Argent, Vert), holly),
    entry("diaper_rosette", "Diaper, roses in lozenges", GROUP, (Sanguine, Gules), rosettes),
    entry("diaper_fleur", "Diaper, lilies in lozenges", GROUP, BLUE, lilies),
    entry("diaper_tracery", "Diaper, Gothic tracery", GROUP, (Or, Copper), tracery),
    entry("diaper_star", "Diaper, stars and crosses", GROUP, (Navy, Azure), stars),
];

/// The house pattern of the default style: ogee lattice with paired scrolls and a bud.
fn ogee(t: &Tones) -> Tile {
    let art = stroke(&sym("M0 -62C30 -44 44 -22 44 0C44 22 30 44 0 62"), t.b, 3.0)
        + &fill(&sym_swash("M0 44C6 18 27 17 28 -3C28.5 -16 12 -18 11 -5C11 0 15 2 18 0", 5.4), t.b)
        + &fill(&sym("M0 -46C9 -34 11 -25 0 -12M3 40C7 33 12 31 18 33C14 38 9 41 3 40Z"), t.b)
        + &stroke("M0 46V-2", t.b, 2.4);
    staggered(&art, 88.0, 124.0, 0.11)
}

const POMEGRANATE: &str = "M0 -66C5 -58 6 -52 3 -46C9 -51 14 -52 20 -50C15 -46 13 -42 12 -37C24 -28 28 -12 21 2C16 12 7 16 0 24";
const POMEGRANATE_CORE: &str = "M0 -36C11 -30 17 -16 13 -5C10 4 4 9 0 14";
const ACANTHUS: &str = "M7 28C18 22 29 14 32 0C34 -12 31 -22 38 -33C43 -41 53 -44 62 -40C56 -37 53 -33 54 -27C59 -31 65 -31 70 -27C63 -25 60 -21 59 -14C64 -16 69 -14 72 -9C63 -9 58 -4 53 4C44 18 28 30 9 34Z\
M7 42C20 38 34 40 43 48C51 55 60 56 66 50C70 58 66 68 57 70C61 74 61 80 57 85C53 77 46 74 39 72C41 78 39 84 34 88C31 76 22 66 12 58C8 54 6 48 7 42Z";

/// Large 15th century velvet design.
fn pomegranate(t: &Tones) -> Tile {
    let seeds: String = [(0.0, -22.0), (-6.0, -13.0), (6.0, -13.0), (0.0, -4.0)].iter().map(|&(x, y)| dot(x, y, 2.7, t.b)).collect();
    let art = fill(&sym(POMEGRANATE), t.b)
        + &fill(&sym(POMEGRANATE_CORE), t.a)
        + &seeds
        + &fill(&sym(ACANTHUS), t.b)
        + &fill(&sym_swash("M12 31C26 26 38 15 42 0C44 -10 46 -20 52 -26M13 47C28 48 40 58 52 62", 3.4), t.a)
        + &stroke("M0 24V100", t.b, 4.2)
        + &fill(&sym_swash("M0 104C10 92 16 84 14 76M20 -48C28 -64 46 -74 58 -64C66 -56 59 -46 52 -51C48 -54 51 -58 54 -57", 6.4), t.b)
        + &fill(&sym("M32 -66C33 -78 41 -85 53 -85C51 -75 44 -68 32 -66Z"), t.b);
    staggered(&art, 150.0, 188.0, 0.25)
}

/// Palmettes framed by swelling ribbons.
fn palmette(t: &Tones) -> Tile {
    let frame = sym_swash("M0 -104C6 -84 30 -76 48 -58C70 -36 74 -14 74 0C74 16 60 26 44 24C30 22 26 8 36 2C42 -1 48 3 47 9", 9.0)
        + &sym_swash("M0 104C8 78 34 66 52 46C64 32 70 18 74 0", 7.0);
    let petals = "M0 -62C8 -50 9 -34 0 -18M6 -20C8 -36 16 -48 28 -52C30 -38 22 -24 6 -20ZM9 -13C18 -26 30 -31 42 -28C38 -15 24 -8 9 -13ZM9 -6C20 -11 31 -10 37 -3C28 5 17 4 9 -6Z";
    let art = fill(&frame, t.b)
        + &fill(&sym(petals), t.b)
        + &fill(&sym_swash("M0 60C2 40 12 32 20 38C26 44 20 52 14 48M0 60C0 30 4 14 10 0", 5.0), t.b)
        + &fill(&sym("M0 72C10 78 12 86 0 98"), t.b)
        + &dot(0.0, -9.0, 4.6, t.b);
    staggered(&art, 148.0, 208.0, 0.2)
}

/// Lyres of spiral scrolls sprouting leaves, as punched into gilded grounds.
fn scrolls(t: &Tones) -> Tile {
    let vine = "M0 80C32 72 53 50 53 22C53 -5 30 -18 13 -7C0 2 5 24 21 24C31 24 34 13 27 7C23 4 18 7 19 12";
    let leaves = "M33 -13C34 -28 44 -38 59 -38C58 -25 49 -15 33 -13ZM52 36C60 30 69 31 76 38C68 44 59 44 52 36Z\
        M5 -13C16 -18 22 -28 21 -41C10 -37 3 -27 5 -13ZM0 -16C8 -28 9 -42 0 -58M0 70C5 60 5 48 0 38";
    staggered(&(fill(&sym_swash(vine, 7.0), t.b) + &fill(&sym(leaves), t.b)), 124.0, 164.0, 0.17)
}

/// Undulating stems with holly leaves on alternate sides.
fn holly(t: &Tones) -> Tile {
    let leaf = "M0 0C-3 -8 -10 -10 -17 -7C-15 -13 -18 -18 -24 -21C-16 -23 -14 -28 -15 -34C-9 -31 -4 -34 0 -44C4 -34 9 -31 15 -34C14 -28 16 -23 24 -21C18 -18 15 -13 17 -7C10 -10 3 -8 0 0Z";
    let veins = "M0 -4V-34M0 -12L-12 -18M0 -12L12 -18";
    let one = fill(leaf, t.b) + &stroke(veins, t.a, 1.3);
    let mut tile = Tile::new(170.0, 120.0, 0.29);
    let stem = stroke("M0 -60C0 -45 -22 -45 -22 -30C-22 -10 22 10 22 30C22 45 0 45 0 60C0 75 -22 75 -22 90", t.b, 3.2);
    let tendril = d(&swash("M-22 -28C-20 -46 -4 -56 8 -48C16 -42 11 -31 3 -34C-2 -36 -1 -42 3 -42M22 32C20 14 4 4 -8 12C-16 18 -11 29 -3 26C2 24 1 18 -3 18", 4.0));
    let branch = stem + &at(&one, -21.0, -30.0, -78.0, 0.86) + &at(&one, 21.0, 30.0, 102.0, 0.86) + &fill(&tendril, t.b);
    tile.stamp(&branch, 110.0, &[(0.0, 60.0), (85.0, 0.0)]);
    tile
}

/// Double-ruled lozenges with a small boss at every crossing.
fn lozenges(t: &Tones, w: f64, h: f64, motif: &str, size: f64) -> Tile {
    let mut tile = Tile::new(w, h, size);
    let lines = |x: f64| {
        format!("M{} {}L{} {}M{} {}L{} {}", -w + x, -h, w * 2.0 + x, h * 2.0, w * 2.0 + x, -h, -w + x, h * 2.0)
    };
    for off in [-w, 0.0, w] {
        tile.add(&stroke(&lines(off), t.b, 5.4));
    }
    for off in [-w, 0.0, w] {
        tile.add(&stroke(&lines(off), t.a, 2.0));
    }
    let boss = dot(0.0, 0.0, 7.0, t.b) + &dot(0.0, 0.0, 2.4, t.a);
    tile.stamp(&boss, 10.0, &[(0.0, 0.0), (w / 2.0, h / 2.0)]);
    tile.stamp(motif, h / 2.0, &[(w / 2.0, 0.0), (0.0, h / 2.0)]);
    tile
}

fn rosettes(t: &Tones) -> Tile {
    let petal = "M0 -5C-8 -11 -16 -15 -15 -23C-14 -30 -5 -31 0 -26C5 -31 14 -30 15 -23C16 -15 8 -11 0 -5Z";
    let leaf = "M0 -18C-5 -26 -4 -33 0 -40C4 -33 5 -26 0 -18Z";
    let ring = |art: &str, n: u32, turn: f64, k: f64| -> String {
        (0..n).map(|i| at(art, 0.0, 0.0, turn + 360.0 / n as f64 * i as f64, k)).collect()
    };
    let art = ring(&fill(leaf, t.b), 5, 36.0, 1.0)
        + &ring(&fill(petal, t.b), 5, 0.0, 1.0)
        + &ring(&fill(petal, t.a), 5, 36.0, 0.56)
        + &ring(&fill(petal, t.b), 5, 36.0, 0.44)
        + &dot(0.0, 0.0, 4.4, t.a);
    lozenges(t, 118.0, 150.0, &art, 0.17)
}

fn lilies(t: &Tones) -> Tile {
    let lily = "M0 -48C10 -36 16 -26 14 -14C12 -4 6 3 5 13H0M8 13C8 2 12 -13 22 -20C33 -27 46 -19 45 -6C44 5 35 11 25 10C30 5 32 -3 27 -6C20 -8 14 4 13 13ZM0 15.5H15V21H0M0 23.5H6C10 28 17 33 26 35C19 38 11 36 6 31C6 39 3 45 0 49";
    lozenges(t, 118.0, 150.0, &at(&fill(&sym(lily), t.b), 0.0, 0.0, 0.0, 0.76), 0.165)
}

/// Overlapping quatrefoils of fine double lines around leafy crosses.
fn tracery(t: &Tones) -> Tile {
    let foil = "M0 -48C14 -48 24 -38 24 -24C38 -24 48 -14 48 0C48 14 38 24 24 24C24 38 14 48 0 48C-14 48 -24 38 -24 24C-38 24 -48 14 -48 0C-48 -14 -38 -24 -24 -24C-24 -38 -14 -48 0 -48Z";
    let leaf = fill("M0 -4C-4 -10 -11 -11 -11 -18C-11 -23 -5 -24 -3 -21C-4 -26 -2 -31 0 -35C2 -31 4 -26 3 -21C5 -24 11 -23 11 -18C11 -11 4 -10 0 -4Z", t.b);
    let cross: String = (0..4).map(|i| at(&leaf, 0.0, 0.0, 90.0 * i as f64, 1.0)).collect();
    let small: String = (0..4).map(|i| at(&leaf, 0.0, 0.0, 45.0 + 90.0 * i as f64, 0.5)).collect();
    let mut tile = Tile::new(100.0, 100.0, 0.15);
    let art = stroke(foil, t.b, 5.0) + &stroke(foil, t.a, 1.6) + &cross + &dot(0.0, 0.0, 3.2, t.b);
    tile.stamp(&art, 52.0, &[(0.0, 0.0)]);
    tile.stamp(&(small + &dot(0.0, 0.0, 2.6, t.b)), 22.0, &[(50.0, 50.0)]);
    tile
}

/// Eight-pointed stars and small crosses ruled in fine lines.
fn stars(t: &Tones) -> Tile {
    let star = d(&crate::geom::star(kurbo::Point::ORIGIN, 40.0, 8, 0.74));
    let ray = fill("M0 -5L-5.5 -15L0 -33L5.5 -15Z", t.b) + &fill("M0 -5L5.5 -15L0 -33Z", deeper(t.b, 0.25));
    let rays: String = (0..8).map(|i| at(&ray, 0.0, 0.0, 45.0 * i as f64, if i % 2 == 0 { 1.0 } else { 0.72 })).collect();
    let cross = fill("M0 -18L5 -5L18 0L5 5L0 18L-5 5L-18 0L-5 -5Z", t.b);
    staggered(&(stroke(&star, t.b, 2.6) + &rays), 116.0, 116.0, 0.16).with(&cross, 20.0, &[(58.0, 0.0), (0.0, 58.0)])
}
