//! Prints, pottery, needlework and screens: styles that borrow the hand of a particular craft.

use super::drawn::strokes;
use super::fx::{Fx, In};
use super::paint::{diaper_tile, Swatch, Tile, MOTIFS};
use super::plate::{self, contoured, engraved_with, modelled, petra_sancta, Plate, LINO, SOLID};
use super::texture::{self, bumps, dimmed, surface, CREAM};
use super::{shading, tint, Env};
use crate::color::{Rgb, Tincture};
use crate::geom::Geom;
use crate::render::Ctx;
use crate::svg::{d, num};

// Linocut in colours

/// Dark tinctures are cut out of the black block, light ones printed solid with a few stray ridges
/// that the gouge left standing.
pub fn lino(s: &Swatch) -> Tile {
    let turn = petra_sancta(s.tincture).map_or(-20.0, |r| r[0].0 - 8.0);
    match (s.charge, tint::grey(s.raw)) {
        (true, _) => Tile::NONE,
        (_, g) if g > 0.5 => strokes(s, s.c, s.c.mix(LINO.ink, 0.85), 58.0, 0.07 + 0.08 * s.k, turn),
        _ => strokes(s, LINO.ink, s.c, LINO.gap, 0.86 - 0.24 * s.k, turn),
    }
}

pub fn lino_figure(fx: &mut Fx, e: &Env) {
    contoured(fx, e, In::Source, (LINO.ink, 9.0), (LINO.paper, 6.0));
}

/// Two passes through the press, edges a little ragged, ink a little thin.
pub fn lino_print(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.04, 0.04, 2);
    let art = fx.displace(In::Source, n, 4.0 + 6.0 * e.k);
    let grain = fx.noise(0.15, 0.15, 3);
    let miss = fx.stain(grain, LINO.paper, [7.0, 0.0, 0.0, 0.0, -4.9 + 0.5 * e.k]);
    let miss = fx.comp("in", miss, art);
    let miss = fx.matrix(miss, dimmed(0.8));
    fx.merge(&[art, miss]);
}

pub fn lino_loose(fx: &mut Fx, e: &Env) {
    contoured(fx, e, In::Source, (LINO.ink, 4.0), (LINO.paper, 0.0));
}

// Art nouveau

/// Large languid scrolls, tone on tone.
pub fn whiplash(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    let light = tint::bright(s.c, 0.16 + 0.2 * s.k);
    let line = if s.metal { tint::deep(s.c, 0.16 + 0.16 * s.k) } else { light };
    larger(diaper_tile(s.c, &MOTIFS[if s.ordinary { 0 } else { 3 }], 3.0, &[(line, 0.0)]), 1.75)
}

fn larger(t: Tile, by: f64) -> Tile {
    Tile { w: t.w * by, h: t.h * by, art: format!("<g transform=\"scale({by})\">{}</g>", t.art), ..t }
}

/// The heavy outline of a poster lithograph, with a gold line outside it.
pub fn poster_figure(fx: &mut Fx, e: &Env) {
    let art = modelled(fx, 22.0, 0.1 + 0.2 * e.k);
    contoured(fx, e, art, (Rgb::hex(0x35241a), 6.0), (Rgb::hex(0xe0bd72), 4.2));
}

pub fn poster_loose(fx: &mut Fx, e: &Env) {
    let art = modelled(fx, 22.0, 0.15);
    contoured(fx, e, art, (Rgb::hex(0x35241a), 3.0), (CREAM, 0.0));
}

pub fn lithograph(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let warm = Rgb::hex(0xf6dca0);
    shading::radial(ctx, geom, (0.5, 0.42), 0.7, &[(0.0, warm, 0.16 + 0.2 * e.k), (0.6, warm, 0.06), (1.0, Rgb::hex(0x3a2412), 0.2 + 0.2 * e.k)])
        + &surface(ctx, geom, "litho", |fx| {
            let n = fx.noise(0.3, 0.3, 2);
            fx.specks(n, Rgb::hex(0x4a3018), CREAM, 0.2 + 0.2 * e.k);
        })
}

