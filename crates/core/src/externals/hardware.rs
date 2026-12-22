//! Poles, finials, fringe and cords for flags.

use super::art::M::*;
use super::art::Op::*;
use super::art::*;
use super::crowns::tassel;
use super::curve::*;
use super::figure;
use crate::color::Ink;
use crate::geom::Geom;
use crate::model::{Figurine, Fill, Hardware};
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Rect, Vec2};

pub const POLES: &[Info] = &[
    Info::new("none", "None", "Pole"),
    Info::new("side", "Flagpole", "Pole"),
    Info::new("crossbar", "Crossbar (gonfalon)", "Pole"),
    Info::new("table_stand", "Table stand", "Pole"),
];

pub const FINIALS: &[Info] = &[
    Info::new("spear", "Spearhead", "Points"),
    Info::new("spade", "Spade", "Points"),
    Info::new("halberd", "Halberd", "Points"),
    Info::new("ball", "Ball", "Turned"),
    Info::new("acorn", "Acorn", "Turned"),
    Info::new("urn", "Urn", "Turned"),
    Info::new("cross", "Cross", "Emblems"),
    Info::new("crescent", "Crescent", "Emblems"),
    Info::new("star", "Star", "Emblems"),
    Info::new("crown", "Crown", "Emblems"),
    Info::new("fleur_de_lis", "Fleur-de-lis", "Emblems"),
    Info::new("eagle", "Eagle", "Animals"),
    Info::new("lion", "Lion", "Animals"),
    Info::new("none", "None", "Turned"),
];

#[derive(Default)]
pub struct Hung {
    pub back: String,
    pub front: String,
    /// Space taken beside the field.
    pub beside: Option<Rect>,
}

const COLLAR: &[Op] = &[
    Sym(A, CYL, "M0 -34L10 -34C10 -24 14 -20 22 -18L22 -8L16 -4L16 12L0 12"),
    Line2(A, 0.8, "M0 -8L20 -8"),
];

