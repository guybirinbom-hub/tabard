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
use crate::scene::{self, Def, Effect, Input, Memo, Node, Scene};
use crate::style::{StylePlan, Surface};
use crate::svg::{d, matrix, num};
use crate::util::Digest;
use crate::{arrange, divisions, externals, ordinaries, patterns, shapes, style, text};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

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
    /// Empty where only the layout was asked for.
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
    /// Definitions by id.
    defs: HashMap<String, Arc<Def>>,
    /// Their ids by the digests of the keys they were asked for with.
    ids: HashMap<u128, String>,
    layers: Vec<LayerBox>,
    regions: Vec<RegionBox>,
    pub(crate) to_doc: Affine,
    /// How far painting has got, for [`RenderOptions::lift`].
    side: Side,
    /// Digest of `doc`.
    doc_key: u128,
    memo: Memo,
}

/// Something that was made, and what else making it added to the context.
struct Made<T> {
    out: T,
    letters: Vec<(f64, String)>,
    defs: HashMap<String, Arc<Def>>,
    layers: Vec<LayerBox>,
    regions: Vec<RegionBox>,
    side: Side,
}

/// Roughly how much memory a made thing takes.
trait Weight {
    fn bytes(&self) -> usize;
}

impl Weight for Vec<Node> {
    fn bytes(&self) -> usize {
        self.iter().map(|n| if let Node::Art(a) = n { a.markup.len() + 200 } else { 0 }).sum()
    }
}

/// Digest of everything about a document that drawing can see.
fn document_key(doc: &Document) -> u128 {
    let Document { version: _, name, notes, shape, coat, achievement, style, palette, background, assets } = doc;
    let mut d = Digest::new();
    d.stored(&(name, notes, shape, coat, achievement, style, palette, background));
    for (key, art) in assets {
        let CustomArt { name: _, body, bbox, tintable, tints, credit: _ } = art;
        d.text(key);
        d.text(body);
        d.stored(&(bbox, tintable, tints));
    }
    d.end()
}