// Black book of hours

/// Gold and silver vine on dyed black vellum.
pub fn night_vine(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    let night = Rgb::hex(0x0d0b10);
    let gold = Rgb::hex(0xc99a3f);
    let (ground, vine) = match s.tincture {
        Tincture::Argent => (Rgb::hex(0x34343a), Rgb::hex(0xd5d6da)),
        Tincture::Or | Tincture::Buff => (Rgb::hex(0x3c2a0c), Rgb::hex(0xe0b04e)),
        Tincture::Sable => (night, gold),
        _ => (s.raw.mix(night, 0.42), gold.mix(s.raw, 0.12)),
    };
    let vine = ground.mix(vine, 0.35 + 0.5 * s.k);
    larger(diaper_tile(ground, &MOTIFS[if s.ordinary { 1 } else { 2 }], 1.7, &[(ground.darken(0.5), 1.6), (vine, 0.0)]), 1.25)
}

/// Burnished leaf with a gold line around everything that is not gold itself.
pub fn gilt_figure(fx: &mut Fx, e: &Env) {
    let h = fx.height(0.35, 4.0);
    let lit = fx.relief(In::Source, h, 6.0, 0.7 + 0.5 * e.k);
    let lit = fx.shine(lit, h, 7.0, 26.0, 0.5 + 0.7 * e.k, Rgb::hex(0xfff3c8));
    let lit = fx.comp("in", lit, In::Alpha);
    contoured(fx, e, lit, (Rgb::hex(0xe2b75c), 1.8), (Rgb::hex(0x0a080c), 7.0));
}

pub fn gilt_loose(fx: &mut Fx, e: &Env) {
    let h = fx.height(0.35, 4.0);
    let lit = fx.relief(In::Source, h, 6.0, 0.7 + 0.4 * e.k);
    let lit = fx.shine(lit, h, 7.0, 26.0, 0.4 + 0.5 * e.k, Rgb::hex(0xfff3c8));
    let lit = fx.comp("in", lit, In::Alpha);
    contoured(fx, e, lit, (Rgb::hex(0xa87c34), 1.2), (CREAM, 0.0));
}

pub fn black_vellum(ctx: &mut Ctx, page: &Geom, e: &Env) -> String {
    surface(ctx, page, "black-vellum", |fx| {
        let n = fx.noise(0.005, 0.005, 4);
        let c = fx.specks(n, Rgb::BLACK, Rgb::hex(0x6b5a4a), 0.2 + 0.2 * e.k);
        let m = fx.noise(0.12, 0.12, 3);
        let b = bumps(fx, m, 2.0, 0.25);
        fx.merge(&[c, b]);
    })
}

// Blind embossing

/// Ruled grooves without ink, in the direction that stands for the tincture.
pub fn blind_hatch(s: &Swatch) -> Tile {
    let rule = match s.tincture {
        Tincture::Argent => None,
        t => Some(petra_sancta(t).map_or(-45.0, |r| r[0].0)),
    };
    let (Some(turn), false) = (rule, s.charge) else { return Tile::NONE };
    let g = s.at_least(15.0, 3.0);
    let dark = Rgb::hex(0x6a6456);
    let groove = |y: f64, c: Rgb, o: f64| {
        format!("<path d=\"M-3 {y}H{}\" stroke=\"{c}\" stroke-opacity=\"{}\" stroke-width=\"{}\"/>", num(g + 3.0), num(o), num(0.34 * g), y = num(y))
    };
    let t = if s.metal { 0.5 } else { 1.0 } * (0.6 + 0.7 * s.k);
    Tile { w: g, h: g, turn, ground: s.c, art: groove(0.36 * g, dark, 0.3 * t) + &groove(0.7 * g, Rgb::WHITE, 0.9 * t) }
}

