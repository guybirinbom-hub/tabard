//! Gradients on large shapes: the same colours as tiny-skia's, several times faster.

use resvg::{tiny_skia, usvg};
use tiny_skia::Transform;

/// How finely the way from the first colour to the last is divided.
const STEPS: usize = 4096;
const LANES: usize = 16;

/// A gradient with all its colours worked out.
pub(super) struct Ramp {
    /// From pixels to the unit circle, or to a line from 0 to 1.
    back: Transform,
    round: bool,
    colors: Vec<[u8; 4]>,
}

impl Ramp {
    /// `None` for the rarer kinds, which are left to tiny-skia.
    pub fn new(p: &usvg::Paint, opacity: usvg::Opacity, t: Transform) -> Option<Ramp> {
        let (g, unit, round) = match p {
            usvg::Paint::LinearGradient(g) => {
                let (dx, dy) = (g.x2() - g.x1(), g.y2() - g.y1());
                let long = dx * dx + dy * dy;
                if long < 1e-6 {
                    return None;
                }
                let (dx, dy) = (dx / long, dy / long);
                (&***g, Transform::from_row(dx, 0.0, dy, 0.0, -g.x1() * dx - g.y1() * dy, 0.0), false)
            }
            usvg::Paint::RadialGradient(g) => {
                let r = g.r().get();
                if r < 1e-3 || g.fr().get() != 0.0 || (g.fx() - g.cx()).hypot(g.fy() - g.cy()) > 1e-5 {
                    return None;
                }
                (&***g, Transform::from_row(1.0 / r, 0.0, 0.0, 1.0 / r, -g.cx() / r, -g.cy() / r), true)
            }
            _ => return None,
        };
        if g.spread_method() != usvg::SpreadMethod::Pad || g.stops().len() < 2 {
            return None;
        }
        let back = t.pre_concat(g.transform()).invert()?.post_concat(unit);
        back.is_finite().then(|| Ramp { back, round, colors: colors(g, opacity) })
    }

    /// Fills a row of pixels that starts at `x`, `y`.
    pub fn row(&self, x: i32, y: i32, out: &mut [u8]) {
        let b = &self.back;
        let yy = y as f32 + 0.5;
        let (u0, v0) = (yy * b.kx + b.tx, yy * b.sy + b.ty);
        for (n, out) in out.chunks_mut(LANES * 4).enumerate() {
            // Counted from the whole picture, so that parts of it come out the same.
            let first = x + (n * LANES) as i32;
            let mut at = [0u32; LANES];
            for (i, at) in at.iter_mut().enumerate() {
                let xx = (first + i as i32) as f32 + 0.5;
                let u = xx * b.sx + u0;
                let v = xx * b.ky + v0;
                let far = if self.round { (u * u + v * v).sqrt() } else { u };
                // Adding this much leaves the whole number in the lowest bits.
                *at = (far.clamp(0.0, 1.0) * (STEPS - 1) as f32 + 8_388_608.0).to_bits();
            }
            for (p, at) in out.chunks_exact_mut(4).zip(at) {
                p.copy_from_slice(&self.colors[at as usize % STEPS]);
            }
        }
    }
}

fn colors(g: &usvg::BaseGradient, opacity: usvg::Opacity) -> Vec<[u8; 4]> {
    let mut stops: Vec<(f32, [f32; 4])> = vec![];
    for s in g.stops() {
        let (c, before) = (s.color(), stops.last().map_or(0.0, |s| s.0));
        let a = (s.opacity() * opacity).to_u8();
        stops.push((s.offset().get().clamp(before, 1.0), [c.red, c.green, c.blue, a].map(|v| v as f32)));
    }
    let mut next = 0;
    let color = |i: usize| {
        let t = i as f32 / (STEPS - 1) as f32;
        while next < stops.len() && t >= stops[next].0 {
            next += 1;
        }
        let c = match (next.checked_sub(1).map(|i| &stops[i]), stops.get(next)) {
            (Some((t0, a)), Some((t1, b))) => {
                let k = (t - t0) / (t1 - t0);
                std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
            }
            (Some((_, c)), None) | (None, Some((_, c))) => *c,
            (None, None) => [0.0; 4],
        };
        let [r, g, b, a] = c.map(|v: f32| (v + 0.5) as u32);
        // Rounded the way tiny-skia does.
        let weak = |v: u32| if a == 255 { v as u8 } else { ((v * a + 255) >> 8) as u8 };
        [weak(r), weak(g), weak(b), a as u8]
    };
    (0..STEPS).map(color).collect()
}
