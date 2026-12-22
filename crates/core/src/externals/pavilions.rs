//! Robes of estate, canopies and tents behind the whole achievement.

use super::art::M::*;
use super::art::Op::*;
use super::art::*;
use super::crowns::{self, tassel};
use super::curve::*;
use crate::model::{Crown, Pavilion};
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Rect};

pub const PAVILIONS: &[Info] = &[
    Info::new("mantle", "Robe of estate", "Robes"),
    Info::new("cloak", "Flowing cloak", "Robes"),
    Info::new("pavilion", "Domed pavilion", "Canopies"),
    Info::new("baldachin", "Baldachin", "Canopies"),
    Info::new("tent", "Field tent", "Canopies"),
];

struct Set {
    outer: Mat,
    lining: Mat,
    gold: Mat,
}

/// `whole` is the box of everything that hangs in front.
pub fn draw(a: &mut Art, p: &Pavilion, crown: Option<&Crown>, whole: Rect, u: f64) {
    let set = Set { outer: a.cloth(&p.outer), lining: a.cloth(&p.lining), gold: a.metal(p.trim) };
    let k = u / 1000.0;
    let w = (whole.width() / 2.0 + 0.17 * u) / k;
    let h = (whole.height() + 0.10 * u) / k;
    let origin = Point::new(whole.center().x, whole.y0 - 0.02 * u);
    let roof = a.with(Affine::translate(origin.to_vec2()) * Affine::scale(k), |a| match p.kind.as_str() {
        "cloak" => robe(a, &set, w * 0.96, h, false),
        "pavilion" => dome(a, &set, w, h),
        "baldachin" => baldachin(a, &set, w, h),
        "tent" => tent(a, &set, w, h),
        _ => robe(a, &set, w, h, true),
    });
    if p.crown && p.kind != "tent" {
        let c = crown.cloned().filter(|c| !c.kind.starts_with("galero")).unwrap_or(Crown { metal: p.trim, ..Default::default() });
        let size = (w * 0.30).clamp(150.0, 330.0);
        a.with(Affine::translate((origin.x, origin.y + (roof + 0.10 * size) * k)) * Affine::scale(size / 200.0 * k), |a| {
            a.raised(|a| crowns::draw(a, &c, &mut |_| {}));
        });
    }
}

/// Fold lines on hanging cloth from `top` to `bottom` points.
pub fn folds(a: &mut Art, m: &Mat, lines: &[(Point, Point)], w: f64) {
    // Lighter over fur, so that the spots stay readable.
    let k = if m.plain() { 1.0 } else { 0.6 };
    for (i, (t, b)) in lines.iter().enumerate() {
        let c1 = Point::new(t.x + (b.x - t.x) * 0.15, t.y + (b.y - t.y) * 0.4);
        let c2 = Point::new(b.x, t.y + (b.y - t.y) * 0.7);
        let line = |dx: f64, w: f64| {
            let mut p = BezPath::new();
            p.move_to(*t);
            p.curve_to((c1.x + dx - w * 0.3, c1.y), (c2.x + dx - w * 0.5, c2.y), (b.x + dx - w * 0.5, b.y));
            p.line_to((b.x + dx + w * 0.5, b.y));
            p.curve_to((c2.x + dx + w * 0.5, c2.y), (c1.x + dx + w * 0.3, c1.y), (t.x, t.y));
            p.close_path();
            p
        };
        a.tint(&line(0.0, w), m, -0.28 * k);
        a.tint(&line(w * 0.12, w * 0.45), m, -0.4 * k);
        a.tint(&line(-w * 0.8, w * 0.5), m, k * if i % 2 == 0 { 0.35 } else { 0.22 });
    }
}

/// Gathered cord and two tassels where a corner of the cloth is tied up.
pub fn tie(a: &mut Art, gold: &Mat, x: f64, y: f64, k: f64) {
    a.with(Affine::translate((x, y)) * Affine::scale(k), |a| {
        a.raised(|a| {
            for (p, s) in [("M0 0C40 30 52 90 40 150", 1.0), ("M0 0C10 60 -8 130 2 200", 1.15)] {
                let c = Spine::from_path(&pd(p));
                a.rod(&c.path(), gold, 11.0);
                a.with(Affine::translate(c.point(1.0).to_vec2()) * Affine::scale(1.1 * s), |a| tassel(a, gold));
            }
            a.rod(&pd("M-30 -14C-14 -30 14 -30 30 -14M-34 0C-16 -14 16 -14 34 0M-30 14C-14 2 14 2 30 14"), gold, 13.0);
            a.bead(0.0, 0.0, 19.0, gold);
        });
    });
}

