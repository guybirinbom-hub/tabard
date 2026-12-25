//! Turning pictures (scans, photographs of drawings, logos) into vector artwork.
//!
//! A picture is reduced to one threshold or to a few flat colours. Each colour's outline is
//! followed with marching squares on a slightly blurred mask, which places it between pixels, and
//! [`fit`](crate::fit) turns it into curves that keep sharp corners. Colours are stacked: the
//! biggest one also lies beneath the others, so no gaps can show between them.

use crate::draw::{contour_path, from_path};
use crate::fit::{fit, Fit};
use crate::geom::polygon;
use crate::import::{store, Art, Paint, Piece};
use crate::model::{CustomArt, Tint};
use crate::Rgb;
use kurbo::{BezPath, Point, Shape as _};
use serde::{Deserialize, Serialize};

/// Pictures are reduced to this many pixels on the longer side before tracing.
const SIDE: usize = 720;
/// Largest picture accepted, in pixels.
const MAX_PIXELS: usize = 100_000_000;
const MAX_LOOPS: usize = 3000;
pub const MAX_COLORS: u32 = 8;

/// What to look for when tracing in a single colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Subject {
    /// Ink on paper.
    #[default]
    Dark,
    /// Light lines on a dark ground.
    Light,
    /// Everything that is not background: gives a silhouette.
    Whole,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Options {
    /// 1 = a single threshold, up to [`MAX_COLORS`] = that many flat colours.
    pub colors: u32,
    pub subject: Subject,
    /// 0..1; how dark (or light, or different from the background) something must be.
    pub threshold: f64,
    /// 0 = follow every pixel, 1 = generous curves.
    pub smooth: f64,
    /// 0..1; size of specks to ignore.
    pub specks: f64,
    /// Leave out the colour found along the edges of the picture. Only for several colours.
    pub drop_background: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { colors: 1, subject: Subject::Dark, threshold: 0.5, smooth: 0.35, specks: 0.2, drop_background: true }
    }
}

/// A picture prepared for tracing, so that trying other settings is quick.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scan {
    w: usize,
    h: usize,
    /// Colour over white and coverage, all 0..1.
    #[serde(with = "pixels")]
    px: Vec<[f32; 4]>,
    background: [f32; 3],
    transparent: bool,
    /// Has soft shades all over, as opposed to a drawing with flat areas.
    photo: bool,
}

/// Pixels as text, eight bits per channel.
mod pixels {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(px: &[[f32; 4]], s: S) -> Result<S::Ok, S::Error> {
        let bytes: Vec<u8> = px.iter().flatten().map(|v| (v * 255.0).round() as u8).collect();
        s.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<[f32; 4]>, D::Error> {
        let bytes = STANDARD.decode(String::deserialize(d)?).map_err(D::Error::custom)?;
        Ok(bytes.chunks_exact(4).map(|p| [0, 1, 2, 3].map(|i| f32::from(p[i]) / 255.0)).collect())
    }
}

impl Scan {
    /// `rgba` has four bytes per pixel, not premultiplied.
    pub fn new(width: usize, height: usize, rgba: &[u8]) -> Result<Scan, String> {
        if width < 2 || height < 2 || width.checked_mul(height).is_none_or(|n| n > MAX_PIXELS || rgba.len() != n * 4) {
            return Err("This picture has a size that cannot be traced.".into());
        }
        let (w, h, px) = reduce(width, height, rgba);
        let clear = px.iter().filter(|p| p[3] < 0.5).count();
        let transparent = clear * 50 > px.len();
        let mut scan = Scan { w, h, px, background: [1.0; 3], transparent, photo: false };
        scan.photo = scan.has_soft_shades();
        if scan.photo {
            // Without its grain and small detail, so that the areas come out large and calm.
            scan.px = calm(&scan.px, w, h, w.max(h) / 150);
        }
        scan.background = scan.edge_color();
        Ok(scan)
    }

    /// Settings that suit the picture.
    pub fn suggest(&self) -> Options {
        let light = luma(self.background) > 0.5;
        let subject = if self.transparent {
            Subject::Whole
        } else if light {
            Subject::Dark
        } else {
            Subject::Light
        };
        let mut o = Options { subject, ..Default::default() };
        o.threshold = self.auto_threshold(subject);
        o.colors = self.count_colors();
        if self.photo {
            // The whole picture as a poster; one colour or a cut-out would hardly be recognised.
            o = Options { colors: 6, smooth: 0.45, specks: 0.35, drop_background: false, ..o };
        }
        o
    }

