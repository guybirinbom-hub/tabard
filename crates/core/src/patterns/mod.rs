//! Furs and repeating patterns.
//!
//! Each kind draws one [`Tile`] in its own small coordinate system; [`paint`] scales, turns and
//! repeats it. Tiles are drawn past their edges on all sides so that no seam shows.

mod diaper;
mod fur;
mod semy;
mod tile;
mod weave;
mod world;

use crate::color::{Ink, Rgb, Tincture};
use crate::model::Fill;
use crate::render::Ctx;
use crate::style;
use crate::svg::{matrix, num};
use crate::util::Info;
use kurbo::Affine;
use tile::{Tile, Tones};

struct Entry {
    info: Info,
    /// Tinctures the pattern is named for, or simply looks best in.
    inks: (Tincture, Tincture),
    draw: fn(&Tones) -> Tile,
}

const fn entry(
    id: &'static str,
    name: &'static str,
    group: &'static str,
    inks: (Tincture, Tincture),
    draw: fn(&Tones) -> Tile,
) -> Entry {
    Entry { info: Info::new(id, name, group), inks, draw }
}

const TABLES: [&[Entry]; 5] = [fur::ENTRIES, diaper::ENTRIES, semy::ENTRIES, weave::ENTRIES, world::ENTRIES];
const COUNT: usize = {
    let (mut i, mut n) = (0, 0);
    while i < TABLES.len() {
        n += TABLES[i].len();
        i += 1;
    }
    n
};
const INFOS: [Info; COUNT] = {
    let mut out = [Info::new("", "", ""); COUNT];
    let (mut table, mut n) = (0, 0);
    while table < TABLES.len() {
        let mut i = 0;
        while i < TABLES[table].len() {
            out[n] = TABLES[table][i].info;
            i += 1;
            n += 1;
        }
        table += 1;
    }
    out
};

pub const ALL: &[Info] = &INFOS;

fn find(kind: &str) -> Option<&'static Entry> {
    TABLES.iter().flat_map(|t| t.iter()).find(|e| e.info.id == kind)
}

/// Ground and figure to start from when this kind is picked: the fixed tinctures of a named fur
/// (ermine, pean, vair…), otherwise a pair that shows the pattern well. `None` for unknown kinds.
pub fn default_inks(kind: &str) -> Option<(Ink, Ink)> {
    find(kind).map(|e| (e.inks.0.into(), e.inks.1.into()))
}

/// SVG paint for a [`Fill::Pattern`]; see [`Ctx::paint`] for `unit`.
pub fn paint(ctx: &mut Ctx, fill: &Fill, unit: f64) -> String {
    let Fill::Pattern { kind, a, b, scale, angle } = fill else {
        return ctx.ink(fill.main_ink(), unit);
    };
    let Some(e) = find(kind) else {
        return ctx.ink(*a, unit);
    };
    let (a, b): (Rgb, Rgb) = (style::tone(ctx, *a), style::tone(ctx, *b));
    // Smaller tiles would vanish and cost time; larger ones would not show a repeat.
    let scale = if scale.is_finite() { scale.clamp(0.15, 12.0) } else { 1.0 };
    let angle = if angle.is_finite() { angle.rem_euclid(360.0) } else { 0.0 };
    let unit = if unit.is_finite() { unit.abs().clamp(1e-2, 1e6) } else { 1.0 };
    let key = format!("pattern:{kind}:{a}:{b}:{scale}:{angle}:{unit}");
    let id = ctx.def(&key, |id| {
        let t = (e.draw)(&Tones::new(a, b));
        // Tiles are symmetrical about their origin, which sits on the axis of a shield and halfway
        // down a flag.
        let place = Affine::translate((unit / 2.0, unit / 2.0))
            * Affine::rotate(angle.to_radians())
            * Affine::scale(unit * t.size * scale / t.w);
        format!(
            "<pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\" width=\"{w}\" height=\"{h}\" patternTransform=\"{}\">\
             <rect x=\"-{w}\" y=\"-{h}\" width=\"{}\" height=\"{}\" fill=\"{a}\"/>{}</pattern>",
            matrix(place), num(t.w * 3.0), num(t.h * 3.0), t.body, w = num(t.w), h = num(t.h)
        )
    });
    format!("url(#{id})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Coat, Document};
    use crate::render::{render, RenderOptions};

    fn svg(kind: &str, scale: f64, angle: f64) -> String {
        let fill = Fill::Pattern { kind: kind.into(), a: "argent".into(), b: "azure".into(), scale, angle };
        let mut doc = Document::new("t", "heater", Coat::plain(fill));
        // The default style adds patterns of its own.
        doc.style.kind = "flat".into();
        render(&doc, &RenderOptions::default()).svg
    }

    #[test]
    fn every_pattern_draws_with_any_numbers() {
        for i in ALL {
            for v in [1.0, 0.0, -2.0, 1e9, 1e-12, f64::NAN, f64::NEG_INFINITY] {
                let s = svg(i.id, v, v);
                assert!(s.contains("<pattern"), "{}", i.id);
                assert!(!s.contains("NaN") && !s.contains("inf"), "{} at {v}", i.id);
                assert!(s.len() < 200_000, "{} makes {} bytes", i.id, s.len());
            }
        }
    }

    #[test]
    fn unknown_kind_paints_the_ground() {
        assert!(!svg("no such thing", 1.0, 0.0).contains("<pattern"));
        assert_eq!(default_inks("no such thing"), None);
    }

    #[test]
    fn furs_know_their_tinctures() {
        let pair = |a: &str, b: &str| Some((Ink::from(a), Ink::from(b)));
        assert_eq!(default_inks("ermine"), pair("argent", "sable"));
        assert_eq!(default_inks("pean"), pair("sable", "or"));
        assert_eq!(default_inks("vair"), pair("argent", "azure"));
    }

    #[test]
    fn ids_are_unique_and_tiles_sane() {
        let ids: std::collections::HashSet<_> = ALL.iter().map(|i| i.id).collect();
        assert_eq!(ids.len(), ALL.len());
        for e in TABLES.iter().flat_map(|t| t.iter()) {
            let t = (e.draw)(&Tones::new(Rgb::WHITE, Rgb::BLACK));
            assert!(t.w > 0.0 && t.h > 0.0 && t.size > 0.01 && t.size < 1.5, "{}", e.info.id);
        }
    }
}
