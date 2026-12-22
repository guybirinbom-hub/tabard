//! Lays one layer on another.

use super::Area;
use resvg::tiny_skia::{self, BlendMode, Pixmap};
use resvg::usvg;

/// How a layer mixes with what is below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Over,
    SoftLight,
    Overlay,
    Other(BlendMode),
}

impl Mode {
    pub fn of(m: usvg::BlendMode) -> Mode {
        use usvg::BlendMode::*;
        Mode::Other(match m {
            Normal => return Mode::Over,
            SoftLight => return Mode::SoftLight,
            Overlay => return Mode::Overlay,
            Multiply => BlendMode::Multiply,
            Screen => BlendMode::Screen,
            Darken => BlendMode::Darken,
            Lighten => BlendMode::Lighten,
            ColorDodge => BlendMode::ColorDodge,
            ColorBurn => BlendMode::ColorBurn,
            HardLight => BlendMode::HardLight,
            Difference => BlendMode::Difference,
            Exclusion => BlendMode::Exclusion,
            Hue => BlendMode::Hue,
            Saturation => BlendMode::Saturation,
            Color => BlendMode::Color,
            Luminosity => BlendMode::Luminosity,
            PlusLighter => BlendMode::Plus,
        })
    }

    pub fn general(self) -> BlendMode {
        match self {
            Mode::Over => BlendMode::SourceOver,
            Mode::SoftLight => BlendMode::SoftLight,
            Mode::Overlay => BlendMode::Overlay,
            Mode::Other(m) => m,
        }
    }
}

/// Lays the pixels of `top` within `part` on `below`; `at` and `lies` say which areas the two cover.
pub(crate) fn lay(below: &mut Pixmap, at: Area, top: &Pixmap, lies: Area, part: Area, opacity: f32, mode: Mode) {
    let Some(part) = at.meet(lies).and_then(|a| a.meet(part)) else { return };
    lay_rows(below.data_mut(), at, top.data(), lies, part, opacity, mode);
}

/// The same for rows of premultiplied pixels.
pub(crate) fn lay_rows(below: &mut [u8], at: Area, top: &[u8], lies: Area, part: Area, opacity: f32, mode: Mode) {
    if let Mode::Other(m) = mode {
        return general(below, at, top, lies, part, opacity, m);
    }
    let o = (opacity * 255.0 + 0.5) as u32;
    for y in part.y0..part.y1 {
        let (d, s) = (&mut below[at.row(y, part)], &top[lies.row(y, part)]);
        match mode {
            Mode::Over if o == 255 => over(d, s),
            Mode::Over => over_faint(d, s, o),
            Mode::SoftLight => mixed(d, s, opacity, soft_light),
            _ => mixed(d, s, opacity, overlay),
        }
    }
}

fn general(below: &mut [u8], at: Area, top: &[u8], lies: Area, part: Area, opacity: f32, mode: BlendMode) {
    let (Some(mut d), Some(s)) =
        (tiny_skia::PixmapMut::from_bytes(below, at.width(), at.height()), tiny_skia::PixmapRef::from_bytes(top, lies.width(), lies.height()))
    else {
        return;
    };
    let place = tiny_skia::Transform::from_translate((lies.x0 - at.x0) as f32, (lies.y0 - at.y0) as f32);
    let shader = tiny_skia::Pattern::new(s, tiny_skia::SpreadMode::Pad, tiny_skia::FilterQuality::Nearest, opacity, place);
    let paint = tiny_skia::Paint { shader, blend_mode: mode, ..Default::default() };
    if let Some(r) = tiny_skia::Rect::from_xywh((part.x0 - at.x0) as f32, (part.y0 - at.y0) as f32, part.width() as f32, part.height() as f32) {
        d.fill_rect(r, &paint, tiny_skia::Transform::identity(), None);
    }
}

const BLOCK: usize = 32;

