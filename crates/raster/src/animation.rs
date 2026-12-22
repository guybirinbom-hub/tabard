//! A flag waving in the wind: the motion itself, rendered frames, and animated GIF.

use serde::{Deserialize, Serialize};
use crate::gfx::{self, smooth, Buf, Frag, Grid, Px, V3};
use crate::mockup::Subject;
use crate::quant::{bayer, Histogram, Matcher};
use crate::Image;
use std::f32::consts::TAU;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WaveOptions {
    /// 0 = the flag droops from the pole, 1 = it stands straight out.
    pub wind: f32,
    /// Depth of the waves; 1 is a lively breeze, 0 a still flag.
    pub amplitude: f32,
    /// Width of the flag divided by its height. [`wave_frames`] takes it from the design.
    pub aspect: f32,
    /// Leave the area around the flag transparent (frames only).
    pub transparent: bool,
    /// Colour around the flag when not transparent (frames only).
    pub background: [u8; 3],
    /// Draw a flagpole (frames only).
    pub pole: bool,
}

impl Default for WaveOptions {
    fn default() -> Self {
        WaveOptions { wind: 0.85, amplitude: 1.0, aspect: 1.5, transparent: true, background: [198, 214, 228], pole: true }
    }
}

impl WaveOptions {
    pub(crate) fn clean(&self) -> WaveOptions {
        let c = |v: f32, lo: f32, hi: f32, nan: f32| if v.is_nan() { nan } else { v.clamp(lo, hi) };
        WaveOptions { wind: c(self.wind, 0.0, 1.0, 0.85), amplitude: c(self.amplitude, 0.0, 2.0, 1.0), aspect: c(self.aspect, 0.2, 5.0, 1.5), ..self.clone() }
    }
}

/// Travelling waves: cycles per flag height along the fly and down the hoist, whole cycles per
/// loop (so the loop closes), height, phase.
const WAVES: [(f32, f32, f32, f32, f32); 5] = [
    (0.78, 0.22, 1.0, 1.00, 0.0),
    (1.31, -0.30, 2.0, 0.46, 1.7),
    (1.95, 0.55, 3.0, 0.20, 4.1),
    (0.42, 0.70, 1.0, 0.40, 2.6),
    (3.10, -0.80, 4.0, 0.06, 0.9),
];

/// Height of a wave of size 1, in flag heights.
const SWELL: f32 = 0.098;

/// Height of the cloth towards the viewer, in flag heights.
fn depth(s: f32, v: f32, t: f32, o: &WaveOptions) -> f32 {
    let u = s / o.aspect;
    let pinned = 1.0 - (-2.6 * u.max(0.0)).exp();
    // Slack cloth hangs in deeper folds near the hoist's upper corner.
    let slack = 1.0 + 0.7 * (1.0 - o.wind);
    WAVES.iter().map(|&(kx, ky, n, a, p)| a * (TAU * (kx * slack * s + ky * v - n * t) + p).sin()).sum::<f32>() * SWELL * o.amplitude * pinned
}

/// Position of a point of the cloth in flag heights, before looking at it from an angle.
pub(crate) fn cloth(u: f32, v: f32, t: f32, o: &WaveOptions) -> V3 {
    let s = u * o.aspect;
    let z = depth(s, v, t, o);
    // The cloth keeps its length, so waves pull the fly in: mean and swing of ∫ ½ (dz/ds)² ds.
    let (kx, ky, n, a, p) = WAVES[0];
    let k = TAU * kx;
    let slope = a * SWELL * o.amplitude * k * (1.0 - (-2.6 * u).exp());
    let phase = TAU * (kx * s + ky * v - n * t) + p;
    let shrink = slope * slope * (s * 0.42 + (2.0 * phase).sin() / (8.0 * k));
    let slack = 1.0 - o.wind;
    let droop = slack * slack * u.max(0.0).powf(1.35) * o.aspect;
    let sway = 0.018 * o.amplitude * u * (TAU * t + 0.8).sin();
    V3(s - shrink - droop * 0.42, v + droop * 0.78 + sway + 0.035 * u * o.aspect * (1.2 - o.wind), z)
}