/// Finials stand on y = -30 with a socket reaching down to 0.
pub fn finial(kind: &str) -> &'static [Op] {
    match kind {
        "spade" => &[
            Sym(A, LIT, "M0 -200C24 -160 66 -130 66 -88C66 -58 38 -48 14 -62C12 -48 14 -38 18 -30L0 -30"),
            Tint(A, -0.4, "M1 -190L1 -34L14 -34C12 -46 12 -54 14 -64C36 -52 62 -60 62 -88C60 -126 24 -152 1 -190Z"),
            Sym(Void, FLAT, "M0 -138C10 -118 24 -104 24 -90C22 -78 8 -76 0 -84"),
        ],
        "halberd" => &[
            Sym(A, LIT, "M0 -240C12 -200 18 -160 12 -120L12 -30L0 -30"),
            Fill(A, LIT, "M-10 -132C-34 -138 -56 -160 -70 -176C-82 -136 -82 -92 -66 -52C-52 -72 -32 -84 -10 -88Z"),
            Fill(A, LIT, "M10 -128C40 -132 60 -120 84 -96C58 -104 34 -100 10 -90Z"),
            Tint(A, 0.6, "M-66 -164C-74 -132 -74 -96 -64 -64C-60 -90 -60 -130 -66 -164Z"),
            Tint(A, -0.45, "M1 -232L1 -34L10 -34L10 -120C16 -160 10 -200 1 -232Z"),
            Dots(A, 7.0, &[(0.0, -110.0)]),
        ],
        "ball" => &[
            Sym(A, CYL, "M0 -52L10 -52C12 -44 20 -38 20 -30L0 -30"),
            Dots(A, 48.0, &[(0.0, -96.0)]),
            Line2(A, 0.9, "M0 -88C20 -88 36 -92 47 -98M0 -82C20 -82 36 -86 46 -92"),
        ],
        "acorn" => &[
            Sym(A, BALL, "M0 -176C8 -164 44 -140 42 -100C40 -80 20 -72 0 -72"),
            Sym(A, LIT, "M0 -104C26 -104 46 -102 52 -92C50 -66 30 -44 12 -38L14 -30L0 -30"),
            Line2(A, 0.8, "M0 -88C20 -88 36 -90 50 -90M0 -72C18 -72 32 -74 44 -76M0 -56C12 -56 22 -58 32 -60M14 -102L10 -42M32 -100L24 -48"),
        ],
        "urn" => &[
            Sym(A, FALL, "M0 -206C10 -190 16 -178 10 -166L10 -160L0 -160"),
            Sym(A, CYL, "M0 -162L20 -162C22 -150 50 -140 50 -122C50 -88 16 -74 12 -56C12 -46 26 -40 28 -30L0 -30"),
            Line2(A, 1.0, "M0 -124C20 -124 38 -124 50 -122M8 -72C10 -90 12 -110 10 -122M22 -78C28 -94 32 -108 30 -122"),
            Rod2(A, 7.0, "M48 -128C74 -138 76 -100 40 -94"),
        ],
        "cross" => &[
            Sym(A, LIT, "M0 -210C8 -210 16 -212 26 -216C18 -190 12 -170 11 -150C30 -151 48 -156 66 -164L66 -112C48 -120 30 -125 11 -126C12 -90 14 -56 22 -30L0 -30"),
            Tint(A, 0.5, "M-22 -210C-14 -188 -10 -170 -9 -148L-2 -148L-2 -207ZM-62 -158C-46 -151 -28 -148 -12 -147L-12 -140L-62 -142Z"),
            Dots(C, 11.0, &[(0.0, -138.0)]),
        ],
        "crescent" => &[
            Sym(A, CYL, "M0 -64L8 -64L16 -30L0 -30"),
            Fill(A, LIT, "M-34 -196C-74 -180 -84 -112 -50 -80C-18 -50 44 -58 62 -104C66 -126 62 -148 48 -162C56 -122 34 -94 4 -92C-34 -92 -54 -150 -34 -196Z"),
            Tint(A, 0.55, "M-46 -180C-70 -156 -68 -112 -44 -88C-56 -114 -58 -150 -46 -180Z"),
        ],
        "star" => &[
            Sym(A, CYL, "M0 -112L7 -112L16 -30L0 -30"),
            Sym(A, LIT, "M0 -212C6 -178 12 -160 22 -156C36 -156 56 -158 74 -162C52 -144 38 -132 36 -122C36 -106 44 -88 52 -70C30 -82 12 -92 0 -92"),
            Tint(A, 0.6, "M0 -206L0 -132L-22 -156C-12 -162 -4 -180 0 -206ZM-70 -160L0 -132L-36 -122C-40 -134 -54 -146 -70 -160ZM36 -122L0 -132L50 -72C44 -90 38 -106 36 -122Z"),
            Tint(A, -0.4, "M22 -156L0 -132L0 -206C6 -178 12 -160 22 -156ZM0 -92L0 -132L-50 -72C-30 -82 -10 -92 0 -92ZM70 -160L0 -132L36 -122C38 -134 52 -146 70 -160Z"),
        ],
        "fleur_de_lis" => &[
            Fill2(A, LIT, "M12 -92C14 -124 34 -150 58 -146C80 -140 80 -112 62 -102C52 -98 44 -104 46 -114C38 -122 26 -108 20 -90Z"),
            Sym(A, LIT, "M0 -216C18 -194 34 -170 30 -144C26 -122 14 -108 12 -90L0 -90"),
            Sym(A, BAR, "M0 -96L30 -96C34 -92 34 -82 30 -78L0 -78"),
            Sym(A, FALL, "M0 -78L14 -78C18 -62 30 -52 42 -46C26 -46 18 -40 14 -30L0 -30"),
            Tint(A, 0.6, "M-4 -200C-22 -176 -24 -150 -14 -124C-10 -146 -6 -172 -4 -200Z"),
        ],
        _ => &[
            Sym(A, LIT, "M0 -230C10 -180 40 -140 40 -104C40 -76 18 -60 14 -30L0 -30"),
            Tint(A, -0.4, "M1 -214L1 -34L12 -34C16 -62 36 -78 36 -104C36 -138 10 -170 1 -214Z"),
            Line(A, 0.9, "M0 -200L0 -50"),
        ],
    }
}

