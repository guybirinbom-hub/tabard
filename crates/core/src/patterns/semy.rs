//! Fields strewn with small charges ("semy").

use super::fur::staggered;
use super::tile::{at, deeper, dot, fill, inked, lighter, stroke, sym, Tile, Tones};
use super::{entry, Entry};
use crate::color::Tincture::*;
use crate::geom::star;
use crate::svg::d;
use kurbo::Point;

const GROUP: &str = "Semy";

pub(super) const ENTRIES: &[Entry] = &[
    entry("semy_de_lis", "Fleurs-de-lis (semy-de-lis)", GROUP, (Azure, Or), |t| strewn(t, FLEUR, FLEUR_LINES)),
    entry("crusily", "Crosses crosslet (crusily)", GROUP, (Gules, Argent), |t| strewn(t, CROSSLET, "")),
    entry("crusily_fitchy", "Crosses pattée fitchy", GROUP, (Azure, Argent), |t| strewn(t, PATTEE_FITCHY, "")),
    entry("billety", "Billets (billety)", GROUP, (Azure, Or), |t| strewn(t, "M0 -30H15V30H0", "M0 -24H9.5V24")),
    entry("goutty", "Drops (goutty)", GROUP, (Argent, Gules), |t| strewn(t, GOUTTE, "")),
    entry("estoilly", "Estoiles", GROUP, (Sable, Or), estoilly),
    entry("mullety", "Mullets", GROUP, (Azure, Argent), mullety),
    entry("trefly", "Trefoils", GROUP, (Argent, Vert), |t| strewn(t, TREFOIL, "M0 -20V6M3 -3L18 -3")),
    entry("roses", "Roses", GROUP, (Argent, Gules), roses),
    entry("hearts", "Hearts", GROUP, (Or, Gules), |t| strewn(t, HEART, "")),
    entry("bezanty", "Roundels (bezanty)", GROUP, (Sable, Or), bezanty),
    entry("annulety", "Annulets", GROUP, (Gules, Or), annulety),
    entry("oak_leaves", "Oak leaves", GROUP, (Or, Vert), oak_leaves),
    entry("bees", "Bees", GROUP, (Purpure, Or), bees),
];

const FLEUR: &str = "M0 -48C10 -36 16 -26 14 -14C12 -4 6 3 5 13H0M8 13C8 2 12 -13 22 -20C33 -27 46 -19 45 -6C44 5 35 11 25 10C30 5 32 -3 27 -6C20 -8 14 4 13 13ZM0 14.5H15C17 14.5 17 21.5 15 21.5H0M0 23H6C10 28 17 33 26 35C19 38 11 36 6 31C6 39 3 45 0 49";
const FLEUR_LINES: &str = "M0 -30V2";
const CROSSLET: &str = "M0 -40H6V-29H16V-19H6V-6H19V-16H29V-6H40V6H29V16H19V6H6V19H16V29H6V40H0";
const PATTEE_FITCHY: &str = "M0 -40C5 -40 10 -41 14 -43C10 -34 5 -27 4 -19C12 -20 19 -25 28 -29C26 -20 26 -10 28 -1C19 -5 12 -10 4 -11C4 6 5 20 0 46";
const GOUTTE: &str = "M0 -44C2 -30 5 -25 1.5 -15C-1 -8 5 -3 10 5C18 18 12 36 0 36C-12 36 -18 18 -10 5C-6 -2 -8 -8 -5.5 -15C-2 -25 -3 -32 0 -44Z";
const TREFOIL: &str = "M0 -40C10 -40 17 -33 17 -24C17 -18 14 -14 9 -10C14 -14 19 -15 24 -14C32 -12 37 -5 36 3C34 12 26 17 17 14C10 12 6 7 3 2C3 16 6 28 14 38C6 36 2 34 0 32";
const HEART: &str = "M0 -22C5 -34 16 -39 25 -34C36 -28 36 -13 28 0C21 11 8 22 0 38";
const OAK: &str = "M0 -42C7 -42 11 -36 9 -30C17 -34 24 -27 19 -20C17 -17 14 -16 12 -14C22 -20 30 -10 24 -3C21 1 17 2 13 3C22 0 28 9 21 15C15 20 8 21 3 26C3 33 4 38 5 44H0";

fn strewn(t: &Tones, shape: &str, lines: &str) -> Tile {
    staggered(&charge(t, shape, lines), 122.0, 148.0, 0.22)
}

/// Slipped leaves lean; upright they would read as trees.
fn oak_leaves(t: &Tones) -> Tile {
    let leaf = charge(t, OAK, "M0 -34V28M0 -14L11 -23M0 2L15 -8M0 17L12 9");
    let mut tile = Tile::new(124.0, 128.0, 0.23);
    tile.stamp(&at(&leaf, 0.0, 0.0, 28.0, 1.0), 60.0, &[(0.0, 0.0)]);
    tile.stamp(&at(&leaf, 0.0, 0.0, -28.0, 1.0), 60.0, &[(62.0, 64.0)]);
    tile
}

