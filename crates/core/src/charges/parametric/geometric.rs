//! Lozenges, roundels, billets and other plain figures, cut like gems.

use super::build::*;
use super::{def, Build, Def, BLUE, GOLD, P, RED, STONE, WHITE};
use crate::charges::Role;
use crate::color::Rgb;
use crate::geom::{inset, polygon};
use kurbo::{Affine, BezPath, Point, Vec2};

const GROUP: &str = "Geometric";

pub const DEFS: &[Def] = &[
    def("roundel", "roundel", GROUP, roundel)
        .tags("circle disc bezant plate torteau hurt pellet pomme ball dot japan")
        .natural(&[GOLD]),
    def("annulet", "annulet", GROUP, annulet)
        .tags("ring circle hoop")
        .natural(&[GOLD])
        .inner("Hole", 0.62, 0.1, 0.94),
    def("annulets_interlaced", "annulets interlaced", GROUP, linked_rings)
        .plural("groups of annulets interlaced")
        .tags("rings linked circles chain borromean")
        .natural(&[GOLD])
        .points("Rings", 3, 2, 8),
    def("lozenge", "lozenge", GROUP, |b, p| rhombus(b, 380.0, p.inner, Hole::None))
        .tags("diamond rhombus")
        .inner("Hollow sides", 0.05, 0.0, 0.7),
    def("fusil", "fusil", GROUP, |b, p| rhombus(b, 215.0, p.inner, Hole::None))
        .tags("diamond spindle narrow lozenge")
        .inner("Hollow sides", 0.05, 0.0, 0.7),
    def("mascle", "mascle", GROUP, |b, p| rhombus(b, 380.0, 0.0, Hole::Lozenge(p.inner)))
        .tags("voided lozenge diamond frame")
        .inner("Hole", 0.56, 0.2, 0.9),
    def("rustre", "rustre", GROUP, |b, p| rhombus(b, 380.0, 0.05, Hole::Round(p.inner)))
        .tags("pierced lozenge diamond hole")
        .inner("Hole", 0.4, 0.15, 0.7),
    def("diamond_suit", "diamond suit", GROUP, |b, _| rhombus(b, 390.0, 0.24, Hole::None))
        .tags("cards carreau lozenge ploye")
        .natural(&[RED]),
    def("billet", "billet", GROUP, |b, p| slab(b, 270.0, 500.0, p.inner))
        .tags("rectangle block brick oblong")
        .inner("Bevel", 0.24, 0.0, 0.9),
    def("delf", "delf", GROUP, |b, p| slab(b, 500.0, 500.0, p.inner))
        .plural("delves")
        .tags("square block tile")
        .inner("Bevel", 0.2, 0.0, 0.9),
    def("triangle", "triangle", GROUP, triangle)
        .tags("pyramid delta trinity")
        .inner("Hole", 0.45, 0.1, 0.85)
        .pierced(false),
    def("polygon", "polygon", GROUP, gem)
        .tags("hexagon pentagon octagon heptagon regular gem cut")
        .points("Sides", 6, 3, 24)
        .inner("Table", 0.62, 0.0, 0.95),
    def("heart", "heart", GROUP, heart)
        .tags("love cards suit charity")
        .natural(&[RED]),
    def("goutte", "goutte", GROUP, goutte)
        .tags("drop tear water blood gutty rain")
        .natural(&[BLUE]),
    def("fountain", "fountain", GROUP, fountain)
        .tags("barry wavy roundel water spring syke well")
        .natural(&[WHITE, BLUE])
        .colors(2, "azure", "")
        .points("Bands", 6, 4, 12),
    def("escutcheon", "escutcheon", GROUP, escutcheon)
        .tags("shield inescutcheon arms")
        .inner("Bevel", 0.12, 0.0, 0.3),
    def("spiral", "spiral", GROUP, spiral)
        .tags("whirl gurges coil sun")
        .points("Turns", 3, 1, 7),
    def("arrowhead", "pheon", GROUP, pheon)
        .tags("arrow point broad dart sidney")
        .natural(&[Rgb::hex(0xaab2bc)]),
    def("mount", "mount", GROUP, mount)
        .tags("trimount hill mountain coupeaux dreiberg hungary slovakia")
        .natural(&[Rgb::hex(0x3f7044)])
        .points("Hills", 3, 1, 7),
    def("peaks", "mountain peaks", "Land and weather", peaks)
        .plural("groups of mountain peaks")
        .tags("mountain alps summit snow triglav range")
        .natural(&[STONE, WHITE])
        .colors(2, "argent", "")
        .points("Peaks", 3, 1, 7),
    def("waves", "waves", "Land and weather", waves)
        .plural("sets of waves")
        .tags("water sea river bars wavy")
        .natural(&[BLUE])
        .points("Waves", 3, 1, 7),
    def("lightning", "lightning flash", "Land and weather", lightning)
        .plural("lightning flashes")
        .tags("bolt thunder electric storm zeus")
        .natural(&[GOLD]),
];

