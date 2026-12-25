//! Rendering styles: how colours, lines, lighting and surface look.
//!
//! * [`kinds`] is the table of styles. A style is data plus a few small functions that build
//!   filters or overlays from the bricks in [`fx`].
//! * [`paint`] turns a tincture into a surface: diapered, gilded, hatched…
//! * [`shading`], [`texture`] and [`frames`] can be combined with any style.

mod catalog;
mod craft;
mod drawn;
mod effects;
mod frames;
mod fx;
mod kinds;
mod paint;
mod plate;
mod shading;
mod texture;
mod tint;

use crate::color::{Ink, Rgb};
use crate::geom::Geom;
use crate::model::{Fill, Style};
use crate::render::{Ctx, Side};
use crate::shapes;
use crate::svg::{d, num};
use crate::util::Info;
use fx::Fx;
use kinds::Kind;
use kurbo::{BezPath, Rect};
use paint::Paint;

pub const ALL: &[Info] = kinds::INFOS;
pub const SHADINGS: &[Info] = shading::ALL;
pub const TEXTURES: &[Info] = texture::ALL;
pub const FRAMES: &[Info] = frames::ALL;

/// What the renderer is painting right now. Styles treat a field, which can carry diapering,
/// differently from a charge, which reads better as one piece of gold or enamel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    Field,
    Ordinary,
    Charge,
    /// Lettering, which has to stay readable where styles drop colours.
    Text,
    /// Externals, frames and anything else.
    #[default]
    Other,
}

/// What the style decided for this document. Filters are ids of `<filter>` definitions.
#[derive(Clone, Debug, Default)]
pub struct StylePlan {
    /// Line colour where no particular fill is being outlined; see [`line_for`].
    pub line_color: Rgb,
    /// Ink line width in user units; 0 = no lines.
    pub line_width: f64,
    /// Draw ink lines between regions of a divided field.
    pub division_lines: bool,
    /// Applied to the finished, clipped coat.
    pub coat_filter: Option<String>,
    /// Applied to the whole design including externals; see [`plan_whole`].
    pub whole_filter: Option<String>,
    /// Drop shadow of the whole design, applied after `whole_filter`: a filter that lays the design
    /// on its shadow, and one that gives the shadow alone.
    pub shadow_filter: Option<(String, String)>,
    /// Markup drawn over the coat, inside its outline (shading, texture).
    pub coat_overlay: String,
    /// Replaces the document background.
    pub backdrop: Option<Fill>,
    /// Extra space around the design needed by glows and shadows, user units.
    pub bleed: f64,
    /// How far the frame reaches outside the outline, user units.
    pub outset: f64,
    /// The field is a flag, banner or pennant: show fabric rather than a shield's surface.
    pub cloth: bool,
    /// Pixels per user unit the picture will have, roughly; see [`RenderOptions::pixels`].
    ///
    /// [`RenderOptions::pixels`]: crate::render::RenderOptions::pixels
    pub density: f64,
}

impl crate::scene::Input for StylePlan {
    fn digest(&self, d: &mut crate::util::Digest) {
        // Field by field, so that a new one cannot be forgotten.
        let StylePlan { line_color, line_width, division_lines, coat_filter, whole_filter, shadow_filter, coat_overlay, backdrop, bleed, outset, cloth, density } = self;
        d.text(&format!("{line_color:?}{line_width:?}{division_lines}{coat_filter:?}{whole_filter:?}{shadow_filter:?}{backdrop:?}{bleed:?}{outset:?}{cloth}{density:?}"));
        d.text(coat_overlay);
    }
}

/// Everything the small functions of a style need to know.
pub(crate) struct Env {
    /// One thousandth of the field's unit, in user units.
    pub u: f64,
    /// Strength of the style, 0..1.
    pub k: f64,
    pub seed: u32,
    pub cloth: bool,
    pub draft: bool,
    /// Pixels per user unit.
    pub density: f64,
    /// Side of the style's cells in thousandths of the field; 0 if it has none.
    pub cell: f64,
}