fn charge(t: &Tones, shape: &str, lines: &str) -> String {
    // A drop is lopsided and given whole.
    let whole = if shape == GOUTTE { shape.to_string() } else { sym(shape) };
    let mut art = inked(&whole, t.b, t.line, 2.0);
    if !lines.is_empty() {
        let mirror = format!("<g transform=\"scale(-1 1)\">{0}</g>{0}", stroke(lines, deeper(t.b, 0.28), 1.4));
        art.push_str(&mirror);
    }
    art
}

fn estoilly(t: &Tones) -> Tile {
    // Six wavy rays.
    let ray = "M-6.5 -9C-13 -15 0 -20 -6 -27C-9 -32 -7 -39 4 -46C1 -40 -1 -36 3 -31C8 -25 -2 -18 7 -8L0 4Z";
    let rays = |c, line: Option<f64>| -> String {
        (0..6).map(|i| at(&line.map_or_else(|| fill(ray, c), |w| inked(ray, c, t.line, w)), 0.0, 0.0, i as f64 * 60.0, 1.0)).collect()
    };
    let art = rays(t.b, Some(4.0)) + &rays(t.b, None) + &dot(0.0, 0.0, 10.0, t.b) + &dot(0.0, 0.0, 6.5, lighter(t.b, 0.2));
    staggered(&art, 124.0, 140.0, 0.22)
}

fn mullety(t: &Tones) -> Tile {
    let tips = star(Point::ORIGIN, 42.0, 5, 0.38);
    let v: Vec<Point> = crate::geom::flatten(&tips, 0.1).concat();
    // One side of each ray in shadow, as if cut.
    let facets: String = (0..5)
        .map(|i| format!("M0 0L{:.2} {:.2}L{:.2} {:.2}Z", v[i * 2].x, v[i * 2].y, v[i * 2 + 1].x, v[i * 2 + 1].y))
        .collect();
    let art = inked(&d(&tips), t.b, t.line, 2.0) + &fill(&facets, deeper(t.b, 0.2));
    staggered(&art, 120.0, 140.0, 0.21)
}

fn roses(t: &Tones) -> Tile {
    let petal = "M0 -6C-9 -14 -21 -20 -20 -31C-19 -41 -7 -43 0 -36C7 -43 19 -41 20 -31C21 -20 9 -14 0 -6Z";
    let sepal = "M-4 -12L0 -45L4 -12Z";
    let ring = |art: &str, turn: f64| -> String { (0..5).map(|i| at(art, 0.0, 0.0, turn + 72.0 * i as f64, 1.0)).collect() };
    let art = ring(&fill(sepal, t.line), 36.0)
        + &ring(&inked(petal, t.b, t.line, 2.0), 0.0)
        + &ring(&inked(petal, lighter(t.b, 0.1), t.line, 2.6), 36.0).replace("scale(1)", "scale(0.55)")
        + &dot(0.0, 0.0, 7.5, t.line)
        + &dot(0.0, 0.0, 5.5, t.mix(0.35));
    staggered(&art, 128.0, 136.0, 0.22)
}

fn bezanty(t: &Tones) -> Tile {
    let ring = format!("<circle r=\"21\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.6\"/>", deeper(t.b, 0.25));
    let art = dot(0.0, 0.0, 28.0, t.line) + &dot(0.0, 0.0, 26.0, t.b) + &ring + &dot(-5.0, -6.0, 11.0, lighter(t.b, 0.12));
    staggered(&art, 110.0, 110.0, 0.18)
}

fn annulety(t: &Tones) -> Tile {
    let ring = |r: f64, w: f64, c| format!("<circle r=\"{r}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{w}\"/>");
    let art = ring(24.0, 13.0, t.line) + &ring(24.0, 9.5, t.b) + &ring(25.5, 2.0, lighter(t.b, 0.25));
    staggered(&art, 110.0, 120.0, 0.18)
}

/// Napoleonic bees.
fn bees(t: &Tones) -> Tile {
    let art = inked(&sym("M5 -20C14 -14 28 2 30 20C30 28 23 30 18 24C12 16 6 0 4 -10Z"), lighter(t.b, 0.18), t.line, 2.0)
        + &stroke(&sym("M7 -12C14 -4 20 8 23 20Z"), deeper(t.b, 0.25), 1.2)
        + &inked(&sym("M0 -34C7 -34 9 -28 7 -23C10 -20 10 -14 7 -10C11 -2 10 20 0 34"), t.b, t.line, 2.0)
        + &stroke("M-7 -10H7M-8 0H8M-8 9H8M-6 18H6M-6 -23H6", t.line, 2.2);
    staggered(&art, 112.0, 132.0, 0.19)
}