fn roundel(b: &mut Build, _: &P) {
    b.main(&circle(Point::ORIGIN, 500.0));
    b.line(&circle(Point::ORIGIN, 446.0), 3.0);
}

fn annulet(b: &mut Build, p: &P) {
    b.main(&ring(500.0, 500.0 * p.inner));
    if p.inner < 0.86 {
        let mid = 500.0 * (1.0 + p.inner) / 2.0;
        b.line(&circle(Point::ORIGIN, mid + 250.0 * (1.0 - p.inner) * 0.62), 2.8);
        b.line(&circle(Point::ORIGIN, mid - 250.0 * (1.0 - p.inner) * 0.62), 2.8);
    }
}

fn linked_rings(b: &mut Build, p: &P) {
    let spread = if p.n == 2 { 0.62 } else { 0.6 / (180.0 / p.n as f64).to_radians().sin() };
    let centers: Vec<Point> = around(p.n).map(|a| polar(300.0 * spread, a + if p.n == 2 { 90.0 } else { 0.0 })).collect();
    let rings: Vec<Vec<Point>> = centers.iter().map(|c| closed(120, |t| *c + Vec2::new(t.sin(), -t.cos()) * 300.0)).collect();
    weave(b, &rings, 32.0, Role::Main);
}

enum Hole {
    None,
    Round(f64),
    Lozenge(f64),
}

/// Upright lozenge with half width `w`; `bow` hollows its sides.
fn rhombus(b: &mut Build, w: f64, bow: f64, hole: Hole) {
    let tips = [pt(0.0, -500.0), pt(w, 0.0), pt(0.0, 500.0), pt(-w, 0.0)];
    let side = |i: usize| (tips[i], (tips[i].midpoint(tips[(i + 1) % 4]).to_vec2() * (1.0 - bow)).to_point(), tips[(i + 1) % 4]);
    let mut body = BezPath::new();
    body.move_to(tips[0]);
    (0..4).for_each(|i| body.quad_to(side(i).1, side(i).2));
    body.close_path();
    let normals = [Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0)];
    let mut planes = vec![];
    for (i, normal) in normals.into_iter().enumerate() {
        let (a, c, z) = side(i);
        let mut p = BezPath::new();
        p.move_to(Point::ORIGIN);
        p.line_to(a);
        p.quad_to(c, z);
        p.close_path();
        planes.push((p, normal));
    }
    match hole {
        Hole::None => {}
        Hole::Round(k) => {
            let h = circle(Point::ORIGIN, w * k);
            body.extend(h.reverse_subpaths());
            planes.iter_mut().for_each(|p| p.0 = cut(&p.0, &h));
        }
        Hole::Lozenge(k) => {
            let scaled = |f: f64| polygon(&tips.map(|t| (t.to_vec2() * f).to_point()));
            let (hole, ridge) = (scaled(k), scaled((1.0 + k) / 2.0));
            let outer: Vec<_> = planes.iter().map(|(p, n)| (cut(p, &ridge), *n)).collect();
            let inner = planes.iter().map(|(p, n)| (cut(&common(p, &ridge), &hole), -*n));
            body.extend(hole.reverse_subpaths());
            planes = outer.into_iter().chain(inner).collect();
        }
    }
    b.carved(&body, &planes);
}