impl Env {
    /// Size in pixels of a length in thousandths of the field.
    pub fn pixels(&self, length: f64) -> f64 {
        length * self.u * self.density
    }

    /// `length`, or more if that is less than `px` pixels.
    pub fn at_least(&self, length: f64, px: f64) -> f64 {
        length.max((px / (self.u * self.density).max(1e-6)).min(8.0 * length))
    }
}

/// Applies a style's colour treatment to fixed colours in artwork.
#[derive(Clone, Copy)]
pub struct Toner {
    tone: fn(Rgb, f64) -> Rgb,
    k: f64,
}

impl Toner {
    pub fn apply(&self, c: Rgb) -> Rgb {
        (self.tone)(c, self.k)
    }
}

pub fn toner(ctx: &Ctx) -> Toner {
    Toner { tone: kind(ctx).tone, k: amount(&ctx.doc.style) }
}

/// `v` limited to `lo..=hi`, with a fallback for NaN and infinities.
pub(crate) fn sane(v: f64, lo: f64, hi: f64, or: f64) -> f64 {
    if v.is_finite() { v.clamp(lo, hi) } else { or }
}

fn amount(s: &Style) -> f64 {
    sane(s.amount, 0.0, 1.0, 0.5)
}

fn env(ctx: &Ctx, unit: f64) -> Env {
    let s = &ctx.doc.style;
    let mut e = Env {
        u: sane(unit, 1e-3, 1e6, 1000.0) / 1000.0,
        k: amount(s),
        seed: s.seed,
        cloth: ctx.plan.cloth,
        draft: ctx.opts.draft,
        density: ctx.plan.density,
        cell: 0.0,
    };
    let (least, more, pixels) = kind(ctx).grid;
    e.cell = e.at_least(least + more * e.k, pixels);
    e
}

/// Pixels per user unit when a field of this size, with everything the document puts around it,
/// fills the picture. An estimate: the exact extent is not known before drawing.
fn density(ctx: &Ctx, geom: &Geom) -> f64 {
    if ctx.opts.pixels == 0 {
        return 1.0;
    }
    let a = &ctx.doc.achievement;
    let around = ctx.opts.externals;
    let wide = if around && (a.supporters.is_some() || a.pavilion.is_some() || a.compartment.is_some()) { 2.6 } else if around && a.mantling.is_some() { 1.5 } else { 1.1 };
    let high = if around && (a.helm.is_some() || a.crest.is_some()) { 1.8 } else { 1.1 };
    let long = (wide * geom.rect.width()).max(high * geom.rect.height());
    sane(ctx.opts.pixels as f64 / long, 1e-3, 1e3, 1.0)
}

fn kind(ctx: &Ctx) -> &'static Kind {
    kinds::get(&ctx.doc.style.kind)
}

/// One-line description of a style, for tooltips.
pub fn describe(kind: &str) -> &'static str {
    kinds::get(kind).about
}

/// What becomes of the colours one chooses. Finished pictures are measured against this in
/// `crates/raster/tests/colours.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colours {
    /// They show as they are, more or less.
    Shown,
    /// One ink: colours differ by the lines that fill them.
    Lines,
    /// The style has colours of its own, and a choice decides which of them.
    Own,
    /// Dark surfaces with lines that glow in the colour.
    Glow,
    /// Only the field is coloured.
    Field,
    /// Nothing is coloured.
    Bare,
}

impl Colours {
    /// Whether a colour one chooses can be recognised in the picture. `field` is whether it is one of
    /// the field, and not of something that lies on it or around it.
    pub fn can_be_seen(self, field: bool) -> bool {
        match self {
            Colours::Shown | Colours::Glow => true,
            Colours::Field => field,
            Colours::Lines | Colours::Own | Colours::Bare => false,
        }
    }
}

