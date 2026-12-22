//! Wreaths, branches and chains that frame a composition.

use super::build::*;
use super::{def, Build, Def, GOLD, LEAF, P, RED};
use crate::charges::Role;
use kurbo::{Affine, BezPath, Point, RoundedRect, Shape as _};

const TREES: &str = "Trees and plants";

pub const DEFS: &[Def] = &[
    def("wreath_laurel", "laurel wreath", TREES, |b, p| wreath(b, p, Leaf::Laurel))
        .tags("victory garland united nations branches frame olive")
        .natural(&[LEAF, RED])
        .colors(2, "gules", "")
        .points("Leaves", 11, 5, 20)
        .inner("Opening", 0.16, 0.02, 0.9),
    def("wreath_olive", "olive wreath", TREES, |b, p| wreath(b, p, Leaf::Olive))
        .tags("peace garland united nations branches frame")
        .natural(&[LEAF, RED])
        .colors(2, "gules", "")
        .points("Leaves", 12, 5, 20)
        .inner("Opening", 0.3, 0.02, 0.9),
    def("wreath_oak", "oak wreath", TREES, |b, p| wreath(b, p, Leaf::Oak))
        .tags("civic crown garland branches acorn frame")
        .natural(&[LEAF, RED])
        .colors(2, "gules", "")
        .points("Leaves", 8, 4, 14)
        .inner("Opening", 0.14, 0.02, 0.9),
    def("wreath_wheat", "wheat wreath", TREES, |b, p| wreath(b, p, Leaf::Wheat))
        .tags("ears corn harvest soviet emblem garland frame grain")
        .natural(&[GOLD, RED])
        .colors(2, "gules", "")
        .points("Grains", 15, 6, 24)
        .inner("Opening", 0.24, 0.02, 0.9),
    def("sprig", "laurel sprig", TREES, sprig)
        .tags("branch olive twig leaves")
        .natural(&[LEAF, RED])
        .colors(2, "gules", "")
        .points("Leaf pairs", 6, 2, 12),
    def("chain_ring", "chain in annulo", "Geometric", chain)
        .plural("chains in annulo")
        .tags("links ring slavery unity circle iron")
        .natural(&[super::STEEL])
        .points("Links", 14, 8, 32),
    def("wreath_thorns", "crown of thorns", "Faith", thorns)
        .plural("crowns of thorns")
        .tags("passion christ jesus wreath")
        .natural(&[super::WOOD])
        .points("Thorns", 16, 8, 32),
];

#[derive(Clone, Copy, PartialEq)]
enum Leaf {
    Laurel,
    Olive,
    Oak,
    Wheat,
}

fn oak_leaf(len: f64, half: f64) -> BezPath {
    let edge = [(0.0, 0.0), (0.24, 0.1), (0.62, 0.2), (0.4, 0.31), (0.98, 0.42), (0.52, 0.54), (0.92, 0.68), (0.44, 0.78), (0.5, 0.92), (0.0, 1.0)];
    let mut pts: Vec<Point> = edge.iter().map(|&(x, y)| pt(x * half, -y * len)).collect();
    pts.extend(edge[1..edge.len() - 1].iter().rev().map(|&(x, y)| pt(-x * half, -y * len)));
    smooth(&pts, true)
}

/// A leaf with its midrib and two planes, its base at `at`, pointing `deg`.
fn put_leaf(b: &mut Build, kind: Leaf, at: Point, deg: f64, len: f64) {
    let shape = match kind {
        Leaf::Laurel => leaf(len, len * 0.17),
        Leaf::Olive => leaf(len, len * 0.115),
        Leaf::Oak => oak_leaf(len, len * 0.34),
        Leaf::Wheat => leaf(len, len * 0.2),
    };
    let q = turn(&shape, deg);
    b.fill(&moved(&q, at), Role::Main);
    b.plane(&moved(&common(&q, &half_plane(deg, false)), at), heading(deg - 90.0));
    b.plane(&moved(&common(&q, &half_plane(deg, true)), at), heading(deg + 90.0));
    let rib = sample(5, |t| at + heading(deg) * (len * 0.84 * t));
    b.fill(&swell(&rib, |t| len * 0.014 * (1.0 - t) + 0.4), Role::Line);
    if kind == Leaf::Oak {
        for (y, s) in [(0.24, 1.0), (0.24, -1.0), (0.46, 1.0), (0.46, -1.0)] {
            let vein = sample(4, |t| at + heading(deg) * (len * (y + 0.17 * t)) + heading(deg + 90.0) * (s * len * 0.2 * t));
            b.fill(&swell(&vein, |t| len * 0.01 * (1.0 - t) + 0.3), Role::Line);
        }
    }
    b.edge(&moved(&q, at));
}

