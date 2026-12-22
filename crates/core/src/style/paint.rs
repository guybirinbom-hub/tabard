//! Surfaces of plain tinctures: sheen, diapering, hatching.

use super::{amount, sane, tint, tone, Surface};
use crate::color::{Ink, Rgb, Tincture};
use crate::render::Ctx;
use crate::svg::num;

/// How a style fills areas of one tincture.
#[derive(Clone, Copy)]
pub enum Paint {
    Flat,
    /// Light at the top left, shade at the bottom right. Strength on metals and on colours.
    Sheen(f64, f64),
    /// A repeating tile, drawn in thousandths of the field.
    Tile(fn(&Swatch) -> Tile),
}

/// What a tile is drawn for.
pub struct Swatch {
    /// The colour as the style shows it.
    pub c: Rgb,
    /// The tincture it is, or comes closest to.
    pub tincture: Tincture,
    pub metal: bool,
    pub ordinary: bool,
    pub charge: bool,
    /// Fabric takes no diapering.
    pub cloth: bool,
    /// Strength of the style.
    pub k: f64,
    pub seed: u32,
}

pub struct Tile {
    pub w: f64,
    pub h: f64,
    /// Degrees.
    pub turn: f64,
    pub art: String,
}

impl Tile {
    /// No tile: just the plain colour.
    pub const NONE: Tile = Tile { w: 0.0, h: 0.0, turn: 0.0, art: String::new() };
}

pub fn paint(ctx: &mut Ctx, how: Paint, ink: Ink, unit: f64) -> String {
    let c = tone(ctx, ink);
    let metal = tint::is_metal(ink, ctx.rgb(ink));
    match how {
        Paint::Flat => c.css(),
        Paint::Sheen(m, f) => sheen(ctx, c, if metal { m } else { f }, metal),
        Paint::Tile(make) => {
            let s = &ctx.doc.style;
            let swatch = Swatch {
                c,
                tincture: tint::nearest(ink, ctx.rgb(ink)),
                metal,
                ordinary: ctx.surface == Surface::Ordinary,
                charge: matches!(ctx.surface, Surface::Charge | Surface::Other),
                cloth: ctx.plan.cloth,
                k: amount(s),
                seed: s.seed,
            };
            let mut scale = sane(unit, 1e-9, 1e9, 1000.0) / 1000.0;
            if !swatch.charge {
                // Small quarters keep a legible pattern.
                scale = scale.max(0.42);
            }
            tile(ctx, &swatch, make, scale)
        }
    }
}

fn tile(ctx: &mut Ctx, s: &Swatch, make: fn(&Swatch) -> Tile, scale: f64) -> String {
    let t = make(s);
    if t.w <= 0.0 {
        return s.c.css();
    }
    let place = format!("{scale:.7}");
    let key = format!("tile:{place}:{}:{}", t.turn, t.art);
    let id = ctx.def(&key, |id| {
        format!(
            "<pattern id=\"{id}\" width=\"{}\" height=\"{}\" patternUnits=\"userSpaceOnUse\" \
             patternTransform=\"scale({place}) rotate({})\">{}</pattern>",
            num(t.w), num(t.h), num(t.turn), t.art
        )
    });
    format!("url(#{id})")
}

/// Gradient across one object. Metals get a warm highlight and a brown shadow, colours stay close
/// to themselves so that enamel reads as enamel.
fn sheen(ctx: &mut Ctx, c: Rgb, by: f64, metal: bool) -> String {
    if by <= 0.0 {
        return c.css();
    }
    let stops: [(f64, Rgb); 4] = if metal {
        [
            (0.0, tint::bright(c, 0.75 * by)),
            (0.42, tint::bright(c, 0.12 * by)),
            (0.72, tint::deep(c, 0.12 * by)),
            (1.0, tint::deep(c, 0.36 * by)),
        ]
    } else {
        [
            (0.0, tint::bright(c, 0.2 * by)),
            (0.4, c),
            (0.7, tint::deep(c, 0.08 * by)),
            (1.0, tint::deep(c, 0.26 * by)),
        ]
    };
    let id = ctx.def(&format!("sheen:{c}:{by}:{metal}"), |id| {
        format!("<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\".35\" y2=\"1\">{}</linearGradient>", stop_list(&stops))
    });
    format!("url(#{id})")
}

pub fn stop_list(stops: &[(f64, Rgb)]) -> String {
    stops.iter().map(|(o, c)| format!("<stop offset=\"{}\" stop-color=\"{c}\"/>", num(*o))).collect()
}

/// One repeating ornament of a half-drop diaper: drawn at the centre and the corners of the tile.
struct Motif {
    w: f64,
    h: f64,
    /// Fine lines.
    lines: &'static str,
    /// Solid leaves and buds.
    solid: &'static str,
    /// Mirrored half of `lines` and `solid`: drawn at x and at -x.
    half_lines: &'static str,
    half_solid: &'static str,
}