    /// Whether a few flat colours are far from describing the picture. Shades of a single colour, as
    /// in a pencil drawing, do not count.
    fn has_soft_shades(&self) -> bool {
        let colors: Vec<[f32; 3]> = self.palette(4, &self.flat()).into_iter().map(|c| c.0).collect();
        let solid: Vec<[f32; 3]> = self.px.iter().filter(|p| p[3] >= 0.5).map(|p| color(*p)).collect();
        let far = solid.iter().filter(|c| distance(**c, colors[nearest(&colors, **c)]) > 0.045).count();
        far * 3 > solid.len()
    }

    /// The level that best separates two groups of pixels (Otsu's method).
    pub fn auto_threshold(&self, subject: Subject) -> f64 {
        if subject == Subject::Whole && self.transparent {
            return 0.5;
        }
        let mut hist = [0u32; 64];
        for v in self.measure(subject) {
            hist[(v * 63.0) as usize & 63] += 1;
        }
        let total: f64 = hist.iter().map(|&n| f64::from(n)).sum();
        let sum: f64 = hist.iter().enumerate().map(|(i, &n)| i as f64 * f64::from(n)).sum();
        let (mut below, mut sum_below, mut best) = (0.0, 0.0, (0.0, 32.0));
        for (i, &n) in hist.iter().enumerate().take(63) {
            below += f64::from(n);
            sum_below += i as f64 * f64::from(n);
            let above = total - below;
            if below > 0.0 && above > 0.0 {
                let gap = sum_below / below - (sum - sum_below) / above;
                let spread = below * above * gap * gap;
                if spread > best.0 * 1.0001 {
                    best = (spread, i as f64 + 1.0);
                }
            }
        }
        // Low thresholds mean "keep more".
        (best.1 / 64.0).clamp(0.05, 0.95)
    }

    /// How much each pixel is part of the subject, 0..1.
    fn measure(&self, subject: Subject) -> Vec<f32> {
        let bg = self.background;
        self.px
            .iter()
            .map(|p| match subject {
                Subject::Dark => 1.0 - luma([p[0], p[1], p[2]]),
                Subject::Light => luma([p[0], p[1], p[2]]) * p[3],
                Subject::Whole if self.transparent => p[3],
                Subject::Whole => (distance([p[0], p[1], p[2]], bg) * 1.4).min(1.0),
            })
            .collect()
    }

    /// The most common colour along the edges.
    fn edge_color(&self) -> [f32; 3] {
        let (w, h) = (self.w, self.h);
        let edge = (0..w).flat_map(|x| [x, x + (h - 1) * w]).chain((0..h).flat_map(|y| [y * w, y * w + w - 1]));
        let mut bins: Vec<([f32; 3], f32)> = vec![];
        for p in edge.map(|i| self.px[i]) {
            let c = [p[0], p[1], p[2]];
            match bins.iter().position(|b| distance(b.0, c) < 0.08) {
                Some(i) => bins[i].1 += 1.0,
                None if bins.len() < 64 => bins.push((c, 1.0)),
                None => {}
            }
        }
        bins.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or([1.0; 3], |b| b.0)
    }

