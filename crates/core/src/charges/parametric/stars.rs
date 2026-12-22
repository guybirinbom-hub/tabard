//! Stars, suns, moons and compass roses.

use super::build::*;
use super::{def, Build, Def, GOLD, P, SILVER};
use crate::charges::Role;
use kurbo::{BezPath, Point, Vec2};

const GROUP: &str = "Stars and sky";

pub const DEFS: &[Def] = &[
    def("mullet", "mullet", GROUP, mullet)
        .tags("star five pointed spur rowel faceted")
        .natural(&[GOLD])
        .points("Points", 5, 3, 32)
        .inner("Inner radius", 0.41, 0.08, 0.95)
        .pierced(false),
    def("star", "plain star", GROUP, star)
        .tags("flag five pointed national stars and stripes flat")
        .natural(&[GOLD])
        .points("Points", 5, 3, 32)
        .inner("Inner radius", 0.382, 0.08, 0.95)
        .pierced(false),
    def("nautical_star", "nautical star", GROUP, nautical)
        .tags("sailor compass two-tone tattoo")
        .natural(&[GOLD, super::BLUE])
        .colors(2, "azure", "")
        .points("Points", 5, 3, 24)
        .inner("Inner radius", 0.4, 0.1, 0.9),
    def("estoile", "estoile", GROUP, estoile)
        .tags("star wavy rays starburst")
        .natural(&[GOLD])
        .points("Rays", 6, 4, 24)
        .inner("Inner radius", 0.3, 0.15, 0.7)
        .pierced(false),
    def("sun", "sun in splendour", GROUP, sun)
        .plural("suns in splendour")
        .tags("sol rays wavy splendor sunburst")
        .natural(&[GOLD, GOLD])
        .colors(2, "metal", "")
        .points("Rays", 16, 8, 48)
        .inner("Disc", 0.48, 0.25, 0.75),
    def("sun_rays", "rayed sun", GROUP, rayed_sun)
        .tags("sol rays straight triangular flag")
        .natural(&[GOLD])
        .points("Rays", 12, 6, 48)
        .inner("Disc", 0.52, 0.2, 0.8),
    def("sunburst", "sunburst", GROUP, sunburst)
        .plural("sunbursts")
        .tags("rays rising glory radiant beams")
        .natural(&[GOLD])
        .points("Rays", 16, 6, 48)
        .inner("Centre", 0.0, 0.0, 0.7),
    def("compass_rose", "compass rose", GROUP, compass)
        .tags("wind rose north navigation points nautical")
        .natural(&[GOLD, SILVER])
        .colors(2, "metal", "")
        .points("Main points", 4, 4, 8)
        .inner("Inner radius", 0.16, 0.08, 0.35),
    def("crescent", "crescent", GROUP, |b, p| moon(b, p, 0.0))
        .tags("moon luna islam horns lunel")
        .natural(&[SILVER])
        .inner("Thickness", 0.42, 0.12, 0.9),
    def("increscent", "increscent", GROUP, |b, p| moon(b, p, -90.0))
        .tags("moon luna crescent dexter waxing")
        .natural(&[SILVER])
        .inner("Thickness", 0.42, 0.12, 0.9),
    def("decrescent", "decrescent", GROUP, |b, p| moon(b, p, 90.0))
        .tags("moon luna crescent sinister waning flag")
        .natural(&[SILVER])
        .inner("Thickness", 0.42, 0.12, 0.9),
    def("star_and_crescent", "star and crescent", GROUP, star_and_crescent)
        .plural("stars and crescents")
        .tags("islam turkey tunisia pakistan ottoman moon muslim")
        .natural(&[SILVER, SILVER])
        .points("Star points", 5, 4, 12)
        .inner("Thickness", 0.36, 0.15, 0.7),
    def("shooting_star", "shooting star", GROUP, shooting_star)
        .tags("comet meteor falling tail blazing")
        .natural(&[GOLD])
        .points("Points", 5, 4, 12),
];