const MOTIFS: [Motif; 4] = [
    // Ogees holding a palmette on a stem.
    Motif {
        w: 104.0,
        h: 148.0,
        lines: "M0 46V14",
        solid: "M0 -52C9 -40 11 -28 0 -14C-11 -28 -9 -40 0 -52ZM0 -6C5 0 5 7 0 13C-5 7 -5 0 0 -6ZM0 -83L5 -74L0 -65L-5 -74Z",
        half_lines: "M0 -74C2 -46 48 -36 52 0C48 36 2 46 0 74M0 48C5 30 27 32 33 13C36 1 27 -9 19 -4C13 0 16 9 23 7M0 34C3 20 13 20 14 8",
        half_solid: "M4 -10C10 -24 20 -26 25 -40C31 -26 24 -12 4 -10ZM7 2C15 -7 24 -7 32 -17C34 -5 24 5 7 2ZM3 46C12 38 20 42 26 34C24 46 14 52 3 46Z",
    },
    // Lozengy lattice with quatrefoils and studs at the crossings.
    Motif {
        w: 92.0,
        h: 92.0,
        lines: "M-46 0L0 -46L46 0L0 46Z",
        solid: "M0 -52L6 -46L0 -40L-6 -46ZM46 -6L52 0L46 6L40 0ZM0 -3.4A3.4 3.4 0 1 0 .01 -3.4Z",
        half_lines: "M0 -37L37 0L0 37",
        half_solid: "M0 -5C-9 -11 -8 -24 0 -27C8 -24 9 -11 0 -5ZM5 0C11 -9 24 -8 27 0C24 8 11 9 5 0ZM0 5C9 11 8 24 0 27C-8 24 -9 11 0 5ZM5 -5L14 -8L8 -14ZM5 5L14 8L8 14Z",
    },
    // Roundels of curling vine with trefoils between them.
    Motif {
        w: 108.0,
        h: 187.0,
        lines: "M0 -47A47 47 0 1 1 -.01 -47ZM0 41V6",
        solid: "M0 -32C8 -22 9 -12 0 -2C-9 -12 -8 -22 0 -32ZM0 62C5 56 5 51 0 47C-5 51 -5 56 0 62ZM0 -62C5 -56 5 -51 0 -47C-5 -51 -5 -56 0 -62Z",
        half_lines: "M0 40C3 22 29 30 34 9C36 -4 27 -14 18 -9C11 -4 15 6 22 3M0 22C2 14 10 14 11 6",
        half_solid: "M5 0C9 -14 18 -16 22 -28C30 -16 24 -2 5 0ZM4 38C14 28 20 32 28 24C28 36 16 44 4 38ZM54 -3L59 -10C64 -4 60 2 54 3C48 2 44 -4 49 -10ZM54 3V14",
    },
    // Pomegranates in scalloped ogees, after late medieval velvet.
    Motif {
        w: 136.0,
        h: 200.0,
        lines: "M0 60V32M0 -22V24M-11 -10L11 16M11 -10L-11 16M-19 2C-14 -8 -8 -14 0 -22C8 -14 14 -8 19 2C20 18 12 28 0 32C-12 28 -20 18 -19 2Z",
        solid: "M0 -60C8 -46 8 -36 0 -26C-8 -36 -8 -46 0 -60Z",
        half_lines: "M0 -100C4 -62 60 -48 68 0C60 48 4 62 0 100M0 -88C6 -58 50 -40 57 0C50 40 6 58 0 88M0 62C8 44 40 48 44 20C45 6 34 0 28 7C25 13 32 18 36 14",
        half_solid: "M5 -28C10 -40 18 -42 21 -54C28 -42 20 -28 5 -28ZM15 -20C22 -30 32 -30 38 -40C41 -28 30 -16 15 -20ZM5 60C16 52 24 58 32 50C30 64 16 70 5 60ZM22 -4C30 -12 38 -8 46 -16C46 -4 34 4 22 -4Z",
    },
];

fn motif_art(m: &Motif, color: Rgb, width: f64) -> String {
    let half = |flip: &str| {
        format!(
            "<g{flip}><path d=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>\
             <path d=\"{}\" fill=\"{color}\"/></g>",
            m.half_lines, num(width), m.half_solid
        )
    };
    format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>\
         <path d=\"{}\" fill=\"{color}\"/>{}{}",
        m.lines, num(width), m.solid, half(""), half(" transform=\"scale(-1 1)\"")
    )
}

/// `layers` are colour and vertical offset, back to front.
fn diaper_tile(c: Rgb, m: &Motif, width: f64, layers: &[(Rgb, f64)]) -> Tile {
    let mut art = format!("<rect width=\"{}\" height=\"{}\" fill=\"{c}\"/>", m.w, m.h);
    for (color, dy) in layers {
        let motif = motif_art(m, *color, width);
        for (x, y) in [(0.5, 0.5), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            art.push_str(&format!("<g transform=\"translate({} {})\">{motif}</g>", num(m.w * x), num(m.h * y + dy)));
        }
    }
    Tile { w: m.w, h: m.h, turn: 0.0, art }
}

/// Motifs differ between field and ordinaries and between metals and colours, as painters did.
fn motif(s: &Swatch) -> &'static Motif {
    &MOTIFS[(s.seed as usize + 3 + s.ordinary as usize + 2 * s.metal as usize) % MOTIFS.len()]
}

/// Diapering a little lighter than the field with a soft shadow, like brocade or tooled gesso.
pub fn diaper(s: &Swatch) -> Tile {
    if s.cloth {
        return Tile::NONE;
    }
    let t = 0.2 + 1.0 * s.k;
    let (light, dark) = if s.metal {
        (tint::bright(s.c, 0.3 * t), tint::deep(s.c, 0.17 * t))
    } else if s.c.luminance() < 0.03 {
        (s.c.mix(Rgb::hex(0x8d8292), 0.13 * t), s.c.darken(0.35 * t))
    } else {
        (tint::bright(s.c, 0.15 * t), tint::deep(s.c, 0.17 * t))
    };
    diaper_tile(s.c, motif(s), 2.6, &[(dark, 1.7), (light, 0.0)])
}