/// Paper pressed up from behind: broad soft slopes, crisp edges, no colour at all.
pub fn embossed(fx: &mut Fx, e: &Env) {
    let k = 0.7 + 0.8 * e.k;
    let edge = fx.height(0.5, e.at_least(2.2, 0.5));
    let lit = fx.relief(In::Source, edge, 6.5, k);
    let body = fx.blur(In::Alpha, 11.0);
    let lit = fx.relief(lit, body, 11.0, 0.55 * k);
    let lit = fx.comp("in", lit, In::Alpha);
    let foot = fx.shadow(In::Alpha, 2.2, 2.0, 3.0, Rgb::hex(0x4a4438), 0.55);
    let far = fx.shadow(In::Alpha, 10.0, 6.0, 9.0, Rgb::hex(0x4a4438), 0.45);
    let glint = fx.shadow(In::Alpha, 1.6, -2.6, -3.0, Rgb::WHITE, 0.95);
    fx.merge(&[far, glint, foot, lit]);
}

pub fn cotton_paper(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    surface(ctx, geom, "cotton", |fx| {
        let n = fx.noise(0.06, 0.06, 4);
        bumps(fx, n, 3.0, 0.2 + 0.25 * e.k);
    }) + &shading::fall(ctx, geom, 0.1, 0.16)
}

pub fn pressed_in(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    cotton_paper(ctx, geom, e) + &shading::edge(ctx, geom, Rgb::hex(0x4a4438), 16.0, 11.0, 0.5 + 0.3 * e.k, (6.0, 8.0))
}

// Ukiyo-e

/// Overlapping waves, a shade away from the ground.
pub fn sea_waves(s: &Swatch) -> Tile {
    if s.charge || s.tincture == Tincture::Argent {
        return Tile::NONE;
    }
    let (w, h) = (s.at_least(92.0, 20.0), 0.5 * s.at_least(92.0, 20.0));
    let c = if s.metal { tint::deep(s.c, 0.1 + 0.16 * s.k) } else { s.c.mix(Rgb::hex(0xf3e7cd), 0.12 + 0.2 * s.k) };
    let mut art = String::new();
    // Lower rows cover the feet of the ones above.
    for (x, y) in [(0.0, 0.5), (1.0, 0.5), (0.5, 1.0), (0.0, 1.5), (1.0, 1.5)] {
        for (i, r) in [0.5, 0.35, 0.2].into_iter().enumerate() {
            art.push_str(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\" stroke=\"{c}\" stroke-width=\"{}\"/>",
                num(x * w), num(y * h), num(r * w), if i == 0 { s.c.css() } else { "none".into() }, num(0.03 * w)
            ));
        }
    }
    Tile { w, h, turn: 0.0, ground: s.c, art }
}

/// Key block line, cut after a brush drawing.
pub fn key_block(fx: &mut Fx, e: &Env) {
    let art = contoured(fx, e, In::Source, (Rgb::hex(0x1b2233), 3.6), (Rgb::hex(0xf0e6cf), 3.0));
    let n = fx.noise(0.02, 0.02, 2);
    fx.displace(art, n, 3.0 + 4.0 * e.k);
}

/// Bokashi: colour wiped by hand from dark to nothing, over the grain of a cherry block.
pub fn bokashi(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let blue = Rgb::hex(0x17304f);
    let dusk = Rgb::hex(0xd9795a);
    let wipe = shading::linear(ctx, geom, (0.5, 0.0), (0.5, 1.0), &[
        (0.0, blue, 0.5 + 0.4 * e.k), (0.09, blue, 0.35 + 0.2 * e.k), (0.27, blue, 0.0), (0.7, dusk, 0.0), (1.0, dusk, 0.3 + 0.35 * e.k),
    ]);
    wipe + &surface(ctx, geom, "cherry", |fx| {
        let n = fx.noise(0.004, 0.09, 3);
        let g = fx.specks(n, Rgb::hex(0x3a2a20), CREAM, 0.16 + 0.24 * e.k);
        let m = fx.noise(0.25, 0.25, 2);
        let b = fx.specks(m, Rgb::hex(0x3a2a20), CREAM, 0.16);
        fx.merge(&[g, b]);
    })
}

