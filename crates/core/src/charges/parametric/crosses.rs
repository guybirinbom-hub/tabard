//! Crosses. An arm is described once, pointing up, and turned four times.

use super::build::*;
use super::{def, Build, Def, GOLD, P, RED};
use crate::geom::polygon;
use kurbo::{BezPath, Point, Vec2};

const GROUP: &str = "Crosses";

pub const DEFS: &[Def] = &[
    def("cross_couped", "cross couped", GROUP, couped)
        .plural("crosses couped")
        .tags("greek humetty swiss switzerland red cross plus")
        .natural(&[RED])
        .inner("Width", 0.32, 0.08, 0.8),
    def("cross_paty", "cross paty", GROUP, paty)
        .plural("crosses paty")
        .tags("pattee patty formy iron teutonic german order")
        .inner("Waist", 0.13, 0.04, 0.4),
    def("cross_maltese", "Maltese cross", GROUP, maltese)
        .plural("Maltese crosses")
        .tags("malta hospitaller st john eight points amalfi knights")
        .natural(&[RED]),
    def("cross_potent", "cross potent", GROUP, potent)
        .plural("crosses potent")
        .tags("crutch teutonic austria")
        .inner("Width", 0.15, 0.06, 0.3),
    def("cross_latin", "Latin cross", GROUP, latin)
        .plural("Latin crosses")
        .tags("christian passion church long")
        .natural(&[GOLD])
        .inner("Width", 0.17, 0.06, 0.34),
    def("saltire", "saltire couped", GROUP, saltire)
        .plural("saltires couped")
        .tags("andrew scotland x diagonal cross")
        .inner("Width", 0.26, 0.08, 0.6),
    def("cross_pointed", "cross pointed", GROUP, pointed)
        .plural("crosses pointed")
        .tags("star four rays urdy urdee")
        .inner("Width", 0.2, 0.06, 0.4),
    def("cross_flared", "cross flared", GROUP, flared)
        .plural("crosses flared")
        .tags("concave rounded ends portugal order of christ")
        .natural(&[RED])
        .inner("Waist", 0.16, 0.05, 0.36),
    def("cross_fimbriated", "cross paty fimbriated", GROUP, fimbriated)
        .plural("crosses paty fimbriated")
        .tags("iron cross edged bordered medal")
        .natural(&[super::BLACK, super::SILVER])
        .colors(2, "argent", "")
        .inner("Waist", 0.14, 0.05, 0.36),
];

/// Two sloping sides of an arm whose right edge runs through `edge` (from the inside out), with
/// ridge from the centre to `top`.
fn arm(edge: &BezPath, top: f64) -> [(BezPath, Vec2); 2] {
    let mut right = BezPath::new();
    right.move_to(Point::ORIGIN);
    for el in edge.elements() {
        match *el {
            kurbo::PathEl::MoveTo(p) => right.line_to(p),
            e => right.push(e),
        }
    }
    right.line_to((0.0, -top));
    right.close_path();
    [(mirror(&right), Vec2::new(-1.0, 0.0)), (right, Vec2::new(1.0, 0.0))]
}

/// Four arms from one description.
fn four(b: &mut Build, planes: &[(BezPath, Vec2)], turned: f64) {
    let all: Vec<(BezPath, Vec2)> = around(4)
        .flat_map(|a| planes.iter().map(move |(p, n)| (turn(p, a + turned), rotate(*n, a + turned))))
        .collect();
    let body = all.iter().fold(BezPath::new(), |acc, (p, _)| join(&acc, p));
    b.carved(&body, &all);
}

fn rotate(v: Vec2, deg: f64) -> Vec2 {
    (kurbo::Affine::rotate(deg.to_radians()) * v.to_point()).to_vec2()
}

/// Straight arm of half width `w` with a sloping end.
fn block_arm(w: f64, len: f64) -> Vec<(BezPath, Vec2)> {
    let mut planes = vec![];
    for s in [-1.0, 1.0] {
        planes.push((polygon(&[Point::ORIGIN, pt(s * w, -w), pt(s * w, -len), pt(0.0, -len + w)]), Vec2::new(s, 0.0)));
    }
    planes.push((polygon(&[pt(-w, -len), pt(w, -len), pt(0.0, -len + w)]), Vec2::new(0.0, -1.0)));
    planes
}

