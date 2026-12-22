//! Wheels, gears, atoms, snowflakes and symbols.

use super::build::*;
use super::{def, Build, Def, BLACK, BLUE, GOLD, P, RED, STEEL, STONE, WHITE, WOOD};
use crate::charges::Role;
use crate::color::Rgb;
use crate::geom::polygon;
use kurbo::{Affine, BezPath, Point};
use std::f64::consts::TAU;

pub const DEFS: &[Def] = &[
    def("gear", "cog wheel", "Tools", gear)
        .tags("gear machine industry cogwheel engineering")
        .natural(&[STEEL])
        .points("Teeth", 12, 6, 48)
        .inner("Opening", 0.52, 0.1, 0.72),
    def("wheel", "wheel", "Tools", wheel)
        .tags("cart waggon spokes catherine")
        .natural(&[WOOD, STEEL])
        .colors(2, "metal", "")
        .points("Spokes", 8, 3, 24)
        .inner("Rim", 0.16, 0.06, 0.4),
    def("ships_wheel", "ship's wheel", "Ships", helm)
        .tags("helm steering nautical sailor")
        .natural(&[WOOD, GOLD])
        .colors(2, "metal", "")
        .points("Spokes", 8, 4, 12),
    def("dharmachakra", "Dharma wheel", "Faith", dharma)
        .tags("buddhism wheel of law eight spokes sikkim")
        .natural(&[GOLD])
        .points("Spokes", 8, 4, 24),
    def("ashoka_chakra", "Ashoka chakra", "Faith", ashoka)
        .tags("india wheel 24 spokes navy blue flag")
        .natural(&[BLUE])
        .points("Spokes", 24, 8, 36),
    def("atom", "atom", "Science", atom)
        .tags("orbits nucleus electrons nuclear physics")
        .natural(&[STEEL, RED])
        .colors(2, "gules", "")
        .points("Orbits", 3, 2, 6),
    def("snowflake", "snowflake", "Land and weather", snowflake)
        .tags("ice winter crystal frost snow")
        .natural(&[Rgb::hex(0xbcd7e6)])
        .points("Side branches", 3, 1, 5),
    def("yin_yang", "taijitu", "Faith", yin_yang)
        .tags("yin yang tao daoism balance")
        .natural(&[BLACK, WHITE])
        .colors(2, "argent", ""),
    def("taegeuk", "taegeuk", "Faith", taegeuk)
        .tags("korea yin yang tomoe red blue")
        .natural(&[Rgb::hex(0xb02a30), Rgb::hex(0x1f4e8c)])
        .colors(2, "azure", "")
        .points("Lobes", 2, 2, 5),
    def("cross_celtic", "Celtic cross", "Crosses", celtic)
        .plural("Celtic crosses")
        .tags("ireland high cross ring stone irish")
        .natural(&[STONE]),
    def("cross_orthodox", "Orthodox cross", "Crosses", orthodox)
        .plural("Orthodox crosses")
        .tags("russian suppedaneum slavic three bars")
        .natural(&[GOLD]),
    def("cross_patriarchal", "patriarchal cross", "Crosses", patriarchal)
        .plural("patriarchal crosses")
        .tags("lorraine double hungary slovakia archbishop two bars")
        .natural(&[GOLD])
        .points("Bars", 2, 2, 3),
    def("crosshair", "ring and pellets", "Geometric", pellets)
        .plural("rings of pellets")
        .tags("dots circle bezants beads")
        .natural(&[GOLD])
        .points("Pellets", 12, 4, 32)
        .inner("Pellet size", 0.5, 0.2, 0.9),
];

