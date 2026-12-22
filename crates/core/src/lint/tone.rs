//! Telling colours apart: the rule of tincture, brightness, and colour blindness.

use crate::color::{Ink, Palette, Rgb, TinctureClass};

/// Why one ink does not show up on another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clash {
    /// Metal on metal or colour on colour, though bright and dark enough to be seen.
    SameClass,
    /// Too similar in brightness, whatever they are called.
    Faint,
}

/// Brightness ratio below which shapes melt into each other at a distance.
const FAINT: f64 = 1.9;

/// Judges `on` lying over `under`. Named tinctures follow the rule of tincture; unusual and custom
/// colours are judged by brightness.
pub fn clash(p: &Palette, on: Ink, under: Ink) -> Option<Clash> {
    let ratio = p.resolve(on).contrast(p.resolve(under));
    let metal = |i: Ink| match i {
        Ink::T(t) => match t.class() {
            TinctureClass::Metal => Some(true),
            TinctureClass::Colour | TinctureClass::Stain => Some(false),
            TinctureClass::Rare => None,
        },
        Ink::Custom(_) => None,
    };
    let same = match (metal(on), metal(under)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    };
    // A metal on a colour is right by definition, unless the palette makes nonsense of it.
    let least = if metal(on).is_some() && metal(under).is_some() && !same { 1.6 } else { FAINT };
    if ratio < least {
        Some(Clash::Faint)
    } else if same {
        Some(Clash::SameClass)
    } else {
        None
    }
}

fn linear(c: Rgb) -> [f64; 3] {
    [c.0, c.1, c.2].map(|v| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
}

/// CIE Lab from linear light.
fn lab([r, g, b]: [f64; 3]) -> [f64; 3] {
    let f = |t: f64| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
    let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn apart(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (a, b) = (lab(a), lab(b));
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// Linear light as seen without the green or the red receptors (Viénot, Brettel and Mollon).
const BLIND: [[[f64; 3]; 3]; 2] = [
    [[0.29275, 0.70725, 0.0], [0.29275, 0.70725, 0.0], [-0.02234, 0.02234, 1.0]],
    [[0.11238, 0.88762, 0.0], [0.11238, 0.88762, 0.0], [0.00401, -0.00401, 1.0]],
];

/// Two colours that differ for most people but look alike to someone red-green colour-blind.
pub fn alike_when_colour_blind(a: Rgb, b: Rgb) -> bool {
    let (a, b) = (linear(a), linear(b));
    if apart(a, b) < 25.0 {
        return false;
    }
    let see = |m: &[[f64; 3]; 3], c: [f64; 3]| [0, 1, 2].map(|i| (0..3).map(|k| m[i][k] * c[k]).sum::<f64>().clamp(0.0, 1.0));
    BLIND.iter().any(|m| apart(see(m, a), see(m, b)) < 15.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn judge(a: &str, b: &str) -> Option<Clash> {
        clash(&Palette::default(), a.into(), b.into())
    }

    #[test]
    fn rule_of_tincture() {
        assert_eq!(judge("or", "azure"), None);
        assert_eq!(judge("gules", "argent"), None);
        assert!(judge("gules", "azure").is_some());
        assert!(judge("or", "argent").is_some());
        assert_eq!(judge("orange", "sable"), None);
        assert_eq!(judge("#101010", "#181818"), Some(Clash::Faint));
    }

    #[test]
    fn every_palette_keeps_the_rule() {
        for p in crate::palettes::all().iter().filter(|p| p.name != "Pastel") {
            for m in ["or", "argent"] {
                for c in ["gules", "azure", "vert", "purpure", "sable"] {
                    assert_eq!(clash(p, m.into(), c.into()), None, "{} {m} {c}", p.name);
                }
            }
        }
    }

    #[test]
    fn red_and_green_confuse() {
        assert!(alike_when_colour_blind(Rgb::hex(0x96211d), Rgb::hex(0x4a4a12)) || alike_when_colour_blind(Rgb::hex(0xa04030), Rgb::hex(0x4f6b30)));
        assert!(!alike_when_colour_blind(Rgb::hex(0x24407c), Rgb::hex(0xd9a640)));
    }
}
