//! Foils, roses and other flowers.

use super::build::*;
use super::{def, Build, Def, GOLD, LEAF, P, PINK, RED, WHITE};
use crate::charges::Role;
use kurbo::{Affine, BezPath, Point};

const GROUP: &str = "Flowers";

pub const DEFS: &[Def] = &[
    def("cinquefoil", "cinquefoil", GROUP, foil)
        .tags("flower five petals strawberry fraise foil")
        .natural(&[PINK, GOLD])
        .colors(2, "metal", "")
        .points("Petals", 5, 3, 12)
        .inner("Petal width", 0.8, 0.4, 1.0)
        .pierced(true),
    def("quatrefoil", "quatrefoil", GROUP, foil)
        .tags("flower four petals foil gothic")
        .natural(&[PINK, GOLD])
        .colors(2, "metal", "")
        .points("Petals", 4, 3, 12)
        .inner("Petal width", 0.8, 0.4, 1.0)
        .pierced(true),
    def("sexfoil", "sexfoil", GROUP, foil)
        .tags("flower six petals narcissus foil sixfoil")
        .natural(&[WHITE, GOLD])
        .colors(2, "metal", "")
        .points("Petals", 6, 3, 12)
        .inner("Petal width", 0.8, 0.4, 1.0)
        .pierced(true),
    def("trefoil", "trefoil slipped", GROUP, trefoil)
        .plural("trefoils slipped")
        .tags("clover shamrock ireland three leaf")
        .natural(&[LEAF])
        .points("Leaves", 3, 3, 5),
    def("heraldic_rose", "rose barbed and seeded", GROUP, rose)
        .plural("roses barbed and seeded")
        .tags("tudor england lancaster york heraldic flower")
        .natural(&[RED, LEAF, GOLD])
        .colors(3, "vert", "metal")
        .points("Petals", 5, 4, 8)
        .inner("Inner petals", 0.56, 0.0, 0.7),
    def("daisy", "daisy", GROUP, daisy)
        .plural("daisies")
        .tags("marguerite sunflower chrysanthemum flower petals")
        .natural(&[WHITE, GOLD])
        .colors(2, "metal", "")
        .points("Petals", 16, 8, 32)
        .inner("Centre", 0.3, 0.12, 0.6),
    def("chrysanthemum", "chrysanthemum", GROUP, chrysanthemum)
        .plural("chrysanthemums")
        .tags("kiku japan imperial seal sixteen petals mon")
        .natural(&[GOLD])
        .points("Petals", 16, 8, 24),
    def("lotus", "lotus flower", GROUP, lotus)
        .tags("water lily india buddhism lily pad")
        .natural(&[PINK, LEAF])
        .colors(2, "vert", "")
        .points("Petals", 9, 5, 13),
];

/// Heart-headed petal from the origin upwards.
fn petal(len: f64, half: f64, notch: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.curve_to((half * 0.24, -len * 0.2), (half * 1.02, -len * 0.38), (half, -len * 0.7));
    p.curve_to((half * 0.98, -len * 0.98), (half * 0.42, -len * 1.06), (0.0, -len * (1.0 - notch)));
    p.curve_to((-half * 0.42, -len * 1.06), (-half * 0.98, -len * 0.98), (-half, -len * 0.7));
    p.curve_to((-half * 1.02, -len * 0.38), (-half * 0.24, -len * 0.2), (0.0, 0.0));
    p.close_path();
    p
}

/// Widest petal that touches its neighbours at 70 % of its length.
fn touching(n: u32, len: f64) -> f64 {
    len * 0.72 * (180.0 / n as f64).to_radians().tan().min(1.05)
}

/// Rim of a petal turned up towards the viewer.
fn rolled(len: f64, half: f64, notch: f64) -> BezPath {
    let outer = petal(len * 0.95, half * 0.9, notch);
    let inner = Affine::translate((0.0, len * 0.02)) * petal(len * 0.86, half * 0.78, notch * 0.8);
    cut(&outer, &inner)
}

