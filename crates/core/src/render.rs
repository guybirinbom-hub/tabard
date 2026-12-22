//! Turns a [`Document`] into SVG.
//!
//! The SVG is self-contained: no fonts, scripts, CSS classes or external references, so any viewer
//! shows it the same way. The outline of the field, regions, ordinaries and so on come from the
//! sibling modules; this file only composes them.

use crate::charges::{self, Look};
use crate::color::{Ink, Rgb};
use crate::externals::{Piece, PieceBox};
use crate::geom::{boolean, BoolOp, Geom};
use crate::model::*;
use crate::style::{StylePlan, Surface};
use crate::svg::{d, matrix, num};
use crate::{arrange, divisions, externals, ordinaries, patterns, shapes, style, text};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Nesting deeper than this is not drawn. Guards against runaway files.
const MAX_DEPTH: usize = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RenderOptions {
    /// Draw helm, supporters, motto and so on.
    pub externals: bool,
    /// Draw the page background.
    pub background: bool,
    /// Skip expensive filters, for live previews while dragging and for thumbnails.
    pub draft: bool,
    /// Longer side in pixels at which the picture will be shown, 0 = unknown. Styles made of fine
    /// lines space them so that small pictures stay legible.
    pub pixels: u32,
    /// Draw nothing but this part of the achievement, cropped to it: pictures for choosing parts.
    pub only: Option<Piece>,
    /// Draw one of three pictures that together show the design with some layers taken out.
    pub lift: Option<Lift>,
}

/// Layers taken out of the picture, so that an editor can move them over the rest without drawing
/// anything again. All three pictures have the view of the whole design. Laid on each other they
/// look like the design, except for effects that reach across layers.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Lift {
    /// Coat that contains the layers.
    pub coat: Vec<CoatStep>,
    pub layers: Vec<u64>,
    pub show: Side,
}

/// Which of the pictures of a [`Lift`] to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    /// Page, field and everything else that the lowest of the layers lies on.
    Under,
    /// The layers alone, not cut off at the edge of their field.
    Held,
    /// What lies over them, on a transparent page: layers, shine, frame and helm.
    Over,
    /// The lifted layers before any light of the design falls on them.
    Bare,
    /// What `Over` shows, over a field of plain grey, 0 black to 255 white. Three of them tell what
    /// light and shade make of any colour below, such as those of `Bare`; see [`Side::shaded`].
    Cast(u8),
}

impl Side {
    /// Lightness of the greys to draw for [`Side::shaded`].
    pub const GREYS: [u8; 3] = [0, 128, 255];

    /// Colour (one channel, 0..1) that `below` turns into under everything that lies over it, given
    /// that of the three greys at the same place. Exact for plain and soft light, which is all that
    /// styles lay over a field.
    pub fn shaded(below: f64, greys: [f64; 3]) -> f64 {
        // How soft light bends a colour; nothing at black and white.
        let bend = |x: f64| (if x <= 0.25 { ((16.0 * x - 12.0) * x + 4.0) * x } else { x.sqrt() }) - x;
        let [black, grey, white] = greys;
        let half = 128.0 / 255.0;
        let light = (grey - black - (white - black) * half) / bend(half);
        (black + (white - black) * below + light * bend(below)).clamp(0.0, 1.0)
    }
}

impl Lift {
    /// Whether what is painted while painting has got to `side` belongs in this picture.
    fn shows(&self, side: Side) -> bool {
        self.show == side || matches!((self.show, side), (Side::Cast(_), Side::Over) | (Side::Bare, Side::Held))
    }
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions { externals: true, background: true, draft: false, pixels: 0, only: None, lift: None }
    }
}

/// Where a layer ended up, for selecting and dragging it in an editor. Document coordinates.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LayerBox {
    pub id: u64,
    /// Coat that contains the layer.
    pub coat: Vec<CoatStep>,
    /// Corners in order (top-left, top-right, bottom-right, bottom-left) before rotation is lost,
    /// so handles can follow a rotated object.
    pub quad: [Point; 4],
    /// Exact outline when cheap to know (ordinaries, insets, drawings), otherwise the quads of
    /// each copy. Non-zero winding.
    pub hit: BezPath,
    /// Box of the enclosing field, which positions are fractions of, in the field's own axes.
    pub field: Rect,
    /// Maps the field's axes to document coordinates (rotation of enclosing insets).
    pub to_doc: Affine,
}

