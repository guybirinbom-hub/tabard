//! Filters and overlays that belong to particular styles; see [`super::kinds`].

use super::fx::{Fx, In};
use super::texture::{self, bumps, dimmed, surface, CREAM, INK};
use super::plate::{self, Plate, BLOCK, COPPER, SEPIA};
use super::{shading, Env};
use crate::color::Rgb;
use crate::geom::{polygon, Geom};
use crate::render::Ctx;
use crate::svg::{d, num};
use crate::util::Rng;
use kurbo::{BezPath, Point, Vec2};

const SHADOW: Rgb = Rgb::hex(0x0e0504);

// Armorial

/// Low relief with a contact shadow. Ink lines are carved in, so manes and feathers catch light.
pub fn gilded(fx: &mut Fx, e: &Env) {
    if e.cloth {
        return applique(fx, e);
    }
    let k = 0.4 + 1.2 * e.k;
    let h = fx.height(0.45, 3.4);
    let lit = fx.relief(In::Source, h, 5.0, (0.75 * k).min(1.3));
    let lit = fx.shine(lit, h, 5.0, 22.0, 0.3 * k, Rgb::hex(0xfff0cc));
    let lit = fx.comp("in", lit, In::Alpha);
    contact(fx, lit, 0.62, 0.25 + 0.4 * e.k);
}

/// Puts `art` on the surface with a tight and a wide shadow. Last step of a filter.
fn contact(fx: &mut Fx, art: In, near: f64, far: f64) {
    let near = fx.shadow(In::Alpha, 2.2, 1.2, 2.6, SHADOW, near);
    let far = fx.shadow(In::Alpha, 8.0, 4.5, 8.5, SHADOW, far);
    fx.merge(&[far, near, art]);
}

/// Cut from cloth and sewn on: satin stitch along the edge, a little thickness, a tight shadow.
pub fn applique(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let h = fx.height(0.3, 2.0);
    let lit = fx.relief(In::Source, h, 2.6, 0.7 * k);
    let inside = fx.shrink(In::Alpha, 5.0);
    let rim = fx.comp("out", In::Alpha, inside);
    let thread = fx.noise(0.3, 0.09, 1);
    let satin = fx.specks(thread, Rgb::hex(0x0b0710), Rgb::hex(0xfff8e8), 1.1 * k);
    let sheen = fx.stain(rim, Rgb::hex(0xfff8e8), [0.0, 0.0, 0.0, 0.12 * k, 0.0]);
    let satin = fx.comp("in", satin, rim);
    let all = fx.merge(&[lit, sheen, satin]);
    let all = fx.comp("in", all, In::Alpha);
    let near = fx.shadow(In::Alpha, 2.0, 1.0, 2.2, SHADOW, 0.55);
    let far = fx.shadow(In::Alpha, 7.0, 2.5, 5.0, SHADOW, 0.35 * k);
    fx.merge(&[far, near, all]);
}

pub fn armorial_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let mut s = shading::fall(ctx, geom, 0.09 + 0.09 * e.k, 0.3 + 0.34 * e.k);
    s.push_str(&texture::grain(ctx, geom, 0.12 + 0.12 * e.k));
    s.push_str(&shading::inner_shadow(ctx, geom, 26.0, 13.0, 0.55 + 0.35 * e.k));
    s
}

pub fn cloth_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let mut s = texture::weave(ctx, geom, 0.18 + 0.22 * e.k);
    s.push_str(&shading::folds(ctx, geom, 0.4 + 0.9 * e.k));
    s
}

// Print

pub fn faint_paper(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    surface(ctx, geom, "print-paper", |fx| {
        let n = fx.noise(0.16, 0.22, 3);
        let p = bumps(fx, n, 0.9, 0.15 + 0.3 * e.k);
        let c = fx.noise(0.0045, 0.0045, 3);
        let c = fx.specks(c, Rgb::hex(0x6b4a22), CREAM, 0.03 + 0.08 * e.k);
        fx.merge(&[c, p]);
    })
}

/// Old stock: fibres, foxing and browned edges, for the page behind a print.
pub fn old_page(ctx: &mut Ctx, page: &Geom, e: &Env) -> String {
    let brown = Rgb::hex(0x6b4419);
    faint_paper(ctx, page, e)
        + &shading::radial(ctx, page, (0.5, 0.5), 0.78, &[(0.55, brown, 0.0), (0.85, brown, 0.12 + 0.12 * e.k), (1.0, brown, 0.3 + 0.3 * e.k)])
}

/// The same for a stamp, where paper is pure white.
pub fn stamp_gap(fx: &mut Fx, _: &Env) {
    let gap = fx.grow(In::Alpha, 5.0);
    let gap = fx.stain(gap, Rgb::WHITE, [0.0, 0.0, 0.0, 1.0, 0.0]);
    fx.merge(&[gap, In::Source]);
}

/// Film of ink left on the plate, wiped thinner in the middle.
pub fn plate_tone(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let c = Rgb::hex(0x4a2c14);
    let tone = shading::radial(ctx, geom, (0.42, 0.36), 0.85, &[(0.0, c, 0.0), (0.45, c, 0.02 + 0.06 * e.k), (1.0, c, 0.12 + 0.36 * e.k)]);
    let wipe = surface(ctx, geom, "plate", |fx| {
        let n = fx.noise(0.006, 0.009, 3);
        fx.specks(n, c, CREAM, 0.05 + 0.13 * e.k);
    });
    tone + &wipe
}

/// Burnished gold leaf on gesso cushions, colours in body paint.
pub fn leaf(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let h = fx.height(0.3, 4.2);
    let lit = fx.relief(In::Source, h, 6.0, (0.7 * k).min(1.2));
    let lit = fx.shine(lit, h, 7.0, 30.0, 0.8 * k, Rgb::hex(0xfff6d8));
    let lit = fx.comp("in", lit, In::Alpha);
    let near = fx.shadow(In::Alpha, 1.4, 0.8, 1.4, Rgb::hex(0x2a1206), 0.7);
    fx.merge(&[near, lit]);
}

pub fn illuminated_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let shimmer = shading::linear(ctx, geom, (0.0, 0.0), (0.9, 1.0), &[
        (0.0, CREAM, 0.3), (0.22, CREAM, 0.0), (0.4, CREAM, 0.26), (0.55, CREAM, 0.0), (0.56, INK, 0.0), (0.78, INK, 0.3), (0.9, INK, 0.12), (1.0, INK, 0.4),
    ]);
    let shimmer = format!("<g opacity=\"{}\">{}</g>", num(0.35 + 0.6 * e.k), shading::as_light(&shimmer));
    shimmer + &texture::grain(ctx, geom, 0.14)
}

/// Inks gone brown on worn vellum.
pub fn aged(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let brown = Rgb::hex(0x4a2a10);
    let worn = surface(ctx, geom, "worn", |fx| {
        let n = fx.noise(0.006, 0.006, 5);
        let stains = fx.specks(n, brown, Rgb::hex(0xf0dcae), 0.3 + 0.4 * e.k);
        let rub = fx.noise(0.05, 0.05, 4);
        let rub = fx.stain(rub, Rgb::hex(0xe9d4a4), [6.0, 0.0, 0.0, 0.0, -3.9 + 0.5 * e.k]);
        let rub = fx.matrix(rub, dimmed(0.35 + 0.3 * e.k));
        let fibre = fx.noise(0.13, 0.17, 4);
        let fibre = bumps(fx, fibre, 1.3, 0.4 + 0.4 * e.k);
        fx.merge(&[stains, rub, fibre]);
    });
    worn + &texture::foxing(ctx, geom, 0.1 + 0.25 * e.k) + &shading::edge(ctx, geom, brown, 34.0, 26.0, 0.4 + 0.35 * e.k, (0.0, 0.0))
}

