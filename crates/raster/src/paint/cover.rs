//! How much of every pixel a shape covers.
//!
//! Shapes are sampled like in tiny-skia: four lines per pixel, with ends rounded to quarters of a
//! pixel. Unlike there, what a pixel gets never depends on which part of a picture is being drawn,
//! so that parts drawn at different times fit together.

use super::{both, Area};
use resvg::tiny_skia::{FillRule, LineCap, Path, PathSegment, Transform};

/// Samples per pixel along each axis.
const FINE: i32 = 4;

/// A side of the outline, going down. Everything in samples.
struct Side {
    /// The first line it crosses and the one after the last.
    from: i32,
    to: i32,
    /// Where it crosses line 0.
    x: f64,
    slope: f64,
    down: i8,
}

/// The cover of an area of pixels, 0 to 255.
pub(super) struct Cover {
    pub area: Area,
    pub data: Vec<u8>,
}

#[cfg(test)]
impl Cover {
    fn row(&self, y: i32) -> &[u8] {
        let w = self.area.width() as usize;
        &self.data[(y - self.area.y0) as usize * w..][..w]
    }
}

/// Calls `row` for the rows of `area` that a filled shape touches, with the first pixel and the
/// cover of the pixels from there on.
pub(super) fn rows(path: &Path, rule: FillRule, t: Transform, area: Area, mut row: impl FnMut(i32, i32, &[u8])) {
    let mut sides = sides(path, t, area);
    if sides.is_empty() {
        return;
    }
    sides.sort_unstable_by_key(|s| s.from);
    let wide = area.width() as usize;
    let end = area.width() as i32 * FINE;
    // How many samples more or fewer are covered in a pixel than in the one before.
    let mut steps = vec![0i8; wide + 2];
    let mut cover = vec![0u8; wide];
    let mut active: Vec<(i32, usize)> = vec![];
    let mut next = 0;
    let mut y = area.y0.max(sides[0].from.div_euclid(FINE));
    while y < area.y1 && (next < sides.len() || !active.is_empty()) {
        let (mut low, mut high) = (i32::MAX, 0);
        for line in y * FINE..(y + 1) * FINE {
            while sides.get(next).is_some_and(|s| s.from <= line) {
                active.push((0, next));
                next += 1;
            }
            active.retain(|a| sides[a.1].to > line);
            for (x, i) in active.iter_mut() {
                let s = &sides[*i];
                // Like tiny-skia, which rounds halves up.
                *x = ((s.x + s.slope * line as f64) + 0.5).floor().clamp(-1e9, 1e9) as i32 - area.x0 * FINE;
            }
            sort(&mut active);
            let mut turns = 0i32;
            let mut from = 0;
            for &(x, i) in &active {
                let was = inside(turns, rule);
                turns += sides[i].down as i32;
                match (was, inside(turns, rule)) {
                    (false, true) => from = x,
                    (true, false) => {
                        let (a, b) = (from.clamp(0, end), x.clamp(0, end));
                        if a < b {
                            let (pa, pb) = ((a / FINE) as usize, (b / FINE) as usize);
                            let (fa, fb) = ((a % FINE) as i8, (b % FINE) as i8);
                            steps[pa] += FINE as i8 - fa;
                            steps[pa + 1] += fa;
                            steps[pb] -= FINE as i8 - fb;
                            steps[pb + 1] -= fb;
                            low = low.min(pa as i32);
                            high = high.max(pb as i32 + 1);
                        }
                    }
                    _ => {}
                }
            }
        }
        if low < high {
            let (low, high) = (low as usize, (high as usize).min(wide));
            let mut sum = 0i8;
            const RUN: usize = 16;
            for (c, s) in cover[low..high].chunks_mut(RUN).zip(steps[low..high].chunks(RUN)) {
                if s.iter().fold(0, |a, s| a | *s) == 0 {
                    c.fill(alpha(sum));
                    continue;
                }
                for (c, s) in c.iter_mut().zip(s) {
                    sum += s;
                    *c = alpha(sum);
                }
            }
            steps[low..(high + 2).min(wide + 2)].fill(0);
            row(y, area.x0 + low as i32, &cover[low..high]);
        }
        y += 1;
    }
}