/// One region of a divided field, for click-to-select.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegionBox {
    pub coat: Vec<CoatStep>,
    /// Index into `Coat::parts` that this region uses.
    pub part: usize,
    pub path: BezPath,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RenderOutput {
    pub svg: String,
    /// The `viewBox`: maps the image to document coordinates.
    pub view: Rect,
    /// Bounding box of the main field.
    pub field: Rect,
    /// Back to front.
    pub layers: Vec<LayerBox>,
    pub regions: Vec<RegionBox>,
    /// Parts of the achievement, back to front.
    pub pieces: Vec<PieceBox>,
}

/// Shared state while rendering one document.
pub struct Ctx<'a> {
    pub doc: &'a Document,
    pub opts: RenderOptions,
    pub plan: StylePlan,
    /// What is being painted; styles treat fields and charges differently.
    pub surface: Surface,
    /// Main ink of the thing being drawn, so that [`Ctx::line`] can answer with its relative.
    pub line_ink: Option<Ink>,
    /// Lettering lifted out of the picture, with the height of its capitals; see [`Ctx::lettering`].
    letters: Vec<(f64, String)>,
    defs: String,
    next: u32,
    cache: HashMap<String, String>,
    layers: Vec<LayerBox>,
    regions: Vec<RegionBox>,
    to_doc: Affine,
    /// How far painting has got, for [`RenderOptions::lift`].
    side: Side,
}

