//! Cuts the area inside several outlines into slabs that the graphics card can fill.

use eframe::egui::{pos2, Pos2, Rect};

/// Closed polygons that make up one outline. Non-zero winding.
pub type Outline = Vec<Vec<Pos2>>;

/// Part of the area between two heights, with straight sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slab {
    pub top: f32,
    pub foot: f32,
    /// Left and right side at the top and at the foot.
    pub left: (f32, f32),
    pub right: (f32, f32),
}

#[derive(Clone, Copy)]
struct Edge {
    outline: usize,
    /// The upper end, and the lower one.
    a: Pos2,
    b: Pos2,
    down: bool,
}

impl Edge {
    fn at(&self, y: f32) -> f32 {
        let t = ((y - self.a.y) / (self.b.y - self.a.y)).clamp(0.0, 1.0);
        self.a.x + (self.b.x - self.a.x) * t
    }
}

/// Slabs nearer than this melt into one, in the units of the outlines.
const FINE: f32 = 0.02;

/// The area that lies inside all of the outlines and `within`.
pub fn slabs(outlines: &[&Outline], within: Rect) -> Vec<Slab> {
    let mut edges = vec![];
    let frame = vec![vec![within.left_top(), within.right_top(), within.right_bottom(), within.left_bottom()]];
    for (n, o) in outlines.iter().copied().chain([&frame]).enumerate() {
        for poly in o.iter().filter(|p| p.iter().all(|q| q.is_finite())) {
            for i in 0..poly.len() {
                let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
                if p.y == q.y || p.y.min(q.y) > within.max.y || p.y.max(q.y) < within.min.y {
                    continue;
                }
                let down = p.y < q.y;
                let (a, b) = if down { (p, q) } else { (q, p) };
                edges.push(Edge { outline: n, a, b, down });
            }
        }
    }
    let count = outlines.len() + 1;
    let mut heights: Vec<f32> = edges.iter().flat_map(|e| [e.a.y, e.b.y]).collect();
    for (i, e) in edges.iter().enumerate() {
        let others = edges[..i].iter().filter(|f| f.outline != e.outline);
        heights.extend(others.filter_map(|f| crossing(e, f)));
    }
    heights.retain(|y| (within.min.y..=within.max.y).contains(y));
    heights.sort_by(f32::total_cmp);
    heights.dedup_by(|a, b| *a - *b < FINE);

    // Edges in the order in which they begin; those that have ended are dropped on the way down.
    edges.sort_by(|a, b| a.a.y.total_cmp(&b.a.y));
    let (mut next, mut active): (usize, Vec<Edge>) = (0, vec![]);
    let mut out = vec![];
    for w in heights.windows(2) {
        let (top, foot) = (w[0], w[1]);
        let mid = (top + foot) / 2.0;
        while next < edges.len() && edges[next].a.y <= mid {
            active.push(edges[next]);
            next += 1;
        }
        active.retain(|e| e.b.y > mid);
        let mut here: Vec<(f32, Edge)> = active.iter().map(|e| (e.at(mid), *e)).collect();
        here.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut winding = vec![0i32; count];
        let mut open: Option<Edge> = None;
        for (_, e) in here {
            winding[e.outline] += if e.down { 1 } else { -1 };
            let inside = winding.iter().all(|w| *w != 0);
            match (inside, open) {
                (true, None) => open = Some(e),
                (false, Some(from)) => {
                    let s = Slab { top, foot, left: (from.at(top), from.at(foot)), right: (e.at(top), e.at(foot)) };
                    if s.right.0 - s.left.0 > 0.0 || s.right.1 - s.left.1 > 0.0 {
                        out.push(s);
                    }
                    open = None;
                }
                _ => {}
            }
        }
    }
    out
}

fn crossing(e: &Edge, f: &Edge) -> Option<f32> {
    let (from, to) = (e.a.y.max(f.a.y), e.b.y.min(f.b.y));
    if from >= to {
        return None;
    }
    let (before, after) = (e.at(from) - f.at(from), e.at(to) - f.at(to));
    ((before < 0.0) != (after < 0.0)).then(|| from + (to - from) * before / (before - after))
}

/// Corners of triangles that fill the slabs, each with how much shows there. The sides fade over
/// one unit.
pub fn triangles(slabs: &[Slab], unit: f32) -> Vec<(Pos2, f32)> {
    let mut out = Vec::with_capacity(slabs.len() * 18);
    for s in slabs {
        // Slanting sides fade over a longer way across.
        let fade = |(top, foot): (f32, f32)| 0.5 * unit * ((foot - top) / (s.foot - s.top)).hypot(1.0).min(4.0);
        let (l, r) = (fade(s.left), fade(s.right));
        let columns = |left: f32, right: f32| {
            let mid = (left + right) / 2.0;
            [(left - l, 0.0), ((left + l).min(mid), 1.0), ((right - r).max(mid), 1.0), (right + r, 0.0)]
        };
        let (a, b) = (columns(s.left.0, s.right.0), columns(s.left.1, s.right.1));
        for i in 0..3 {
            let q = [(a[i], s.top), (a[i + 1], s.top), (b[i + 1], s.foot), (b[i], s.foot)].map(|((x, v), y)| (pos2(x, y), v));
            out.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polygon(points: &[(f32, f32)]) -> Vec<Pos2> {
        points.iter().map(|p| pos2(p.0, p.1)).collect()
    }

    fn area(s: &[Slab]) -> f32 {
        s.iter().map(|s| (s.right.0 - s.left.0 + s.right.1 - s.left.1) / 2.0 * (s.foot - s.top)).sum()
    }

    const ALL: Rect = Rect::from_min_max(pos2(-1000.0, -1000.0), pos2(1000.0, 1000.0));

    #[test]
    fn concave_outlines_and_holes() {
        // A square with a notch cut from the top.
        let notched = vec![polygon(&[(0.0, 0.0), (5.0, 5.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)])];
        assert!((area(&slabs(&[&notched], ALL)) - 75.0).abs() < 1e-3);
        let hole = vec![polygon(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]), polygon(&[(2.0, 2.0), (2.0, 8.0), (8.0, 8.0), (8.0, 2.0)])];
        let s = slabs(&[&hole], ALL);
        assert!((area(&s) - 64.0).abs() < 1e-3);
        assert!(s.iter().all(|s| !(s.top > 2.5 && s.foot < 7.5 && s.left.0 < 5.0 && s.right.0 > 5.0)));
    }

    #[test]
    fn several_outlines_cut_each_other() {
        let a = vec![polygon(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)])];
        // A diamond around the lower right corner: a quarter of it lies inside.
        let b = vec![polygon(&[(10.0, 6.0), (14.0, 10.0), (10.0, 14.0), (6.0, 10.0)])];
        assert!((area(&slabs(&[&a, &b], ALL)) - 8.0).abs() < 1e-2);
        assert!((area(&slabs(&[&a], Rect::from_min_max(pos2(5.0, 5.0), pos2(50.0, 50.0)))) - 25.0).abs() < 1e-3);
        let far = vec![polygon(&[(50.0, 0.0), (60.0, 0.0), (60.0, 9.0)])];
        assert!(slabs(&[&a, &far], ALL).is_empty());
    }

    #[test]
    fn nonsense_draws_nothing() {
        let broken = vec![polygon(&[(0.0, f32::NAN), (10.0, 0.0), (10.0, 10.0)]), vec![]];
        assert!(slabs(&[&broken], ALL).is_empty());
        assert!(triangles(&[], 1.0).is_empty());
    }
}
