//! Surface textures laid over the field.

use super::fx::{Fx, In};
use super::shading::{cover, linear, radial, soft, stops};
use crate::color::Rgb;
use crate::geom::Geom;
use crate::render::Ctx;
use crate::svg::{d, num};
use crate::util::{Info, Rng};
use kurbo::{BezPath, Point, Vec2};

type Draw = fn(&mut Ctx, &Geom, f64) -> String;

const TABLE: &[(Info, Draw)] = &[
    (Info::new("none", "None", "Texture"), |_, _, _| String::new()),
    (Info::new("grain", "Film grain", "Fine"), |c, g, a| grain(c, g, 1.1 * a)),
    (Info::new("speckle", "Speckle", "Fine"), speckle),
    (Info::new("paper", "Laid paper", "Paper"), paper),
    (Info::new("parchment", "Parchment", "Paper"), parchment),
    (Info::new("foxing", "Foxed with age", "Paper"), foxing),
    (Info::new("linen", "Linen", "Fabric"), |c, g, a| weave(c, g, 1.5 * a)),
    (Info::new("canvas", "Canvas", "Fabric"), canvas),
    (Info::new("silk", "Watered silk", "Fabric"), silk),
    (Info::new("felt", "Felt", "Fabric"), felt),
    (Info::new("stone", "Stone", "Material"), stone),
    (Info::new("marble", "Marble", "Material"), marble),
    (Info::new("leather", "Leather", "Material"), leather),
    (Info::new("wood", "Wood grain", "Material"), wood),
    (Info::new("brushed", "Brushed metal", "Material"), brushed),
    (Info::new("hammered", "Hammered metal", "Material"), hammered),
    (Info::new("cracks", "Craquelure", "Wear"), cracks),
    (Info::new("scratches", "Scratches", "Wear"), scratches),
    (Info::new("grunge", "Grunge", "Wear"), grunge),
    (Info::new("dirt_edges", "Worn edges", "Wear"), dirt_edges),
    (Info::new("halftone", "Halftone dots", "Print"), halftone),
    (Info::new("scanlines", "Scan lines", "Print"), scanlines),
];

pub const ALL: &[Info] = &{
    let mut out = [TABLE[0].0; TABLE.len()];
    let mut i = 0;
    while i < TABLE.len() {
        out[i] = TABLE[i].0;
        i += 1;
    }
    out
};

pub fn overlay(ctx: &mut Ctx, geom: &Geom, id: &str, amount: f64) -> String {
    TABLE.iter().find(|t| t.0.id == id).map_or(String::new(), |t| (t.1)(ctx, geom, amount))
}

pub const INK: Rgb = Rgb::hex(0x140c08);
pub const CREAM: Rgb = Rgb::hex(0xfff8ea);

/// A generated surface over the field: `make` builds a filter that ignores its input.
/// Left out of drafts.
pub fn surface(ctx: &mut Ctx, geom: &Geom, key: &str, make: impl FnOnce(&mut Fx)) -> String {
    if ctx.opts.draft {
        return String::new();
    }
    let (u, seed) = (geom.unit / 1000.0, ctx.doc.style.seed);
    let id = ctx.def(&format!("tex:{key}:{:?}", geom.rect), |id| {
        let mut fx = Fx::new(u, seed);
        make(&mut fx);
        fx.finish(id, geom.rect)
    });
    cover(geom, "#000").replace("/>", &format!(" filter=\"url(#{id})\"/>"))
}

