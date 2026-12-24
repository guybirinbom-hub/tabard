//! Line art that prints from a plate or block: engraving, etching, woodcut, linocut.
//!
//! Tiles of soft-edged lines stand for the tinctures, light and shade are laid over them, and at
//! the end [`cut`] splits everything into ink and paper. Lines therefore swell in the shade and
//! thin out in the light, which is how an engraver models with the burin.

use super::fx::{Fx, In};
use super::paint::{Swatch, Tile};
use super::{tint, Env};
use crate::color::{Rgb, Tincture};
use crate::svg::num;

/// What a plate prints with.
#[derive(Clone, Copy)]
pub struct Plate {
    pub ink: Rgb,
    pub paper: Rgb,
    /// Distance between lines, thousandths of the field.
    pub gap: f64,
    /// Lines are kept at least this many pixels apart, so that small pictures still show them.
    pub least: f64,
}

pub const COPPER: Plate = Plate { ink: Rgb::hex(0x1a1820), paper: Rgb::hex(0xf6f0e1), gap: 11.0, least: 3.4 };
pub const SEPIA: Plate = Plate { ink: Rgb::hex(0x3c2416), paper: Rgb::hex(0xf5ebd6), gap: 11.5, least: 3.2 };
pub const BLOCK: Plate = Plate { ink: Rgb::hex(0x1c1613), paper: Rgb::hex(0xf0e6cf), gap: 18.0, least: 4.6 };
pub const LINO: Plate = Plate { ink: Rgb::hex(0x211c1d), paper: Rgb::hex(0xf4ecd9), gap: 27.0, least: 6.0 };

/// One direction of lines: degrees, distance relative to the plate's gap, dash length or solid.
pub type Rule = (f64, f64, Option<f64>);

/// Petra Sancta's system: the lines, or `None` for dots.
pub fn petra_sancta(t: Tincture) -> Option<&'static [Rule]> {
    use Tincture::*;
    Some(match t {
        Or | Buff => return None,
        Argent => &[(-45.0, 1.0, None)],
        Gules => &[(90.0, 1.0, None)],
        Azure => &[(0.0, 1.0, None)],
        Vert => &[(45.0, 1.0, None)],
        Purpure => &[(-45.0, 1.0, None)],
        Sable => &[(0.0, 0.95, None), (90.0, 0.95, None)],
        Navy => &[(0.0, 0.8, None), (90.0, 0.8, None)],
        Tenne => &[(-45.0, 1.2, None), (0.0, 1.2, None)],
        Brunatre => &[(45.0, 1.2, None), (0.0, 1.2, None)],
        Sanguine => &[(45.0, 1.1, None), (-45.0, 1.1, None)],
        Murrey => &[(-45.0, 1.2, None), (90.0, 1.2, None)],
        Celeste => &[(0.0, 1.0, Some(3.0))],
        Teal => &[(45.0, 1.0, Some(3.0))],
        Rose | Carnation => &[(90.0, 1.0, Some(3.0))],
        Orange | Copper => &[(90.0, 1.0, Some(1.6))],
        Cendree => &[(-45.0, 1.0, Some(1.8))],
    })
}

/// Nothing in the light, a few lines where shade falls.
const BARE: Tone = Tone { ink: -0.8, swell: 0.3 };

/// How dark a screen is: the share of ink in plain light, and how fast lines swell with shade.
#[derive(Clone, Copy)]
struct Tone {
    ink: f64,
    swell: f64,
}

impl Tone {
    /// Brightness at distance `t` (0..1) from the middle of a line; what is below one half prints.
    fn at(self, t: f64) -> f64 {
        (0.5 + (t - self.ink) * self.swell).clamp(0.0, 1.0)
    }
}

const STEPS: usize = 7;

