//! Heraldic furs and field treatments.

use super::tile::{at, deeper, dot, fill, inked, lighter, stroke, swash, sym, Tile, Tones};
use super::{entry, Entry};
use crate::color::Tincture::{self, *};
use crate::shapes::mirrored;
use crate::svg::{d, parse_d};
use crate::util::Rng;
use kurbo::{Affine, BezPath};

const ERMINES: &str = "Ermines";
const VAIRS: &str = "Vairs";
const TREATMENTS: &str = "Field treatments";
const VAIR: (Tincture, Tincture) = (Argent, Azure);

pub(super) const ENTRIES: &[Entry] = &[
    entry("ermine", "Ermine", ERMINES, (Argent, Sable), ermine),
    entry("ermines", "Ermines (counter-ermine)", ERMINES, (Sable, Argent), ermine),
    entry("erminois", "Erminois", ERMINES, (Or, Sable), ermine),
    entry("pean", "Pean", ERMINES, (Sable, Or), ermine),
    entry("ermine_dotted", "Ermine, round spots", ERMINES, (Argent, Sable), |t| spots(t, ROUND_SPOTS, TAIL)),
    entry("ermine_breton", "Ermine, Breton", ERMINES, (Argent, Sable), |t| spots(t, BRETON_CROSS, BRETON_TAIL)),
    entry("ermine_early", "Ermine, early tails", ERMINES, (Argent, Sable), ermine_early),
    entry("ermine_plain", "Ermine, tails only", ERMINES, (Argent, Sable), |t| spots(t, "", TAIL)),
    entry("vair", "Vair", VAIRS, VAIR, |t| interlocked(t, VAIR_BELL, 88.0, false, true)),
    entry("counter_vair", "Counter-vair", VAIRS, VAIR, |t| interlocked(t, VAIR_BELL, 88.0, true, false)),
    entry("vair_en_pale", "Vair in pale", VAIRS, VAIR, |t| interlocked(t, VAIR_BELL, 88.0, false, false)),
    entry("vair_en_point", "Vair in point", VAIRS, VAIR, |t| interlocked(t, VAIR_BELL, 88.0, true, true)),
    entry("vair_ancien", "Vair ancient", VAIRS, VAIR, |t| interlocked(t, VAIR_WAVE, 80.0, false, true)),
    entry("vair_curved", "Vair, curved bells", VAIRS, VAIR, |t| interlocked(t, VAIR_CURVE, 96.0, false, true)),
    entry("potent", "Potent", VAIRS, VAIR, |t| interlocked(t, POTENT, 56.0, false, true)),
    entry("counter_potent", "Counter-potent", VAIRS, VAIR, |t| interlocked(t, POTENT, 56.0, true, false)),
    entry("potent_en_pale", "Potent in pale", VAIRS, VAIR, |t| interlocked(t, POTENT, 56.0, false, false)),
    entry("potent_en_point", "Potent in point", VAIRS, VAIR, |t| interlocked(t, POTENT, 56.0, true, true)),
    entry("papelonny", "Papelonny", TREATMENTS, (Or, Gules), papelonny),
    entry("plumete", "Plumeté", TREATMENTS, (Argent, Azure), plumete),
    entry("scaly", "Scaly", TREATMENTS, (Vert, Or), scaly),
    entry("kursch", "Kürsch", TREATMENTS, (Argent, Brunatre), kursch),
    entry("masoned", "Masoned", TREATMENTS, (Argent, Sable), masoned),
    entry("fretty", "Fretty", TREATMENTS, (Gules, Or), fretty),
    entry("trellis", "Trellis, cloué", TREATMENTS, (Azure, Or), trellis),
    entry("honeycombed", "Honeycombed", TREATMENTS, (Or, Tenne), honeycombed),
];

