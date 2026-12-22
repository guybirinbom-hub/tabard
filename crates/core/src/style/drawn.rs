//! Chalk, charcoal, pencil and brush: styles in which the hand and the paper show.
//!
//! Fields are filled with open strokes and figures are worked solid, with bare ground left around
//! them, so that a figure stands out whatever colour it lies on.

use super::effects::BOARD;
use super::fx::{Fx, In};
use super::paint::{Swatch, Tile};
use super::plate::{contoured, SOLID};
use super::{tint, Env};
use crate::color::Rgb;
use crate::svg::num;
use crate::util::Rng;

/// Toned paper for charcoal.
pub const KRAFT: Rgb = Rgb::hex(0xd5c6aa);
pub const GRAPHITE: Rgb = Rgb::hex(0x34353a);
pub const SKETCH_PAPER: Rgb = Rgb::hex(0xf7f3ea);
pub const SUMI: Rgb = Rgb::hex(0x15161a);

/// Strokes of a hand going to and fro: `cover` is the width of a stroke relative to their distance.
pub fn strokes(s: &Swatch, ground: Rgb, c: Rgb, gap: f64, cover: f64, turn: f64) -> Tile {
    const ROWS: usize = 16;
    let gap = s.at_least(gap, 2.6);
    let (w, h) = (26.0 * gap, ROWS as f64 * gap);
    let mut rng = Rng::new(s.seed as u64 ^ 0x51);
    let mut widths = [String::new(), String::new(), String::new()];
    for row in 0..ROWS {
        let mut x = rng.range(0.0, 0.4) * w;
        let end = x + w;
        while x < end - 2.0 * gap {
            let len = (rng.range(0.35, 0.8) * w).min(end - x - gap);
            let (y, lean, bow) = (gap * (row as f64 + rng.range(0.3, 0.7)), gap * rng.range(-0.5, 0.5), gap * rng.range(-0.3, 0.3));
            // Repeated past the edges, because strokes cross from one tile to the next.
            for (dx, dy) in [(0.0, 0.0), (-w, 0.0), (0.0, h), (-w, h), (0.0, -h), (-w, -h)] {
                widths[pen(row, len)].push_str(&format!(
                    "M{} {}q{} {} {} {}", num(x + dx), num(y + dy), num(len / 2.0), num(lean / 2.0 + bow), num(len), num(lean)
                ));
            }
            x += len + gap * rng.range(0.9, 1.8);
        }
    }
    let art = widths.iter().zip([0.8, 1.0, 1.25]).filter(|(p, _)| !p.is_empty()).map(|(p, k)| {
        format!("<path d=\"{p}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>", num(gap * cover * k))
    });
    Tile { w, h, turn, ground, art: art.collect() }
}

/// Which of three widths a stroke gets.
fn pen(row: usize, len: f64) -> usize {
    (row * 7 + len as usize) % 3
}

/// Chalk rubbed over the board in open strokes; white is laid on thinnest, or it would blind.
pub fn chalk_field(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    let dark = tint::grey(s.raw) < 0.16;
    let cover = if dark { 0.3 } else if s.metal { 0.5 } else { 0.92 };
    strokes(s, BOARD, if dark { s.c.lighten(0.1) } else { s.c }, 13.0, cover * (0.85 + 0.3 * s.k), -48.0)
}

pub fn charcoal_field(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    let g = tint::grey(s.raw);
    match g {
        // Heightened with white chalk.
        g if g > 0.8 => strokes(s, KRAFT, Rgb::hex(0xf5efe2), 14.0, 0.62, -40.0),
        g if g > 0.5 => strokes(s, KRAFT, Rgb::hex(0x8d8174), 15.0, 0.42, -40.0),
        g if g > 0.16 => strokes(s, Rgb::hex(0x655b52), Rgb::hex(0x2a2522), 14.0, 0.8, if g > 0.28 { -40.0 } else { 38.0 }),
        _ => strokes(s, Rgb::hex(0x2c2724), Rgb::hex(0x14110f), 14.0, 0.8, -40.0),
    }
}

/// Shading laid in one slant, twice over for dark colours; blues and greens lean the other way.
pub fn pencil_field(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    let g = tint::grey(s.raw);
    let (h, _, _) = s.raw.to_hsl();
    let turn = if tint::chroma(s.raw) > 0.2 && (75.0..260.0).contains(&h) { 32.0 } else { -52.0 };
    let shade = |t: f64| SKETCH_PAPER.mix(GRAPHITE, t);
    match g {
        g if g > 0.8 => Tile::NONE,
        g if g > 0.5 => strokes(s, shade(0.07), shade(0.36), 11.0, 0.42, turn),
        g if g > 0.16 => strokes(s, shade(0.42), shade(0.82), 9.0, 0.6, turn),
        _ => strokes(s, shade(0.72), shade(1.0), 9.0, 0.8, turn),
    }
}

/// Leaves bare board around a figure.
pub fn chalk_figure(fx: &mut Fx, e: &Env) {
    let gap = fx.grow(In::Alpha, e.at_least(7.0, 1.3));
    let gap = fx.stain(gap, BOARD.darken(0.25), SOLID);
    let lit = fx.blur(In::Alpha, 9.0);
    // Pressed harder along the edge, thinner in the middle.
    let thin = fx.stain(lit, BOARD, [0.0, 0.0, 0.0, 0.3, -0.12]);
    let thin = fx.comp("in", thin, In::Alpha);
    fx.merge(&[gap, In::Source, thin]);
}