/// `c` laid over the field in slanting strokes, leaving gaps: what shows between pencil or chalk
/// marks. `cover_by` 0..1 is how much is hidden, `lean` the angle in degrees.
pub fn gaps(ctx: &mut Ctx, geom: &Geom, c: Rgb, cover_by: f64, lean: f64, opacity: f64) -> String {
    let (o, half) = (geom.rect.center(), geom.rect.width().hypot(geom.rect.height()) / 2.0);
    let square = Geom { unit: geom.unit, ..Geom::rect(kurbo::Rect::from_center_size(o, (2.0 * half, 2.0 * half))) };
    let art = surface(ctx, &square, &format!("gaps:{c}:{cover_by}"), |fx| {
        const HARD: f64 = 7.0;
        let n = fx.noise(0.009, 0.2, 3);
        let tooth = fx.noise(0.3, 0.3, 2);
        let both = fx.arith(n, tooth, [0.0, 0.68, 0.32, 0.0]);
        fx.stain(both, c, [HARD, 0.0, 0.0, 0.0, HARD * (0.42 * cover_by - 0.66) + 0.5]);
    });
    format!("<g opacity=\"{}\" transform=\"rotate({} {} {})\">{art}</g>", num(opacity), num(lean), num(o.x), num(o.y))
}

/// Light and dark side of the slopes in a noise's red channel, transparent where flat.
pub fn bumps(fx: &mut Fx, noise: In, depth: f64, by: f64) -> In {
    const EL: f64 = 55.0;
    let flat = EL.to_radians().sin();
    let h = fx.stain(noise, Rgb::BLACK, [1.0, 0.0, 0.0, 0.0, 0.0]);
    let lit = fx.diffuse(h, depth, EL, Rgb::WHITE);
    let dark = fx.stain(lit, INK, [-1.6 * by, 0.0, 0.0, 0.0, 1.6 * by * flat]);
    let light = fx.stain(lit, CREAM, [2.4 * by, 0.0, 0.0, 0.0, -2.4 * by * flat]);
    fx.merge(&[dark, light])
}

/// Very fine even grain.
pub fn grain(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("grain:{a}"), |fx| {
        let n = fx.noise(0.42, 0.42, 2);
        fx.specks(n, INK, CREAM, a);
    })
}

fn speckle(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("speckle:{a}"), |fx| {
        let n = fx.noise(0.16, 0.16, 2);
        let d = fx.stain(n, INK, [7.0, 0.0, 0.0, 0.0, -4.95 + 0.35 * a]);
        let l = fx.stain(n, CREAM, [0.0, 7.0, 0.0, 0.0, -4.95 + 0.35 * a]);
        let m = fx.merge(&[d, l]);
        fx.matrix(m, dimmed(0.25 + 0.75 * a));
    })
}

/// Keeps colour, scales opacity.
pub fn dimmed(a: f64) -> [[f64; 5]; 4] {
    [[1.0, 0.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.0, a, 0.0]]
}

/// Threads of warp and weft; irregular, so it never turns into moiré.
pub fn weave(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("weave:{a}"), |fx| {
        let warp = fx.noise(0.36, 0.07, 2);
        let weft = fx.noise(0.07, 0.36, 2);
        let x = fx.specks(warp, INK, CREAM, 0.6 * a);
        let y = fx.specks(weft, INK, CREAM, 0.6 * a);
        fx.merge(&[x, y]);
    })
}

fn canvas(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("canvas:{a}"), |fx| {
        let warp = fx.noise(0.2, 0.05, 1);
        let weft = fx.noise(0.05, 0.2, 1);
        let both = fx.arith(warp, weft, [0.0, 0.5, 0.5, 0.0]);
        bumps(fx, both, 5.0, 1.1 * a);
    })
}

/// Moiré silk: fine horizontal ribs with slow, drifting reflections.
fn silk(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("silk:{a}"), |fx| {
        let drift = fx.noise(0.0035, 0.011, 2);
        let water = fx.curve(drift, "table", &[0.0, 0.0, 0.9, 0.1, 1.0, 0.2, 0.9, 0.3, 1.0, 1.0]);
        let w = fx.specks(water, INK, CREAM, 0.17 * a);
        let ribs = fx.noise(0.008, 0.3, 1);
        let r = fx.specks(ribs, INK, CREAM, 0.7 * a);
        fx.merge(&[w, r]);
    })
}