/// Draws a finial standing on the current origin, about 200 high.
fn top_off(a: &mut Art, h: &Hardware, u: f64) {
    if h.finial == "none" {
        return;
    }
    let gold = a.metal(h.finial_ink);
    let gem = a.dye("gules".into());
    let m = a.mats(gold.clone(), gem.clone(), gem);
    match h.finial.as_str() {
        "eagle" | "lion" => {
            let charge = if h.finial == "eagle" { "eagle" } else { "lion_sejant" };
            let f = Figurine { charge: charge.into(), fill: Fill::from(h.finial_ink), second: Some(h.finial_ink), third: Some(h.finial_ink), ..Default::default() };
            a.play(&[Sym(A, CYL, "M0 -52L34 -52L30 -40L20 -30L0 -30")], &m);
            let at = a.at * Point::new(0.0, -48.0);
            let size = 190.0 * a.at.determinant().abs().sqrt();
            let fig = figure(a.ctx, &f, at, (size, size), false, u);
            a.out.push_str(&fig.markup);
            a.grow(fig.rect);
        }
        "crown" => a.with(Affine::translate((0.0, -40.0)) * Affine::scale(0.36), |a| {
            let c = crate::model::Crown { metal: h.finial_ink, ..Default::default() };
            super::crowns::draw(a, &c, &mut |_| {});
        }),
        k => a.play(finial(k), &m),
    }
    a.play(COLLAR, &m);
}

fn pole(a: &mut Art, x: f64, y0: f64, y1: f64, w: f64, ink: Ink, gold: &Mat) {
    let wood = a.dye(ink);
    a.fill(&rect(x - w / 2.0, y0, x + w / 2.0, y1), &wood, CYL);
    for y in [y0 + 0.02 * (y1 - y0), y0 + 0.97 * (y1 - y0)] {
        a.fill(&rect(x - w * 0.62, y - w * 0.3, x + w * 0.62, y + w * 0.3), gold, CYL);
    }
}

/// Kind of pole that is cut off below the finial, for pictures of finials.
pub const STUB: &str = "stub";

pub fn draw(a: &mut Art, h: &Hardware, g: &Geom, rim: f64) -> Hung {
    let u = g.unit;
    let k = u / 1000.0;
    let r = g.rect;
    let gold = a.metal(h.finial_ink);
    let mut out = Hung::default();
    if h.fringe {
        a.raised(|a| fringe(a, g, h.fringe_ink, h.pole == "crossbar", rim, k));
        out.back = a.take();
    }
    let before = a.bounds.take();
    let w = 27.0 * k;
    match h.pole.as_str() {
        "none" => {}
        "crossbar" => {
            let cx = r.center().x;
            let bar_y = r.y0 - rim - 0.028 * u;
            let peak = Point::new(cx, bar_y - 0.24 * u);
            let reach = r.width() / 2.0 + rim + 0.05 * u;
            a.raised(|a| {
                pole(a, cx, peak.y - 0.04 * u, r.y1 + rim + 0.30 * u, w, h.pole_ink, &gold);
                a.with(Affine::translate((cx, peak.y - 0.04 * u)) * Affine::scale(k * 1.12), |a| top_off(a, h, u));
            });
            out.back.push_str(&a.take());
            a.raised(|a| {
                // Cords from the peak to the ends of the bar.
                let cord = a.metal(h.fringe_ink);
                if h.cords {
                    for s in [-1.0, 1.0] {
                        let end = Point::new(cx + s * reach * 0.94, bar_y);
                        let sag = Spine::through(&[peak + Vec2::new(0.0, 0.03 * u), peak.lerp(end, 0.5) + Vec2::new(0.0, 0.035 * u), end]);
                        rope(a, &sag, 13.0 * k, &cord);
                        let drop = Spine::through(&[end, end + Vec2::new(s * 0.022 * u, 0.12 * u), end + Vec2::new(s * 0.008 * u, 0.26 * u)]);
                        rope(a, &drop, 11.0 * k, &cord);
                        a.with(Affine::translate(drop.point(1.0).to_vec2()) * Affine::scale(1.15 * k), |a| tassel(a, &cord));
                    }
                }
                let wood = a.dye(h.pole_ink);
                a.fill(&rect(cx - reach, bar_y - w / 2.0, cx + reach, bar_y + w / 2.0), &wood, BAR);
                // Tabs hold the cloth.
                let n = ((r.width() / (0.16 * u)) as usize).clamp(3, 24);
                for i in 0..n {
                    let x = r.x0 + r.width() * (i as f64 + 0.5) / n as f64;
                    a.rod(&circle(x, bar_y + 0.006 * u, w * 0.72), &gold, 6.0 * k);
                }
                for s in [-1.0, 1.0] {
                    a.with(Affine::translate((cx + s * reach, bar_y)) * Affine::rotate(s * std::f64::consts::FRAC_PI_2) * Affine::scale(0.5 * k), |a| {
                        let gem = gold.clone();
                        let m = a.mats(gold.clone(), gem.clone(), gem);
                        a.play(finial("acorn"), &m);
                        a.play(COLLAR, &m);
                    });
                }
            });
        }
        kind => {
            let table = kind == "table_stand";
            let x = r.x0 - rim - w * 0.42;
            let top = r.y0 - rim - 0.07 * u;
            let foot = match kind {
                STUB => top + 0.05 * u,
                "table_stand" => r.y1 + rim + 0.34 * u,
                _ => r.y1 + rim + 0.5 * u,
            };
            a.raised(|a| {
                if table {
                    stand(a, x, foot, k, h.pole_ink, &gold);
                }
                pole(a, x, top, foot, w, h.pole_ink, &gold);
                a.with(Affine::translate((x, top)) * Affine::scale(k * 1.12), |a| top_off(a, h, u));
                // Sleeve ties.
                for t in [0.02, 0.98].into_iter().filter(|_| kind != STUB) {
                    let y = r.y0 + r.height() * t;
                    a.rod(&pd(&format!("M{} {y}C{x} {} {x} {} {} {y}", x - w * 0.7, y + w * 0.4, y + w * 0.4, x + w * 1.1)), &gold, 7.0 * k);
                }
            });
            if h.cords {
                a.raised(|a| side_cords(a, Point::new(x, r.y0 - rim - 0.02 * u), k, h.fringe_ink));
            }
        }
    }
    out.front = a.take();
    if let Some(b) = a.bounds {
        out.beside = (h.pole != "crossbar").then(|| Rect::new(b.x0, r.y0, r.x1 + rim, r.y1));
        a.grow(before.unwrap_or(b));
    } else {
        a.bounds = before;
    }
    out
}