impl<'a> Ctx<'a> {
    pub fn new(doc: &'a Document, opts: RenderOptions) -> Ctx<'a> {
        Ctx {
            doc,
            opts,
            plan: StylePlan::default(),
            surface: Surface::Other,
            line_ink: None,
            letters: vec![],
            defs: String::new(),
            next: 0,
            cache: HashMap::new(),
            layers: vec![],
            regions: vec![],
            to_doc: Affine::IDENTITY,
            side: Side::Under,
        }
    }

    /// False for what belongs to another picture of the [`Lift`].
    fn shows(&self) -> bool {
        self.opts.lift.as_ref().is_none_or(|l| l.shows(self.side))
    }

    /// `markup` cut to an outline, except for the fields that lifted layers can be moved out of.
    fn clipped(&mut self, markup: &str, to: &BezPath) -> String {
        if self.side != Side::Held && self.opts.lift.as_ref().is_some_and(|l| l.shows(Side::Held)) {
            return markup.into();
        }
        let clip = self.clip(to);
        format!("<g clip-path=\"url(#{clip})\">{markup}</g>")
    }

    /// Adds a definition (gradient, pattern, filter, clip path, group for `<use>`) once per `key`
    /// and returns its element id. `make` receives the id to use.
    pub fn def(&mut self, key: &str, make: impl FnOnce(&str) -> String) -> String {
        if let Some(id) = self.cache.get(key) {
            return id.clone();
        }
        self.next += 1;
        let id = format!("t{}", self.next);
        self.defs.push_str(&make(&id));
        self.cache.insert(key.into(), id.clone());
        id
    }

    /// Clip path element id for an outline.
    pub fn clip(&mut self, p: &BezPath) -> String {
        let data = d(p);
        self.def(&format!("clip:{data}"), |id| format!("<clipPath id=\"{id}\"><path d=\"{data}\"/></clipPath>"))
    }

    /// Lettering in document coordinates. Styles that redraw everything on a coarse grid would
    /// leave nothing to read, so there it is lifted out, to be drawn last on a finer grid.
    pub fn lettering(&mut self, cap: f64, markup: String) -> String {
        if !style::lifts_letters(self) {
            return markup;
        }
        self.letters.push((cap, markup));
        String::new()
    }

    /// Runs `draw` only to measure what it draws.
    pub fn trial<T>(&mut self, draw: impl FnOnce(&mut Self) -> T) -> T {
        let n = self.letters.len();
        let out = draw(self);
        self.letters.truncate(n);
        out
    }

    fn lifted_letters(&mut self, view: Rect, unit: f64) -> String {
        let letters = std::mem::take(&mut self.letters);
        letters.iter().map(|(cap, markup)| match style::letter_filter(self, view, unit, *cap) {
            Some(f) => format!("<g filter=\"url(#{f})\">{markup}</g>"),
            None => markup.clone(),
        }).collect()
    }

    /// Colour of an ink under the document's palette, ignoring the render style.
    pub fn rgb(&self, ink: Ink) -> Rgb {
        self.doc.palette.resolve(ink)
    }

    /// SVG paint for an ink in the current style (hatching for engravings, toned colour…).
    /// `unit` is the size of the painted thing in local coordinates (see [`Ctx::paint`]).
    pub fn ink(&mut self, ink: Ink, unit: f64) -> String {
        style::ink_paint(self, ink, unit)
    }

    /// SVG paint value for a fill: `"#rrggbb"` or `"url(#id)"`.
    ///
    /// `unit` is the shorter side of the enclosing field measured in the coordinates being drawn
    /// in, so repeats have the same visual size on a scaled-down charge as on the field.
    pub fn paint(&mut self, fill: &Fill, unit: f64) -> String {
        match fill {
            Fill::Solid { ink } => self.ink(*ink, unit),
            Fill::Pattern { .. } => patterns::paint(self, fill, unit),
            Fill::Gradient { a, b, angle, radial } => {
                let (ca, cb) = (style::tone(self, *a), style::tone(self, *b));
                let key = format!("grad:{ca}:{cb}:{angle}:{radial}");
                let stops = format!(
                    "<stop offset=\"0\" stop-color=\"{ca}\"/><stop offset=\"1\" stop-color=\"{cb}\"/>"
                );
                let id = self.def(&key, |id| {
                    if *radial {
                        format!("<radialGradient id=\"{id}\" cx=\".5\" cy=\".5\" r=\".6\">{stops}</radialGradient>")
                    } else {
                        // 0° runs top to bottom.
                        format!(
                            "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\" \
                             gradientTransform=\"rotate({} .5 .5)\">{stops}</linearGradient>",
                            num(*angle)
                        )
                    }
                });
                format!("url(#{id})")
            }
        }
    }

    /// Colour and width (in user units for a top-level field) of ink lines around shapes.
    /// The colour suits the layer being drawn; see [`style::line_for`] for other fills.
    /// Width 0 means the style draws no lines.
    pub fn line(&self) -> (Rgb, f64) {
        (self.line_ink.map_or(self.plan.line_color, |i| style::line_for(self, i)), self.plan.line_width)
    }

    /// Runs `draw` with the surface and line colour that suit something filled with `ink`.
    pub fn painting<T>(&mut self, surface: Surface, ink: Ink, draw: impl FnOnce(&mut Self) -> T) -> T {
        let saved = (self.surface, self.line_ink);
        (self.surface, self.line_ink) = (surface, Some(ink));
        let out = draw(self);
        (self.surface, self.line_ink) = saved;
        out
    }
}

pub fn render(doc: &Document, opts: &RenderOptions) -> RenderOutput {
    let geom = shapes::geom(&doc.shape);
    let mut ctx = Ctx::new(doc, opts.clone());
    ctx.plan = style::plan(&mut ctx, &geom);

    if opts.only.is_some() {
        return render_piece(ctx, &geom);
    }
    let coat = draw_coat(&mut ctx, &doc.coat, &geom, &mut vec![], 0);
    let ext = if opts.externals { externals::draw(&mut ctx, &geom) } else { Default::default() };
    let framed = geom.rect.inflate(ctx.plan.outset, ctx.plan.outset);
    let bounds = ext.bounds.map_or(framed, |b| b.union(framed));

    let margin = doc.background.margin.max(0.0).min(1.0) * bounds.width().max(bounds.height()) + ctx.plan.bleed;
    let view = bounds.inflate(margin, margin);
    style::plan_whole(&mut ctx, view, geom.unit);

    let plan = ctx.plan.clone();
    let filter = |f: &Option<String>| f.as_ref().map(|i| format!(" filter=\"url(#{i})\"")).unwrap_or_default();

    let shown = |side| opts.lift.as_ref().is_none_or(|l| l.shows(side));
    let (under, over) = (shown(Side::Under), shown(Side::Over));
    let mut body = String::new();
    if under {
        body.push_str(&ext.behind);
    }
    // The filter sits outside the clip so that bevels and glows can follow the clipped outline.
    let ground = match opts.lift.as_ref().map(|l| l.show) {
        Some(Side::Cast(v)) => format!("<path d=\"{}\" fill=\"{}\"/>", d(&geom.path), Rgb(v, v, v).css()),
        _ => String::new(),
    };
    let coat = ctx.clipped(&format!("{ground}{coat}{}", if over { &plan.coat_overlay } else { "" }), &geom.path);
    body.push_str(&format!("<g{}>{coat}</g>", if under { filter(&plan.coat_filter) } else { String::new() }));
    if over {
        body.push_str(&style::outline(&mut ctx, &geom));
        body.push_str(&ext.front);
    }
    let letters = ctx.lifted_letters(view, geom.unit);
    // The white edge of a sticker runs around the whole design, not around lifted layers.
    let cut_out = doc.style.kind == "sticker" && opts.lift.as_ref().is_some_and(|l| l.shows(Side::Held));
    let whole = plan.whole_filter.clone().filter(|_| !cut_out);
    let mut body = format!("<g{}>{body}</g>{letters}", filter(&whole));
    if plan.shadow_filter.is_some() && under {
        body = format!("<g{}>{body}</g>", filter(&plan.shadow_filter));
    }

    let mut page = String::new();
    if opts.background && under {
        if let Some(f) = plan.backdrop.as_ref().or(doc.background.fill.as_ref()).filter(|_| !doc.background.transparent) {
            // A style's own page is already the colour it should be.
            let paint = if plan.backdrop.is_some() { ctx.rgb(f.main_ink()).css() } else { ctx.paint(f, geom.unit) };
            page = format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{paint}\"/>",
                num(view.x0), num(view.y0), num(view.width()), num(view.height())
            );
            page.push_str(&style::page_art(&mut ctx, view, geom.unit));
        }
    }
    let svg = format!(
        "{}<title>{}</title><defs>{}</defs>{page}{body}</svg>",
        svg_head(view), crate::svg::esc(&doc.name), ctx.defs
    );
    RenderOutput { svg, view, field: geom.rect, layers: ctx.layers, regions: ctx.regions, pieces: ext.pieces }
}

