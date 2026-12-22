//! Cloth, basketry and stripes.

use super::tile::{deeper, lighter, rect, stroke, Tile, Tones};
use super::{entry, Entry};
use crate::color::Rgb;
use crate::color::Tincture::*;

const GROUP: &str = "Cloth and stripes";

pub(super) const ENTRIES: &[Entry] = &[
    entry("tartan", "Tartan", GROUP, (Gules, Vert), tartan),
    entry("tartan_hunting", "Tartan, hunting", GROUP, (Vert, Navy), hunting),
    entry("gingham", "Gingham", GROUP, (Argent, Gules), gingham),
    entry("houndstooth", "Houndstooth", GROUP, (Argent, Sable), houndstooth),
    entry("herringbone", "Herringbone", GROUP, (Cendree, Sable), herringbone),
    entry("argyle", "Argyle", GROUP, (Argent, Vert), argyle),
    entry("basket", "Basket weave", GROUP, (Buff, Brunatre), basket),
    entry("carbon", "Carbon fibre", GROUP, (Sable, Cendree), carbon),
    entry("checks", "Checks", GROUP, (Argent, Gules), checks),
    entry("lozenges", "Lozenges", GROUP, (Argent, Azure), lozenges),
    entry("zigzag", "Chevron zigzag", GROUP, (Argent, Azure), zigzag),
    entry("diagonal_stripes", "Diagonal stripes", GROUP, (Or, Gules), diagonal_stripes),
    entry("ticking", "Ticking stripes", GROUP, (Argent, Azure), ticking),
    entry("pinstripes", "Pinstripes", GROUP, (Navy, Argent), pinstripes),
];

/// (start, width, colour, opacity) of the threads of one sett.
type Sett<'a> = &'a [(f64, f64, Rgb, f64)];

/// Warp and weft of the same sett under a fine twill.
fn plaid(size: f64, repeat: f64, sett: Sett) -> Tile {
    let mut tile = Tile::new(size, size, repeat);
    for &(x, w, c, o) in sett {
        tile.add(&rect(x, -size, w, size * 3.0, c).replace("/>", &format!(" fill-opacity=\"{o}\"/>")));
    }
    for &(y, h, c, o) in sett {
        tile.add(&rect(-size, y, size * 3.0, h, c).replace("/>", &format!(" fill-opacity=\"{o}\"/>")));
    }
    let twill: String = (-30..6).map(|i| format!("M{} {}l{} {}", i as f64 * 5.0, size + 6.0, size + 12.0, -(size + 12.0))).collect();
    tile.add(&stroke(&twill, Rgb::BLACK, 1.1).replace("/>", " stroke-opacity=\"0.13\"/>"));
    tile
}

fn tartan(t: &Tones) -> Tile {
    let dark = deeper(t.b, 0.55);
    let light = lighter(t.a, 0.75);
    plaid(150.0, 0.27, &[
        (38.0, 20.0, t.b, 0.7), (62.0, 26.0, dark, 0.62), (92.0, 20.0, t.b, 0.7), (30.0, 3.0, dark, 0.6), (117.0, 3.0, dark, 0.6),
        (74.0, 2.6, light, 0.9), (4.0, 2.4, dark, 0.8), (143.6, 2.4, dark, 0.8), (-1.3, 2.6, light, 0.85), (148.7, 2.6, light, 0.85),
    ])
}

fn hunting(t: &Tones) -> Tile {
    let dark = deeper(t.b, 0.6);
    let light = lighter(t.a, 0.6);
    plaid(160.0, 0.27, &[
        (10.0, 60.0, t.b, 0.6), (18.0, 5.0, dark, 0.7), (57.0, 5.0, dark, 0.7), (28.0, 24.0, dark, 0.55),
        (90.0, 7.0, dark, 0.6), (133.0, 7.0, dark, 0.6), (110.0, 3.0, light, 0.85), (117.0, 3.0, light, 0.85), (38.5, 3.0, light, 0.4),
    ])
}

