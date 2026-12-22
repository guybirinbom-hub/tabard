//! The table of styles.

use super::fx::{Fx, In};
use super::paint::{self, Paint};
use super::{shading, texture, Env};
use crate::color::Rgb;
use crate::geom::Geom;
use crate::render::Ctx;
use crate::util::Info;
use kurbo::BezPath;

#[derive(Clone, Copy)]
pub enum LineColor {
    /// Dark relative of each fill.
    Relative,
    /// The outline colour of the document.
    Chosen,
    /// One colour that belongs to the style.
    Fixed(u32),
    /// Computed from the raw colour being outlined and the style's strength.
    Of(fn(Rgb, f64) -> Rgb),
}

#[derive(Clone, Copy)]
pub struct LineArt {
    pub color: LineColor,
    /// In thousandths of the field.
    pub width: f64,
    pub divisions: bool,
}

type FilterFn = fn(&mut Fx, &Env);
type OverlayFn = fn(&mut Ctx, &Geom, &Env) -> String;

/// A rendering style.
#[derive(Clone, Copy)]
pub struct Kind {
    pub info: Info,
    pub about: &'static str,
    /// Recolours every ink; second argument is the strength.
    pub tone: fn(Rgb, f64) -> Rgb,
    pub field: Paint,
    pub charge: Paint,
    pub line: LineArt,
    /// Applied to a line colour picked by the user.
    pub line_tone: fn(Rgb) -> Rgb,
    /// Filter of each layer, and how far it reaches beyond the layer.
    pub layer: Option<FilterFn>,
    pub reach: f64,
    pub coat: Option<FilterFn>,
    pub whole: Option<FilterFn>,
    /// Drawn over the coat on shields and seals.
    pub over: OverlayFn,
    /// Drawn over the coat on flags.
    pub cloth_over: OverlayFn,
    /// Extra markup along borders between regions, on flags or always.
    pub seam: Option<fn(&BezPath, &Env) -> String>,
    pub seam_always: bool,
    /// Frame for shields and for flags when the document says `auto`.
    pub rim: (&'static str, &'static str),
    /// Frames are cast in relief rather than drawn flat.
    pub moulded: bool,
    /// Page colour that belongs to the style.
    pub page: Option<u32>,
    /// Room around the design.
    pub bleed: f64,
}

fn same(c: Rgb, _: f64) -> Rgb {
    c
}

fn nothing(_: &mut Ctx, _: &Geom, _: &Env) -> String {
    String::new()
}

const BASE: Kind = Kind {
    info: Info::new("", "", ""),
    about: "",
    tone: same,
    field: Paint::Flat,
    charge: Paint::Flat,
    line: LineArt { color: LineColor::Relative, width: 3.0, divisions: true },
    line_tone: |c| c,
    layer: None,
    reach: 0.0,
    coat: None,
    whole: None,
    over: nothing,
    cloth_over: nothing,
    seam: None,
    seam_always: false,
    rim: ("line", "line"),
    moulded: false,
    page: None,
    bleed: 6.0,
};

const KINDS: &[Kind] = &[Kind {
    info: Info::new("armorial", "Armorial", "Heraldic"),
    about: "Damask fields, gilded charges in low relief and a moulded gilt rim; flags become sewn cloth.",
    tone: pigment,
    field: Paint::Tile(paint::diaper),
    charge: Paint::Sheen(1.0, 0.9),
    line: LineArt { color: LineColor::Relative, width: 2.6, divisions: true },
    layer: Some(gilded),
    reach: 40.0,
    over: armorial_light,
    cloth_over: cloth_light,
    seam: Some(shading::stitched_seam),
    rim: ("moulding", "hem"),
    moulded: true,
    bleed: 14.0,
    ..BASE
}];

pub const INFOS: &[Info] = &{
    let mut out = [BASE.info; KINDS.len()];
    let mut i = 0;
    while i < KINDS.len() {
        out[i] = KINDS[i].info;
        i += 1;
    }
    out
};

/// The style with this id, or the default.
pub fn get(id: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.info.id == id).unwrap_or(&KINDS[0])
}

// Armorial

/// Takes the edge off colours no pigment could reach.
fn pigment(c: Rgb, k: f64) -> Rgb {
    let (h, s, l) = c.to_hsl();
    let over = ((s - 0.72) / 0.28).max(0.0) * (1.0 - (2.0 * l - 1.0).abs());
    Rgb::from_hsl(h, s - 0.3 * k * over, l * (1.0 - 0.12 * k * over))
}

/// Low relief with a contact shadow. Ink lines are carved in, so manes and feathers catch light.
fn gilded(fx: &mut Fx, e: &Env) {
    if e.cloth {
        return applique(fx, e);
    }
    let k = 0.4 + 1.2 * e.k;
    let h = fx.height(0.45, 3.4);
    let lit = fx.relief(In::Source, h, 5.0, (0.75 * k).min(1.3));
    let lit = fx.shine(lit, h, 5.0, 22.0, 0.3 * k, Rgb::hex(0xfff0cc));
    let lit = fx.comp("in", lit, In::Alpha);
    let near = fx.shadow(In::Alpha, 2.2, 1.2, 2.6, Rgb::hex(0x0e0504), 0.62);
    let far = fx.shadow(In::Alpha, 8.0, 4.5, 8.5, Rgb::hex(0x0e0504), 0.25 + 0.4 * e.k);
    fx.merge(&[far, near, lit]);
}

/// Cut from cloth and sewn on: satin stitch along the edge, a little thickness, a tight shadow.
fn applique(fx: &mut Fx, e: &Env) {
    let k = 0.4 + 1.2 * e.k;
    let h = fx.height(0.3, 2.0);
    let lit = fx.relief(In::Source, h, 2.6, 0.7 * k);
    let inside = fx.shrink(In::Alpha, 5.0);
    let rim = fx.comp("out", In::Alpha, inside);
    let thread = fx.noise(0.3, 0.09, 1);
    let satin = fx.specks(thread, Rgb::hex(0x0b0710), Rgb::hex(0xfff8e8), 1.5 * k);
    let sheen = fx.stain(rim, Rgb::hex(0xfff8e8), [0.0, 0.0, 0.0, 0.14 * k, 0.0]);
    let satin = fx.comp("in", satin, rim);
    let all = fx.merge(&[lit, sheen, satin]);
    let all = fx.comp("in", all, In::Alpha);
    let near = fx.shadow(In::Alpha, 2.0, 1.0, 2.2, Rgb::hex(0x0e0504), 0.55);
    let far = fx.shadow(In::Alpha, 7.0, 2.5, 5.0, Rgb::hex(0x0e0504), 0.35 * k);
    fx.merge(&[far, near, all]);
}

fn armorial_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let mut s = shading::fall(ctx, geom, 0.09 + 0.09 * e.k, 0.3 + 0.34 * e.k);
    s.push_str(&texture::grain(ctx, geom, 0.12 + 0.12 * e.k));
    s.push_str(&shading::inner_shadow(ctx, geom, 26.0, 13.0, 0.55 + 0.35 * e.k));
    s
}

fn cloth_light(ctx: &mut Ctx, geom: &Geom, e: &Env) -> String {
    let mut s = texture::weave(ctx, geom, 0.18 + 0.22 * e.k);
    s.push_str(&shading::folds(ctx, geom, 0.4 + 0.9 * e.k));
    s
}
