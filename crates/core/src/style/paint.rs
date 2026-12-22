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
    /// The colour in the palette.
    pub raw: Rgb,
    /// Colour of ink lines on it.
    pub line: Rgb,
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
    pub ground: Rgb,
    pub art: String,
}

impl Tile {
    /// No tile: just the plain colour.
    pub const NONE: Tile = Tile { w: 0.0, h: 0.0, turn: 0.0, ground: Rgb::BLACK, art: String::new() };

    fn plain(c: Rgb) -> Tile {
        Tile { w: 100.0, h: 100.0, ground: c, ..Tile::NONE }
    }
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
                raw: ctx.rgb(ink),
                line: super::line_for(ctx, ink),
                tincture: tint::nearest(ink, ctx.rgb(ink)),
                metal,
                ordinary: ctx.surface == Surface::Ordinary,
                charge: !matches!(ctx.surface, Surface::Field | Surface::Ordinary),
                cloth: ctx.plan.cloth,
                k: amount(s),
                seed: s.seed,
            };
            let mut scale = sane(unit, 1e-9, 1e9, 1000.0) / 1000.0;
            if !swatch.charge {
                // Small quarters keep a legible pattern.
                scale = scale.max(0.5);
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
    let key = format!("tile:{place}:{}:{}:{}", t.turn, t.ground, t.art);
    let t = grouped(t);
    let id = ctx.def(&key, |id| {
        format!(
            "<pattern id=\"{id}\" width=\"{}\" height=\"{}\" patternUnits=\"userSpaceOnUse\" \
             patternTransform=\"scale({place}) rotate({})\">\
             <path d=\"M-9 -9H{}V{}H-9Z\" fill=\"{}\"/>{}</pattern>",
            num(t.w), num(t.h), num(t.turn), num(t.w + 9.0), num(t.h + 9.0), t.ground, t.art
        )
    });
    format!("url(#{id})")
}