    /// Pixels that look like their neighbours: the inside of areas, without blended edges.
    fn flat(&self) -> Vec<bool> {
        if self.photo {
            // Shades are not blends of two neighbours here; all of them count.
            return vec![true; self.px.len()];
        }
        let (w, h) = (self.w as i64, self.h as i64);
        let at = |x: i64, y: i64| self.px[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
        (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .map(|(x, y)| {
                let p = at(x, y);
                [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dy)| {
                    let q = at(x + dx, y + dy);
                    distance([p[0], p[1], p[2]], [q[0], q[1], q[2]]) < 0.06 && (p[3] - q[3]).abs() < 0.2
                })
            })
            .collect()
    }

    fn solid(&self, i: usize) -> bool {
        self.px[i][3] >= 0.5
    }

    /// Whether the picture has see-through parts, which are then taken for its background.
    pub fn is_transparent(&self) -> bool {
        self.transparent
    }

    /// How many clearly different colours the picture has, counting no further than `most`.
    pub fn distinct_colors(&self, most: u32) -> u32 {
        self.palette(most as usize, &self.flat()).len() as u32
    }

    /// Up to `k` colours that sum up the picture, most common first.
    fn palette(&self, k: usize, flat: &[bool]) -> Vec<([f32; 3], f64)> {
        // Colours are counted in a coarse cube first, which makes the clustering independent of size.
        let mut cube = std::collections::BTreeMap::<[u8; 3], ([f64; 3], f64)>::new();
        for (i, p) in self.px.iter().enumerate().filter(|(i, _)| self.solid(*i)) {
            let key = [p[0], p[1], p[2]].map(|v| (v * 15.99) as u8);
            let e = cube.entry(key).or_default();
            let weight = if flat[i] { 1.0 } else { 0.02 };
            (0..3).for_each(|c| e.0[c] += f64::from(p[c]) * weight);
            e.1 += weight;
        }
        let points: Vec<([f32; 3], f64)> = cube.values().map(|(s, n)| (s.map(|v| (v / n) as f32), *n)).collect();
        let total: f64 = points.iter().map(|p| p.1).sum();
        let Some(first) = points.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { return vec![] };
        let mut centers = vec![first.0];
        while centers.len() < k {
            let gap = |c: [f32; 3]| centers.iter().map(|&o| distance(o, c)).fold(f32::MAX, f32::min);
            let next = points.iter().filter(|p| p.1 > total * 0.0015).max_by(|a, b| {
                let v = |p: &([f32; 3], f64)| f64::from(gap(p.0)).powi(2) * p.1.sqrt();
                v(a).total_cmp(&v(b))
            });
            match next {
                Some(p) if gap(p.0) > 0.09 => centers.push(p.0),
                _ => break,
            }
        }
        let mut out: Vec<([f32; 3], f64)> = vec![];
        for _ in 0..12 {
            let mut sums = vec![([0.0f64; 3], 0.0f64); centers.len()];
            for (c, n) in &points {
                let s = &mut sums[nearest(&centers, *c)];
                (0..3).for_each(|i| s.0[i] += f64::from(c[i]) * n);
                s.1 += n;
            }
            for (c, s) in centers.iter_mut().zip(&sums) {
                if s.1 > 0.0 {
                    *c = s.0.map(|v| (v / s.1) as f32);
                }
            }
            out = centers.iter().zip(&sums).map(|(c, s)| (*c, s.1)).collect();
        }
        out.retain(|c| c.1 > 0.0);
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }

    /// How many clearly different colours a drawing has besides its background, 1..=4.
    fn count_colors(&self) -> u32 {
        let all = self.palette(6, &self.flat());
        let total: f64 = all.iter().map(|c| c.1).sum();
        let own = all.iter().filter(|c| (self.transparent || distance(c.0, self.background) > 0.12) && c.1 > total * 0.01);
        let own: Vec<_> = own.collect();
        // A pencil drawing or a photocopy has shades, not colours.
        let grey = |c: &[f32; 3]| c.iter().fold(0.0, |a: f32, v| a.max(*v)) - c.iter().fold(1.0, |a: f32, v| a.min(*v)) < 0.08;
        if own.iter().all(|c| grey(&c.0)) && grey(&self.background) {
            return 1;
        }
        (own.len() as u32).clamp(1, 4)
    }

    /// Traces the picture.
    pub fn trace(&self, name: &str, o: &Options) -> Result<CustomArt, String> {
        let layers = if o.colors <= 1 { vec![(Rgb::BLACK, self.threshold(o))] } else { self.layers(o) };
        let smooth = num(o.smooth, 0.35);
        let mut art = Art::default();
        for (color, field) in layers {
            let path = self.follow(&field, smooth, num(o.specks, 0.2));
            if !path.elements().is_empty() {
                art.pieces.push(solid_piece(path, color));
            }
        }
        if art.pieces.is_empty() {
            return Err("Nothing is left at these settings. Trace more of the picture, or ignore fewer specks.".into());
        }
        let order = [Tint::First, Tint::Second, Tint::Third];
        let tints = art
            .pieces
            .iter()
            .enumerate()
            .filter_map(|(i, p)| art.color_of(p.fill).map(|c| (c, order.get(i).copied().unwrap_or(Tint::Own(c)))))
            .collect();
        Ok(CustomArt { tints, tintable: true, ..store(name, art)? })
    }

    /// Field whose 0.5 line is the outline.
    fn threshold(&self, o: &Options) -> Vec<f32> {
        let level = (num(o.threshold, 0.5) as f32).clamp(0.02, 0.98);
        self.measure(o.subject).into_iter().map(|v| (0.5 + (v - level) * 2.5).clamp(0.0, 1.0)).collect()
    }

    fn layers(&self, o: &Options) -> Vec<(Rgb, Vec<f32>)> {
        let flat = self.flat();
        let want = o.colors.min(MAX_COLORS) as usize;
        let drop = o.drop_background && !self.transparent;
        let mut colors: Vec<[f32; 3]> = self.palette(want + usize::from(drop), &flat).into_iter().map(|c| c.0).collect();
        if drop && colors.len() > 1 {
            // Label 0 is what gets left out.
            let bg = colors.remove(nearest(&colors, self.background));
            colors.insert(0, bg);
        }
        let labels = self.label(&colors, &flat);
        let from = usize::from(drop && colors.len() > 1);
        (from..colors.len())
            .map(|i| {
                let mask = (0..labels.len()).map(|p| if self.beneath(&labels, p, i as u8) { 1.0 } else { 0.0 }).collect();
                (rgb(colors[i]), mask)
            })
            .collect()
    }

    /// Whether layer `i` covers a pixel: its own, and those of the layers above it unless they lie
    /// at the very edge, where this layer would show as a rim around them.
    fn beneath(&self, labels: &[u8], pixel: usize, i: u8) -> bool {
        let l = labels[pixel];
        if l == NONE || l <= i {
            return l == i;
        }
        let (x, y) = (pixel % self.w, pixel / self.w);
        let around = |v: usize, n: usize| v.saturating_sub(2)..(v + 3).min(n);
        around(y, self.h).all(|ny| {
            let row = &labels[ny * self.w..][around(x, self.w)];
            row.iter().all(|&o| o != NONE && o >= i)
        })
    }

    /// Colour index per pixel. Blended edge pixels take one of the colours beside them, or every
    /// red shape on white would get a pink rim.
    fn label(&self, colors: &[[f32; 3]], flat: &[bool]) -> Vec<u8> {
        let direct: Vec<u8> =
            (0..self.px.len()).map(|i| if self.solid(i) { nearest(colors, color(self.px[i])) as u8 } else { NONE }).collect();
        let (w, h) = (self.w as i64, self.h as i64);
        (0..self.px.len())
            .map(|i| {
                if flat[i] || direct[i] == NONE {
                    return direct[i];
                }
                let (x, y) = (i as i64 % w, i as i64 / w);
                let mut best = (f32::MAX, direct[i]);
                for (dx, dy) in (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))) {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let j = (ny * w + nx) as usize;
                    if flat[j] && direct[j] != NONE {
                        let d = distance(colors[direct[j] as usize], color(self.px[i]));
                        if d < best.0 {
                            best = (d, direct[j]);
                        }
                    }
                }
                best.1
            })
            .collect()
    }