/// Robe hung from a crown and tied up at both shoulders. Returns the height of its top.
fn robe(a: &mut Art, s: &Set, w: f64, h: f64, tied: bool) -> f64 {
    let sh = if tied { 0.20 * h.min(1.4 * w) } else { 0.30 * h.min(1.4 * w) };
    let top = -0.12 * h.min(1.6 * w);
    let hem = h + 60.0;
    // Inside of the robe.
    let half = format!(
        "M0 {top}C{} {} {} {} {} {sh}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} 0 {}",
        w * 0.16, top + 10.0, w * 0.5, sh * 0.55, w * 0.90,
        w * 0.84, sh + 0.3 * h, w * 0.88, hem * 0.8, w * 1.02, hem * 0.93,
        w * 0.84, hem * 1.02, w * 0.70, hem * 0.93, w * 0.56, hem * 1.0,
        w * 0.40, hem * 1.06, w * 0.2, hem * 0.99, hem * 1.03
    );
    let inside = sym(&half);
    a.raised(|a| {
        a.fill(&inside, &s.lining, FALL);
        a.inside(&inside, |a| {
            let lines: Vec<(Point, Point)> = [-0.78, -0.56, -0.34, -0.12, 0.12, 0.34, 0.56, 0.78]
                .iter()
                .map(|t| (Point::new(t * w * 0.10, top + 20.0), Point::new(t * w * 1.1, hem * 1.05)))
                .collect();
            folds(a, &s.lining, &lines, 0.085 * w);
            a.glaze(&inside, &s.lining, (0.5, 0.0, 0.5, 1.0), &[(0.0, -0.75), (0.28, -0.25), (0.6, 0.0), (1.0, -0.2)]);
        });
    });
    a.twice(|a| {
        a.raised(|a| {
            // The outside, turned back along the edge and swagged over the top.
            let fall = if tied { 0.92 } else { 0.99 };
            let side = pd(&format!(
                "M{x} {sh}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {x} {sh}Z",
                w * 0.99, sh + 0.12 * h, w * 0.92, h * 0.5, w * 1.06, h * 0.74,
                w * 1.10, h * 0.83, w * 1.16, h * 0.9, w * 1.10, h * fall + 22.0,
                w * 1.04, h * fall + 52.0, w * 0.98, h * fall + 10.0, w * 0.90, h * fall + 40.0,
                w * 0.84, h * fall + 56.0, w * 0.78, h * fall + 26.0, w * 0.74, h * fall + 14.0,
                w * 0.84, h * 0.7, w * 0.70, h * 0.42,
                x = w * 0.90
            ));
            a.fill(&side, &s.outer, LIT);
            a.inside(&side, |a| {
                let root = Point::new(w * 0.90, sh);
                folds(a, &s.outer, &[
                    (root, Point::new(w * 0.84, h * fall + 40.0)),
                    (root, Point::new(w * 0.95, h * fall + 50.0)),
                    (root, Point::new(w * 1.06, h * fall + 50.0)),
                ], 0.05 * w);
            });
            let hemline = pd(&format!(
                "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}",
                w * 1.10, h * fall + 22.0, w * 1.04, h * fall + 52.0, w * 0.98, h * fall + 10.0, w * 0.90, h * fall + 40.0,
                w * 0.84, h * fall + 56.0, w * 0.78, h * fall + 26.0, w * 0.74, h * fall + 14.0,
                w * 0.84, h * 0.7, w * 0.70, h * 0.42, w * 0.90, sh
            ));
            a.rod(&hemline, &s.gold, 15.0);
            let swag = pd(&format!(
                "M0 {top}C{} {} {} {} {x} {sh}C{} {} {} {} {} {}C{} {} {} {} 0 {}Z",
                w * 0.16, top + 6.0, w * 0.5, sh * 0.42,
                w * 0.80, sh * 1.12, w * 0.62, sh * 1.04, w * 0.50, sh * 0.86,
                w * 0.34, sh * 0.60, w * 0.12, sh * 0.42, top * 0.18,
                x = w * 0.90
            ));
            a.fill(&swag, &s.outer, LIT);
            a.inside(&swag, |a| {
                for (i, t) in [0.2, 0.4, 0.6, 0.8].iter().enumerate() {
                    let (x1, y1) = (w * 0.88, sh * 0.98);
                    let y0 = top + (top * 0.18 - top) * t;
                    let p = sliver((0.0, y0), (w * 0.2, y0 + sh * 0.15 * t), (w * 0.55, sh * (0.45 + 0.5 * t)), (x1, y1), 0.032 * w);
                    a.tint(&p, &s.outer, if i % 2 == 0 { -0.5 } else { 0.35 });
                }
            });
            a.rod(&pd(&format!(
                "M{} {}C{} {} {} {} {} {}C{} {} {} {} 0 {}",
                w * 0.90, sh, w * 0.80, sh * 1.12, w * 0.62, sh * 1.04, w * 0.50, sh * 0.86, w * 0.34, sh * 0.60, w * 0.12, sh * 0.42, top * 0.18
            )), &s.gold, 15.0);
        });
        if tied {
            tie(a, &s.gold, w * 0.91, sh, (w / 800.0).clamp(0.8, 1.5));
        } else {
            a.raised(|a| a.bead(w * 0.90, sh, 24.0, &s.gold));
        }
    });
    top
}