/// Star outline whose sides bow inwards, plus the two planes of every point.
pub fn carved_star(n: u32, r: f64, inner: f64, bow: f64) -> (BezPath, Vec<(BezPath, Vec2)>) {
    let step = 360.0 / n as f64;
    let mut body = BezPath::new();
    let mut planes = vec![];
    for (i, a) in around(n).enumerate() {
        let (l, tip, rt) = (polar(r * inner, a - step / 2.0), polar(r, a), polar(r * inner, a + step / 2.0));
        let ctrl = |notch: Point| (tip.midpoint(notch).to_vec2() * (1.0 - bow)).to_point();
        if i == 0 {
            body.move_to(l);
        }
        body.quad_to(ctrl(l), tip);
        body.quad_to(ctrl(rt), rt);
        for (notch, side) in [(l, -90.0), (rt, 90.0)] {
            let mut p = BezPath::new();
            p.move_to(Point::ORIGIN);
            p.line_to(tip);
            p.quad_to(ctrl(notch), notch);
            p.close_path();
            planes.push((p, heading(a + side)));
        }
    }
    body.close_path();
    (body, planes)
}

/// Cuts a round hole through a body and its planes.
fn pierce(body: BezPath, planes: Vec<(BezPath, Vec2)>, r: f64) -> (BezPath, Vec<(BezPath, Vec2)>) {
    let hole = circle(Point::ORIGIN, r);
    let mut open = body;
    open.extend(hole.reverse_subpaths());
    (open, planes.into_iter().map(|(p, n)| (cut(&p, &hole), n)).collect())
}

fn mullet(b: &mut Build, p: &P) {
    let (mut body, mut planes) = carved_star(p.n, 500.0, p.inner, 0.07);
    if p.pierced {
        (body, planes) = pierce(body, planes, 500.0 * p.inner * 0.42);
    }
    b.carved(&body, &planes);
}

fn star(b: &mut Build, p: &P) {
    let mut body = crate::geom::star(Point::ORIGIN, 500.0, p.n, p.inner);
    if p.pierced {
        body.extend(circle(Point::ORIGIN, 500.0 * p.inner * 0.42).reverse_subpaths());
    }
    b.main(&body);
}

fn nautical(b: &mut Build, p: &P) {
    let (body, planes) = carved_star(p.n, 500.0, p.inner, 0.05);
    b.fill(&body, Role::Main);
    for (half, _) in planes.iter().skip(1).step_by(2) {
        b.second(half);
    }
    for (half, _) in planes.iter().step_by(2) {
        b.edge(half);
    }
    b.edge(&body);
}

/// A flame-like ray from radius `r0` to `r1`, bending `sway` to the side; returns outline and spine.
fn wavy_ray(a: f64, r0: f64, r1: f64, half: f64, sway: f64) -> (BezPath, Vec<Point>) {
    let spine = sample(12, |t| {
        let r = r0 + (r1 - r0) * t;
        let off = sway * (t * std::f64::consts::TAU * 0.92).sin() * (1.0 - 0.45 * t);
        let c = polar(r, a);
        c + heading(a + 90.0) * off
    });
    (swell(&spine, |t| half * (1.0 - t).powf(0.72) * (1.0 + 0.16 * (t * 6.0).sin())), spine)
}

fn estoile(b: &mut Build, p: &P) {
    let half = 500.0 * p.inner * (180.0 / p.n as f64).to_radians().tan() * 1.18;
    let mut body = circle(Point::ORIGIN, 500.0 * p.inner * 0.98);
    let mut spines = vec![];
    let start = 500.0 * p.inner * 0.8;
    for a in around(p.n) {
        let (ray, spine) = wavy_ray(a, start, 500.0, half, 26.0);
        body = join(&body, &ray);
        spines.push(spine);
    }
    if p.pierced {
        body = cut(&body, &circle(Point::ORIGIN, 500.0 * p.inner * 0.45));
    }
    b.main(&body);
    for s in &spines {
        b.fill(&swell(&s[..10], |t| 4.5 * (1.0 - t) + 0.6), Role::Line);
    }
}