/// Just one part of the achievement, on a transparent page.
fn render_piece(mut ctx: Ctx, geom: &Geom) -> RenderOutput {
    let ext = externals::draw(&mut ctx, geom);
    let bounds = ext.bounds.unwrap_or(geom.rect);
    let margin = 0.02 * bounds.width().max(bounds.height());
    let view = bounds.inflate(margin, margin);
    style::plan_whole(&mut ctx, view, geom.unit);
    let filter = ctx.plan.whole_filter.as_ref().map(|i| format!(" filter=\"url(#{i})\"")).unwrap_or_default();
    let letters = ctx.lifted_letters(view, geom.unit);
    let svg = format!("{}<defs>{}</defs><g{filter}>{}{}</g>{letters}</svg>", svg_head(view), ctx.defs, ext.behind, ext.front);
    RenderOutput { svg, view, field: geom.rect, layers: vec![], regions: vec![], pieces: ext.pieces }
}

fn svg_head(view: Rect) -> String {
    let (x, y, w, h) = (num(view.x0), num(view.y0), num(view.width()), num(view.height()));
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         viewBox=\"{x} {y} {w} {h}\" width=\"{w}\" height=\"{h}\">"
    )
}

fn draw_coat(ctx: &mut Ctx, coat: &Coat, geom: &Geom, path: &mut Vec<CoatStep>, depth: usize) -> String {
    if depth > MAX_DEPTH {
        return String::new();
    }
    if ctx.opts.lift.as_ref().is_some_and(|l| l.coat == *path) {
        // Quarters can show the same coat again: every copy has its own things under the layers.
        ctx.side = Side::Under;
    }
    let mut out = String::new();
    let default = Part::default();
    let regions = divisions::regions(&coat.division, geom);
    let n = regions.len();
    let single = n == 1;
    for r in &regions {
        let pi = coat.part_index(r.index, r.slot, n);
        let part = coat.parts.get(pi).unwrap_or(&default);
        // Regions overshoot the outline; the exact shape is needed for nested coats and hit tests.
        let exact = if single { geom.path.clone() } else { boolean(&r.path, &geom.path, BoolOp::Intersect) };
        if exact.elements().is_empty() {
            continue;
        }
        match &part.coat {
            Some(c) => {
                let g = Geom::new(exact.clone(), if single { Some(geom.center) } else { None });
                path.push(CoatStep::Part(pi));
                let inner = draw_coat(ctx, c, &g, path, depth + 1);
                path.pop();
                out.push_str(&ctx.clipped(&inner, &g.path));
            }
            None => {
                let paint = ctx.painting(Surface::Field, part.fill.main_ink(), |ctx| ctx.paint(&part.fill, geom.unit));
                // Same-paint stroke closes the antialiasing seam between neighbouring regions.
                let seam = if paint.starts_with('#') && !single {
                    format!(" stroke=\"{paint}\" stroke-width=\"{}\"", num(geom.unit * 0.0015))
                } else {
                    String::new()
                };
                if ctx.shows() {
                    out.push_str(&format!("<path d=\"{}\" fill=\"{paint}\"{seam}/>", d(&r.path)));
                }
                ctx.regions.push(RegionBox { coat: path.clone(), part: pi, path: ctx.to_doc * exact });
            }
        }
    }
    if !single && ctx.shows() {
        for r in &regions {
            let part = coat.parts.get(coat.part_index(r.index, r.slot, n)).unwrap_or(&default);
            out.push_str(&style::division(ctx, &r.path, &part.fill, geom.unit));
        }
    }

    for layer in &coat.layers {
        if !layer.visible {
            continue;
        }
        let lift = ctx.opts.lift.as_ref();
        let held = lift.is_some_and(|l| l.coat == *path && l.layers.contains(&layer.id));
        let within = lift.is_some_and(|l| l.coat.strip_prefix(path.as_slice()).is_some_and(|rest| rest.first() == Some(&CoatStep::Inset(layer.id))));
        if held {
            ctx.side = Side::Held;
        }
        // Arms that hold the lifted layers belong to all pictures and sort out their own parts.
        let shows = within || ctx.shows();
        let first_box = ctx.layers.len();
        let markup = draw_layer(ctx, layer, coat, geom, &regions, path, depth);
        let lifted = matches!(layer.kind, LayerKind::Text(_)) && style::lifts_letters(ctx);
        let markup = if lifted { markup } else { finish_layer(ctx, layer, geom, first_box, markup) };
        let mut attrs = String::new();
        if layer.opacity < 0.999 {
            attrs.push_str(&format!(" opacity=\"{}\"", num(layer.opacity.clamp(0.0, 1.0))));
        }
        if layer.shadow > 0.0 && !ctx.opts.draft {
            let f = style::shadow_filter(ctx, layer.shadow, geom.unit);
            attrs.push_str(&format!(" filter=\"url(#{f})\""));
        }
        let mut markup = format!("<g{attrs}>{markup}</g>");
        if let (LayerKind::Text(t), true) = (&layer.kind, lifted) {
            let clip = ctx.clip(&geom.path);
            markup = format!("<g transform=\"{}\" clip-path=\"url(#{clip})\">{markup}</g>", matrix(ctx.to_doc));
            if shows {
                markup = ctx.lettering(text::cap(t, geom), markup);
            }
        }
        if shows {
            out.push_str(&markup);
        }
        if held {
            ctx.side = Side::Over;
        }
    }
    out
}