/// Two curtains drawn aside, tied to the posts, with the lining between them.
fn curtains(a: &mut Art, s: &Set, w: f64, y0: f64, h: f64) {
    let back = sym(&format!("M0 {y0}L{} {y0}L{} {}C{} {} {} {} 0 {}", w * 0.86, w * 0.90, h, w * 0.6, h + 40.0, w * 0.3, h - 10.0, h + 24.0));
    a.raised(|a| {
        a.fill(&back, &s.lining, FALL);
        a.inside(&back, |a| {
            let lines: Vec<(Point, Point)> = (-4..=4).map(|i| i as f64 / 4.5).map(|t| (Point::new(t * w * 0.8, y0), Point::new(t * w * 0.9, h + 40.0))).collect();
            folds(a, &s.lining, &lines, 0.07 * w);
            a.glaze(&back, &s.lining, (0.0, 0.0, 0.0, 1.0), &[(0.0, -0.7), (0.3, -0.2), (0.7, 0.0), (1.0, -0.2)]);
        });
    });
    let knot = y0 + 0.44 * (h - y0);
    a.twice(|a| {
        a.raised(|a| {
            let c = pd(&format!(
                "M{} {y0}L{r} {y0}C{} {} {} {} {} {knot}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {knot}C{} {} {} {} {} {y0}Z",
                w * 0.52,
                w * 1.02, y0 + 0.2 * h, w * 1.02, knot - 60.0, w * 1.0,
                w * 1.02, knot + 0.15 * h, w * 1.12, h * 0.8, w * 1.10, h + 20.0,
                w * 1.0, h + 46.0, w * 0.88, h + 4.0, w * 0.74, h + 30.0,
                w * 0.80, h * 0.8, w * 0.82, knot + 0.14 * h, w * 0.90,
                w * 0.82, knot - 0.12 * h, w * 0.66, y0 + 0.2 * h, w * 0.52,
                r = w
            ));
            a.fill(&c, &s.outer, LIT);
            a.inside(&c, |a| {
                let k = Point::new(w * 0.95, knot);
                let up: Vec<(Point, Point)> = [0.60, 0.72, 0.84, 0.95].iter().map(|t| (Point::new(w * t, y0), k)).collect();
                for (t, b) in up {
                    a.tint(&sliver((t.x, t.y), (t.x, t.y + 0.4 * (b.y - t.y)), (b.x - 20.0, b.y - 80.0), (b.x, b.y), 0.05 * w), &s.outer, -0.45);
                    a.tint(&sliver((t.x - 0.04 * w, t.y), (t.x - 0.04 * w, t.y + 0.4 * (b.y - t.y)), (b.x - 40.0, b.y - 80.0), (b.x, b.y), 0.025 * w), &s.outer, 0.35);
                }
                folds(a, &s.outer, &[(k, Point::new(w * 0.82, h + 40.0)), (k, Point::new(w * 0.93, h + 40.0)), (k, Point::new(w * 1.04, h + 40.0))], 0.05 * w);
            });
            a.rod(&pd(&format!(
                "M{} {}C{} {} {} {} {} {knot}C{} {} {} {} {} {y0}",
                w * 0.74, h + 30.0, w * 0.80, h * 0.8, w * 0.82, knot + 0.14 * h, w * 0.90, w * 0.82, knot - 0.12 * h, w * 0.66, y0 + 0.2 * h, w * 0.52
            )), &s.gold, 13.0);
        });
        tie(a, &s.gold, w * 0.95, knot, (w / 900.0).clamp(0.8, 1.4));
    });
}