/// Torn, uneven edges.
pub fn deckled(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.018, 0.018, 4);
    let torn = fx.displace(In::Source, n, 10.0 + 18.0 * e.k);
    let h = fx.stain(torn, Rgb::BLACK, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let h = fx.blur(h, 1.6);
    let lit = fx.relief(torn, h, 2.0, 0.8);
    let sh = fx.shadow(torn, 6.0, 3.0, 6.0, SHADOW, 0.4);
    fx.merge(&[sh, lit]);
}

// Materials

/// Each piece of glass sits in its own lead.
pub fn leaded(fx: &mut Fx, e: &Env) {
    let wide = fx.grow(In::Alpha, 5.0);
    let h = fx.blur(wide, 2.6);
    let came = fx.stain(wide, Rgb::hex(0x46484d), [0.0, 0.0, 0.0, 1.0, 0.0]);
    let came = fx.relief(came, h, 5.0, 1.2);
    let came = fx.comp("in", came, wide);
    // Glass is darkest where it meets the lead.
    let core = fx.blur(In::Alpha, 13.0);
    let edge = fx.stain(core, Rgb::hex(0x08060a), [0.0, 0.0, 0.0, -1.5 * (0.4 + 0.6 * e.k), 1.35 * (0.4 + 0.6 * e.k)]);
    let edge = fx.comp("in", edge, In::Alpha);
    let sh = fx.shadow(wide, 3.0, 1.0, 2.0, Rgb::BLACK, 0.5);
    fx.merge(&[sh, came, In::Source, edge]);
}

/// Daylight behind hand-blown glass: glow, streaks and seeds.
pub fn daylight(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let k = 0.4 + 0.9 * e.k;
    let glow = shading::radial(ctx, geom, (0.45, 0.36), 0.8, &[
        (0.0, Rgb::hex(0xfffbe6), 0.95 * k), (0.4, Rgb::hex(0xfff1c0), 0.5 * k), (0.75, INK, 0.12 * k), (1.0, INK, 0.75 * k),
    ]);
    let glow = format!("<g style=\"mix-blend-mode:overlay\">{glow}</g>");
    let streaks = surface(ctx, geom, "glass", |fx| {
        let n = fx.noise(0.007, 0.014, 3);
        let s = fx.specks(n, Rgb::hex(0x0a0a18), Rgb::WHITE, 0.36 * k);
        let m = fx.noise(0.05, 0.05, 2);
        let b = bumps(fx, m, 3.5, 0.5 * k);
        fx.merge(&[s, b]);
    });
    glow + &streaks
}

/// Lead came along the borders between regions.
pub fn lead_seam(path: &BezPath, e: &Env) -> String {
    came(path, e, "#121214", "#4b4d52", "#85888f", 11.0)
}

/// Gold partition wire along the borders between regions.
pub fn gold_seam(path: &BezPath, e: &Env) -> String {
    came(path, e, "#3c220a", "#c48f34", "#ffe9a8", 6.0)
}

fn came(path: &BezPath, e: &Env, dark: &str, body: &str, light: &str, w: f64) -> String {
    let data = d(path);
    let stroke = |c: &str, w: f64, by: f64| {
        format!(
            "<path d=\"{data}\" transform=\"translate({0} {0})\" stroke=\"{c}\" stroke-width=\"{1}\"/>",
            num(by * e.u), num(w * e.u)
        )
    };
    format!(
        "<g fill=\"none\" stroke-linejoin=\"round\">{}{}{}</g>",
        stroke(dark, w * 1.35, 0.0), stroke(body, w, 0.0), stroke(light, w * 0.2, -0.17 * w)
    )
}

/// Enamel held by a soldered gold wire.
pub fn cloisonne(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let wire = fx.grow(In::Alpha, 3.6);
    let h = fx.blur(wire, 1.6);
    let gold = fx.stain(wire, Rgb::hex(0xc9952f), [0.0, 0.0, 0.0, 1.0, 0.0]);
    let gold = fx.relief(gold, h, 4.0, 1.3);
    let gold = fx.shine(gold, h, 4.0, 16.0, 0.7, Rgb::hex(0xfff0b8));
    let gold = fx.comp("in", gold, wire);
    // The enamel is ground down a little below the wire.
    let core = fx.blur(In::Alpha, 5.0);
    let edge = fx.stain(core, Rgb::hex(0x050308), [0.0, 0.0, 0.0, -0.9 * k, 0.82 * k]);
    let edge = fx.comp("in", edge, In::Alpha);
    let sh = fx.shadow(wire, 2.0, 1.0, 2.0, SHADOW, 0.5);
    fx.merge(&[sh, gold, In::Source, edge]);
}

pub fn enamel_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let seeds = surface(ctx, geom, "enamel", |fx| {
        let n = fx.noise(0.045, 0.045, 3);
        fx.specks(n, INK, CREAM, 0.06 + 0.12 * e.k);
    });
    seeds + &shading::gloss(ctx, geom, 0.08 + 0.26 * e.k) + &shading::inner_shadow(ctx, geom, 14.0, 9.0, 0.7)
}

/// Deep relief, for things cast, struck or carved in one material.
fn sculpted(fx: &mut Fx, depth: f64, soft: f64, strength: f64, gloss: (f64, f64), glint: Rgb) {
    let h = fx.height(0.55, soft);
    let lit = fx.relief(In::Source, h, depth, strength);
    let lit = if gloss.0 > 0.0 { fx.shine(lit, h, depth, gloss.1, gloss.0, glint) } else { lit };
    let lit = fx.comp("in", lit, In::Alpha);
    contact(fx, lit, 0.55, 0.45);
}

pub fn polished(fx: &mut Fx, e: &Env) {
    sculpted(fx, 8.0, 3.6, 0.7 + 0.9 * e.k, (0.35 + 0.9 * e.k, 18.0), Rgb::WHITE);
}

pub fn foiled(fx: &mut Fx, e: &Env) {
    sculpted(fx, 7.0, 3.0, 0.6 + 0.9 * e.k, (0.3 + 0.9 * e.k, 14.0), Rgb::hex(0xfff4c8));
}

pub fn cast_bronze(fx: &mut Fx, e: &Env) {
    sculpted(fx, 9.0, 4.4, 0.8 + 0.9 * e.k, (0.25 + 0.6 * e.k, 12.0), Rgb::hex(0xffd9a0));
}

pub fn carved_stone(fx: &mut Fx, e: &Env) {
    sculpted(fx, 9.0, 3.8, 0.8 + 1.0 * e.k, (0.0, 1.0), Rgb::WHITE);
}

pub fn carved_wood(fx: &mut Fx, e: &Env) {
    sculpted(fx, 9.0, 4.2, 0.8 + 0.9 * e.k, (0.1 + 0.2 * e.k, 9.0), Rgb::hex(0xffe0b0));
}

pub fn tooled(fx: &mut Fx, e: &Env) {
    sculpted(fx, 6.0, 5.0, 0.7 + 0.9 * e.k, (0.12 + 0.25 * e.k, 8.0), Rgb::hex(0xffdcb0));
}