impl<'a> Ctx<'a> {
    pub fn new(doc: &'a Document, opts: RenderOptions) -> Ctx<'a> {
        Ctx::remembering(doc, opts, Memo::default())
    }

    fn remembering(doc: &'a Document, opts: RenderOptions, memo: Memo) -> Ctx<'a> {
        Ctx {
            doc,
            opts,
            plan: StylePlan::default(),
            surface: Surface::Other,
            line_ink: None,
            letters: vec![],
            defs: HashMap::new(),
            ids: HashMap::new(),
            layers: vec![],
            regions: vec![],
            to_doc: Affine::IDENTITY,
            side: Side::Under,
            doc_key: document_key(doc),
            memo,
        }
    }

    /// Digest of everything that what is drawn next can depend on. Taken apart field by field so
    /// that a new field cannot be forgotten.
    fn state(&self, d: &mut Digest) {
        let Ctx { doc: _, opts, plan, surface, line_ink, letters: _, defs: _, ids: _, layers: _, regions: _, to_doc, side, doc_key, memo: _ } = self;
        d.write(&doc_key.to_le_bytes());
        plan.digest(d);
        to_doc.digest(d);
        d.text(&format!("{opts:?}{surface:?}{line_ink:?}{side:?}"));
    }

    /// What `make` makes of `input`, from memory if it was made before in the same circumstances.
    /// `make` cannot see anything that is not in the digest: it captures nothing, and definitions
    /// made elsewhere are unknown to it.
    fn remember<I: Input, T: Weight + Clone + Send + Sync + 'static>(&mut self, what: &str, input: I, make: fn(&mut Ctx, I) -> T) -> T {
        let mut key = Digest::new();
        key.text(what);
        self.state(&mut key);
        input.digest(&mut key);
        let key = key.end();
        let made = self.memo.get::<Made<T>>(key).unwrap_or_else(|| {
            let mut own = Ctx {
                doc: self.doc,
                opts: self.opts.clone(),
                plan: self.plan.clone(),
                letters: vec![],
                defs: HashMap::new(),
                ids: HashMap::new(),
                layers: vec![],
                regions: vec![],
                memo: self.memo.clone(),
                ..*self
            };
            let out = make(&mut own, input);
            let Ctx { letters, defs, layers, regions, side, .. } = own;
            let text = letters.iter().map(|l| l.1.len()).sum::<usize>() + defs.values().map(|d| d.markup.len() + 100).sum::<usize>();
            let boxes = layers.iter().map(|l| l.hit.elements().len()).chain(regions.iter().map(|r| r.path.elements().len())).sum::<usize>() * 56;
            let bytes = out.bytes() + text + boxes;
            let made = Arc::new(Made { out, letters, defs, layers, regions, side });
            self.memo.put(key, made.clone(), bytes);
            made
        });
        self.letters.extend(made.letters.iter().cloned());
        self.defs.extend(made.defs.iter().map(|(id, d)| (id.clone(), d.clone())));
        self.layers.extend(made.layers.iter().cloned());
        self.regions.extend(made.regions.iter().cloned());
        self.side = made.side;
        made.out.clone()
    }

    /// Runs `draw` for something that looks the same in all pictures of a [`Lift`].
    fn whole<T>(&mut self, draw: impl FnOnce(&mut Self) -> T) -> T {
        let (lift, side) = (self.opts.lift.take(), std::mem::replace(&mut self.side, Side::Under));
        let out = draw(self);
        (self.opts.lift, self.side) = (lift, side);
        out
    }

    /// False for what belongs to another picture of the [`Lift`].
    fn shows(&self) -> bool {
        self.shown(self.side)
    }

    fn shown(&self, side: Side) -> bool {
        self.opts.lift.as_ref().is_none_or(|l| l.shows(side) || l.show == Side::Under && side == Side::Over && style::one_piece(self))
    }

    /// `nodes` cut to an outline, except for the fields that lifted layers can be moved out of.
    fn clipped(&mut self, nodes: Vec<Node>, to: &BezPath) -> Node {
        if self.side != Side::Held && self.opts.lift.as_ref().is_some_and(|l| l.shows(Side::Held)) {
            return Node::Group(Effect::None, nodes);
        }
        Node::Group(Effect::Clip(self.clip(to)), nodes)
    }

    /// Markup as pieces of a picture.
    fn pieces(&self, markup: &str) -> Vec<Node> {
        scene::pieces(markup, &self.defs)
    }

    /// Adds a definition (gradient, pattern, filter, clip path, group for `<use>`) once per `key`
    /// and returns its element id. `make` receives the id to use.
    pub fn def(&mut self, key: &str, make: impl FnOnce(&str) -> String) -> String {
        let key = Digest::of(key);
        if let Some(id) = self.ids.get(&key) {
            return id.clone();
        }
        // The id is a digest of the definition, which contains it. No markup has this character.
        const SELF: &str = "\u{1}";
        let markup = make(SELF);
        let id = format!("t{:016x}", Digest::of(&markup) as u64);
        self.defs.entry(id.clone()).or_insert_with(|| Arc::new(Def { markup: markup.replace(SELF, &id), id: id.clone() }));
        self.ids.insert(key, id.clone());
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
    let (scene, mut out) = layout(doc, opts, &Memo::default());
    out.svg = scene.svg();
    out
}

/// A document that holds only what one part of the drawing code can see. Each part is drawn from
/// its own document, so that changes to other things leave it alone.
struct Sight {
    doc: Document,
    key: u128,
}

impl Sight {
    fn new(doc: Document) -> Sight {
        Sight { key: document_key(&doc), doc }
    }

    /// Lets the code that comes next see only this.
    fn show<'a>(&'a self, ctx: &mut Ctx<'a>) {
        (ctx.doc, ctx.doc_key) = (&self.doc, self.key);
    }
}

/// The pieces of a picture, back to front, and where everything in it is, but no SVG. Pieces that
/// are the same as in earlier pictures come from `memo`.
pub fn layout(doc: &Document, opts: &RenderOptions, memo: &Memo) -> (Scene, RenderOutput) {
    memo.turn();
    let geom = shapes::geom(&doc.shape);
    let bare = Document { name: String::new(), notes: String::new(), achievement: Achievement::default(), coat: Coat::default(), background: Background::default(), ..doc.clone() };
    // Frames may pick up the colour of the field, and what is around it tells how large it will be.
    let parts = doc.coat.parts.first().map(|p| Part::from(Fill::from(p.fill.main_ink())));
    let frame = Sight::new(Document { background: doc.background.clone(), achievement: doc.achievement.clone(), coat: Coat { parts: parts.into_iter().collect(), ..Coat::default() }, ..bare.clone() });
    let externals = Sight::new(Document { achievement: doc.achievement.clone(), ..bare.clone() });
    let coat = Sight::new(bare);
    let mut ctx = Ctx::remembering(&frame.doc, opts.clone(), memo.clone());
    ctx.plan = style::plan(&mut ctx, &geom);

    if opts.only.is_some() {
        externals.show(&mut ctx);
        return layout_piece(ctx, &geom);
    }
    coat.show(&mut ctx);
    let mut coat = draw_coat(&mut ctx, &doc.coat, &geom, &mut vec![], 0);
    externals.show(&mut ctx);
    let ext = if opts.externals { draw_externals(&mut ctx, &geom) } else { Around::default() };
    frame.show(&mut ctx);
    let framed = geom.rect.inflate(ctx.plan.outset, ctx.plan.outset);
    let bounds = ext.bounds.map_or(framed, |b| b.union(framed));

    let margin = doc.background.margin.max(0.0).min(1.0) * bounds.width().max(bounds.height()) + ctx.plan.bleed;
    let view = bounds.inflate(margin, margin);
    style::plan_whole(&mut ctx, view, geom.unit);

    let plan = ctx.plan.clone();
    let filtered = |f: &Option<String>, nodes| match f {
        Some(id) => vec![Node::Group(Effect::Filter(id.clone()), nodes)],
        None => nodes,
    };

    let (under, over) = (ctx.shown(Side::Under), ctx.shown(Side::Over));
    let mut body = vec![];
    if under {
        body.extend(ext.behind);
    }
    // The filter sits outside the clip so that bevels and glows can follow the clipped outline.
    let show = opts.lift.as_ref().map(|l| l.show);
    if let Some(Side::Cast(v)) = show {
        coat.splice(0..0, ctx.pieces(&format!("<path d=\"{}\" fill=\"{}\"/>", d(&geom.path), Rgb(v, v, v).css())));
    }
    let light = if show == Some(Side::Bare) { vec![] } else { ctx.pieces(&plan.coat_overlay) };
    let n = light.len();
    coat.extend(light);
    if matches!(show, Some(Side::Held | Side::Over)) && n > 0 {
        // What is lifted, and what lies over it, is lit as in the whole picture.
        coat = vec![Node::Group(Effect::Lit(n), coat)];
    }
    let coat = ctx.clipped(coat, &geom.path);
    // `Bare` and `Cast` are numbers to reckon with, not pictures to look at. The torn edge of
    // parchment runs around the arms, not around lifted layers.
    let treated = under || (matches!(show, Some(Side::Held | Side::Over)) && doc.style.kind != "parchment");
    body.extend(filtered(if treated { &plan.coat_filter } else { &None }, vec![coat]));
    if over {
        body.extend(ctx.whole(|ctx| ctx.remember("outline", &geom, |ctx, geom| {
            let markup = style::outline(ctx, geom);
            ctx.pieces(&markup)
        })));
        body.extend(ext.front);
    }
    let letters = ctx.lifted_letters(view, geom.unit);
    // The white edge of a sticker runs around the whole design, not around lifted layers.
    let cut_out = doc.style.kind == "sticker" && opts.lift.as_ref().is_some_and(|l| l.shows(Side::Held));
    let mut body = filtered(&plan.whole_filter.clone().filter(|_| !cut_out), body);
    body.extend(ctx.pieces(&letters));
    if let (Some((both, alone)), true) = (plan.shadow_filter, under) {
        body = vec![Node::Group(Effect::Shadow { both, alone }, body)];
    }

    let mut nodes = vec![];
    if opts.background && under {
        nodes = ctx.whole(|ctx| ctx.remember("page", (view, geom.unit), draw_page));
    }
    nodes.append(&mut body);
    let scene = Scene { view, title: doc.name.clone(), nodes, defs: ctx.defs };
    (scene, RenderOutput { svg: String::new(), view, field: geom.rect, layers: ctx.layers, regions: ctx.regions, pieces: ext.pieces })
}

/// Just one part of the achievement, on a transparent page.
fn layout_piece(mut ctx: Ctx, geom: &Geom) -> (Scene, RenderOutput) {
    let ext = draw_externals(&mut ctx, geom);
    let bounds = ext.bounds.unwrap_or(geom.rect);
    let margin = 0.02 * bounds.width().max(bounds.height());
    let view = bounds.inflate(margin, margin);
    style::plan_whole(&mut ctx, view, geom.unit);
    let effect = ctx.plan.whole_filter.clone().map_or(Effect::None, Effect::Filter);
    let letters = ctx.lifted_letters(view, geom.unit);
    let mut nodes = vec![Node::Group(effect, [ext.behind, ext.front].concat())];
    nodes.extend(ctx.pieces(&letters));
    let scene = Scene { view, title: String::new(), nodes, defs: ctx.defs };
    (scene, RenderOutput { svg: String::new(), view, field: geom.rect, layers: vec![], regions: vec![], pieces: ext.pieces })
}

fn draw_page(ctx: &mut Ctx, (view, unit): (Rect, f64)) -> Vec<Node> {
    let page = &ctx.doc.background;
    let backdrop = ctx.plan.backdrop.clone();
    let Some(f) = backdrop.as_ref().or(page.fill.as_ref()).filter(|_| !page.transparent) else { return vec![] };
    // A style's own page is already the colour it should be.
    let paint = if backdrop.is_some() { ctx.rgb(f.main_ink()).css() } else { ctx.paint(f, unit) };
    let mut markup = format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{paint}\"/>",
        num(view.x0), num(view.y0), num(view.width()), num(view.height())
    );
    markup.push_str(&style::page_art(ctx, view, unit));
    ctx.pieces(&markup)
}