/// Turned foot of a table flag.
fn stand(a: &mut Art, x: f64, y: f64, k: f64, ink: Ink, gold: &Mat) {
    let wood = a.dye(ink);
    a.with(Affine::translate((x, y)) * Affine::scale(k), |a| {
        a.fill(&sym("M0 34C90 34 168 40 176 58C176 80 100 92 0 92"), &wood, FALL);
        a.fill(&sym("M0 -2C20 -2 26 6 28 16C36 32 120 34 160 50C164 66 90 76 0 76"), &wood, CYL);
        a.fill(&sym("M0 -30L22 -30C28 -18 28 -4 22 4L0 6"), gold, CYL);
        a.rod(&pd("M-158 54C-90 70 90 70 158 54"), gold, 7.0);
    });
}

/// Two-strand cord along a spine.
fn rope(a: &mut Art, s: &Spine, w: f64, m: &Mat) {
    a.rod(&s.path(), m, w);
    let mut lay = BezPath::new();
    let n = ((s.len / (w * 0.9)) as usize).clamp(1, 400);
    for i in 0..n {
        let u = (i as f64 + 0.5) / n as f64;
        let d = 0.45 * w / s.len;
        let q = |du: f64, v: f64| { let p = s.map(u + du, v * w); (p.x, p.y) };
        lay.extend(sliver(q(-d, 0.5), q(-d * 0.2, 0.3), q(d * 0.2, -0.3), q(d, -0.5), w * 0.16).iter());
    }
    a.ink(&lay, m);
}

fn side_cords(a: &mut Art, at: Point, k: f64, ink: Ink) {
    let m = a.metal(ink);
    a.with(Affine::translate(at.to_vec2()) * Affine::scale(k), |a| {
        for (p, end) in [("M0 0C-60 60 -20 180 -58 300C-76 370 -60 420 -62 470", 1.0), ("M0 0C44 90 -6 200 -8 330C-10 420 -20 500 -14 590", 1.1)] {
            let s = Spine::from_path(&pd(p));
            rope(a, &s, 13.0, &m);
            a.with(Affine::translate(s.point(1.0).to_vec2()) * Affine::scale(1.2 * end), |a| tassel(a, &m));
        }
        a.with(Affine::scale(0.52), |a| super::wreaths::bow(a, &m));
    });
}