pub fn cameo(fx: &mut Fx, e: &Env) {
    sculpted(fx, 6.0, 5.2, 0.5 + 0.7 * e.k, (0.0, 1.0), Rgb::WHITE);
}

pub fn steel_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    texture::brushed(ctx, geom, 0.12 + 0.4 * e.k) + &shading::metallic(ctx, geom, 0.12 + 0.3 * e.k) + &shading::inner_shadow(ctx, geom, 20.0, 12.0, 0.5)
}

pub fn foil_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let crinkle = surface(ctx, geom, "foil", |fx| {
        let n = fx.noise(0.02, 0.02, 3);
        bumps(fx, n, 7.0, 0.25 + 0.5 * e.k);
    });
    crinkle + &shading::metallic(ctx, geom, 0.2 + 0.4 * e.k) + &shading::inner_shadow(ctx, geom, 20.0, 12.0, 0.6)
}

pub fn silver_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    shading::metallic(ctx, geom, 0.12 + 0.3 * e.k) + &texture::grain(ctx, geom, 0.15) + &shading::inner_shadow(ctx, geom, 22.0, 13.0, 0.4 + 0.5 * e.k)
}

/// Verdigris gathered in the hollows of a bronze.
pub fn patina(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let green = Rgb::hex(0x5d9a80);
    let stain = surface(ctx, geom, "patina", |fx| {
        let n = fx.noise(0.007, 0.012, 5);
        let p = fx.stain(n, green, [3.4, 0.0, 0.0, 0.0, -1.95 + 0.4 * e.k]);
        let fine = fx.noise(0.12, 0.12, 2);
        let mask = fx.stain(fine, green, [0.0, 3.0, 0.0, 0.0, -0.9]);
        let p = fx.comp("in", p, mask);
        let p = fx.matrix(p, dimmed(0.25 + 0.6 * e.k));
        let pits = bumps(fx, fine, 2.5, 0.5);
        fx.merge(&[p, pits]);
    });
    stain + &shading::fall(ctx, geom, 0.2, 0.5 + 0.2 * e.k) + &shading::inner_shadow(ctx, geom, 24.0, 14.0, 0.8)
}

/// A pool of sealing wax squeezed out around the matrix.
pub fn wax(fx: &mut Fx, e: &Env) {
    let pool = fx.grow(In::Alpha, 26.0);
    let pool = fx.blur(pool, 24.0);
    let n = fx.noise(0.0034, 0.0034, 1);
    let pool = fx.displace(pool, n, 90.0);
    let pool = fx.harden(pool, 7.0, -2.2);
    let pool = fx.blur(pool, 1.6);
    let body = fx.stain(pool, Rgb::hex(0xa51e1f), [0.0, 0.0, 0.0, 1.0, 0.0]);
    let h = fx.blur(pool, 13.0);
    let body = fx.relief(body, h, 22.0, 0.62);
    let body = fx.shine(body, h, 26.0, 20.0, 0.5, Rgb::hex(0xffe4da));
    let body = fx.comp("in", body, pool);
    // The matrix sank in: the rim throws a shadow into the impression and catches light below it.
    let sunk = fx.blur(In::Alpha, 4.0);
    let lip = fx.offset(sunk, 4.0, 5.0);
    let shade = fx.comp("out", In::Alpha, lip);
    let shade = fx.stain(shade, Rgb::hex(0x3a0406), [0.0, 0.0, 0.0, 0.7, 0.0]);
    let up = fx.offset(sunk, 3.0, 4.0);
    let glint = fx.stain(up, Rgb::hex(0xf08a7c), [0.0, 0.0, 0.0, 0.55, 0.0]);
    let sh = fx.shadow(pool, 9.0, 5.0, 10.0, SHADOW, 0.35 + 0.2 * e.k);
    fx.merge(&[sh, body, glint, In::Source, shade]);
}

pub fn wax_pressed(fx: &mut Fx, e: &Env) {
    sculpted(fx, 11.0, 4.6, 0.7 + 0.9 * e.k, (0.25 + 0.6 * e.k, 24.0), Rgb::hex(0xffe4da));
}

pub fn wax_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let skin = surface(ctx, geom, "wax", |fx| {
        let n = fx.noise(0.006, 0.006, 2);
        bumps(fx, n, 16.0, 0.12 + 0.2 * e.k);
    });
    skin + &shading::fall(ctx, geom, 0.22, 0.45)
}

pub fn stone_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    texture::stone(ctx, geom, 0.12 + 0.4 * e.k) + &shading::fall(ctx, geom, 0.1, 0.5) + &shading::inner_shadow(ctx, geom, 26.0, 14.0, 0.8)
}

pub fn wood_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    texture::wood(ctx, geom, 0.25 + 0.55 * e.k) + &shading::fall(ctx, geom, 0.16, 0.55) + &shading::inner_shadow(ctx, geom, 24.0, 13.0, 0.75)
}

pub fn leather_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    texture::leather(ctx, geom, 0.25 + 0.55 * e.k) + &shading::fall(ctx, geom, 0.2, 0.55) + &shading::inner_shadow(ctx, geom, 26.0, 20.0, 0.7)
}

pub fn cameo_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let biscuit = surface(ctx, geom, "biscuit", |fx| {
        let n = fx.noise(0.22, 0.22, 3);
        bumps(fx, n, 1.6, 0.4 + 0.3 * e.k);
    });
    biscuit + &shading::fall(ctx, geom, 0.12, 0.35) + &shading::inner_shadow(ctx, geom, 18.0, 12.0, 0.5)
}

/// Raised satin stitch with ragged thread ends.
pub fn embroidered(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let n = fx.noise(0.2, 0.2, 1);
    let ragged = fx.displace(In::Source, n, 3.0 + 2.0 * e.k);
    let a = fx.stain(ragged, Rgb::BLACK, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let h = fx.stain(ragged, Rgb::BLACK, [0.2, 0.28, 0.07, 0.5, 0.0]);
    let h = fx.blur(h, 4.4);
    let lit = fx.relief(ragged, h, 9.0, (0.8 * k).min(1.4));
    let lit = fx.shine(lit, h, 9.0, 9.0, 0.22 * k, Rgb::hex(0xfff6e6));
    let lit = fx.comp("in", lit, a);
    contact(fx, lit, 0.7, 0.45);
}

pub fn patch_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    texture::weave(ctx, geom, 0.15 + 0.15 * e.k) + &shading::fall(ctx, geom, 0.1, 0.3) + &shading::inner_shadow(ctx, geom, 26.0, 12.0, 0.6)
}

/// Wool wefts step across the outlines and leave a ribbed surface.
pub fn woven(fx: &mut Fx, e: &Env) {
    let ends = fx.noise(0.015, 0.16, 2);
    let mut across = [[0.0; 5]; 4];
    (across[0][0], across[1][4], across[3][4]) = (1.0, 0.5, 1.0);
    let ends = fx.matrix(ends, across);
    fx.displace(In::Source, ends, 14.0 + 16.0 * e.k);
}