/// Looked at slightly from below and from the hoist side, so waves show along the edges.
pub(crate) fn view(p: V3) -> V3 { V3(p.0 + 0.22 * p.2, p.1 - 0.36 * p.2, p.2) }

/// Light on cloth with this normal; 1 where it hangs flat.
pub(crate) fn cloth_light(n: V3) -> f32 {
    let l = V3(-0.60, -0.36, 0.71);
    let k = n.dot(l) / l.2;
    // Thin cloth lets some light through where it turns away.
    let through = 0.16 * smooth(0.55, -0.4, k);
    (0.22 + 0.78 * k.max(0.0) + through).clamp(0.1, 1.5)
}

/// Motion of a waving flag for a textured mesh.
///
/// `u` runs from the hoist (0) to the fly (1), `v` down the flag, `t` through one seamless loop
/// (0..1). Returns the shift of the point in fractions of the flag's height (x and y alike) and a
/// brightness factor for its colour: 1 = as designed, about 0.3 to 1.4.
pub fn wave(u: f32, v: f32, t: f32, opts: &WaveOptions) -> (f32, f32, f32) {
    let o = opts.clean();
    let c = |x: f32| if x.is_nan() { 0.0 } else { x.clamp(-1.0, 2.0) };
    let (u, v, t) = (c(u), c(v), if t.is_finite() { t.fract() } else { 0.0 });
    const E: f32 = 0.004;
    let p = cloth(u, v, t, &o);
    let n = (cloth(u + E, v, t, &o) - cloth(u - E, v, t, &o)).cross(cloth(u, v + E, t, &o) - cloth(u, v - E, t, &o)).norm();
    let q = view(p);
    (q.0 - u * o.aspect, q.1 - v, cloth_light(if n.2 < 0.0 { -n } else { n }))
}

/// Woven cloth for one frame: the flag's picture on a waving sheet.
pub(crate) struct FlagSheet<'a> {
    pub art: &'a Buf,
    /// Rectangular flags get a hem and a canvas heading.
    pub hemmed: bool,
}

impl FlagSheet<'_> {
    /// Dyed, hemmed and woven cloth before light falls on it: colour, coverage and thread tone.
    fn dyed(&self, u: f32, v: f32, height: f32) -> Option<(V3, f32, f32)> {
        let (w, h) = (self.art.w as f32, self.art.h as f32);
        let p = self.art.uv(u, v);
        if p.a() < 0.02 {
            return None;
        }
        let mut c = p.rgb();
        let (x, y) = (u * w / h, v);
        if self.hemmed {
            let edge = (y.min(1.0 - y)).min((1.0 - u) * w / h);
            c = stitched(c, edge, x + y, height);
            if x < 0.030 {
                c = gfx::hex(0xe9e4d6);
                c = stitched(c, 0.030 - x, y, height);
            }
        }
        Some((c, p.a(), weave_tone(x * 300.0, y * 300.0)))
    }

    /// The cloth lying flat, `height` pixels high, for use as a texture.
    pub fn flat(&self, height: usize) -> Buf {
        let h = height.clamp(16, 4096);
        let w = (h * self.art.w / self.art.h.max(1)).clamp(16, 4096);
        Buf::from_fn(w, h, |x, y| {
            self.dyed(x / w as f32, y / h as f32, h as f32).map_or(Px::default(), |(c, a, thread)| Px::new(c * thread, a))
        })
    }

    /// `height` is the size of the flag in pixels.
    pub fn shade(&self, f: &Frag, height: f32) -> Px {
        // From behind the same cloth is seen, only duller.
        let Some((c, a, thread)) = self.dyed(f.u, f.v, height) else { return Px::default() };
        let mut light = cloth_light(f.n) * thread;
        if !f.front {
            light *= 0.72;
        }
        // Shadows on dyed cloth stay colourful, lit folds bleach a little.
        let c = c.saturate(1.0 + 0.18 * (1.0 - light).clamp(-0.6, 0.8));
        let sheen = 0.018 * smooth(1.05, 1.4, light);
        Px::new(c * light + V3(1.0, 0.97, 0.9) * sheen, a)
    }
}

