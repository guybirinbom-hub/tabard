//! Mantling: the slashed cloth that flows from the helm. Built from fronds grown along spines that
//! follow the actual field, so it frames a lozenge as well as a wide flag.

use super::art::*;
use super::curve::*;
use crate::geom::Geom;
use crate::model::Mantling;
use crate::util::Info;
use kurbo::{Affine, BezPath, Point};

pub const MANTLINGS: &[Info] = &[
    Info::new("acanthus", "Acanthus", "Foliate"),
    Info::new("baroque", "Baroque volutes", "Foliate"),
    Info::new("feathered", "Feathered", "Foliate"),
    Info::new("slashed", "Slashed", "Medieval"),
    Info::new("cape", "Simple cape", "Medieval"),
    Info::new("tasselled", "Tasselled cape", "Medieval"),
    Info::new("ribbons", "Ribbons", "Medieval"),
    Info::new("modern", "Modern", "Modern"),
];

/// Where the mantling starts and how much room it has.
pub struct Room<'a> {
    pub geom: &'a Geom,
    /// Middle of the torse.
    pub root: Point,
    /// Half the width of the torse.
    pub half: f64,
    /// How far down the field's side it may reach, 0..1 of the field's height.
    pub drop: f64,
}

/// Shape of a lock of cloth in strip coordinates: it starts as a point, swells and ends in a
/// curled-over tip. The edge on the left of travel turns over and shows the lining.
struct Cut {
    body: &'static str,
    turn: &'static str,
    /// Creases on the turned-over edge: x and y where each cut is.
    notches: &'static [(f64, f64)],
}

const SMOOTH: Cut = Cut {
    body: "M0 0C.1 -.3 .3 -1 .6 -1C.8 -1 .97 -.75 1 -.2C1.02 .22 .93 .42 .84 .36C.78 .3 .82 .1 .74 .06C.6 0 .4 .5 .25 .42C.12 .36 .05 .12 0 0Z",
    turn: "M.2 -.58C.3 -.95 .45 -1.12 .62 -1.12C.84 -1.12 1 -.8 1.03 -.2C1.05 .24 .93 .46 .83 .38C.9 .3 .93 .1 .88 -.12C.8 -.5 .6 -.62 .2 -.58Z",
    notches: &[],
};

const LOBED: Cut = Cut {
    body: "M0 0C.1 -.35 .3 -1 .6 -1C.8 -1 .95 -.75 .98 -.2C1.0 .2 .93 .5 .82 .42C.76 .34 .84 .16 .74 .1C.66 .05 .62 .1 .58 .2C.6 .42 .5 .62 .42 .52C.38 .46 .43 .36 .4 .3C.3 .34 .28 .55 .18 .46C.08 .36 .04 .12 0 0Z",
    turn: "M.12 -.36C.13 -.78 .22 -1.12 .36 -1.14C.45 -1.15 .47 -1 .43 -.84C.46 -1.18 .56 -1.42 .69 -1.34C.79 -1.26 .77 -1.02 .71 -.86C.79 -1.14 .92 -1.2 .99 -1C1.05 -.8 1 -.58 .92 -.46C1.03 -.54 1.09 -.32 1.07 -.04C1.04 .34 .92 .52 .82 .42C.89 .32 .91 .12 .87 -.1C.79 -.46 .55 -.52 .12 -.36Z",
    notches: &[(0.43, -0.84), (0.71, -0.86), (0.92, -0.46)],
};