fn screen(s: &Swatch, p: &Plate, rules: Option<&[Rule]>, tone: Tone) -> Tile {
    let gap = s.at_least(p.gap, p.least);
    let shade = |v: f64| p.ink.mix(p.paper, v);
    // From wide and light to narrow and dark; darker strokes cover lighter ones.
    let steps = (1..=STEPS).map(|i| 1.0 - i as f64 / (STEPS + 1) as f64);
    let mut art = String::new();
    let ground = shade(tone.at(1.0));
    let Some(rules) = rules else {
        let g = gap * 1.75;
        for t in steps {
            let c = shade(tone.at(t));
            for (x, y) in [(0.25, 0.25), (0.75, 0.75)] {
                art.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{c}\"/>", num(x * g), num(y * g), num(t * g * 0.36)));
            }
        }
        return Tile { w: g, h: g, turn: 0.0, ground, art };
    };
    // The tile is square to the first set of lines. A second set at 45° or 60° to it runs from
    // corner to corner, so that it closes up.
    let (turn, k, dash) = rules[0];
    let second = rules.get(1).map(|r| r.0 - turn);
    let oblique = second.is_some_and(|a| (a.abs() - 90.0).abs() > 1.0);
    let g = gap * k * if oblique { 1.25 } else { 1.0 };
    let steep = second.is_some_and(|a| (a.abs() - 60.0).abs() < 1.0);
    let (w, h) = match dash {
        Some(d) => (g * d * 1.5, g),
        None if steep => (g / 60f64.to_radians().sin(), 2.0 * g),
        None => (g, g),
    };
    for t in steps {
        let c = shade(tone.at(t));
        let half = num(g / 2.0);
        // Undashed lines run on past the tile, or renderers would show where tiles meet.
        let mut path = match dash {
            Some(d) => format!("M0 {half}H{}", num(g * d)),
            None => format!("M-3 {half}H{}", num(w + 3.0)),
        };
        if steep {
            path.push_str(&format!("M-3 {}H{}", num(1.5 * g), num(w + 3.0)));
        }
        match second {
            Some(a) if oblique => {
                let falls = a.rem_euclid(180.0) < 90.0;
                let x = |n: f64| num(if falls { n * w } else { (1.0 - n) * w });
                for n in [-1.0, 0.0, 1.0] {
                    path.push_str(&format!("M{} {}L{} {}", x(n - 0.5), num(-0.5 * h), x(n + 1.5), num(1.5 * h)));
                }
            }
            Some(_) => path.push_str(&format!("M{half} -3V{}", num(g + 3.0))),
            None => {}
        }
        art.push_str(&format!("<path d=\"{path}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{}\"/>", num(t * g)));
    }
    Tile { w, h, turn, ground, art }
}

/// Copperplate: hatching for the tincture, finer and lighter on the field than on what lies on it.
pub fn engraved(s: &Swatch) -> Tile {
    engraved_with(s, &COPPER)
}

pub fn engraved_with(s: &Swatch, p: &Plate) -> Tile {
    let k = 0.8 + 0.4 * s.k;
    let ink = match s.tincture {
        Tincture::Argent => return screen(s, p, petra_sancta(s.tincture), BARE),
        Tincture::Or | Tincture::Buff => if s.charge { 0.3 } else { 0.42 },
        Tincture::Sable | Tincture::Navy => 0.62,
        _ if s.charge => 0.52,
        _ => 0.36,
    };
    screen(s, p, petra_sancta(s.tincture), Tone { ink: ink * k, swell: 0.95 })
}

const SLANT: &[Rule] = &[(-42.0, 1.0, None)];
const NET: &[Rule] = &[(-32.0, 1.0, None), (28.0, 1.0, None)];

/// The lines of a colour for a small sample of it: angles, whether they are dots, share of ink.
pub fn sample(style: &str, t: Tincture, raw: Rgb) -> (Vec<f64>, bool, f64, Plate) {
    let angles = |r: &[Rule]| r.iter().map(|r| r.0).collect::<Vec<_>>();
    if style == "etching" {
        let dark = 1.0 - tint::grey(raw);
        return match dark {
            d if d < 0.2 => (vec![], false, 0.0, SEPIA),
            d => (angles(if d > 0.6 { NET } else { SLANT }), false, 0.6 * d, SEPIA),
        };
    }
    let (plate, weight) = if style == "woodcut" { (BLOCK, 0.6) } else { (COPPER, 0.32) };
    match petra_sancta(t) {
        _ if t == Tincture::Argent => (vec![], false, 0.0, plate),
        Some(r) => (angles(r), false, weight, plate),
        None => (vec![], true, weight, plate),
    }
}

