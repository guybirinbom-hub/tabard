//! Still image files.

use crate::{Image, Svg};
use std::collections::btree_map::{BTreeMap, Entry};

/// JPEG and WebP cannot hold more.
const WEBP_MAX: u32 = 16384;

#[derive(Clone, Debug, PartialEq)]
pub struct PngOptions {
    /// Printing resolution stored in the file.
    pub dpi: Option<f64>,
    /// Spend more time for a smaller file.
    pub small: bool,
}

impl Default for PngOptions {
    fn default() -> Self { PngOptions { dpi: None, small: true } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct JpegOptions {
    /// 1 to 100.
    pub quality: u8,
    /// Shows through transparent parts, which JPEG cannot store.
    pub background: [u8; 3],
    pub dpi: Option<f64>,
}

impl Default for JpegOptions {
    fn default() -> Self { JpegOptions { quality: 92, background: [255; 3], dpi: None } }
}

fn clean_dpi(dpi: Option<f64>) -> Option<f64> { dpi.filter(|d| d.is_finite()).map(|d| d.clamp(1.0, 65_000.0)) }

impl Image {
    /// PNG with default options.
    pub fn to_png(&self) -> Vec<u8> {
        self.to_png_with(&PngOptions { small: false, ..Default::default() })
    }

    /// Opaque pictures are stored without an alpha channel.
    pub fn to_png_with(&self, o: &PngOptions) -> Vec<u8> {
        if !self.is_valid() {
            return Image::new(1, 1, [0; 4]).to_png_with(o);
        }
        let mut out = vec![];
        let mut e = png::Encoder::new(&mut out, self.width, self.height);
        let opaque = self.is_opaque();
        e.set_color(if opaque { png::ColorType::Rgb } else { png::ColorType::Rgba });
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(if o.small { png::Compression::Balanced } else { png::Compression::Fast });
        if o.small {
            e.set_filter(png::Filter::Adaptive);
        }
        if let Some(dpi) = clean_dpi(o.dpi) {
            let ppu = (dpi / 0.0254).round() as u32;
            e.set_pixel_dims(Some(png::PixelDimensions { xppu: ppu, yppu: ppu, unit: png::Unit::Meter }));
        }
        let data = if opaque { &self.flatten([0; 3]) } else { &self.rgba };
        e.write_header().and_then(|mut w| w.write_image_data(data)).expect("writing to memory");
        out
    }

    pub fn to_jpeg(&self, o: &JpegOptions) -> Result<Vec<u8>, String> {
        self.check()?;
        let (Ok(w), Ok(h)) = (u16::try_from(self.width), u16::try_from(self.height)) else {
            return Err("JPEG pictures are limited to 65535 pixels a side".into());
        };
        let mut out = vec![];
        let q = o.quality.clamp(1, 100);
        let mut e = jpeg_encoder::Encoder::new(&mut out, q);
        // Red on blue and red on white, everyday heraldry, smear badly with halved chroma.
        e.set_sampling_factor(if q >= 60 { jpeg_encoder::SamplingFactor::F_1_1 } else { jpeg_encoder::SamplingFactor::F_2_2 });
        e.set_optimized_huffman_tables(true);
        if let Some(d) = clean_dpi(o.dpi) {
            let d = d.round() as u16;
            e.set_density(jpeg_encoder::PixelDensity { density: (d, d), unit: jpeg_encoder::PixelDensityUnit::Inches });
        }
        e.encode(&self.flatten(o.background), w, h, jpeg_encoder::ColorType::Rgb).map_err(|e| e.to_string())?;
        Ok(out)
    }

    /// Lossless WebP.
    pub fn to_webp(&self) -> Result<Vec<u8>, String> {
        self.check()?;
        if self.width.max(self.height) > WEBP_MAX {
            return Err(format!("WebP pictures are limited to {WEBP_MAX} pixels a side"));
        }
        let mut out = vec![];
        let (data, color) = if self.is_opaque() {
            (&self.flatten([0; 3]), image_webp::ColorType::Rgb8)
        } else {
            (&self.rgba, image_webp::ColorType::Rgba8)
        };
        image_webp::WebPEncoder::new(&mut out).encode(data, self.width, self.height, color).map_err(|e| e.to_string())?;
        Ok(out)
    }
}

/// Windows icon / favicon.ico with sizes 16 to 256, the design centred in a square.
pub fn to_ico(svg: &Svg) -> Result<Vec<u8>, String> {
    to_ico_with(|_| svg)
}

/// [`to_ico`] with a drawing for each size, as small icons need simpler ones.
pub fn to_ico_with<'a>(mut drawing: impl FnMut(u32) -> &'a Svg) -> Result<Vec<u8>, String> {
    const SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];
    let images = SIZES.iter().map(|s| Ok(crate::pixel::icon(drawing(*s), *s)?.to_png_with(&PngOptions::default()))).collect::<Result<Vec<_>, String>>()?;
    let mut out = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
    let mut at = 6 + 16 * SIZES.len() as u32;
    for (s, png) in SIZES.iter().zip(&images) {
        // 256 is written as 0.
        out.extend([*s as u8, *s as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((png.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        at += png.len() as u32;
    }
    images.iter().for_each(|p| out.extend(p));
    Ok(out)
}

/// macOS icon with sizes 16 to 1024 including the Retina variants.
pub fn to_icns(svg: &Svg) -> Result<Vec<u8>, String> {
    to_icns_with(|_| svg)
}

/// [`to_icns`] with a drawing for each size.
pub fn to_icns_with<'a>(mut drawing: impl FnMut(u32) -> &'a Svg) -> Result<Vec<u8>, String> {
    const KINDS: [(&[u8; 4], u32); 10] = [
        (b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256),
        (b"ic09", 512), (b"ic10", 1024), (b"ic11", 32), (b"ic12", 64), (b"ic13", 256),
    ];
    let mut body = vec![];
    // Some sizes occur twice.
    let mut drawn = BTreeMap::new();
    for (kind, size) in KINDS {
        let png = match drawn.entry(size) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(crate::pixel::icon(drawing(size), size)?.to_png_with(&PngOptions::default())),
        };
        body.extend(kind);
        body.extend((png.len() as u32 + 8).to_be_bytes());
        body.extend(&*png);
    }
    let mut out = b"icns".to_vec();
    out.extend((body.len() as u32 + 8).to_be_bytes());
    out.extend(body);
    Ok(out)
}
