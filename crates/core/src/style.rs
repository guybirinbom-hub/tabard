//! Rendering styles: how colours, lines, lighting and surface look.

use crate::color::{Ink, Rgb};
use crate::geom::Geom;
use crate::model::Fill;
use crate::render::Ctx;
use crate::svg::{num, path_stroked};
use crate::util::Info;

pub const ALL: &[Info] = &[Info::new("armorial", "Armorial", "Heraldic")];
pub const SHADINGS: &[Info] = &[Info::new("none", "None", "Shading")];
pub const TEXTURES: &[Info] = &[Info::new("none", "None", "Texture")];
pub const FRAMES: &[Info] = &[Info::new("auto", "Match the style", "Frame"), Info::new("none", "None", "Frame")];

/// What the style decided for this document. Filters are ids of `<filter>` definitions.
#[derive(Clone, Debug, Default)]
pub struct StylePlan {
    pub line_color: Rgb,
    /// Ink line width in user units; 0 = no lines.
    pub line_width: f64,
    /// Draw ink lines between regions of a divided field.
    pub division_lines: bool,
    /// Applied to every layer of a coat separately (relief, stitching).
    pub layer_filter: Option<String>,
    /// Applied to the finished, clipped coat.
    pub coat_filter: Option<String>,
    /// Applied to the whole design including externals.
    pub whole_filter: Option<String>,
    /// Markup drawn over the coat, inside its outline (shading, texture).
    pub coat_overlay: String,
    /// Replaces the document background.
    pub backdrop: Option<Fill>,
    /// Extra space around the design needed by glows and shadows, user units.
    pub bleed: f64,
}

pub fn plan(ctx: &mut Ctx, geom: &Geom) -> StylePlan {
    let s = &ctx.doc.style;
    StylePlan {
        line_color: ctx.rgb(s.outline_ink),
        line_width: geom.unit * 0.004 * s.outline,
        ..Default::default()
    }
}

/// SVG paint for a plain ink; see [`Ctx::ink`].
pub fn ink_paint(ctx: &mut Ctx, ink: Ink, _unit: f64) -> String {
    tone(ctx, ink).css()
}

/// Flat colour for an ink after the style's colour treatment.
pub fn tone(ctx: &Ctx, ink: Ink) -> Rgb {
    ctx.rgb(ink)
}

/// The line around the field, plus any frame.
pub fn outline(ctx: &mut Ctx, geom: &Geom) -> String {
    let (c, w) = ctx.line();
    if w <= 0.0 { String::new() } else { path_stroked(&geom.path, "none", c, w * 2.0) }
}

/// Id of a drop shadow filter. `unit` is the size of the field.
pub fn shadow_filter(ctx: &mut Ctx, strength: f64, unit: f64) -> String {
    let s = strength.clamp(0.0, 1.0);
    ctx.def(&format!("shadow:{s}:{unit}"), |id| {
        format!(
            "<filter id=\"{id}\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\" color-interpolation-filters=\"sRGB\">\
             <feDropShadow dx=\"{0}\" dy=\"{0}\" stdDeviation=\"{1}\" flood-color=\"#000\" flood-opacity=\"{2}\"/></filter>",
            num(unit * 0.006), num(unit * 0.008), num(0.7 * s)
        )
    })
}