pub fn colours(kind: &str) -> Colours {
    match kinds::get(kind).info.id {
        "engraving" | "woodcut" | "etching" => Colours::Lines,
        "monochrome" | "bookplate" | "rubber_stamp" | "gold" | "silver" | "steel" | "bronze" | "wax_seal" | "stone" | "wood" | "leather" | "delft" | "greek_vase"
        | "cameo" | "embossed" | "ink_wash" | "pencil" | "charcoal" | "blueprint" | "hologram" | "stealth" => Colours::Own,
        "neon" => Colours::Glow,
        "banknote" => Colours::Field,
        "line_drawing" => Colours::Bare,
        _ => Colours::Shown,
    }
}

/// Whether the colour of the ink lines belongs to the style, whatever the document asks for.
pub fn has_own_lines(kind: &str) -> bool {
    matches!(kinds::get(kind).line.color, kinds::LineColor::Of(_))
}

/// Whether the style brings a page of its own to lie behind the design.
pub fn has_page(kind: &str) -> bool {
    kinds::get(kind).page.is_some()
}

/// Whether lines are drawn round anything in the design: marks, pieces of the field, or its edge.
pub fn has_lines(doc: &crate::Document) -> bool {
    let k = kinds::get(&doc.style.kind);
    let parts = doc.coat.parts.iter().any(|p| p.coat.is_some());
    // Lead and gold wire cover the line between two pieces.
    let covered = matches!(doc.style.kind.as_str(), "stained_glass" | "enamel");
    let divided = k.line.divisions && !covered && doc.coat.division.kind != "plain";
    !doc.coat.layers.is_empty() || parts || divided || doc.achievement != Default::default() || frame_of(doc) == "line"
}

/// Id of the frame that is drawn, with `auto` replaced by what the style wants.
pub fn frame_of(doc: &crate::Document) -> &str {
    let rim = kinds::get(&doc.style.kind).rim;
    match doc.style.frame.as_str() {
        "auto" if is_cloth(&doc.shape.kind) => rim.1,
        "auto" => rim.0,
        id => id,
    }
}

/// Whether the frame takes [`Style::frame_ink`]. Some are of lead or cloth, or of the lines' colour.
pub fn frame_takes_colour(doc: &crate::Document) -> bool {
    let lines = match kinds::get(&doc.style.kind).line.color {
        kinds::LineColor::Relative => doc.style.outline_ink == Style::default().outline_ink,
        kinds::LineColor::Fixed(_) => false,
        kinds::LineColor::Of(_) => true,
    };
    match frame_of(doc) {
        "none" | "line" | "lead" | "hem" => false,
        "rule" => lines,
        _ => true,
    }
}

/// Whether something besides the lines of [`has_lines`] takes its colour from [`Style::outline_ink`]:
/// the detail of the frame or of charges, or hatching.
pub fn has_inked_detail(doc: &crate::Document) -> bool {
    let figures = doc.coat.layers.iter().any(|l| matches!(l.kind, crate::LayerKind::Charges(_) | crate::LayerKind::Inset(_)));
    figures || doc.coat.parts.iter().any(|p| p.coat.is_some()) || doc.achievement != Default::default() || doc.style.kind == "tinted_engraving" || !matches!(frame_of(doc), "none" | "line" | "lead" | "hem")
}

/// Whether anything in the design is laid at random, so that [`Style::seed`] shows.
pub fn has_grain(style: &Style) -> bool {
    const SMOOTH: &[&str] = &[
        "flat", "bold_outline", "fine_line", "monochrome", "line_drawing", "engraving", "glass", "hologram", "team_crest", "comic", "pop_art", "pixel", "sticker",
    ];
    !SMOOTH.contains(&style.kind.as_str()) || !matches!(style.texture.as_str(), "none" | "halftone" | "scanlines") || style.shading == "creases"
}

/// What a sample of a colour looks like in a style that does not show it as it is.
#[derive(Clone, Debug, PartialEq)]
pub enum Sample {
    Flat(Rgb),
    /// Lines at these angles, 0 being level, or dots. `weight` is the share of ink, 0..1.
    Lines { angles: Vec<f64>, dots: bool, weight: f64, ink: Rgb, paper: Rgb },
}

