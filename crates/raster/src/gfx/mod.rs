//! Small software renderer behind the mockups: linear-light float pixels, height fields, meshes.

pub mod field;
pub mod light;
pub mod mesh;
pub mod noise;

pub use field::{Contour, Field};
pub use light::{Mat, Metal};
pub use mesh::{Frag, Grid};

use crate::Image;
use std::ops::{Add, Mul, Neg, Sub};

/// Vector or linear-light colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3(pub f32, pub f32, pub f32);

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 { V3(self.0 + o.0, self.1 + o.1, self.2 + o.2) }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 { V3(self.0 - o.0, self.1 - o.1, self.2 - o.2) }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 { V3(self.0 * k, self.1 * k, self.2 * k) }
}
impl Mul for V3 {
    type Output = V3;
    fn mul(self, o: V3) -> V3 { V3(self.0 * o.0, self.1 * o.1, self.2 * o.2) }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 { self * -1.0 }
}

impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.0 * o.0 + self.1 * o.1 + self.2 * o.2 }

    pub fn cross(self, o: V3) -> V3 {
        V3(self.1 * o.2 - self.2 * o.1, self.2 * o.0 - self.0 * o.2, self.0 * o.1 - self.1 * o.0)
    }

    pub fn len(self) -> f32 { self.dot(self).sqrt() }

    pub fn norm(self) -> V3 { self * (1.0 / self.len().max(1e-12)) }

    /// Perceived brightness of a linear colour.
    pub fn luma(self) -> f32 { self.0 * 0.2126 + self.1 * 0.7152 + self.2 * 0.0722 }

    pub fn lerp(self, o: V3, t: f32) -> V3 { self + (o - self) * t }

    /// Moves towards grey (`k` < 1) or away from it.
    pub fn saturate(self, k: f32) -> V3 {
        let l = self.luma();
        let c = V3(l, l, l).lerp(self, k);
        V3(c.0.max(0.0), c.1.max(0.0), c.2.max(0.0))
    }
}

/// Premultiplied linear RGBA.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Px(pub [f32; 4]);

impl Add for Px {
    type Output = Px;
    fn add(self, o: Px) -> Px { Px(std::array::from_fn(|i| self.0[i] + o.0[i])) }
}
impl Sub for Px {
    type Output = Px;
    fn sub(self, o: Px) -> Px { Px(std::array::from_fn(|i| self.0[i] - o.0[i])) }
}
impl Mul<f32> for Px {
    type Output = Px;
    fn mul(self, k: f32) -> Px { Px(self.0.map(|v| v * k)) }
}

impl Px {
    pub fn new(c: V3, a: f32) -> Px { Px([c.0 * a, c.1 * a, c.2 * a, a]) }

    pub fn a(self) -> f32 { self.0[3] }

    /// Colour without the premultiplication.
    pub fn rgb(self) -> V3 {
        let k = if self.0[3] > 1e-5 { 1.0 / self.0[3] } else { 0.0 };
        V3(self.0[0] * k, self.0[1] * k, self.0[2] * k)
    }

    pub fn over(self, below: Px) -> Px { self + below * (1.0 - self.0[3]) }
}

