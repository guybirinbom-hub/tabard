//! Whole pixels of a picture.

use resvg::tiny_skia;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Area {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

/// Far beyond any picture, with room to add to it.
const FAR: f32 = 1e8;

impl Area {
    pub fn sized(x: i32, y: i32, w: i32, h: i32) -> Area {
        Area { x0: x, y0: y, x1: x.saturating_add(w), y1: y.saturating_add(h) }
    }

    /// Every pixel that a box touches.
    pub fn around(b: tiny_skia::Rect) -> Area {
        let to = |v: f32| v.clamp(-FAR, FAR) as i32;
        Area { x0: to(b.left().floor()), y0: to(b.top().floor()), x1: to(b.right().ceil()), y1: to(b.bottom().ceil()) }
    }

    pub fn width(self) -> u32 {
        (self.x1 - self.x0).max(0) as u32
    }

    pub fn height(self) -> u32 {
        (self.y1 - self.y0).max(0) as u32
    }

    pub fn pixels(self) -> usize {
        self.width() as usize * self.height() as usize
    }

    pub fn inflate(self, by: i32) -> Area {
        Area { x0: self.x0.saturating_sub(by), y0: self.y0.saturating_sub(by), x1: self.x1.saturating_add(by), y1: self.y1.saturating_add(by) }
    }

    pub fn union(self, o: Area) -> Area {
        Area { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }

    /// What both cover, unless that is nothing.
    pub fn meet(self, o: Area) -> Option<Area> {
        let a = Area { x0: self.x0.max(o.x0), y0: self.y0.max(o.y0), x1: self.x1.min(o.x1), y1: self.y1.min(o.y1) };
        (a.x0 < a.x1 && a.y0 < a.y1).then_some(a)
    }

    pub fn contains(self, o: Area) -> bool {
        self.x0 <= o.x0 && self.y0 <= o.y0 && self.x1 >= o.x1 && self.y1 >= o.y1
    }

    /// Cuts into at most `n` bands of rows. Each is also worked out as far around as `far`, so
    /// they are not made so narrow that most of the work is done several times.
    pub fn bands(self, n: usize, far: i32) -> impl Iterator<Item = Area> {
        let rows = (self.height() as i32).max(1);
        let n = (n.min(rows as usize) as i32).min(rows / far.saturating_mul(2).max(1)).max(1);
        (0..n).map(move |i| Area { y0: self.y0 + rows * i / n, y1: self.y0 + rows * (i + 1) / n, ..self })
    }

    pub fn to_rect(self) -> Option<tiny_skia::Rect> {
        tiny_skia::Rect::from_ltrb(self.x0 as f32, self.y0 as f32, self.x1 as f32, self.y1 as f32)
    }

    /// Where the pixels of row `y` between `x0` and `x1` of `of` are in the data of a pixmap that
    /// covers this area.
    pub fn row(self, y: i32, of: Area) -> std::ops::Range<usize> {
        let w = self.width() as usize;
        let from = (y - self.y0) as usize * w + (of.x0 - self.x0) as usize;
        from * 4..(from + of.width() as usize) * 4
    }
}