/// None where the colour shows well enough to need no explanation.
pub fn sample(style: &Style, ink: Ink, raw: Rgb) -> Option<Sample> {
    let k = kinds::get(&style.kind);
    match colours(&style.kind) {
        Colours::Shown | Colours::Field | Colours::Glow => None,
        Colours::Own | Colours::Bare => Some(Sample::Flat((k.tone)(raw, amount(style)))),
        Colours::Lines => {
            let (angles, dots, weight, plate) = plate::sample(k.info.id, tint::nearest(ink, raw), raw);
            Some(Sample::Lines { angles, dots, weight, ink: plate.ink, paper: plate.paper })
        }
    }
}

/// Whether a field shape is made of fabric.
fn is_cloth(shape: &str) -> bool {
    let group = crate::util::find(shapes::ALL, shape).map_or("", |i| i.group).to_ascii_lowercase();
    ["flag", "banner", "pennant", "pennon"].iter().any(|w| group.contains(w))
}

pub fn plan(ctx: &mut Ctx, geom: &Geom) -> StylePlan {
    let k = kind(ctx);
    let style = &ctx.doc.style;
    // Paints and filters built below already depend on this one.
    ctx.plan.cloth = is_cloth(&ctx.doc.shape.kind);
    ctx.plan.density = density(ctx, geom);
    let e = env(ctx, geom.unit);
    let area = geom.rect.inflate(0.08 * geom.unit, 0.08 * geom.unit);

    let mut over = if e.cloth { (k.cloth_over)(ctx, geom, &e) } else { (k.over)(ctx, geom, &e) };
    over.push_str(&texture::overlay(ctx, geom, &style.texture, sane(style.texture_amount, 0.0, 1.0, 0.4)));
    over.push_str(&shading::overlay(ctx, geom, &style.shading, sane(style.shading_amount, 0.0, 1.0, 0.5)));

    let shadow = sane(style.shadow, 0.0, 1.0, 0.0);
    StylePlan {
        line_color: ink_line(k, ctx, None),
        line_width: line_width(k, &e) * geom.unit * 0.001 * sane(style.outline, 0.0, 20.0, 1.0),
        division_lines: k.line.divisions,
        coat_filter: filter(ctx, if e.cloth { k.cloth_coat.or(k.coat) } else { k.coat }, "coat", area, &e),
        whole_filter: None,
        shadow_filter: None,
        coat_overlay: over,
        // An explicit choice of background wins.
        backdrop: k.page.filter(|_| !ctx.doc.background.transparent && ctx.doc.background.fill == crate::model::Background::default().fill).map(|c| Fill::from(Ink::Custom(Rgb::hex(c)))),
        bleed: e.u * (k.bleed + 45.0 * shadow),
        outset: e.u * frames::outset(ctx),
        cloth: e.cloth,
        density: e.density,
    }
}

fn line_width(k: &Kind, e: &Env) -> f64 {
    let w = k.line.width * (1.0 + k.line.swell * (2.0 * e.k - 1.0));
    // Where lines carry the design they must not fade away in small pictures.
    if k.bare { e.at_least(w, 0.75) } else { w }
}

/// Adds the filters of the whole design to the plan once its extent, `view`, is known.
pub fn plan_whole(ctx: &mut Ctx, view: Rect, unit: f64) {
    if ctx.opts.pixels > 0 {
        ctx.plan.density = sane(ctx.opts.pixels as f64 / view.width().max(view.height()), 1e-3, 1e3, 1.0);
    }
    let e = env(ctx, unit);
    let shadow = sane(ctx.doc.style.shadow, 0.0, 1.0, 0.0);
    let whole = kind(ctx).whole.filter(|_| ctx.opts.lift.as_ref().is_none_or(|l| l.show == Side::Under) || !kind(ctx).one_piece);
    ctx.plan.whole_filter = filter(ctx, whole, "whole", view, &e);
    ctx.plan.shadow_filter = (shadow > 0.0).then(|| whole_shadow(ctx, shadow, view, unit));
}