// Medieval roll of arms

/// Drawn once with a quill, by someone with a hundred more shields to do.
pub fn quill(fx: &mut Fx, e: &Env) {
    let art = contoured(fx, e, In::Source, (Rgb::hex(0x2b1a10), 3.4), (CREAM, 0.0));
    let n = fx.noise(0.011, 0.011, 2);
    fx.displace(art, n, 9.0 + 14.0 * e.k);
}

/// Pigment brushed on unevenly: streaks, thin spots and a shaky edge.
pub fn body_colour(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.009, 0.009, 2);
    let art = fx.displace(In::Source, n, 9.0 + 15.0 * e.k);
    let streak = fx.noise(0.014, 0.05, 3);
    let thick = fx.specks(streak, Rgb::hex(0x24140a), Rgb::hex(0xf3e2bb), 0.26 + 0.3 * e.k);
    let flakes = fx.noise(0.03, 0.03, 4);
    let bare = fx.stain(flakes, Rgb::hex(0xe9dab6), [9.0, 0.0, 0.0, 0.0, -7.0 + 0.8 * e.k]);
    let on = fx.merge(&[art, thick, bare]);
    fx.comp("in", on, art);
}

/// Sheet of a roll: vellum with pricked and ruled guide lines.
pub fn ruled_vellum(ctx: &mut Ctx, page: &Geom, e: &Env) -> String {
    let (r, u) = (page.rect, page.unit / 1000.0);
    let mut lines = String::new();
    for t in [0.045, 0.955] {
        lines.push_str(&format!("M{} {}H{}M{} {}V{}", num(r.x0), num(r.y0 + t * r.height()), num(r.x1), num(r.x0 + t * r.width()), num(r.y0), num(r.y1)));
    }
    super::effects::old_page(ctx, page, e)
        + &format!("<path d=\"{lines}\" fill=\"none\" stroke=\"#9c5a3c\" stroke-opacity=\"{}\" stroke-width=\"{}\"/>", num(0.3 + 0.3 * e.k), num(1.6 * u))
}

// Greek vase

pub fn glaze_figure(fx: &mut Fx, e: &Env) {
    contoured(fx, e, In::Source, (Rgb::hex(0x1a1210), 4.6), (Rgb::hex(0xcf7f45), 3.4));
}

pub fn glaze_loose(fx: &mut Fx, e: &Env) {
    contoured(fx, e, In::Source, (Rgb::hex(0x1a1210), 2.8), (CREAM, 0.0));
}

/// Turned on a wheel, fired, and dug up again.
pub fn fired_clay(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let turned = surface(ctx, geom, "clay", |fx| {
        let n = fx.noise(0.0022, 0.07, 3);
        let ridges = fx.specks(n, Rgb::hex(0x2a120a), CREAM, 0.12 + 0.18 * e.k);
        let m = fx.noise(0.008, 0.008, 5);
        let fire = fx.specks(m, Rgb::hex(0x2a120a), Rgb::hex(0xf0a868), 0.2 + 0.28 * e.k);
        let g = fx.noise(0.15, 0.15, 2);
        let chips = fx.stain(g, Rgb::hex(0xc8743c), [8.0, 0.0, 0.0, 0.0, -5.9 + 0.5 * e.k]);
        fx.merge(&[ridges, fire, chips]);
    });
    turned + &shading::curved(ctx, geom, 0.14 + 0.2 * e.k) + &texture::cracks(ctx, geom, 0.05 + 0.12 * e.k)
}

// Banknote