fn lock(a: &mut Art, s: &Spine, w: f64, cut: &Cut, front: &Mat, back: &Mat) {
    let body = s.warp(&pd(cut.body), w);
    a.fill(&body, front, LIT);
    a.inside(&body, |a| {
        a.tint(&s.warp(&pd("M0 .1C.2 .3 .4 0 .62 -.1C.75 -.14 .84 .1 .8 .5L0 .8Z"), w), front, -0.42);
        a.tint(&s.warp(&pd("M.16 -.4C.4 -.62 .7 -.5 .9 -.1L.8 0C.7 -.3 .45 -.42 .16 -.3Z"), w), front, -0.5);
        a.tint(&s.warp(&sliver((0.08, -0.12), (0.3, -0.3), (0.55, -0.3), (0.78, -0.05), 0.2), w), front, 0.42);
        a.ink(&s.warp(&sliver((0.04, 0.04), (0.25, 0.1), (0.45, -0.02), (0.66, -0.06), 0.05), w), front);
        a.ink(&s.warp(&sliver((0.14, -0.2), (0.3, -0.36), (0.5, -0.38), (0.72, -0.2), 0.04), w), front);
    });
    let turn = s.warp(&pd(cut.turn), w);
    a.fill(&turn, back, LIT);
    a.inside(&turn, |a| {
        a.tint(&s.warp(&pd("M.1 -.3C.55 -.62 .8 -.5 .88 -.12L.83 .38L1 .3C1 -.4 .85 -.74 .6 -.76C.4 -.76 .2 -.6 .1 -.3Z"), w), back, -0.34);
        if cut.notches.is_empty() {
            a.ink(&s.warp(&sliver((0.42, -0.72), (0.6, -0.86), (0.8, -0.72), (0.9, -0.38), 0.045), w), back);
        }
        for &(x, y) in cut.notches {
            let end = (x - 0.24, y * 0.72 + 0.12);
            a.tint(&s.warp(&sliver((x + 0.01, y * 1.04), (x - 0.03, y * 0.92), (x - 0.12, y * 0.84), end, 0.22), w), back, -0.4);
            a.ink(&s.warp(&sliver((x + 0.01, y * 1.04), (x - 0.03, y * 0.9), (x - 0.12, y * 0.82), end, 0.05), w), back);
        }
    });
}

/// How a scroll grows.
struct Growth {
    cut: &'static Cut,
    /// Locks per scroll.
    locks: usize,
    /// Length of the first lock relative to the scroll.
    reach: f64,
    /// Angle between stem and lock.
    spread: f64,
    /// Final curl of each lock, degrees per length.
    curl: f64,
    /// Every n-th lock shows its lining outside; 0 = never.
    swap: usize,
}

/// A scrolling stem that puts out locks alternately left and right, ending in a volute.
fn scroll(a: &mut Art, s: &Spine, w: f64, first: f64, gr: &Growth, front: &Mat, back: &Mat) {
    let n = gr.locks;
    // From the tip back to the root, so that each lock grows out of the one before it.
    for i in (0..n).rev() {
        let f = i as f64 / n as f64;
        let at = 0.02 + 0.76 * f;
        let side = if i % 2 == 0 { first } else { -first };
        let size = 1.0 - 0.42 * f;
        let len = s.len * gr.reach * size;
        let (front, back) = if gr.swap > 0 && i % gr.swap == gr.swap - 1 { (back, front) } else { (front, back) };
        if i == n - 1 {
            // The stem's own end.
            let tip = Spine::grow(s.point(at + 0.02), s.heading(at) - side * 6.0, len * 1.25, &[-side * 20.0, -side * 60.0, -side * gr.curl]);
            lock(a, &tip, -w * size * side, gr.cut, back, front);
        }
        let spine = Spine::grow(s.point(at), s.heading(at) + side * gr.spread, len, &[side * 20.0, side * 60.0, side * gr.curl]);
        lock(a, &spine, w * size * side, gr.cut, front, back);
    }
}