/// Whether what lies over lifted layers has to be below them too, for the sake of the outline.
pub fn one_piece(ctx: &Ctx) -> bool {
    kind(ctx).one_piece
}

/// How layers may be moved about on a design in some style without drawing it anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifting {
    /// [`Side::Bare`] in the light that [`Side::Cast`] tells of: right wherever the layers go.
    Shaded,
    /// [`Side::Held`] under [`Side::Over`], for styles that turn the finished, lit coat into
    /// something else, such as lines of ink. The grain goes along with the layers.
    Lit,
    /// Not at all: the design is one picture, and a layer cut out of it looks wrong.
    Never,
}

/// See `crates/raster/tests/lift.rs`, which tries it with every style.
pub fn lifting(kind: &str) -> Lifting {
    match kind {
        "pixel" | "rubber_stamp" | "risograph" => Lifting::Never,
        "roll_of_arms" | "engraving" | "woodcut" | "linocut" | "etching" | "parchment" | "stained_glass" | "tapestry" | "delft" | "watercolour" | "oil"
        | "ink_wash" | "pencil" | "crayon" | "chalk" | "charcoal" | "neon" | "hologram" | "cross_stitch" => Lifting::Lit,
        _ => Lifting::Shaded,
    }
}

/// Whether lettering is drawn apart from the rest of the picture.
pub fn lifts_letters(ctx: &Ctx) -> bool {
    kind(ctx).letters.is_some() && !ctx.opts.draft
}

/// Paint for lettering on the field, and the plain colour it stands for.
pub fn lettering(ctx: &mut Ctx, ink: Ink, unit: f64) -> (String, Rgb) {
    match kind(ctx).type_ink {
        Some(f) => {
            let c = f(ctx.rgb(ink));
            (c.css(), c)
        }
        None => (ctx.ink(ink, unit), tone(ctx, ink)),
    }
}

/// The style's effect for lettering whose capitals are `cap` high. Comes after [`plan_whole`].
pub fn letter_filter(ctx: &mut Ctx, view: Rect, unit: f64, cap: f64) -> Option<String> {
    let mut e = env(ctx, unit);
    e.cell = e.cell.min(sane(cap / e.u, 1.0, 1e4, 100.0) / 10.0);
    // Below this there is no grid left to see, only broken letters.
    if e.pixels(e.cell) < 1.5 {
        return None;
    }
    filter(ctx, kind(ctx).letters, &format!("letters{}", num(e.cell)), view, &e)
}

fn filter(ctx: &mut Ctx, make: Option<fn(&mut Fx, &Env)>, tag: &str, area: Rect, e: &Env) -> Option<String> {
    let make = make.filter(|_| !e.draft)?;
    let key = format!("fx:{tag}:{}:{area:?}", num(e.u * 1000.0));
    Some(ctx.def(&key, |id| {
        let mut fx = Fx::new(e.u, e.seed);
        make(&mut fx, e);
        fx.finish(id, area)
    }))
}

/// Filter that gives one layer its relief, stitching, glow… `area` is the layer's extent in the
/// coordinates being drawn in, `unit` the unit of the field it sits on, and `size` the size of
/// one object in the layer relative to `unit`: small objects get finer edges.
pub fn layer_filter(ctx: &mut Ctx, area: Rect, unit: f64, size: f64) -> Option<String> {
    object_filter(ctx, kind(ctx).layer, area, unit, size)
}

fn object_filter(ctx: &mut Ctx, make: Option<kinds::FilterFn>, area: Rect, unit: f64, size: f64) -> Option<String> {
    let k = kind(ctx);
    let mut e = env(ctx, unit);
    let margin = (k.reach + 40.0) * e.u;
    e.u *= (sane(size, 0.0, 1.0, 1.0) / 0.4).sqrt().clamp(0.45, 1.0);
    let area = area.inflate(margin, margin);
    let sane_area = [area.x0, area.y0, area.x1, area.y1].iter().all(|v| v.is_finite() && v.abs() < 1e7);
    if !sane_area {
        return None;
    }
    let tag = match ctx.surface {
        Surface::Ordinary => "ordinary",
        Surface::Other => "loose",
        _ => "layer",
    };
    filter(ctx, make, tag, area, &e)
}