/// One branch of a wreath, rising on the right from the bottom; `s` mirrors it to the left.
fn branch(b: &mut Build, p: &P, kind: Leaf, s: f64) {
    let r = match kind {
        Leaf::Oak => 372.0,
        Leaf::Wheat => 398.0,
        _ => 390.0,
    };
    let (from, to) = (188.0, 180.0 * p.inner.max(0.02) * 0.62 + 8.0);
    let spot = |t: f64| {
        let q = polar(r, from + (to - from) * t);
        pt(q.x * s, q.y)
    };
    let along = |t: f64| (from + (to - from) * t - 90.0) * s;
    b.main(&swell(&sample(40, |t| spot(-0.05 + 1.0 * t)), |t| 11.0 * (1.0 - 0.75 * t)));
    let n = p.n as usize;
    let gap = r * (from - to).to_radians() / n as f64;
    let len = match kind {
        Leaf::Wheat => gap * 1.6,
        Leaf::Oak => gap * 1.5,
        Leaf::Laurel => gap * 1.72,
        Leaf::Olive => gap * 2.0,
    }
    .clamp(46.0, 190.0);
    for i in 0..n {
        let t = 0.07 + 0.9 * i as f64 / n as f64;
        let (at, dir) = (spot(t), along(t));
        let len = len * (1.0 - 0.3 * t.powi(3));
        let lean = match kind {
            Leaf::Wheat => 24.0,
            Leaf::Oak => 46.0,
            _ => 34.0,
        };
        if kind == Leaf::Wheat {
            for side in [-1.0, 1.0] {
                let tip = at + heading(dir + lean * side) * len * 0.95;
                b.fill(&swell(&sample(6, |u| tip + heading(dir + (lean - 14.0 * u) * side) * (len * 0.85 * u)), |u| 3.6 * (1.0 - u) + 0.6), Role::Main);
            }
        }
        put_leaf(b, kind, at, dir + lean, len);
        put_leaf(b, kind, at, dir - lean, len);
        if kind != Leaf::Wheat && i % 2 == 1 && kind != Leaf::Oak {
            let berry = at + heading(dir + 78.0 * if i % 4 == 1 { 1.0 } else { -1.0 }) * len * 0.34;
            b.second(&circle(berry, len * 0.085));
            b.fill(&circle(berry + heading(-40.0) * len * 0.03, len * 0.025), Role::White);
        }
    }
    put_leaf(b, kind, spot(0.94), along(0.94), len * 0.8);
}

fn wreath(b: &mut Build, p: &P, kind: Leaf) {
    branch(b, p, kind, 1.0);
    branch(b, p, kind, -1.0);
    // Ribbon where the stems cross.
    let tail = path("M-16 0C-60 34 -96 40 -120 104L-84 92L-66 126C-50 74 -14 50 18 14Z");
    let knot = path("M-30 -26C-10 -34 10 -34 30 -26C36 -8 36 8 30 26C10 34 -10 34 -30 26C-36 8 -36 -8 -30 -26Z");
    let at = pt(0.0, if kind == Leaf::Oak { 376.0 } else { 392.0 });
    for t in [tail.clone(), mirror(&tail)] {
        b.second(&moved(&t, at));
    }
    b.second(&moved(&knot, at));
    b.fill(&moved(&path("M-14 -24C-8 -8 -8 8 -14 24L-9 24C-3 8 -3 -8 -9 -24Z"), at), Role::Line);
}

fn sprig(b: &mut Build, p: &P) {
    let spine = |t: f64| pt(70.0 * (t * 2.4).sin() - 30.0, 480.0 - 860.0 * t);
    b.main(&swell(&sample(30, spine), |t| 13.0 * (1.0 - 0.8 * t)));
    let gap = 760.0 / p.n as f64;
    let len = (gap * 1.75).clamp(120.0, 300.0);
    let angle = |t: f64| {
        let d = spine(t + 0.01) - spine(t);
        d.x.atan2(-d.y).to_degrees()
    };
    for i in 0..p.n {
        let t = 0.16 + 0.78 * i as f64 / p.n as f64;
        for s in [-1.0, 1.0] {
            let u = t + 0.03 * s;
            put_leaf(b, Leaf::Laurel, spine(u), angle(u) + s * 44.0, len * (1.0 - 0.3 * t));
        }
        if i % 2 == 1 {
            let at = spine(t - 0.03) + heading(angle(t) + 88.0) * 46.0;
            b.second(&circle(at, 17.0));
        }
    }
    put_leaf(b, Leaf::Laurel, spine(0.97), angle(0.97), len * 0.8);
}

/// Links seen alternately from the front and from the side.
fn chain(b: &mut Build, p: &P) {
    let n = p.n / 2 * 2;
    let r = 440.0;
    let pitch = 2.0 * r * (180.0 / n as f64).to_radians().sin();
    let (half, wide) = (pitch * 0.74, (pitch * 0.46).min(76.0));
    let bar = wide * 0.36;
    let stadium = |h: f64, w: f64| RoundedRect::new(-h, -w, h, w, w).to_path(0.05);
    for (i, a) in around(n).enumerate() {
        if i % 2 == 0 {
            let mut link = stadium(half, wide);
            link.extend(stadium(half - bar, wide - bar).reverse_subpaths());
            b.main(&place(&link, a, r));
        }
    }
    for (i, a) in around(n).enumerate() {
        if i % 2 == 1 {
            let link = place(&stadium(half * 0.98, bar * 0.62), a, r);
            b.main(&link);
            b.fill(&place(&stadium(half * 0.62, bar * 0.12), a, r + bar * 0.2), Role::Light);
        }
    }
}

/// Puts something drawn around the origin on a circle, its top facing outwards.
fn place(p: &BezPath, deg: f64, r: f64) -> BezPath {
    Affine::rotate(deg.to_radians()) * Affine::translate((0.0, -r)) * p.clone()
}

fn thorns(b: &mut Build, p: &P) {
    let strand = |phase: f64| closed(240, |t| polar(372.0 + 34.0 * (t * 6.0 + phase).sin(), t.to_degrees()));
    for (i, a) in around(p.n).enumerate() {
        let out = i % 3 != 2;
        let base = polar(if out { 392.0 } else { 350.0 }, a);
        let dir = a + if out { 34.0 } else { 146.0 };
        let mut spike = BezPath::new();
        spike.move_to((-20.0, 0.0));
        spike.quad_to((-6.0, -46.0), (10.0, -122.0));
        spike.quad_to((12.0, -40.0), (24.0, 0.0));
        spike.close_path();
        b.main(&moved(&turn(&spike, dir), base));
    }
    let third = std::f64::consts::TAU / 3.0;
    weave(b, &[strand(0.0), strand(third), strand(2.0 * third)], 15.0, Role::Main);
}