/// Long lappet with a dagged edge.
fn lappet(a: &mut Art, s: &Spine, w: f64, m: &Mat) {
    const EDGE: &str = "M0 -.62C.06 -.8 .13 -1.12 .18 -1.08C.22 -1.02 .2 -.76 .24 -.66C.29 -.84 .36 -1.1 .41 -1.04C.45 -.96 .42 -.72 .46 -.62C.51 -.78 .58 -1 .63 -.92C.67 -.84 .64 -.6 .68 -.5C.73 -.62 .8 -.78 .84 -.68C.87 -.6 .85 -.42 .88 -.32C.93 -.3 .98 -.16 1.02 .04";
    let upper = pd(EDGE);
    let lower = Affine::new([1.0, 0.0, 0.0, -1.0, -0.035, 0.0]) * pd(EDGE);
    let body = s.warp(&join(upper, lower.reverse_subpaths()), w);
    a.fill(&body, m, LIT);
    a.inside(&body, |a| {
        a.tint(&s.warp(&pd("M0 .1C.3 .3 .6 -.1 1 .1L1 1.2L0 1.2Z"), w), m, -0.42);
        a.tint(&s.warp(&sliver((0.05, -0.34), (0.3, -0.62), (0.6, -0.5), (0.86, -0.12), 0.24), w), m, 0.42);
    });
    let mut veins = sliver((0.0, 0.02), (0.3, 0.16), (0.6, -0.12), (0.95, 0.04), 0.07);
    for (x, y) in [(0.2, 0.7), (0.43, 0.66), (0.65, 0.54), (0.2, -0.7), (0.43, -0.66), (0.65, -0.54)] {
        veins.extend(sliver((x, y), (x - 0.05, y * 0.8), (x - 0.12, y * 0.45), (x - 0.18, y * 0.16), 0.05).iter());
    }
    a.ink(&s.warp(&veins, w), m);
}

/// Ribbon that twists as it goes, showing its two sides in turn.
fn streamer(a: &mut Art, s: &Spine, w: f64, twists: f64, phase: f64, front: &Mat, back: &Mat) {
    let turn = |u: f64| (std::f64::consts::PI * (u * twists + phase)).cos();
    let width = |u: f64| w * (0.10 + 0.90 * turn(u).abs().powf(0.55));
    let mut cuts = vec![0.0];
    cuts.extend((0..=(twists as i32 + 1)).map(|i| (i as f64 + 0.5 - phase) / twists).filter(|u| *u > 0.02 && *u < 0.98));
    cuts.push(1.0);
    for pair in cuts.windows(2).rev() {
        let (u0, u1) = (pair[0], pair[1]);
        let last = u1 >= 1.0;
        let m = if turn((u0 + u1) / 2.0) >= 0.0 { front } else { back };
        let n = 14;
        let side = |sign: f64| -> Vec<Point> { (0..=n).map(|i| u0 + (u1 - u0) * i as f64 / n as f64).map(|u| s.map(u, sign * width(u))).collect() };
        let mut p = smooth(&side(-1.0), false);
        if last {
            // Swallow tail.
            p.line_to(s.map(1.0 - 0.7 * w / s.len, 0.0));
        }
        let back_edge: Vec<Point> = side(1.0).into_iter().rev().collect();
        let p = join(p, smooth(&back_edge, false));
        a.fill(&p, m, LIT);
        a.inside(&p, |a| {
            a.tint(&s.band(u0, u1, w * 0.2, w * 1.2), m, -0.3);
            a.tint(&s.band(u0, u1, -w * 0.62, -w * 0.3), m, 0.35);
            let d = 0.22 * (u1 - u0);
            for (x0, x1, open) in [(u0, u0 + d, u0 > 0.0), (u1, u1 - d, !last)] {
                if open {
                    let v: Vec<Point> = [s.map(x0, -w), s.map(x1, 0.0), s.map(x0, w)].to_vec();
                    a.tint(&crate::geom::polygon(&v), m, -0.5);
                }
            }
        });
    }
}

/// Two clean blades of cloth, one per tincture.
fn swoosh(a: &mut Art, s: &Spine, w: f64, front: &Mat, back: &Mat) {
    for (m, p) in [
        (back, "M0 0C.18 -.9 .6 -1.25 .86 -.72C.98 -.48 1.02 -.1 .92 .36C.86 -.06 .7 -.3 .46 -.22C.26 -.16 .1 .06 0 0Z"),
        (front, "M0 0C.12 -.42 .42 -.72 .66 -.44C.8 -.28 .84 .02 .76 .5C.66 .14 .54 .12 .36 .26C.2 .38 .06 .26 0 0Z"),
    ] {
        let body = s.warp(&pd(p), w);
        a.fill(&body, m, LIT);
        a.inside(&body, |a| a.tint(&s.warp(&pd("M0 .02C.2 -.3 .5 -.62 .74 -.3C.86 -.1 .9 .1 .86 .6L0 .8Z"), w), m, -0.26));
    }
}

