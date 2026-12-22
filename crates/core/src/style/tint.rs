//! Colour relations: the dark and light relatives of a pigment.

use crate::color::{Ink, Rgb, Tincture, TinctureClass};

const UMBER: Rgb = Rgb::hex(0x33261b);
const CANDLE: Rgb = Rgb::hex(0xfff1cf);

pub fn chroma(c: Rgb) -> f64 {
    let (r, g, b) = (c.0 as f64, c.1 as f64, c.2 as f64);
    (r.max(g).max(b) - r.min(g).min(b)) / 255.0
}

/// Darker relative of a colour: gold goes brown, red goes oxblood, white goes umber. `t` 0..1.
pub fn deep(c: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    if chroma(c) < 0.13 {
        return c.mix(UMBER, t);
    }
    let (h, s, l) = c.to_hsl();
    let h = match h {
        h if (20.0..80.0).contains(&h) => h - 17.0 * t,
        h if (170.0..250.0).contains(&h) => h + 6.0 * t,
        h => h,
    };
    Rgb::from_hsl(h, (s * (1.0 + 0.12 * t)).min(0.92), l * (1.0 - t))
}

/// Lighter relative, as if warm light fell on it.
pub fn bright(c: Rgb, t: f64) -> Rgb {
    let (h, s, l) = c.to_hsl();
    let lifted = Rgb::from_hsl(h, s, (l + (1.0 - l) * 0.45 * t).min(1.0));
    lifted.mix(CANDLE, t * 0.62)
}

/// Line colour on a fill: a dark relative, or a lighter one where the fill is nearly black.
pub fn ink_on(c: Rgb) -> Rgb {
    let grey = chroma(c) < 0.13;
    match c.luminance() {
        l if l < if grey { 0.09 } else { 0.025 } => c.mix(Rgb::hex(0x9a8a7c), 0.5),
        _ => deep(c, if grey { 0.86 } else { 0.72 }),
    }
}

/// Whether to treat an ink as gold or silver.
pub fn is_metal(ink: Ink, c: Rgb) -> bool {
    match ink {
        Ink::T(t) => t.class() == TinctureClass::Metal || matches!(t, Tincture::Copper | Tincture::Buff),
        Ink::Custom(_) => c.luminance() > 0.36,
    }
}

/// The named tincture an ink stands for: itself, or the closest one for custom colours.
pub fn nearest(ink: Ink, c: Rgb) -> Tincture {
    use Tincture::*;
    let Ink::Custom(_) = ink else {
        let Ink::T(t) = ink else { unreachable!() };
        return t;
    };
    const MAIN: [Tincture; 11] =
        [Or, Argent, Gules, Azure, Vert, Purpure, Sable, Tenne, Orange, Celeste, Cendree];
    let (h, s, l) = c.to_hsl();
    let polar = |h: f64, s: f64| {
        let a = h.to_radians();
        (s * a.cos(), s * a.sin())
    };
    let vivid = |s: f64, l: f64| s * (1.0 - (2.0 * l - 1.0).abs());
    let (x, y) = polar(h, vivid(s, l));
    let far = |t: &Tincture| {
        let (h2, s2, l2) = t.default_rgb().to_hsl();
        let (x2, y2) = polar(h2, vivid(s2, l2));
        (x - x2).powi(2) + (y - y2).powi(2) + 1.2 * (l - l2).powi(2)
    };
    *MAIN.iter().min_by(|a, b| far(a).total_cmp(&far(b))).expect("not empty")
}

/// Grey value 0..1. Red counts for more than the eye gives it, which keeps gules and azure apart.
pub fn grey(c: Rgb) -> f64 {
    (0.43 * c.0 as f64 + 0.43 * c.1 as f64 + 0.14 * c.2 as f64) / 255.0
}

/// Colour on a ramp of evenly spaced stops; `t` 0..1.
pub fn ramp(stops: &[u32], t: f64) -> Rgb {
    let n = stops.len() - 1;
    let x = (if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 }) * n as f64;
    let i = (x as usize).min(n - 1);
    Rgb::hex(stops[i]).mix(Rgb::hex(stops[i + 1]), x - i as f64)
}