/// [`externals::Externals`] as pieces of a picture.
#[derive(Clone, Default)]
struct Around {
    behind: Vec<Node>,
    front: Vec<Node>,
    bounds: Option<Rect>,
    pieces: Vec<PieceBox>,
}

impl Weight for Around {
    fn bytes(&self) -> usize {
        self.behind.bytes() + self.front.bytes()
    }
}

fn draw_externals(ctx: &mut Ctx, geom: &Geom) -> Around {
    ctx.whole(|ctx| ctx.remember("externals", geom, |ctx, geom| {
        let ext = externals::draw(ctx, geom);
        Around { behind: ctx.pieces(&ext.behind), front: ctx.pieces(&ext.front), bounds: ext.bounds, pieces: ext.pieces }
    }))
}

impl Input for (Rect, f64) {
    fn digest(&self, d: &mut Digest) {
        self.0.digest(d);
        self.1.digest(d);
    }
}

/// The regions of a field and, for each, exactly what it covers. Regions overshoot the outline;
/// the exact shape is needed for nested coats and hit tests.
type Regions = Arc<Vec<(divisions::Region, BezPath)>>;

impl Weight for Regions {
    fn bytes(&self) -> usize {
        self.iter().map(|(r, exact)| (r.path.elements().len() + exact.elements().len()) * 56 + 100).sum()
    }
}

