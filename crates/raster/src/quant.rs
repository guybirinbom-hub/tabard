//! Picking and applying small palettes. Distances are measured in Oklab, where they match the eye.

use std::collections::HashMap;

pub type Lab = [f32; 3];

pub fn oklab(c: [u8; 3]) -> Lab {
    let [r, g, b] = c.map(crate::gfx::to_linear);
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

pub fn dist2(a: Lab, b: Lab) -> f32 { (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum() }

/// Weighted colour count of some pictures, at 6 bits per channel.
#[derive(Default)]
pub struct Histogram(HashMap<[u8; 3], (f32, [f32; 3])>);

impl Histogram {
    pub fn add(&mut self, c: [u8; 3], weight: f32) {
        let e = self.0.entry(c.map(|v| v >> 2)).or_default();
        e.0 += weight;
        (0..3).for_each(|i| e.1[i] += c[i] as f32 * weight);
    }

    /// Up to `n` colours with their share of the area, largest share first.
    pub fn palette(&self, n: usize) -> Vec<([u8; 3], f32)> {
        let mut points: Vec<(Lab, [f32; 3], f32)> = self
            .0
            .values()
            .map(|(w, s)| {
                let mean = s.map(|v| v / w);
                (oklab(mean.map(|v| v.round() as u8)), mean, *w)
            })
            .collect();
        // HashMap order is random; the result must not be.
        points.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)));
        if points.is_empty() || n == 0 {
            return vec![];
        }
        // Seeds: the commonest colour, then whatever is furthest from all seeds, weighted by area.
        // Coarse cells keep a grainy area from counting as many tiny ones.
        let mut coarse: HashMap<[u8; 3], (Lab, f32)> = HashMap::new();
        for (lab, rgb, w) in &points {
            let c = coarse.entry(rgb.map(|v| v as u8 >> 5)).or_default();
            (0..3).for_each(|i| c.0[i] += lab[i] * w);
            c.1 += w;
        }
        let mut cells: Vec<_> = coarse.into_iter().map(|(k, (sum, w))| (k, sum.map(|v| v / w), w)).collect();
        cells.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        let mut seeds = vec![cells[0].1];
        let mut far: Vec<f32> = points.iter().map(|p| dist2(p.0, seeds[0])).collect();
        let mut cell_far: Vec<f32> = cells.iter().map(|c| dist2(c.1, seeds[0])).collect();
        while seeds.len() < n.min(points.len()) {
            // Whole cells first; single colours once every cell has its seed.
            let next = if seeds.len() < cells.len() {
                farthest(cells.iter().zip(&cell_far).map(|(c, d)| d * c.2.powf(0.55))).map(|i| cells[i].1)
            } else {
                farthest(points.iter().zip(&far).map(|(p, d)| d * p.2.powf(0.6))).map(|i| points[i].0)
            };
            let Some(next) = next else { break };
            seeds.push(next);
            far.iter_mut().zip(&points).for_each(|(d, p)| *d = d.min(dist2(p.0, next)));
            cell_far.iter_mut().zip(&cells).for_each(|(d, c)| *d = d.min(dist2(c.1, next)));
        }
        let mut sums = vec![];
        for _ in 0..8 {
            sums = vec![([0.0f32; 3], [0.0f32; 3], 0.0f32); seeds.len()];
            for (lab, rgb, w) in &points {
                let s = &mut sums[nearest(&seeds, *lab)];
                (0..3).for_each(|i| {
                    s.0[i] += lab[i] * w;
                    s.1[i] += rgb[i] * w;
                });
                s.2 += w;
            }
            for (seed, s) in seeds.iter_mut().zip(&sums) {
                if s.2 > 0.0 {
                    *seed = s.0.map(|v| v / s.2);
                }
            }
        }
        let total: f32 = points.iter().map(|p| p.2).sum();
        let mut out: Vec<_> = sums.iter().filter(|s| s.2 > 0.0).map(|s| (s.1.map(|v| (v / s.2).round() as u8), s.2 / total)).collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }
}

/// Index of the largest positive value.
fn farthest(values: impl Iterator<Item = f32>) -> Option<usize> {
    let best = values.enumerate().fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    (best.1 > 0.0).then_some(best.0)
}

pub fn nearest(palette: &[Lab], c: Lab) -> usize {
    let mut best = (0, f32::MAX);
    for (i, p) in palette.iter().enumerate() {
        let d = dist2(*p, c);
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// Nearest-colour lookup that remembers answers.
pub struct Matcher {
    lab: Vec<Lab>,
    cache: HashMap<[u8; 3], u8>,
}

impl Matcher {
    /// At most 256 colours.
    pub fn new(palette: &[[u8; 3]]) -> Matcher {
        Matcher { lab: palette.iter().take(256).map(|c| oklab(*c)).collect(), cache: HashMap::new() }
    }

    pub fn find(&mut self, c: [u8; 3]) -> u8 {
        let lab = &self.lab;
        *self.cache.entry(c).or_insert_with(|| nearest(lab, oklab(c)) as u8)
    }
}

/// 8 × 8 ordered dither pattern, -0.5..0.5. Unlike error diffusion it stands still between frames.
pub fn bayer(x: usize, y: usize) -> f32 {
    let mut v = 0;
    for bit in 0..3 {
        let (a, b) = ((x >> bit) & 1, (y >> bit) & 1);
        v |= (((a ^ b) << 1) | b) << (2 * (2 - bit));
    }
    (v as f32 + 0.5) / 64.0 - 0.5
}