/// The grain of a surface that takes colour only on its ridges. `cover` 0..1 is the share taken.
fn tooth(fx: &mut Fx, art: In, size: f64, cover: f64) -> In {
    let n = fx.noise(size, size, 2);
    let kept = fx.stain(n, Rgb::BLACK, [-9.0, 0.0, 0.0, 0.0, 9.0 * (0.36 + 0.3 * cover) + 0.5]);
    fx.comp("in", art, kept)
}

/// Dust on a board: every stroke crumbles, and some of it stays where a cloth has wiped.
pub fn chalk_dust(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.016, 0.016, 2);
    let art = fx.displace(In::Source, n, 7.0 + 5.0 * e.k);
    let grain = tooth(fx, art, 0.16, 0.95 - 0.3 * e.k);
    let board = fx.stain(art, BOARD, SOLID);
    let faint = fx.matrix(art, super::texture::dimmed(0.62));
    fx.merge(&[board, faint, grain]);
}

/// The same for things outside the field, which lie directly on the board.
pub fn chalk_loose(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.016, 0.016, 2);
    let art = fx.displace(In::Source, n, 6.0);
    let grain = tooth(fx, art, 0.16, 0.95 - 0.3 * e.k);
    let faint = fx.matrix(art, super::texture::dimmed(0.65));
    let under = fx.stain(art, BOARD, SOLID);
    fx.merge(&[under, faint, grain]);
}

/// Heavy contour with a smudge around it.
pub fn charcoal_figure(fx: &mut Fx, e: &Env) {
    let smudge = fx.blur(In::Alpha, 13.0);
    let smudge = fx.offset(smudge, 6.0, 8.0);
    let smudge = fx.stain(smudge, Rgb::hex(0x241f1c), [0.0, 0.0, 0.0, 0.6 + 0.3 * e.k, 0.0]);
    let art = super::plate::modelled(fx, 15.0, 0.34);
    let art = contoured(fx, e, art, (Rgb::hex(0x12100f), 5.0), (Rgb::hex(0xe9dfcb), 2.6));
    fx.merge(&[smudge, art]);
}

/// Broken by the ribs of laid paper.
pub fn charcoal_grain(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.05, 0.05, 2);
    let art = fx.displace(In::Source, n, 7.0 + 5.0 * e.k);
    let grain = tooth(fx, art, 0.15, 0.92 - 0.24 * e.k);
    let paper = fx.stain(art, KRAFT, SOLID);
    let smear = fx.blur(art, 1.6);
    let smear = fx.matrix(smear, super::texture::dimmed(0.72));
    let smear = fx.comp("in", smear, art);
    fx.merge(&[paper, smear, grain]);
}

pub fn charcoal_loose(fx: &mut Fx, e: &Env) {
    charcoal_figure(fx, e);
}

/// Shaded with the side of the lead and drawn around twice.
pub fn pencil_figure(fx: &mut Fx, e: &Env) {
    let art = super::plate::modelled(fx, 13.0, 0.24 + 0.2 * e.k);
    contoured(fx, e, art, (GRAPHITE, 2.8), (SKETCH_PAPER, 3.0));
}

pub fn pencil_loose(fx: &mut Fx, e: &Env) {
    let art = super::plate::modelled(fx, 13.0, 0.35);
    let art = contoured(fx, e, art, (GRAPHITE, 2.4), (SKETCH_PAPER, 0.0));
    let grain = tooth(fx, art, 0.25, 0.85);
    let faint = fx.matrix(art, super::texture::dimmed(0.6));
    let paper = fx.stain(art, SKETCH_PAPER, SOLID);
    fx.merge(&[paper, faint, grain]);
}

/// Graphite on the tooth of the paper, over lines searched for twice.
pub fn pencil_lines(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.012, 0.012, 2);
    let one = fx.displace(In::Source, n, 5.0 + 5.0 * e.k);
    let m = fx.noise(0.02, 0.02, 2);
    let two = fx.displace(In::Source, m, 6.0 + 7.0 * e.k);
    let art = fx.blend("darken", one, two);
    let art = fx.arith(one, art, [0.0, 0.45, 0.55, 0.0]);
    let grain = tooth(fx, art, 0.3, 0.9 - 0.25 * e.k);
    let paper = fx.stain(art, SKETCH_PAPER, SOLID);
    let faint = fx.matrix(art, super::texture::dimmed(0.62));
    fx.merge(&[paper, faint, grain]);
}

/// A loaded brush: the contour swells where the hand slows down, and ink runs into wet paper.
pub fn brushed(fx: &mut Fx, e: &Env) {
    let wash = super::plate::modelled(fx, 24.0, 0.18);
    let n = fx.noise(0.02, 0.02, 2);
    let edge = fx.grow(In::Alpha, e.at_least(1.6, 0.4));
    let heavy = fx.offset(edge, 4.0, 5.0);
    let line = fx.merge(&[edge, heavy]);
    // Swelling and thinning of the stroke.
    let line = fx.displace(line, n, 9.0 + 5.0 * e.k);
    let line = fx.stain(line, SUMI, SOLID);
    let bleed = fx.shadow(line, 5.0, 1.0, 2.0, SUMI, 0.32);
    let light = fx.grow(line, 5.0);
    let light = fx.blur(light, 2.0);
    let light = fx.stain(light, Rgb::hex(0xf8f4ea), [0.0, 0.0, 0.0, 0.85, 0.0]);
    fx.merge(&[light, bleed, line, wash]);
}
