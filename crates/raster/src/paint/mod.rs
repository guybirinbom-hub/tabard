//! Draws parsed SVG.
//!
//! The walk through the tree, and what every element looks like, follow resvg by the Resvg Authors
//! (Apache-2.0 or MIT). It is done again here to draw only the part of a picture that is wanted and
//! to put layers and textures down without sending every pixel through a general sampler.

mod area;
mod blend;
mod clip;
mod cover;
mod filter;
mod ramp;
mod relief;
mod tile;

pub(crate) use area::Area;
pub(crate) use blend::{strengthen, Mode};
use blend::{cut, lay};

use resvg::{tiny_skia, usvg};
use tiny_skia::{Pixmap, Transform};
use usvg::{Group, Node};

/// Some of the pixels of a picture. Coordinates are those of the whole picture.
pub(crate) struct Canvas {
    pub area: Area,
    pub pix: Pixmap,
}

impl Canvas {
    pub fn new(area: Area) -> Option<Canvas> {
        Some(Canvas { area, pix: Pixmap::new(area.width(), area.height())? })
    }

    pub fn bytes(&self) -> usize {
        self.area.pixels() * 4
    }

    /// Replaces the pixels of an area by those of `data`, which holds just that area.
    pub fn put(&mut self, area: Area, data: &[u8]) {
        let Some(both) = self.area.meet(area) else { return };
        for y in both.y0..both.y1 {
            self.pix.data_mut()[self.area.row(y, both)].copy_from_slice(&data[area.row(y, both)]);
        }
    }

    /// Lays another part of the picture on this.
    pub fn lay(&mut self, top: &Canvas, mode: Mode) {
        lay(&mut self.pix, self.area, &top.pix, top.area, self.area, 1.0, mode);
    }

    /// The box around all pixels of `other` that cover more or less than they do here.
    pub fn apart(&self, other: &Canvas) -> Option<Area> {
        let both = self.area.meet(other.area)?;
        let mut all: Option<Area> = None;
        for y in both.y0..both.y1 {
            let (a, b) = (&self.pix.data()[self.area.row(y, both)], &other.pix.data()[other.area.row(y, both)]);
            let differ = |(a, b): (&[u8], &[u8])| a[3] != b[3];
            let mut pairs = a.chunks_exact(4).zip(b.chunks_exact(4));
            if let Some(from) = pairs.clone().position(differ) {
                let to = pairs.rposition(differ).unwrap_or(from);
                let here = Area { x0: both.x0 + from as i32, y0: y, x1: both.x0 + to as i32 + 1, y1: y + 1 };
                all = Some(all.map_or(here, |a| a.union(here)));
            }
        }
        all
    }

    /// Lets `light` fall on what is here and nowhere else.
    pub fn lit(&mut self, light: impl FnOnce(&mut Canvas)) {
        let cover: Vec<u8> = self.pix.data().chunks_exact(4).map(|p| p[3]).collect();
        strengthen(self.pix.data_mut());
        self.pix.data_mut().chunks_exact_mut(4).filter(|p| p[3] != 0).for_each(|p| p[3] = 255);
        light(self);
        cut(self.pix.data_mut(), &cover);
    }

    /// From picture to pixmap.
    fn local(&self, t: Transform) -> Transform {
        t.post_translate(-self.area.x0 as f32, -self.area.y0 as f32)
    }
}

/// Draws `area` of a picture. `most` is as far out as a filter may reach.
pub(crate) fn draw(tree: &usvg::Tree, t: Transform, area: Area, most: Area) -> Option<Pixmap> {
    let mut canvas = Canvas::new(area)?;
    nodes(tree.root(), t, most, &mut canvas);
    Some(canvas.pix)
}

/// Draws an area of a picture that shows a single group. `t` leads to what is around the group.
pub(crate) fn draw_group(g: &Group, t: Transform, area: Area, most: Area) -> Option<Pixmap> {
    let mut canvas = Canvas::new(area)?;
    group(g, t, most, &mut canvas);
    Some(canvas.pix)
}

/// How far out a filter may reach in a picture of this size.
pub(crate) fn most(w: u32, h: u32) -> Area {
    let (w, h) = (w as i32, h as i32);
    Area { x0: -2 * w, y0: -2 * h, x1: 3 * w, y1: 3 * h }
}

