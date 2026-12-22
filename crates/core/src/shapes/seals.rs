//! Seals, badges, patches and labels.

use super::{arc_to, draw, ellipse, mirrored, rounded, Drawn, Entry, Size};
use crate::svg::parse_d;
use kurbo::{Affine, BezPath, Point, Vec2};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};

const GROUP: &str = "Seals and badges";

const fn seal(id: &'static str, name: &'static str, param: Option<&'static str>, f: fn(Size) -> Drawn) -> Entry {
    draw(id, name, GROUP, None, param, f)
}

const fn label(id: &'static str, name: &'static str, ratio: f64, param: Option<&'static str>, f: fn(Size) -> Drawn) -> Entry {
    draw(id, name, GROUP, Some(ratio), param, f)
}

const ROUNDING: Option<&str> = Some("Corner rounding");
const TEETH: Option<&str> = Some("Number of teeth");
const PETALS: Option<&str> = Some("Lobe fullness");

pub(super) const ENTRIES: &[Entry] = &[
    seal("circle", "Circle", None, |s| ellipse(s.w, s.h)),
    label("ellipse", "Ellipse", 1.4, None, |s| ellipse(s.w, s.h)),
    label("squircle", "Squircle", 1.0, Some("Squareness"), squircle),
    seal("triangle", "Triangle", ROUNDING, |s| ngon(s, 3, -FRAC_PI_2)),
    seal("triangle_down", "Inverted triangle", ROUNDING, |s| ngon(s, 3, FRAC_PI_2)),
    seal("diamond", "Diamond", ROUNDING, |s| ngon(s, 4, -FRAC_PI_2)),
    seal("pentagon", "Pentagon", ROUNDING, |s| ngon(s, 5, -FRAC_PI_2)),
    seal("hexagon", "Hexagon", ROUNDING, |s| ngon(s, 6, -FRAC_PI_2)),
    seal("hexagon_flat", "Hexagon, flat top", ROUNDING, |s| ngon(s, 6, 0.0)),
    seal("octagon", "Octagon", ROUNDING, |s| ngon(s, 8, PI / 8.0)),
    seal("vesica", "Vesica (ecclesiastical)", Some("Length"), vesica),
    seal("scalloped_seal", "Scalloped seal", Some("Number of scallops"), scalloped),
    seal("starburst", "Starburst seal", TEETH, |s| burst(12 + (s.param * 40.0).round() as u32, 0.9)),
    seal("notary", "Notary seal", TEETH, |s| burst(40 + (s.param * 64.0).round() as u32, 0.955)),
    seal("sunburst", "Sunburst", Some("Number of rays"), sunburst),
    seal("bottle_cap", "Crimped cap", Some("Number of crimps"), crimped),
    seal("gear", "Gear", TEETH, gear),
    seal("cog", "Cog badge", TEETH, cog),
    seal("rosette", "Rosette", Some("Number of petals"), rosette),
    seal("trefoil", "Trefoil", PETALS, |s| foil(s, 3)),
    seal("quatrefoil", "Quatrefoil", PETALS, |s| foil(s, 4)),
    seal("quatrefoil_barbed", "Barbed quatrefoil", PETALS, barbed),
    seal("cinquefoil", "Cinquefoil", PETALS, |s| foil(s, 5)),
    seal("sexfoil", "Sexfoil", PETALS, |s| foil(s, 6)),
    seal("octofoil", "Octofoil", PETALS, |s| foil(s, 8)),
    seal("star_badge", "Star", Some("Fullness"), star_badge),
    seal("sheriff", "Sheriff's star", Some("Fullness"), sheriff),
    seal("cross_badge", "Cross pattée", Some("Flare"), cross_badge),
    seal("cartouche", "Scroll cartouche", Some("Length"), |s| half_art(CARTOUCHE, 62.0, s)),
    seal("wings", "Winged shield", None, |_| (mirrored(&parse_d(WINGS)), Some(Point::new(0.0, 44.0)))),
    seal("arch", "Arch", Some("Shoulders"), arch),
    seal("tombstone", "Shouldered arch", Some("Length"), |s| half_art("M0 0C20 0 34 13 34 31H42C47 31 50 34 50 39V125H0", 66.0, s)),
    seal("keystone", "Keystone", Some("Taper"), keystone),
    seal("rocker", "Rocker patch", Some("Curve"), rocker),
    label("stamp", "Postage stamp", 0.8, Some("Number of perforations"), stamp),
    label("ticket", "Ticket", 1.9, Some("Corner bite"), ticket),
    label("plaque", "Plaque", 1.5, Some("Corner size"), plaque),
    label("label_bracket", "Bracketed label", 1.7, Some("Corner size"), bracketed),
    label("tag", "Luggage tag", 1.7, Some("Corner cut"), tag),
];