/// Joins small tiles into bigger ones: renderers snap tiles to pixels, which ruins fine patterns.
fn grouped(t: Tile) -> Tile {
    const ENOUGH: f64 = 70.0;
    let (nx, ny) = ((ENOUGH / t.w).ceil() as usize, (ENOUGH / t.h).ceil() as usize);
    if nx * ny <= 1 {
        return t;
    }
    let mut art = String::with_capacity(nx * ny * (t.art.len() + 40));
    for (x, y) in (0..ny).flat_map(|y| (0..nx).map(move |x| (x, y))) {
        let (x, y) = (num(x as f64 * t.w), num(y as f64 * t.h));
        art.push_str(&format!("<g transform=\"translate({x} {y})\">{}</g>", t.art));
    }
    Tile { w: t.w * nx as f64, h: t.h * ny as f64, art, ..t }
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
    let mut art = String::new();
    for (color, dy) in layers {
        let motif = motif_art(m, *color, width);
        for (x, y) in [(0.5, 0.5), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            art.push_str(&format!("<g transform=\"translate({} {})\">{motif}</g>", num(m.w * x), num(m.h * y + dy)));
        }
    }
    Tile { w: m.w, h: m.h, turn: 0.0, ground: c, art }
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

/// Parallel lines at an angle, `dash` breaks them.
fn ruled(ground: Rgb, line: Rgb, gap: f64, width: f64, turn: f64, dash: Option<f64>) -> Tile {
    let w = dash.map_or(gap, |d| d * 1.5);
    let art = format!(
        "<path d=\"M0 {y}H{}\" stroke=\"{line}\" stroke-width=\"{}\"/>",
        num(dash.unwrap_or(w)), num(width), y = num(gap / 2.0)
    );
    Tile { w, h: gap, turn, ground, art }
}

/// Two sets of lines: one along the tile, one at `turn`.
fn crossed(ground: Rgb, line: Rgb, gap: f64, width: f64, turn: f64, diagonal: bool) -> Tile {
    let g = num(gap);
    let lines = if diagonal {
        // The diagonal closes up on itself when the tile is as wide as it is high.
        format!("M0 {m}H{g}M0 0L{g} {g}", m = num(gap / 2.0))
    } else {
        format!("M0 {m}H{g}M{m} 0V{g}", m = num(gap / 2.0))
    };
    let corner = if diagonal { format!("M-1 {a}L1 {b}M{a} -1L{b} 1", a = num(gap - 1.0), b = num(gap + 1.0)) } else { String::new() };
    let art = format!(
        "<path d=\"{lines}{corner}\" stroke=\"{line}\" stroke-width=\"{}\" fill=\"none\"/>",
        num(width)
    );
    Tile { w: gap, h: gap, turn, ground, art }
}

/// Petra Sancta's system: dots for Or, plain Argent, upright lines Gules, level lines Azure…
pub fn hatching(ground: Rgb, line: Rgb, t: Tincture, gap: f64, width: f64) -> Tile {
    use Tincture::*;
    let one = |turn, dash: Option<f64>| ruled(ground, line, gap, width, turn, dash);
    let dots = |gap: f64, r: f64| {
        let art = format!(
            "<circle cx=\"{q}\" cy=\"{q}\" r=\"{r}\" fill=\"{line}\"/><circle cx=\"{t}\" cy=\"{t}\" r=\"{r}\" fill=\"{line}\"/>",
            q = num(gap / 4.0), t = num(gap * 0.75), r = num(r)
        );
        Tile { w: gap, h: gap, turn: 0.0, ground, art }
    };
    match t {
        Argent => Tile::NONE,
        Or => dots(gap * 1.9, width * 0.95),
        Buff => dots(gap * 2.6, width * 0.95),
        Gules => one(90.0, None),
        Azure => one(0.0, None),
        Vert => one(45.0, None),
        Purpure => one(-45.0, None),
        Sable => crossed(ground, line, gap * 0.82, width * 1.15, 0.0, false),
        Navy => crossed(ground, line, gap * 0.62, width, 0.0, false),
        Tenne => crossed(ground, line, gap * 1.25, width, -45.0, true),
        Brunatre => crossed(ground, line, gap * 1.25, width, 45.0, true),
        Sanguine => crossed(ground, line, gap, width, 45.0, false),
        Murrey => crossed(ground, line, gap * 1.25, width, 90.0, true),
        Celeste => one(0.0, Some(gap * 1.6)),
        Teal => one(45.0, Some(gap * 1.6)),
        Rose | Carnation => one(90.0, Some(gap * 1.6)),
        Orange | Copper => one(90.0, Some(gap * 0.7)),
        Cendree => one(-45.0, Some(gap * 0.9)),
    }
}

/// Hatched in ink on the plain ground.
pub fn hatch(s: &Swatch) -> Tile {
    hatching(s.c, s.line, s.tincture, 13.0 - 3.0 * s.k, 1.7 + 1.0 * s.k)
}

/// Hatching over the colour itself.
pub fn tinted_hatch(s: &Swatch) -> Tile {
    hatching(s.c, s.c.mix(s.line, 0.45 + 0.4 * s.k), s.tincture, 12.0, 1.8)
}

/// Closely ruled, for small solid things.
pub fn hatch_fine(s: &Swatch) -> Tile {
    hatching(s.c, s.c.mix(s.line, 0.25 + 0.3 * s.k), s.tincture, 10.5, 1.8)
}

/// Fine chased lines in metal: a cut with a bright edge.
pub fn chased(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    hatching(s.c, tint::deep(s.c, 0.2 + 0.25 * s.k), s.tincture, 11.0, 2.4)
}

/// Lines at growing angles, more of them the darker the colour: an etcher's shading.
pub fn cross_shading(s: &Swatch) -> Tile {
    let dark = 1.0 - tint::grey(s.raw);
    if dark < 0.12 {
        return Tile::NONE;
    }
    let g = 13.0;
    let w = |from: f64, to: f64| num((0.6 + 1.3 * ((dark - from) / (to - from)).clamp(0.0, 1.0)) * (0.8 + 0.5 * s.k));
    let mut art = String::new();
    let mut add = |path: &str, width: String| {
        art.push_str(&format!("<path d=\"{path}\" stroke=\"{}\" stroke-width=\"{width}\" fill=\"none\"/>", s.line));
    };
    add("M0 3.25H13M0 9.75H13", w(0.1, 0.6));
    if dark > 0.38 {
        add("M0 0L13 13M-1 12L1 14M12 -1L14 1", w(0.38, 0.8));
    }
    if dark > 0.72 {
        add("M6.5 0V13", w(0.6, 0.95));
        add("M0 6.5L6.5 13M6.5 0L13 6.5", w(0.6, 0.95));
    }
    Tile { w: g, h: g, turn: -38.0, ground: s.c, art }
}

/// Cuts of a knife in a wood block: long slivers that swell and taper, never quite level.
pub fn gouged(s: &Swatch) -> Tile {
    let dark = 1.0 - tint::grey(s.raw);
    let (ink, paper) = (Rgb::hex(0x1e1814), Rgb::hex(0xf0e6d0));
    if s.charge {
        // Figures stay solid so that they stand out from the cut ground.
        return Tile::plain(if dark > 0.5 { ink } else { paper });
    }
    let (ground, cut, thick) = match dark {
        d if d > 0.86 => (ink, paper, 1.5 + 1.0 * s.k),
        d if d > 0.5 => (ink, paper, 3.4 + 1.8 * s.k),
        d if d > 0.15 => (paper, ink, 1.8 + 1.0 * s.k),
        _ => return Tile::plain(paper),
    };
    const ROWS: [(f64, f64, f64, f64); 8] = [
        (10.0, 210.0, 1.0, 1.5), (150.0, 250.0, 0.85, -1.0), (60.0, 190.0, 1.1, 0.8), (220.0, 230.0, 0.9, -1.6),
        (110.0, 260.0, 1.05, 1.2), (30.0, 180.0, 0.8, -0.6), (190.0, 240.0, 1.1, 1.4), (80.0, 220.0, 0.95, -1.3),
    ];
    let (w, gap) = (290.0, 13.0);
    let sliver = |x: f64, y: f64, len: f64, t: f64, lean: f64| {
        let (third, t) = (len / 3.0, t * 0.67);
        format!(
            "M{} {}c{} {} {} {} {} {}c{} {} {} {} {} {}Z",
            num(x), num(y), num(third), num(lean - t), num(2.0 * third), num(lean - t), num(len), num(lean),
            num(-third), num(t), num(-2.0 * third), num(t - lean * 0.3), num(-len), num(-lean)
        )
    };
    let mut p = String::new();
    for (i, (x, len, t, lean)) in ROWS.into_iter().enumerate() {
        let y = gap * (i as f64 + 0.5);
        for x in [x, x - w] {
            p.push_str(&sliver(x, y, len, thick * t, lean));
            // A short nick in the space left before the next long cut.
            p.push_str(&sliver(x + len + 12.0, y, w - len - 24.0, thick * t * 0.8, -lean));
        }
    }
    let turn = match s.tincture {
        Tincture::Gules | Tincture::Sanguine | Tincture::Murrey => 90.0,
        Tincture::Vert | Tincture::Tenne => 45.0,
        Tincture::Purpure => -45.0,
        _ => 0.0,
    };
    let h = gap * ROWS.len() as f64;
    Tile { w, h, turn, ground, art: format!("<path d=\"{p}\" fill=\"{cut}\"/>") }
}

/// White vine scrolls on colours, punched patterns in gold leaf.
pub fn illumination(s: &Swatch) -> Tile {
    if s.metal {
        let m = &MOTIFS[1];
        let t = 0.5 + 0.8 * s.k;
        return diaper_tile(s.c, m, 2.2, &[(tint::deep(s.c, 0.45 * t), 0.0), (tint::bright(s.c, 0.8 * t), 1.8)]);
    }
    let white = s.c.mix(Rgb::hex(0xfff6e0), 0.3 + 0.4 * s.k);
    diaper_tile(s.c, &MOTIFS[if s.ordinary { 0 } else { 2 }], 1.7, &[(tint::deep(s.c, 0.4), 1.6), (white, 0.0)])
}

/// Diamond quarries held by thin lead, each pane a shade of its own.
pub fn quarries(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    let (w, h) = (170.0, 236.0);
    let shade = |t: f64| if t > 0.0 { tint::bright(s.c, t) } else { tint::deep(s.c, -t) };
    let mut art = String::new();
    for (x, y, t) in [(0.5, 0.5, 0.1), (0.0, 0.5, -0.12), (1.0, 0.5, -0.12), (0.5, 0.0, 0.03), (0.5, 1.0, 0.03), (0.25, 0.25, 0.14), (0.75, 0.75, -0.1), (0.75, 0.25, 0.0), (0.25, 0.75, 0.07)] {
        let (cx, cy) = (x * w, y * h);
        art.push_str(&format!(
            "<path d=\"M{} {}L{} {}L{} {}L{} {}Z\" fill=\"{}\" stroke=\"#1c1b1d\" stroke-width=\"4.4\"/>",
            num(cx), num(cy - h / 4.0), num(cx + w / 4.0), num(cy), num(cx), num(cy + h / 4.0), num(cx - w / 4.0), num(cy), shade(t)
        ));
    }
    Tile { w, h, turn: 0.0, ground: shade(-0.05), art }
}

/// Fine gold cloud scrolls on enamel.
pub fn wired(s: &Swatch) -> Tile {
    if s.charge || s.cloth && s.k < 0.2 {
        return Tile::NONE;
    }
    let gold = Rgb::hex(0xd8a94a).mix(s.c, 0.6 - 0.45 * s.k);
    let t = diaper_tile(s.c, &MOTIFS[if s.ordinary { 1 } else { 3 }], 1.3, &[(tint::deep(s.c, 0.5), 1.0), (gold, 0.0)]);
    // Wire is bent by hand: large open scrolls.
    let by = if s.ordinary { 1.3 } else { 1.7 };
    Tile { w: t.w * by, h: t.h * by, art: format!("<g transform=\"scale({by})\">{}</g>", t.art), ..t }
}

/// Punched ground of a cast plaque.
pub fn stippled(s: &Swatch) -> Tile {
    if s.charge {
        return Tile::NONE;
    }
    let g = 15.0;
    let (lo, hi) = (tint::deep(s.c, 0.3 + 0.3 * s.k), tint::bright(s.c, 0.25 + 0.3 * s.k));
    let dot = |x: f64, y: f64| {
        format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"3.1\" fill=\"{hi}\"/><circle cx=\"{}\" cy=\"{}\" r=\"2.7\" fill=\"{lo}\"/>", x - 0.7, y - 0.8)
    };
    Tile { w: g, h: g, turn: 0.0, ground: s.c, art: dot(3.75, 3.75) + &dot(11.25, 11.25) }
}