/// Wraps markup in the style's layer effect. For externals: call it once per separate object
/// (helm, supporter, scroll) so each gets its own edge and contact shadow.
pub fn relief(ctx: &mut Ctx, markup: &str, area: Rect, unit: f64) -> String {
    if markup.is_empty() {
        return String::new();
    }
    let k = kind(ctx);
    match object_filter(ctx, k.loose.or(k.layer), area, unit, 1.0) {
        Some(f) => format!("<g filter=\"url(#{f})\">{markup}</g>"),
        None => markup.into(),
    }
}

/// How strongly externals should model their own light and shadow: 1 where charges get a sheen,
/// little in flat styles, 0 where tinctures are shown by hatching or tiles.
pub fn modelling(ctx: &Ctx) -> f64 {
    let k = kind(ctx);
    match k.charge {
        _ if k.model.is_some() => k.model.unwrap_or_default(),
        paint::Paint::Sheen(metal, _) => metal.clamp(0.0, 1.0),
        paint::Paint::Flat => 0.3,
        paint::Paint::Tile(_) => 0.0,
    }
}

/// SVG paint for a plain ink; see [`Ctx::ink`].
pub fn ink_paint(ctx: &mut Ctx, ink: Ink, unit: f64) -> String {
    let k = kind(ctx);
    let how = match ctx.surface {
        Surface::Field | Surface::Ordinary => k.field,
        Surface::Text if k.bare && ctx.rgb(ink).luminance() < 0.3 => return line_for(ctx, ink).css(),
        Surface::Text if k.bare => Paint::Flat,
        _ => k.charge,
    };
    paint::paint(ctx, how, ink, unit)
}

/// Flat colour for an ink after the style's colour treatment.
pub fn tone(ctx: &Ctx, ink: Ink) -> Rgb {
    (kind(ctx).tone)(ctx.rgb(ink), amount(&ctx.doc.style))
}

/// Colour of ink lines drawn on, or around, something filled with `paint`. In most styles this is
/// a dark relative of the fill; an outline colour chosen by the user wins where the style's look
/// does not depend on it.
pub fn line_for(ctx: &Ctx, paint: Ink) -> Rgb {
    ink_line(kind(ctx), ctx, Some(paint))
}

/// Colour of highlights drawn on something filled with `paint`.
pub fn light_for(ctx: &Ctx, paint: Ink) -> Rgb {
    let c = tone(ctx, paint);
    if kind(ctx).bare { c } else { tint::bright(c, 1.0) }
}

/// What a style adds to the page behind the design: paper fibres, a blueprint grid…
pub fn page_art(ctx: &mut Ctx, view: Rect, unit: f64) -> String {
    let page = Geom { unit, ..Geom::rect(view) };
    let e = env(ctx, unit);
    (kind(ctx).page_art)(ctx, &page, &e)
}

fn ink_line(k: &Kind, ctx: &Ctx, paint: Option<Ink>) -> Rgb {
    let chosen = ctx.doc.style.outline_ink;
    let custom = chosen != Style::default().outline_ink;
    let fill = tone(ctx, paint.unwrap_or(Ink::T(crate::color::Tincture::Or)));
    let raw = paint.map_or(ctx.rgb(chosen), |p| ctx.rgb(p));
    match k.line.color {
        kinds::LineColor::Relative if custom => ctx.rgb(chosen),
        kinds::LineColor::Relative => tint::ink_on(fill),
        kinds::LineColor::Fixed(c) => {
            let c = if custom { ctx.rgb(chosen).mix(Rgb::hex(c), 0.35) } else { Rgb::hex(c) };
            // Dark ink disappears on black: draw in grey there.
            if fill.luminance() < 0.045 && c.luminance() < 0.06 { fill.mix(Rgb::hex(0x9a8a7c), 0.5) } else { c }
        }
        kinds::LineColor::Of(f) => f(raw, amount(&ctx.doc.style)),
    }
}