fn sun(b: &mut Build, p: &P) {
    let disc = 500.0 * p.inner;
    let pitch = 360.0 / p.n as f64;
    let half = disc * (pitch / 2.0).to_radians().tan() * 1.02;
    for (i, a) in around(p.n).enumerate() {
        if i % 2 == 1 {
            let (ray, spine) = wavy_ray(a, disc * 0.92, 486.0, half * 0.98, 15.0);
            b.main(&ray);
            b.fill(&swell(&spine[1..11], |t| 3.2 * (1.0 - t) + 0.5), Role::Line);
        }
    }
    for a in around(p.n).step_by(2) {
        let (l, r, tip) = (polar(disc * 0.95, a - pitch * 0.5), polar(disc * 0.95, a + pitch * 0.5), polar(500.0, a));
        let side = |q: Point| {
            let mut s = BezPath::new();
            s.move_to(polar(disc * 0.9, a));
            s.line_to(tip);
            s.quad_to((tip.midpoint(q).to_vec2() * 0.985).to_point(), q);
            s.close_path();
            s
        };
        let mut body = BezPath::new();
        body.move_to(l);
        body.quad_to((tip.midpoint(l).to_vec2() * 0.985).to_point(), tip);
        body.quad_to((tip.midpoint(r).to_vec2() * 0.985).to_point(), r);
        body.close_path();
        b.carved(&body, &[(side(l), heading(a - 90.0)), (side(r), heading(a + 90.0))]);
    }
    b.main(&circle(Point::ORIGIN, disc));
    b.line(&circle(Point::ORIGIN, disc * 0.9), 4.0);
    b.second(&circle(Point::ORIGIN, disc * 0.8));
    let (rose, planes) = carved_star(8, disc * 0.68, 0.42, 0.08);
    b.carved(&rose, &planes);
}

fn rayed_sun(b: &mut Build, p: &P) {
    let disc = 500.0 * p.inner;
    let pitch = 360.0 / p.n as f64;
    for a in around(p.n) {
        let (l, r, tip) = (polar(disc * 1.1, a - pitch * 0.4), polar(disc * 1.1, a + pitch * 0.4), polar(500.0, a));
        let base = polar(disc * 1.1, a);
        let tri = |a: Point, b: Point, c: Point| crate::geom::polygon(&[a, b, c]);
        b.carved(&tri(l, tip, r), &[(tri(base, l, tip), heading(a - 90.0)), (tri(base, tip, r), heading(a + 90.0))]);
    }
    b.main(&circle(Point::ORIGIN, disc));
    b.line(&circle(Point::ORIGIN, disc * 0.88), 3.6);
}

fn sunburst(b: &mut Build, p: &P) {
    let (r0, half) = (500.0 * p.inner, 90.0 / p.n as f64);
    for a in around(p.n) {
        let mut ray = BezPath::new();
        ray.move_to(polar(r0, a - half));
        ray.line_to(polar(500.0, a - half));
        // The outer edge follows the circle.
        let k = 1.0 / half.to_radians().cos();
        ray.quad_to(polar(500.0 * k, a), polar(500.0, a + half));
        ray.line_to(polar(r0, a + half));
        ray.close_path();
        b.main(&ray);
    }
}

fn compass(b: &mut Build, p: &P) {
    let band = ring(372.0, 336.0);
    b.main(&band);
    let ticks = p.n * 8;
    for (i, a) in around(ticks).enumerate() {
        let mut t = BezPath::new();
        t.move_to(polar(if i % 2 == 0 { 340.0 } else { 350.0 }, a));
        t.line_to(polar(368.0, a));
        b.line(&t, if i % 2 == 0 { 4.0 } else { 2.4 });
    }
    let pitch = 360.0 / p.n as f64;
    let mut star = |r: f64, turned: f64, inner: f64| {
        for a in around(p.n).map(|a| a + turned) {
            let (l, tip, rt) = (polar(500.0 * inner, a - pitch / 2.0), polar(r, a), polar(500.0 * inner, a + pitch / 2.0));
            let half = |q: Point| crate::geom::polygon(&[Point::ORIGIN, tip, q]);
            let (left, right) = (half(l), half(rt));
            b.main(&left);
            b.plane(&left, heading(a - 90.0));
            b.second(&right);
            b.plane(&right, heading(a + 90.0));
            b.edge(&left);
            b.edge(&right);
        }
    };
    star(300.0, pitch / 2.0, p.inner * 0.85);
    star(500.0, 0.0, p.inner);
    b.main(&circle(Point::ORIGIN, 30.0));
}