/// Puts the sides that cross a line in order. They nearly are from the line before, unless there
/// are thousands: then moving each to its place step by step would take forever.
fn sort(active: &mut [(i32, usize)]) {
    let mut steps = 64 + active.len() * 8;
    for i in 1..active.len() {
        let mut j = i;
        while j > 0 && active[j - 1].0 > active[j].0 {
            active.swap(j - 1, j);
            j -= 1;
        }
        if i - j > steps {
            return active.sort_unstable_by_key(|a| a.0);
        }
        steps -= i - j;
    }
}

/// The cover of all of an area.
pub(super) fn of(path: &Path, rule: FillRule, t: Transform, area: Area) -> Cover {
    let mut c = Cover { area, data: vec![0; area.pixels()] };
    let w = area.width() as usize;
    rows(path, rule, t, area, |y, x, cover| {
        let at = (y - area.y0) as usize * w + (x - area.x0) as usize;
        c.data[at..at + cover.len()].copy_from_slice(cover);
    });
    c
}

/// Calls `row` like [`rows`], for a cover that is known.
pub(super) fn rows_of(c: &Cover, mut row: impl FnMut(i32, i32, &[u8])) {
    for (y, line) in (c.area.y0..).zip(c.data.chunks_exact(c.area.width().max(1) as usize)) {
        if let Some(from) = line.iter().position(|c| *c != 0) {
            let to = line.iter().rposition(|c| *c != 0).unwrap_or(from);
            row(y, c.area.x0 + from as i32, &line[from..=to]);
        }
    }
}

/// Adds a shape to a cover.
pub(super) fn add(to: &mut Cover, path: &Path, rule: FillRule, t: Transform) {
    let (area, w) = (to.area, to.area.width() as usize);
    rows(path, rule, t, area, |y, x, cover| {
        let at = (y - area.y0) as usize * w + (x - area.x0) as usize;
        for (d, s) in to.data[at..at + cover.len()].iter_mut().zip(cover) {
            *d = if *d == 0 { *s } else { 255 - both(255 - *d, 255 - *s) };
        }
    });
}

#[inline(always)]
fn alpha(samples: i8) -> u8 {
    (samples as i32 * 256 / (FINE * FINE)).min(255) as u8
}

#[inline(always)]
fn inside(turns: i32, rule: FillRule) -> bool {
    match rule {
        FillRule::Winding => turns != 0,
        FillRule::EvenOdd => turns & 1 != 0,
    }
}

type P = (f64, f64);

/// The outline as straight sides that cross at least one line of the area.
fn sides(path: &Path, t: Transform, area: Area) -> Vec<Side> {
    let (top, bottom) = (area.y0 * FINE, area.y1 * FINE);
    let mut out = vec![];
    // The middle of line n is at n + 0.5. Ends right there count as in tiny-skia.
    let at = |y: f64| (y + 0.5).floor().clamp(-1e9, 1e9) as i32;
    lines(path, t, FINE as f64, Finely::Close, (top as f64, bottom as f64), true, |a, b, _, _| {
        let (a, b) = (coarse(a), coarse(b));
        let (a, b, down) = if a.1 <= b.1 { (a, b, 1) } else { (b, a, -1) };
        let (from, to) = (at(a.1).max(top), at(b.1).min(bottom));
        if from < to {
            let slope = (b.0 - a.0) / (b.1 - a.1);
            out.push(Side { from, to, x: a.0 + (0.5 - a.1) * slope, slope, down });
        }
    });
    out
}

/// The precision of tiny-skia. It matters for lines along the edges of pixels.
fn coarse(p: P) -> P {
    ((p.0 * 64.0).trunc() / 64.0, (p.1 * 64.0).trunc() / 64.0)
}