/// Outer edge of a cape: from the torse over the field's shoulder and down its side.
fn shoulder(half: f64, top: f64, h: f64, u: f64, r: f64) -> Spine {
    Spine::through(&[
        Point::new(r * 0.5, -0.1 * r),
        Point::new(half * 0.5 + 0.10 * u, top * 0.22),
        Point::new(half + 0.09 * u, top * 0.82),
        Point::new(half + 0.15 * u, top + h * 0.5),
        Point::new(half + 0.17 * u, top + h),
    ])
}

/// Edge of a cape caught up beside the field's shoulder: narrow at the cord, flaring below it.
fn caught(half: f64, top: f64, h: f64, u: f64, r: f64) -> Spine {
    Spine::through(&[
        Point::new(r * 0.5, -0.1 * r),
        Point::new(half * 0.55 + 0.12 * u, top * 0.20),
        Point::new(half + 0.16 * u, top * 0.66),
        Point::new(half + 0.08 * u, top + h * 0.22),
        Point::new(half + 0.15 * u, top + h * 0.55),
        Point::new(half + 0.27 * u, top + h * 0.86),
    ])
}

struct Cape {
    /// Scallops of the hem, 0 for none.
    scallops: usize,
    /// Width of the turned-back edge.
    turn: f64,
    tassels: bool,
}

/// Cape falling behind the field, its edge turned back.
fn cape(a: &mut Art, edge: &Spine, half: f64, u: f64, c: &Cape, front: &Mat, back: &Mat) {
    let foot = edge.point(1.0);
    let inner = half * 0.3;
    let n = c.scallops.max(1);
    // Hem from the outer corner inwards.
    let at = |i: f64| Point::new(foot.x + (inner - foot.x) * i / n as f64, foot.y + 0.10 * u * (std::f64::consts::PI * i / n as f64).sin());
    let mut hem = BezPath::new();
    hem.move_to(foot);
    for i in 0..n {
        let (p, q) = (at(i as f64), at(i as f64 + 1.0));
        let d = 0.075 * u;
        hem.curve_to(Point::new(p.x + 0.1 * (q.x - p.x), p.y + d), Point::new(p.x + 0.8 * (q.x - p.x), p.y + d), q);
    }
    let mut body = edge.path();
    append(&mut body, &hem);
    body.line_to((0.0, edge.point(0.0).y));
    body.close_path();
    let root = edge.point(0.0);
    a.fill(&body, front, LIT);
    a.inside(&body, |a| {
        // Folds follow the edge, closing up towards the torse.
        let folds: Vec<(Point, Point)> = (0..5)
            .map(|i| i as f64 / 5.0)
            .map(|t| (Point::new(root.x * (1.0 - 0.6 * t), root.y), at((t + 0.02) * n as f64) + kurbo::Vec2::new(0.0, 0.05 * u)))
            .collect();
        for v in [0.10, 0.19, 0.29, 0.40] {
            let run: Vec<Point> = (2..=20).map(|i| i as f64 / 20.0).map(|t| edge.map(t, v * u * (0.25 + 0.75 * t))).collect();
            let s = Spine::through(&run);
            a.tint(&s.swell(|t| 0.017 * u * (0.3 + t)), front, -0.42);
            a.tint(&s.moved(Affine::translate((-0.028 * u, 0.0))).swell(|t| 0.010 * u * (0.3 + t)), front, 0.32);
        }
        super::pavilions::folds(a, front, &folds[2..], 0.05 * u);
    });
    if c.turn > 0.0 {
        // The turned-back edge widens and narrows like cloth.
        let w = |t: f64| 0.012 * u + c.turn * u * (std::f64::consts::PI * t).sin().max(0.0) * (1.0 + 0.45 * (t * 9.0).sin());
        let strip: Vec<Point> = (0..=24).rev().map(|i| i as f64 / 24.0).map(|t| edge.map(t, w(t))).collect();
        let turned = join(edge.path(), smooth(&strip, false));
        a.fill(&turned, back, LIT);
        a.inside(&turned, |a| {
            let mid: Vec<Point> = (0..=24).map(|i| i as f64 / 24.0).map(|t| edge.map(t, 0.55 * w(t))).collect();
            a.tint(&join(smooth(&mid, false), smooth(&strip, false)), back, -0.35);
        });
    }
    if c.tassels {
        a.rod(&hem, back, 0.016 * u);
        for i in 0..=n {
            let p = at(i as f64);
            a.bead(p.x, p.y, 0.017 * u, back);
            a.with(Affine::translate(p.to_vec2()) * Affine::scale(u / 1000.0 * 1.1), |a| super::crowns::tassel(a, back));
        }
    } else if c.scallops > 0 {
        a.rod(&hem, back, 0.009 * u);
    }
}