fn felt(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("felt:{a}"), |fx| {
        let fibres = fx.veins(0.09, 0.09, 3);
        let f = bumps(fx, fibres, 4.0, 1.0 * a);
        let cloud = fx.noise(0.012, 0.012, 2);
        let c = fx.specks(cloud, INK, CREAM, 0.45 * a);
        fx.merge(&[c, f]);
    })
}

pub fn paper(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("paper:{a}"), |fx| {
        let laid = fx.noise(0.012, 0.16, 1);
        let l = fx.specks(laid, INK, CREAM, 0.4 * a);
        let pulp = fx.noise(0.05, 0.05, 4);
        let p = bumps(fx, pulp, 5.0, 0.9 * a);
        fx.merge(&[l, p]);
    })
}

pub fn parchment(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let (tan, brown) = (Rgb::hex(0xd9b679), Rgb::hex(0x5a3312));
    let wash = cover(geom, &tan.css()).replace("/>", &format!(" fill-opacity=\"{}\"/>", num(0.28 * a)));
    let stains = surface(ctx, geom, &format!("parchment:{a}"), |fx| {
        let cloud = fx.noise(0.006, 0.006, 4);
        let c = fx.stain(cloud, brown, [1.5 * a, 0.0, 0.0, 0.0, -0.76 * a]);
        let pale = fx.stain(cloud, CREAM, [0.0, 1.0 * a, 0.0, 0.0, -0.53 * a]);
        let skin = fx.noise(0.06, 0.06, 3);
        let s = bumps(fx, skin, 4.0, 0.7 * a);
        fx.merge(&[c, pale, s]);
    });
    let edge = radial(ctx, geom, (0.5, 0.48), 0.75, &[(0.5, brown, 0.0), (0.82, brown, 0.3 * a), (1.0, brown, 0.72 * a)]);
    wash + &stains + &edge
}

pub fn foxing(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let rust = Rgb::hex(0x7a4215);
    surface(ctx, geom, &format!("foxing:{a}"), |fx| {
        let n = fx.noise(0.014, 0.014, 4);
        let blots = fx.stain(n, rust, [5.0, 0.0, 0.0, 0.0, -3.35 + 0.35 * a]);
        let m = fx.noise(0.055, 0.055, 2);
        let dots = fx.stain(m, rust, [0.0, 8.0, 0.0, 0.0, -5.7 + 0.3 * a]);
        let both = fx.merge(&[blots, dots]);
        let both = fx.matrix(both, dimmed(0.3 + 0.55 * a));
        let tone = fx.noise(0.004, 0.004, 2);
        let t = fx.specks(tone, rust, CREAM, 0.5 * a);
        fx.merge(&[t, both]);
    })
}

pub fn stone(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("stone:{a}"), |fx| {
        let n = fx.noise(0.06, 0.06, 4);
        let b = bumps(fx, n, 9.0, 0.75 * a);
        let cloud = fx.noise(0.007, 0.01, 3);
        let c = fx.specks(cloud, INK, CREAM, 0.6 * a);
        let pits = fx.stain(n, INK, [0.0, 7.0 * a, 0.0, 0.0, -4.9 * a]);
        fx.merge(&[c, b, pits]);
    })
}