/// The pixels that a tree can touch.
pub(crate) fn extent(tree: &usvg::Tree, t: Transform) -> Option<Area> {
    fn add(g: &Group, t: Transform, all: &mut Option<Area>) {
        for n in g.children() {
            let here = match n {
                Node::Group(g) if !g.should_isolate() => {
                    add(g, t, all);
                    continue;
                }
                // For others the layer is the box without strokes.
                Node::Group(g) => g.abs_layer_bounding_box().map(|b| b.to_rect()),
                n => n.abs_stroke_bounding_box(),
            };
            if let Some(a) = here.and_then(|b| b.transform(t)).map(|b| Area::around(b).inflate(2)) {
                *all = Some(all.map_or(a, |b| b.union(a)));
            }
        }
    }
    let mut all = None;
    add(tree.root(), t, &mut all);
    all
}

/// The way in which a tree mixes with what lies below, if it is a single layer that can be drawn
/// by itself: on an empty picture every way of mixing gives the layer.
pub(crate) fn sole_mode(g: &Group) -> Option<Mode> {
    let [Node::Group(only)] = g.children() else { return (!mixes(g)).then_some(Mode::Over) };
    if only.should_isolate() { Some(Mode::of(only.blend_mode())) } else { sole_mode(only) }
}

/// Whether something in the tree mixes with what lies below in another way than by covering it.
pub(crate) fn mixes(g: &Group) -> bool {
    g.children().iter().any(|n| match n {
        Node::Group(g) => g.blend_mode() != usvg::BlendMode::Normal || !g.should_isolate() && mixes(g),
        _ => false,
    })
}

pub(crate) fn nodes(parent: &Group, t: Transform, most: Area, canvas: &mut Canvas) {
    for node in parent.children() {
        match node {
            Node::Group(g) => {
                group(g, t, most, canvas);
            }
            Node::Path(p) => path(p, t, most, canvas),
            Node::Image(_) => image(node, t, canvas),
            Node::Text(text) => {
                group(text.flattened(), t, most, canvas);
            }
        }
    }
}

/// Pictures are rare in designs, so they are left to resvg.
fn image(node: &Node, t: Transform, canvas: &mut Canvas) {
    // `render_node` moves the corner of the node to zero, which is taken back here.
    if let Some(b) = node.abs_layer_bounding_box() {
        resvg::render_node(node, canvas.local(t).pre_translate(b.x(), b.y()), &mut canvas.pix.as_mut());
    }
}

fn group(g: &Group, t: Transform, most: Area, canvas: &mut Canvas) -> Option<()> {
    let t = t.pre_concat(g.transform());
    if !g.should_isolate() {
        nodes(g, t, most, canvas);
        return Some(());
    }
    effects(g, t, most, canvas, &|t, layer| nodes(g, t, most, layer))
}

/// The only group in a tree that was made to show what a group does.
pub(crate) fn only_group(tree: &usvg::Tree) -> Option<&Group> {
    tree.root().children().iter().find_map(|n| if let Node::Group(g) = n { Some(&**g) } else { None })
}

/// The part of a group with filters that shows and what of its content that part depends on, when
/// `wanted` is wanted of the picture. The group must be upright.
pub(crate) fn needs(g: &Group, t: Transform, most: Area, wanted: Area) -> Option<(Area, Area)> {
    let whole = region(g, t, most)?;
    let shown = whole.meet(wanted)?;
    Some((shown, reach(g, t).map_or(whole, |r| shown.inflate(r)).meet(whole)?))
}

/// How far the filters of a group reach together. `None` if all of the result depends on all of
/// the content.
pub(crate) fn reach(g: &Group, t: Transform) -> Option<i32> {
    g.filters().iter().map(|f| filter::reach(f, t)).sum()
}

/// How far around a part of a picture its content has to be drawn to know that part.
pub(crate) fn far(g: &Group, t: Transform) -> i32 {
    let t = t.pre_concat(g.transform());
    let below = g.children().iter().map(|n| if let Node::Group(g) = n { far(g, t) } else { 0 }).max().unwrap_or(0);
    below.saturating_add(reach(g, t).unwrap_or(i32::MAX))
}

/// The part of a picture that the clip path of a group leaves.
pub(crate) fn inside(g: &Group, t: Transform) -> Option<Area> {
    let c = g.clip_path()?;
    let b = c.root().bounding_box()?.transform(t.pre_concat(c.transform()))?;
    Some(Area::around(b).inflate(1))
}