/// Etching knows no tinctures: darker colours get a closer net of lines, all in one slant.
pub fn etched(s: &Swatch) -> Tile {
    let dark = 1.0 - tint::grey(s.raw);
    if dark < 0.2 {
        return screen(s, &SEPIA, Some(SLANT), BARE);
    }
    let ink = (if s.charge { 0.6 * dark } else { dark } - 0.1) * (0.85 + 0.3 * s.k);
    let net = dark > 0.6;
    screen(s, &SEPIA, Some(if net { NET } else { SLANT }), Tone { ink: if net { 0.68 * ink } else { ink }, swell: 0.9 })
}

/// Knife-cut: dark tinctures are mostly ink with cuts of light, light ones bare with a few strokes.
pub fn woodcut(s: &Swatch) -> Tile {
    const FORM: &[Rule] = &[(-34.0, 0.9, None)];
    let light = tint::grey(s.raw) > 0.5;
    if s.charge {
        // Figures are nearly solid, so that they stand out from the cut ground.
        return screen(s, &BLOCK, Some(FORM), Tone { ink: if light { -0.12 } else { 0.86 }, swell: 1.1 });
    }
    let ink = match s.tincture {
        Tincture::Argent => return screen(s, &BLOCK, petra_sancta(s.tincture), BARE),
        Tincture::Or | Tincture::Buff => 0.44,
        Tincture::Sable | Tincture::Navy => 0.8,
        _ => 0.66,
    };
    screen(s, &BLOCK, petra_sancta(s.tincture), Tone { ink: ink * (0.85 + 0.3 * s.k), swell: 1.0 })
}

/// Splits a picture into ink and paper. `rough` 0..1 is how unevenly the line was cut.
pub fn cut(fx: &mut Fx, e: &Env, a: In, p: &Plate, rough: f64) -> In {
    let gap = e.at_least(p.gap, p.least);
    let share = fx.between(a, p.ink, p.paper);
    let share = if rough > 0.0 {
        let n = fx.noise(0.021, 0.021, 3);
        let n = fx.solid(n);
        let sum = fx.arith(share, n, [0.0, 1.0, rough, -0.5 * rough]);
        fx.comp("in", sum, a)
    } else {
        share
    };
    // As steep as an edge one pixel wide allows.
    fx.two_tone(share, p.ink, p.paper, (0.5 * e.pixels(gap)).clamp(1.7, 9.0))
}

/// Rounds `src` as if light fell on a swelling body: wide soft shading over sharp carving.
pub fn modelled(fx: &mut Fx, soft: f64, strength: f64) -> In {
    let body = fx.blur(In::Alpha, soft);
    let lit = fx.relief(In::Source, body, 1.5 * soft, strength);
    let fine = fx.height(0.5, 2.6);
    let lit = fx.relief(lit, fine, 3.4, 0.6 * strength);
    fx.comp("in", lit, In::Alpha)
}

/// A figure lifted off its ground: a sliver of paper around a contour that is heavier on the side
/// away from the light.
pub fn contoured(fx: &mut Fx, e: &Env, art: In, line: (Rgb, f64), gap: (Rgb, f64)) -> In {
    let w = e.at_least(line.1, 0.8);
    let thin = fx.grow(In::Alpha, 0.55 * w);
    let thick = fx.offset(thin, 0.5 * w, 0.6 * w);
    let line_shape = fx.merge(&[thin, thick]);
    let contour = fx.stain(line_shape, line.0, SOLID);
    if gap.1 <= 0.0 {
        return fx.merge(&[contour, art]);
    }
    let around = fx.grow(line_shape, e.at_least(gap.1, 1.0));
    let around = fx.stain(around, gap.0, SOLID);
    fx.merge(&[around, contour, art])
}

pub const SOLID: [f64; 5] = [0.0, 0.0, 0.0, 1.0, 0.0];