const CARTOUCHE: &str = "M0 -4C3 3 10 5 18 2C22 0.5 26 -2 31 -2C30 3 31 7 35 11C41 16 44 21 46 29C48 31 51 33 54 33C51 39 49 48 49 60C49 72 51 81 54 87C51 87 48 89 46 91C44 99 41 104 35 109C31 113 30 117 31 122C26 122 22 119.5 18 118C10 115 3 117 0 124";
const WINGS: &str = "M0 4C6 9 12 9.5 18 5C19 10 20 15 20 21C24 8 36 -4 52 -6C70 -8 88 -6 100 -12C100 0 94 8 84 11C88 13 93 13 97 12C94 23 85 29 75 30C79 32.5 84 33 88 32C84 42 74 46.5 64 46C67 49 72 50.5 76 50C70 59 60 61.5 50 59.5C52 63 56 65.5 60 66C52 72 40 71 31 64C27 62 23 60 21 58C18 76 9 88 0 95";

fn half_art(d: &str, center_y: f64, s: Size) -> Drawn {
    let stretch = Affine::scale_non_uniform(1.0, 1.25f64.powf(s.param * 2.0 - 1.0));
    (stretch * mirrored(&parse_d(d)), Some(stretch * Point::new(0.0, center_y)))
}

fn polar(a: f64, r: f64) -> Point {
    (Vec2::from_angle(a) * r).to_point()
}

/// Regular polygon. Corners are eased a touch at param 0.5 and round off fully towards 1.
fn ngon(s: Size, n: u32, first: f64) -> Drawn {
    let v: Vec<Point> = (0..n).map(|i| polar(first + TAU * i as f64 / n as f64, 500.0)).collect();
    let side = v[0].distance(v[1]);
    let r = side * (0.12 * s.param + 0.38 * (s.param * 2.0 - 1.0).max(0.0));
    // Triangles balance around the centroid, not the middle of the box.
    (rounded(&v, r), Some(Point::ORIGIN))
}

fn squircle(s: Size) -> Drawn {
    let k = 0.62 + 0.38 * s.param;
    let (a, b) = (s.w / 2.0, s.h / 2.0);
    let mut p = BezPath::new();
    p.move_to((0.0, -b));
    p.curve_to((a * k, -b), (a, -b * k), (a, 0.0));
    p.curve_to((a, b * k), (a * k, b), (0.0, b));
    p.curve_to((-a * k, b), (-a, b * k), (-a, 0.0));
    p.curve_to((-a, -b * k), (-a * k, -b), (0.0, -b));
    p.close_path();
    (p, None)
}

/// Pointed oval of two arcs, the shape of bishops' and abbeys' seals.
fn vesica(s: Size) -> Drawn {
    let half = 500.0 * (1.35 + 0.5 * s.param);
    let r = (half * half + 500.0 * 500.0) / 1000.0;
    let a = (half / r).asin();
    let mut p = BezPath::new();
    arc_to(&mut p, Point::new(500.0 - r, 0.0), r, -a, 2.0 * a);
    arc_to(&mut p, Point::new(r - 500.0, 0.0), r, PI - a, 2.0 * a);
    p.close_path();
    (p, None)
}

/// Star with many shallow teeth.
fn burst(n: u32, inner: f64) -> Drawn {
    (crate::geom::star(Point::ORIGIN, 500.0, n, inner), None)
}

/// Alternating long and short rays with hollow sides.
fn sunburst(s: Size) -> Drawn {
    let n = 2 * (6 + (s.param * 12.0).round() as u32);
    let step = TAU / n as f64;
    let mut p = BezPath::new();
    p.move_to(polar(-FRAC_PI_2, 500.0));
    for i in 0..n {
        let a = step * i as f64 - FRAC_PI_2;
        let next = if i % 2 == 0 { 445.0 } else { 500.0 };
        let valley = polar(a + step / 2.0, 385.0);
        p.quad_to(polar(a + step * 0.34, 415.0), valley);
        p.quad_to(polar(a + step * 0.66, 415.0), polar(a + step, next));
    }
    p.close_path();
    (p, Some(Point::ORIGIN))
}

