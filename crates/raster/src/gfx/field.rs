//! Scalar fields: masks, height maps, distances.

use super::V3;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Debug)]
pub struct Field {
    pub w: usize,
    pub h: usize,
    pub v: Vec<f32>,
}

impl Field {
    pub fn from_fn(w: usize, h: usize, mut f: impl FnMut(f32, f32) -> f32) -> Field {
        let (w, h) = (w.max(1), h.max(1));
        let v = (0..w * h).map(|i| f((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect();
        Field { w, h, v }
    }

    pub fn map(mut self, f: impl Fn(f32) -> f32) -> Field {
        self.v.iter_mut().for_each(|v| *v = f(*v));
        self
    }

    pub fn zip(mut self, o: &Field, f: impl Fn(f32, f32) -> f32) -> Field {
        self.v.iter_mut().zip(&o.v).for_each(|(a, b)| *a = f(*a, *b));
        self
    }

    fn cell(&self, x: i64, y: i64) -> f32 {
        let (x, y) = (x.clamp(0, self.w as i64 - 1), y.clamp(0, self.h as i64 - 1));
        self.v[y as usize * self.w + x as usize]
    }

    /// Bilinear, 0 well outside the field.
    pub fn sample(&self, x: f32, y: f32) -> f32 {
        if x < -1.0 || y < -1.0 || x > self.w as f32 + 1.0 || y > self.h as f32 + 1.0 {
            return 0.0;
        }
        let (x, y) = (x - 0.5, y - 0.5);
        let (fx, fy) = (x.floor(), y.floor());
        let (ix, iy, tx, ty) = (fx as i64, fy as i64, x - fx, y - fy);
        let a = self.cell(ix, iy) * (1.0 - tx) + self.cell(ix + 1, iy) * tx;
        let b = self.cell(ix, iy + 1) * (1.0 - tx) + self.cell(ix + 1, iy + 1) * tx;
        a * (1.0 - ty) + b * ty
    }

    /// Surface normal of the height field; `k` scales the heights (in pixels).
    pub fn normal(&self, x: f32, y: f32, k: f32) -> V3 {
        let (ix, iy) = (x as i64, y as i64);
        // Border pixels would see only half the slope.
        let (ix, iy) = (ix.clamp(1, (self.w as i64 - 2).max(1)), iy.clamp(1, (self.h as i64 - 2).max(1)));
        let dx = self.cell(ix + 1, iy) - self.cell(ix - 1, iy);
        let dy = self.cell(ix, iy + 1) - self.cell(ix, iy - 1);
        V3(-dx * 0.5 * k, -dy * 0.5 * k, 1.0).norm()
    }

    pub fn blur(mut self, sigma: f32) -> Field {
        blur(&mut self.v, self.w, self.h, sigma, true);
        self
    }

    /// Same field on a canvas of another size with its corner at (x, y); `fill` elsewhere.
    pub fn placed(&self, w: usize, h: usize, x: i64, y: i64, fill: f32) -> Field {
        Field::from_fn(w, h, |px, py| {
            let (sx, sy) = (px as i64 - x, py as i64 - y);
            if sx < 0 || sy < 0 || sx >= self.w as i64 || sy >= self.h as i64 { fill } else { self.cell(sx, sy) }
        })
    }

    /// Signed distance to the 0.5 contour in pixels, positive inside. Partly covered pixels give
    /// sub-pixel precision.
    pub fn distance(&self) -> Field {
        let start = |full: f32| move |a: f32| {
            let c = (a - full).abs();
            if c < 0.01 { 0.0 } else if c > 0.99 { FAR } else { (c - 0.5).max(0.0).powi(2) }
        };
        let inside = edt(self, start(0.0));
        let outside = edt(self, start(1.0));
        Field { w: self.w, h: self.h, v: inside.iter().zip(&outside).map(|(a, b)| a - b).collect() }
    }

    /// How much of the key light the relief around a point keeps away, 0..1. `reach` in pixels.
    pub fn shadow(&self, x: f32, y: f32, reach: f32) -> f32 {
        const STEPS: usize = 10;
        let l = super::light::key();
        let across = l.0.hypot(l.1);
        let (dx, dy, rise) = (l.0 / across, l.1 / across, l.2 / across * 0.8);
        let z = self.sample(x, y);
        (1..=STEPS)
            .map(|i| {
                let d = reach * i as f32 / STEPS as f32;
                (self.sample(x + dx * d, y + dy * d) - z - d * rise) / (0.6 + d * 0.35)
            })
            .fold(0.0f32, f32::max)
            .min(1.0)
    }
}

const FAR: f32 = 1e12;

/// Exact Euclidean distance transform (Felzenszwalb); `start` gives the squared distance known for
/// a cell from its own value.
fn edt(f: &Field, start: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut d: Vec<f32> = f.v.iter().map(|v| start(*v)).collect();
    let n = f.w.max(f.h);
    let (mut line, mut out) = (vec![0.0; n], vec![0.0; n]);
    let (mut hull, mut cuts) = (vec![0usize; n], vec![0.0f32; n + 1]);
    for x in 0..f.w {
        for y in 0..f.h { line[y] = d[y * f.w + x]; }
        edt_line(&line[..f.h], &mut out, &mut hull, &mut cuts);
        for y in 0..f.h { d[y * f.w + x] = out[y]; }
    }
    for y in 0..f.h {
        line[..f.w].copy_from_slice(&d[y * f.w..][..f.w]);
        edt_line(&line[..f.w], &mut out, &mut hull, &mut cuts);
        d[y * f.w..][..f.w].copy_from_slice(&out[..f.w]);
    }
    d.into_iter().map(f32::sqrt).collect()
}

/// Lower envelope of parabolas.
fn edt_line(f: &[f32], out: &mut [f32], hull: &mut [usize], cuts: &mut [f32]) {
    let sq = |i: usize| (i * i) as f64;
    let mut k = 0;
    hull[0] = 0;
    cuts[0] = f32::NEG_INFINITY;
    cuts[1] = f32::INFINITY;
    for q in 1..f.len() {
        loop {
            let p = hull[k];
            let s = (((f[q] as f64 + sq(q)) - (f[p] as f64 + sq(p))) / (2 * (q - p)) as f64) as f32;
            if s <= cuts[k] && k > 0 {
                k -= 1;
                continue;
            }
            k += 1;
            hull[k] = q;
            cuts[k] = s;
            cuts[k + 1] = f32::INFINITY;
            break;
        }
    }
    k = 0;
    for (q, o) in out.iter_mut().enumerate().take(f.len()) {
        while cuts[k + 1] < q as f32 { k += 1; }
        let d = q as f32 - hull[k] as f32;
        *o = d * d + f[hull[k]];
    }
}

/// Outer outlines of a mask as evenly spaced points, for things that follow an edge: stitches, beads.
#[derive(Clone, Debug)]
pub struct Contour {
    pub points: Vec<(f32, f32)>,
}

impl Contour {
    /// Longest contour at `level` of a field, resampled `step` pixels apart and closed.
    pub fn longest(f: &Field, level: f32, step: f32) -> Option<Contour> {
        let loops = trace(f, level);
        let len = |c: &Vec<(f32, f32)>| -> f32 { c.iter().zip(c.iter().cycle().skip(1)).map(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1)).sum() };
        let best = loops.into_iter().max_by(|a, b| len(a).total_cmp(&len(b)))?;
        let total = len(&best);
        let n = ((total / step.max(0.5)).round() as usize).clamp(3, 20_000);
        let gap = total / n as f32;
        let (mut points, mut left) = (Vec::with_capacity(n), 0.0);
        for (a, b) in best.iter().zip(best.iter().cycle().skip(1)) {
            let l = (a.0 - b.0).hypot(a.1 - b.1);
            while left < l && points.len() < n {
                let t = left / l;
                points.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                left += gap;
            }
            left -= l;
        }
        Some(Contour { points })
    }

    /// Position along the outline (0..number of points) of the point nearest to each pixel within
    /// `reach`; -1 further away.
    pub fn along(&self, w: usize, h: usize, reach: f32) -> Field {
        let mut near = vec![f32::MAX; w * h];
        let mut out = Field::from_fn(w, h, |_, _| -1.0);
        for (i, &(px, py)) in self.points.iter().enumerate() {
            let t = self.tangent(i);
            for y in ((py - reach).max(0.0) as usize)..(((py + reach).max(0.0) as usize) + 1).min(h) {
                for x in ((px - reach).max(0.0) as usize)..(((px + reach).max(0.0) as usize) + 1).min(w) {
                    let (dx, dy) = (x as f32 + 0.5 - px, y as f32 + 0.5 - py);
                    let d = dx * dx + dy * dy;
                    if d < near[y * w + x] && d < reach * reach {
                        near[y * w + x] = d;
                        out.v[y * w + x] = (i as f32 + (dx * t.0 + dy * t.1).clamp(-1.0, 1.0)).max(0.0);
                    }
                }
            }
        }
        out
    }

    /// Unit tangent at a point, smoothed over its neighbours.
    pub fn tangent(&self, i: usize) -> (f32, f32) {
        let n = self.points.len();
        let (a, b) = (self.points[(i + n - 1) % n], self.points[(i + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy).max(1e-6);
        (dx / l, dy / l)
    }
}

/// Marching squares; the field is treated as surrounded by low values, so every loop closes.
fn trace(f: &Field, level: f32) -> Vec<Vec<(f32, f32)>> {
    let (w, h) = (f.w as i64, f.h as i64);
    let val = |x: i64, y: i64| if x < 0 || y < 0 || x >= w || y >= h { level - 1.0 } else { f.v[(y * w + x) as usize] };
    // An edge of the grid is (x, y, vertical?); each cell links two of its edges.
    let mut next = std::collections::HashMap::new();
    for y in -1..h {
        for x in -1..w {
            let c = [val(x, y), val(x + 1, y), val(x + 1, y + 1), val(x, y + 1)].map(|v| v >= level);
            let e = [(x, y, false), (x + 1, y, true), (x, y + 1, false), (x, y, true)];
            // Walk with the inside on the right.
            for i in 0..4 {
                // Entering through side i: corner i outside, corner i+1 inside.
                if !c[i] && c[(i + 1) % 4] {
                    let j = (1..4).map(|k| (i + k) % 4).find(|&j| c[j] && !c[(j + 1) % 4]).unwrap_or(i);
                    next.insert(e[i], e[j]);
                }
            }
        }
    }
    let point = |(x, y, vertical): (i64, i64, bool)| {
        let (a, b) = (val(x, y), if vertical { val(x, y + 1) } else { val(x + 1, y) });
        let t = if (b - a).abs() < 1e-9 { 0.5 } else { ((level - a) / (b - a)).clamp(0.0, 1.0) };
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        if vertical { (px, py + t) } else { (px + t, py) }
    };
    let mut keys: Vec<_> = next.keys().copied().collect();
    keys.sort_unstable();
    let mut loops = vec![];
    for start in keys {
        let (mut at, mut out) = (start, vec![]);
        while let Some(n) = next.remove(&at) {
            out.push(point(at));
            at = n;
        }
        if out.len() > 2 {
            loops.push(out);
        }
    }
    loops
}

/// Gaussian blur of a w × h grid. With `clamp`, edge values continue outside; otherwise zero does.
pub fn blur<T>(v: &mut [T], w: usize, h: usize, sigma: f32, clamp: bool)
where
    T: Copy + Default + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    if sigma.is_nan() || sigma <= 0.05 || v.is_empty() {
        return;
    }
    let n = w.max(h);
    let mut line = vec![T::default(); n];
    let mut tmp = vec![T::default(); n];
    for y in 0..h {
        blur_line(&mut v[y * w..][..w], &mut tmp, sigma, clamp);
    }
    for x in 0..w {
        for y in 0..h { line[y] = v[y * w + x]; }
        blur_line(&mut line[..h], &mut tmp, sigma, clamp);
        for y in 0..h { v[y * w + x] = line[y]; }
    }
}

fn blur_line<T>(line: &mut [T], tmp: &mut [T], sigma: f32, clamp: bool)
where
    T: Copy + Default + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    let n = line.len();
    let get = |l: &[T], i: i64| {
        if i >= 0 && (i as usize) < n { l[i as usize] } else if clamp { l[i.clamp(0, n as i64 - 1) as usize] } else { T::default() }
    };
    if sigma < 2.0 {
        let r = (sigma * 3.0).ceil() as i64;
        let mut k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
        let s: f32 = k.iter().sum();
        k.iter_mut().for_each(|v| *v /= s);
        for (i, t) in tmp[..n].iter_mut().enumerate() {
            *t = k.iter().enumerate().fold(T::default(), |a, (j, k)| a + get(line, i as i64 + j as i64 - r) * *k);
        }
        line.copy_from_slice(&tmp[..n]);
        return;
    }
    // Three box passes; the fractional edge weight keeps the result smooth in sigma.
    let width = (4.0 * sigma * sigma + 1.0).sqrt();
    let r = ((width - 1.0) / 2.0).floor();
    let edge = (width - (2.0 * r + 1.0)) / 2.0;
    let r = r as i64;
    for _ in 0..3 {
        let mut sum = (-r..=r).fold(T::default(), |a, i| a + get(line, i));
        for (i, t) in tmp[..n].iter_mut().enumerate() {
            let i = i as i64;
            *t = (sum + (get(line, i - r - 1) + get(line, i + r + 1)) * edge) * (1.0 / width);
            sum = sum + get(line, i + r + 1) - get(line, i - r);
        }
        line.copy_from_slice(&tmp[..n]);
    }
}