/// Bullion fringe on every edge except the one the flag hangs from.
fn fringe(a: &mut Art, g: &Geom, ink: Ink, hangs: bool, rim: f64, k: f64) {
    let m = a.metal(ink);
    let len = 46.0 * k + rim;
    let r = g.rect;
    let tol = 0.004 * r.width().max(r.height());
    for poly in &g.polys {
        let outline = Outline::new(poly);
        let step = 7.0 * k;
        let n = ((outline.len / step) as usize).clamp(12, 1600);
        let attached = |p: Point, t: Vec2| if hangs { p.y < r.y0 + tol } else { p.x < r.x0 + tol && t.x.abs() < 0.2 };
        // Foot of each thread and the way it points; `None` along the edge the flag hangs from.
        let mut feet: Vec<Option<(Point, Vec2)>> = vec![];
        for i in 0..=n {
            let (p, t) = outline.at(outline.len * i as f64 / n as f64);
            let mut out = Vec2::new(t.y, -t.x);
            if g.contains(p + out * (4.0 * k)) {
                out = -out;
            }
            let next = (!attached(p, t)).then_some((p, out));
            if let (Some(Some((q, was))), Some((p, out))) = (feet.last().copied(), next) {
                // Fan out round corners.
                let turn = was.cross(out).atan2(was.dot(out));
                let opens = (p - q).dot(out - was) > 0.0;
                let extra = if opens { (turn.abs() / 0.14) as usize } else { 0 };
                for j in 1..=extra {
                    let f = j as f64 / (extra + 1) as f64;
                    feet.push(Some((q.lerp(p, f), rotated(was, turn * f))));
                }
            }
            feet.push(next);
        }
        let (mut threads, mut dark) = (BezPath::new(), BezPath::new());
        let mut heading = BezPath::new();
        let mut pen = false;
        for (i, foot) in feet.iter().enumerate() {
            let Some((p, out)) = *foot else {
                pen = false;
                continue;
            };
            let q = p + out * rim;
            if pen { heading.line_to(q) } else { heading.move_to(q) }
            pen = true;
            // Threads hang a little with gravity and alternate in tone.
            let end = q + out * (len - rim) + Vec2::new(0.0, 5.0 * k);
            let mid = q.lerp(end, 0.5) + Vec2::new(-out.y, out.x) * (2.5 * k);
            let strand = thread(q, mid, end, step * 0.74);
            if i % 2 == 0 { threads.extend(strand.iter()) } else { dark.extend(strand.iter()) }
        }
        if threads.elements().is_empty() {
            continue;
        }
        a.face(&dark, &m, FLAT);
        a.tint(&dark, &m, -0.5);
        a.face(&threads, &m, FLAT);
        a.rod(&heading, &m, 13.0 * k);
    }
}

/// Thread with a rounded, slightly heavier end.
fn thread(a: Point, b: Point, c: Point, w: f64) -> BezPath {
    let t = c - a;
    let n = if t.hypot() > 1e-9 { Vec2::new(-t.y, t.x).normalize() * (w / 2.0) } else { Vec2::ZERO };
    let mut p = BezPath::new();
    p.move_to(a - n);
    p.quad_to(b - n, c - n);
    p.quad_to(c + t.normalize() * (w * 0.8), c + n);
    p.quad_to(b + n, a + n);
    p.close_path();
    p
}

fn rotated(v: Vec2, a: f64) -> Vec2 {
    let (s, c) = a.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// Closed polygon walked by exact distance, corners included.
struct Outline<'a> {
    pts: &'a [Point],
    len: f64,
}

impl Outline<'_> {
    fn new(pts: &[Point]) -> Outline<'_> {
        let len = (0..pts.len()).map(|i| pts[i].distance(pts[(i + 1) % pts.len()])).sum();
        Outline { pts, len }
    }

    fn at(&self, mut s: f64) -> (Point, Vec2) {
        let n = self.pts.len();
        for i in 0..n {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            let d = a.distance(b);
            if s <= d && d > 1e-9 {
                return (a.lerp(b, s / d), (b - a) / d);
            }
            s -= d;
        }
        (self.pts[0], Vec2::new(1.0, 0.0))
    }
}