/// Tail of an ermine spot: narrow root, flaring into locks of hair.
const TAIL: &str = "M0 -25C2.5 -9 8 13 21 30C14.5 28.5 10 31 8 37.5C4.5 36 2 39.5 0 47";
const THREE_SPOTS: &str = "M0 -52C4.5 -47 6 -42.5 0 -33.5M5 -30C7.5 -39 12.5 -40.5 18.5 -40C17.5 -33.5 14 -28.5 5 -30Z";
const ROUND_SPOTS: &str = "M0 -51.5C3.3 -51.5 6 -48.8 6 -45.5C6 -42.2 3.3 -39.5 0 -39.5M12 -37.5C15.3 -37.5 18 -34.8 18 -31.5C18 -28.2 15.3 -25.5 12 -25.5C8.7 -25.5 6 -28.2 6 -31.5C6 -34.8 8.7 -37.5 12 -37.5Z";
const BRETON_CROSS: &str = "M0 -54C2.5 -50 5.5 -48 5.5 -45C5.5 -42 2 -41 2 -37.5C5 -37.5 6.5 -41 9.5 -41C12.5 -41 14.5 -38 18.5 -35.5C14.5 -33 12.5 -30 9.5 -30C6.5 -30 5 -33.5 2 -33.5C2 -31 2 -29 0 -27";
const BRETON_TAIL: &str = "M0 -24C2 -8 7 6 15 17C19 22.5 24 26 28 27.5C23 30.5 18 30 14 27.5C15.5 32 16 36 14.5 41C10.5 39 7.5 36 5.5 32.5C4.5 38 3 43 0 48";

fn spots(t: &Tones, top: &str, tail: &str) -> Tile {
    let shape = if top.is_empty() { sym(tail) } else { sym(top) + &sym(tail) };
    // A hair of light down the tail keeps large spots from looking punched out.
    let hair = stroke("M-2 -4C-3 9 -7 20 -11 26M2 -4C3 9 7 20 11 26M0 2V34", lighter(t.b, 0.16), 0.9);
    staggered(&(fill(&shape, t.b) + &hair), 102.0, 162.0, 0.23)
}

fn ermine(t: &Tones) -> Tile {
    spots(t, THREE_SPOTS, TAIL)
}

/// 13th century form: a single tuft of three locks.
fn ermine_early(t: &Tones) -> Tile {
    let tuft = sym("M0 -42C3 -20 5 0 5 14C5 25 3 34 0 42M4 -24C9 -8 13 6 22 17C17 19 13 19 9 16C7 6 5 -8 4 -24Z");
    staggered(&fill(&tuft, t.b), 82.0, 124.0, 0.17)
}

/// `art` at the corners and the middle of the tile.
pub(super) fn staggered(art: &str, w: f64, h: f64, size: f64) -> Tile {
    let mut tile = Tile::new(w, h, size);
    tile.stamp(art, w.max(h) * 0.6, &[(0.0, 0.0), (w / 2.0, h / 2.0)]);
    tile
}

/// Right-hand contours of a bell from its tip (0, 0) to its foot (50, 1), as x and fraction of
/// the row's height. They are symmetrical about (25, ½), so that the gaps are bells as well.
const VAIR_BELL: &str = "M0 0L25 .29V.71L50 1";
const VAIR_WAVE: &str = "M0 0C14 0 22 .1 24 .38L26 .62C28 .9 36 1 50 1";
const VAIR_CURVE: &str = "M0 0C3 .13 11 .19 18 .25C23 .3 25 .36 25 .5C25 .64 27 .7 32 .75C39 .81 47 .87 50 1";
const POTENT: &str = "M0 0H37.5V.5H12.5V1";

/// Rows of upright bells of the figure tincture; the gaps are the inverted ones of the ground.
/// `reversed`: every second row is upside down. `shifted`: every second row moves half a bell.
fn interlocked(t: &Tones, contour: &str, h: f64, reversed: bool, shifted: bool) -> Tile {
    let bell = Affine::scale_non_uniform(1.0, h) * mirrored(&parse_d(contour));
    let row = |inset: f64, down: bool| -> BezPath {
        // The ground's bells are the same shape hanging from the row above.
        let turn = if down { Affine::translate((50.0, h)) * Affine::scale_non_uniform(1.0, -1.0) } else { Affine::IDENTITY };
        turn * if inset > 0.0 { crate::geom::inset(&bell, inset) } else { bell.clone() }
    };
    let mut art = inked(&d(&row(0.0, false)), t.b, deeper(t.b, 0.4), 1.4);
    // A quiet inner bell in each pane, as if every skin were rounded.
    for (down, c) in [(false, lighter(t.b, 0.07)), (true, deeper(t.a, 0.055))] {
        art.push_str(&fill(&d(&row(5.5, down)), c));
        art.push_str(&fill(&d(&row(8.5, down)), if down { t.a } else { t.b }));
    }
    let mut tile = Tile::new(100.0, 2.0 * h, 0.2);
    let turned = if reversed { format!("<g transform=\"matrix(1 0 0 -1 0 {h})\">{art}</g>") } else { art.clone() };
    let x = if shifted { 50.0 } else { 0.0 };
    // Drawn from the tip of the bells at the tile's top edge.
    let far = 105.0 + h;
    tile.stamp(&art, far, &[(0.0, 0.0)]);
    tile.stamp(&turned, far, &[(x, h)]);
    tile
}