struct Divided<'a>(&'a Division, &'a Geom);

impl Input for Divided<'_> {
    fn digest(&self, d: &mut Digest) {
        d.stored(self.0);
        self.1.digest(d);
    }
}

fn regions(ctx: &mut Ctx, division: &Division, geom: &Geom) -> Regions {
    ctx.remember("regions", Divided(division, geom), |_, Divided(division, geom)| {
        let regions = divisions::regions(division, geom);
        let single = regions.len() == 1;
        Arc::new(regions.into_iter().map(|r| {
            let exact = if single { geom.path.clone() } else { boolean(&r.path, &geom.path, BoolOp::Intersect) };
            (r, exact)
        }).collect())
    })
}

/// Neighbouring regions with fills of their own.
struct Plain<'a> {
    regions: Vec<(usize, &'a Fill, &'a BezPath, &'a BezPath)>,
    single: bool,
    unit: f64,
    path: &'a [CoatStep],
}

impl Input for Plain<'_> {
    fn digest(&self, d: &mut Digest) {
        let Plain { regions, single, unit, path } = self;
        d.number(regions.len() as u64);
        for (part, fill, over, exact) in regions {
            d.number(*part as u64);
            d.stored(fill);
            over.digest(d);
            exact.digest(d);
        }
        d.number(*single as u64);
        d.float(*unit);
        d.stored(path);
    }
}

