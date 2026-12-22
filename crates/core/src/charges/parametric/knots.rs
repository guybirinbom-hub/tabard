//! Interlaced work: knots, pentagrams, triskeles.

use super::build::*;
use super::{def, Build, Def, P, RED, STEEL};
use crate::charges::Role;
use kurbo::{BezPath, Point, Vec2};
use std::f64::consts::TAU;

const GROUP: &str = "Knots";

pub const DEFS: &[Def] = &[
    def("pentagram", "pentagram interlaced", GROUP, |b, p| star_polygon(b, p, 2))
        .plural("pentagrams interlaced")
        .tags("pentacle pentalpha five star seal morocco ethiopia")
        .points("Points", 5, 5, 11)
        .inner("Band", 0.32, 0.12, 0.6),
    def("hexagram", "hexagram interlaced", GROUP, hexagram)
        .plural("hexagrams interlaced")
        .tags("star of david magen israel seal of solomon six")
        .natural(&[super::BLUE])
        .inner("Band", 0.4, 0.12, 0.7),
    def("heptagram", "heptagram interlaced", GROUP, |b, p| star_polygon(b, p, 3))
        .plural("heptagrams interlaced")
        .tags("seven star elven cherokee septagram")
        .points("Points", 7, 7, 13)
        .inner("Band", 0.24, 0.1, 0.5),
    def("knot_trefoil", "trefoil knot", GROUP, |b, p| rosette(b, p, 0.5))
        .tags("celtic interlace three loops")
        .points("Loops", 3, 3, 9)
        .inner("Band", 0.4, 0.15, 0.7),
    def("triquetra", "triquetra", GROUP, triquetra)
        .plural("triquetras")
        .tags("trinity knot celtic odin norse vesica ring")
        .inner("Band", 0.36, 0.15, 0.6)
        .pierced(false),
    def("knot_quatrefoil", "Solomon's knot", GROUP, solomon)
        .plural("Solomon's knots")
        .tags("celtic interlace mosaic roman two loops")
        .inner("Band", 0.4, 0.15, 0.62),
    def("knot_rosette", "interlaced rosette", GROUP, |b, p| rosette(b, p, 0.8))
        .tags("celtic interlace round mandala guilloche")
        .points("Loops", 8, 5, 12)
        .inner("Band", 0.3, 0.12, 0.6),
    def("infinity", "lemniscate", GROUP, infinity)
        .tags("infinity metis eternity eight loop")
        .natural(&[STEEL])
        .inner("Band", 0.4, 0.15, 0.7),
    def("triskele", "triskele", GROUP, triskele)
        .tags("triple spiral triskelion celtic newgrange brittany")
        .points("Arms", 3, 2, 8)
        .inner("Weight", 0.5, 0.2, 0.9),
    def("lauburu", "lauburu", GROUP, lauburu)
        .plural("lauburus")
        .tags("basque cross four heads comma")
        .natural(&[RED]),
];

fn star_polygon(b: &mut Build, p: &P, step: u32) {
    let half = 46.0 * p.inner / 0.32 * 5.0 / p.n as f64;
    let tips: Vec<Point> = (0..p.n).map(|i| polar(460.0, 360.0 * (i * step) as f64 / p.n as f64)).collect();
    // Even-pointed figures fall apart into separate polygons.
    let count = (1..=p.n).find(|k| k * step % p.n == 0).unwrap_or(p.n) as usize;
    let parts = p.n as usize / count;
    let strands: Vec<Vec<Point>> = (0..parts)
        .map(|k| tips[..count].iter().map(|q| kurbo::Affine::rotate(TAU * k as f64 / p.n as f64) * *q).collect())
        .collect();
    weave(b, &strands, half, Role::Main);
}

fn hexagram(b: &mut Build, p: &P) {
    let half = 92.0 * p.inner;
    let tri = |from: f64| [0.0, 120.0, 240.0].map(|a| polar(500.0 - 2.0 * half, a + from)).to_vec();
    weave(b, &[tri(0.0), tri(180.0)], half, Role::Main);
}

/// Curve that loops `n` times around the centre while circling it twice (or more).
fn rosette(b: &mut Build, p: &P, reach: f64) {
    let n = p.n as f64;
    let turns = if p.n % 2 == 0 { 3 } else { 2 };
    let turns = if p.n % 3 == 0 && turns == 3 { 5 } else { turns };
    let (mid, amp) = (330.0 / (0.7 + 0.3 * reach), 170.0 * reach / 0.8);
    let strand = closed(96 * turns as usize + 24 * p.n as usize, |t| {
        polar(mid + amp * (n * t).cos(), 360.0 * turns as f64 * t / TAU)
    });
    weave(b, &[strand], 110.0 * p.inner * (3.0 / n).powf(0.35), Role::Main);
}