/// Scalloped valance hanging between ±`w` from `y`, following `arch(t)`.
fn valance(a: &mut Art, s: &Set, w: f64, y: f64, drop: f64, arch: &dyn Fn(f64) -> f64) {
    let n = ((w / 95.0).round() as usize).max(3) * 2 + 1;
    a.raised(|a| {
        for i in 0..n {
            let (t0, t1) = (-1.0 + 2.0 * i as f64 / n as f64, -1.0 + 2.0 * (i + 1) as f64 / n as f64);
            let (x0, x1) = (t0 * w, t1 * w);
            let (y0, y1) = (y + arch(t0), y + arch(t1));
            let m = if i % 2 == 0 { &s.outer } else { &s.lining };
            let mid = (x0 + x1) / 2.0;
            let low = (y0 + y1) / 2.0 + drop;
            let flap = pd(&format!("M{x0} {y0}L{x1} {y1}L{x1} {}C{x1} {} {} {} {mid} {}C{} {} {x0} {} {x0} {}Z", y1 + drop * 0.55, y1 + drop * 0.85, mid + (x1 - mid) * 0.35, low, low + drop * 0.12, mid - (mid - x0) * 0.35, low, y0 + drop * 0.85, y0 + drop * 0.55));
            a.fill(&flap, m, FALL);
            a.rod(&pd(&format!("M{x1} {}C{x1} {} {} {} {mid} {}C{} {} {x0} {} {x0} {}", y1 + drop * 0.55, y1 + drop * 0.85, mid + (x1 - mid) * 0.35, low, low + drop * 0.12, mid - (mid - x0) * 0.35, low, y0 + drop * 0.85, y0 + drop * 0.55)), &s.gold, 9.0);
            a.with(Affine::translate((mid, low + drop * 0.12)) * Affine::scale(0.62), |a| tassel(a, &s.gold));
        }
    });
}

fn dome(a: &mut Art, s: &Set, w: f64, h: f64) -> f64 {
    let y = 0.02 * h;
    let rise = 0.52 * w;
    curtains(a, s, w, y, h + 40.0);
    let arch = |t: f64| 40.0 * (1.0 - t * t);
    a.raised(|a| {
        let n = 8;
        // Gores of the dome, alternating.
        let edge = |t: f64| -> BezPath {
            let mut p = BezPath::new();
            p.move_to((t * w * 1.03, y + arch(t)));
            p.curve_to((t * w * 1.12, y - rise * 0.55), (t * w * 0.62, y - rise * 0.86), (t * w * 0.10, y - rise));
            p
        };
        for i in 0..n {
            let (t0, t1) = (-1.0 + 2.0 * i as f64 / n as f64, -1.0 + 2.0 * (i + 1) as f64 / n as f64);
            let gore = join(edge(t0), edge(t1).reverse_subpaths());
            a.fill(&gore, if i % 2 == 0 { &s.outer } else { &s.lining }, LIT);
        }
        let whole = join(edge(-1.0), edge(1.0).reverse_subpaths());
        a.glaze(&whole, &s.outer, (0.0, 0.0, 1.0, 0.0), &[(0.0, -0.3), (0.25, 0.3), (0.45, 0.0), (1.0, -0.4)]);
        for i in 0..=n {
            a.rod(&edge(-1.0 + 2.0 * i as f64 / n as f64), &s.gold, 8.0);
        }
    });
    valance(a, s, w * 1.04, y, 105.0, &arch);
    a.raised(|a| {
        let rail: Vec<Point> = (-10..=10).map(|i| i as f64 / 10.0).map(|t| Point::new(t * w * 1.06, y + arch(t))).collect();
        a.rod(&smooth(&rail, false), &s.gold, 24.0);
    });
    y - rise
}