/// Wandering veins that fork, dark in the light parts and pale beside them.
fn marble(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let mut rng = Rng::new(ctx.doc.style.seed as u64 ^ 0x3a7b);
    let (r, u) = (geom.rect, geom.unit / 1000.0);
    let (mut main, mut fine) = (BezPath::new(), BezPath::new());
    let across = (r.width() + r.height()) / (geom.unit * 2.0);
    for i in 0..(9.0 * across.clamp(0.5, 4.0)) as usize {
        let t = (i as f64 + rng.f64()) / (9.0 * across);
        let from = Point::new(r.x0 + r.width() * (1.5 * t - 0.5), r.y0 - 20.0 * u + r.height() * rng.range(0.0, 0.25));
        vein(&mut main, &mut fine, from, rng.range(0.6, 1.1), 90, u, &mut rng);
    }
    let blur = soft(ctx, geom, 9.0);
    let line = |p: &BezPath, c: &str, w: f64, o: f64| {
        format!("<path d=\"{}\" stroke=\"{c}\" stroke-width=\"{}\" stroke-opacity=\"{}\"/>", d(p), num(w * u), num(o * a))
    };
    let cloud = surface(ctx, geom, &format!("marble:{a}"), |fx| {
        let n = fx.noise(0.005, 0.008, 4);
        fx.specks(n, Rgb::hex(0x262a36), CREAM, 0.45 * a);
    });
    format!(
        "{cloud}<g fill=\"none\" stroke-linejoin=\"round\"><g filter=\"url(#{blur})\">{}{}</g>{}{}{}</g>",
        line(&main, "#262a36", 26.0, 0.5),
        line(&fine, "#262a36", 9.0, 0.3),
        line(&main, "#1e222c", 2.6, 0.85),
        line(&fine, "#1e222c", 1.1, 0.6),
        line(&(kurbo::Affine::translate((2.4 * u, 1.2 * u)) * main.clone()), "#fff8ea", 1.6, 0.6),
    )
}

fn vein(main: &mut BezPath, fine: &mut BezPath, from: Point, heading: f64, steps: usize, u: f64, rng: &mut Rng) {
    let (mut p, mut turn) = (from, 0.0);
    main.move_to(p);
    for _ in 0..steps {
        turn = 0.8 * turn + rng.range(-0.2, 0.2);
        p += rng.range(9.0, 26.0) * u * Vec2::from_angle(heading + turn + rng.range(-0.55, 0.55));
        main.line_to(p);
        if rng.chance(0.14) {
            let (mut q, lean) = (p, heading + if rng.chance(0.5) { 0.9 } else { -0.8 });
            fine.move_to(q);
            for _ in 0..rng.below(16) + 4 {
                q += rng.range(6.0, 18.0) * u * Vec2::from_angle(lean + rng.range(-0.6, 0.6));
                fine.line_to(q);
            }
        }
    }
}

pub fn leather(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("leather:{a}"), |fx| {
        let v = fx.veins(0.075, 0.085, 2);
        let v = fx.blur(v, 0.8);
        let b = bumps(fx, v, 4.5, 1.1 * a);
        let creases = fx.stain(v, INK, [-5.0, 0.0, 0.0, 0.0, 0.62]);
        let creases = fx.matrix(creases, dimmed(0.7 * a));
        let wear = fx.noise(0.006, 0.006, 3);
        let w = fx.specks(wear, INK, Rgb::hex(0xe2b98a), 0.6 * a);
        fx.merge(&[w, creases, b]);
    })
}

pub fn wood(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let dark = Rgb::hex(0x2c1608);
    surface(ctx, geom, &format!("wood:{a}"), |fx| {
        // Growth rings: a slow gradient folded into bands.
        let slow = fx.noise(0.011, 0.0011, 2);
        let rings = fx.curve(slow, "table", &[0.2, 0.8, 0.1, 0.9, 0.2, 0.7, 0.0, 0.8, 0.2, 0.9, 0.1, 0.8, 0.2, 0.9, 0.0, 0.7, 0.3]);
        let r = fx.specks(rings, dark, Rgb::hex(0xffe2b0), 0.36 * a);
        let pores = fx.noise(0.24, 0.006, 3);
        let p = fx.stain(pores, dark, [4.5 * a, 0.0, 0.0, 0.0, -2.5 * a]);
        let fine = fx.specks(pores, dark, CREAM, 0.5 * a);
        fx.merge(&[r, fine, p]);
    })
}