/// Border between two regions of a divided field. `path` is one region's outline, which overshoots
/// the field, so only the inner edges show.
pub fn division(ctx: &mut Ctx, path: &BezPath, fill: &Fill, unit: f64) -> String {
    let k = kind(ctx);
    let e = env(ctx, unit);
    let w = ctx.plan.line_width * (unit / 1000.0).clamp(0.3, 1.0);
    let c = line_for(ctx, fill.main_ink());
    let mut out = String::new();
    if ctx.plan.division_lines && w > 0.0 {
        out = format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>",
            d(path), c.css(), num(w * 0.8)
        );
    }
    if let (Some(seam), true) = (k.seam, e.cloth || k.seam_always) {
        out.push_str(&seam(path, &e));
    }
    out
}

/// The line around the field, plus any frame.
pub fn outline(ctx: &mut Ctx, geom: &Geom) -> String {
    frames::draw(ctx, geom)
}

/// Id of a drop shadow filter. `unit` is the size of the field.
pub fn shadow_filter(ctx: &mut Ctx, strength: f64, unit: f64) -> String {
    let s = sane(strength, 0.0, 1.0, 0.0);
    let u = sane(unit, 1e-3, 1e6, 1000.0) / 1000.0;
    ctx.def(&format!("shadow:{}:{}", num(s), num(unit)), |id| {
        // Two shadows: a tight one where the object meets the surface, a soft one around it.
        format!(
            "<filter id=\"{id}\" x=\"-20%\" y=\"-20%\" width=\"150%\" height=\"150%\" color-interpolation-filters=\"sRGB\">\
             <feGaussianBlur in=\"SourceAlpha\" stdDeviation=\"{}\"/><feOffset dx=\"{}\" dy=\"{}\"/>\
             <feColorMatrix type=\"matrix\" values=\"0 0 0 0 .06 0 0 0 0 .03 0 0 0 0 .03 0 0 0 {} 0\" result=\"a\"/>\
             <feGaussianBlur in=\"SourceAlpha\" stdDeviation=\"{}\"/><feOffset dx=\"{}\" dy=\"{}\"/>\
             <feColorMatrix type=\"matrix\" values=\"0 0 0 0 .06 0 0 0 0 .03 0 0 0 0 .03 0 0 0 {} 0\" result=\"b\"/>\
             <feMerge><feMergeNode in=\"b\"/><feMergeNode in=\"a\"/><feMergeNode in=\"SourceGraphic\"/></feMerge></filter>",
            num(3.0 * u), num(2.0 * u), num(3.5 * u), num(0.75 * s),
            num(13.0 * u), num(7.0 * u), num(13.0 * u), num(0.6 * s)
        )
    })
}

/// Shadow under the whole design, as if it hung a little in front of a wall; see
/// [`StylePlan::shadow_filter`].
fn whole_shadow(ctx: &mut Ctx, s: f64, view: Rect, unit: f64) -> (String, String) {
    let u = unit / 1000.0;
    let mut make = |tag: &str, art: &[In]| {
        ctx.def(&format!("whole-shadow:{tag}"), |id| {
            let mut fx = Fx::new(u, 0);
            let near = fx.shadow(In::Alpha, 5.0, 4.0, 6.0, Rgb::hex(0x140c08), 0.55 * s);
            let far = fx.shadow(In::Alpha, 24.0, 12.0, 24.0, Rgb::hex(0x140c08), 0.6 * s);
            fx.merge(&[&[far, near], art].concat());
            fx.finish(id, view)
        })
    };
    (make("both", &[In::Source]), make("alone", &[]))
}

use fx::In;

#[cfg(test)]
mod tests;