fn foil(b: &mut Build, p: &P) {
    let half = touching(p.n, 500.0) * (0.35 + 0.65 * p.inner);
    let body = around(p.n).fold(BezPath::new(), |acc, a| join(&acc, &turn(&petal(500.0, half, 0.05), a)));
    let core = if p.pierced { 78.0 } else { 0.0 };
    let open = if p.pierced { cut(&body, &circle(Point::ORIGIN, core)) } else { body };
    b.main(&open);
    for a in around(p.n) {
        b.plane(&cut(&turn(&rolled(500.0, half, 0.05), a), &circle(Point::ORIGIN, 150.0)), heading(a));
        for s in [-1.0, 0.0, 1.0] {
            let vein = sample(6, |t| polar(150.0 + (180.0 - 30.0 * f64::abs(s)) * t, a + s * (9.0 + 4.0 * t)));
            b.fill(&swell(&vein, |t| 5.0 * (1.0 - t) + 0.6), Role::Line);
        }
    }
    if !p.pierced {
        b.second(&circle(Point::ORIGIN, 92.0));
        seeds(b, 92.0);
    }
}

fn seeds(b: &mut Build, r: f64) {
    for (n, k) in [(1, 0.0), (6, 0.42), (12, 0.76)] {
        for a in around(n) {
            b.fill(&circle(polar(r * k, a), r * 0.1), Role::Line);
        }
    }
}

fn trefoil(b: &mut Build, p: &P) {
    let stem = sample(16, |t| pt(150.0 * t * t, 480.0 * t));
    b.main(&swell(&stem, |t| 15.0 + 20.0 * t.powi(3)));
    let step = if p.n == 3 { 94.0 } else { 360.0 / p.n as f64 };
    let mid = (p.n as f64 - 1.0) / 2.0;
    let half = touching(p.n, 330.0).min(205.0) * 1.04;
    let turned = if p.n == 4 { 0.0 } else { step * mid };
    for i in 0..p.n {
        let a = i as f64 * step - turned;
        let l = turn(&petal(390.0, half, 0.09), a);
        b.fill(&l, Role::Main);
        b.plane(&common(&l, &half_plane(a, false)), heading(a - 90.0));
        b.plane(&common(&l, &half_plane(a, true)), heading(a + 90.0));
        for s in [-1.0, 1.0] {
            for k in 0..3 {
                let from = 120.0 + 70.0 * k as f64;
                let vein = sample(5, |t| polar(from + 60.0 * t, a) + heading(a + 90.0) * (s * 95.0 * t));
                b.fill(&swell(&vein, |t| 3.6 * (1.0 - t) + 0.4), Role::Line);
            }
        }
        b.edge(&l);
    }
}

/// One ring of overlapping rose petals.
fn rose_ring(b: &mut Build, n: u32, len: f64, from: f64) {
    let half = touching(n, len) * 1.06;
    for a in around(n) {
        let q = turn(&petal(len, half, 0.07), a + from);
        b.fill(&q, Role::Main);
        b.plane(&turn(&rolled(len, half, 0.07), a + from), heading(a + from));
        for s in [-1.0, 1.0] {
            let fold = sample(8, |t| polar(len * (0.4 + 0.42 * t), a + from + s * (6.0 + 9.0 * t)));
            b.fill(&swell(&fold, |t| len * 0.012 * (1.0 - t) + 0.5), Role::Line);
        }
        b.edge(&q);
    }
}

fn rose(b: &mut Build, p: &P) {
    let pitch = 360.0 / p.n as f64;
    // Barbs show between the petals.
    for a in around(p.n) {
        let l = turn(&leaf(500.0, 78.0), a + pitch / 2.0);
        b.second(&l);
        b.plane(&common(&l, &half_plane(a + pitch / 2.0, true)), heading(a + pitch / 2.0 + 90.0));
        b.fill(&swell(&sample(6, |t| polar(330.0 + 150.0 * t, a + pitch / 2.0)), |t| 4.5 * (1.0 - t)), Role::Line);
    }
    rose_ring(b, p.n, 470.0, 0.0);
    if p.inner > 0.3 {
        rose_ring(b, p.n, 470.0 * p.inner, pitch / 2.0);
    }
    let r = if p.inner > 0.3 { 82.0 } else { 118.0 };
    b.third(&circle(Point::ORIGIN, r));
    seeds(b, r);
}