pub fn wool(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let id = ctx.def("ribs", |id| {
        // Weft beaten over the warp: rows of plump grains, every other row shifted by half.
        let grain = |x: f64, y: f64| format!("M{x} {y}c1.6 -2.9 7.4 -2.9 9 0c-1.6 2.9 -7.4 2.9 -9 0Z");
        let all: String = (0..6)
            .flat_map(|j| (-1..7).map(move |i| (10.0 * i as f64 + 5.0 * (j % 2) as f64, 5.0 * j as f64 + 2.5)))
            .map(|(x, y)| grain(x, y))
            .collect();
        format!(
            "<pattern id=\"{id}\" width=\"60\" height=\"30\" patternUnits=\"userSpaceOnUse\" patternTransform=\"scale({})\">\
             <path d=\"M-1 -1H61V31H-1Z\" fill=\"#0d0709\" fill-opacity=\"{}\"/><path d=\"{all}\" fill=\"#fff3dc\" fill-opacity=\"{}\"/></pattern>",
            num(e.u), num(0.2 + 0.4 * e.k), num(0.2 + 0.4 * e.k)
        )
    });
    // Yarn is dyed in batches, so every few rows differ a little.
    let dye = surface(ctx, geom, "dye", |fx| {
        let n = fx.noise(0.0025, 0.05, 3);
        fx.specks(n, INK, CREAM, 0.16 + 0.25 * e.k);
    });
    shading::as_light(&shading::cover(geom, &format!("url(#{id})"))) + &dye + &shading::fall(ctx, geom, 0.08, 0.35)
}

const GROUT: Rgb = Rgb::hex(0x4d443b);

/// Uneven tesserae: panes of slightly different glass with mortar between them.
pub fn tesserae(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    const SHADES: [(Rgb, f64); 6] = [(INK, 0.42), (INK, 0.24), (INK, 0.1), (CREAM, 0.08), (CREAM, 0.24), (CREAM, 0.42)];
    let mut rng = Rng::new(e.seed as u64 ^ 0x7e55);
    let r = geom.rect;
    let size = (25.0 * e.u).max((r.width() * r.height() / 5000.0).sqrt());
    let (nx, ny) = ((r.width() / size) as usize + 3, (r.height() / size) as usize + 3);
    // Rows bend gently, stones within a row differ in width.
    let corners: Vec<Point> = (0..nx * ny)
        .map(|i| {
            let (x, y) = ((i % nx) as f64, (i / nx) as f64);
            let bend = 0.5 * (0.31 * x + 0.17 * y).sin() + 0.3 * (0.13 * x - 0.29 * y).cos();
            let shift = 0.5 * ((i / nx) % 2) as f64;
            r.origin() + size * Vec2::new(x - 1.2 + shift + rng.range(-0.16, 0.16), y - 1.0 + bend + rng.range(-0.08, 0.08))
        })
        .collect();
    let mut panes = vec![BezPath::new(); SHADES.len()];
    for i in 0..nx * (ny - 1) {
        if i % nx + 1 == nx {
            continue;
        }
        let quad = [i, i + 1, i + nx + 1, i + nx].map(|c| corners[c]);
        panes[rng.below(SHADES.len())].extend(polygon(&quad).iter());
    }
    let t = 0.5 + e.k;
    let mut fills = String::new();
    let mut joints = String::new();
    for (p, (c, o)) in panes.iter().zip(SHADES) {
        let data = d(p);
        fills.push_str(&format!("<path d=\"{data}\" fill=\"{c}\" fill-opacity=\"{}\"/>", num(o * t)));
        joints.push_str(&data);
    }
    let line = |c: Rgb, w: f64, o: f64, by: f64| {
        format!(
            "<path d=\"{joints}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{}\" stroke-opacity=\"{}\" transform=\"translate({2} {2})\"/>",
            num(w * e.u), num(o), num(by * e.u)
        )
    };
    shading::as_light(&fills)
        + &line(Rgb::WHITE, 1.3, 0.3 * t, 1.9)
        + &line(GROUT, 2.6, 1.0, 0.0)
        + &shading::fall(ctx, geom, 0.12, 0.4)
        + &shading::inner_shadow(ctx, geom, 18.0, 10.0, 0.6)
}

/// A joint of mortar around figures.
pub fn grouted(fx: &mut Fx, e: &Env) {
    // A row of dark stones sets the figure off, as in Roman floors.
    let dark = fx.grow(In::Alpha, e.at_least(5.6, 1.1));
    let dark = fx.stain(dark, Rgb::hex(0x2a2320), [0.0, 0.0, 0.0, 1.0, 0.0]);
    fx.merge(&[dark, In::Source]);
}

pub fn grout_seam(path: &BezPath, e: &Env) -> String {
    format!("<path d=\"{}\" fill=\"none\" stroke=\"{GROUT}\" stroke-width=\"{}\"/>", d(path), num(3.0 * e.u))
}

/// Thick coloured glass with bright polished edges.
pub fn glassy(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let h = fx.height(0.2, 6.5);
    let lit = fx.relief(In::Source, h, 13.0, 0.8 * k);
    let lit = fx.shine(lit, h, 15.0, 34.0, 1.1 * k, Rgb::WHITE);
    // Light gathers along the far edge.
    let soft = fx.blur(In::Alpha, 9.0);
    let inner = fx.offset(soft, -5.0, -7.0);
    let rim = fx.stain(inner, Rgb::WHITE, [0.0, 0.0, 0.0, -1.1 * k, 0.8 * k]);
    let rim = fx.comp("in", rim, In::Alpha);
    let lit = fx.merge(&[lit, rim]);
    let lit = fx.comp("in", lit, In::Alpha);
    // Coloured shadow, because light passes through.
    let far = fx.blur(In::Source, 9.0);
    let far = fx.offset(far, 7.0, 12.0);
    let far = fx.matrix(far, [[0.5, 0.0, 0.0, 0.0, 0.0], [0.0, 0.5, 0.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0, 0.0], [0.0, 0.0, 0.0, 0.6, 0.0]]);
    fx.merge(&[far, lit]);
}

pub fn glass_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    shading::curved(ctx, geom, 0.2 + 0.3 * e.k) + &shading::gloss(ctx, geom, 0.3 + 0.4 * e.k)
}

// Painted

/// Pigment pools at the edge of a wash and settles in the paper's grain.
pub fn wash(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.013, 0.013, 2);
    washed(fx, e, n);
}

fn washed(fx: &mut Fx, e: &Env, n: In) -> In {
    let wet = fx.displace(In::Source, n, 5.0 + 6.0 * e.k);
    let a = fx.stain(wet, Rgb::BLACK, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let core = fx.blur(a, 7.0);
    // Darker rim: the wash itself, multiplied where the blurred shape falls off.
    let rim = fx.stain(core, Rgb::BLACK, [0.0, 0.0, 0.0, -1.0, 1.0]);
    let rim = fx.comp("in", rim, a);
    let deep = fx.matrix(wet, [[0.62, 0.0, 0.0, 0.0, 0.0], [0.0, 0.62, 0.0, 0.0, 0.0], [0.0, 0.0, 0.66, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0, 0.0]]);
    let rim = fx.comp("in", deep, rim);
    let cloud = fx.noise(0.007, 0.007, 4);
    let thin = fx.stain(cloud, Rgb::hex(0xfffaf0), [2.6, 0.0, 0.0, 0.0, -1.15 + 0.2 * e.k]);
    let thin = fx.matrix(thin, dimmed(0.2 + 0.35 * e.k));
    let thin = fx.comp("in", thin, a);
    fx.merge(&[wet, thin, rim])
}

/// A wash inside the pen line that was drawn first.
pub fn wash_figure(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.013, 0.013, 2);
    let line = fx.grow(In::Alpha, e.at_least(1.7, 0.45));
    let heavy = fx.offset(line, 1.4, 1.8);
    let line = fx.merge(&[line, heavy]);
    let line = fx.displace(line, n, 5.0 + 6.0 * e.k);
    let line = fx.stain(line, Rgb::hex(0x3a2a28), [0.0, 0.0, 0.0, 0.85, 0.0]);
    let dry = fx.grow(line, 3.4);
    let dry = fx.blur(dry, 1.0);
    let dry = fx.stain(dry, Rgb::hex(0xfdf9ef), [0.0, 0.0, 0.0, 0.8, 0.0]);
    let paint = washed(fx, e, n);
    fx.merge(&[dry, line, paint]);
}

