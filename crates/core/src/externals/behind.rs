//! Objects crossed or fanned out behind the field.

use super::art::*;
use super::curve::*;
use super::{figure, scale};
use crate::geom::Geom;
use crate::model::Behind;
use crate::util::Info;
use kurbo::{Affine, Point, Vec2};

pub const BEHINDS: &[Info] = &[
    Info::new("saltire", "Crossed", "Charge"),
    Info::new("pale", "Upright", "Charge"),
    Info::new("saltire_and_pale", "Crossed, one upright", "Charge"),
    Info::new("fan", "Fan of five", "Charge"),
    Info::new("flags", "Flags crossed", "Trophy"),
    Info::new("spears", "Trophy of spears and flags", "Trophy"),
];

/// How far objects reach beyond the field, as a fraction of its unit.
pub const RISE: f64 = 0.24;

/// `peak` is the top of a crown on the field, which upright objects rise above.
pub fn draw(a: &mut Art, b: &Behind, g: &Geom, peak: Option<f64>, u: f64) {
    let c = g.rect.center();
    let (w, h) = (g.rect.width(), g.rect.height());
    // Steeper on tall fields, flatter on wide ones.
    let slant = w.atan2(h).to_degrees().clamp(34.0, 58.0);
    let reach = |deg: f64| {
        let v = Vec2::from_angle((deg - 90.0).to_radians());
        ((w / 2.0) / v.x.abs().max(1e-6)).min((h / 2.0) / v.y.abs().max(1e-6)) + RISE * u
    };
    match b.kind.as_str() {
        "flags" | "spears" => trophy(a, b, c, slant, &reach, u),
        kind => {
            let turns: &[f64] = match kind {
                "pale" => &[0.0],
                "saltire_and_pale" => &[0.0, 1.0, -1.0],
                "fan" => &[0.0, 0.5, -0.5, 1.0, -1.0],
                _ => &[1.0, -1.0],
            };
            for t in turns {
                let deg = slant * t;
                let len = 2.0 * reach(deg);
                if long(a, b, c, deg, len, peak.filter(|_| *t == 0.0), u) {
                    continue;
                }
                let mut f = b.figure.clone();
                f.scale = 1.0;
                // Upright art, turned about the field's centre; the pair mirrors each other.
                let by = scale(b.figure.scale);
                let size = (if *t == 0.0 { 0.55 } else { 0.8 } * u.max(0.45 * w) * by, len * by.min(1.4));
                let up = figure(a.ctx, &f, Point::ORIGIN, size, *t > 0.0, u);
                // Short things slide outwards until their head shows.
                let lift = (len - up.rect.height()).max(0.0) / 2.0;
                let shift = c - up.rect.center() - Vec2::new(0.0, lift);
                let spin = Affine::rotate_about(deg.to_radians(), c);
                a.out.push_str(&format!(
                    "<g transform=\"rotate({} {} {}) translate({} {})\">{}</g>",
                    crate::svg::num(deg), crate::svg::num(c.x), crate::svg::num(c.y), crate::svg::num(shift.x), crate::svg::num(shift.y), up.markup
                ));
                a.grow(spin.transform_rect_bbox(up.rect + shift));
            }
        }
    }
}

/// Draws one of the objects made for this place; false when the charge library has to help.
fn long(a: &mut Art, b: &Behind, c: Point, deg: f64, len: f64, peak: Option<f64>, u: f64) -> bool {
    let k = u / 1000.0;
    let size = scale(b.figure.scale).min(1.6);
    let v = Vec2::from_angle((deg - 90.0).to_radians());
    let low = c - v * (len / 2.0);
    let mut top = c + v * (len / 2.0 + (size - 1.0) * 0.15 * u);
    if let Some(y) = peak {
        top.y = top.y.min(y - 0.16 * u);
    }
    // Anchors show their flukes, everything else its head; pairs mirror each other.
    let side = if (deg > 0.0) != b.figure.flip { 1.0 } else { -1.0 };
    let k = k * size;
    let at = Affine::translate(top.to_vec2()) * Affine::rotate(deg.to_radians()) * Affine::scale_non_uniform(side * k, k);
    a.raised(|a| a.with(at, |a| super::long::draw(a, &b.figure, top.distance(low) / k)))
}

fn trophy(a: &mut Art, b: &Behind, c: Point, slant: f64, reach: &dyn Fn(f64) -> f64, u: f64) {
    let cloth = a.cloth(&b.figure.fill);
    let steel = a.metal(crate::model::Helm::default().metal);
    let gold = a.metal("or".into());
    let wood = a.dye("brunatre".into());
    let k = scale(b.figure.scale).min(1.5);
    let spears: &[(f64, bool)] = if b.kind == "flags" { &[(1.0, true)] } else { &[(0.42, false), (1.12, false), (0.74, true)] };
    for side in [-1.0, 1.0] {
        for &(t, flag) in spears {
            let v = Vec2::from_angle((slant * t * side - 90.0).to_radians());
            let top = c + v * (reach(slant * t) + 0.14 * u * k);
            let low = c - v * (reach(slant * t) - 0.06 * u);
            a.raised(|a| {
                let pole = Spine::from_points(&[low, top]);
                if flag {
                    // Flags fly outwards, away from the field.
                    let size = 0.46 * u * k;
                    let from = 1.0 - size / pole.len;
                    if side > 0.0 {
                        super::crest::waving(a, &pole, from, 0.985, 0.62 * u * k, &cloth);
                    } else {
                        let flip = Affine::new([-1.0, 0.0, 0.0, 1.0, 2.0 * c.x, 0.0]);
                        let mirrored = pole.moved(flip);
                        a.with(flip, |a| super::crest::waving(a, &mirrored, from, 0.985, 0.62 * u * k, &cloth));
                    }
                }
                a.rod(&pole.path(), &wood, 0.016 * u);
                a.with(pole.frame(1.0) * Affine::rotate(std::f64::consts::FRAC_PI_2) * Affine::scale(u / 1000.0), |a| {
                    a.fill(&sym("M0 -132C14 -100 30 -74 28 -48C26 -30 12 -20 10 -6L0 -6"), &steel, LIT);
                    a.tint(&pd("M1 -120L1 -10L8 -10C12 -24 24 -34 25 -50C25 -72 14 -96 1 -120Z"), &steel, -0.4);
                    a.fill(&rect(-13.0, -10.0, 13.0, 12.0), &gold, CYL);
                });
                a.with(pole.frame(0.0) * Affine::rotate(std::f64::consts::FRAC_PI_2) * Affine::scale(u / 1000.0), |a| {
                    a.fill(&sym("M0 -16L12 -16L9 10L0 30"), &gold, CYL);
                });
            });
        }
    }
}