fn gear(b: &mut Build, p: &P) {
    let pitch = 360.0 / p.n as f64;
    let depth = (900.0 / p.n as f64).clamp(34.0, 96.0);
    let root = 500.0 - depth;
    let mut body = BezPath::new();
    for (i, a) in around(p.n).enumerate() {
        let mut flank = |r: f64, k: f64, first: bool| {
            let q = polar(r, a + pitch * k);
            if first { body.move_to(q) } else { body.line_to(q) }
        };
        flank(root, -0.31, i == 0);
        flank(500.0, -0.19, false);
        flank(500.0, 0.19, false);
        flank(root, 0.31, false);
        let mid = polar(root * 0.985, a + pitch * 0.5);
        body.quad_to(mid, polar(root, a + pitch * 0.69));
    }
    body.close_path();
    let hole = root * p.inner;
    let spokes = p.inner > 0.4;
    body.extend(circle(Point::ORIGIN, hole).reverse_subpaths());
    let mut whole = body;
    if spokes {
        let hub = ring(hole * 0.46, hole * 0.2);
        for a in around(5) {
            let mut s = BezPath::new();
            let (x, y) = (hole * 0.13, hole * 0.17);
            s.move_to((-y, -hole * 1.05));
            s.quad_to((-x * 0.7, -hole * 0.7), (-y, -hole * 0.38));
            s.line_to((y, -hole * 0.38));
            s.quad_to((x * 0.7, -hole * 0.7), (y, -hole * 1.05));
            s.close_path();
            whole = join(&whole, &turn(&s, a));
        }
        whole = join(&whole, &hub);
    }
    b.main(&whole);
    let rim = (root + hole) / 2.0;
    b.line(&circle(Point::ORIGIN, rim + (root - hole) * 0.28), 2.8);
    b.line(&circle(Point::ORIGIN, rim - (root - hole) * 0.3), 2.8);
}

fn wheel(b: &mut Build, p: &P) {
    let rim = 500.0 * p.inner;
    let inner = 500.0 - rim;
    let w = (900.0 / p.n as f64 * 0.42).clamp(13.0, 40.0);
    for a in around(p.n) {
        let mut s = BezPath::new();
        s.move_to((-w, -40.0));
        s.curve_to((-w * 0.5, -inner * 0.4), (-w * 1.5, -inner * 0.6), (-w * 0.8, -inner - 8.0));
        s.line_to((w * 0.8, -inner - 8.0));
        s.curve_to((w * 1.5, -inner * 0.6), (w * 0.5, -inner * 0.4), (w, -40.0));
        s.close_path();
        let s = turn(&s, a);
        b.fill(&s, Role::Main);
        b.plane(&common(&s, &half_plane(a, false)), heading(a - 90.0));
        b.plane(&common(&s, &half_plane(a, true)), heading(a + 90.0));
        b.edge(&s);
    }
    b.main(&ring(500.0, inner));
    b.line(&circle(Point::ORIGIN, inner + rim * 0.72), 3.2);
    let felloes = if p.n % 2 == 0 { p.n / 2 } else { p.n };
    for a in around(felloes) {
        let mut j = BezPath::new();
        let at = a + 180.0 / p.n as f64;
        j.move_to(polar(inner, at));
        j.line_to(polar(inner + rim * 0.72, at));
        b.line(&j, 3.2);
    }
    b.main(&circle(Point::ORIGIN, 92.0));
    b.second(&circle(Point::ORIGIN, 50.0));
}

fn helm(b: &mut Build, p: &P) {
    for a in around(p.n) {
        // Turned handle: neck, grip and knob.
        let half = [(13.0, 60.0), (22.0, 130.0), (12.0, 190.0), (20.0, 236.0), (14.0, 262.0), (14.0, 356.0), (24.0, 372.0), (13.0, 392.0), (25.0, 446.0), (14.0, 488.0), (0.0, 500.0)];
        let mut pts: Vec<Point> = half.iter().map(|&(x, y)| pt(x, -y)).collect();
        pts.extend(half[..half.len() - 1].iter().rev().map(|&(x, y)| pt(-x, -y)));
        let s = turn(&smooth(&pts, true), a);
        b.fill(&s, Role::Main);
        b.plane(&common(&s, &half_plane(a, false)), heading(a - 90.0));
        b.plane(&common(&s, &half_plane(a, true)), heading(a + 90.0));
        b.edge(&s);
    }
    b.main(&ring(368.0, 276.0));
    b.second(&ring(340.0, 304.0));
    for a in around(p.n) {
        b.fill(&circle(polar(322.0, a), 9.0), Role::Line);
    }
    b.main(&circle(Point::ORIGIN, 96.0));
    b.second(&circle(Point::ORIGIN, 58.0));
    b.fill(&circle(Point::ORIGIN, 14.0), Role::Line);
}