pub fn brushed(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let lines = surface(ctx, geom, &format!("brushed:{a}"), |fx| {
        let n = fx.noise(0.003, 0.5, 2);
        let fine = fx.specks(n, INK, CREAM, 1.0 * a);
        let m = fx.noise(0.0014, 0.09, 2);
        let broad = fx.specks(m, INK, CREAM, 0.5 * a);
        fx.merge(&[broad, fine]);
    });
    let sheen = linear(ctx, geom, (0.0, 0.5), (1.0, 0.5), &[
        (0.0, INK, 0.4 * a), (0.22, CREAM, 0.05 * a), (0.38, CREAM, 0.42 * a), (0.55, CREAM, 0.0), (0.56, INK, 0.0), (0.8, INK, 0.32 * a), (1.0, INK, 0.1 * a),
    ]);
    lines + &sheen
}

/// Overlapping dents left by a planishing hammer.
pub fn hammered(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let mut rng = Rng::new(ctx.doc.style.seed as u64 ^ 0x4a3);
    let dent = ctx.def(&format!("dent:{a}"), |id| {
        let g = stops(&[(0.0, INK, 0.62 * a), (0.42, INK, 0.1 * a), (0.5, CREAM, 0.04 * a), (1.0, CREAM, 0.62 * a)]);
        format!(
            "<linearGradient id=\"{id}g\" x1=\".12\" y1=\".08\" x2=\".86\" y2=\".9\">{g}</linearGradient>\
             <circle id=\"{id}\" r=\"1\" fill=\"url(#{id}g)\"/>"
        )
    });
    let mut out = String::new();
    for p in jittered(geom, 46.0, 0.42, &mut rng) {
        let r = geom.unit / 1000.0 * rng.range(27.0, 40.0);
        out.push_str(&format!(
            "<use xlink:href=\"#{dent}\" transform=\"translate({} {}) scale({})\"/>",
            num(p.x), num(p.y), num(r)
        ));
    }
    out
}

/// Points of a triangular lattice, `pitch` thousandths apart, each moved randomly.
fn jittered(geom: &Geom, pitch: f64, by: f64, rng: &mut Rng) -> Vec<Point> {
    let r = geom.rect;
    let pitch = (pitch * geom.unit / 1000.0).max((r.width() * r.height() / 6000.0).sqrt());
    let (nx, ny) = ((r.width() / pitch) as i32 + 2, (r.height() / pitch / 0.866) as i32 + 2);
    let mut out = vec![];
    for j in -1..ny {
        for i in -1..nx {
            let x = i as f64 + 0.5 * (j.rem_euclid(2)) as f64 + rng.range(-by, by);
            out.push(Point::new(r.x0 + x * pitch, r.y0 + (j as f64 + rng.range(-by, by)) * pitch * 0.866));
        }
    }
    out
}