const NOTE: Plate = Plate { ink: Rgb::hex(0x1d3530), paper: Rgb::hex(0xf3f1e4), gap: 9.0, least: 3.0 };

/// Engine-turned waves in the colour of the tincture.
pub fn guilloche(s: &Swatch) -> Tile {
    if s.charge {
        return engraved_with(s, &NOTE);
    }
    let gap = s.at_least(13.0, 3.6);
    let ink = if tint::chroma(s.raw) < 0.2 && s.metal { Rgb::hex(0x8fa39a) } else if s.metal { tint::deep(s.raw, 0.16) } else { s.raw.lighten(0.08) };
    let ground = NOTE.paper.mix(ink, if s.metal { 0.16 } else { 0.3 });
    const WAVES: usize = 8;
    let (w, h) = (WAVES as f64 * 2.0 * gap, WAVES as f64 * gap);
    let mut art = String::new();
    // Two sets of waves whose crests drift apart make the shimmering net of lathe work.
    for (set, (swing, width)) in [(2.1, 0.4), (-2.1, 0.26)].into_iter().enumerate() {
        let mut p = String::new();
        for row in -2..=(WAVES as i32 + 2) {
            let y = gap * row as f64;
            let (q, a) = (w / 4.0, swing * gap * if (row + set as i32) % 2 == 0 { 1.0 } else { 0.72 });
            p.push_str(&format!("M{0} {1}q{2} {3} {4} 0t{4} 0t{4} 0t{4} 0", num(-q * 2.0), num(y), num(q), num(a), num(2.0 * q)));
        }
        art.push_str(&format!("<path d=\"{p}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"{}\"/>", num(width * gap * (0.7 + 0.6 * s.k))));
    }
    let turn = petra_sancta(s.tincture).map_or(20.0, |r| r[0].0);
    Tile { w, h, turn, ground, art }
}

pub fn portrait(fx: &mut Fx, e: &Env) {
    let art = modelled(fx, 14.0, 0.8 + 0.4 * e.k);
    let art = plate::cut(fx, e, art, &NOTE, 0.0);
    let ring = fx.grow(In::Alpha, e.at_least(8.0, 1.6));
    let ring = fx.stain(ring, NOTE.paper, SOLID);
    let line = fx.grow(In::Alpha, e.at_least(2.0, 0.7));
    let line = fx.stain(line, NOTE.ink, SOLID);
    fx.merge(&[ring, line, art]);
}

pub fn portrait_loose(fx: &mut Fx, e: &Env) {
    let art = modelled(fx, 14.0, 0.8);
    let art = contoured(fx, e, art, (NOTE.ink, 2.2), (NOTE.paper, 0.0));
    plate::cut(fx, e, art, &NOTE, 0.0);
}

/// Security thread, and rosettes of fine line in the paper.
pub fn rosette_page(ctx: &mut Ctx, page: &Geom, e: &Env) -> String {
    let (r, u) = (page.rect, page.unit / 1000.0);
    let mut out = String::new();
    for (cx, cy, size) in [(0.0, 1.0, 330.0), (1.0, 0.0, 330.0)] {
        let mut p = String::new();
        for i in 0..36 {
            p.push_str(&format!("<ellipse rx=\"{0}\" ry=\"{1}\" transform=\"rotate({2})\"/>", num(size * u), num(size * 0.42 * u), i * 5));
        }
        out.push_str(&format!(
            "<g transform=\"translate({} {})\" fill=\"none\" stroke=\"#5d8a74\" stroke-opacity=\"{}\" stroke-width=\"{}\">{p}</g>",
            num(r.x0 + cx * r.width()), num(r.y0 + cy * r.height()), num(0.3 + 0.35 * e.k), num(1.5 * u)
        ));
    }
    out + &super::effects::faint_paper(ctx, page, e)
}

// Pixels and stitches