fn draw_plain(ctx: &mut Ctx, p: Plain) -> Vec<Node> {
    let mut out = String::new();
    for (part, fill, over, exact) in p.regions {
        let paint = ctx.painting(Surface::Field, fill.main_ink(), |ctx| ctx.paint(fill, p.unit));
        // Same-paint stroke closes the antialiasing seam between neighbouring regions.
        let seam = if paint.starts_with('#') && !p.single {
            format!(" stroke=\"{paint}\" stroke-width=\"{}\"", num(p.unit * 0.0015))
        } else {
            String::new()
        };
        out.push_str(&format!("<path d=\"{}\" fill=\"{paint}\"{seam}/>", d(over)));
        ctx.regions.push(RegionBox { coat: p.path.to_vec(), part, path: ctx.to_doc * exact.clone() });
    }
    ctx.pieces(&out)
}

/// Borders between the regions of a field.
struct Borders<'a>(Vec<(&'a BezPath, &'a Fill)>, f64);

impl Input for Borders<'_> {
    fn digest(&self, d: &mut Digest) {
        d.number(self.0.len() as u64);
        for (path, fill) in &self.0 {
            path.digest(d);
            d.stored(fill);
        }
        d.float(self.1);
    }
}

/// One layer of a coat and what of the coat it depends on.
struct Drawn<'a> {
    layer: &'a Layer,
    /// Without its layers.
    coat: &'a Coat,
    /// Other lettering that this one gives way to.
    texts: &'a [Layer],
    geom: &'a Geom,
    path: &'a [CoatStep],
    depth: usize,
}

impl Input for Drawn<'_> {
    fn digest(&self, d: &mut Digest) {
        let Drawn { layer, coat, texts, geom, path, depth } = self;
        d.stored(&(layer, coat, texts, path));
        geom.digest(d);
        d.number(*depth as u64);
    }
}

fn draw_coat(ctx: &mut Ctx, coat: &Coat, geom: &Geom, path: &mut Vec<CoatStep>, depth: usize) -> Vec<Node> {
    if depth > MAX_DEPTH {
        return vec![];
    }
    if ctx.opts.lift.as_ref().is_some_and(|l| l.coat == *path) {
        // Quarters can show the same coat again: every copy has its own things under the layers.
        ctx.side = Side::Under;
    }
    let mut out = vec![];
    let default = Part::default();
    let regions = regions(ctx, &coat.division, geom);
    let n = regions.len();
    let single = n == 1;
    let mut plain = vec![];
    let draw_these = |ctx: &mut Ctx, out: &mut Vec<Node>, plain: &mut Vec<_>, path: &[CoatStep]| {
        if !plain.is_empty() {
            let drawn = ctx.remember("plain", Plain { regions: std::mem::take(plain), single, unit: geom.unit, path }, draw_plain);
            if ctx.shows() {
                out.extend(drawn);
            }
        }
    };
    for (r, exact) in regions.iter() {
        let pi = coat.part_index(r.index, r.slot, n);
        let part = coat.parts.get(pi).unwrap_or(&default);
        if exact.elements().is_empty() {
            continue;
        }
        let Some(c) = &part.coat else {
            plain.push((pi, &part.fill, &r.path, exact));
            continue;
        };
        draw_these(ctx, &mut out, &mut plain, path);
        let g = Geom::new(exact.clone(), if single { Some(geom.center) } else { None });
        path.push(CoatStep::Part(pi));
        let inner = draw_coat(ctx, c, &g, path, depth + 1);
        path.pop();
        out.push(ctx.clipped(inner, &g.path));
    }
    draw_these(ctx, &mut out, &mut plain, path);
    if !single && ctx.shows() {
        let borders = regions.iter().map(|(r, _)| (&r.path, &coat.parts.get(coat.part_index(r.index, r.slot, n)).unwrap_or(&default).fill)).collect();
        out.extend(ctx.remember("borders", Borders(borders, geom.unit), |ctx, Borders(list, unit)| {
            let markup: String = list.into_iter().map(|(path, fill)| style::division(ctx, path, fill, unit)).collect();
            ctx.pieces(&markup)
        }));
    }

    let bare = Coat { division: coat.division.clone(), parts: coat.parts.clone(), layers: vec![] };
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
        let texts: Vec<Layer> = match &layer.kind {
            LayerKind::Text(t) if t.path.starts_with("circle") => coat.layers.iter().filter(|l| matches!(l.kind, LayerKind::Text(_))).cloned().collect(),
            _ => vec![],
        };
        let input = Drawn { layer, coat: &bare, texts: &texts, geom, path, depth };
        if within {
            // Arms that hold the lifted layers belong to all pictures and sort out their own parts.
            out.extend(ctx.remember("layer", input, draw_one));
        } else {
            let letters = ctx.letters.len();
            let drawn = ctx.whole(|ctx| ctx.remember("layer", input, draw_one));
            if ctx.shows() {
                out.extend(drawn);
            } else {
                ctx.letters.truncate(letters);
            }
        }
        if held {
            ctx.side = Side::Over;
        }
    }
    out
}