/// Slight difference in brightness between threads and over a few threads.
pub(crate) fn weave_tone(x: f32, y: f32) -> f32 {
    use gfx::noise::{hash, noise};
    1.0 + 0.030 * (hash(x as i32, 0, 1) + hash(0, y as i32, 2) - 1.0) + 0.018 * (noise(x * 0.10, y * 0.6, 3) + noise(x * 0.6, y * 0.10, 4))
}

/// A folded hem: slightly darker double cloth with a dashed line of thread. `along` in heights.
fn stitched(c: V3, edge: f32, along: f32, height: f32) -> V3 {
    let hem = 0.020;
    if edge > hem {
        // Shadow of the fold.
        return c * (1.0 - 0.22 * smooth(hem + 0.007, hem, edge));
    }
    let near = |at: f32| smooth(0.0022 + 0.6 / height, 0.0010, (edge - at).abs());
    let dash = smooth(0.10, 0.22, (along * 95.0).fract()) * smooth(1.0, 0.88, (along * 95.0).fract());
    c * (0.94 - 0.24 * near(hem - 0.004) * dash)
}

/// Frames of a seamless loop of the design waving on a `w` × `h` picture, pinned at the hoist.
/// Designs that are not flags are placed on a plain cloth.
pub fn wave_frames(design: &Image, frames: u32, w: u32, h: u32, opts: &WaveOptions) -> Result<Vec<Image>, String> {
    let subject = Subject::new(design)?;
    let (w, h) = (w.clamp(16, 4096), h.clamp(16, 4096));
    let frames = frames.clamp(1, 240);
    if frames as u64 * w as u64 * h as u64 * 4 > 2 << 30 {
        return Err("too many frames at this size".into());
    }
    let flag = subject.flag(None);
    let mut o = opts.clean();
    o.aspect = flag.aspect;
    let (fw, fh) = (w as f32, h as f32);
    // Room for the droop and the swing of the edges.
    let swing = 0.09 * o.amplitude;
    let drop = (1.0 - o.wind).powi(2) * o.aspect * 0.8 + 0.05 * o.aspect;
    let pole = if opts.pole { 0.09 } else { 0.03 };
    let k = (fh * 0.96 / (1.0 + 2.0 * swing + drop)).min(fw * 0.97 / (o.aspect + pole + 0.02));
    let (x0, y0) = ((fw - k * (o.aspect - pole)) / 2.0, (fh - k * (1.0 + drop)) / 2.0);
    let art = flag.art.resized((k * o.aspect * 1.2) as usize, (k * 1.2) as usize);
    let sheet = FlagSheet { art: &art, hemmed: flag.rectangular };
    let bg = gfx::rgb8(o.background);
    Ok((0..frames)
        .map(|i| {
            let t = i as f32 / frames as f32;
            let grid = Grid::new(90, 48, |u, v| cloth(u, v, t, &o) * k).project(|p| view(p) + V3(x0, y0, 0.0));
            let mut sheets = vec![grid];
            if opts.pole {
                let r = k * 0.017;
                sheets.push(Grid::new(24, 1, |u, v| {
                    let a = std::f32::consts::PI * (1.0 + u);
                    V3(x0 - r * 0.8 + r * a.cos(), -4.0 + v * (fh + 8.0), -r * a.sin())
                }));
            }
            let mut out = gfx::mesh::draw(w as usize, h as usize, &sheets, |id, f| {
                if id == 0 { sheet.shade(f, k) } else { Px::new(gfx::Metal::Silver.shade(f.n, 0.35) * 0.85, 1.0) }
            });
            if !opts.transparent {
                out.each(|_, _, p| p.over(Px::new(bg, 1.0)));
            }
            out.to_image()
        })
        .collect())
}