/// Empty and solid stretches are the most common; the rest is arithmetic that the compiler turns
/// into vectors.
fn over(d: &mut [u8], s: &[u8]) {
    let (mut dc, mut sc) = (d.chunks_exact_mut(BLOCK), s.chunks_exact(BLOCK));
    for (d, s) in (&mut dc).zip(&mut sc) {
        let (d, s): (&mut [u8; BLOCK], &[u8; BLOCK]) = (d.try_into().unwrap(), s.try_into().unwrap());
        let (mut all, mut any) = (255, 0);
        for i in 0..BLOCK / 4 {
            all &= s[i * 4 + 3];
            any |= s[i * 4 + 3];
        }
        if all == 255 {
            *d = *s;
        } else if any != 0 {
            let mut keep = [0u16; BLOCK];
            for i in 0..BLOCK {
                keep[i] = 255 - s[i | 3] as u16;
            }
            for i in 0..BLOCK {
                let v = d[i] as u16 * keep[i] + 128;
                d[i] = s[i].wrapping_add(((v + (v >> 8)) >> 8) as u8);
            }
        }
    }
    for (d, s) in dc.into_remainder().chunks_exact_mut(4).zip(sc.remainder().chunks_exact(4)) {
        let keep = 255 - s[3] as u16;
        for i in 0..4 {
            let v = d[i] as u16 * keep + 128;
            d[i] = s[i].wrapping_add(((v + (v >> 8)) >> 8) as u8);
        }
    }
}

/// Lays one colour, premultiplied, on pixels as far as they are covered.
pub(super) fn tint(d: &mut [u8], color: [u8; 4], cover: &[u8]) {
    const N: usize = BLOCK / 4;
    let part = |d: &mut [u8], cover: &[u8]| {
        for (d, c) in d.chunks_exact_mut(4).zip(cover) {
            let c = *c as u32;
            let keep = 255 * 255 - color[3] as u32 * c;
            for i in 0..4 {
                d[i] = ((color[i] as u32 * c * 255 + d[i] as u32 * keep + 32512) / 65025) as u8;
            }
        }
    };
    let (mut dc, mut cc) = (d.chunks_exact_mut(BLOCK), cover.chunks_exact(N));
    for (d, c) in (&mut dc).zip(&mut cc) {
        let c: &[u8; N] = c.try_into().unwrap();
        if color[3] == 255 && *c == [255; N] {
            d.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&color));
        } else if *c != [0; N] {
            part(d, c);
        }
    }
    part(dc.into_remainder(), cc.remainder());
}

/// Lays pixels on others as far as they are covered.
pub(super) fn covered(d: &mut [u8], s: &mut [u8], cover: &[u8]) {
    cut(s, cover);
    over(d, s);
}

fn over_faint(d: &mut [u8], s: &[u8], o: u32) {
    for (d, s) in d.chunks_exact_mut(4).zip(s.chunks_exact(4)) {
        if s[3] == 0 {
            continue;
        }
        let keep = 255 * 255 - s[3] as u32 * o;
        for i in 0..4 {
            d[i] = ((s[i] as u32 * o * 255 + d[i] as u32 * keep + 32512) / 65025) as u8;
        }
    }
}

const LANES: usize = 8;
type Lane = [f32; LANES];

/// `f` gets source and backdrop, each with its opacity, and gives what they add to one another
/// where both are.
#[inline(always)]
fn mixed(d: &mut [u8], s: &[u8], opacity: f32, f: impl Fn(f32, f32, f32, f32) -> f32 + Copy) {
    const N: usize = LANES * 4;
    let k = opacity / 255.0;
    let block = |d: &mut [u8; N], s: &[u8; N]| {
        if (0..LANES).all(|i| s[i * 4 + 3] == 0) {
            return;
        }
        let mut sa: Lane = [0.0; LANES];
        let mut da: Lane = [0.0; LANES];
        for i in 0..LANES {
            sa[i] = s[i * 4 + 3] as f32 * k;
            da[i] = d[i * 4 + 3] as f32 / 255.0;
        }
        for c in 0..3 {
            let mut out: Lane = [0.0; LANES];
            let (mut a, mut b): (Lane, Lane) = ([0.0; LANES], [0.0; LANES]);
            for i in 0..LANES {
                a[i] = s[i * 4 + c] as f32 * k;
                b[i] = d[i * 4 + c] as f32 / 255.0;
            }
            for i in 0..LANES {
                out[i] = (a[i] * (1.0 - da[i]) + b[i] * (1.0 - sa[i]) + f(a[i], sa[i], b[i], da[i])) * 255.0 + 0.5;
            }
            for i in 0..LANES {
                d[i * 4 + c] = out[i].clamp(0.0, 255.0) as u8;
            }
        }
        for i in 0..LANES {
            d[i * 4 + 3] = ((sa[i] + da[i] * (1.0 - sa[i])) * 255.0 + 0.5) as u8;
        }
    };
    let (mut dc, mut sc) = (d.chunks_exact_mut(N), s.chunks_exact(N));
    for (d, s) in (&mut dc).zip(&mut sc) {
        block(d.try_into().unwrap(), s.try_into().unwrap());
    }
    let (d, s) = (dc.into_remainder(), sc.remainder());
    if !d.is_empty() {
        let (mut db, mut sb) = ([0; N], [0; N]);
        db[..d.len()].copy_from_slice(d);
        sb[..s.len()].copy_from_slice(s);
        block(&mut db, &sb);
        d.copy_from_slice(&db[..d.len()]);
    }
}