pub fn cold_press(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let blooms = surface(ctx, geom, "watercolour", |fx| {
        let n = fx.noise(0.1, 0.12, 4);
        let p = bumps(fx, n, 1.7, 0.3 + 0.4 * e.k);
        let g = fx.noise(0.2, 0.2, 2);
        let grains = fx.stain(g, Rgb::hex(0xfffaf0), [5.0, 0.0, 0.0, 0.0, -3.2]);
        let grains = fx.matrix(grains, dimmed(0.2 + 0.25 * e.k));
        let bloom = fx.noise(0.005, 0.006, 5);
        let b = fx.stain(bloom, Rgb::hex(0xfffaf0), [0.0, 2.4, 0.0, 0.0, -1.1]);
        let b = fx.matrix(b, dimmed(0.12 + 0.24 * e.k));
        fx.merge(&[b, grains, p]);
    });
    blooms
}

/// Pigment gathers where a wash dries last, along a slightly unsteady edge.
pub fn loose_edge(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.008, 0.008, 2);
    let wash = fx.displace(In::Source, n, 14.0 + 10.0 * e.k);
    let a = fx.stain(wash, Rgb::BLACK, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let dry = |fx: &mut Fx, width: f64, shade: f64| {
        let core = fx.blur(a, width);
        let rim = fx.stain(core, Rgb::BLACK, [0.0, 0.0, 0.0, -1.7, 1.1]);
        let deep = [[shade, 0.0, 0.0, 0.0, 0.0], [0.0, shade, 0.0, 0.0, 0.0], [0.0, 0.0, shade, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0, 0.0]];
        let deep = fx.matrix(wash, deep);
        fx.comp("in", deep, rim)
    };
    let wide = dry(fx, 16.0, 0.8);
    let line = dry(fx, e.at_least(3.4, 0.8), 0.5 - 0.1 * e.k);
    fx.merge(&[wash, wide, line]);
}

/// Loaded brush: colour dragged in broad curving strokes that stand up from the canvas.
pub fn impasto(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let sweep = fx.noise(0.0045, 0.0045, 2);
    let drag = fx.noise(0.022, 0.022, 2);
    let paint = fx.displace(In::Source, drag, 13.0 * k);
    let a = fx.stain(paint, Rgb::BLACK, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let bristle = fx.noise(0.011, 0.085, 3);
    let bristle = fx.displace(bristle, sweep, 260.0);
    let mixed = fx.specks(bristle, INK, CREAM, 0.42 * k);
    let paint = fx.merge(&[paint, mixed]);
    let h = fx.stain(bristle, Rgb::BLACK, [0.9, 0.0, 0.0, 0.0, 0.0]);
    let h = fx.blur(h, 1.3);
    let lit = fx.relief(paint, h, 6.5, 0.75 * k);
    let lit = fx.shine(lit, h, 6.5, 18.0, 0.16 * k, Rgb::hex(0xfff8ea));
    let lit = fx.comp("in", lit, a);
    let sh = fx.shadow(a, 2.0, 1.4, 2.2, SHADOW, 0.35);
    fx.merge(&[sh, lit]);
}

pub fn canvas_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    texture::weave(ctx, geom, 0.12 + 0.12 * e.k) + &shading::fall(ctx, geom, 0.14, 0.4)
}

/// Two passes of a hand-drawn line that do not quite agree.
pub fn sketched(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.012, 0.012, 3);
    let one = fx.displace(In::Source, n, 7.0 + 9.0 * e.k);
    let m = fx.noise(0.02, 0.02, 2);
    let two = fx.displace(In::Source, m, 9.0 + 12.0 * e.k);
    let mixed = fx.blend("multiply", one, two);
    let a = fx.blend("darken", one, two);
    fx.arith(mixed, a, [0.0, 0.45, 0.55, 0.0]);
}

/// Waxy colour pressed hard along the edges, with a dark line around it.
pub fn crayon_figure(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 14.0, 0.2);
    plate::contoured(fx, e, art, (Rgb::hex(0x3a2722), 3.0), (Rgb::hex(0xfbf6ea), 4.0));
}

/// Colour that missed the hollows of the paper; `loss` is how much of it.
fn worn_off(fx: &mut Fx, loss: f64) {
    let shake = fx.noise(0.02, 0.02, 2);
    let art = fx.displace(In::Source, shake, 5.0);
    // Slow waves under the fine grain make the bare spots gather instead of lying evenly spread.
    let tooth = fx.noise(0.045, 0.06, 5);
    let kept = fx.stain(tooth, Rgb::BLACK, [-7.0, 0.0, 0.0, 0.0, 5.5 - 0.7 * loss]);
    let worn = fx.comp("in", art, kept);
    fx.arith(worn, art, [0.0, 0.5, 0.5, 0.0]);
}

pub fn rubbed(fx: &mut Fx, e: &Env) {
    worn_off(fx, 0.2 + 0.6 * e.k);
}

pub const BOARD: Rgb = Rgb::hex(0x25302b);

/// Half-wiped slate.
pub fn slate(ctx: &mut Ctx, page: &Geom, _: &Env) -> String {
    surface(ctx, page, "slate", |fx| {
        let n = fx.noise(0.0025, 0.004, 5);
        let dust = fx.stain(n, Rgb::hex(0xdfe6df), [0.5, 0.0, 0.0, 0.0, -0.17]);
        let g = fx.noise(0.3, 0.3, 2);
        let g = fx.specks(g, Rgb::BLACK, Rgb::WHITE, 0.12);
        fx.merge(&[dust, g]);
    }) + &shading::radial(ctx, page, (0.45, 0.4), 0.8, &[(0.5, Rgb::BLACK, 0.0), (1.0, Rgb::BLACK, 0.45)])
}

// Modern

/// Everything bright spills light around it.
pub fn bloom(fx: &mut Fx, e: &Env) {
    let k = 0.5 + 1.1 * e.k;
    let bright = fx.curve(In::Source, "table", &[0.0, 0.0, 0.25, 0.75, 1.0]);
    let near = fx.blur(bright, 4.0);
    let far = fx.blur(bright, 15.0);
    let wide = fx.blur(bright, 42.0);
    let glow = fx.arith(near, far, [0.0, 0.8 * k, 1.1 * k, 0.0]);
    let glow = fx.arith(glow, wide, [0.0, 1.0, 1.0 * k, 0.0]);
    fx.blend("screen", In::Source, glow);
}

/// Tube seen from the front: hot core inside the coloured line.
pub fn tubes(fx: &mut Fx, e: &Env) {
    let wall = fx.shadow(In::Alpha, 3.0, 5.0, 8.0, Rgb::BLACK, 0.5 + 0.2 * e.k);
    fx.merge(&[wall, In::Source]);
}