/// `n` outward arcs between points on a circle; `bulge` = 1 gives half circles.
fn arcs(n: u32, bulge: f64) -> BezPath {
    let step = TAU / n as f64;
    let chord = 2.0 * (step / 2.0).sin();
    let h = chord / 2.0 * bulge;
    let r = (chord * chord / 4.0 + h * h) / (2.0 * h);
    let half = (chord / 2.0 / r).min(1.0).asin();
    let mut p = BezPath::new();
    for i in 0..n {
        let a = step * i as f64 - FRAC_PI_2;
        let c = polar(a, (step / 2.0).cos() + h - r);
        arc_to(&mut p, c, r, a - half, 2.0 * half);
    }
    p.close_path();
    p
}

fn scalloped(s: Size) -> Drawn {
    (arcs(8 + 2 * (s.param * 16.0).round() as u32, 0.62), Some(Point::ORIGIN))
}

fn rosette(s: Size) -> Drawn {
    (arcs(6 + (s.param * 8.0).round() as u32, 0.9), Some(Point::ORIGIN))
}

/// Smooth wave all around, crests and troughs alike.
fn crimped(s: Size) -> Drawn {
    let n = 14 + (s.param * 20.0).round() as u32;
    let step = TAU / n as f64;
    let (lo, hi) = (468.0, 500.0);
    // Handles along the tangents of the crests and troughs.
    let handle = |a: f64, r: f64, side: f64| polar(a, r) + Vec2::from_angle(a + FRAC_PI_2) * (side * r * step * 0.19);
    let mut p = BezPath::new();
    p.move_to(polar(-FRAC_PI_2, hi));
    for i in 0..n {
        let a = step * i as f64 - FRAC_PI_2;
        let (mid, next) = (a + step / 2.0, a + step);
        p.curve_to(handle(a, hi, 1.0), handle(mid, lo, -1.0), polar(mid, lo));
        p.curve_to(handle(mid, lo, 1.0), handle(next, hi, -1.0), polar(next, hi));
    }
    p.close_path();
    (p, Some(Point::ORIGIN))
}

/// Teeth from a profile of (fraction of the pitch, radius), corners eased by `ease`.
fn toothed(n: u32, profile: &[(f64, f64)], ease: f64) -> BezPath {
    let step = TAU / n as f64;
    let v: Vec<Point> = (0..n)
        .flat_map(|i| profile.iter().map(move |&(f, r)| polar(step * (i as f64 + f - 0.5) - FRAC_PI_2, r)))
        .collect();
    rounded(&v, ease)
}

fn gear(s: Size) -> Drawn {
    let n = 8 + (s.param * 16.0).round() as u32;
    (toothed(n, &[(0.02, 425.0), (0.22, 428.0), (0.32, 500.0), (0.5, 504.0), (0.68, 500.0), (0.78, 428.0), (0.98, 425.0)], 5.0), Some(Point::ORIGIN))
}

fn cog(s: Size) -> Drawn {
    let n = 6 + (s.param * 12.0).round() as u32;
    (toothed(n, &[(0.0, 432.0), (0.2, 430.0), (0.27, 500.0), (0.73, 500.0), (0.8, 430.0)], 26.0), Some(Point::ORIGIN))
}

/// Where neighbouring lobes of radius `r` centred at distance 1 meet: distance from the middle
/// and the half angle of each lobe's arc.
fn lobes(n: u32, r: f64) -> (f64, f64) {
    let half = PI / n as f64;
    let reach = half.cos() + (r * r - half.sin().powi(2)).max(0.0).sqrt();
    let corner = Point::new(reach * half.cos() - 1.0, reach * half.sin());
    (reach, corner.to_vec2().atan2())
}

fn foil_radius(s: Size, n: u32) -> f64 {
    let half = (PI / n as f64).sin();
    half * (1.015 + 0.3 * s.param)
}

/// `n` round lobes, one at the top.
fn foil(s: Size, n: u32) -> Drawn {
    let r = foil_radius(s, n);
    let (_, open) = lobes(n, r);
    let mut p = BezPath::new();
    for i in 0..n {
        let a = TAU * i as f64 / n as f64 - FRAC_PI_2;
        arc_to(&mut p, polar(a, 1.0), r, a - open, 2.0 * open);
    }
    p.close_path();
    (p, Some(Point::ORIGIN))
}