/// Horns at the top, then turned. `inner` is the greatest thickness as a share of the radius.
fn crescent_parts(inner: f64, r: f64) -> [BezPath; 2] {
    // Horn tips sit at this angle from the top; the thinner the moon, the wider it opens.
    let tip = 20.0 + 14.0 * (1.0 - inner);
    let (a, z) = (polar(r, -tip), polar(r, tip));
    let bottom = r;
    let arc = |low: f64| {
        // Circle through both tips and (0, low).
        let (hx, hy) = (z.x, z.y);
        let cy = (low * low - hx * hx - hy * hy) / (2.0 * (low - hy));
        let rad = low - cy;
        let half = (hx.atan2(-(hy - cy))).abs();
        let sweep = std::f64::consts::TAU - 2.0 * half;
        sample(110, |t| {
            let ang = -half - sweep * t;
            Point::new(rad * ang.sin(), cy - rad * ang.cos())
        })
    };
    let (outer, hollow, ridge) = (arc(bottom), arc(bottom - 2.0 * r * inner * 0.5), arc(bottom - r * inner * 0.52));
    let band = |x: &[Point], y: &[Point]| {
        let mut p = BezPath::new();
        p.move_to(a);
        x[1..].iter().for_each(|q| p.line_to(*q));
        y.iter().rev().skip(1).for_each(|q| p.line_to(*q));
        p.close_path();
        p
    };
    [band(&outer, &ridge), band(&ridge, &hollow)]
}

fn put_moon(b: &mut Build, inner: f64, r: f64, deg: f64, at: Point) {
    let [low, high] = crescent_parts(inner, r).map(|p| moved(&turn(&p, deg), at));
    let body = join(&low, &high);
    b.carved(&body, &[(low, heading(deg + 180.0)), (high, heading(deg))]);
}

fn moon(b: &mut Build, p: &P, deg: f64) {
    put_moon(b, p.inner, 500.0, deg, Point::ORIGIN);
}

fn star_and_crescent(b: &mut Build, p: &P) {
    put_moon(b, p.inner, 500.0, 90.0, Point::ORIGIN);
    let r = 500.0 * (1.0 - p.inner * 0.5);
    let size = r * 0.44;
    let (body, planes) = carved_star(p.n, size, 0.4, 0.05);
    let at = pt(500.0 - size * 0.62, 0.0);
    let place = |q: &BezPath| moved(&turn(q, -90.0), at);
    // A quarter turn to the left.
    let planes: Vec<_> = planes.iter().map(|(q, n)| (place(q), Vec2::new(n.y, -n.x))).collect();
    b.carved(&place(&body), &planes);
}

fn shooting_star(b: &mut Build, p: &P) {
    let head = pt(-150.0, -150.0);
    for (bend, len, w) in [(-0.34, 0.8, 34.0), (0.34, 0.8, 34.0), (0.0, 1.0, 52.0)] {
        let spine = sample(14, |t| {
            let along = 780.0 * len * t;
            let side = bend * 420.0 * (t * 1.5).sin() + 14.0 * (t * 9.0).sin() * t;
            head + heading(135.0) * along + heading(45.0) * side
        });
        b.main(&swell(&spine, |t| w * (1.0 - t).powf(0.8) + 1.0));
        b.fill(&swell(&spine[3..12], |t| 5.0 * (1.0 - t) + 0.5), Role::Line);
    }
    let (body, planes) = carved_star(p.n, 270.0, 0.42, 0.08);
    let planes: Vec<_> = planes.into_iter().map(|(q, n)| (moved(&q, head), n)).collect();
    b.carved(&moved(&body, head), &planes);
}