fn gingham(t: &Tones) -> Tile {
    let mut tile = Tile::new(60.0, 60.0, 0.085);
    tile.add(&rect(15.0, -60.0, 30.0, 180.0, t.mix(0.48)));
    tile.add(&rect(-60.0, 15.0, 180.0, 30.0, t.mix(0.48)));
    tile.add(&rect(15.0, 15.0, 30.0, 30.0, t.b));
    let threads: String = (0..2).map(|i| format!("M-5 {0}H65M{0} -5V65", i as f64 * 3.0 + 1.5)).collect();
    tile.add(&stroke(&threads, t.a, 0.7).replace("/>", " stroke-opacity=\"0.22\"/>"));
    tile
}

/// Woven for real: four dark and four light threads each way in a 2/2 twill.
fn houndstooth(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 80.0, 0.11);
    // One path, so that no seams show between the cells.
    let mut cells = String::new();
    for y in -1..9i32 {
        for x in -1..9i32 {
            let on_top = if (x + y).rem_euclid(4) < 2 { x } else { y };
            if on_top.rem_euclid(8) < 4 {
                cells.push_str(&format!("M{} {}h10v10h-10z", x * 10, y * 10));
            }
        }
    }
    tile.add(&super::tile::fill(&cells, t.b));
    tile
}

/// Broken twill: threads change direction every column.
fn herringbone(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 20.0, 0.12);
    let threads: String = (-4..6)
        .map(|i| {
            let y = i as f64 * 20.0;
            format!("M0 {0}L40 {1}L40 {2}L0 {3}ZM40 {4}L80 {5}L80 {6}L40 {7}Z", y, y - 40.0, y - 30.0, y + 10.0, y - 30.0, y + 10.0, y + 20.0, y - 20.0)
        })
        .collect();
    tile.add(&super::tile::fill(&threads, t.b));
    tile.add(&stroke("M0 -5V25M40 -5V25M80 -5V25", deeper(t.b, 0.3), 1.2));
    tile
}

fn argyle(t: &Tones) -> Tile {
    let mut tile = Tile::new(100.0, 150.0, 0.24);
    tile.stamp(&super::tile::fill("M0 -75L50 0L0 75L-50 0Z", t.b), 76.0, &[(0.0, 0.0)]);
    tile.stamp(&super::tile::fill("M0 -75L50 0L0 75L-50 0Z", t.mix(0.3)), 76.0, &[(50.0, 75.0)]);
    let knit: String = (0..5).map(|i| format!("M-2 {0}L102 {0}", i as f64 * 3.0 + 1.5)).collect();
    tile.add(&stroke(&knit, deeper(t.a, 0.6), 0.8).replace("/>", " stroke-opacity=\"0.1\"/>"));
    let lines = "M-50 -75L150 225M50 -75L150 75M-50 75L50 225M150 -75L-50 225M50 -75L-50 75M150 75L50 225";
    tile.add(&stroke(lines, deeper(t.b, 0.35), 1.8).replace("/>", " stroke-dasharray=\"5 3.0111\"/>"));
    tile
}

/// One splint passing over its neighbours, rounded by light and shade.
fn splint(x: f64, y: f64, w: f64, h: f64, t: &Tones) -> String {
    let across = w > h;
    let part = |from: f64, size: f64, c: Rgb| if across { rect(x, y + h * from, w, h * size, c) } else { rect(x + w * from, y, w * size, h, c) };
    part(0.0, 1.0, t.b) + &part(0.09, 0.82, deeper(t.a, 0.14)) + &part(0.16, 0.62, t.a) + &part(0.26, 0.2, lighter(t.a, 0.25))
}

fn basket(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 80.0, 0.12);
    tile.add(&rect(-80.0, -80.0, 240.0, 240.0, t.b));
    for (x, y) in tile.wrapped(80.0, &[(0.0, 0.0), (40.0, 40.0)]) {
        for i in 0..2 {
            let o = i as f64 * 20.0 + 1.0;
            tile.add(&splint(x - 5.0, y + o, 50.0, 18.0, t));
        }
    }
    for (x, y) in tile.wrapped(80.0, &[(40.0, 0.0), (0.0, 40.0)]) {
        for i in 0..2 {
            let o = i as f64 * 20.0 + 1.0;
            tile.add(&splint(x + o, y + 0.5, 18.0, 39.0, t));
        }
    }
    tile
}