/// Fine net of cracks, as in old varnish: a ragged honeycomb with some walls missing.
pub fn cracks(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let mut rng = Rng::new(ctx.doc.style.seed as u64 ^ 0xc4ac);
    let (r, u) = (geom.rect, geom.unit / 1000.0);
    let pitch = (34.0 * u).max((r.width() * r.height() / 5000.0).sqrt());
    let (nx, ny) = ((r.width() / pitch / 0.866) as usize + 3, (r.height() / pitch) as usize + 4);
    // Brick lattice with jitter: every vertex joins its right neighbour and, by turns, the one below.
    let spots: Vec<Point> = (0..nx * ny)
        .map(|i| {
            let (x, y) = ((i % nx) as f64, (i / nx) as f64);
            let zig = if (i % nx + i / nx) % 2 == 0 { 0.17 } else { -0.17 };
            r.origin() + pitch * Vec2::new((x - 1.0) * 0.866 + rng.range(-0.3, 0.3), y - 1.0 + zig + rng.range(-0.3, 0.3))
        })
        .collect();
    let mut nets = [BezPath::new(), BezPath::new(), BezPath::new()];
    let mut join = |a: Point, b: Point, rng: &mut Rng| {
        if rng.chance(0.2) {
            return;
        }
        let mid = a.midpoint(b) + 0.09 * pitch * Vec2::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        let p = &mut nets[rng.below(3)];
        p.move_to(a);
        p.line_to(mid);
        p.line_to(b);
    };
    for y in 0..ny - 1 {
        for x in 0..nx - 1 {
            let i = y * nx + x;
            join(spots[i], spots[i + 1], &mut rng);
            if (x + y) % 2 == 0 {
                join(spots[i], spots[i + nx], &mut rng);
            }
        }
    }
    let mut out = String::from("<g fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">");
    for (p, w) in nets.iter().zip([0.9, 1.4, 2.2]) {
        let data = d(p);
        out.push_str(&format!(
            "<path d=\"{data}\" transform=\"translate({0} {0})\" stroke=\"{CREAM}\" stroke-opacity=\"{1}\" stroke-width=\"{2}\"/>\
             <path d=\"{data}\" stroke=\"{INK}\" stroke-opacity=\"{3}\" stroke-width=\"{2}\"/>",
            num(1.1 * u), num(0.45 * a), num(w * u), num(0.15 + 0.7 * a)
        ));
    }
    out + "</g>"
}

/// Hair-thin marks in a few directions, each a dark groove with a bright lip.
fn scratches(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let mut rng = Rng::new(ctx.doc.style.seed as u64 ^ 0x5c2a);
    let (r, u) = (geom.rect, geom.unit / 1000.0);
    let area = (r.width() * r.height() / (geom.unit * geom.unit)).clamp(0.2, 5.0);
    let n = ((40.0 + 130.0 * a) * area) as usize;
    let mut sets = [BezPath::new(), BezPath::new(), BezPath::new()];
    for i in 0..n {
        let from = Point::new(rng.range(r.x0, r.x1), rng.range(r.y0, r.y1));
        // Most follow one of two hands, a few go astray.
        let lean = if rng.chance(0.15) { rng.range(0.0, 3.1) } else if rng.chance(0.65) { rng.range(0.55, 0.95) } else { rng.range(2.0, 2.3) };
        let len = u * rng.range(20.0, 60.0) * if rng.chance(0.12) { 6.0 } else { 1.0 + 2.0 * rng.f64() };
        let to = from + len * Vec2::from_angle(lean);
        let mid = from.midpoint(to) + 0.03 * len * rng.range(-1.0, 1.0) * Vec2::from_angle(lean + 1.57);
        let p = &mut sets[i % 3];
        p.move_to(from);
        p.quad_to(mid, to);
    }
    let mut out = String::from("<g fill=\"none\" stroke-linecap=\"round\">");
    for (p, w) in sets.iter().zip([0.8, 1.3, 2.1]) {
        let data = d(p);
        out.push_str(&format!(
            "<path d=\"{data}\" stroke=\"#0c0705\" stroke-opacity=\"{}\" stroke-width=\"{}\"/>\
             <path d=\"{data}\" transform=\"translate({} {})\" stroke=\"#fff8ea\" stroke-opacity=\"{}\" stroke-width=\"{}\"/>",
            num(0.3 + 0.5 * a), num(w * 1.2 * u), num(0.9 * u), num(-0.9 * w * u), num(0.35 + 0.6 * a), num(w * u)
        ));
    }
    out + "</g>"
}

fn grunge(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    surface(ctx, geom, &format!("grunge:{a}"), |fx| {
        let big = fx.noise(0.0045, 0.006, 6);
        let dirt = fx.stain(big, INK, [5.5, 0.0, 0.0, 0.0, -3.3 + 0.55 * a]);
        let fine = fx.noise(0.12, 0.12, 3);
        let mask = fx.stain(fine, INK, [0.0, 5.0, 0.0, 0.0, -1.7]);
        let dirt = fx.comp("in", dirt, mask);
        let bare = fx.stain(big, CREAM, [0.0, 7.0, 0.0, 0.0, -4.6 + 0.6 * a]);
        let bare = fx.comp("in", bare, mask);
        let m = fx.merge(&[dirt, bare]);
        fx.matrix(m, dimmed(0.25 + 0.5 * a));
    })
}

fn dirt_edges(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let u = geom.unit / 1000.0;
    let ring = |c: &str, w: f64, o: f64, f: &str| {
        format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{c}\" stroke-opacity=\"{}\" stroke-width=\"{}\" filter=\"url(#{f})\"/>",
            d(&geom.path), num(o), num(w * u)
        )
    };
    if ctx.opts.draft {
        let f = soft(ctx, geom, 14.0);
        return ring("#2a1608", 60.0, 0.6 * a, &f);
    }
    let area = geom.rect.inflate(80.0 * u, 80.0 * u);
    let seed = ctx.doc.style.seed;
    let f = ctx.def("dirt-edge", |id| {
        let mut fx = Fx::new(u, seed);
        let soft = fx.blur(In::Source, 15.0);
        let n = fx.noise(0.03, 0.03, 5);
        let torn = fx.displace(soft, n, 90.0);
        let m = fx.stain(n, Rgb::BLACK, [0.0, 4.0, 0.0, 0.0, -1.2]);
        fx.comp("in", torn, m);
        fx.finish(id, area)
    });
    ring("#2a1608", 110.0, 0.4 + 0.6 * a, &f) + &ring("#f3e3c4", 14.0, 0.75 * a, &f)
}