    /// Outline of the area where the field is above one half.
    fn follow(&self, field: &[f32], smooth: f64, specks: f64) -> BezPath {
        let blurred = blur(field, self.w, self.h, 0.55 + 2.2 * smooth * smooth);
        let long = self.w.max(self.h) as f64;
        let least = (specks * specks * 0.06 * long).powi(2).max(3.0);
        let mut loops: Vec<(f64, Vec<Point>)> =
            outlines(&blurred, self.w, self.h).into_iter().map(|l| (polygon(&l).area().abs(), l)).filter(|l| l.0 >= least).collect();
        loops.sort_by(|a, b| b.0.total_cmp(&a.0));
        loops.truncate(MAX_LOOPS);
        let how = Fit { tolerance: 0.3 + 1.3 * smooth, corner: 38.0 + 55.0 * smooth, reach: 3.5 + 6.0 * smooth };
        loops.iter().map(|(_, l)| contour_path(&fit(l, true, &how))).filter(|p| !p.elements().is_empty()).flatten().collect()
    }
}

/// Label of transparent pixels.
const NONE: u8 = u8::MAX;

fn num(v: f64, otherwise: f64) -> f64 {
    if v.is_nan() { otherwise } else { v.clamp(0.0, 1.0) }
}

fn color(p: [f32; 4]) -> [f32; 3] {
    [p[0], p[1], p[2]]
}

fn rgb(c: [f32; 3]) -> Rgb {
    let [r, g, b] = c.map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8);
    Rgb(r, g, b)
}

fn luma(c: [f32; 3]) -> f32 {
    c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11
}

/// 0 = same, 1 = black against white. Brightness counts most, as it does for the eye.
fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (0.35 * d[0] * d[0] + 0.45 * d[1] * d[1] + 0.2 * d[2] * d[2]).sqrt()
}

fn nearest(colors: &[[f32; 3]], c: [f32; 3]) -> usize {
    (0..colors.len()).min_by(|&a, &b| distance(colors[a], c).total_cmp(&distance(colors[b], c))).unwrap_or(0)
}

fn solid_piece(path: BezPath, color: Rgb) -> Piece {
    Piece {
        path,
        fill: Paint::Solid(color),
        fill_opacity: 1.0,
        even_odd: false,
        stroke: Paint::None,
        stroke_opacity: 1.0,
        stroke_width: 0.0,
        cap: "butt",
        join: "miter",
        clips: vec![],
    }
}

