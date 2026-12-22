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

/// Draws the mantling on both sides.
pub fn draw(a: &mut Art, m: &Mantling, room: &Room) {
    let front = a.cloth(&m.outer);
    let back = a.cloth(&m.lining);
    let k = m.scale.clamp(0.2, 3.0);
    let g = room.geom;
    let u = g.unit;
    let half = g.rect.width() / 2.0;
    let top = g.rect.y0 - room.root.y;
    a.with(Affine::translate(room.root.to_vec2()), |a| {
        a.twice(|a| {
            let r = room.half;
            let h = g.rect.height() * room.drop;
            let root = Point::new(r * 0.3, 0.0);
            let main = Spine::through(&[
                root,
                Point::new(half * 0.62, top * 0.18),
                Point::new(half + 0.10 * u, top * 0.75),
                Point::new(half + 0.13 * u, top + h * 0.45),
                Point::new(half + 0.05 * u, top + h * 0.8),
                Point::new(half + 0.12 * u, top + h * 1.15),
            ]);
            let gr = Growth { cut: &LOBED, locks: 8, reach: 0.36, spread: 14.0, curl: 330.0, swap: 0 };
            scroll(a, &main, 0.125 * u * k, -1.0, &gr, &front, &back);
            let up = Spine::grow(root, -38.0, 0.66 * u * k, &[-40.0, 80.0, 220.0]);
            let gr = Growth { locks: 4, reach: 0.55, ..gr };
            scroll(a, &up, 0.10 * u * k, 1.0, &gr, &front, &back);
        });
    });
}