fn daisy(b: &mut Build, p: &P) {
    let core = 500.0 * p.inner;
    let half = 390.0 * (180.0 / p.n as f64).to_radians().tan();
    let ray = |b: &mut Build, a: f64, len: f64| {
        let mut q = BezPath::new();
        q.move_to((-half * 0.3, 0.0));
        q.curve_to((-half * 0.5, -len * 0.4), (-half * 1.15, -len * 0.7), (-half * 0.72, -len * 0.92));
        q.curve_to((-half * 0.5, -len * 1.01), (-half * 0.14, -len * 1.01), (0.0, -len * 0.965));
        q.curve_to((half * 0.14, -len * 1.01), (half * 0.5, -len * 1.01), (half * 0.72, -len * 0.92));
        q.curve_to((half * 1.15, -len * 0.7), (half * 0.5, -len * 0.4), (half * 0.3, 0.0));
        q.close_path();
        let q = turn(&q, a);
        b.main(&q);
        b.plane(&common(&q, &half_plane(a, true)), heading(a + 90.0));
        b.fill(&swell(&sample(5, |t| polar(core + (len * 0.86 - core) * t, a)), |t| 3.4 * (1.0 - t) + 0.4), Role::Line);
    };
    for a in around(p.n) {
        ray(b, a + 180.0 / p.n as f64, 500.0);
    }
    for a in around(p.n) {
        ray(b, a, 455.0);
    }
    b.second(&circle(Point::ORIGIN, core));
    // Seeds follow the golden angle.
    let count = 60;
    for i in 1..count {
        let k = (i as f64 / count as f64).sqrt();
        b.fill(&circle(polar(core * 0.92 * k, i as f64 * 137.508), core * 0.042), Role::Line);
    }
}

fn chrysanthemum(b: &mut Build, p: &P) {
    let half = |r: f64| r * (180.0 / p.n as f64).to_radians().tan();
    let r = 500.0 / (1.0 + half(1.0));
    let ray = |a: f64| {
        let w = half(r);
        let mut q = BezPath::new();
        q.move_to((0.0, 0.0));
        q.line_to((w, -r));
        q.curve_to((w, -r - w * 1.33), (-w, -r - w * 1.33), (-w, -r));
        q.close_path();
        turn(&q, a)
    };
    for a in around(p.n) {
        b.main(&ray(a + 180.0 / p.n as f64));
    }
    for a in around(p.n) {
        let q = Affine::scale(0.93) * ray(a);
        b.fill(&q, Role::Main);
        b.plane(&common(&q, &half_plane(a, false)), heading(a - 90.0));
        b.plane(&common(&q, &half_plane(a, true)), heading(a + 90.0));
        b.edge(&q);
    }
    b.main(&circle(Point::ORIGIN, 74.0));
}

fn lotus(b: &mut Build, p: &P) {
    let base = pt(0.0, 260.0);
    let put = |b: &mut Build, a: f64, len: f64, half: f64| {
        let q = turn(&leaf(len, half), a);
        let tilt = |s: &BezPath| moved(s, base);
        b.fill(&tilt(&q), Role::Main);
        b.plane(&tilt(&common(&q, &half_plane(a, false))), heading(a - 80.0));
        b.plane(&tilt(&common(&q, &half_plane(a, true))), heading(a + 80.0));
        for s in [-0.45, 0.0, 0.45] {
            let vein = sample(8, |t| base + heading(a) * (len * (0.12 + 0.62 * t)) + heading(a + 90.0) * (s * half * (t * 2.6).sin()));
            b.fill(&swell(&vein, |t| 3.4 * (1.0 - t) + 0.4), Role::Line);
        }
        b.edge(&tilt(&q));
    };
    let pad = Affine::translate((0.0, 262.0)) * path("M-470 0C-330 -46 330 -46 470 0C330 74 120 92 0 92C-120 92 -330 74 -470 0Z");
    b.second(&pad);
    let n = p.n as i32;
    let (back, front) = (n / 2 * 2, n / 2);
    let fan = 156.0;
    let mut row = |count: i32, spread: f64, len: f64, half: f64| {
        let mut order: Vec<i32> = (0..=count).collect();
        // Outermost petals first, the middle one in front.
        order.sort_by_key(|i| -(2 * i - count).abs());
        for i in order {
            let k = (2 * i - count) as f64 / count as f64;
            put(b, k * spread / 2.0, len * (1.0 - 0.2 * k * k), half);
        }
    };
    row(back, fan, 640.0, 900.0 / back as f64);
    row(front, fan * 0.62, 500.0, 520.0 / front as f64 + 20.0);
}