/// Four lobes with the corners of a square showing between them, as in Gothic tracery.
fn barbed(s: Size) -> Drawn {
    let r = foil_radius(s, 4);
    let (reach, _) = lobes(4, r);
    // Half the square's side; its edges meet the lobes beyond their widest point.
    let c = reach * FRAC_1_SQRT_2 * 1.27;
    let open = FRAC_PI_2 + ((1.0 - c) / r).clamp(-1.0, 1.0).asin();
    let mut p = BezPath::new();
    for i in 0..4 {
        let a = FRAC_PI_2 * (i as f64 - 1.0);
        arc_to(&mut p, polar(a, 1.0), r, a - open, 2.0 * open);
        p.line_to(polar(a + PI / 4.0, c / FRAC_1_SQRT_2));
    }
    p.close_path();
    (p, Some(Point::ORIGIN))
}

/// Five points with slightly hollow flanks.
fn star_badge(s: Size) -> Drawn {
    let inner = 500.0 * (0.36 + 0.28 * s.param);
    let mut p = BezPath::new();
    p.move_to(polar(-FRAC_PI_2, 500.0));
    for i in 0..5 {
        let a = TAU * i as f64 / 5.0 - FRAC_PI_2;
        let (tip, valley, next) = (polar(a, 500.0), polar(a + TAU / 10.0, inner), polar(a + TAU / 5.0, 500.0));
        p.quad_to(tip.lerp(valley, 0.5).lerp(Point::ORIGIN, 0.03), valley);
        p.quad_to(next.lerp(valley, 0.5).lerp(Point::ORIGIN, 0.03), next);
    }
    p.close_path();
    (p, Some(Point::ORIGIN))
}

/// Six points tipped with balls.
fn sheriff(s: Size) -> Drawn {
    let inner = 500.0 * (0.52 + 0.16 * s.param);
    let (ball, open) = (46.0, TAU * 0.34);
    let mut p = BezPath::new();
    for i in 0..6 {
        let a = TAU * i as f64 / 6.0 - FRAC_PI_2;
        arc_to(&mut p, polar(a, 500.0), ball, a - open, 2.0 * open);
        p.line_to(polar(a + TAU / 12.0, inner));
    }
    p.close_path();
    (p, Some(Point::ORIGIN))
}

fn cross_badge(s: Size) -> Drawn {
    let waist = 210.0 - 100.0 * s.param;
    let tip = 330.0;
    let mut p = BezPath::new();
    for i in 0..4 {
        let turn = Affine::rotate(FRAC_PI_2 * i as f64);
        let q = |x: f64, y: f64| turn * Point::new(x, y);
        let start = q(-tip, -500.0);
        if i == 0 { p.move_to(start) } else { p.line_to(start) }
        p.quad_to(q(0.0, -478.0), q(tip, -500.0));
        p.curve_to(q(tip * 0.5, -410.0), q(waist, -300.0), q(waist, -waist));
        p.curve_to(q(300.0, -waist), q(410.0, -tip * 0.5), q(500.0, -tip));
    }
    p.close_path();
    (p, Some(Point::ORIGIN))
}

/// Round-topped panel; `param` moves the springing of the arch.
fn arch(s: Size) -> Drawn {
    let rise = 60.0 * s.param + 20.0;
    let d = format!("M0 0C27.6 0 50 {} 50 {rise}V124H0", rise * 0.448);
    (mirrored(&parse_d(&d)), Some(Point::new(0.0, 64.0)))
}

fn keystone(s: Size) -> Drawn {
    let foot = 50.0 - 26.0 * s.param;
    let v = [(-42.0, 0.0), (42.0, 0.0), (42.0, 9.0), (50.0, 9.0), (50.0, 20.0), (foot, 96.0), (-foot, 96.0), (-50.0, 20.0), (-50.0, 9.0), (-42.0, 9.0)];
    (rounded(&v.map(Point::from), 1.2), Some(Point::new(0.0, 47.0)))
}

/// Curved strip worn above or below a round patch.
fn rocker(s: Size) -> Drawn {
    let half = (20.0 + 65.0 * s.param).to_radians();
    let (outer, inner) = (1.0, 1.0 - 0.46 * half.sin().min(0.85));
    let r = (outer - inner) * 0.12;
    let da = |radius: f64| r / radius;
    let end = -FRAC_PI_2 + half;
    let start = -FRAC_PI_2 - half;
    let mut p = BezPath::new();
    arc_to(&mut p, Point::ORIGIN, outer, start + da(outer), 2.0 * (half - da(outer)));
    p.quad_to(polar(end, outer), polar(end, outer - r));
    p.line_to(polar(end, inner + r));
    p.quad_to(polar(end, inner), polar(end - da(inner), inner));
    arc_to(&mut p, Point::ORIGIN, inner, end - da(inner), -2.0 * (half - da(inner)));
    p.quad_to(polar(start, inner), polar(start, inner + r));
    p.line_to(polar(start, outer - r));
    p.quad_to(polar(start, outer), polar(start + da(outer), outer));
    p.close_path();
    (p, Some(Point::new(0.0, -(outer + inner) / 2.0)))
}

