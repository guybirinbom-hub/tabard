//! Light on soft surfaces.
//!
//! Filters keep heights in steps of 1/255. A gentle slope then becomes a flight of stairs, and light
//! shows every one of them as soon as they are a few pixels wide. Here heights stay fine from the
//! blur that makes the surface soft to the light that falls on it.

use filtra::types::{ColorInterpolation, Filter, Input, LightSource, Node, Primitive};
use filtra::{IntRect, Transform};

/// Softer surfaces than this, in pixels, have steps wide enough to be seen.
const SOFT: f32 = 2.5;
/// Surfaces deeper than this, in pixels, have steps high enough to be seen.
const DEEP: f32 = 7.0;
/// The highest height.
const FULL: f32 = 65535.0;

/// Where the surface comes from that a step of a filter puts light on.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Origin {
    /// The step whose opacity is made softer; the art itself if there is none.
    pub from: Option<usize>,
    /// How much softer, in pixels.
    soft: (f32, f32),
    /// A surface that goes on beyond the picture as it is at its edge, instead of ending there.
    endless: bool,
}

impl Origin {
    /// `None` for surfaces that the filter itself lights well enough.
    pub fn of<I>(f: &Filter<I>, step: usize, t: Transform) -> Option<Origin> {
        let node = &f.nodes()[step];
        let (light, deep) = match &node.primitive {
            Primitive::DiffuseLighting(l) => (l.light_source, l.surface_scale),
            Primitive::SpecularLighting(l) => (l.light_source, l.surface_scale),
            _ => return None,
        };
        let (LightSource::Distant(_), &[Input::Result(at)]) = (light, &node.inputs[..]) else { return None };
        let below = &f.nodes()[at];
        let plain = |n: &Node<I>| n.color_interpolation == ColorInterpolation::Srgb && n.subregion == Default::default();
        if !plain(node) || !plain(below) || deep.abs() * t.sx.max(t.sy) < DEEP {
            return None;
        }
        let before = if let &[Input::Result(i)] = &below.inputs[..] { Some(i) } else { None };
        let (from, x, y, endless) = match (&below.primitive, before.map(|i| &f.nodes()[i].primitive)) {
            (Primitive::GaussianBlur(b), _) => (before, b.std_dev_x, b.std_dev_y, false),
            // Much finer than the finest waves of a noise.
            (Primitive::ColorMatrix(_), Some(Primitive::Turbulence(n))) => {
                let fine = 0.025 * 0.5f32.powi(n.num_octaves - 1);
                (Some(at), fine / n.base_frequency_x, fine / n.base_frequency_y, true)
            }
            _ => return None,
        };
        let soft = (x * t.sx, y * t.sy);
        (soft.0.min(soft.1) >= if endless { SOFT / 2.0 } else { SOFT } && soft.0.max(soft.1) < 1500.0).then_some(Origin { from, soft, endless })
    }

    /// How much farther a pixel depends on others than the steps of the filter say.
    pub fn reach(&self) -> f32 {
        if self.endless { 3.0 * self.soft.0.max(self.soft.1) + 4.0 } else { 0.0 }
    }
}

/// Heights of all pixels of a picture.
pub(super) struct Surface {
    wide: usize,
    data: Vec<u16>,
}

impl Surface {
    /// The surface that the opacity of premultiplied pixels becomes.
    pub fn new(pixels: &[u8], wide: usize, origin: Origin) -> Surface {
        let mut data: Vec<u16> = pixels.chunks_exact(4).map(|p| p[3] as u16 * 257).collect();
        if origin.endless {
            extend(&mut data, wide);
        }
        across(&mut data, wide, origin.soft.0, origin.endless);
        down(&mut data, wide, origin.soft.1, origin.endless);
        Surface { wide, data }
    }