fn draw_one(ctx: &mut Ctx, one: Drawn) -> Vec<Node> {
    let (layer, geom) = (one.layer, one.geom);
    let first_box = ctx.layers.len();
    let markup = draw_layer(ctx, &one);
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
        markup = ctx.lettering(text::cap(t, geom), markup);
    }
    ctx.pieces(&markup)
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

fn draw_layer(ctx: &mut Ctx, one: &Drawn) -> String {
    let Drawn { layer, coat, texts, geom, path, depth } = *one;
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
            counterchange(ctx, o.counterchanged, &o.fill, coat, geom, |ctx, fill| {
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
            counterchange(ctx, g.counterchanged, &g.fill, coat, geom, |ctx, fill| {
                let look = Look { fill, ..look };
                ctx.painting(Surface::Charge, fill.main_ink(), |ctx| {
                    places.iter().map(|p| charges::draw(ctx, &look, p, geom.unit)).collect::<String>()
                })
            })
        }
        LayerKind::Text(t) => {
            let art = text::layout_among(ctx.doc, t, texts, geom);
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
            // Everything except rotation and mirroring goes into the geometry; those wrap the drawn group,
            // because fields are measured by their upright box.
            let place = Affine::translate(c.to_vec2())
                * Affine::scale_non_uniform(k * t.stretch.clamp(0.1, 10.0), k)
                * Affine::translate(-base.rect.center().to_vec2());
            let g = base.transformed(place);
            let spin = turn_about(t, c);
            record(ctx, corners(g.rect).map(|p| spin * p), spin * g.path.clone(), path);
            let saved = ctx.to_doc;
            let before = ctx.shows();
            ctx.to_doc = saved * spin;
            let mut path = path.to_vec();
            path.push(CoatStep::Inset(layer.id));
            let inner = draw_coat(ctx, &i.coat, &g, &mut path, depth + 1);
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
            scene::write(&[ctx.clipped(inner, &g.path)], &mut s);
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

/// Turns and mirrors arms about their middle.
pub(crate) fn turn_about(t: &Transform, c: Point) -> Affine {
    let side = |flip: bool| if flip { -1.0 } else { 1.0 };
    Affine::rotate_about(t.rotate.to_radians(), c)
        * Affine::translate(c.to_vec2())
        * Affine::scale_non_uniform(side(t.flip_x), side(t.flip_y))
        * Affine::translate(-c.to_vec2())
}

/// Draws once per slot of a two-part field with the other part's fill, clipped to that slot.
fn counterchange(
    ctx: &mut Ctx,
    on: bool,
    fill: &Fill,
    coat: &Coat,
    geom: &Geom,
    mut draw: impl FnMut(&mut Ctx, &Fill) -> String,
) -> String {
    if !on || coat.parts.len() < 2 {
        return draw(ctx, fill);
    }
    let regions = regions(ctx, &coat.division, geom);
    if regions.len() < 2 {
        return draw(ctx, fill);
    }
    let n = regions.len();
    let mut out = String::new();
    for part in 0..coat.parts.len().min(n) {
        let mut area = BezPath::new();
        for (r, _) in regions.iter().filter(|(r, _)| coat.part_index(r.index, r.slot, n) == part) {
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