#[derive(Clone, Debug, PartialEq)]
pub struct GifOptions {
    pub fps: f32,
    /// 4 to 256.
    pub colors: usize,
    /// 0 = flat bands, 1 = full dithering.
    pub dither: f32,
    pub repeat: bool,
}

impl Default for GifOptions {
    fn default() -> Self { GifOptions { fps: 20.0, colors: 256, dither: 0.6, repeat: true } }
}

/// Endlessly looping GIF of equally sized frames.
pub fn to_gif(frames: &[Image], fps: f32) -> Result<Vec<u8>, String> {
    to_gif_with(frames, &GifOptions { fps, ..Default::default() })
}

pub fn to_gif_with(frames: &[Image], o: &GifOptions) -> Result<Vec<u8>, String> {
    let first = frames.first().ok_or("no frames")?;
    first.check()?;
    if frames.iter().any(|f| !f.is_valid() || (f.width, f.height) != (first.width, first.height)) {
        return Err("all frames must have the same size".into());
    }
    let (w, h) = (first.width as usize, first.height as usize);
    let (Ok(gw), Ok(gh)) = (u16::try_from(w), u16::try_from(h)) else {
        return Err("GIF pictures are limited to 65535 pixels a side".into());
    };
    // One palette for all frames avoids flicker. The last index is kept for "transparent".
    let mut hist = Histogram::default();
    let total = w * h * frames.len();
    let step = (total / 400_000).max(1) | 1;
    for f in frames {
        f.pixels().step_by(step).filter(|p| p[3] >= 128).for_each(|p| hist.add([p[0], p[1], p[2]], 1.0));
    }
    let palette: Vec<[u8; 3]> = hist.palette(o.colors.clamp(4, 256).min(255)).into_iter().map(|c| c.0).collect();
    let clear = palette.len() as u8;
    let mut table: Vec<u8> = palette.iter().flatten().copied().collect();
    table.extend([0, 0, 0]);
    let mut matcher = Matcher::new(&palette);
    // Dither no further than the typical gap between palette colours.
    let dither = if o.dither.is_nan() { 0.0 } else { o.dither.clamp(0.0, 1.0) };
    let spread = dither * 90.0 / (palette.len().max(1) as f32).cbrt();
    let solid = frames.iter().all(Image::is_opaque);

    let mut out = vec![];
    let err = |e: gif::EncodingError| e.to_string();
    let mut enc = gif::Encoder::new(&mut out, gw, gh, &table).map_err(err)?;
    if o.repeat {
        enc.set_repeat(gif::Repeat::Infinite).map_err(err)?;
    }
    let fps = if o.fps.is_finite() { o.fps.clamp(1.0, 50.0) } else { 20.0 };
    let mut shown: Vec<u8> = vec![];
    for (n, f) in frames.iter().enumerate() {
        let mut idx: Vec<u8> = f
            .pixels()
            .enumerate()
            .map(|(i, p)| {
                if p[3] < 128 {
                    return clear;
                }
                let d = bayer(i % w, i / w) * spread;
                // Whole steps of 4 keep the colour lookups few.
                matcher.find([p[0], p[1], p[2]].map(|v| ((v as f32 + d) / 4.0).round().clamp(0.0, 63.0) as u8 * 4 + 1))
            })
            .collect();
        // Opaque animations only store what changed.
        if solid {
            let next = idx.clone();
            if n > 0 {
                idx.iter_mut().zip(&shown).for_each(|(a, b)| if *a == *b { *a = clear });
            }
            shown = next;
        }
        // Spread rounding over the frames so that the total time is right.
        let at = |n: usize| (n as f32 * 100.0 / fps).round() as u16;
        let frame = gif::Frame {
            delay: at(n % 600 + 1) - at(n % 600),
            dispose: if solid { gif::DisposalMethod::Keep } else { gif::DisposalMethod::Background },
            transparent: Some(clear),
            width: gw,
            height: gh,
            buffer: idx.into(),
            ..Default::default()
        };
        enc.write_frame(&frame).map_err(err)?;
    }
    drop(enc);
    Ok(out)
}