/// Draws the mantling on both sides.
pub fn draw(a: &mut Art, m: &Mantling, room: &Room) {
    let outer = a.cloth(&m.outer);
    let lining = a.cloth(&m.lining);
    let k = super::scale(m.scale);
    let g = room.geom;
    let u = g.unit;
    let half = g.rect.width() / 2.0;
    let top = (g.rect.y0 - room.root.y).max(0.0);
    let r = room.half;
    let h = g.rect.height() * room.drop;
    let root = Point::new(r * 0.3, 0.0);
    // Down the side of the field, and a shorter one rising beside the crest.
    let side = |sway: f64| {
        Spine::through(&[
            root,
            Point::new(half * 0.62, top * 0.18),
            Point::new(half + 0.10 * u, top * 0.75),
            Point::new(half + (0.10 + 0.03 * sway) * u, top + h * 0.45),
            Point::new(half + (0.10 - 0.05 * sway) * u, top + h * 0.8),
            Point::new(half + (0.10 + 0.02 * sway) * u, top + h * 1.15),
        ])
    };
    let up = |heading: f64, len: f64| Spine::grow(root, heading, len * u * k, &[-40.0, 80.0, 220.0]);
    let rise = if room.drop < 0.2 { 0.8 } else { 1.0 };
    a.with(Affine::translate(room.root.to_vec2()), |a| {
        a.twice(|a| match m.kind.as_str() {
            "baroque" => {
                let gr = Growth { cut: &SMOOTH, locks: 8, reach: 0.46, spread: 20.0, curl: 560.0, swap: 3 };
                scroll(a, &side(1.0), 0.13 * u * k, -1.0, &gr, &lining, &outer);
                let gr = Growth { locks: 3, reach: 0.78, ..gr };
                scroll(a, &up(-34.0, 0.62 * rise), 0.105 * u * k, 1.0, &gr, &lining, &outer);
            }
            "feathered" => {
                let s = side(0.6);
                // Inner plumes in the lining's colour, outer ones overlapping like a wing.
                for (n, turn, len, m) in [(7, 34.0, 0.36, &lining), (9, -30.0, 0.50, &outer)] {
                    for i in (0..n).rev() {
                        let t = i as f64 / (n - 1) as f64;
                        let at = 0.02 + 0.84 * t;
                        let sign = f64::signum(turn);
                        let q = Spine::grow(s.point(at), s.heading(at) + turn, len * (1.0 - 0.22 * t) * u * k, &[-sign * 10.0, sign * 30.0, sign * 300.0]);
                        super::crest::plume(a, &q, 0.078 * u * k, m, u / 1000.0);
                    }
                }
                for (deg, m) in [(-66.0, &lining), (-38.0, &outer), (-14.0, &lining)] {
                    let q = Spine::grow(root, deg, 0.52 * rise * u * k, &[20.0, 60.0, 300.0]);
                    super::crest::plume(a, &q, 0.072 * u * k, m, u / 1000.0);
                }
            }
            "slashed" => {
                // A short cape whose edge is cut into long strips.
                let edge = shoulder(half * 0.86, top, h * 0.5, u * k * 0.6, r);
                let n = 8;
                for i in 0..n {
                    let t = i as f64 / (n - 1) as f64;
                    let at = 0.26 + 0.70 * t;
                    let out = -58.0 + 34.0 * t;
                    let q = Spine::grow(edge.map(at, 0.05 * u), edge.heading(at) + out, (0.44 + 0.16 * t) * u * k, &[60.0, 40.0, -90.0, 50.0]);
                    lappet(a, &q, 0.082 * u * k, if i % 2 == 0 { &outer } else { &lining });
                }
                cape(a, &edge, half, u, &Cape { scallops: 0, turn: 0.0, tassels: false }, &outer, &lining);
            }
            "ribbons" => {
                for (i, (dx, dy, tw, ph)) in [(0.30, 1.12, 3.0, 0.1), (0.20, 1.0, 2.6, 0.55), (0.10, 0.86, 2.4, 0.0), (0.0, 0.66, 2.0, 0.6)].into_iter().enumerate() {
                    let f = 1.0 - 0.2 * i as f64;
                    let x = half + dx * u * k;
                    let s = Spine::through(&[
                        root,
                        Point::new(half * 0.55 + 0.4 * dx * u, top * (0.36 - 0.42 * f)),
                        Point::new(x + 0.05 * u, top * (0.95 - 0.45 * f)),
                        Point::new(x - 0.06 * u, top + h * 0.35 * dy),
                        Point::new(x + 0.06 * u, top + h * 0.75 * dy),
                        Point::new(x - 0.02 * u, top + h * 1.15 * dy),
                    ]);
                    streamer(a, &s, 0.034 * u * k, tw, ph, &outer, &lining);
                }
                streamer(a, &up(-40.0, 0.62 * rise), 0.034 * u * k, 2.0, 0.2, &outer, &lining);
            }
            "cape" => cape(a, &shoulder(half, top, h, u * k, r), half, u, &Cape { scallops: 5, turn: 0.07, tassels: false }, &outer, &lining),
            "tasselled" => {
                let edge = caught(half, top, h, u * k, r);
                cape(a, &edge, half, u, &Cape { scallops: 4, turn: 0.045, tassels: true }, &outer, &lining);
                let gold = a.metal("or".into());
                let p = edge.point(0.60);
                super::pavilions::tie(a, &gold, p.x - 0.01 * u, p.y, 0.9 * u / 1000.0);
            }
            "modern" => {
                let s = side(0.5).moved(Affine::translate((-0.055 * u, 0.0)));
                a.fill(&s.swell(|t| 0.05 * u * k * (1.0 - t.powi(3)) * (1.0 - 0.5 * t)), &outer, LIT);
                let n = 8;
                for i in (0..n).rev() {
                    let t = i as f64 / (n - 1) as f64;
                    let at = 0.02 + 0.80 * t;
                    let q = Spine::grow(s.point(at), s.heading(at) - 40.0, (0.56 - 0.18 * t) * u * k, &[-10.0, 60.0, 130.0]);
                    swoosh(a, &q, 0.12 * u * k, &outer, &lining);
                }
                swoosh(a, &up(-44.0, 0.56 * rise), 0.11 * u * k, &outer, &lining);
            }
            _ => {
                let gr = Growth { cut: &LOBED, locks: 9, reach: 0.36, spread: 14.0, curl: 330.0, swap: 0 };
                scroll(a, &side(1.0), 0.125 * u * k, -1.0, &gr, &lining, &outer);
                let gr = Growth { locks: 4, reach: 0.55, ..gr };
                scroll(a, &up(-38.0, 0.66 * rise), 0.10 * u * k, 1.0, &gr, &lining, &outer);
            }
        });
    });
}