/// Overlapping rows, each lower row covered by the one above: `art` hangs from its origin.
fn overlapping(art: &str, w: f64, row: f64, reach: f64, size: f64) -> Tile {
    let mut tile = Tile::new(w, 2.0 * row, size);
    let mut places = tile.wrapped(reach, &[(0.0, 0.0), (w / 2.0, row)]);
    places.reverse();
    for (x, y) in places {
        tile.add(&at(art, x, y, 0.0, 1.0));
    }
    tile
}

/// Scales whose thickened rims show the figure tincture.
fn papelonny(t: &Tones) -> Tile {
    let scale = "M-50 -30V0C-50 27.6 -27.6 50 0 50C27.6 50 50 27.6 50 0V-30Z";
    let rim = "M-50 0C-50 27.6 -27.6 50 0 50C27.6 50 50 27.6 50 0C46 22 26 36.5 0 36.5C-26 36.5 -46 22 -50 0Z";
    let art = fill(scale, t.a) + &fill(rim, t.b) + &stroke("M-50 0C-50 27.6 -27.6 50 0 50C27.6 50 50 27.6 50 0", t.line, 1.4)
        + &stroke("M-38 14C-30 24 -16 29 0 29C16 29 30 24 38 14", deeper(t.a, 0.16), 1.2);
    overlapping(&art, 100.0, 50.0, 90.0, 0.15)
}

/// Pointed feathers with quill and barbs.
fn plumete(t: &Tones) -> Tile {
    let feather = sym("M0 86C22 70 42 48 42 18C42 2 40 -14 36 -30H0");
    let barbs = "M0 36C-10 32 -20 26 -29 17M0 36C10 32 20 26 29 17M0 52C-9 48 -18 41 -26 31M0 52C9 48 18 41 26 31M0 67C-6 64 -12 59 -18 50M0 67C6 64 12 59 18 50";
    let art = inked(&feather, t.a, t.b, 5.5)
        + &stroke(barbs, t.mix(0.5), 2.2)
        + &stroke("M0 0V82", t.b, 3.2);
    overlapping(&art, 76.0, 46.0, 120.0, 0.16)
}

/// Armour-like scales, each lit from the upper left.
fn scaly(t: &Tones) -> Tile {
    let plate = "M-49 -34V2C-49 28 -22 44 0 58C22 44 49 28 49 2V-34Z";
    let art = inked(plate, t.a, deeper(t.a, 0.55), 2.0)
        + &fill("M-49 2C-49 28 -22 44 0 58C22 44 49 28 49 2C45 22 21 36 0 49C-21 36 -45 22 -49 2Z", t.b)
        + &fill("M-34 -20C-40 8 -28 24 -8 36C-20 18 -24 2 -22 -20Z", lighter(t.a, 0.13))
        + &stroke("M0 -10V38", deeper(t.a, 0.22), 1.8)
        + &stroke("M-49 2C-49 28 -22 44 0 58C22 44 49 28 49 2", deeper(t.b, 0.5), 1.6);
    overlapping(&art, 98.0, 42.0, 100.0, 0.125)
}

/// Shaggy pelts in overlapping rows (the "vair bellies" of German arms).
fn kursch(t: &Tones) -> Tile {
    let pelt = "M-50 -40V8C-48 24 -42 32 -37 38C-35 33 -33 31 -30 30C-28 42 -22 52 -15 59C-13 52 -10 48 -7 46C-5 56 -3 64 0 72C3 64 5 56 7 46C10 48 13 52 15 59C22 52 28 42 30 30C33 31 35 33 37 38C42 32 48 24 50 8V-40Z";
    let hair = "M0 18C1 30 1 44 0 58M-11 14C-12 28 -14 38 -15 46M11 14C12 28 14 38 15 46M-24 8C-27 16 -31 22 -35 27M24 8C27 16 31 22 35 27M-6 -4V22M6 -4V22M-18 -6C-19 4 -20 12 -22 18M18 -6C19 4 20 12 22 18M-38 0C-40 8 -42 14 -43 20M38 0C40 8 42 14 43 20";
    let art = inked(pelt, t.a, t.mix(0.85), 2.0) + &fill(&d(&swash(hair, 3.4)), t.mix(0.7));
    overlapping(&art, 100.0, 46.0, 125.0, 0.2)
}

