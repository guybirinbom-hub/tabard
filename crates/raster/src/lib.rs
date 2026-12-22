//! SVG to pixels and files: PNG, JPEG, PDF, animated GIF, plus mockups.

/// Straight (non-premultiplied) RGBA, 8 bits per channel.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Largest side accepted for any raster output.
pub const MAX_SIDE: u32 = 16384;

/// Rasterises an SVG so that its longer side is `long_side` pixels.
pub fn rasterize(svg: &str, long_side: u32) -> Result<Image, String> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| e.to_string())?;
    let size = tree.size();
    let k = long_side.clamp(1, MAX_SIDE) as f32 / size.width().max(size.height());
    let (w, h) = ((size.width() * k).round().max(1.0) as u32, (size.height() * k).round().max(1.0) as u32);
    let mut pix = tiny_skia::Pixmap::new(w, h).ok_or("image too large")?;
    let t = tiny_skia::Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    resvg::render(&tree, t, &mut pix.as_mut());
    let rgba = pix.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }).collect();
    Ok(Image { width: w, height: h, rgba })
}

impl Image {
    pub fn new(width: u32, height: u32, fill: [u8; 4]) -> Image {
        Image { width, height, rgba: fill.repeat((width * height) as usize) }
    }

    /// Draws `src` over this image with its top-left corner at (x, y).
    pub fn draw(&mut self, src: &Image, x: i64, y: i64) {
        for sy in 0..src.height as i64 {
            let dy = y + sy;
            if dy < 0 || dy >= self.height as i64 { continue; }
            for sx in 0..src.width as i64 {
                let dx = x + sx;
                if dx < 0 || dx >= self.width as i64 { continue; }
                let s = &src.rgba[((sy * src.width as i64 + sx) * 4) as usize..][..4];
                let d = &mut self.rgba[((dy * self.width as i64 + dx) * 4) as usize..][..4];
                let (sa, da) = (s[3] as f32 / 255.0, d[3] as f32 / 255.0);
                let oa = sa + da * (1.0 - sa);
                if oa > 0.0 {
                    for i in 0..3 {
                        d[i] = ((s[i] as f32 * sa + d[i] as f32 * da * (1.0 - sa)) / oa).round() as u8;
                    }
                }
                d[3] = (oa * 255.0).round() as u8;
            }
        }
    }

    pub fn to_png(&self) -> Vec<u8> {
        let mut out = vec![];
        let mut e = png::Encoder::new(&mut out, self.width, self.height);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().and_then(|mut w| w.write_image_data(&self.rgba)).expect("writing to memory");
        out
    }
}