fn dharma(b: &mut Build, p: &P) {
    for a in around(p.n) {
        let knob = moved(&path("M-34 0C-40 -26 -26 -44 0 -66C26 -44 40 -26 34 0Z"), pt(0.0, -434.0));
        b.main(&turn(&knob, a));
        let mut s = BezPath::new();
        s.move_to((-11.0, -90.0));
        s.curve_to((-14.0, -190.0), (-40.0, -210.0), (-13.0, -352.0));
        s.line_to((13.0, -352.0));
        s.curve_to((40.0, -210.0), (14.0, -190.0), (11.0, -90.0));
        s.close_path();
        let s = turn(&s, a);
        b.fill(&s, Role::Main);
        b.plane(&common(&s, &half_plane(a, false)), heading(a - 90.0));
        b.plane(&common(&s, &half_plane(a, true)), heading(a + 90.0));
        b.edge(&s);
    }
    b.main(&ring(440.0, 342.0));
    b.line(&circle(Point::ORIGIN, 418.0), 2.8);
    b.line(&circle(Point::ORIGIN, 364.0), 2.8);
    for a in around(p.n * 2) {
        b.fill(&circle(polar(391.0, a + 90.0 / p.n as f64), 9.0), Role::Line);
    }
    b.main(&circle(Point::ORIGIN, 128.0));
    b.line(&circle(Point::ORIGIN, 106.0), 2.6);
    // Three turning jewels.
    for a in around(3) {
        b.line(&turn(&(Affine::scale(0.2) * comma(3)), a), 2.8);
    }
}

/// Drawn to the proportions of the Indian flag code.
fn ashoka(b: &mut Build, p: &P) {
    b.main(&ring(500.0, 425.0));
    let pitch = 360.0 / p.n as f64;
    for a in around(p.n) {
        let s = polygon(&[pt(0.0, -60.0), pt(17.0, -238.0), pt(0.0, -430.0), pt(-17.0, -238.0)]);
        b.main(&turn(&s, a));
        b.main(&circle(polar(425.0, a + pitch / 2.0), 19.0));
    }
    b.main(&circle(Point::ORIGIN, 92.0));
}

fn atom(b: &mut Build, p: &P) {
    let orbit = |deg: f64| -> Vec<Point> {
        let turned = Affine::rotate(deg.to_radians());
        closed(140, |t| turned * pt(172.0 * t.sin(), -480.0 * t.cos()))
    };
    let angles: Vec<f64> = (0..p.n).map(|i| 180.0 * i as f64 / p.n as f64).collect();
    let orbits: Vec<_> = angles.iter().map(|a| orbit(*a)).collect();
    weave(b, &orbits, 12.0, Role::Main);
    b.second(&circle(Point::ORIGIN, 74.0));
    b.fill(&circle(pt(-24.0, -26.0), 17.0), Role::White);
    for (i, o) in orbits.iter().enumerate() {
        b.second(&circle(o[(18 + 47 * i) % 140], 32.0));
    }
}