pub fn night_wall(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    surface(ctx, geom, "wall", |fx| {
        let n = fx.noise(0.05, 0.05, 3);
        bumps(fx, n, 4.0, 0.12 + 0.1 * e.k);
    })
}

pub fn drafting_grid(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let id = ctx.def("grid", |id| {
        format!(
            "<pattern id=\"{id}\" width=\"100\" height=\"100\" patternUnits=\"userSpaceOnUse\" patternTransform=\"scale({})\">\
             <path d=\"M0 20H100M0 40H100M0 60H100M0 80H100M20 0V100M40 0V100M60 0V100M80 0V100\" stroke=\"#fff\" stroke-opacity=\"{}\" stroke-width=\".9\"/>\
             <path d=\"M0 0H100M0 0V100\" stroke=\"#fff\" stroke-opacity=\"{}\" stroke-width=\"2.6\"/></pattern>",
            num(e.u), num(0.06 + 0.12 * e.k), num(0.12 + 0.2 * e.k)
        )
    });
    shading::cover(geom, &format!("url(#{id})"))
        + &surface(ctx, geom, "cyanotype", |fx| {
            let n = fx.noise(0.006, 0.006, 5);
            let c = fx.specks(n, Rgb::hex(0x061a3a), Rgb::hex(0xcfe4ff), 0.1 + 0.2 * e.k);
            let f = fx.noise(0.2, 0.2, 2);
            let f = fx.specks(f, Rgb::hex(0x061a3a), Rgb::hex(0xcfe4ff), 0.14);
            fx.merge(&[c, f]);
        })
}

/// Lines drawn with a pen that is pressed down and lifted.
pub fn drafted(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.02, 0.02, 2);
    fx.displace(In::Source, n, 1.5 + 2.5 * e.k);
}

/// Softer than [`bloom`], for designs with large bright areas.
pub fn projected(fx: &mut Fx, e: &Env) {
    let bright = fx.curve(In::Source, "table", &[0.0, 0.0, 0.1, 0.5, 1.0]);
    let near = fx.blur(bright, 3.0);
    let far = fx.blur(bright, 26.0);
    let glow = fx.arith(near, far, [0.0, 0.2 + 0.4 * e.k, 0.3 + 0.8 * e.k, 0.0]);
    fx.blend("screen", In::Source, glow);
}

/// Bright edges and a dark gap between a figure and the light behind it.
pub fn projected_figure(fx: &mut Fx, e: &Env) {
    let gap = fx.grow(In::Alpha, e.at_least(8.0, 1.6));
    let gap = fx.stain(gap, Rgb::hex(0x03101a), [0.0, 0.0, 0.0, 0.9, 0.0]);
    let edge = fx.grow(In::Alpha, e.at_least(1.8, 0.6));
    let edge = fx.stain(edge, Rgb::hex(0xd8fdff), [0.0, 0.0, 0.0, 1.0, 0.0]);
    // Hollow glass: thinner in the middle than along the edge.
    let core = fx.blur(In::Alpha, 10.0);
    let core = fx.stain(core, Rgb::hex(0x06303f), [0.0, 0.0, 0.0, 0.55, -0.25]);
    let core = fx.comp("in", core, In::Alpha);
    fx.merge(&[gap, edge, In::Source, core]);
}

pub fn projection(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let c = Rgb::hex(0x7ff6ff);
    let u = geom.unit / 1000.0;
    let hex = ctx.def("hexes", |id| {
        format!(
            "<pattern id=\"{id}\" width=\"52\" height=\"90\" patternUnits=\"userSpaceOnUse\" patternTransform=\"scale({})\">\
             <path d=\"M26 0V15L0 30V60L26 75V90M26 15L52 30V60L26 75\" fill=\"none\" stroke=\"{c}\" stroke-opacity=\"{}\" stroke-width=\"1.6\"/></pattern>",
            num(u), num(0.14 + 0.2 * e.k)
        )
    });
    shading::cover(geom, &format!("url(#{hex})"))
        + &shading::radial(ctx, geom, (0.5, 1.0), 1.05, &[(0.0, c, 0.5), (0.4, c, 0.14), (1.0, c, 0.0)])
        + &texture::scanlines(ctx, geom, 0.2 + 0.3 * e.k)
        + &shading::inner_glow(ctx, geom, 0.2 + 0.3 * e.k)
}

pub fn stealth(fx: &mut Fx, e: &Env) {
    let h = fx.height(0.3, 2.4);
    let lit = fx.relief(In::Source, h, 5.0, 0.7 + 0.6 * e.k);
    let lit = fx.shine(lit, h, 5.0, 12.0, 0.18 + 0.2 * e.k, Rgb::hex(0xdfe4ea));
    let lit = fx.comp("in", lit, In::Alpha);
    contact(fx, lit, 0.7, 0.6);
}

pub fn stealth_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    texture::grain(ctx, geom, 0.12) + &shading::diagonal(ctx, geom, 0.1 + 0.15 * e.k) + &shading::inner_shadow(ctx, geom, 20.0, 16.0, 0.7)
}

/// Sheets of paper lying on each other, their white cores showing at the cut.
pub fn paper_layer(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let up = fx.offset(In::Alpha, 1.5, 1.7);
    let lip = fx.comp("out", In::Alpha, up);
    let lip = fx.stain(lip, Rgb::WHITE, [0.0, 0.0, 0.0, 0.55, 0.0]);
    let near = fx.shadow(In::Alpha, 2.0, 1.5, 3.0, SHADOW, 0.42 * k);
    let mid = fx.shadow(In::Alpha, 7.0, 4.0, 9.0, SHADOW, 0.36 * k);
    let far = fx.shadow(In::Alpha, 20.0, 9.0, 21.0, SHADOW, 0.32 * k);
    fx.merge(&[far, mid, near, In::Source, lip]);
}

pub fn paper_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    faint_paper(ctx, geom, e) + &shading::edge(ctx, geom, SHADOW, 12.0, 12.0, 0.3 + 0.35 * e.k, (7.0, 11.0))
}

/// Soft putty: broad rounded edges, matt, with the odd thumb mark.
pub fn putty(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let round = fx.blur(In::Alpha, 4.0);
    let round = fx.harden(round, 6.0, -2.4);
    let art = fx.comp("in", In::Source, round);
    let mass = fx.blur(round, 9.0);
    let lit = fx.relief(art, mass, 20.0, (0.85 * k).min(1.4));
    let lit = fx.shine(lit, mass, 20.0, 5.0, 0.22 * k, Rgb::hex(0xfff6ee));
    let lit = fx.comp("in", lit, round);
    let near = fx.shadow(round, 5.0, 3.0, 5.0, SHADOW, 0.4);
    let far = fx.shadow(round, 18.0, 8.0, 16.0, SHADOW, 0.35 * k);
    fx.merge(&[far, near, lit]);
}

pub fn putty_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let thumbs = surface(ctx, geom, "putty", |fx| {
        let n = fx.noise(0.012, 0.012, 2);
        bumps(fx, n, 12.0, 0.2 + 0.25 * e.k);
    });
    thumbs + &shading::edge(ctx, geom, SHADOW, 16.0, 16.0, 0.4, (-6.0, -8.0)) + &shading::edge(ctx, geom, Rgb::WHITE, 12.0, 10.0, 0.35, (5.0, 6.0))
}