/// What a layer with filters covers.
fn region(g: &Group, t: Transform, most: Area) -> Option<Area> {
    let b = g.layer_bounding_box()?.transform(t)?;
    Area::sized(b.x().floor() as i32, b.y().floor() as i32, b.width().ceil().max(1.0) as i32, b.height().ceil().max(1.0) as i32).meet(most)
}

/// Draws a group with `content` as what is in it.
pub(crate) fn effects(g: &Group, t: Transform, most: Area, canvas: &mut Canvas, content: &dyn Fn(Transform, &mut Canvas)) -> Option<()> {
    let mode = Mode::of(g.blend_mode());
    if g.filters().is_empty() {
        let bounds = g.layer_bounding_box()?.transform(t)?;
        // Room for soft edges.
        let area = Area::around(bounds.to_rect()).inflate(2).meet(canvas.area)?;
        let mut layer = Canvas::new(area)?;
        content(t, &mut layer);
        finish(g, t, most, &mut layer);
        lay(&mut canvas.pix, canvas.area, &layer.pix, area, area, g.opacity().get(), mode);
        return Some(());
    }

    // Filters work upright: the layer is turned afterwards.
    let (sx, sy) = (t.sx.hypot(t.ky), t.kx.hypot(t.sy));
    let turn = Transform::from_row(t.sx / sx, t.ky / sx, t.kx / sy, t.sy / sy, 0.0, 0.0);
    let back = turn.invert()?;
    let upright = turn.is_identity();
    let (most, wanted, t) = if upright {
        (most, canvas.area, t)
    } else {
        let seen = |a: Area| Some(Area::around(a.to_rect()?.transform(back)?));
        (seen(most)?, seen(canvas.area)?.inflate(2), back.pre_concat(t))
    };
    let whole = region(g, t, most)?;
    let mut area = whole;
    let shown = whole.meet(wanted)?;
    if let Some(reach) = reach(g, t) {
        // Large blurs work on coarser pixels, which have to lie the same in every part.
        const GRID: i32 = 128;
        let near = shown.inflate(reach).meet(whole)?;
        area = Area {
            x0: whole.x0 + (near.x0 - whole.x0) / GRID * GRID,
            y0: whole.y0 + (near.y0 - whole.y0) / GRID * GRID,
            ..near
        };
    }
    let mut layer = Canvas::new(area)?;
    if g.filters().iter().any(|f| filter::reads_source(f)) {
        content(t, &mut layer);
    }
    for f in g.filters() {
        filter::apply(f, t, most, &mut layer);
    }
    finish(g, t, most, &mut layer);
    if upright {
        lay(&mut canvas.pix, canvas.area, &layer.pix, area, shown, g.opacity().get(), mode);
        return Some(());
    }
    let paint = tiny_skia::Paint {
        shader: tiny_skia::Pattern::new(
            layer.pix.as_ref(),
            tiny_skia::SpreadMode::Pad,
            tiny_skia::FilterQuality::Bilinear,
            g.opacity().get(),
            Transform::from_translate(area.x0 as f32, area.y0 as f32),
        ),
        blend_mode: mode.general(),
        ..Default::default()
    };
    let path = tiny_skia::PathBuilder::from_rect(shown.to_rect()?);
    let turn = canvas.local(turn);
    canvas.pix.fill_path(&path, &paint, tiny_skia::FillRule::Winding, turn, None);
    Some(())
}

fn finish(g: &Group, t: Transform, most: Area, layer: &mut Canvas) {
    if let Some(c) = g.clip_path() {
        clip::apply(c, t, layer);
    }
    if let Some(m) = g.mask() {
        clip::apply_mask(m, t, most, layer);
    }
}

fn path(p: &usvg::Path, t: Transform, most: Area, canvas: &mut Canvas) {
    if !p.is_visible() {
        return;
    }
    // Many small shapes lie outside a part of a picture.
    let near = p.stroke_bounding_box().and_then(|b| b.transform(t)).map(|b| Area::around(b).inflate(2));
    if near.is_some_and(|a| a.meet(canvas.area).is_none()) {
        return;
    }
    if p.paint_order() == usvg::PaintOrder::FillAndStroke {
        fill(p, t, most, canvas);
        stroke(p, t, most, canvas);
    } else {
        stroke(p, t, most, canvas);
        fill(p, t, most, canvas);
    }
}