fn triquetra(b: &mut Build, p: &P) {
    // Three arcs through the centre circle; each lobe is a vesica.
    let half = 92.0 * p.inner;
    let r = 470.0 - half;
    let lobes: Vec<Point> = (0..3)
        .flat_map(|i| {
            let (from, to) = (polar(r, 120.0 * i as f64), polar(r, 120.0 * (i + 1) as f64));
            arc_through(from, to, polar(r * 0.34, 120.0 * i as f64 + 240.0), 40)
        })
        .collect();
    let mut strands = vec![lobes];
    if p.pierced {
        strands.push(closed(120, |t| polar(r * 0.62, t.to_degrees())));
    }
    weave(b, &strands, half, Role::Main);
}

/// Points of the circle arc from `a` to `z` by way of `mid`, without the last one.
fn arc_through(a: Point, z: Point, mid: Point, n: usize) -> Vec<Point> {
    let (u, v) = (mid - a, z - a);
    let d = 2.0 * u.cross(v);
    if d.abs() < 1e-6 {
        return (0..n).map(|i| a.lerp(z, i as f64 / n as f64)).collect();
    }
    let (uu, vv) = (u.hypot2(), v.hypot2());
    let c = a + Vec2::new(v.y * uu - u.y * vv, u.x * vv - v.x * uu) / d;
    let ang = |p: Point| (p - c).atan2();
    let (s, m, e) = (ang(a), ang(mid), ang(z));
    let fwd = |x: f64| (x - s).rem_euclid(TAU);
    let sweep = if fwd(m) < fwd(e) { fwd(e) } else { fwd(e) - TAU };
    let r = a.distance(c);
    (0..n).map(|i| c + Vec2::from_angle(s + sweep * i as f64 / n as f64) * r).collect()
}

fn solomon(b: &mut Build, p: &P) {
    let half = 120.0 * p.inner;
    let (long, wide) = (500.0 - half, 150.0);
    let link = |t: f64| {
        let (c, s) = (t.cos(), t.sin());
        // A rounded oblong.
        pt(long * c.signum() * c.abs().powf(0.55), wide * s.signum() * s.abs().powf(0.55))
    };
    let across = closed(160, link);
    let upright = closed(160, |t| {
        let q = link(t);
        pt(-q.y, q.x)
    });
    weave(b, &[across, upright], half, Role::Main);
}

fn infinity(b: &mut Build, p: &P) {
    let w = 76.0 * p.inner / 0.4;
    let strand = closed(200, |t| {
        let k = (500.0 - w) / (1.0 + t.sin().powi(2));
        pt(k * t.cos(), k * t.sin() * t.cos() * 1.25)
    });
    weave(b, &[strand], w, Role::Main);
}

fn triskele(b: &mut Build, p: &P) {
    let weight = p.inner;
    let r = 500.0 / (1.0 + 1.0 / (180.0 / p.n.max(3) as f64).to_radians().sin()).max(2.0) * 1.0;
    let far = 500.0 - r;
    let mut body = BezPath::new();
    let mut ridges = vec![];
    for a in around(p.n) {
        // From the centre out, round the lobe and into its eye.
        let eye = polar(far, a);
        let entry = (a - 208.0).to_radians();
        let end = eye + Vec2::from_angle(entry) * r * 0.9;
        let bend = end - Vec2::from_angle(entry + TAU / 4.0) * far * 0.5;
        let spine = sample(90, |t| {
            if t < 0.2 {
                let u = t / 0.2;
                Point::ORIGIN.lerp(bend, u).lerp(bend.lerp(end, u), u)
            } else {
                let u = (t - 0.2) / 0.8;
                eye + Vec2::from_angle(entry + TAU * 1.75 * u) * (r * 0.84 * (1.0 - u).powf(0.85) + r * 0.06)
            }
        });
        body = join(&body, &swell(&spine, |t| r * 0.17 * (0.6 + 0.8 * weight) * (1.0 - 0.45 * t)));
        ridges.push(swell(&spine[2..80], |t| 3.4 * (1.0 - t) + 0.6));
    }
    b.main(&body);
    ridges.iter().for_each(|r| b.fill(r, Role::Line));
}

fn lauburu(b: &mut Build, _: &P) {
    // Comma: a large half circle carried on two smaller ones.
    let comma = path("M0 0A250 250 0 0 1 0 -500A125 125 0 0 1 0 -250A125 125 0 0 0 0 0Z");
    for a in around(4) {
        let q = turn(&comma, a);
        b.main(&q);
        b.fill(&turn(&swell(&sample(20, |t| pt(-205.0 * (t * std::f64::consts::PI * 0.8 + 0.3).sin(), -40.0 - 420.0 * t)), |t| 4.0 * (1.0 - t) * (t * 8.0).min(1.0)), a), Role::Line);
    }
}

#[cfg(test)]
mod tests {
    use crate::charges::parametric::find;
    use crate::model::ChargeParams;

    #[test]
    fn every_star_polygon_has_area() {
        for n in 5..=11 {
            let art = find("pentagram").unwrap().draw(&ChargeParams { points: Some(n), ..Default::default() });
            assert!(art.bbox.width() > 800.0 && art.bbox.height() > 800.0, "{n} points");
        }
    }
}