fn snowflake(b: &mut Build, p: &P) {
    let mut arm = swell(&sample(8, |t| pt(0.0, -500.0 * t)), |t| 21.0 - 4.0 * t);
    let bar = |y: f64, len: f64| {
        let line = |s: f64| swell(&sample(6, |t| pt(s * len * 0.79 * t, -y - len * 0.61 * t)), |t| 18.0 - 6.0 * t);
        join(&line(1.0), &line(-1.0))
    };
    for i in 0..p.n {
        let k = (i as f64 + 0.62) / p.n as f64;
        arm = join(&arm, &bar(130.0 + 300.0 * k, 190.0 * (1.12 - 0.72 * k)));
    }
    let gem = polygon(&[pt(0.0, -500.0), pt(30.0, -462.0), pt(0.0, -410.0), pt(-30.0, -462.0)]);
    arm = join(&arm, &gem);
    let plate = polygon(&around(6).map(|a| polar(124.0, a + 30.0)).collect::<Vec<_>>());
    let hole = polygon(&around(6).map(|a| polar(72.0, a + 30.0)).collect::<Vec<_>>());
    let body = around(6).fold(plate, |acc, a| join(&acc, &turn(&arm, a)));
    let body = cut(&body, &hole);
    b.fill(&body, Role::Main);
    for a in around(6) {
        let sector = polygon(&[Point::ORIGIN, polar(900.0, a - 30.0), polar(900.0, a)]);
        b.plane(&common(&body, &sector), heading(a - 90.0));
        b.plane(&common(&body, &turn(&mirror(&turn(&sector, -a)), a)), heading(a + 90.0));
    }
    b.edge(&body);
}

/// One of `n` commas that make up a disc; its head starts at angle zero.
fn comma(n: u32) -> BezPath {
    // Blades that lag behind towards the centre.
    let edge = |from: f64| sample(60, |t| polar(500.0 * t, from + (150.0 / n as f64 + 20.0) * (1.0 - t)));
    let sweep = 360.0 / n as f64;
    if n == 2 {
        return path("M0 -500A500 500 0 0 1 0 500A250 250 0 0 1 0 0A250 250 0 0 0 0 -500Z");
    }
    let (a, mut z) = (edge(0.0), edge(sweep));
    z.reverse();
    let mut pts = a;
    pts.extend(sample(40, |t| polar(500.0, sweep * t)));
    pts.extend(z);
    polygon(&pts)
}

fn yin_yang(b: &mut Build, _: &P) {
    b.second(&circle(Point::ORIGIN, 500.0));
    // The dark half lies to the viewer's left with its head at the bottom.
    b.fill(&turn(&comma(2), 180.0), Role::Main);
    b.second(&circle(pt(0.0, -250.0), 72.0));
    b.main(&circle(pt(0.0, 250.0), 72.0));
    b.edge(&circle(Point::ORIGIN, 500.0));
}

fn taegeuk(b: &mut Build, p: &P) {
    if p.n == 2 {
        // Korean flag: red above with its head on the left, along the falling diagonal of a 3:2 field.
        let red = path("M-416 -277.4A250 250 0 0 0 0 0A250 250 0 0 1 416 277.4A500 500 0 0 0 -416 -277.4Z");
        b.main(&red);
        b.second(&turn(&red, 180.0));
    } else {
        for (i, a) in around(p.n).enumerate() {
            let q = turn(&comma(p.n), a - 30.0);
            if i % 2 == 0 { b.main(&q) } else { b.second(&q) }
        }
    }
    b.edge(&circle(Point::ORIGIN, 500.0));
}

/// Upright and bars with flared ends, all in one piece.
fn flared_bar(len: f64, w: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((-len, -w * 1.5));
    p.curve_to((-len * 0.8, -w), (-len * 0.4, -w), (0.0, -w));
    p.curve_to((len * 0.4, -w), (len * 0.8, -w), (len, -w * 1.5));
    p.quad_to((len * 0.97, 0.0), (len, w * 1.5));
    p.curve_to((len * 0.8, w), (len * 0.4, w), (0.0, w));
    p.curve_to((-len * 0.4, w), (-len * 0.8, w), (-len, w * 1.5));
    p.quad_to((-len * 0.97, 0.0), (-len, -w * 1.5));
    p.close_path();
    p
}