/// Into how many lines curves are cut.
#[derive(Clone, Copy)]
enum Finely {
    /// So many that the lines are not seen, for coordinates in samples.
    Close,
    /// As many as tiny-skia uses for thin lines, for coordinates in pixels. Every joint is a little
    /// fainter than the rest of the line, so more would make lines lighter than they have always been.
    Hair,
}

impl Finely {
    fn quad(self, a: P, b: P, c: P) -> f64 {
        let (x, y) = (((a.0 + c.0) / 2.0 - b.0).abs(), ((a.1 + c.1) / 2.0 - b.1).abs());
        match self {
            Finely::Close => (x.hypot(y) / (2.0 * NEAR)).sqrt().ceil().clamp(1.0, 200.0),
            Finely::Hair => {
                let far = (x.ceil().max(y.ceil()) + (x.ceil().min(y.ceil()) / 2.0).floor()).min(1e6) as u32;
                f64::from(1 << ((33 - far.leading_zeros()) / 2).min(5))
            }
        }
    }

    fn cubic(self, a: P, b: P, c: P, d: P) -> f64 {
        match self {
            Finely::Close => {
                let bend = |a: P, b: P, c: P| (a.0 - 2.0 * b.0 + c.0).hypot(a.1 - 2.0 * b.1 + c.1);
                (0.75 * bend(a, b, c).max(bend(b, c, d)) / NEAR).sqrt().ceil().clamp(1.0, 300.0)
            }
            Finely::Hair => {
                let off = |b: f64, near: f64, far: f64| (b - (2.0 * near + far) / 3.0).abs();
                let most = off(b.0, a.0, d.0).max(off(b.1, a.1, d.1)).max(off(c.0, d.0, a.0)).max(off(c.1, d.1, a.1));
                let level = (0..9).find(|i| most < 0.125 * f64::from(1 << (2 * i))).unwrap_or(9);
                f64::from(1 << level)
            }
        }
    }
}

/// How far straight pieces may be from a curve, in samples.
const NEAR: f64 = 0.12;

/// Gives an outline as straight lines, `scale` times as large.
/// `close` adds what is missing for shapes to be closed. The two flags say whether a line begins
/// or ends a part that is not closed.
fn lines(path: &Path, t: Transform, scale: f64, finely: Finely, (top, bottom): (f64, f64), close: bool, mut line: impl FnMut(P, P, bool, bool)) {
    // Rounded like in tiny-skia: many lines lie just between two samples.
    let at = |mut p: resvg::tiny_skia::Point| -> P {
        t.map_point(&mut p);
        (p.x as f64 * scale, p.y as f64 * scale)
    };
    let (mut start, mut from): (P, P) = ((0.0, 0.0), (0.0, 0.0));
    let mut first = false;
    // Curves above or below what is drawn need not be followed.
    let far = |ys: &[f64]| ys.iter().all(|y| *y < top) || ys.iter().all(|y| *y > bottom);
    let mut segments = path.segments().peekable();
    while let Some(s) = segments.next() {
        let last = matches!(segments.peek(), None | Some(PathSegment::MoveTo(_)));
        // Points along the curve between its ends, for the n-th part of it.
        let begin = from;
        let mut curve = |to: P, n: f64, on: &dyn Fn(f64) -> P| {
            let mut a = from;
            for i in 1..=n as usize {
                let end = i == n as usize;
                let b = if end { to } else { on(i as f64 / n) };
                line(a, b, first && i == 1, last && end);
                a = b;
            }
            from = to;
            first = false;
        };
        match s {
            PathSegment::MoveTo(p) => {
                if close {
                    line(from, start, false, false);
                }
                (start, from) = (at(p), at(p));
                first = true;
            }
            PathSegment::LineTo(p) => curve(at(p), 1.0, &|_| (0.0, 0.0)),
            PathSegment::QuadTo(c, p) => {
                let (a, c, to) = (begin, at(c), at(p));
                let n = if far(&[a.1, c.1, to.1]) { 1.0 } else { finely.quad(a, c, to) };
                curve(to, n, &|u| {
                    let v = 1.0 - u;
                    let on = |a: f64, b: f64, c: f64| v * v * a + 2.0 * v * u * b + u * u * c;
                    (on(a.0, c.0, to.0), on(a.1, c.1, to.1))
                });
            }
            PathSegment::CubicTo(c, d, p) => {
                let (a, c, d, to) = (begin, at(c), at(d), at(p));
                let n = if far(&[a.1, c.1, d.1, to.1]) { 1.0 } else { finely.cubic(a, c, d, to) };
                curve(to, n, &|u| {
                    let v = 1.0 - u;
                    let on = |a: f64, b: f64, c: f64, d: f64| v * v * v * a + 3.0 * v * v * u * b + 3.0 * v * u * u * c + u * u * u * d;
                    (on(a.0, c.0, d.0, to.0), on(a.1, c.1, d.1, to.1))
                });
            }
            PathSegment::Close => {
                line(from, start, false, false);
                from = start;
            }
        }
    }
    if close {
        line(from, start, false, false);
    }
}

