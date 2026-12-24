//! Pixel art and icon sizes.

use crate::gfx::{Buf, Px};
use crate::quant::{Histogram, Matcher};
use crate::{Image, Svg};

/// Sizes of the icon export set.
pub const ICON_SIZES: [u32; 7] = [16, 32, 48, 64, 128, 256, 512];

/// Redraws the picture as pixel art: `columns` cells wide with at most `colors` colours, enlarged
/// in whole steps to about the original size.
pub fn pixelate(img: &Image, columns: u32, colors: usize) -> Image {
    if !img.is_valid() {
        return img.clone();
    }
    let w = columns.clamp(4, 512).min(img.width);
    let h = ((img.height as f64 * w as f64 / img.width as f64).round() as u32).clamp(1, 2048);
    let small = sharpen(&on_grid(img, w, h), 0.6).to_image();
    let mut hist = Histogram::default();
    small.pixels().filter(|p| p[3] >= 128).for_each(|p| hist.add([p[0], p[1], p[2]], 1.0));
    let palette: Vec<[u8; 3]> = hist.palette(colors.clamp(2, 256)).into_iter().map(|c| c.0).collect();
    let mut m = Matcher::new(&palette);
    let mut out = small.clone();
    for p in out.rgba.chunks_exact_mut(4) {
        if p[3] < 128 || palette.is_empty() {
            p.fill(0);
        } else {
            let c = palette[m.find([p[0], p[1], p[2]]) as usize];
            p.copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    out.enlarged((img.width / w).max(1))
}

/// Reduces to w × h cells with the outer edges of the design on cell borders, so that symmetric
/// designs stay symmetric and thin frames keep their weight.
fn on_grid(img: &Image, w: u32, h: u32) -> Buf {
    let (x, y, bw, bh) = img.content_box(128).unwrap_or((0, 0, img.width, img.height));
    let (kx, ky) = (w as f32 / img.width as f32, h as f32 / img.height as f32);
    let cells = |len: u32, k: f32, most: u32| ((len as f32 * k).round() as u32).clamp(1, most);
    let (cw, ch) = (cells(bw, kx, w), cells(bh, ky, h));
    let at = |from: u32, k: f32, room: u32| ((from as f32 * k).round() as u32).min(room);
    let art = Buf::from_image(&img.crop(x as i64, y as i64, bw, bh)).resized(cw as usize, ch as usize);
    let mut out = Buf::new(w as usize, h as usize);
    out.over(&art, at(x, kx, w - cw) as i64, at(y, ky, h - ch) as i64);
    out
}

fn sharpen(b: &Buf, k: f32) -> Buf {
    let mut soft = b.clone();
    soft.blur(0.8);
    let mut out = b.clone();
    for (i, (p, s)) in out.px.iter_mut().zip(&soft.px).enumerate() {
        let q = *p + (*p - *s) * k;
        // Hardly beyond what is there already: no halos along edges.
        let (x, y) = (i % b.w, i / b.w);
        let around = (y.saturating_sub(1)..=(y + 1).min(b.h - 1)).flat_map(|v| (x.saturating_sub(1)..=(x + 1).min(b.w - 1)).map(move |u| b.px[v * b.w + u]));
        let (lo, hi) = around.fold(([1f32; 4], [0f32; 4]), |(mut lo, mut hi), n| {
            for c in 0..4 {
                lo[c] = lo[c].min(n.0[c]);
                hi[c] = hi[c].max(n.0[c]);
            }
            (lo, hi)
        });
        let v = |c: usize| q.0[c].clamp((lo[c] - 0.02).max(0.0), (hi[c] + 0.02).min(1.0));
        let a = v(3);
        *p = Px([v(0).min(a), v(1).min(a), v(2).min(a), a]);
    }
    out
}

/// Square icon with the visible part of the design as large as fits.
pub fn icon(svg: &Svg, size: u32) -> Result<Image, String> {
    let size = size.clamp(1, 1024);
    // Draw larger and reduce: thin lines keep their weight better than when drawn at 16 pixels.
    let big = svg.draw((size * 4).clamp(256, 2048))?;
    let (x, y, w, h) = big.content_box(8).unwrap_or((0, 0, big.width, big.height));
    let side = w.max(h);
    let square = big.crop(x as i64 - (side - w) as i64 / 2, y as i64 - (side - h) as i64 / 2, side, side);
    let small = Buf::from_image(&square).resized(size as usize, size as usize);
    Ok(if size <= 64 { sharpen(&small, 0.5) } else { small }.to_image())
}

/// The design at every size in [`ICON_SIZES`].
pub fn icon_set(svg: &Svg) -> Result<Vec<(u32, Image)>, String> {
    ICON_SIZES.iter().map(|s| Ok((*s, icon(svg, *s)?))).collect()
}

/// The visible part of the design centred on a picture of exactly `w` × `h` pixels, on one colour
/// or none. `share` is how much of the room it takes; `round` keeps all of it inside a circle, as
/// profile pictures are cropped.
pub fn placed(svg: &Svg, w: u32, h: u32, share: f32, round: bool, background: Option<[u8; 3]>) -> Result<Image, String> {
    // To cover all of the room, a long streamer has to be many times as large as what fits.
    let share = if share.is_nan() { 1.0 } else { share.clamp(0.05, 100.0) };
    let probe = svg.draw(500)?;
    let (x, y, bw, bh) = probe.content_box(40).unwrap_or((0, 0, probe.width, probe.height));
    let (cx, cy) = (x as f32 + bw as f32 / 2.0, y as f32 + bh as f32 / 2.0);
    // Output pixels per probe pixel.
    let k = share * if round {
        let far = probe.pixels().enumerate().filter(|(_, p)| p[3] > 128).map(|(i, _)| {
            ((i as u32 % probe.width) as f32 + 0.5 - cx).hypot((i as u32 / probe.width) as f32 + 0.5 - cy)
        });
        w.min(h) as f32 / 2.0 / far.fold(1.0, f32::max)
    } else {
        (w as f32 / bw as f32).min(h as f32 / bh as f32)
    };
    let art = svg.draw_at(w, h, k * probe.width as f32 / svg.size().0, (w as f32 / 2.0 - cx * k, h as f32 / 2.0 - cy * k))?;
    let Some([r, g, b]) = background else { return Ok(art) };
    let mut out = Image::new(art.width, art.height, [r, g, b, 255]);
    out.draw(&art, 0, 0);
    Ok(out)
}
