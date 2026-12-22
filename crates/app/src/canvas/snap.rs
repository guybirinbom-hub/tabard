//! Smart guides: lines that a dragged thing clicks onto. Works in the axes of one field.

use tabard_core::kurbo::{Point, Rect, Vec2};
use tabard_core::Geom;

/// A line to click onto: position on its own axis and stretch along the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub at: f64,
    pub from: f64,
    pub to: f64,
    /// For middles; the others are for edges.
    pub strong: bool,
}

/// Vertical and horizontal lines.
#[derive(Clone, Debug, Default)]
pub struct Lines {
    pub xs: Vec<Line>,
    pub ys: Vec<Line>,
}

/// Parts into which the grid divides the field each way.
pub const GRID: u32 = 12;

impl Lines {
    /// The lines of the grid take middles as well as edges.
    pub fn add_grid(&mut self, r: Rect) {
        for (i, strong) in (0..=GRID).flat_map(|i| [(i, true), (i, false)]) {
            let k = f64::from(i) / f64::from(GRID);
            self.xs.push(Line { at: r.x0 + r.width() * k, from: r.y0, to: r.y1, strong });
            self.ys.push(Line { at: r.y0 + r.height() * k, from: r.x0, to: r.x1, strong });
        }
    }
}

/// A line to show, in the field's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    pub a: Point,
    pub b: Point,
    /// The empty stretch between the dragged thing and the one it lines up with.
    pub gap: Option<(f64, f64)>,
}

/// Space between two stretches that do not overlap.
fn gap(l: &Line, (a, b): (f64, f64)) -> Option<(f64, f64)> {
    if l.from == l.to {
        None
    } else if l.to < a {
        Some((l.to, a))
    } else {
        (l.from > b).then_some((b, l.from))
    }
}

/// Lines offered by the field itself and by the other things on it.
pub fn lines(g: &Geom, others: &[Rect]) -> Lines {
    let r = g.rect;
    let mut l = Lines::default();
    let x = |at: f64, strong| Line { at, from: r.y0, to: r.y1, strong };
    let y = |at: f64, strong| Line { at, from: r.x0, to: r.x1, strong };
    l.xs.extend([x(g.center.x, true), x(r.x0, false), x(r.x1, false)]);
    l.ys.extend([y(g.center.y, true), y(r.y0, false), y(r.y1, false)]);
    if (r.center().y - g.center.y).abs() > r.height() * 0.01 {
        l.ys.push(y(r.center().y, true));
    }
    for i in [1.0, 2.0] {
        l.xs.push(x(r.x0 + r.width() * i / 3.0, true));
        l.ys.push(y(r.y0 + r.height() * i / 3.0, true));
    }
    for o in others {
        let v = |at, strong| Line { at, from: o.y0, to: o.y1, strong };
        let h = |at, strong| Line { at, from: o.x0, to: o.x1, strong };
        l.xs.extend([v(o.center().x, true), v(o.x0, false), v(o.x1, false)]);
        l.ys.extend([h(o.center().y, true), h(o.y0, false), h(o.y1, false)]);
    }
    l
}

/// Correction for a thing with box `b` and centre of its own `origin`, and the lines it is on
/// afterwards. `reach`: how close a line has to be.
pub fn settle(b: Rect, origin: Point, lines: &Lines, reach: f64) -> (Vec2, Vec<Guide>) {
    let dx = nearest(&[(origin.x, true), (b.center().x, true), (b.x0, false), (b.x1, false)], &lines.xs, reach);
    let dy = nearest(&[(origin.y, true), (b.center().y, true), (b.y0, false), (b.y1, false)], &lines.ys, reach);
    let by = Vec2::new(dx.unwrap_or(0.0), dy.unwrap_or(0.0));
    let moved = b + by;
    let origin = origin + by;
    let mut guides = vec![];
    if dx.is_some() {
        for l in on(&[origin.x, moved.center().x, moved.x0, moved.x1], &lines.xs) {
            guides.push(Guide { a: Point::new(l.at, l.from.min(moved.y0)), b: Point::new(l.at, l.to.max(moved.y1)), gap: gap(l, (moved.y0, moved.y1)) });
        }
    }
    if dy.is_some() {
        for l in on(&[origin.y, moved.center().y, moved.y0, moved.y1], &lines.ys) {
            guides.push(Guide { a: Point::new(l.from.min(moved.x0), l.at), b: Point::new(l.to.max(moved.x1), l.at), gap: gap(l, (moved.x0, moved.x1)) });
        }
    }
    (by, guides)
}