/// Table-cut stone: a flat top with sloping borders.
fn cut_stone(b: &mut Build, outline: &[Point], table: &[Point]) {
    let n = outline.len();
    let planes: Vec<_> = (0..n)
        .map(|i| {
            let k = (i + 1) % n;
            let along = outline[k] - outline[i];
            let mut out = Vec2::new(along.y, -along.x);
            if out.dot(outline[i].midpoint(outline[k]).to_vec2()) < 0.0 {
                out = -out;
            }
            (polygon(&[outline[i], outline[k], table[k], table[i]]), out)
        })
        .collect();
    b.carved(&polygon(outline), &planes);
    if table[0].distance(table[1]) > 1.0 {
        b.line(&polygon(table), 2.6);
    }
}

fn slab(b: &mut Build, w: f64, h: f64, bevel: f64) {
    let corners = |w: f64, h: f64| [pt(-w, -h), pt(w, -h), pt(w, h), pt(-w, h)];
    let m = w.min(h) * bevel;
    if m < 1.0 {
        return b.main(&polygon(&corners(w, h)));
    }
    cut_stone(b, &corners(w, h), &corners(w - m, h - m));
}

fn gem(b: &mut Build, p: &P) {
    // Even counts stand on a side, odd ones point up.
    let start = if p.n % 2 == 0 { 180.0 / p.n as f64 } else { 0.0 };
    let at = |r: f64| around(p.n).map(|a| polar(r, a + start)).collect::<Vec<_>>();
    cut_stone(b, &at(500.0), &at((500.0 * p.inner).max(0.01)));
}

fn triangle(b: &mut Build, p: &P) {
    let v = [0.0, 120.0, 240.0].map(|a| polar(500.0, a));
    let scaled = |f: f64| v.map(|q| (q.to_vec2() * f).to_point());
    if !p.pierced {
        return cut_stone(b, &v, &scaled(0.001));
    }
    let (ridge, hole) = (scaled((1.0 + p.inner) / 2.0), scaled(p.inner));
    let mut body = polygon(&v);
    body.extend(polygon(&hole).reverse_subpaths());
    let mut planes = vec![];
    for i in 0..3 {
        let k = (i + 1) % 3;
        let n = v[i].midpoint(v[k]).to_vec2();
        planes.push((polygon(&[v[i], v[k], ridge[k], ridge[i]]), n));
        planes.push((polygon(&[ridge[i], ridge[k], hole[k], hole[i]]), -n));
    }
    b.carved(&body, &planes);
}

fn heart(b: &mut Build, _: &P) {
    let body = path(
        "M0 -262C-46 -404 -166 -470 -282 -452C-420 -430 -506 -310 -486 -166C-456 58 -204 196 0 476\
         C204 196 456 58 486 -166C506 -310 420 -430 282 -452C166 -470 46 -404 0 -262Z",
    );
    // The ridge leans, so the two planes are not mirror images.
    let left = path("M0 -262C-34 -60 -52 200 0 476L-900 476V-900H0Z");
    let l = common(&body, &left);
    let r = cut(&body, &left);
    b.carved(&body, &[(l, Vec2::new(-1.0, -0.6)), (r, Vec2::new(1.0, 0.1))]);
    b.fill(&path("M-398 -276C-372 -352 -306 -396 -232 -388C-306 -366 -352 -322 -372 -250C-392 -190 -416 -222 -398 -276Z"), Role::Light);
}

fn goutte(b: &mut Build, _: &P) {
    let body = path(
        "M26 -500C-6 -418 52 -352 20 -252C-14 -146 -238 -4 -238 226C-238 382 -132 500 6 500\
         C146 500 246 384 246 232C246 10 74 -132 82 -262C88 -358 40 -410 26 -500Z",
    );
    let left = path("M26 -500C4 -420 62 -350 46 -254C22 -120 -70 40 -40 260C-28 360 -6 440 6 500H-900V-600Z");
    b.carved(&body, &[(common(&body, &left), Vec2::new(-1.0, -0.5)), (cut(&body, &left), Vec2::new(1.0, 0.4))]);
    b.fill(&path("M-168 214C-164 130 -118 64 -66 4C-98 84 -126 146 -124 224C-122 292 -92 340 -62 372C-122 348 -172 292 -168 214Z"), Role::Light);
}