fn couped(b: &mut Build, p: &P) {
    four(b, &block_arm(500.0 * p.inner * 0.5, 500.0), 0.0);
}

fn saltire(b: &mut Build, p: &P) {
    four(b, &block_arm(500.0 * p.inner * 0.5, 640.0), 45.0);
}

fn latin(b: &mut Build, p: &P) {
    let w = 500.0 * p.inner * 0.62;
    let mut planes = vec![];
    for (a, len) in [(0.0, 270.0), (90.0, 300.0), (180.0, 730.0), (270.0, 300.0)] {
        planes.extend(block_arm(w, len).into_iter().map(|(q, n)| (turn(&q, a), rotate(n, a))));
    }
    let body = planes.iter().fold(BezPath::new(), |acc, (q, _)| join(&acc, q));
    b.carved(&body, &planes);
}

fn paty_edge(waist: f64) -> BezPath {
    let w = 500.0 * waist;
    let mut e = BezPath::new();
    e.move_to((w * 0.8, -w * 0.8));
    e.curve_to((w * 0.95, -220.0), (150.0, -390.0), (318.0, -500.0));
    e
}

fn paty(b: &mut Build, p: &P) {
    four(b, &arm(&paty_edge(p.inner), 500.0), 0.0);
}

fn fimbriated(b: &mut Build, p: &P) {
    let planes = arm(&paty_edge(p.inner), 500.0);
    let body = around(4).fold(BezPath::new(), |acc, a| planes.iter().fold(acc, |acc, (q, _)| join(&acc, &turn(q, a))));
    b.second(&body);
    let inner = crate::geom::inset(&body, 34.0);
    b.main(&inner);
    b.line(&crate::geom::inset(&body, 17.0), 2.4);
}

fn flared(b: &mut Build, p: &P) {
    let w = 500.0 * p.inner;
    let mut e = BezPath::new();
    e.move_to((w * 0.7, -w * 0.7));
    e.curve_to((w * 0.8, -260.0), (w * 0.95, -420.0), (w * 1.75, -488.0));
    e.quad_to((w * 0.7, -462.0), (0.0, -462.0));
    four(b, &arm(&e, 462.0), 0.0);
}

fn maltese(b: &mut Build, _: &P) {
    let mut e = BezPath::new();
    e.move_to((0.0, 0.0));
    e.quad_to((74.0, -300.0), (252.0, -500.0));
    e.quad_to((110.0, -436.0), (0.0, -368.0));
    four(b, &arm(&e, 368.0), 0.0);
}

fn potent(b: &mut Build, p: &P) {
    let w = 500.0 * p.inner * 0.62;
    let bar = 250.0;
    let mut planes = vec![];
    for s in [-1.0, 1.0] {
        planes.push((polygon(&[Point::ORIGIN, pt(s * w, -w), pt(s * w, -500.0 + 2.0 * w), pt(0.0, -500.0 + w)]), Vec2::new(s, 0.0)));
        // Under side and end of the crutch.
        planes.push((polygon(&[pt(s * w, -500.0 + 2.0 * w), pt(s * bar, -500.0 + 2.0 * w), pt(s * (bar - w), -500.0 + w), pt(0.0, -500.0 + w)]), Vec2::new(0.0, 1.0)));
        planes.push((polygon(&[pt(s * bar, -500.0), pt(s * bar, -500.0 + 2.0 * w), pt(s * (bar - w), -500.0 + w)]), Vec2::new(s, 0.0)));
    }
    planes.push((polygon(&[pt(-bar, -500.0), pt(bar, -500.0), pt(bar - w, -500.0 + w), pt(w - bar, -500.0 + w)]), Vec2::new(0.0, -1.0)));
    four(b, &planes, 0.0);
}

fn pointed(b: &mut Build, p: &P) {
    let w = 500.0 * p.inner;
    let mut e = BezPath::new();
    e.move_to((w * 0.62, -w * 0.62));
    e.quad_to((w * 0.72, -330.0), (w, -360.0));
    e.quad_to((w * 0.34, -400.0), (0.0, -500.0));
    four(b, &arm(&e, 500.0), 0.0);
}