/// Side of a cell and of one pixel. Cells are a whole, even number of pixels when the size of the
/// picture is known, because renderers grow a dot by whole pixels.
fn cell(fx: &Fx, e: &Env) -> (f64, f64) {
    let px = 1.0 / (fx.unit() * e.density);
    let half = (e.cell / px / 2.0).round().clamp(1.0, 60.0);
    (2.0 * half * px, px)
}

/// One colour per cell, everything else dropped. Colours come from the middle of each cell.
fn samples(fx: &mut Fx, src: In, cell: f64, px: f64) -> In {
    let dots = fx.lattice(cell, px);
    fx.comp("in", src, dots)
}

/// Sixteen-bit sprite.
pub fn pixels(fx: &mut Fx, e: &Env) {
    // Mixing a little across each cell keeps fine detail from turning into stray dots.
    let mixed = fx.blur(In::Source, 0.22 * e.cell);
    sprite(fx, e, mixed);
}

/// Lettering of [`pixels`]. The thinnest strokes get at least one row.
pub fn pixel_letters(fx: &mut Fx, e: &Env) {
    let bold = fx.grow(In::Source, 0.16 * e.cell);
    sprite(fx, e, bold);
}

fn sprite(fx: &mut Fx, e: &Env, art: In) {
    let (cell, px) = cell(fx, e);
    let solid = fx.harden(art, 3.0, -0.6);
    let dots = samples(fx, solid, cell, px);
    let r = cell / 2.0;
    let art = fx.grow(dots, r);
    fx.harden(art, 60.0, -20.0);
}

/// Every cell becomes one cross of two threads on linen; plain squares where crosses are too small.
pub fn stitches(fx: &mut Fx, e: &Env) {
    let mixed = fx.blur(In::Source, 0.22 * e.cell);
    if e.pixels(e.cell) < 3.0 { sprite(fx, e, mixed) } else { crosses(fx, e, mixed) }
}

/// Lettering of [`stitches`], worked over single threads: plain squares where crosses are too small.
pub fn stitched_letters(fx: &mut Fx, e: &Env) {
    let bold = fx.grow(In::Source, 0.16 * e.cell);
    if e.pixels(e.cell) < 5.0 { sprite(fx, e, bold) } else { crosses(fx, e, bold) }
}

fn crosses(fx: &mut Fx, e: &Env, art: In) {
    let (cell, px) = cell(fx, e);
    let solid = fx.harden(art, 3.0, -0.6);
    let dots = samples(fx, solid, cell, px);
    let r = (cell / 6.5).max(px);
    let bead = fx.grow(dots, r);
    let bead = fx.harden(bead, 60.0, -20.0);
    // Threads as rows of overlapping beads along both diagonals.
    let mut thread = |lean: f64| {
        let beads: Vec<In> = [-0.34, -0.17, 0.0, 0.17, 0.34].map(|t| fx.offset(bead, t * cell, lean * t * cell)).to_vec();
        fx.merge(&beads)
    };
    let (under, over) = (thread(1.0), thread(-1.0));
    let mut lit = |a: In, shade: f64| {
        let h = fx.blur(a, 0.12 * cell);
        let l = fx.relief(a, h, 0.35 * cell, 0.7 + 0.3 * e.k);
        let l = fx.comp("in", l, a);
        let foot = fx.shadow(a, 0.1 * cell, 0.04 * cell, 0.09 * cell, Rgb::hex(0x1e120a), shade);
        fx.merge(&[foot, l])
    };
    let (under, over) = (lit(under, 0.4), lit(over, 0.6));
    let cloth = fx.harden(art, 3.0, -0.6);
    let cloth = fx.stain(cloth, Rgb::hex(0xe3d6ba), SOLID);
    fx.merge(&[cloth, under, over]);
}