/// Wavy band across the origin's box, `y` its centre line.
fn wavy(y: f64, half: f64, width: f64, amp: f64, waves: f64, phase: f64) -> BezPath {
    let line = |dy: f64| sample(60, |t| pt(-width + 2.0 * width * t, y + dy + amp * (t * waves * std::f64::consts::TAU + phase).sin()));
    let (top, mut low) = (line(-half), line(half));
    low.reverse();
    let mut p = smooth(&top, false);
    let bottom = smooth(&low, false);
    p.line_to(low[0]);
    p.extend(bottom.elements().iter().skip(1).copied());
    p.close_path();
    p
}

fn fountain(b: &mut Build, p: &P) {
    let disc = circle(Point::ORIGIN, 500.0);
    b.main(&disc);
    let h = 1000.0 / p.n as f64;
    for i in (1..p.n).step_by(2) {
        let y = -500.0 + h * (i as f64 + 0.5);
        b.second(&common(&disc, &wavy(y, h / 2.0, 520.0, h * 0.16, 3.0, 0.0)));
    }
    b.edge(&disc);
}

fn escutcheon(b: &mut Build, p: &P) {
    let body = path("M-410 -480C-270 -462 -120 -462 0 -492C120 -462 270 -462 410 -480C424 -300 424 -120 392 24C346 236 190 392 0 500C-190 392 -346 236 -392 24C-424 -120 -424 -300 -410 -480Z");
    let by = 500.0 * p.inner;
    if by < 4.0 {
        return b.main(&body);
    }
    let table = inset(&body, by);
    let rim = cut(&body, &table);
    let sector = |a: f64, z: f64| polygon(&[Point::ORIGIN, polar(3000.0, a), polar(3000.0, (a + z) / 2.0), polar(3000.0, z)]);
    let planes = [(-41.0, 41.0, 0.0), (41.0, 180.0, 115.0), (180.0, 319.0, 245.0)]
        .map(|(a, z, n)| (common(&rim, &sector(a, z)), heading(n)));
    b.carved(&body, &planes);
    b.line(&table, 2.8);
}

fn spiral(b: &mut Build, p: &P) {
    let turns = p.n as f64;
    let pitch = 480.0 / (turns + 0.3);
    let spine = sample(40 * p.n as usize + 10, |t| polar(20.0 + (460.0 - 20.0) * t.powf(0.92), 360.0 * turns * t + 90.0));
    let body = swell(&spine, |t| pitch * 0.3 * (0.3 + 0.8 * t).min(1.0) * ((1.0 - t) * 9.0).min(1.0).powf(0.6));
    b.main(&body);
}

fn pheon(b: &mut Build, _: &P) {
    // Point downwards, barbs engrailed inside.
    let mut half = path("M0 500C52 330 190 20 380 -330L318 -420");
    let teeth = 5;
    let (from, to) = (pt(318.0, -420.0), pt(76.0, 60.0));
    for i in 0..teeth {
        let (a, z) = (from.lerp(to, i as f64 / teeth as f64), from.lerp(to, (i + 1) as f64 / teeth as f64));
        let out = Vec2::new(1.0, 0.5).normalize() * 34.0;
        half.curve_to(a + out * 0.9 + (z - a) * 0.15, a + out + (z - a) * 0.85, z);
    }
    half.line_to((76.0, -500.0));
    half.line_to((0.0, -500.0));
    half.close_path();
    let left = mirror(&half);
    let mut body = half.clone();
    body.extend(left.reverse_subpaths());
    let body = join(&body, &body);
    b.carved(&body, &[(left, Vec2::new(-1.0, -0.2)), (half, Vec2::new(1.0, 0.2))]);
}