/// Smallest move that puts an anchor on a line. Middles go with middles and edges with edges.
fn nearest(anchors: &[(f64, bool)], lines: &[Line], reach: f64) -> Option<f64> {
    let pairs = anchors.iter().flat_map(|a| lines.iter().map(move |l| (a, l)));
    pairs
        .filter(|((_, middle), l)| *middle == l.strong)
        .map(|((v, _), l)| l.at - v)
        .filter(|d| d.abs() <= reach)
        .min_by(|a, b| a.abs().total_cmp(&b.abs()))
}

fn on<'a>(anchors: &'a [f64], lines: &'a [Line]) -> impl Iterator<Item = &'a Line> {
    let mut seen: Vec<f64> = vec![];
    lines.iter().filter(move |l| {
        let hit = anchors.iter().any(|a| (a - l.at).abs() < 1e-6) && !seen.iter().any(|s| (s - l.at).abs() < 1e-6);
        if hit {
            seen.push(l.at);
        }
        hit
    })
}

/// Nearest multiple of 15° if it is close or `hard`.
pub fn settle_angle(deg: f64, hard: bool, soft: bool) -> f64 {
    let near = (deg / 15.0).round() * 15.0;
    if hard || (soft && (deg - near).abs() < 2.5) { near } else { deg }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> Geom {
        Geom::rect(Rect::new(0.0, 0.0, 900.0, 600.0))
    }

    fn square(x: f64, y: f64, s: f64) -> Rect {
        Rect::from_center_size((x, y), (s, s))
    }

    #[test]
    fn clicks_onto_the_centre_and_thirds() {
        let l = lines(&field(), &[]);
        let b = square(446.0, 205.0, 80.0);
        let (by, guides) = settle(b, b.center(), &l, 8.0);
        assert_eq!((by.x, by.y), (4.0, -5.0));
        assert_eq!(guides.len(), 2);
    }

    #[test]
    fn clicks_onto_the_grid_when_it_is_shown() {
        let mut l = lines(&field(), &[]);
        let b = square(222.0, 150.0, 30.0);
        assert_eq!(settle(b, b.center(), &l, 6.0).0, Vec2::ZERO);
        l.add_grid(field().rect);
        assert_eq!(settle(b, b.center(), &l, 6.0).0, Vec2::new(3.0, 0.0));
    }

    #[test]
    fn stays_put_when_nothing_is_near() {
        let l = lines(&field(), &[]);
        let b = square(390.0, 140.0, 50.0);
        assert_eq!(settle(b, b.center(), &l, 8.0), (Vec2::ZERO, vec![]));
    }

    #[test]
    fn lines_up_with_others() {
        let l = lines(&field(), &[square(100.0, 100.0, 60.0)]);
        // Left edges at 70, tops at 70.
        let b = square(120.0, 260.0, 96.0);
        let (by, guides) = settle(b, b.center(), &l, 6.0);
        assert_eq!(by, Vec2::new(-2.0, 0.0));
        assert_eq!(guides[0].a.x, 70.0);
        assert!(guides[0].b.y >= 308.0);
        assert_eq!(guides[0].gap, Some((130.0, 212.0)));
    }

    #[test]
    fn angles() {
        assert_eq!(settle_angle(44.0, false, true), 45.0);
        assert_eq!(settle_angle(38.0, false, true), 38.0);
        assert_eq!(settle_angle(38.0, true, true), 45.0);
        assert_eq!(settle_angle(44.0, false, false), 44.0);
    }
}
