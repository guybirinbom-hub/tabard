//! The pixel buffer shared with the app.

/// Straight (non-premultiplied) RGBA, 8 bits per channel.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Image {
    pub fn new(width: u32, height: u32, fill: [u8; 4]) -> Image {
        Image { width, height, rgba: fill.repeat(width as usize * height as usize) }
    }

    /// Whether the buffer matches the stated size and holds at least one pixel.
    pub fn is_valid(&self) -> bool {
        self.width > 0 && self.height > 0 && self.rgba.len() == self.width as usize * self.height as usize * 4
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        if self.is_valid() { Ok(()) } else { Err("the picture is empty".into()) }
    }

    /// Transparent black outside the picture.
    pub fn pixel(&self, x: i64, y: i64) -> [u8; 4] {
        if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
            return [0; 4];
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }

    pub fn pixels(&self) -> impl Iterator<Item = [u8; 4]> + '_ {
        self.rgba.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]])
    }

    pub fn is_opaque(&self) -> bool {
        self.pixels().all(|p| p[3] == 255)
    }

    /// Draws `src` over this image with its top-left corner at (x, y).
    pub fn draw(&mut self, src: &Image, x: i64, y: i64) {
        let (dw, dh) = (self.width as i64, self.height as i64);
        for sy in (-y).max(0)..(src.height as i64).min(dh - y) {
            for sx in (-x).max(0)..(src.width as i64).min(dw - x) {
                let s = &src.rgba[((sy * src.width as i64 + sx) * 4) as usize..][..4];
                if s[3] == 0 {
                    continue;
                }
                let d = &mut self.rgba[(((y + sy) * dw + x + sx) * 4) as usize..][..4];
                if s[3] == 255 {
                    d.copy_from_slice(s);
                    continue;
                }
                let (sa, da) = (s[3] as f32 / 255.0, d[3] as f32 / 255.0);
                let oa = sa + da * (1.0 - sa);
                for i in 0..3 {
                    d[i] = ((s[i] as f32 * sa + d[i] as f32 * da * (1.0 - sa)) / oa).round() as u8;
                }
                d[3] = (oa * 255.0).round() as u8;
            }
        }
    }

    /// Opaque RGB with the picture laid over `background`.
    pub fn flatten(&self, background: [u8; 3]) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.rgba.len() / 4 * 3);
        for p in self.pixels() {
            let a = p[3] as u32;
            out.extend((0..3).map(|i| ((p[i] as u32 * a + background[i] as u32 * (255 - a) + 127) / 255) as u8));
        }
        out
    }

    /// Smallest rectangle (x, y, w, h) holding everything more opaque than `alpha`.
    pub fn content_box(&self, alpha: u8) -> Option<(u32, u32, u32, u32)> {
        let w = self.width.max(1);
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for (i, p) in self.pixels().enumerate() {
            if p[3] > alpha {
                let (x, y) = (i as u32 % w, i as u32 / w);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
        (x1 > 0).then(|| (x0, y0, x1 - x0, y1 - y0))
    }

    /// Part of the picture; areas outside it are transparent.
    pub fn crop(&self, x: i64, y: i64, w: u32, h: u32) -> Image {
        let mut out = Image::new(w, h, [0; 4]);
        out.draw(self, -x, -y);
        out
    }

    /// Nearest-neighbour enlargement by a whole factor, for pixel art.
    pub fn enlarged(&self, factor: u32) -> Image {
        let f = factor.clamp(1, crate::MAX_SIDE / self.width.max(self.height).clamp(1, crate::MAX_SIDE));
        let row = self.width as usize * 4;
        let mut out = Vec::with_capacity(self.rgba.len() * (f * f) as usize);
        for line in self.rgba.chunks_exact(row.max(1)) {
            let wide: Vec<u8> = line.chunks_exact(4).flat_map(|p| p.repeat(f as usize)).collect();
            (0..f).for_each(|_| out.extend_from_slice(&wide));
        }
        Image { width: self.width * f, height: self.height * f, rgba: out }
    }
}