fn mount(b: &mut Build, p: &P) {
    let n = p.n as usize;
    let hill = |x: f64, top: f64, w: f64| {
        let mut h = BezPath::new();
        h.move_to((x - w, 300.0));
        h.line_to((x - w, top + w * 0.95));
        h.curve_to((x - w, top + w * 0.2), (x - w * 0.5, top), (x, top));
        h.curve_to((x + w * 0.5, top), (x + w, top + w * 0.2), (x + w, top + w * 0.95));
        h.line_to((x + w, 300.0));
        h.close_path();
        h
    };
    let w = 500.0 / (n as f64 * 0.92 + 0.08).max(1.0);
    let mid = (n as f64 - 1.0) / 2.0;
    // Middle hills stand highest and behind the outer ones.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| (*a as f64 - mid).abs().total_cmp(&(*b as f64 - mid).abs()));
    for i in order {
        let off = i as f64 - mid;
        let top = -140.0 - w * 0.55 * (1.0 - off.abs() / (mid + 1.0)) * n.min(3) as f64;
        let h = hill(off * w * 1.84, top, w);
        b.main(&h);
        let shine = path("M-0.74 0.4C-0.74 -0.1 -0.4 -0.36 0 -0.36C-0.36 -0.24 -0.6 0 -0.62 0.6C-0.64 0.9 -0.74 0.8 -0.74 0.4Z");
        b.fill(&(Affine::translate((off * w * 1.84, top + w * 0.55)) * Affine::scale(w) * shine), Role::Light);
    }
}

fn peaks(b: &mut Build, p: &P) {
    let n = p.n as usize;
    let mid = (n as f64 - 1.0) / 2.0;
    let w = 500.0 / (0.62 * mid + 1.0);
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| (*b as f64 - mid).abs().total_cmp(&(*a as f64 - mid).abs()));
    for i in order {
        let off = i as f64 - mid;
        let x = off * w * 0.62;
        let h = w * 1.5 * (1.0 - 0.2 * off.abs()).max(0.4);
        let s = |u: f64, v: f64| pt(x + u * w, 330.0 - v * h);
        let ground = |v: &[(f64, f64)]| polygon(&v.iter().map(|&(u, v)| s(u, v)).collect::<Vec<_>>());
        let body = ground(&[(-1.0, 0.0), (-0.62, 0.36), (-0.5, 0.42), (-0.2, 0.82), (0.0, 1.0), (0.16, 0.8), (0.3, 0.7), (0.52, 0.38), (0.66, 0.33), (1.0, 0.0)]);
        let lit = ground(&[(-1.0, 0.0), (-0.62, 0.36), (-0.5, 0.42), (-0.2, 0.82), (0.0, 1.0), (0.06, 0.78), (-0.06, 0.6), (0.1, 0.36), (-0.04, 0.2), (0.06, 0.0)]);
        b.fill(&body, Role::Main);
        b.plane(&lit, Vec2::new(-1.0, -0.6));
        b.plane(&cut(&body, &lit), Vec2::new(1.0, 0.3));
        let snow = ground(&[(-0.37, 0.59), (-0.2, 0.82), (0.0, 1.0), (0.16, 0.8), (0.3, 0.7), (0.38, 0.59), (0.27, 0.66), (0.2, 0.56), (0.11, 0.68), (0.03, 0.5), (-0.06, 0.66), (-0.14, 0.52), (-0.22, 0.66)]);
        b.second(&common(&snow, &body));
        b.plane(&cut(&common(&snow, &body), &lit), Vec2::new(1.0, 0.3));
        b.edge(&body);
    }
}

fn waves(b: &mut Build, p: &P) {
    let n = p.n as f64;
    let gap = (640.0 / n).min(190.0);
    for i in 0..p.n {
        let y = (i as f64 - (n - 1.0) / 2.0) * gap;
        let spine = sample(72, |t| pt(-500.0 + 1000.0 * t, y + 36.0 * (t * 3.0 * std::f64::consts::TAU).sin()));
        b.main(&swell(&spine, |t| gap * 0.27 * (t * (1.0 - t) * 9.0).min(1.0).sqrt()));
        b.fill(&swell(&spine[10..62], |t| 4.0 * (t * (1.0 - t) * 4.0)), Role::Line);
    }
}

fn lightning(b: &mut Build, _: &P) {
    let (a, z) = (path("M96 -500L-250 60L-62 28L-150 500L-20 -28L-190 0Z"), path("M96 -500L-190 0L-20 -28L-150 500L250 -100L58 -66L176 -500Z"));
    let body = path("M96 -500L-250 60L-62 28L-150 500L250 -100L58 -66L176 -500Z");
    b.carved(&body, &[(a, Vec2::new(-1.0, -0.4)), (z, Vec2::new(1.0, 0.3))]);
}