/// Applies the style's per-layer effect, limited to the part of the field the layer covers.
fn finish_layer(ctx: &mut Ctx, layer: &Layer, geom: &Geom, at: usize, markup: String) -> String {
    let Some(b) = ctx.layers.get(at) else { return markup };
    let back = ctx.to_doc.inverse();
    let extent = |p: &BezPath| (back * p.clone()).bounding_box();
    let near = geom.rect.inflate(geom.unit * 0.06, geom.unit * 0.06);
    let area = extent(&b.hit).union(extent(&crate::geom::polygon(&b.quad))).intersect(near);
    let first: BezPath = b.hit.elements().iter().take(5).copied().collect();
    let (surface, size) = match &layer.kind {
        LayerKind::Ordinary(_) => (Surface::Ordinary, 1.0),
        LayerKind::Charges(_) => {
            let r = extent(&first);
            (Surface::Charge, r.width().max(r.height()) / geom.unit)
        }
        LayerKind::Text(t) => (Surface::Charge, t.transform.size),
        _ => (Surface::Charge, 0.5),
    };
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return markup;
    }
    let ink = ctx.line_ink.unwrap_or_default();
    match ctx.painting(surface, ink, |ctx| style::layer_filter(ctx, area, geom.unit, size)) {
        Some(f) => format!("<g filter=\"url(#{f})\">{markup}</g>"),
        None => markup,
    }
}