/// The cover of lines one pixel wide, drawn `strength` strong, like tiny-skia draws lines that are
/// thinner than that: every step along the longer axis covers two pixels across.
pub(super) fn hair(path: &Path, cap: LineCap, strength: f64, t: Transform, area: Area) -> Cover {
    let mut c = Cover { area, data: vec![0; area.pixels()] };
    let w = area.width() as usize;
    let mut dot = |x: i32, y: i32, by: f64| {
        if x >= area.x0 && x < area.x1 && y >= area.y0 && y < area.y1 {
            let d = &mut c.data[(y - area.y0) as usize * w + (x - area.x0) as usize];
            let by = (by * strength * 255.0) as u8;
            *d = 255 - both(255 - *d, 255 - by);
        }
    };
    let beyond = match cap {
        LineCap::Butt => 0.0,
        LineCap::Round => std::f64::consts::PI / 8.0,
        LineCap::Square => 0.5,
    };
    lines(path, t, 1.0, Finely::Hair, (area.y0 as f64 - 2.0, area.y1 as f64 + 2.0), false, |mut a, mut b, first, last| {
        let long = (b.0 - a.0).hypot(b.1 - a.1);
        if beyond > 0.0 && (first || last) {
            let (x, y) = if long > 0.0 { ((b.0 - a.0) / long * beyond, (b.1 - a.1) / long * beyond) } else { (beyond, 0.0) };
            if first {
                a = (a.0 - x, a.1 - y);
            }
            if last {
                b = (b.0 + x, b.1 + y);
            }
        }
        let (a, b) = (coarse(a), coarse(b));
        let flat = (b.0 - a.0).abs() > (b.1 - a.1).abs();
        // Along and across the longer axis.
        let (a, b) = if flat { (a, b) } else { ((a.1, a.0), (b.1, b.0)) };
        let (a, b) = if a.0 <= b.0 { (a, b) } else { (b, a) };
        if b.0 - a.0 < 1e-9 || !(b.0 - a.0).is_finite() {
            return;
        }
        let slope = (b.1 - a.1) / (b.0 - a.0);
        let (low, high) = if flat { (area.x0, area.x1) } else { (area.y0, area.y1) };
        let within = |v: f64| v.clamp(low as f64, high as f64) as i32;
        for i in within(a.0.floor())..within(b.0.ceil()) {
            let part = b.0.min(i as f64 + 1.0) - a.0.max(i as f64);
            let across = a.1 + (i as f64 + 0.5 - a.0) * slope + 0.5;
            let j = across.floor().clamp(-1e9, 1e9);
            let more = across - j;
            for (j, by) in [(j as i32 - 1, 1.0 - more), (j as i32, more)] {
                if flat { dot(i, j, by * part) } else { dot(j, i, by * part) }
            }
        }
    });
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use resvg::tiny_skia::{Mask, PathBuilder};

    fn shapes() -> Vec<Path> {
        let mut rng = tabard_core::Rng::new(11);
        (0..60)
            .map(|i| {
                let mut b = PathBuilder::new();
                let size = [30.0, 90.0, 260.0][i % 3];
                let mut at = || (rng.range(-20.0, size) as f32, rng.range(-20.0, size) as f32);
                for _ in 0..1 + i % 3 {
                    let p = at();
                    b.move_to(p.0, p.1);
                    for k in 0..5 {
                        let (p, q, r) = (at(), at(), at());
                        // Straight lines alone, each kind of curve alone, and everything mixed.
                        match if i < 20 { i % 3 } else { (k + i) % 3 } {
                            0 => b.line_to(p.0, p.1),
                            1 => b.quad_to(p.0, p.1, q.0, q.1),
                            _ => b.cubic_to(p.0, p.1, q.0, q.1, r.0, r.1),
                        }
                    }
                    if i % 2 == 0 {
                        b.close();
                    }
                }
                b.finish().unwrap()
            })
            .collect()
    }

    #[test]
    fn shapes_cover_what_they_always_did() {
        let area = Area::sized(0, 0, 240, 240);
        for (i, p) in shapes().iter().enumerate() {
            for rule in [FillRule::Winding, FillRule::EvenOdd] {
                let mut mask = Mask::new(240, 240).unwrap();
                mask.fill_path(p, rule, true, Transform::identity());
                let ours = of(p, rule, Transform::identity(), area);
                let apart: Vec<i32> = mask.data().iter().zip(&ours.data).map(|(a, b)| (*a as i32 - *b as i32).abs()).collect();
                let edge = mask.data().iter().filter(|a| !matches!(a, 0 | 255)).count().max(1);
                let mean = apart.iter().sum::<i32>() as f64 / edge as f64;
                // Curves are followed more closely than there.
                let most = if i < 20 && i % 3 == 0 { 3.0 } else { 14.0 };
                assert!(mean < most, "shape {i}: edges are {mean:.1} apart");
            }
        }
    }

    #[test]
    fn thin_lines_are_as_dark_as_ever() {
        // Away from the edges, where tiny-skia has a way of its own.
        let t = Transform::from_translate(30.0, 30.0);
        for p in shapes() {
            for cap in [LineCap::Butt, LineCap::Round] {
                let mut pix = resvg::tiny_skia::Pixmap::new(320, 320).unwrap();
                let mut paint = resvg::tiny_skia::Paint::default();
                paint.set_color_rgba8(0, 0, 0, 255);
                let pen = resvg::tiny_skia::Stroke { width: 0.7, line_cap: cap, ..Default::default() };
                pix.stroke_path(&p, &paint, &pen, t, None);
                let ours = hair(&p, cap, 0.7, t, Area::sized(0, 0, 320, 320));
                let sum = |d: &mut dyn Iterator<Item = u8>| d.map(|v| v as f64).sum::<f64>();
                let (a, b) = (sum(&mut pix.data().chunks_exact(4).map(|p| p[3])), sum(&mut ours.data.iter().copied()));
                assert!((a - b).abs() < 0.12 * a, "{a} became {b}");
            }
        }
    }

    #[test]
    fn parts_fit_together() {
        let area = Area::sized(-30, -30, 320, 320);
        let t = Transform::from_row(1.1, 0.2, -0.1, 0.9, 3.3, 5.7);
        for p in shapes() {
            for how in [|p: &Path, t, area| of(p, FillRule::Winding, t, area), |p: &Path, t, area| hair(p, LineCap::Round, 0.8, t, area)] {
            let all = how(&p, t, area);
            for part in [Area::sized(-30, -30, 100, 77), Area::sized(13, 50, 91, 60), Area::sized(100, 200, 190, 90)] {
                let own = how(&p, t, part);
                for y in part.y0..part.y1 {
                    assert_eq!(own.row(y), &all.row(y)[(part.x0 - area.x0) as usize..][..part.width() as usize]);
                }
            }
            }
        }
    }
}