/// Ashlar in running bond; blocks differ very slightly, joints are drawn by hand.
fn masoned(t: &Tones) -> Tile {
    let mut rng = Rng::new(11);
    let (bw, bh) = (75.0, 38.0);
    let mut tile = Tile::new(bw * 4.0, bh * 4.0, 0.62);
    for row in 0..4 {
        for col in 0..4 {
            let x = col as f64 * bw + if row % 2 == 0 { 0.0 } else { bw / 2.0 };
            let y = row as f64 * bh;
            let tone = if rng.chance(0.5) { lighter(t.a, rng.range(0.0, 0.05)) } else { deeper(t.a, rng.range(0.0, 0.05)) };
            let block = "M0 0C25 -.6 50 .6 75 0C74.5 13 75.5 25 75 38C50 38.6 25 37.4 0 38C-.5 25 .5 13 0 0Z";
            let art = inked(block, tone, t.b, 2.6)
                + &stroke("M5 33V5H68", lighter(tone, 0.35), 1.1)
                + &stroke("M7 34H70.5V6", deeper(tone, 0.14), 1.1);
            tile.stamp(&at(&art, -bw / 2.0, -bh / 2.0, 0.0, 1.0), 45.0, &[(x, y + bh / 2.0)]);
        }
    }
    tile
}

/// A bendlet with shaded edges, centred on a diagonal of a w × h lozenge.
fn strap(path: &str, t: &Tones, width: f64) -> String {
    let butt = |c, w: f64| format!("<path d=\"{path}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{w}\"/>");
    butt(deeper(t.b, 0.62), width + 2.6) + &butt(t.b, width) + &butt(lighter(t.b, 0.22), width * 0.3) + &butt(t.b, width * 0.14)
}

/// Interlaced bendlets dexter and sinister.
fn fretty(t: &Tones) -> Tile {
    let mut tile = Tile::new(100.0, 116.0, 0.2);
    let over = strap("M-100 -116L200 232M0 -116L200 116M-100 0L100 232", t, 11.0);
    let under = strap("M200 -116L-100 232M100 -116L-100 116M200 0L0 232", t, 11.0);
    tile.add(&over);
    tile.add(&under);
    tile.stamp(&strap("M-11 -12.76L11 12.76", t, 11.0), 24.0, &[(0.0, 0.0)]);
    tile
}

/// Laths laid over one another, nailed at the crossings.
fn trellis(t: &Tones) -> Tile {
    let mut tile = Tile::new(100.0, 116.0, 0.2);
    tile.add(&strap("M-100 -116L200 232M0 -116L200 116M-100 0L100 232", t, 9.0));
    tile.add(&strap("M200 -116L-100 232M100 -116L-100 116M200 0L0 232", t, 9.0));
    let nail = dot(0.8, 1.2, 8.6, deeper(t.b, 0.65)) + &dot(0.0, 0.0, 7.2, lighter(t.b, 0.12)) + &dot(-2.0, -2.3, 2.6, lighter(t.b, 0.55));
    tile.stamp(&nail, 11.0, &[(0.0, 0.0), (50.0, 58.0)]);
    tile
}

fn honeycombed(t: &Tones) -> Tile {
    let cell = |r: f64| {
        let (x, y) = (r * 0.866, r / 2.0);
        format!("M0 -{r}L{x} -{y}V{y}L0 {r}L-{x} {y}V-{y}Z")
    };
    let art = fill(&cell(57.8), t.b)
        + &inked(&cell(49.0), t.a, deeper(t.b, 0.35), 1.8)
        + &fill(&cell(40.0), deeper(t.a, 0.07))
        + &fill("M-34.6 -20L0 -40L34.6 -20L0 0Z", lighter(t.a, 0.09));
    staggered(&art, 100.0, 173.2, 0.13)
}