    /// Fills `out`, the pixels of `part`, with what a diffuse or a specular light makes of it.
    pub fn light<I>(&self, with: &Primitive<I>, t: Transform, part: IntRect, out: &mut [u8]) {
        let (deep, color, source, shine) = match with {
            Primitive::DiffuseLighting(l) => (l.surface_scale, l.lighting_color, l.light_source, None),
            Primitive::SpecularLighting(l) => (l.surface_scale, l.lighting_color, l.light_source, Some((l.specular_constant, l.specular_exponent))),
            _ => return,
        };
        let LightSource::Distant(from) = source else { return };
        let (around, up) = (from.azimuth.to_radians(), from.elevation.to_radians());
        let mut to = [around.cos() * up.cos(), around.sin() * up.cos(), up.sin()];
        let mut most = if let Primitive::DiffuseLighting(l) = with { l.diffuse_constant } else { 1.0 };
        let mut glow = vec![];
        if let Some((strong, sharp)) = shine {
            // Between the light and the eye, which is right above.
            to[2] += 1.0;
            let long = to.iter().map(|v| v * v).sum::<f32>().sqrt();
            to = to.map(|v| v / long);
            most = 1.0;
            glow = (0..=GLOW + 1).map(|i| (i as f32 / GLOW as f32).min(1.0).powf(sharp) * strong).collect();
        }
        let color = [color.r, color.g, color.b];
        let bright = color.iter().copied().fold(0.0, f32::max);
        let (kx, ky) = (-deep * t.sx / 4.0 / FULL, -deep * t.sy / 4.0 / FULL);
        let (wide, tall) = (self.wide, self.data.len() / self.wide.max(1));
        let width = part.width() as usize;
        if width == 0 || wide == 0 {
            return;
        }
        // Rows with one more pixel on each side.
        let mut rows = [vec![0.0f32; width + 2], vec![0.0; width + 2], vec![0.0; width + 2]];
        let read = |y: i32, row: &mut [f32]| {
            let line = &self.data[(y.clamp(0, tall as i32 - 1) as usize * wide)..][..wide];
            let from = part.x0 as usize;
            row[1..=width].iter_mut().zip(&line[from..]).for_each(|(r, v)| *r = *v as f32);
            row[0] = line[from.saturating_sub(1)] as f32;
            row[width + 1] = line[(from + width).min(wide - 1)] as f32;
        };
        read(part.y0 - 1, &mut rows[1]);
        read(part.y0, &mut rows[2]);
        let mut lit = vec![0.0f32; width];
        for (y, out) in (part.y0..part.y1).zip(out.chunks_exact_mut(width * 4)) {
            rows.rotate_left(1);
            read(y + 1, &mut rows[2]);
            let [above, here, below] = &rows;
            let (above, here, below) = (&above[..width + 2], &here[..width + 2], &below[..width + 2]);
            for (x, lit) in lit.iter_mut().enumerate() {
                let nx = kx * (above[x + 2] - above[x] + 2.0 * (here[x + 2] - here[x]) + below[x + 2] - below[x]);
                let ny = ky * (below[x] - above[x] + 2.0 * (below[x + 1] - above[x + 1]) + below[x + 2] - above[x + 2]);
                *lit = (nx * to[0] + ny * to[1] + to[2]) / (nx * nx + ny * ny + 1.0).sqrt() * most;
            }
            if shine.is_none() {
                for (p, lit) in out.chunks_exact_mut(4).zip(&lit) {
                    (0..3).for_each(|c| p[c] = ((lit * color[c]).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                    p[3] = 255;
                }
                continue;
            }
            for (p, lit) in out.chunks_exact_mut(4).zip(&lit) {
                let at = lit.clamp(0.0, 1.0) * GLOW as f32;
                let (i, more) = (at as usize, at.fract());
                let lit = glow[i] + (glow[i + 1] - glow[i]) * more;
                (0..3).for_each(|c| p[c] = ((lit * color[c]).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                p[3] = ((lit * bright).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }
}

/// Steps of the table of highlights, between which it is straight.
const GLOW: usize = 4096;

/// A mean of neighbours. Three of them after another are nearly a normal distribution.
struct Mean {
    /// So many pixels on each side count in full, and one more for `edge` / 16.
    reach: usize,
    edge: u32,
    /// What turns 16 times the sum into the mean, in parts of 2^32.
    share: u64,
}

impl Mean {
    fn new(soft: f32) -> Mean {
        let v = soft as f64 * soft as f64 / 3.0;
        let reach = (((12.0 * v + 1.0).sqrt() - 1.0) / 2.0).floor();
        let n = 2.0 * reach + 1.0;
        let edge = (n * (v - (n * n - 1.0) / 12.0) / (2.0 * (reach + 1.0).powi(2) - 2.0 * v) * 16.0).round() as u32;
        Mean { reach: reach as usize, edge, share: (1u64 << 32) / (16 * n as u64 + 2 * edge as u64) }
    }

    #[inline(always)]
    fn of(&self, sum: u32, ends: u32) -> u16 {
        (((sum * 16 + ends * self.edge) as u64 * self.share + (1 << 31)) >> 32) as u16
    }
}

/// Fills the empty rows and columns around a surface with what is next to them.
fn extend(data: &mut [u16], wide: usize) {
    let full = |v: &u16| *v != 0;
    let rows = || data.chunks_exact(wide.max(1));
    let (Some(top), Some(bottom)) = (rows().position(|r| r.iter().any(full)), rows().rposition(|r| r.iter().any(full))) else { return };
    let middle = &data[(top + bottom) / 2 * wide..][..wide];
    if let (Some(left), Some(right)) = (middle.iter().position(full), middle.iter().rposition(full)) {
        for row in data.chunks_exact_mut(wide) {
            let (a, b) = (row[left], row[right]);
            row[..left].fill(a);
            row[right..].fill(b);
        }
    }
    let tall = data.len() / wide;
    (0..top).for_each(|y| data.copy_within(top * wide..(top + 1) * wide, y * wide));
    (bottom + 1..tall).for_each(|y| data.copy_within(bottom * wide..(bottom + 1) * wide, y * wide));
}

fn across(data: &mut [u16], wide: usize, soft: f32, endless: bool) {
    let mean = Mean::new(soft);
    let room = mean.reach + 1;
    let mut from = vec![0u16; wide + 2 * room];
    for row in data.chunks_exact_mut(wide.max(1)) {
        if row.iter().all(|v| *v == 0) {
            continue;
        }
        for _ in 0..3 {
            from[room..][..wide].copy_from_slice(row);
            if endless {
                from[..room].fill(row[0]);
                from[room + wide..].fill(row[wide - 1]);
            }
            let mut sum: u32 = from[1..2 * room - 1].iter().map(|v| *v as u32).sum();
            let ends = from.iter().zip(&from[2 * room..]);
            let next = from[1..].iter().zip(&from[2 * room - 1..]);
            for (to, ((a, b), (leaves, comes))) in row.iter_mut().zip(ends.zip(next)) {
                sum += *comes as u32;
                *to = mean.of(sum, *a as u32 + *b as u32);
                sum -= *leaves as u32;
            }
        }
    }
}

fn down(data: &mut [u16], wide: usize, soft: f32, endless: bool) {
    const N: usize = 16;
    let mean = Mean::new(soft);
    let room = mean.reach + 1;
    let tall = data.len() / wide.max(1);
    let mut from = vec![[0u16; N]; tall + 2 * room];
    for x in (0..wide).step_by(N) {
        let n = N.min(wide - x);
        let mut all = 0;
        for y in 0..tall {
            from[y + room][..n].copy_from_slice(&data[y * wide + x..][..n]);
            all |= from[y + room].iter().fold(0, |a, v| a | v);
        }
        if all == 0 {
            continue;
        }
        let mut to = vec![[0u16; N]; tall];
        for _ in 0..3 {
            if endless {
                let ends = [from[room], from[room + tall - 1]];
                from[..room].fill(ends[0]);
                from[room + tall..].fill(ends[1]);
            }
            let mut sum = [0u32; N];
            from[1..2 * room - 1].iter().for_each(|v| (0..N).for_each(|i| sum[i] += v[i] as u32));
            for (y, to) in to.iter_mut().enumerate() {
                let (a, b, leaves, comes) = (&from[y], &from[y + 2 * room], &from[y + 1], &from[y + 2 * room - 1]);
                for i in 0..N {
                    sum[i] += comes[i] as u32;
                    to[i] = mean.of(sum[i], a[i] as u32 + b[i] as u32);
                    sum[i] -= leaves[i] as u32;
                }
            }
            from[room..][..tall].copy_from_slice(&to);
        }
        for (y, to) in to.iter().enumerate() {
            data[y * wide + x..][..n].copy_from_slice(&to[..n]);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::rasterize;

    /// A soft hill under a light, twice as large as life: shades follow each other without steps.
    #[test]
    fn soft_slopes_have_no_stairs() {
        let svg = |kind: &str, more: &str| format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100' width='100' height='100'><filter id='f' filterUnits='userSpaceOnUse' x='0' y='0' width='100' height='100' color-interpolation-filters='sRGB'>\
             <feGaussianBlur in='SourceAlpha' stdDeviation='14' result='h'/><{kind} in='h' surfaceScale='12' {more} lighting-color='#fff'><feDistantLight azimuth='235' elevation='50'/></{kind}></filter>\
             <g filter='url(#f)'><path d='M30 30H70V70H30Z'/></g></svg>");
        for svg in [svg("feDiffuseLighting", "diffuseConstant='1'"), svg("feSpecularLighting", "specularConstant='1' specularExponent='20'")] {
            let img = rasterize(&svg, 1000).unwrap();
            let shade = |x: usize, y: usize| { let p = &img.rgba[(y * 1000 + x) * 4..]; p[0] as i32 * p[3] as i32 / 255 };
            let mut seen = (255, 0);
            for y in (20..980).step_by(7) {
                for x in 20..980 {
                    let [a, b, c] = [x - 1, x, x + 1].map(|x| shade(x, y));
                    seen = (seen.0.min(b), seen.1.max(b));
                    // Steps of the heights would be up to a dozen shades.
                    assert!((a - 2 * b + c).abs() <= 4, "at {x}, {y}: {a}, {b}, {c}");
                }
            }
            assert!(seen.1 - seen.0 > 30, "{seen:?}");
        }
    }

    /// The same for the waves of a noise, which filters know only in steps.
    #[test]
    fn soft_waves_have_no_rings() {
        let svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100' width='100' height='100'><filter id='f' filterUnits='userSpaceOnUse' x='0' y='0' width='100' height='100' color-interpolation-filters='sRGB'>\
             <feTurbulence type='fractalNoise' baseFrequency='0.02' numOctaves='1' seed='2' result='n'/><feColorMatrix in='n' values='0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0' result='h'/>\
             <feDiffuseLighting in='h' surfaceScale='4' lighting-color='#fff'><feDistantLight azimuth='235' elevation='55'/></feDiffuseLighting></filter><g filter='url(#f)'><path d='M0 0H100V100H0Z'/></g></svg>";
        let img = rasterize(svg, 1000).unwrap();
        let shade = |x: usize, y: usize| img.rgba[(y * 1000 + x) * 4] as i32;
        let rough = (20..980).step_by(7).flat_map(|y| (20..980).map(move |x| (x, y))).map(|(x, y)| (shade(x - 1, y) - 2 * shade(x, y) + shade(x + 1, y)).abs()).max();
        assert!(rough <= Some(4), "{rough:?}");
    }

    /// The fine way looks like the usual one: the shades of a slope steep enough for both.
    #[test]
    fn light_is_as_strong_as_ever() {
        use resvg::{tiny_skia, usvg};
        let svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100' width='100' height='100'><filter id='f' filterUnits='userSpaceOnUse' x='0' y='0' width='100' height='100' color-interpolation-filters='sRGB'>\
             <feGaussianBlur in='SourceAlpha' stdDeviation='3' result='h'/><feDiffuseLighting in='h' surfaceScale='6' diffuseConstant='1' lighting-color='#fff'><feDistantLight azimuth='235' elevation='50'/></feDiffuseLighting></filter>\
             <g filter='url(#f)'><path d='M30 20H70V70H50V80H30Z'/></g></svg>";
        let ours = rasterize(svg, 200).unwrap();
        let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).unwrap();
        let mut pix = tiny_skia::Pixmap::new(200, 200).unwrap();
        resvg::render(&tree, tiny_skia::Transform::from_scale(2.0, 2.0), &mut pix.as_mut());
        let apart: Vec<i32> = ours.rgba.iter().zip(pix.data()).map(|(a, b)| *a as i32 - *b as i32).collect();
        // In places the usual way is that far from smooth.
        let (off, sum) = (apart.iter().map(|v| v.abs()).sum::<i32>(), apart.iter().sum::<i32>());
        let n = apart.len() as i32;
        assert!(apart.iter().all(|v| v.abs() < 20) && off < n && sum.abs() < n / 4, "{off} apart, {sum} in all, of {n}");
    }
}
