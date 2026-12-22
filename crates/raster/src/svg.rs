//! SVG to pixels.

use crate::paint::{self, Area};
use crate::{threads, Image, MAX_SIDE};
use resvg::{tiny_skia, usvg};

/// Refuse to draw when the pixel buffers would need more than this. A failed allocation aborts the
/// program, and a browser tab dies well before the 4 GB that wasm can address.
pub(crate) const MAX_BYTES: u64 = if cfg!(target_pointer_width = "32") { 1 << 30 } else { 6 << 30 };

/// Pictures with more pixels than this are drawn on several cores.
const LARGE: usize = 500_000;

/// A parsed SVG that can be drawn at several sizes.
#[derive(Debug)]
pub struct Svg {
    tree: usvg::Tree,
    /// Nested off-screen layers needed at the same time (filters, masks, opacity).
    layers: u64,
    /// Holds something that only resvg itself draws.
    odd: bool,
}

impl Svg {
    pub fn parse(svg: &str) -> Result<Svg, String> {
        let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| e.to_string())?;
        let layers = layer_depth(tree.root());
        Ok(Svg { odd: is_odd(&tree), tree, layers })
    }

    /// Size in user units.
    pub fn size(&self) -> (f32, f32) {
        (self.tree.size().width(), self.tree.size().height())
    }

    /// Pixel size of a drawing whose longer side is `long_side`.
    pub fn pixel_size(&self, long_side: u32) -> (u32, u32) {
        let (w, h) = self.size();
        pixels(w, h, long_side)
    }

    /// Draws so that the longer side is `long_side` pixels.
    pub fn draw(&self, long_side: u32) -> Result<Image, String> {
        let (w, h) = self.pixel_size(long_side);
        let (sw, sh) = self.size();
        self.render(w, h, tiny_skia::Transform::from_scale(w as f32 / sw, h as f32 / sh))
    }

    /// Draws as large as fits, centred on a transparent picture of exactly `w` × `h` pixels.
    pub fn draw_fit(&self, w: u32, h: u32) -> Result<Image, String> {
        let (w, h) = (w.clamp(1, MAX_SIDE), h.clamp(1, MAX_SIDE));
        let (sw, sh) = self.size();
        let k = (w as f32 / sw).min(h as f32 / sh);
        let (dx, dy) = ((w as f32 - sw * k) / 2.0, (h as f32 - sh * k) / 2.0);
        self.render(w, h, tiny_skia::Transform::from_row(k, 0.0, 0.0, k, dx, dy))
    }

    /// Draws at `scale` pixels per user unit with the drawing's corner at `at`.
    pub(crate) fn draw_at(&self, w: u32, h: u32, scale: f32, at: (f32, f32)) -> Result<Image, String> {
        let scale = if scale.is_finite() { scale.clamp(1e-5, 1e3) } else { 1.0 };
        self.render(w.clamp(1, MAX_SIDE), h.clamp(1, MAX_SIDE), tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, at.0, at.1))
    }

    /// Draws only the group with this id, at `scale` pixels per user unit and cut to the page.
    /// Gives the picture, where its corner is in pixels, and how to get from the page to the
    /// coordinates around the group. `None` if nothing of it can be seen.
    pub(crate) fn draw_group(&self, id: &str, scale: f32) -> Result<Option<(Image, (u32, u32), [f32; 6])>, String> {
        let Some(node @ usvg::Node::Group(g)) = self.tree.node_by_id(id) else { return Ok(None) };
        let Some(bounds) = node.abs_layer_bounding_box() else { return Ok(None) };
        let own = g.abs_transform();
        let (w, h) = self.size();
        // Whole pixels, so that grids fall where they do in a picture of everything.
        let from = |v: f32| (v * scale).floor().max(0.0) as u32;
        let to = |v: f32, most: f32| (v.min(most) * scale).ceil().max(0.0) as u32;
        let (x, y) = (from(bounds.left()), from(bounds.top()));
        let (right, bottom) = (to(bounds.right(), w), to(bounds.bottom(), h));
        let Some(back) = own.invert().filter(|_| right > x && bottom > y) else { return Ok(None) };
        let t = tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, -(x as f32), -(y as f32)).pre_concat(own);
        let (w, h) = (right - x, bottom - y);
        self.fits(w, h)?;
        let img = in_bands(w, h, paint::far(g, t), |area| paint::draw_group(g, t, area, paint::most(w, h)))?;
        Ok(Some((img, (x, y), [back.sx, back.ky, back.kx, back.sy, back.tx, back.ty])))
    }

    fn render(&self, w: u32, h: u32, t: tiny_skia::Transform) -> Result<Image, String> {
        self.fits(w, h)?;
        if self.odd {
            let mut pix = tiny_skia::Pixmap::new(w, h).ok_or("image too large")?;
            resvg::render(&self.tree, t, &mut pix.as_mut());
            return Ok(Image { width: w, height: h, rgba: finished(pix) });
        }
        in_bands(w, h, paint::far(self.tree.root(), t), |area| paint::draw(&self.tree, t, area, paint::most(w, h)))
    }

    /// Whether there is memory for a drawing of this size.
    fn fits(&self, w: u32, h: u32) -> Result<(), String> {
        // One canvas plus, per layer, its pixels and a scratch copy for the filter.
        let bytes = w as u64 * h as u64 * 4 * (1 + 2 * self.layers);
        if bytes > MAX_BYTES {
            return Err(format!("{w} × {h} pixels need about {:.0} GB of memory for this design; choose a smaller size", bytes as f64 / 1e9));
        }
        Ok(())
    }
}