/// The formula of the compositing standard, for premultiplied colours.
#[inline(always)]
fn soft_light(s: f32, sa: f32, d: f32, da: f32) -> f32 {
    let m = if da > 0.0 { d / da } else { 0.0 };
    let (lean, m4) = (2.0 * s - sa, 4.0 * m);
    let darker = d * (sa + lean * (1.0 - m));
    let low = (m4 * m4 + m4) * (m - 1.0) + 7.0 * m;
    let high = m.max(0.0).sqrt() - m;
    let lighter = d * sa + da * lean * if 4.0 * d <= da { low } else { high };
    if lean <= 0.0 { darker } else { lighter }
}

#[inline(always)]
fn overlay(s: f32, sa: f32, d: f32, da: f32) -> f32 {
    if 2.0 * d <= da { 2.0 * s * d } else { sa * da - 2.0 * (da - d) * (sa - s) }
}

/// From premultiplied colours to plain ones.
pub(crate) fn strengthen(pixels: &mut [u8]) {
    for p in pixels.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a != 0 && a != 255 {
            p[..3].iter_mut().for_each(|c| *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8);
        }
    }
}

/// Keeps `mask` / 255 of every pixel.
pub(crate) fn cut(pixels: &mut [u8], mask: &[u8]) {
    let (mut pc, mut mc) = (pixels.chunks_exact_mut(BLOCK), mask.chunks_exact(BLOCK / 4));
    let keep = |p: &mut [u8], m: &[u8]| {
        for (p, m) in p.chunks_exact_mut(4).zip(m) {
            for c in p {
                let v = *c as u16 * *m as u16 + 128;
                *c = ((v + (v >> 8)) >> 8) as u8;
            }
        }
    };
    for (p, m) in (&mut pc).zip(&mut mc) {
        if m.iter().all(|m| *m == 255) {
            continue;
        }
        if m.iter().all(|m| *m == 0) {
            p.fill(0);
            continue;
        }
        keep(p, m);
    }
    keep(pc.into_remainder(), mc.remainder());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mode against tiny-skia, whose results the look of designs was made with.
    #[test]
    fn modes_match_the_general_way() {
        let (w, h) = (256, 64);
        let area = Area::sized(0, 0, w, h);
        let mut rng = tabard_core::Rng::new(5);
        let mut noise = || {
            let mut p = Pixmap::new(w as u32, h as u32).unwrap();
            for (i, p) in p.data_mut().chunks_exact_mut(4).enumerate() {
                let a = match i / 40 % 3 { 0 => 255, 1 => 0, _ => rng.range(0.0, 255.9) as u8 };
                (0..3).for_each(|c| p[c] = (rng.range(0.0, 1.0) * a as f64) as u8);
                p[3] = a;
            }
            p
        };
        for mode in [Mode::Over, Mode::SoftLight, Mode::Overlay] {
            for opacity in [1.0, 0.45] {
                let (below, top) = (noise(), noise());
                let (mut a, mut b) = (below.clone(), below);
                lay(&mut a, area, &top, area, area, opacity, mode);
                general(b.data_mut(), area, top.data(), area, area, opacity, mode.general());
                let most = a.data().iter().zip(b.data()).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
                assert!(most <= 2, "{mode:?} at {opacity}: {most}");
            }
        }
    }
}
