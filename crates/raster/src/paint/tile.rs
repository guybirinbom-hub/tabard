//! Repeating patterns.

use super::{nodes, Area, Canvas};
use resvg::{tiny_skia, usvg};
use tiny_skia::{Pixmap, Transform};

/// One repeat of a pattern, drawn at the scale of the picture.
pub(super) struct Tile {
    pix: Pixmap,
    /// From tile pixels to the coordinates of the path.
    place: Transform,
}

type Pixel = [f32; 4];

/// Four neighbouring rows or columns of a tile and how much each counts.
#[derive(Clone, Copy, Default)]
struct Taps {
    at: [u32; 4],
    by: [f32; 4],
}

impl Taps {
    /// The cubic filter of tiny-skia. Textures have always been drawn with it, and it softens them
    /// a little even where pixels fall on pixels.
    fn new(x: f32, size: u32) -> Taps {
        let near = |t: f32| t * (t * (-21.0 / 18.0 * t + 27.0 / 18.0) + 9.0 / 18.0) + 1.0 / 18.0;
        let far = |t: f32| t * t * (7.0 / 18.0 * t - 6.0 / 18.0);
        let f = (x + 0.5) - (x + 0.5).floor();
        let first = (x - 1.5).floor() as i64;
        let at = std::array::from_fn(|i| (first + i as i64).rem_euclid(size as i64) as u32);
        Taps { at, by: [far(1.0 - f), near(1.0 - f), near(f), far(f)] }
    }
}

#[inline(always)]
fn sum(p: [&Pixel; 4], by: &[f32; 4]) -> Pixel {
    std::array::from_fn(|c| p[0][c] * by[0] + p[1][c] * by[1] + p[2][c] * by[2] + p[3][c] * by[3])
}

impl Tile {
    pub fn new(p: &usvg::Pattern, t: Transform, most: Area) -> Option<Tile> {
        let (sx, sy) = t.pre_concat(p.transform()).get_scale();
        let r = p.rect();
        let size = tiny_skia::IntSize::from_wh((r.width() * sx).round() as u32, (r.height() * sy).round() as u32)?;
        let mut canvas = Canvas::new(Area::sized(0, 0, size.width() as i32, size.height() as i32))?;
        let (sx, sy) = (size.width() as f32 / r.width(), size.height() as f32 / r.height());
        nodes(p.root(), Transform::from_scale(sx, sy), most, &mut canvas);
        let place = p.transform().pre_translate(r.x(), r.y()).pre_scale(1.0 / sx, 1.0 / sy);
        Some(Tile { pix: canvas.pix, place })
    }

    /// For tiny-skia, which gives the same picture slowly.
    pub fn shader(&self, opacity: f32) -> tiny_skia::Shader<'_> {
        tiny_skia::Pattern::new(self.pix.as_ref(), tiny_skia::SpreadMode::Repeat, tiny_skia::FilterQuality::Bicubic, opacity, self.place)
    }

    /// Fills what `rows` gives of an area; see [`super::cover::rows`].
    pub fn fill(&self, area: Area, opacity: f32, t: Transform, canvas: &mut Canvas, rows: impl FnOnce(&mut dyn FnMut(i32, i32, &[u8]))) -> Option<()> {
        let back = t.pre_concat(self.place).invert()?;

        let (w, h) = (self.pix.width(), self.pix.height());
        let tile: Vec<Pixel> = self.pix.data().chunks_exact(4).map(|p| std::array::from_fn(|i| p[i] as f32)).collect();
        let wide = area.width() as usize;
        // Upright patterns are sampled by rows and columns, which is four times less work.
        let upright = back.kx.abs() < 1e-6 * back.sx.abs() && back.ky.abs() < 1e-6 * back.sy.abs();
        let columns: Vec<Taps> = if upright {
            (0..wide).map(|x| Taps::new(((x as i32 + area.x0) as f32 + 0.5) * back.sx + back.tx, w)).collect()
        } else {
            vec![]
        };
        let mut blended: Vec<Pixel> = vec![[0.0; 4]; w as usize];
        rows(&mut |y, from, cover| {
            let yy = y as f32 + 0.5;
            if upright {
                let v = Taps::new(yy * back.sy + back.ty, h);
                let row = |i: usize| &tile[v.at[i] as usize * w as usize..][..w as usize];
                let rows = [row(0), row(1), row(2), row(3)];
                for (x, b) in blended.iter_mut().enumerate() {
                    *b = sum([&rows[0][x], &rows[1][x], &rows[2][x], &rows[3][x]], &v.by);
                }
            }
            let line = &mut canvas.pix.data_mut()[canvas.area.row(y, area)];
            let first = (from - area.x0) as usize;
            for (x, c) in (first..).zip(cover) {
                let c = *c;
                if c == 0 {
                    continue;
                }
                let p = if upright {
                    let u = &columns[x];
                    sum(u.at.map(|i| &blended[i as usize]), &u.by)
                } else {
                    let xx = (x as i32 + area.x0) as f32 + 0.5;
                    let u = Taps::new(xx * back.sx + yy * back.kx + back.tx, w);
                    let v = Taps::new(xx * back.ky + yy * back.sy + back.ty, h);
                    let rows: [Pixel; 4] = v.at.map(|j| {
                        let row = &tile[j as usize * w as usize..][..w as usize];
                        sum(u.at.map(|i| &row[i as usize]), &u.by)
                    });
                    sum([&rows[0], &rows[1], &rows[2], &rows[3]], &v.by)
                };
                // The filter swings a little beyond what it is given.
                let a = p[3].clamp(0.0, 255.0);
                let k = opacity * c as f32 / 255.0;
                let keep = 1.0 - a * k / 255.0;
                let d: &mut [u8; 4] = (&mut line[x * 4..x * 4 + 4]).try_into().unwrap();
                for i in 0..4 {
                    let s = p[i].clamp(0.0, a) * k;
                    d[i] = (s + d[i] as f32 * keep + 0.5) as u8;
                }
            }
        });
        Some(())
    }
}