pub fn to_linear(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

pub fn to_srgb(v: f32) -> f32 {
    if v <= 0.003_130_8 { v.max(0.0) * 12.92 } else { 1.055 * v.min(1.0).powf(1.0 / 2.4) - 0.055 }
}

/// Linear colour from `0xrrggbb`.
pub fn hex(c: u32) -> V3 { rgb8([(c >> 16) as u8, (c >> 8) as u8, c as u8]) }

pub fn rgb8(c: [u8; 3]) -> V3 { V3(to_linear(c[0]), to_linear(c[1]), to_linear(c[2])) }

pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

pub fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A floating-point picture.
#[derive(Clone, Debug)]
pub struct Buf {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Px>,
}

impl Buf {
    pub fn new(w: usize, h: usize) -> Buf {
        let (w, h) = (w.max(1), h.max(1));
        Buf { w, h, px: vec![Px::default(); w * h] }
    }

    /// Calls `f` with every pixel centre.
    pub fn from_fn(w: usize, h: usize, mut f: impl FnMut(f32, f32) -> Px) -> Buf {
        let mut b = Buf::new(w, h);
        for (y, row) in b.px.chunks_exact_mut(w.max(1)).enumerate() {
            for (x, p) in row.iter_mut().enumerate() {
                *p = f(x as f32 + 0.5, y as f32 + 0.5);
            }
        }
        b
    }

    /// Opaque picture.
    pub fn paint(w: usize, h: usize, mut f: impl FnMut(f32, f32) -> V3) -> Buf {
        Buf::from_fn(w, h, |x, y| Px::new(f(x, y), 1.0))
    }

    pub fn from_image(img: &Image) -> Buf {
        let lut: Vec<f32> = (0..=255).map(to_linear).collect();
        let mut b = Buf::new(img.width as usize, img.height as usize);
        for (p, s) in b.px.iter_mut().zip(img.rgba.chunks_exact(4)) {
            *p = Px::new(V3(lut[s[0] as usize], lut[s[1] as usize], lut[s[2] as usize]), s[3] as f32 / 255.0);
        }
        b
    }

    /// Converts to 8 bits with a soft highlight shoulder and a trace of dither against banding.
    pub fn to_image(&self) -> Image {
        let lut: Vec<f32> = (0..=4096).map(|i| to_srgb(shoulder(i as f32 / 1024.0)) * 255.0).collect();
        let mut out = Vec::with_capacity(self.px.len() * 4);
        for (i, p) in self.px.iter().enumerate() {
            let c = p.rgb();
            let dither = noise::hash(i as i32, 0, 77) - 0.5;
            for v in [c.0, c.1, c.2] {
                let k = (v * 1024.0).clamp(0.0, 4095.0);
                let v = mix(lut[k as usize], lut[k as usize + 1], k.fract());
                out.push((v + dither + 0.5).clamp(0.0, 255.0) as u8);
            }
            out.push((p.a() * 255.0 + 0.5).clamp(0.0, 255.0) as u8);
        }
        Image { width: self.w as u32, height: self.h as u32, rgba: out }
    }

    pub fn at(&self, x: i64, y: i64) -> Px {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 { Px::default() } else { self.px[y as usize * self.w + x as usize] }
    }

    /// Bilinear sample at pixel coordinates; transparent outside.
    pub fn sample(&self, x: f32, y: f32) -> Px {
        let (x, y) = ((x - 0.5).clamp(-9.0, 1e6), (y - 0.5).clamp(-9.0, 1e6));
        let (fx, fy) = (x.floor(), y.floor());
        let (ix, iy, tx, ty) = (fx as i64, fy as i64, x - fx, y - fy);
        let top = self.at(ix, iy) * (1.0 - tx) + self.at(ix + 1, iy) * tx;
        let bot = self.at(ix, iy + 1) * (1.0 - tx) + self.at(ix + 1, iy + 1) * tx;
        top * (1.0 - ty) + bot * ty
    }

    /// Bilinear sample by fraction of the picture, clamped to the edge pixels.
    pub fn uv(&self, u: f32, v: f32) -> Px {
        let (w, h) = (self.w as f32, self.h as f32);
        self.sample((u * w).clamp(0.5, w - 0.5), (v * h).clamp(0.5, h - 0.5))
    }

    /// Area-averaged when shrinking, bilinear when growing.
    pub fn resized(&self, w: usize, h: usize) -> Buf {
        let (w, h) = (w.max(1), h.max(1));
        if (w, h) == (self.w, self.h) {
            return self.clone();
        }
        let cols = weights(self.w, w);
        let rows = weights(self.h, h);
        let mut mid = Buf::new(w, self.h);
        for y in 0..self.h {
            let src = &self.px[y * self.w..][..self.w];
            for (d, k) in mid.px[y * w..][..w].iter_mut().zip(&cols) {
                *d = k.1.iter().zip(&src[k.0..]).fold(Px::default(), |s, (k, p)| s + *p * *k);
            }
        }
        let mut out = Buf::new(w, h);
        for (y, k) in rows.iter().enumerate() {
            for (i, k1) in k.1.iter().enumerate() {
                let src = &mid.px[(k.0 + i) * w..][..w];
                for (d, s) in out.px[y * w..][..w].iter_mut().zip(src) {
                    *d = *d + *s * *k1;
                }
            }
        }
        out
    }

    pub fn crop(&self, x: usize, y: usize, w: usize, h: usize) -> Buf {
        Buf::from_fn(w, h, |px, py| self.at((px + x as f32) as i64, (py + y as f32) as i64))
    }

    /// Draws `src` on top with its corner at (x, y).
    pub fn over(&mut self, src: &Buf, x: i64, y: i64) {
        for sy in 0..src.h as i64 {
            let dy = y + sy;
            if dy < 0 || dy >= self.h as i64 { continue; }
            for sx in (-x).max(0)..(src.w as i64).min(self.w as i64 - x) {
                let s = src.px[sy as usize * src.w + sx as usize];
                if s.a() > 0.0 {
                    let d = &mut self.px[dy as usize * self.w + (x + sx) as usize];
                    *d = s.over(*d);
                }
            }
        }
    }

    /// Recomputes every pixel from its old value.
    pub fn each(&mut self, mut f: impl FnMut(f32, f32, Px) -> Px) {
        let w = self.w;
        for (i, p) in self.px.iter_mut().enumerate() {
            *p = f((i % w) as f32 + 0.5, (i / w) as f32 + 0.5, *p);
        }
    }

    /// Multiplies light by `1 - strength * mask`, with the mask shifted by (dx, dy).
    pub fn shade_by(&mut self, mask: &Field, dx: f32, dy: f32, strength: f32) {
        self.each(|x, y, p| {
            let k = 1.0 - strength * mask.sample(x - dx, y - dy);
            let mut o = p * k;
            o.0[3] = p.a();
            o
        });
    }

    pub fn blur(&mut self, sigma: f32) { field::blur(&mut self.px, self.w, self.h, sigma, true); }

    pub fn alpha(&self) -> Field { Field { w: self.w, h: self.h, v: self.px.iter().map(|p| p.a()).collect() } }

    /// Camera touches: darker corners and a little grain.
    pub fn finish(mut self, vignette: f32, grain: f32) -> Image {
        let (w, h) = (self.w as f32, self.h as f32);
        self.each(|x, y, p| {
            let (dx, dy) = (x / w - 0.5, y / h - 0.5);
            let v = 1.0 - vignette * smooth(0.1, 0.62, dx * dx + dy * dy);
            let g = 1.0 + grain * (noise::hash(x as i32, y as i32, 5) - 0.5);
            let mut o = p * (v * g);
            o.0[3] = p.a();
            o
        });
        self.to_image()
    }
}

/// Filmic-ish shoulder: values under 0.75 are untouched, brighter ones roll off to white.
fn shoulder(v: f32) -> f32 {
    if v < 0.75 { v } else { 0.75 + 0.25 * (1.0 - (-(v - 0.75) / 0.25).exp()) }
}

/// For each target pixel: first source pixel and the weights to apply from there.
fn weights(from: usize, to: usize) -> Vec<(usize, Vec<f32>)> {
    let k = from as f32 / to as f32;
    let r = k.max(1.0);
    (0..to)
        .map(|i| {
            let c = (i as f32 + 0.5) * k;
            let lo = (c - r).floor().max(0.0) as usize;
            let hi = ((c + r).ceil() as usize).min(from);
            let mut w: Vec<f32> = (lo..hi.max(lo + 1)).map(|j| (1.0 - ((j as f32 + 0.5 - c) / r).abs()).max(0.0)).collect();
            let sum: f32 = w.iter().sum::<f32>().max(1e-9);
            w.iter_mut().for_each(|v| *v /= sum);
            (lo.min(from - 1), w)
        })
        .collect()
}