fn barred(b: &mut Build, bars: &[(f64, f64, f64)]) {
    let w = 40.0;
    let mut body = turn(&flared_bar(500.0, w), 90.0);
    let mut ridges = vec![BezPath::from_vec(vec![kurbo::PathEl::MoveTo(pt(0.0, -440.0)), kurbo::PathEl::LineTo(pt(0.0, 440.0))])];
    for &(y, len, deg) in bars {
        let at = |p: BezPath| moved(&turn(&p, deg), pt(0.0, y));
        body = join(&body, &at(flared_bar(len, w)));
        ridges.push(at(swell(&[pt(-len * 0.86, 0.0), pt(0.0, 0.0), pt(len * 0.86, 0.0)], |_| 0.8)));
    }
    b.main(&body);
    let inner = crate::geom::inset(&body, 13.0);
    b.line(&inner, 2.6);
}

fn orthodox(b: &mut Build, _: &P) {
    barred(b, &[(-330.0, 135.0, 0.0), (-160.0, 285.0, 0.0), (225.0, 170.0, 24.0)]);
}

fn patriarchal(b: &mut Build, p: &P) {
    if p.n == 3 {
        barred(b, &[(-340.0, 130.0, 0.0), (-190.0, 215.0, 0.0), (-20.0, 300.0, 0.0)]);
    } else {
        barred(b, &[(-290.0, 185.0, 0.0), (-60.0, 290.0, 0.0)]);
    }
}

fn celtic(b: &mut Build, _: &P) {
    let c = pt(0.0, -190.0);
    let halo = moved(&ring(232.0, 172.0), c);
    b.main(&halo);
    b.line(&moved(&circle(Point::ORIGIN, 214.0), c), 2.4);
    b.line(&moved(&circle(Point::ORIGIN, 190.0), c), 2.4);
    // Waisted limbs, so that the ring stands clear of the angles.
    let limb = |len: f64, tip: f64| {
        let mut p = BezPath::new();
        p.move_to((44.0, -44.0));
        p.quad_to((50.0, -len * 0.5), (tip, -len));
        p.line_to((-tip, -len));
        p.quad_to((-50.0, -len * 0.5), (-44.0, -44.0));
        p.line_to((0.0, 20.0));
        p.close_path();
        p
    };
    let mut body = limb(310.0, 84.0);
    body = join(&body, &turn(&limb(320.0, 84.0), 90.0));
    body = join(&body, &turn(&limb(320.0, 84.0), 270.0));
    body = join(&body, &turn(&limb(600.0, 104.0), 180.0));
    let body = moved(&body, c);
    b.main(&body);
    let foot = polygon(&[pt(-150.0, 410.0), pt(150.0, 410.0), pt(182.0, 500.0), pt(-182.0, 500.0)]);
    b.main(&foot);
    let panel = crate::geom::inset(&body, 16.0);
    b.line(&panel, 2.8);
    // Plait down the shaft and a knot at the crossing.
    let strand = |phase: f64| sample(80, |t| pt(24.0 * (t * TAU * 2.5 + phase).cos(), -70.0 + 420.0 * t));
    for ph in [0.0, std::f64::consts::PI] {
        b.fill(&swell(&strand(ph), |_| 5.5), Role::Line);
    }
    b.line(&moved(&circle(Point::ORIGIN, 44.0), c), 3.4);
    b.fill(&moved(&circle(Point::ORIGIN, 15.0), c), Role::Line);
}

fn pellets(b: &mut Build, p: &P) {
    let pitch = (180.0 / p.n as f64).to_radians().sin();
    let k = pitch * (0.4 + 0.58 * p.inner);
    let r = 500.0 / (1.0 + k);
    for a in around(p.n) {
        let c = polar(r, a);
        b.main(&circle(c, r * k));
        b.fill(&circle(c + heading(-37.0) * (r * k * 0.36), r * k * 0.24), Role::Light);
    }
}
