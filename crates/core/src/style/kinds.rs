//! What a style consists of. The styles themselves are in [`super::catalog`].

use super::catalog::KINDS;
use super::fx::Fx;
use super::paint::Paint;
use super::Env;
use crate::color::Rgb;
use crate::geom::Geom;
use crate::render::Ctx;
use crate::util::Info;
use kurbo::BezPath;

#[derive(Clone, Copy)]
pub enum LineColor {
    /// Dark relative of each fill.
    Relative,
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
    /// How much of the width depends on the style's strength, 0..1.
    pub swell: f64,
    pub divisions: bool,
}

pub type FilterFn = fn(&mut Fx, &Env);
pub type OverlayFn = fn(&mut Ctx, &Geom, &Env) -> String;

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
    /// Filter of each layer, and how far it reaches beyond the layer.
    pub layer: Option<FilterFn>,
    pub reach: f64,
    /// Same for objects outside the field, which the effects of the coat do not reach.
    pub loose: Option<FilterFn>,
    pub coat: Option<FilterFn>,
    /// Same on flags, if different.
    pub cloth_coat: Option<FilterFn>,
    pub whole: Option<FilterFn>,
    /// `whole` makes sense only for the design in one piece, not for layers lifted out of it.
    pub one_piece: bool,
    /// Cells that `whole` redraws everything in: side in thousandths of the field at strength 0,
    /// what full strength adds, and the least number of pixels. All 0 where there is no grid.
    pub grid: (f64, f64, f64),
    /// Like `whole` for lettering, where `whole` would leave nothing to read.
    pub letters: Option<FilterFn>,
    /// Solid colour of lettering on the field, where letters in outline would be hard to read.
    /// The argument is the raw colour.
    pub type_ink: Option<fn(Rgb) -> Rgb>,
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
    pub page_art: OverlayFn,
    /// Fills are nearly one colour: only lines tell things apart.
    pub bare: bool,
    /// How strongly externals model light and shadow, where [`Kind::charge`] does not tell.
    pub model: Option<f64>,
    /// Room around the design.
    pub bleed: f64,
}

pub fn same(c: Rgb, _: f64) -> Rgb {
    c
}

pub fn nothing(_: &mut Ctx, _: &Geom, _: &Env) -> String {
    String::new()
}

pub const BASE: Kind = Kind {
    info: Info::new("", "", ""),
    about: "",
    tone: same,
    field: Paint::Flat,
    charge: Paint::Flat,
    line: LineArt { color: LineColor::Relative, width: 3.0, swell: 0.0, divisions: true },
    layer: None,
    reach: 0.0,
    loose: None,
    coat: None,
    cloth_coat: None,
    whole: None,
    one_piece: false,
    grid: (0.0, 0.0, 0.0),
    letters: None,
    type_ink: None,
    over: nothing,
    cloth_over: nothing,
    seam: None,
    seam_always: false,
    rim: ("line", "line"),
    moulded: false,
    page: None,
    page_art: nothing,
    bare: false,
    model: None,
    bleed: 6.0,
};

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