fn draw_layer(
    ctx: &mut Ctx,
    layer: &Layer,
    coat: &Coat,
    geom: &Geom,
    regions: &[divisions::Region],
    path: &mut Vec<CoatStep>,
    depth: usize,
) -> String {
    let to_doc = ctx.to_doc;
    let record = |ctx: &mut Ctx, quad: [Point; 4], hit: BezPath, path: &[CoatStep]| {
        ctx.layers.push(LayerBox {
            id: layer.id,
            coat: path.to_vec(),
            quad: quad.map(|p| to_doc * p),
            hit: to_doc * hit,
            field: geom.rect,
            to_doc,
        });
    };
    match &layer.kind {
        LayerKind::Ordinary(o) => {
            let shape = ordinaries::outline(o, geom);
            let exact = boolean(&shape, &geom.path, BoolOp::Intersect);
            record(ctx, corners(exact.bounding_box()), exact, path);
            counterchange(ctx, o.counterchanged, &o.fill, coat, geom, regions, |ctx, fill| {
                ctx.painting(Surface::Ordinary, fill.main_ink(), |ctx| ordinaries::draw(ctx, o, fill, geom))
            })
        }
        LayerKind::Charges(g) => {
            let look = Look {
                charge: &g.charge,
                fill: &g.fill,
                second: g.second,
                third: g.third,
                proper: g.proper,
                detail: g.detail,
                outline: &g.outline,
                params: g.params,
            };
            let aspect = charges::aspect(ctx.doc, &g.charge, &g.params);
            let places = arrange::places(&g.arrangement, &g.transform, geom, aspect);
            let mut hit = BezPath::new();
            for p in &places {
                let q = quad_of(p, aspect);
                hit.extend(crate::geom::polygon(&q));
            }
            let quad = if places.len() == 1 {
                quad_of(&places[0], aspect)
            } else {
                arrange::frame(&g.arrangement, &g.transform, geom, &places)
            };
            record(ctx, quad, hit, path);
            counterchange(ctx, g.counterchanged, &g.fill, coat, geom, regions, |ctx, fill| {
                let look = Look { fill, ..look };
                ctx.painting(Surface::Charge, fill.main_ink(), |ctx| {
                    places.iter().map(|p| charges::draw(ctx, &look, p, geom.unit)).collect::<String>()
                })
            })
        }
        LayerKind::Text(t) => {
            let art = text::layout_among(ctx.doc, t, &coat.layers, geom);
            record(ctx, art.quad, art.hit.clone(), path);
            ctx.painting(Surface::Text, t.ink, |ctx| text::draw(ctx, t, &art, geom))
        }
        LayerKind::Drawing(dr) => {
            let (outline, quad) = figure_outline(dr, geom);
            record(ctx, quad, outline.clone(), path);
            let fill = dr.fill.as_ref().map_or("none".into(), |f| ctx.painting(Surface::Charge, f.main_ink(), |ctx| ctx.paint(f, geom.unit)));
            let stroke = if dr.stroke.width > 0.0 {
                let c = style::tone(ctx, dr.stroke.ink);
                format!(
                    " stroke=\"{c}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"",
                    num(dr.stroke.width.min(1.0) * geom.unit)
                )
            } else {
                String::new()
            };
            format!("<path d=\"{}\" fill=\"{fill}\"{stroke}/>", d(&outline))
        }
        LayerKind::Inset(i) => {
            let base = shapes::geom(&i.shape);
            let t = &i.transform;
            let c = geom.at(t.x, t.y);
            let k = (t.size.clamp(0.01, 4.0) * geom.unit) / base.rect.width().max(base.rect.height());
            // Everything except rotation goes into the geometry; rotation wraps the drawn group,
            // because fields are measured by their upright box.
            let place = Affine::translate(c.to_vec2())
                * Affine::scale_non_uniform(k * t.stretch.clamp(0.1, 10.0), k)
                * Affine::translate(-base.rect.center().to_vec2());
            let g = base.transformed(place);
            let spin = Affine::rotate_about(t.rotate.to_radians(), c);
            record(ctx, corners(g.rect).map(|p| spin * p), spin * g.path.clone(), path);
            let saved = ctx.to_doc;
            let before = ctx.shows();
            ctx.to_doc = saved * spin;
            path.push(CoatStep::Inset(layer.id));
            let inner = draw_coat(ctx, &i.coat, &g, path, depth + 1);
            path.pop();
            ctx.to_doc = saved;
            let (lc, lw) = ctx.line();
            let mut s = String::new();
            if i.edge.width > 0.0 && before {
                let c = style::tone(ctx, i.edge.ink);
                s.push_str(&format!(
                    "<path d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
                    d(&g.path), num(i.edge.width.min(1.0) * geom.unit * 2.0)
                ));
            }
            s.push_str(&ctx.clipped(&inner, &g.path));
            if lw > 0.0 && ctx.shows() {
                s.push_str(&format!(
                    "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
                    d(&g.path), lc.css(), num(lw)
                ));
            }
            format!("<g transform=\"{}\">{s}</g>", matrix(spin))
        }
    }
}