/// Three soy inks, printed one after the other and never quite in register.
pub fn riso(fx: &mut Fx, e: &Env) {
    let shift = 2.5 + 7.0 * e.k;
    let grain = fx.noise(0.33, 0.33, 2);
    let mut plate = |ink: u32, a: [f64; 5], dx: f64, dy: f64| {
        let p = fx.stain(In::Source, Rgb::hex(ink), a);
        let p = fx.comp("in", p, In::Alpha);
        let rough = fx.stain(grain, Rgb::BLACK, [1.7, 0.0, 0.0, 0.0, 0.28]);
        let p = fx.comp("in", p, rough);
        fx.offset(p, dx * shift, dy * shift)
    };
    let yellow = plate(0xf6c445, [0.0, 1.0, -1.3, 0.0, 0.35], 0.3, -0.5);
    let red = plate(0xf0513f, [0.9, -2.5, -0.7, 0.0, 1.06], -0.7, 0.3);
    let blue = plate(0x2a4fa0, [-1.35, 0.0, 0.0, 0.0, 1.06], 0.6, 0.6);
    let paper = fx.stain(In::Alpha, Rgb::hex(0xf5eee0), [0.0, 0.0, 0.0, 1.0, 0.0]);
    let a = fx.blend("multiply", yellow, paper);
    let b = fx.blend("multiply", red, a);
    fx.blend("multiply", blue, b);
}

/// Airbrushed fade of a silkscreen travel poster.
pub fn poster_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let k = 0.35 + 0.8 * e.k;
    let fade = shading::linear(ctx, geom, (0.5, 0.0), (0.5, 1.0), &[
        (0.0, Rgb::hex(0x0d2430), 0.45 * k), (0.35, Rgb::hex(0x0d2430), 0.0), (0.5, Rgb::hex(0xffe9b8), 0.0), (1.0, Rgb::hex(0xffd98a), 0.55 * k),
    ]);
    shading::as_light(&fade)
        + &surface(ctx, geom, "poster", |fx| {
            let n = fx.noise(0.5, 0.5, 1);
            fx.specks(n, Rgb::hex(0x0d2430), Rgb::hex(0xffe9b8), 0.35 * k);
        })
}

/// Shadows cut hard from one light, as in cut-out posters.
pub fn long_shadow(fx: &mut Fx, e: &Env) {
    let dark = Rgb::hex(0x0c2029);
    let mut all = vec![];
    for i in (1..=3).rev() {
        let by = i as f64 * (3.0 + 5.0 * e.k);
        let o = fx.offset(In::Alpha, by, by);
        all.push(fx.stain(o, dark, [0.0, 0.0, 0.0, 0.2, 0.0]));
    }
    all.push(In::Source);
    fx.merge(&all);
}

// Playful

/// Heavy ink outline with a solid drop.
pub fn inked(fx: &mut Fx, e: &Env) {
    let ink = Rgb::hex(0x14110f);
    let line = fx.grow(In::Alpha, 3.0);
    let line = fx.stain(line, ink, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let by = 5.0 + 9.0 * e.k;
    let drop = fx.offset(line, by, by);
    let drop = fx.matrix(drop, dimmed(0.9));
    fx.merge(&[drop, line, In::Source]);
}

/// Screened shadow growing towards the lower right, and a bright flash at the upper left.
pub fn comic_dots(_: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let u = geom.unit / 1000.0;
    let a = 0.2 + 0.4 * e.k;
    texture::dots(geom, INK, 22.0 * u, a, |t| 1.5 * t - 0.62)
        + &shading::as_light(&texture::dots(geom, Rgb::WHITE, 22.0 * u, a + 0.2, |t| 0.75 - 2.6 * t))
}

pub fn pop_halo(fx: &mut Fx, e: &Env) {
    let ink = Rgb::hex(0x101014);
    let line = fx.grow(In::Alpha, 3.4);
    let line = fx.stain(line, ink, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let white = fx.grow(In::Alpha, 11.0 + 6.0 * e.k);
    let white = fx.stain(white, Rgb::WHITE, [0.0, 0.0, 0.0, 1.0, 0.0]);
    let white = fx.offset(white, -3.0, -2.0);
    fx.merge(&[white, line, In::Source]);
}

/// White die-cut border, a curled shadow, a hint of gloss.
pub fn die_cut(fx: &mut Fx, e: &Env) {
    let border = 22.0 + 22.0 * e.k;
    let wide = fx.grow(In::Alpha, border * 0.7);
    let wide = fx.blur(wide, border * 0.3);
    let wide = fx.harden(wide, 14.0, -3.0);
    let white = fx.stain(wide, Rgb::hex(0xfdfcf8), [0.0, 0.0, 0.0, 1.0, 0.0]);
    let h = fx.blur(wide, 2.0);
    let white = fx.relief(white, h, 2.4, 0.55);
    let white = fx.comp("in", white, wide);
    let near = fx.shadow(wide, 3.0, 1.5, 3.0, Rgb::hex(0x1a1420), 0.4);
    let far = fx.shadow(wide, 13.0, 6.0, 13.0, Rgb::hex(0x1a1420), 0.42);
    fx.merge(&[far, near, white, In::Source]);
}

pub fn sticker_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    shading::diagonal(ctx, geom, 0.12 + 0.2 * e.k)
}

/// Rubber that was inked unevenly and pressed at a slight angle.
pub fn stamped(fx: &mut Fx, e: &Env) {
    let k = 0.35 + 0.9 * e.k;
    let n = fx.noise(0.06, 0.06, 2);
    let art = fx.displace(In::Source, n, 4.0);
    // Keep only the ink: light parts become transparent.
    let ink = fx.matrix(art, [
        [0.0, 0.0, 0.0, 0.0, 0.11], [0.0, 0.0, 0.0, 0.0, 0.2], [0.0, 0.0, 0.0, 0.0, 0.47],
        [-1.2, 0.0, 0.0, 1.0, 0.14],
    ]);
    let ink = fx.comp("in", ink, art);
    let patchy = fx.noise(0.011, 0.014, 4);
    let speck = fx.noise(0.2, 0.2, 3);
    let mask = fx.arith(patchy, speck, [0.0, 0.6, 0.5, 0.0]);
    let mask = fx.stain(mask, Rgb::BLACK, [-9.0 * k, 0.0, 0.0, 0.0, 1.0 + 5.2 * k]);
    fx.comp("in", ink, mask);
}

/// Waxy crayon: strong colour, paper showing through, flecks at the edges.
pub fn waxy(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let paper = Rgb::hex(0xfbf6ea);
    texture::gaps(ctx, geom, paper, 0.5, -36.0, 0.35 + 0.2 * e.k)
        + &surface(ctx, geom, "crayon", |fx| {
            let n = fx.noise(0.17, 0.17, 2);
            let s = fx.stain(n, paper, [10.0, 0.0, 0.0, 0.0, -6.1 + 0.3 * e.k]);
            fx.matrix(s, dimmed(0.85));
        })
}

/// Fine craze and a cobalt bleed under the glaze of a tile.
pub fn glazed(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    surface(ctx, geom, "glaze", |fx| {
        let n = fx.noise(0.009, 0.05, 4);
        fx.specks(n, Rgb::hex(0x1c3c86), Rgb::WHITE, 0.08 + 0.2 * e.k);
    }) + &texture::cracks(ctx, geom, 0.04 + 0.16 * e.k)
        + &shading::gloss(ctx, geom, 0.12 + 0.3 * e.k)
}

/// Cobalt sinks into the glaze around every stroke.
pub fn cobalt(fx: &mut Fx, e: &Env) {
    let n = fx.noise(0.03, 0.03, 2);
    let art = fx.displace(In::Source, n, 4.0 + 4.0 * e.k);
    let bleed = fx.blur(art, 2.4 + 3.0 * e.k);
    let deep = fx.blend("multiply", art, bleed);
    fx.arith(deep, art, [0.0, 0.5, 0.5, 0.0]);
}

// Plates: see [`super::plate`]

pub fn engraved_figure(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 14.0, 0.7 + 0.5 * e.k);
    plate::contoured(fx, e, art, (COPPER.ink, 3.4), (COPPER.paper, 4.2));
}