/// 2 × 2 twill of glossy tows.
fn carbon(t: &Tones) -> Tile {
    let mut tile = Tile::new(40.0, 40.0, 0.085);
    let tone = |k: f64| t.a.mix(t.b, k);
    let mut tow = |x: f64, y: f64, across: bool| {
        for i in 0..5 {
            // Bright in the middle of each float.
            let k = [0.03, 0.26, 0.5, 0.26, 0.03][i];
            let o = i as f64 * 4.0;
            let r = if across { rect(x + o, y + 0.4, 4.2, 9.2, tone(k * 0.75)) } else { rect(x + 0.4, y + o, 9.2, 4.2, tone(k)) };
            tile.add(&r);
        }
    };
    for row in -1..5 {
        for col in -2..3 {
            let (x, y) = (col as f64 * 40.0 + row as f64 * 10.0, row as f64 * 10.0);
            tow(x, y, true);
            tow(x + 20.0, y - 10.0, false);
        }
    }
    tile
}

fn checks(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 80.0, 0.2);
    let cell = |x: f64, y: f64| rect(x, y, 40.0, 40.0, t.b) + &rect(x + 3.0, y + 3.0, 34.0, 34.0, lighter(t.b, 0.06));
    let pale = |x: f64, y: f64| rect(x + 3.0, y + 3.0, 34.0, 34.0, deeper(t.a, 0.04));
    tile.add(&(cell(0.0, 0.0) + &cell(40.0, 40.0) + &pale(40.0, 0.0) + &pale(0.0, 40.0)));
    tile
}

fn lozenges(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 128.0, 0.15);
    let shape = |k: f64| format!("M0 {}L{} 0L0 {}L-{} 0Z", -64.0 * k, 40.0 * k, 64.0 * k, 40.0 * k);
    use super::tile::fill;
    tile.stamp(&(fill(&shape(1.0), t.b) + &fill(&shape(0.86), lighter(t.b, 0.07)) + &fill(&shape(0.78), t.b)), 64.5, &[(0.0, 0.0)]);
    tile.stamp(&(fill(&shape(0.86), deeper(t.a, 0.06)) + &fill(&shape(0.78), t.a)), 64.5, &[(40.0, 64.0)]);
    tile
}

fn zigzag(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 56.0, 0.15);
    let line = |y: f64| format!("M-40 {0}L0 {1}L40 {0}L80 {1}L120 {0}", y + 36.0, y);
    let band = |c: Rgb, w: f64, off: f64| -> String {
        [-56.0, 0.0, 56.0].iter().map(|y| format!("<path d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{w}\" stroke-linejoin=\"miter\"/>", line(y + off))).collect()
    };
    tile.add(&(band(t.b, 21.0, 0.0) + &band(lighter(t.b, 0.14), 2.0, 0.0)));
    tile
}

fn diagonal_stripes(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 80.0, 0.17);
    let lines = "M-40 0L80 -120M-40 80L120 -80M-40 160L160 -40M0 200L200 0";
    let band = |d: &str, c: Rgb, w: f64| format!("<path d=\"{d}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{w}\"/>");
    tile.add(&band(lines, t.b, 28.284));
    tile.add(&band("M-60 60L60 -60M-60 140L140 -60M20 140L140 20", t.mix(0.35), 1.6));
    tile
}

fn ticking(t: &Tones) -> Tile {
    let mut tile = Tile::new(80.0, 80.0, 0.14);
    for (x, w) in [(24.0, 32.0), (14.0, 3.0), (63.0, 3.0), (7.0, 1.6), (71.4, 1.6)] {
        tile.add(&rect(x, -80.0, w, 240.0, t.b));
    }
    let twill: String = (-1..28).map(|i| format!("M-2 {0}L82 {1}", i as f64 * 4.0, i as f64 * 4.0 - 24.0)).collect();
    tile.add(&stroke(&twill, t.a, 0.9).replace("/>", " stroke-opacity=\"0.25\"/>"));
    tile
}

fn pinstripes(t: &Tones) -> Tile {
    let mut tile = Tile::new(40.0, 40.0, 0.055);
    tile.add(&rect(18.9, -40.0, 2.2, 120.0, t.mix(0.75)));
    let twill: String = (-1..14).map(|i| format!("M-2 {0}L42 {1}", i as f64 * 5.0 + 44.0, i as f64 * 5.0)).collect();
    tile.add(&stroke(&twill, t.b, 0.8).replace("/>", " stroke-opacity=\"0.07\"/>"));
    tile
}