fn rule(r: usvg::FillRule) -> tiny_skia::FillRule {
    match r {
        usvg::FillRule::NonZero => tiny_skia::FillRule::Winding,
        usvg::FillRule::EvenOdd => tiny_skia::FillRule::EvenOdd,
    }
}

/// a × b / 255
fn both(a: u8, b: u8) -> u8 {
    ((a as u32 * b as u32 + 127) / 255) as u8
}

fn fill(p: &usvg::Path, t: Transform, most: Area, canvas: &mut Canvas) -> Option<()> {
    let f = p.fill()?;
    let bounds = p.data().bounds();
    // Lines have no inside.
    if bounds.width() == 0.0 || bounds.height() == 0.0 {
        return None;
    }
    if !p.rendering_mode().use_shape_antialiasing() {
        return rough(f.paint(), f.opacity(), t, most, canvas, |canvas, paint, t| canvas.pix.fill_path(p.data(), paint, rule(f.rule()), t, None));
    }
    shape(p.data(), rule(f.rule()), f.paint(), f.opacity(), t, most, canvas)
}

/// Shapes that ask for hard edges are left to tiny-skia.
fn rough(with: &usvg::Paint, opacity: usvg::Opacity, t: Transform, most: Area, canvas: &mut Canvas, draw: impl FnOnce(&mut Canvas, &tiny_skia::Paint, Transform)) -> Option<()> {
    let tile;
    let mut paint = tiny_skia::Paint { anti_alias: false, ..Default::default() };
    if let usvg::Paint::Pattern(pattern) = with {
        tile = tile::Tile::new(pattern, t, most)?;
        paint.shader = tile.shader(opacity.get());
    } else {
        color(with, opacity, &mut paint)?;
    }
    let t = canvas.local(t);
    draw(canvas, &paint, t);
    Some(())
}

/// Fills a shape.
fn shape(path: &tiny_skia::Path, rule: tiny_skia::FillRule, with: &usvg::Paint, opacity: usvg::Opacity, t: Transform, most: Area, canvas: &mut Canvas) -> Option<()> {
    let whole = Area::around(path.bounds().transform(t)?).inflate(1);
    let area = whole.meet(canvas.area)?;
    covered(area, whole, with, opacity, t, most, canvas, |row| cover::rows(path, rule, t, area, row))
}

/// Shapes with fewer pixels than this are small.
const SMALL: u64 = 10_000;

/// Paints what `rows` gives of an area, which is all that is needed of `whole`; see [`cover::rows`].
#[allow(clippy::too_many_arguments)]
fn covered(area: Area, whole: Area, with: &usvg::Paint, opacity: usvg::Opacity, t: Transform, most: Area, canvas: &mut Canvas, rows: impl FnOnce(&mut dyn FnMut(i32, i32, &[u8]))) -> Option<()> {
    if let usvg::Paint::Pattern(pattern) = with {
        return tile::Tile::new(pattern, t, most)?.fill(area, opacity.get(), t, canvas, rows);
    }
    let (lies, below) = (canvas.area, canvas.pix.data_mut());
    let part = |y: i32, x: i32, n: usize| lies.row(y, Area::sized(x, y, n as i32, 1));
    if let usvg::Paint::Color(c) = with {
        let c = tiny_skia::ColorU8::from_rgba(c.red, c.green, c.blue, opacity.to_u8()).premultiply();
        let c = [c.red(), c.green(), c.blue(), c.alpha()];
        rows(&mut |y, x, cover| blend::tint(&mut below[part(y, x, cover.len())], c, cover));
        return Some(());
    }
    // Preparing a ramp takes longer than drawing a small shape. What decides is the size of all of
    // it, not of the part, or parts would not match.
    if let Some(ramp) = (whole.width() as u64 * whole.height() as u64 > SMALL).then(|| ramp::Ramp::new(with, opacity, t)).flatten() {
        let mut row = vec![0; area.width() as usize * 4];
        rows(&mut |y, x, cover| {
            let row = &mut row[..cover.len() * 4];
            ramp.row(x, y, row);
            blend::covered(&mut below[part(y, x, cover.len())], row, cover);
        });
        return Some(());
    }
    // Other gradients are drawn on a strip, which is then cut to shape.
    let mut paint = tiny_skia::Paint { anti_alias: false, blend_mode: tiny_skia::BlendMode::Source, ..Default::default() };
    color(with, opacity, &mut paint)?;
    paint.shader.transform(t);
    let tall = area.height().min((65_536 / area.width()).max(1));
    let mut strip = Pixmap::new(area.width(), tall)?;
    let mut drawn = Area { y1: area.y0, ..area };
    rows(&mut |y, x, cover| {
        if y >= drawn.y1 {
            drawn = Area { y0: y, y1: y + tall as i32, ..area };
            let mut paint = paint.clone();
            paint.shader.transform(Transform::from_translate(-area.x0 as f32, -y as f32));
            if let Some(r) = tiny_skia::Rect::from_xywh(0.0, 0.0, area.width() as f32, tall as f32) {
                strip.fill_rect(r, &paint, Transform::identity(), None);
            }
        }
        let from = drawn.row(y, Area::sized(x, y, cover.len() as i32, 1));
        blend::covered(&mut below[part(y, x, cover.len())], &mut strip.data_mut()[from], cover);
    });
    Some(())
}