/// Averages the picture down to [`SIDE`] and puts it on white.
fn reduce(w: usize, h: usize, rgba: &[u8]) -> (usize, usize, Vec<[f32; 4]>) {
    let k = (w.max(h) as f64 / SIDE as f64).max(1.0);
    let (nw, nh) = (((w as f64 / k).round() as usize).max(2), ((h as f64 / k).round() as usize).max(2));
    let span = |i: usize, n: usize, full: usize| {
        let a = i * full / n;
        a..((i + 1) * full / n).clamp(a + 1, full)
    };
    let mut out = Vec::with_capacity(nw * nh);
    for y in 0..nh {
        for x in 0..nw {
            let (mut sum, mut n) = ([0.0f32; 4], 0.0);
            for sy in span(y, nh, h) {
                for sx in span(x, nw, w) {
                    let p = &rgba[(sy * w + sx) * 4..][..4];
                    let a = f32::from(p[3]) / 255.0;
                    (0..3).for_each(|c| sum[c] += f32::from(p[c]) / 255.0 * a + 1.0 - a);
                    sum[3] += a;
                    n += 1.0;
                }
            }
            out.push(sum.map(|v| v / n));
        }
    }
    (nw, nh, out)
}

/// Evens out grain and small detail but keeps edges: every pixel takes the average of the calmest
/// of the four squares that touch it (the Kuwahara filter).
fn calm(px: &[[f32; 4]], w: usize, h: usize, r: usize) -> Vec<[f32; 4]> {
    // Sums over everything above and to the left: the four channels, and brightness squared.
    let mut sums = vec![[0.0f64; 5]; (w + 1) * (h + 1)];
    for y in 0..h {
        for x in 0..w {
            let p = px[y * w + x];
            let own = [p[0], p[1], p[2], p[3], luma(color(p)).powi(2)].map(f64::from);
            let i = (y + 1) * (w + 1) + x + 1;
            sums[i] = std::array::from_fn(|c| own[c] + sums[i - 1][c] + sums[i - w - 1][c] - sums[i - w - 2][c]);
        }
    }
    let square = |x0: usize, y0: usize, x1: usize, y1: usize| {
        let n = ((x1 - x0) * (y1 - y0)) as f64;
        let at = |x: usize, y: usize| &sums[y * (w + 1) + x];
        let mean: [f64; 5] = std::array::from_fn(|c| (at(x1, y1)[c] - at(x0, y1)[c] - at(x1, y0)[c] + at(x0, y0)[c]) / n);
        let mean4 = [mean[0], mean[1], mean[2], mean[3]].map(|v| v as f32);
        (mean[4] - f64::from(luma(color(mean4))).powi(2), mean4)
    };
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let (left, right) = ((x.saturating_sub(r), x + 1), (x, (x + r + 1).min(w)));
            let (above, below) = ((y.saturating_sub(r), y + 1), (y, (y + r + 1).min(h)));
            let all = [(left, above), (right, above), (left, below), (right, below)].map(|(a, b)| square(a.0, b.0, a.1, b.1));
            all.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(px[i], |s| s.1)
        })
        .collect()
}

/// Gaussian blur, edges extended.
fn blur(src: &[f32], w: usize, h: usize, sigma: f64) -> Vec<f32> {
    let r = (sigma * 2.5).ceil() as i64;
    let kernel: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp() as f32).collect();
    let total: f32 = kernel.iter().sum();
    let pass = |src: &[f32], step: usize, along: usize, i: usize, pos: usize| -> f32 {
        let start = i - pos * step;
        kernel.iter().zip(-r..=r).map(|(k, d)| k * src[start + (pos as i64 + d).clamp(0, along as i64 - 1) as usize * step]).sum::<f32>() / total
    };
    let rows: Vec<f32> = (0..w * h).map(|i| pass(src, 1, w, i, i % w)).collect();
    (0..w * h).map(|i| pass(&rows, w, h, i, i / w)).collect()
}