/// Ben-Day dots of the colour on white; solid for charges and very dark or light colours.
pub fn ben_day(s: &Swatch) -> Tile {
    let l = s.c.luminance();
    if s.charge || !(0.02..0.8).contains(&l) {
        return Tile::NONE;
    }
    let g = 26.0;
    let r = num(5.2 + 3.4 * (1.0 - l));
    let dot = |x: f64, y: f64| format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\" fill=\"{}\"/>", s.c);
    let ground = s.c.mix(Rgb::WHITE, 0.8 * (0.5 + 0.5 * s.k));
    let art = dot(6.5, 6.5) + &dot(19.5, 19.5);
    Tile { w: g, h: g, turn: 15.0, ground, art }
}

/// Twill of an embroidered patch, or the threads of satin stitch on charges.
pub fn threads(s: &Swatch) -> Tile {
    let t = 0.3 + 0.7 * s.k;
    let (hi, lo) = (tint::bright(s.c, 0.3 * t), tint::deep(s.c, 0.34 * t));
    if s.charge {
        let g = 5.2;
        let art = format!(
            "<path d=\"M0 .5H60\" stroke=\"{lo}\" stroke-width=\"1.3\"/><path d=\"M0 2.9H60\" stroke=\"{hi}\" stroke-width=\"1.2\"/>"
        );
        return Tile { w: 60.0, h: g, turn: -58.0, ground: s.c, art };
    }
    let art = format!(
        "<path d=\"M0 9L9 0M-2 2L2 -2M7 11L11 7\" stroke=\"{lo}\" stroke-width=\"2.6\"/><path d=\"M2.6 9L9 2.6M-1 3.6L3.6 -1\" stroke=\"{hi}\" stroke-width=\"1.5\"/>"
    );
    Tile { w: 9.0, h: 9.0, turn: 0.0, ground: s.c, art }
}