/// Pixel size of a drawing of this size in user units whose longer side is `long_side`.
pub(crate) fn pixels(w: f32, h: f32, long_side: u32) -> (u32, u32) {
    let k = long_side.clamp(1, MAX_SIDE) as f32 / w.max(h);
    (((w * k).round() as u32).max(1), ((h * k).round() as u32).max(1))
}

/// Colours as files store them, not weakened by their opacity.
fn finished(pix: tiny_skia::Pixmap) -> Vec<u8> {
    let mut rgba = pix.take();
    paint::strengthen(&mut rgba);
    rgba
}

/// Draws a picture, a large one in bands on all cores.
fn in_bands(w: u32, h: u32, far: i32, draw: impl Fn(Area) -> Option<tiny_skia::Pixmap> + Sync) -> Result<Image, String> {
    let all = Area::sized(0, 0, w as i32, h as i32);
    let threads = if all.pixels() > LARGE { threads::count() } else { 1 };
    let mut bands = threads::each(all.bands(threads, far).collect(), threads, |band| draw(band).map(finished));
    let rgba = if bands.len() == 1 {
        bands.pop().flatten().ok_or("image too large")?
    } else {
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(all.pixels() * 4).map_err(|_| "image too large")?;
        for band in bands {
            rgba.extend_from_slice(&band.ok_or("image too large")?);
        }
        rgba
    };
    Ok(Image { width: w, height: h, rgba })
}

/// Gradients that mix colours in another way than ours do; only found in files of others.
fn is_odd(tree: &usvg::Tree) -> bool {
    let other = |g: &usvg::BaseGradient| g.color_interpolation() != usvg::ColorInterpolation::SRGB;
    tree.linear_gradients().iter().any(|g| other(g))
        || tree.radial_gradients().iter().any(|g| other(g))
        || tree.masks().iter().any(|m| m.color_interpolation() != usvg::ColorInterpolation::SRGB)
}

fn layer_depth(g: &usvg::Group) -> u64 {
    let below = g.children().iter().map(|n| if let usvg::Node::Group(g) = n { layer_depth(g) } else { 0 }).max().unwrap_or(0);
    below + g.should_isolate() as u64
}

/// Rasterises an SVG so that its longer side is `long_side` pixels.
pub fn rasterize(svg: &str, long_side: u32) -> Result<Image, String> {
    Svg::parse(svg)?.draw(long_side)
}

/// Rasterises an SVG centred on a transparent picture of exactly `w` × `h` pixels.
pub fn rasterize_fit(svg: &str, w: u32, h: u32) -> Result<Image, String> {
    Svg::parse(svg)?.draw_fit(w, h)
}