/// Closed outlines of the area above 0.5, inside on the same side throughout; holes run the other
/// way round. The picture is surrounded by nothing, so shapes that touch its edge are closed too.
fn outlines(field: &[f32], w: usize, h: usize) -> Vec<Vec<Point>> {
    // Grid with one empty sample around the picture.
    let (gw, gh) = (w + 2, h + 2);
    let at = |x: usize, y: usize| if x == 0 || y == 0 || x > w || y > h { 0.0 } else { field[(y - 1) * w + x - 1] };
    let inside = |v: f32| v > 0.5;
    // Crossings live on grid edges: 2i is the edge to the right of sample i, 2i + 1 the one below.
    let across = |x: usize, y: usize| 2 * (y * gw + x);
    let down = |x: usize, y: usize| 2 * (y * gw + x) + 1;
    let mut next = vec![u32::MAX; 2 * gw * gh];
    for y in 0..gh - 1 {
        for x in 0..gw - 1 {
            let v = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
            let code = v.iter().enumerate().fold(0, |c, (i, &v)| c | usize::from(inside(v)) << i);
            let (top, right, bottom, left) = (across(x, y), down(x + 1, y), across(x, y + 1), down(x, y));
            let mut go = |a: usize, b: usize| next[a] = b as u32;
            let joined = inside(v.iter().sum::<f32>() / 4.0);
            match code {
                1 => go(top, left),
                2 => go(right, top),
                3 => go(right, left),
                4 => go(bottom, right),
                5 if joined => { go(top, right); go(bottom, left) }
                5 => { go(top, left); go(bottom, right) }
                6 => go(bottom, top),
                7 => go(bottom, left),
                8 => go(left, bottom),
                9 => go(top, bottom),
                10 if joined => { go(left, top); go(right, bottom) }
                10 => { go(right, top); go(left, bottom) }
                11 => go(right, bottom),
                12 => go(left, right),
                13 => go(top, right),
                14 => go(left, top),
                _ => {}
            }
        }
    }
    let place = |edge: usize| {
        let (x, y) = (edge / 2 % gw, edge / 2 / gw);
        let (dx, dy) = if edge % 2 == 0 { (1, 0) } else { (0, 1) };
        let (a, b) = (at(x, y), at(x + dx, y + dy));
        let t = if a == b { 0.5 } else { f64::from((0.5 - a) / (b - a)).clamp(0.0, 1.0) };
        Point::new(x as f64 + dx as f64 * t, y as f64 + dy as f64 * t)
    };
    let mut out = vec![];
    for start in 0..next.len() {
        let mut line = vec![];
        let mut e = start;
        while next[e] != u32::MAX {
            line.push(place(e));
            e = std::mem::replace(&mut next[e], u32::MAX) as usize;
        }
        if line.len() > 2 {
            out.push(line);
        }
    }
    out
}

/// Size of a PNG, JPEG, GIF, BMP or WebP picture, read from its header.
pub fn picture_size(data: &[u8]) -> Option<(&'static str, u32, u32)> {
    let be16 = |i: usize| Some(u32::from(u16::from_be_bytes([*data.get(i)?, *data.get(i + 1)?])));
    let le16 = |i: usize| Some(u32::from(u16::from_le_bytes([*data.get(i)?, *data.get(i + 1)?])));
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(("image/png", be16(16)? << 16 | be16(18)?, be16(20)? << 16 | be16(22)?));
    }
    if data.starts_with(b"GIF8") {
        return Some(("image/gif", le16(6)?, le16(8)?));
    }
    if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
        let le24 = |i: usize| Some(le16(i)? | u32::from(*data.get(i + 2)?) << 16);
        return match data.get(12..16)? {
            b"VP8X" => Some(("image/webp", le24(24)? + 1, le24(27)? + 1)),
            b"VP8L" => {
                let bits = le16(21)? | le16(23)? << 16;
                Some(("image/webp", (bits & 0x3fff) + 1, (bits >> 14 & 0x3fff) + 1))
            }
            _ => Some(("image/webp", le16(26)? & 0x3fff, le16(28)? & 0x3fff)),
        };
    }
    if data.starts_with(b"\xff\xd8") {
        let mut i = 2;
        while *data.get(i)? == 0xff {
            match *data.get(i + 1)? {
                0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return Some(("image/jpeg", be16(i + 7)?, be16(i + 5)?)),
                0xff => i += 1,
                _ => i += 2 + be16(i + 2)? as usize,
            }
        }
    }
    None
}

/// How a camera was held, from the Exif data of a JPEG: 1 is upright, 2 to 8 are the other ways round.
fn orientation(data: &[u8]) -> u32 {
    let find = || {
        let mut i = 2;
        let tiff = loop {
            let (mark, kind) = (*data.get(i)?, *data.get(i + 1)?);
            if mark != 0xff || kind == 0xda {
                return None;
            }
            if kind == 0xff {
                i += 1;
                continue;
            }
            let len = usize::from(u16::from_be_bytes([*data.get(i + 2)?, *data.get(i + 3)?]));
            let body = data.get(i + 4..i + 2 + len.max(2))?;
            match body.strip_prefix(b"Exif\0\0") {
                Some(t) if kind == 0xe1 => break t,
                _ => i += 2 + len.max(2),
            }
        };
        let little = tiff.starts_with(b"II");
        let number = |at: usize, len: usize| {
            let b = tiff.get(at..at.checked_add(len)?)?;
            let add = |n: usize, v: &u8| n << 8 | usize::from(*v);
            Some(if little { b.iter().rev().fold(0, add) } else { b.iter().fold(0, add) })
        };
        let list = number(4, 4)?;
        let mut entries = (0..number(list, 2)?).map(|n| list + 2 + 12 * n);
        let at = entries.find(|at| number(*at, 2) == Some(0x0112))?;
        number(at + 8, 2)
    };
    find().filter(|v| data.starts_with(b"\xff\xd8") && (1..=8).contains(v)).unwrap_or(1) as u32
}