/// Draws once per slot of a two-part field with the other part's fill, clipped to that slot.
fn counterchange(
    ctx: &mut Ctx,
    on: bool,
    fill: &Fill,
    coat: &Coat,
    geom: &Geom,
    regions: &[divisions::Region],
    mut draw: impl FnMut(&mut Ctx, &Fill) -> String,
) -> String {
    if !on || regions.len() < 2 || coat.parts.len() < 2 {
        return draw(ctx, fill);
    }
    let n = regions.len();
    let mut out = String::new();
    for part in 0..coat.parts.len().min(n) {
        let mut area = BezPath::new();
        for r in regions.iter().filter(|r| coat.part_index(r.index, r.slot, n) == part) {
            area.extend(r.path.iter());
        }
        if area.elements().is_empty() {
            continue;
        }
        // The partner is the other of a pair: 0↔1, 2↔3.
        let other = coat.parts.get(part ^ 1).unwrap_or(&coat.parts[0]);
        let area = boolean(&area, &geom.over().to_path(0.1), BoolOp::Intersect);
        let clip = ctx.clip(&area);
        let f = other.fill.clone();
        let inner = draw(ctx, &f);
        out.push_str(&format!("<g clip-path=\"url(#{clip})\">{inner}</g>"));
    }
    out
}

/// Where one copy of a charge goes: maps the charge's box (centred on the origin, longer side 1)
/// to field coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub center: Point,
    /// Longer side in user units.
    pub size: f64,
    /// Horizontal stretch.
    pub stretch: f64,
    /// Degrees clockwise.
    pub rotate: f64,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Place {
    /// Transform from art coordinates, given the art's bounding box.
    pub fn affine(&self, bbox: Rect) -> Affine {
        let k = self.size / bbox.width().max(bbox.height()).max(1e-9);
        let sx = if self.flip_x { -k } else { k } * self.stretch;
        let sy = if self.flip_y { -k } else { k };
        Affine::translate(self.center.to_vec2())
            * Affine::rotate(self.rotate.to_radians())
            * Affine::scale_non_uniform(sx, sy)
            * Affine::translate(-bbox.center().to_vec2())
    }
}