fn stroke(p: &usvg::Path, t: Transform, most: Area, canvas: &mut Canvas) -> Option<()> {
    let s = p.stroke()?;
    let pen = s.to_tiny_skia();
    if !p.rendering_mode().use_shape_antialiasing() {
        return rough(s.paint(), s.opacity(), t, most, canvas, |canvas, paint, t| canvas.pix.stroke_path(p.data(), paint, &pen, t, None));
    }
    let fine = tiny_skia::PathStroker::compute_resolution_scale(&t);
    let dashed = match &pen.dash {
        Some(d) => Some(p.data().dash(d, fine)?),
        None => None,
    };
    let line = dashed.as_ref().unwrap_or(p.data());
    if let Some(strength) = hairline(pen.width, t) {
        let whole = Area::around(line.bounds().transform(t)?).inflate(2);
        let area = whole.meet(canvas.area)?;
        let cover = cover::hair(line, pen.line_cap, strength as f64, t, area);
        return covered(area, whole, s.paint(), s.opacity(), t, most, canvas, |row| cover::rows_of(&cover, row));
    }
    shape(&line.stroke(&pen, fine)?, tiny_skia::FillRule::Winding, s.paint(), s.opacity(), t, most, canvas)
}

/// How strong a line appears that is not wider than a pixel.
fn hairline(width: f32, t: Transform) -> Option<f32> {
    let long = |x: f32, y: f32| {
        let (x, y) = (x.abs(), y.abs());
        x.max(y) + x.min(y) / 2.0
    };
    let (a, b) = (long(width * t.sx, width * t.ky), long(width * t.kx, width * t.sy));
    (a <= 1.0 && b <= 1.0).then_some((a + b) / 2.0)
}

/// Sets a plain colour or a gradient.
fn color<'a>(from: &usvg::Paint, opacity: usvg::Opacity, paint: &mut tiny_skia::Paint<'a>) -> Option<()> {
    use usvg::Paint;
    match from {
        Paint::Color(c) => paint.set_color_rgba8(c.red, c.green, c.blue, opacity.to_u8()),
        Paint::LinearGradient(g) => {
            let (mode, stops) = stops(g, opacity);
            paint.shader = tiny_skia::LinearGradient::new((g.x1(), g.y1()).into(), (g.x2(), g.y2()).into(), stops, mode, g.transform())?;
        }
        Paint::RadialGradient(g) => {
            let (mode, stops) = stops(g, opacity);
            let (focus, center) = ((g.fx(), g.fy()).into(), (g.cx(), g.cy()).into());
            paint.shader = tiny_skia::RadialGradient::new(focus, g.fr().get(), center, g.r().get(), stops, mode, g.transform())?;
        }
        Paint::Pattern(_) => return None,
    }
    Some(())
}

fn stops(g: &usvg::BaseGradient, opacity: usvg::Opacity) -> (tiny_skia::SpreadMode, Vec<tiny_skia::GradientStop>) {
    let mode = match g.spread_method() {
        usvg::SpreadMethod::Pad => tiny_skia::SpreadMode::Pad,
        usvg::SpreadMethod::Reflect => tiny_skia::SpreadMode::Reflect,
        usvg::SpreadMethod::Repeat => tiny_skia::SpreadMode::Repeat,
    };
    let stops = g.stops().iter().map(|s| {
        let c = s.color();
        let c = tiny_skia::Color::from_rgba8(c.red, c.green, c.blue, (s.opacity() * opacity).to_u8());
        tiny_skia::GradientStop::new(s.offset().get(), c)
    });
    (mode, stops.collect())
}