/// Wraps a picture file in an SVG, which is what the rasteriser reads. Photographs are turned upright.
pub fn picture_svg(data: &[u8]) -> Result<String, String> {
    use base64::Engine;
    let (mime, w, h) = picture_size(data).ok_or("This is not a PNG, JPEG, GIF or WebP picture.")?;
    if w == 0 || h == 0 || w as usize * h as usize > MAX_PIXELS {
        return Err(format!("This picture has {w} × {h} pixels; the limit is 100 megapixels."));
    }
    let turned = orientation(data);
    let (wide, high) = if turned > 4 { (h, w) } else { (w, h) };
    let turn = match turned {
        2 => format!("-1 0 0 1 {w} 0"),
        3 => format!("-1 0 0 -1 {w} {h}"),
        4 => format!("1 0 0 -1 0 {h}"),
        5 => "0 1 1 0 0 0".into(),
        6 => format!("0 1 -1 0 {h} 0"),
        7 => format!("0 -1 -1 0 {h} {w}"),
        8 => format!("0 -1 1 0 0 {w}"),
        _ => String::new(),
    };
    let turn = if turn.is_empty() { turn } else { format!(" transform=\"matrix({turn})\"") };
    let body = base64::engine::general_purpose::STANDARD.encode(data);
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{wide}\" height=\"{high}\"><image{turn} width=\"{w}\" height=\"{h}\" xlink:href=\"data:{mime};base64,{body}\"/></svg>"
    ))
}