pub fn engraved_loose(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 14.0, 0.8);
    let art = plate::contoured(fx, e, art, (COPPER.ink, 2.6), (COPPER.paper, 0.0));
    plate::cut(fx, e, art, &COPPER, 0.0);
}

pub fn copperplate(fx: &mut Fx, e: &Env) {
    plate::cut(fx, e, In::Source, &COPPER, 0.0);
}

pub fn etched_figure(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 15.0, 0.8 + 0.5 * e.k);
    let art = plate::contoured(fx, e, art, (SEPIA.ink, 3.8), (SEPIA.paper, 2.6));
    // Darker around figures, as if they stood in front of a wall.
    let dusk = fx.shadow(In::Alpha, 13.0, 7.0, 9.0, SEPIA.ink, 0.42);
    fx.merge(&[dusk, art]);
}

/// The needle trembles, and the acid bites unevenly.
fn bitten(fx: &mut Fx, e: &Env, art: In) {
    let n = fx.noise(0.045, 0.045, 2);
    let art = fx.displace(art, n, 3.0 + 4.0 * e.k);
    let line = plate::cut(fx, e, art, &SEPIA, 0.22 + 0.3 * e.k);
    let bleed = fx.blur(line, 1.3);
    let soft = fx.blend("multiply", line, bleed);
    let soft = fx.arith(soft, line, [0.0, 0.45, 0.55, 0.0]);
    fx.comp("in", soft, line);
}

pub fn etching(fx: &mut Fx, e: &Env) {
    bitten(fx, e, In::Source);
}

pub fn etched_loose(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 15.0, 0.9);
    let art = plate::contoured(fx, e, art, (SEPIA.ink, 3.0), (SEPIA.paper, 0.0));
    bitten(fx, e, art);
}

pub fn block_figure(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 13.0, 0.75 + 0.4 * e.k);
    plate::contoured(fx, e, art, (BLOCK.ink, 6.0), (BLOCK.paper, 6.0));
}

/// Cut with a knife and pressed by hand: edges wander a little, ink misses in places.
fn pressed(fx: &mut Fx, e: &Env, art: In, p: &Plate) {
    let wobble = fx.noise(0.03, 0.03, 2);
    let art = fx.displace(art, wobble, 5.0 + 6.0 * e.k);
    let print = plate::cut(fx, e, art, p, 0.3 + 0.35 * e.k);
    let fleck = fx.noise(0.17, 0.17, 2);
    let miss = fx.stain(fleck, p.paper, [6.0, 0.0, 0.0, 0.0, -4.5 + 0.35 * e.k]);
    let miss = fx.comp("in", miss, print);
    fx.merge(&[print, miss]);
}

pub fn block_print(fx: &mut Fx, e: &Env) {
    pressed(fx, e, In::Source, &BLOCK);
}

pub fn block_loose(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 13.0, 0.8);
    let art = plate::contoured(fx, e, art, (BLOCK.ink, 4.4), (BLOCK.paper, 0.0));
    pressed(fx, e, art, &BLOCK);
}

/// Light and shade for [`plate::cut`]: only a slow fall, which it turns into swelling lines.
pub fn plate_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    shading::fall(ctx, geom, 0.18, 0.3 + 0.2 * e.k) + &shading::edge(ctx, geom, INK, 26.0, 20.0, 0.34, (0.0, 0.0))
}

/// Fine dark contour that keeps light washes apart.
pub fn hairline(fx: &mut Fx, e: &Env) {
    let ink = Rgb::hex(0x2f2320);
    let gap = fx.grow(In::Alpha, e.at_least(5.6, 1.2));
    let gap = fx.stain(gap, Rgb::hex(0xfdf9ef), [0.0, 0.0, 0.0, 0.92, 0.0]);
    let art = plate::modelled(fx, 15.0, 0.1 + 0.12 * e.k);
    let art = plate::contoured(fx, e, art, (ink, 1.5), (ink, 0.0));
    fx.merge(&[gap, art]);
}

pub fn hairline_loose(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 15.0, 0.1 + 0.12 * e.k);
    plate::contoured(fx, e, art, (Rgb::hex(0x2f2320), 1.3), (INK, 0.0));
}

/// Cobalt line, brushed over a reserve of bare glaze.
pub fn cobalt_figure(fx: &mut Fx, e: &Env) {
    plate::contoured(fx, e, In::Source, (Rgb::hex(0x142862), 3.4), (Rgb::hex(0xf4f6f6), 3.6));
}

/// Printed contour with paper around it, for hatched and coloured prints.
pub fn keyline(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 14.0, 0.16 + 0.14 * e.k);
    plate::contoured(fx, e, art, (Rgb::hex(0x231a18), 3.0), (Rgb::hex(0xf5eedf), 3.4));
}

pub fn keyline_loose(fx: &mut Fx, e: &Env) {
    let art = plate::modelled(fx, 14.0, 0.2);
    plate::contoured(fx, e, art, (Rgb::hex(0x231a18), 2.0), (INK, 0.0));
}

// Small helpers of [`super::craft`]'s styles that reuse the bricks above

/// The outline of a hastily drawn shield.
pub fn quill_outline(_: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let line = Rgb::hex(0x2b1a10);
    format!("<path d=\"{}\" fill=\"none\" stroke=\"{line}\" stroke-width=\"{}\"/>", d(&geom.path), num(e.at_least(15.0, 2.0) * e.u))
}

/// One dark cell around every figure keeps it apart from its ground.
pub fn sprite_figure(fx: &mut Fx, e: &Env) {
    let h = fx.height(0.0, 14.0);
    let lit = fx.relief(In::Source, h, 20.0, 0.7);
    let lit = fx.comp("in", lit, In::Alpha);
    plate::contoured(fx, e, lit, (Rgb::hex(0x18141c), 12.0), (INK, 0.0));
}

pub fn sampler_figure(fx: &mut Fx, e: &Env) {
    let deep = fx.matrix(In::Source, [[0.45, 0.0, 0.0, 0.0, 0.0], [0.0, 0.42, 0.0, 0.0, 0.0], [0.0, 0.0, 0.42, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0, 0.0]]);
    let deep = fx.grow(deep, e.at_least(5.0, 1.0));
    let deep = fx.harden(deep, 4.0, 0.0);
    fx.merge(&[deep, In::Source]);
}

/// Light on one side and dusk on the other, which the grid turns into bands.
pub fn poster_shade(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    shading::edge(ctx, geom, INK, 40.0, 1.0, 0.25 + 0.2 * e.k, (-14.0, -16.0)) + &shading::edge(ctx, geom, Rgb::WHITE, 40.0, 1.0, 0.2, (14.0, 16.0))
}