/// Evenly woven linen for counted thread work.
pub fn aida(ctx: &mut Ctx, page: &Geom, e: &Env) -> String {
    let u = page.unit / 1000.0;
    let g = e.at_least(11.0, 3.0);
    let id = ctx.def("aida", |id| {
        format!(
            "<pattern id=\"{id}\" width=\"{g}\" height=\"{g}\" patternUnits=\"userSpaceOnUse\" patternTransform=\"scale({})\">\
             <path d=\"M0 0H{g}M0 0V{g}\" stroke=\"#6b5532\" stroke-opacity=\".34\" stroke-width=\"{}\"/>\
             <path d=\"M0 {h}H{g}M{h} 0V{g}\" stroke=\"#fffaf0\" stroke-opacity=\".5\" stroke-width=\"{}\"/></pattern>",
            num(u), num(0.36 * g), num(0.3 * g), h = num(0.5 * g), g = num(g)
        )
    });
    shading::cover(page, &format!("url(#{id})")) + &texture::weave(ctx, page, 0.3)
}

// Team crest

/// Two flat tones with a hard edge between them, and stacked outlines.
pub fn cel_figure(fx: &mut Fx, e: &Env) {
    let navy = Rgb::hex(0x10131f);
    let body = fx.blur(In::Alpha, 15.0);
    let lit = fx.diffuse(body, 26.0, 50.0, Rgb::WHITE);
    let shade = fx.stain(lit, Rgb::hex(0x140a24), [-26.0, 0.0, 0.0, 0.0, 17.6]);
    let shade = fx.matrix(shade, dimmed(0.26 + 0.3 * e.k));
    let shine = fx.stain(lit, Rgb::WHITE, [26.0, 0.0, 0.0, 0.0, -22.6]);
    let shine = fx.matrix(shine, dimmed(0.3 + 0.3 * e.k));
    let art = fx.merge(&[In::Source, shade, shine]);
    let art = fx.comp("in", art, In::Alpha);
    let line = fx.grow(In::Alpha, e.at_least(5.0, 0.9));
    let white = fx.grow(line, e.at_least(5.0, 0.9));
    let outer = fx.grow(white, e.at_least(5.0, 0.9));
    let drop = fx.offset(outer, 5.0, 8.0);
    let outer = fx.merge(&[outer, drop]);
    let outer = fx.stain(outer, navy, SOLID);
    let white = fx.stain(white, Rgb::hex(0xf7f8fb), SOLID);
    let line = fx.stain(line, navy, SOLID);
    fx.merge(&[outer, white, line, art]);
}

pub fn cel_loose(fx: &mut Fx, e: &Env) {
    contoured(fx, e, In::Source, (Rgb::hex(0x10131f), 5.0), (CREAM, 0.0));
}

/// Hard-edged light on the badge, falling from the left.
pub fn cel_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let clip = ctx.clip(&geom.path);
    let r = geom.rect;
    let dark = format!(
        "M{} {}H{}V{}H{}Z", num(r.x0 + 0.62 * r.width()), num(r.y0), num(r.x1), num(r.y1), num(r.x0 + 0.38 * r.width())
    );
    let rim = |c: &str, w: f64, o: f64| {
        format!("<path d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-opacity=\"{}\" stroke-width=\"{}\"/>", d(&geom.path), num(o), num(w * e.u))
    };
    format!(
        "<g clip-path=\"url(#{clip})\"><path d=\"{dark}\" fill=\"#0a0a1e\" fill-opacity=\"{}\"/>{}{}</g>",
        num(0.05 + 0.12 * e.k), rim("#0a0a1e", 92.0, 0.1 + 0.1 * e.k), rim("#ffffff", 34.0, 0.24 + 0.2 * e.k)
    )
}

// Chalk

/// Outline of the field, gone over with white chalk.
pub fn chalk_outline(_: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let line = |w: f64, c: Rgb| format!("<path d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{}\"/>", d(&geom.path), num(w * e.u));
    let w = e.at_least(16.0, 2.4);
    line(1.9 * w, super::effects::BOARD.darken(0.2)) + &line(w, Rgb::hex(0xf0eee4))
}