/// Number of nodes in a piece of art, to show how complex a tracing came out.
pub fn node_count(art: &CustomArt) -> usize {
    crate::import::reread(&art.body)
        .map_or(0, |a| a.pieces.iter().flat_map(|p| from_path(&p.path)).map(|c| c.nodes.len()).sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::reread;

    fn picture(w: usize, h: usize, f: impl Fn(f64, f64) -> [u8; 4]) -> Vec<u8> {
        // Four samples per pixel give the soft edges of real pictures.
        let mut out = vec![];
        for y in 0..h {
            for x in 0..w {
                let s: Vec<[u8; 4]> = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)].iter().map(|(a, b)| f(x as f64 + a, y as f64 + b)).collect();
                out.extend((0..4).map(|c| (s.iter().map(|p| u32::from(p[c])).sum::<u32>() / 4) as u8));
            }
        }
        out
    }

    const WHITE: [u8; 4] = [255; 4];
    const BLACK: [u8; 4] = [0, 0, 0, 255];
    const RED: [u8; 4] = [190, 20, 20, 255];
    const GOLD: [u8; 4] = [220, 170, 40, 255];

    fn disc(x: f64, y: f64, r: f64) -> bool {
        (x - 100.0).hypot(y - 100.0) < r
    }

    #[test]
    fn a_ring_is_two_smooth_circles() {
        let px = picture(200, 200, |x, y| if disc(x, y, 80.0) && !disc(x, y, 40.0) { BLACK } else { WHITE });
        let scan = Scan::new(200, 200, &px).unwrap();
        let o = scan.suggest();
        assert_eq!((o.colors, o.subject), (1, Subject::Dark));
        let art = scan.trace("ring", &o).unwrap();
        let read = reread(&art.body).unwrap();
        let area = read.pieces[0].path.area().abs() * (0.16f64).powi(2);
        let want = std::f64::consts::PI * (6400.0 - 1600.0);
        assert!((area / want - 1.0).abs() < 0.02, "{area} {want}");
        assert!(node_count(&art) <= 24, "{}", node_count(&art));
        assert_eq!(art.tints.len(), 1);
    }

    #[test]
    fn corners_stay_sharp() {
        let px = picture(200, 200, |x, y| if (40.0..160.0).contains(&x) && (60.0..140.0).contains(&y) { BLACK } else { WHITE });
        let art = Scan::new(200, 200, &px).unwrap().trace("box", &Options::default()).unwrap();
        assert_eq!(node_count(&art), 4, "{}", art.body);
        assert!((art.bbox.2 / art.bbox.3 - 1.5).abs() < 0.02);
    }

    #[test]
    fn colours_stack_without_gaps_or_fringes() {
        let px = picture(200, 200, |x, y| if disc(x, y, 30.0) { GOLD } else if disc(x, y, 80.0) { RED } else { WHITE });
        let scan = Scan::new(200, 200, &px).unwrap();
        let o = scan.suggest();
        assert_eq!(o.colors, 2);
        let art = scan.trace("target", &Options { colors: 4, ..o }).unwrap();
        let read = reread(&art.body).unwrap();
        assert_eq!(read.pieces.len(), 2, "{:?}", art.tints);
        // The red disc has no hole under the gold one.
        assert_eq!(from_path(&read.pieces[0].path).len(), 1);
        assert!(crate::import::difference(art.tints[0].0, Rgb(190, 20, 20)) < 12, "{:?}", art.tints);
        assert_eq!((art.tints[0].1, art.tints[1].1), (Tint::First, Tint::Second));
    }

    #[test]
    fn transparent_and_dark_pictures_are_understood() {
        let px = picture(200, 200, |x, y| if disc(x, y, 60.0) { WHITE } else { [0, 0, 0, 0] });
        let scan = Scan::new(200, 200, &px).unwrap();
        let o = scan.suggest();
        assert_eq!(o.subject, Subject::Whole);
        assert!(scan.trace("x", &o).is_ok());
        let px = picture(200, 200, |x, y| if disc(x, y, 60.0) { WHITE } else { BLACK });
        assert_eq!(Scan::new(200, 200, &px).unwrap().suggest().subject, Subject::Light);
    }

    #[test]
    fn specks_can_be_ignored_and_empty_results_explain_themselves() {
        let px = picture(200, 200, |x, y| if disc(x, y, 50.0) || (x < 6.0 && y < 6.0) { BLACK } else { WHITE });
        let scan = Scan::new(200, 200, &px).unwrap();
        let loops = |specks| from_path(&reread(&scan.trace("x", &Options { specks, ..Default::default() }).unwrap().body).unwrap().pieces[0].path).len();
        assert_eq!((loops(0.0), loops(0.9)), (2, 1));
        let blank = Scan::new(50, 50, &[255; 10_000]).unwrap();
        assert!(blank.trace("x", &blank.suggest()).unwrap_err().contains("fewer specks"));
        assert!(Scan::new(10, 10, &[0; 3]).is_err());
        assert!(Scan::new(usize::MAX, 10, &[]).is_err());
    }

    #[test]
    fn photographs_become_posters() {
        // A bright ball in front of a sky, all in soft shades with some grain.
        let px = picture(240, 240, |x, y| {
            let grain = ((x * 12.9898 + y * 78.233).sin() * 43758.5).fract() * 14.0;
            let light = (y + grain) as u8 / 2;
            if disc(x, y, 60.0) { [250 - light, 200 - light, 30, 255] } else { [20, 40 + light, 90 + light, 255] }
        });
        let scan = Scan::new(240, 240, &px).unwrap();
        let o = scan.suggest();
        assert!(o.colors > 4 && !o.drop_background);
        let art = scan.trace("ball", &o).unwrap();
        assert!(art.tints.len() > 3 && node_count(&art) < 300, "{} {}", art.tints.len(), node_count(&art));
    }

    #[test]
    fn noise_stays_within_bounds() {
        let mut rng = crate::Rng::new(5);
        let px: Vec<u8> = (0..300 * 300 * 4).map(|_| rng.below(256) as u8).collect();
        for colors in [1, MAX_COLORS] {
            let o = Options { colors, smooth: 0.0, specks: 0.0, threshold: f64::NAN, ..Default::default() };
            if let Ok(a) = Scan::new(300, 300, &px).unwrap().trace("noise", &o) {
                assert!(a.body.len() < 2 << 20);
            }
        }
    }

    #[test]
    fn reads_picture_headers() {
        assert_eq!(picture_size(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x05\0\0\x01\x02").unwrap(), ("image/png", 5, 258));
        assert_eq!(picture_size(b"\xff\xd8\xff\xe0\0\x04ab\xff\xc0\0\x11\x08\0\x07\0\x09").unwrap(), ("image/jpeg", 9, 7));
        assert!(picture_size(b"\xff\xd8\xff\xe0\0\0").is_none() || picture_size(b"").is_none());
        for n in 0..30 {
            picture_size(&b"RIFF1234WEBPVP8X567890123456789"[..n]);
        }
        assert!(picture_svg(b"nothing").unwrap_err().contains("PNG"));
    }
}