fn baldachin(a: &mut Art, s: &Set, w: f64, h: f64) -> f64 {
    let y = -0.01 * h;
    curtains(a, s, w, y, h + 40.0);
    valance(a, s, w * 1.02, y - 6.0, 125.0, &|_| 0.0);
    a.raised(|a| {
        // Moulded cornice with a broken pediment of scrolls.
        a.twice(|a| {
            let c = Spine::through(&[Point::new(w * 1.02, y - 40.0), Point::new(w * 0.7, y - 74.0), Point::new(w * 0.42, y - 130.0), Point::new(w * 0.24, y - 150.0)]);
            let roll = Spine::grow(c.point(1.0), c.heading(1.0), 0.42 * w, &[-300.0, -700.0, -1500.0]);
            a.fill(&c.swell(|u| 14.0 + 10.0 * u), &s.gold, BAR);
            a.fill(&roll.swell(|u| 24.0 - 14.0 * u), &s.gold, LIT);
            let p = roll.point(1.0);
            a.bead(p.x, p.y, 17.0, &s.gold);
            a.with(Affine::translate((w * 1.0, y - 50.0)) * Affine::scale(1.1), |a| {
                let m = a.mats(s.gold.clone(), s.gold.clone(), s.gold.clone());
                a.play(&[Sym(A, CYL, "M0 -118C8 -100 14 -92 10 -84C30 -80 36 -62 30 -44C24 -28 12 -22 12 -12L22 0L0 0"), Line2(A, 0.8, "M0 -58C14 -58 26 -58 32 -54")], &m);
            });
        });
        for (y0, y1, x) in [(y - 50.0, y - 22.0, w * 1.08), (y - 24.0, y + 6.0, w * 1.04)] {
            a.fill(&rect(-x, y0, x, y1), &s.gold, BAR);
        }
        let n = ((w / 42.0) as usize).max(4);
        let mut egg = BezPath::new();
        for i in 0..=2 * n {
            let x = -w + 2.0 * w * i as f64 / (2 * n) as f64;
            egg.extend(sliver((x, y - 20.0), (x + 9.0, y - 14.0), (x + 9.0, y - 6.0), (x, y), 3.5).iter());
            egg.extend(sliver((x, y - 20.0), (x - 9.0, y - 14.0), (x - 9.0, y - 6.0), (x, y), 3.5).iter());
        }
        a.ink(&egg, &s.gold);
    });
    y - 60.0
}

fn tent(a: &mut Art, s: &Set, w: f64, h: f64) -> f64 {
    let y = 0.10 * h;
    let rise = 0.62 * w + 0.08 * h;
    curtains(a, s, w * 0.98, y, h + 40.0);
    a.raised(|a| {
        let n = 9;
        let edge = |t: f64| {
            let mut p = BezPath::new();
            p.move_to((t * w * 1.12, y + 30.0 * (1.0 - t * t)));
            p.curve_to((t * w * 0.62, y - rise * 0.30), (t * w * 0.24, y - rise * 0.62), (t * 14.0, y - rise));
            p
        };
        for i in 0..n {
            let (t0, t1) = (-1.0 + 2.0 * i as f64 / n as f64, -1.0 + 2.0 * (i + 1) as f64 / n as f64);
            a.fill(&join(edge(t0), edge(t1).reverse_subpaths()), if i % 2 == 0 { &s.outer } else { &s.lining }, LIT);
        }
        let whole = join(edge(-1.0), edge(1.0).reverse_subpaths());
        a.glaze(&whole, &s.outer, (0.0, 0.0, 1.0, 0.0), &[(0.0, -0.3), (0.3, 0.3), (0.5, 0.0), (1.0, -0.4)]);
    });
    valance(a, s, w * 1.12, y, 92.0, &|t| 30.0 * (1.0 - t * t));
    a.raised(|a| {
        let rail: Vec<Point> = (-10..=10).map(|i| i as f64 / 10.0).map(|t| Point::new(t * w * 1.12, y + 30.0 * (1.0 - t * t))).collect();
        a.rod(&smooth(&rail, false), &s.gold, 16.0);
        let pole = Spine::from_points(&[Point::new(0.0, y - rise + 10.0), Point::new(0.0, y - rise - 190.0)]);
        super::crest::waving(a, &pole, 0.45, 0.95, 210.0, &s.outer);
        a.rod(&pole.path(), &s.gold, 13.0);
        a.bead(0.0, y - rise - 196.0, 16.0, &s.gold);
        a.bead(0.0, y - rise, 24.0, &s.gold);
    });
    y - rise
}