/// Dots that grow towards the lower right.
fn halftone(_: &mut Ctx, geom: &Geom, a: f64) -> String {
    let u = geom.unit / 1000.0;
    dots(geom, INK, 15.0 * u, 0.55 * a, |t| 0.12 + 0.85 * t)
}

/// Screen of dots at 45°, sized by `size(t)` along the diagonal from the upper left (`t` = 0).
pub fn dots(geom: &Geom, c: Rgb, pitch: f64, opacity: f64, size: fn(f64) -> f64) -> String {
    let r = geom.rect;
    let pitch = pitch.max((r.width() + r.height()) / 260.0);
    let step = pitch * std::f64::consts::FRAC_1_SQRT_2;
    let (nx, ny) = ((r.width() / step) as i32 + 1, (r.height() / step) as i32 + 1);
    let mut out = String::new();
    for j in 0..=ny {
        for i in (j % 2..=nx).step_by(2) {
            let at = Point::new(r.x0 + i as f64 * step, r.y0 + j as f64 * step);
            let t = ((at.x - r.x0) / r.width() + (at.y - r.y0) / r.height()) / 2.0;
            let rad = num(pitch * 0.62 * size(t).clamp(0.0, 1.0));
            let right = num(pitch * 1.24 * size(t).clamp(0.0, 1.0));
            // A dot is a zero-length move plus two arcs: far shorter than a Bézier circle.
            if rad != "0" {
                out.push_str(&format!("M{} {}a{rad} {rad} 0 1 0 {right} 0a{rad} {rad} 0 1 0 -{right} 0", num(at.x - pitch * 0.62 * size(t)), num(at.y)));
            }
        }
    }
    format!("<path d=\"{out}\" fill=\"{c}\" fill-opacity=\"{}\"/>", num(opacity.clamp(0.0, 1.0)))
}

pub fn scanlines(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let u = geom.unit / 1000.0;
    let h = num(8.0 * u);
    let id = ctx.def(&format!("scan:{a}"), |id| {
        format!(
            "<pattern id=\"{id}\" width=\"{h}\" height=\"{h}\" patternUnits=\"userSpaceOnUse\">\
             <rect width=\"{h}\" height=\"{}\" fill=\"#05070c\" fill-opacity=\"{}\"/></pattern>",
            num(3.4 * u), num(0.75 * a)
        )
    });
    cover(geom, &format!("url(#{id})"))
        + &linear(ctx, geom, (0.0, 0.0), (0.0, 1.0), &[(0.0, CREAM, 0.0), (0.3, CREAM, 0.16 * a), (0.42, CREAM, 0.02 * a), (1.0, INK, 0.25 * a)])
}