/// Teeth between round holes along all four sides.
fn stamp(s: Size) -> Drawn {
    let across = 7.0 + (s.param * 12.0).round();
    let pitch = s.w.min(s.h) / across;
    let (nx, ny) = ((s.w / pitch).round(), (s.h / pitch).round());
    let r = pitch * 0.29;
    let corners = [(0.0, 0.0), (s.w, 0.0), (s.w, s.h), (0.0, s.h)].map(Point::from);
    let mut p = BezPath::new();
    p.move_to(corners[0]);
    for side in 0..4 {
        let (a, b) = (corners[side], corners[(side + 1) % 4]);
        let n = if side % 2 == 0 { nx } else { ny };
        let heading = (b - a).atan2();
        for i in 1..n as u32 {
            arc_to(&mut p, a.lerp(b, i as f64 / n), r, heading + PI, -PI);
        }
        p.line_to(b);
    }
    p.close_path();
    (p, None)
}

/// Rectangle with `bite`-sized quarter circles taken out of the corners.
fn bitten(w: f64, h: f64, r: f64) -> BezPath {
    let mut p = BezPath::new();
    for (i, (x, y)) in [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].into_iter().enumerate() {
        arc_to(&mut p, Point::new(x, y), r, FRAC_PI_2 * (i as f64 + 1.0), -FRAC_PI_2);
    }
    p.close_path();
    p
}

fn plaque(s: Size) -> Drawn {
    (bitten(s.w, s.h, s.w.min(s.h) * (0.04 + 0.22 * s.param)), None)
}

/// Bitten corners and a round notch in the middle of both short sides.
fn ticket(s: Size) -> Drawn {
    let m = s.w.min(s.h);
    let (r, notch) = (m * (0.03 + 0.14 * s.param), m * 0.1);
    let (w, h) = (s.w, s.h);
    let mut p = BezPath::new();
    arc_to(&mut p, Point::new(0.0, 0.0), r, FRAC_PI_2, -FRAC_PI_2);
    arc_to(&mut p, Point::new(w, 0.0), r, PI, -FRAC_PI_2);
    arc_to(&mut p, Point::new(w, h / 2.0), notch, -FRAC_PI_2, -PI);
    arc_to(&mut p, Point::new(w, h), r, -FRAC_PI_2, -FRAC_PI_2);
    arc_to(&mut p, Point::new(0.0, h), r, 0.0, -FRAC_PI_2);
    arc_to(&mut p, Point::new(0.0, h / 2.0), notch, FRAC_PI_2, -PI);
    p.close_path();
    (p, None)
}

/// Bracket-shaped ends: a step, then a quarter round, like an apothecary's label.
fn bracketed(s: Size) -> Drawn {
    let c = s.w.min(s.h) * (0.05 + 0.2 * s.param);
    let step = c * 0.35;
    let (w, h) = (s.w, s.h);
    let mut p = BezPath::new();
    for (i, (x, y)) in [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].into_iter().enumerate() {
        let turn = Affine::translate((x, y)) * Affine::rotate(FRAC_PI_2 * i as f64);
        let q = |x: f64, y: f64| turn * Point::new(x, y);
        let start = q(0.0, c + step);
        if i == 0 { p.move_to(start) } else { p.line_to(start) }
        p.line_to(q(step, c + step));
        p.curve_to(q(step + c * 0.552, c + step), q(c + step, step + c * 0.552), q(c + step, step));
        p.line_to(q(c + step, 0.0));
    }
    p.close_path();
    (p, None)
}

fn tag(s: Size) -> Drawn {
    let m = s.w.min(s.h);
    let c = m * (0.08 + 0.5 * s.param).min(0.46);
    let v = [(c, 0.0), (s.w, 0.0), (s.w, s.h), (c, s.h), (0.0, s.h - c), (0.0, c)];
    (rounded(&v.map(Point::from), m * 0.05), Some(Point::new(s.w / 2.0 + c * 0.15, s.h / 2.0)))
}