/// Corners of a placed charge of the given aspect ratio (width / height).
pub fn quad_of(p: &Place, aspect: f64) -> [Point; 4] {
    let (w, h) = if aspect >= 1.0 { (p.size, p.size / aspect) } else { (p.size * aspect, p.size) };
    let w = w * p.stretch;
    let a = Affine::translate(p.center.to_vec2()) * Affine::rotate(p.rotate.to_radians());
    [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, y)| a * Point::new(x / 2.0, y / 2.0))
}

pub fn corners(r: Rect) -> [Point; 4] {
    [Point::new(r.x0, r.y0), Point::new(r.x1, r.y0), Point::new(r.x1, r.y1), Point::new(r.x0, r.y1)]
}

/// Outline of a free drawing in field coordinates, and its selection quad.
pub fn figure_outline(dr: &Drawing, geom: &Geom) -> (BezPath, [Point; 4]) {
    let base = match &dr.figure {
        Figure::Rect { aspect, round } => {
            let a = aspect.clamp(0.01, 100.0);
            let (w, h) = if a >= 1.0 { (1.0, 1.0 / a) } else { (a, 1.0) };
            let r = round.clamp(0.0, 0.5) * w.min(h);
            Rect::from_center_size(Point::ORIGIN, (w, h)).to_rounded_rect(r).to_path(1e-4)
        }
        Figure::Ellipse { aspect } => {
            let a = aspect.clamp(0.01, 100.0);
            let (w, h) = if a >= 1.0 { (1.0, 1.0 / a) } else { (a, 1.0) };
            kurbo::Ellipse::new(Point::ORIGIN, (w / 2.0, h / 2.0), 0.0).to_path(1e-4)
        }
        Figure::Polygon { sides } => {
            let n = (*sides).clamp(3, 64);
            crate::geom::polygon(
                &(0..n)
                    .map(|i| {
                        let a = std::f64::consts::TAU * i as f64 / n as f64 - std::f64::consts::FRAC_PI_2;
                        Point::new(0.5 * a.cos(), 0.5 * a.sin())
                    })
                    .collect::<Vec<_>>(),
            )
        }
        Figure::Star { points, inner } => {
            crate::geom::star(Point::ORIGIN, 0.5, (*points).clamp(2, 100), inner.clamp(0.02, 1.0))
        }
        Figure::Path { points, closed, smooth } => free_path(points, *closed, *smooth),
        other => crate::draw::base(other),
    };
    let a = crate::draw::placement(&dr.transform, geom);
    let quad = corners(base.bounding_box()).map(|p| a * p);
    (a * base, quad)
}

fn free_path(points: &[(f64, f64)], closed: bool, smooth: bool) -> BezPath {
    // The drawing itself is about 1 across; anything far out comes from a broken file.
    let near = |v: f64| v.max(-100.0).min(100.0);
    let pts: Vec<Point> = points.iter().map(|&(x, y)| Point::new(near(x), near(y))).collect();
    let n = pts.len();
    let mut p = BezPath::new();
    if n < 2 {
        return p;
    }
    p.move_to(pts[0]);
    let segments = if closed { n } else { n - 1 };
    for i in 0..segments {
        let at = |k: isize| -> Point {
            if closed { pts[k.rem_euclid(n as isize) as usize] } else { pts[k.clamp(0, n as isize - 1) as usize] }
        };
        let i = i as isize;
        let (a, b) = (at(i), at(i + 1));
        if smooth {
            // Catmull-Rom through the points.
            let c1 = a + (b - at(i - 1)) / 6.0;
            let c2 = b - (at(i + 2) - a) / 6.0;
            p.curve_to(c1, c2, b);
        } else {
            p.line_to(b);
        }
    }
    if closed {
        p.close_path();
    }
    p
}

/// Unit vector for degrees clockwise from up.
pub fn dir(deg: f64) -> Vec2 {
    let a = (deg - 90.0).to_radians();
    Vec2::new(a.cos(), a.sin())
}
