//! Designs mounted on, painted on or carved into walls.

use super::subject::relief;
use super::surface::{falloff, sky, stone_wall, weave, wood};
use super::{cast, Stage};
use crate::gfx::light::{diffuse, lit, seen_from, studio};
use crate::gfx::noise::{fbm, hash};
use crate::gfx::{hex, mesh, mix, smooth, Buf, Field, Grid, Mat, Metal, Px, V3};
use crate::Image;
use std::f32::consts::{PI, TAU};

/// The design as a slightly domed plate with a polished rim, on a canvas of the scene's size.
/// Returns the picture and its silhouette.
fn plate(s: &Stage, art: &Buf, x0: i64, y0: i64, dome: f32, gloss: f32) -> (Buf, Field) {
    let mask = art.alpha().placed(s.w, s.h, x0, y0, 0.0);
    let d = mask.distance().blur(1.6 * s.k);
    let reach = art.w.min(art.h) as f32 * 0.5;
    // Blurred, because distance alone has ridges running into the corners.
    let crown = Field::from_fn(s.w, s.h, |x, y| {
        let t = (d.sample(x, y) / reach).clamp(0.0, 1.0);
        dome * reach * (1.0 - (1.0 - t) * (1.0 - t))
    })
    .blur(reach * 0.22);
    let height = Field::from_fn(s.w, s.h, |x, y| 2.2 * s.k * smooth(0.0, 5.0 * s.k, d.sample(x, y))).blur(1.2 * s.k).zip(&crown, |a, b| a + b);
    let out = Buf::from_fn(s.w, s.h, |x, y| {
        let p = art.at(x as i64 - x0, y as i64 - y0);
        if p.a() <= 0.0 { return p; }
        let n = height.normal(x, y, 1.0);
        Px::new(lit(Mat::new(p.rgb(), 0.22, gloss), n), p.a())
    });
    (out, mask)
}

pub fn wall_shield(s: &Stage) -> Image {
    let k = s.k;
    let mut b = stone_wall(s.w, s.h, 128.0 * k, s.background(hex(0x9b958b)), s.seed(1));
    let art = s.s.fit(610.0 * k, 700.0 * k);
    let (x, y) = ((s.w - art.w) as i64 / 2, ((s.h - art.h) as f32 * 0.46) as i64);
    let (front, mask) = plate(s, &art, x, y, 0.10, 0.9);
    cast(&mut b, &mask, &[(38.0 * k, 52.0 * k, 34.0 * k, 0.55), (15.0 * k, 21.0 * k, 12.0 * k, 0.45), (4.0 * k, 6.0 * k, 4.0 * k, 0.5)]);
    b.over(&front, 0, 0);
    falloff(&mut b, 0.55);
    b.finish(0.28, 0.02)
}

/// Carves the design into a surface: light tinctures stand proud inside a sunk panel.
fn carve(s: &Stage, art: &Buf, x0: i64, y0: i64, depth: f32) -> Field {
    let shape = relief(art, 4.5 * s.k).placed(s.w, s.h, x0, y0, 0.0);
    let mask = art.alpha().placed(s.w, s.h, x0, y0, 0.0);
    let d = mask.distance().blur(1.6 * s.k);
    // A shield or seal is a panel with a fillet round it. A fillet round every leaf of a mantling
    // would bury the drawing, so full arms stand out from the wall as they are.
    let (all, wide) = d.v.iter().fold((0, 0), |(a, w), v| (a + usize::from(*v > 0.0), w + usize::from(*v > 20.0 * s.k)));
    let panel = smooth(0.55, 0.7, wide as f32 / all.max(1) as f32);
    Field::from_fn(s.w, s.h, |x, y| {
        let v = d.sample(x, y) / s.k;
        // A sunk border, a raised fillet, then the figures.
        let sink = smooth(-9.0, 0.0, v);
        let fillet = smooth(2.0, 5.0, v) * smooth(17.0, 13.0, v);
        let field = smooth(mix(0.0, 15.0, panel), mix(5.0, 20.0, panel), v);
        depth * (-0.75 * sink + 0.65 * fillet * panel + field * (0.95 * shape.sample(x, y) + 0.3 * (1.0 - panel)))
    })
    .blur(1.0 * s.k)
}

pub fn carved_stone(s: &Stage) -> Image {
    let k = s.k;
    let tint = s.color(hex(0xb9ad98));
    let art = s.s.fit(690.0 * k, 780.0 * k);
    let (x0, y0) = ((s.w - art.w) as i64 / 2, (s.h - art.h) as i64 / 2);
    let cut = carve(s, &art, x0, y0, 34.0 * k);
    let (seed, w, h) = (s.seed(1), s.w as f32, s.h as f32);
    // One big slab with a margin line, set among smaller blocks at the edges.
    let block = |x: f32, y: f32| {
        let e = x.min(w - x).min(y.min(h - y)) - 46.0 * k + 3.0 * k * fbm(x / (90.0 * k), y / (90.0 * k), 2, seed);
        (e.abs(), e > 0.0)
    };
    let height = Field::from_fn(s.w, s.h, |x, y| {
        let grain = 2.6 * fbm(x / (36.0 * k), y / (36.0 * k), 5, seed + 1) + 1.1 * fbm(x / (4.0 * k), y / (4.0 * k), 3, seed + 2);
        let pits = 3.0 * smooth(0.42, 0.75, fbm(x / (13.0 * k), y / (13.0 * k), 3, seed + 3));
        let chisel = 0.7 * ((x * 0.7 + y) / (7.0 * k) + 2.0 * fbm(x / (60.0 * k), y / (60.0 * k), 2, seed + 4)).sin();
        cut.v[y as usize * s.w + x as usize] + k * (grain - pits + chisel * 0.5) + 9.0 * k * smooth(1.0 * k, 9.0 * k, block(x, y).0)
    });
    let around = height.clone().blur(11.0 * k);
    let wide = height.clone().blur(34.0 * k);
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        let z = height.v[i];
        let n = height.normal(x, y, 1.15);
        let hollow = ((around.v[i] - z) / (13.0 * k)).clamp(-0.5, 1.0) * 0.5 + ((wide.v[i] - z) / (20.0 * k)).clamp(-0.4, 1.0) * 0.35;
        let stain = 1.0 + 0.16 * fbm(x / (170.0 * k), y / (210.0 * k), 5, seed + 5);
        let c = tint * stain;
        // Soot gathers in the hollows, edges are rubbed pale.
        let c = c.lerp(tint * V3(0.55, 0.48, 0.38), hollow.clamp(0.0, 0.8)).lerp(hex(0xd9cfbd), (-hollow * 0.9).clamp(0.0, 0.35));
        c * (diffuse(n) * (1.0 - 0.30 * hollow.max(0.0)) * (1.0 - 0.55 * height.shadow(x, y, 34.0 * k)) * 1.12 * if block(x, y).1 { 1.0 } else { 0.88 })
    });
    falloff(&mut b, 0.5);
    b.finish(0.25, 0.02)
}

pub fn carved_wood(s: &Stage) -> Image {
    let k = s.k;
    let tint = s.color(hex(0x8a5a33));
    let board = wood(s.w, s.h, 330.0 * k, 0.0, tint, s.seed(2));
    let art = s.s.fit(690.0 * k, 790.0 * k);
    let (x0, y0) = ((s.w - art.w) as i64 / 2, (s.h - art.h) as i64 / 2);
    let cut = carve(s, &art, x0, y0, 34.0 * k);
    let height = Field::from_fn(s.w, s.h, |x, y| {
        // Gouge marks on the sunk ground.
        let g = smooth(0.35, 0.0, cut.sample(x, y) / (34.0 * k) + 0.6);
        let marks = fbm(x / (15.0 * k), y / (19.0 * k), 2, s.seed(4)) * 1.8 * k * g;
        cut.v[y as usize * s.w + x as usize] + marks
    });
    let around = height.clone().blur(10.0 * k);
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        let n = height.normal(x, y, 1.1);
        // Grain follows the carved surface a little.
        let c = board.uv((y + height.v[i] * 0.9) / s.h as f32, x / s.w as f32).rgb();
        let hollow = ((around.v[i] - height.v[i]) / (13.0 * k)).clamp(-0.5, 1.0);
        let c = c * (1.0 - 0.55 * hollow.max(0.0)) * (1.0 + 0.35 * (-hollow).max(0.0));
        lit(Mat::new(c * 1.1, 0.45, 0.25), n) * (1.0 - 0.55 * height.shadow(x, y, 34.0 * k))
    });
    falloff(&mut b, 0.5);
    b.finish(0.25, 0.018)
}

/// Mitred moulding: height across the profile, `t` from the outer (0) to the inner edge (1).
fn moulding(t: f32) -> f32 {
    let bead = |c: f32, r: f32| (1.0 - ((t - c) / r).powi(2)).max(0.0).sqrt() * r;
    let cove = 0.55 * smooth(0.0, 0.42, t) - 0.35 * smooth(0.45, 0.92, t);
    cove + bead(0.10, 0.08) + bead(0.50, 0.10) + bead(0.93, 0.05)
}

pub fn framed_print(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let wall = s.background(hex(0x35493f));
    // Panelled study wall, painted.
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let c = super::cloth::damask(wall, x - w / 2.0, y - 30.0 * k, 150.0 * k);
        c * (1.0 + 0.05 * (weave(x, y, 2.2 * k, 5).0 - 0.5))
    });
    let (mw, mh) = if s.s.aspect() > 1.1 { (366.0 * k, 288.0 * k) } else { (300.0 * k, 372.0 * k) };
    let bar = 46.0 * k;
    let (cx, cy) = (w / 2.0, h * 0.485);
    let edge = |x: f32, y: f32| ((x - cx).abs() - mw).max((y - cy).abs() - mh);
    let mask = Field::from_fn(s.w, s.h, |x, y| smooth(0.7, -0.7, edge(x, y) - bar));
    cast(&mut b, &mask, &[(26.0 * k, 40.0 * k, 30.0 * k, 0.5), (8.0 * k, 13.0 * k, 9.0 * k, 0.45)]);
    let art = s.s.fit(mw * 2.0 - 150.0 * k, mh * 2.0 - 170.0 * k);
    let (x0, y0) = ((cx - art.w as f32 / 2.0) as i64, (cy - art.h as f32 / 2.0 - 4.0 * k) as i64);
    let gilt = Metal::Gold;
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let t = 1.0 - edge(x, y) / bar;
        if (-0.05..=1.05).contains(&t) { moulding(t.clamp(0.0, 1.0)) * 21.0 * k } else { 0.0 }
    })
    .blur(0.8 * k);
    let tooth = |x: f32, y: f32| weave(x, y, 2.4 * k, 3).0;
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let e = edge(x, y);
        let a = mask.sample(x, y);
        if a <= 0.0 { return Px::default(); }
        if e > 0.0 {
            // Rubbed water gilding over red bole.
            let n = z.normal(x, y, 1.0);
            let wear = fbm(x / (26.0 * k), y / (26.0 * k), 4, s.seed(3)) + 0.4 * fbm(x / (5.0 * k), y / (5.0 * k), 2, s.seed(4));
            let mitre = ((x - cx).abs() - mw - ((y - cy).abs() - mh)).abs();
            let gold = gilt.shade(seen_from(n, x / w, y / h), 0.24 + 0.08 * wear) * 0.9;
            let c = gold.lerp(hex(0x5a2415) * diffuse(n), smooth(0.38, 0.75, wear) * 0.75);
            return Px::new(c * mix(0.62, 1.0, smooth(0.2 * k, 1.6 * k, mitre)), a);
        }
        // Mount with a bevelled window, then heavy paper.
        let m = -e;
        let bevel = m - 44.0 * k;
        let c = if bevel < 0.0 {
            hex(0xe9e2d2) * (1.0 + 0.010 * (tooth(x, y) - 0.5))
        } else if bevel < 4.0 * k {
            // Each side of the bevel faces its own way.
            let across = (y - cy).abs() - mh > (x - cx).abs() - mw;
            let towards_light = if across { y > cy } else { x > cx };
            hex(0xf6f1e6) * if towards_light { 1.12 } else { 0.74 }
        } else {
            let p = art.at(x as i64 - x0, y as i64 - y0);
            p.over(Px::new(hex(0xf1eadb) * (1.0 + 0.012 * (tooth(x, y) - 0.5)), 1.0)).rgb()
        };
        // Shade under the frame's lip and the mount's edge.
        let lip = (m.min(1e3) / (15.0 * k)).min((x - cx + mw) / (15.0 * k)).min((y - cy + mh) / (22.0 * k));
        let under = 1.0 - 0.45 * smooth(1.0, 0.0, lip);
        let inner = if bevel > 4.0 * k { 1.0 - 0.18 * smooth(9.0 * k, 0.0, (x - cx + mw - 48.0 * k).min(y - cy + mh - 48.0 * k)) } else { 1.0 };
        Px::new(c * (0.96 * under * inner), a)
    });
    b.over(&front, 0, 0);
    // Faint window reflected in the glass.
    b.each(|x, y, p| {
        if edge(x, y) > 0.0 { return p; }
        let t = (x - cx) / mw + 0.42 * (y - cy) / mh;
        let g = 0.050 * smooth(-0.95, -0.80, t) * smooth(-0.30, -0.42, t) + 0.030 * smooth(-0.24, -0.16, t) * smooth(0.0, -0.06, t);
        Px::new(p.rgb() + V3(1.0, 1.0, 1.0) * g, 1.0)
    });
    falloff(&mut b, 0.5);
    b.finish(0.25, 0.018)
}

pub fn pub_sign(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let mut b = match s.o.background {
        None => sky(s.w, s.h, s.seed(11)),
        Some(_) => super::surface::studio_sweep(s.w, s.h, s.background(V3::default()), 1.4),
    };
    b.blur(5.0 * k);
    // Corner of the inn on the left.
    let wall_x = 150.0 * k;
    let bricks = stone_wall((wall_x + 4.0) as usize, s.h, 74.0 * k, hex(0xb8a88e), s.seed(1));
    b.over(&bricks, 0, 0);
    b.each(|x, _, p| {
        let edge = smooth(wall_x - 30.0 * k, wall_x + 3.0, x) * smooth(wall_x + 6.0, wall_x + 3.0, x);
        Px::new(p.rgb() * (1.0 - 0.5 * edge), 1.0)
    });

    let board = s.color(hex(0x1e2f2a));
    let (cx, top) = (w * 0.575, 292.0 * k);
    let a = s.s.aspect().clamp(0.62, 1.25);
    let (bw, bh) = if a < 0.95 { (560.0 * k * a.max(0.78), 560.0 * k) } else { (560.0 * k, 560.0 * k / a) };
    let art = s.s.fit(bw - 84.0 * k, bh - 84.0 * k);
    // Board with an arched top edge.
    let arch = 46.0 * k;
    let inside = |x: f32, y: f32| {
        let t = ((x - cx) / (bw / 2.0)).clamp(-1.2, 1.2);
        let shoulder = 0.62;
        let crown = if t.abs() < shoulder { arch * (0.5 + 0.5 * (PI * t / shoulder).cos()) } else { 0.0 };
        (bw / 2.0 - (x - cx).abs()).min(y - top + crown).min(top + bh - y)
    };
    let mask = Field::from_fn(s.w, s.h, |x, y| smooth(-0.7, 0.7, inside(x, y)));
    let d = mask.distance().blur(1.6 * s.k);
    let rim = 26.0 * k;
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let t = 1.0 - d.sample(x, y) / rim;
        if t > 0.0 { moulding(t.clamp(0.0, 1.0)) * 13.0 * k } else { 0.0 }
    })
    .blur(0.8 * k);
    let grain = wood(s.w, s.h, 260.0 * k, 0.0, hex(0x808080), s.seed(3));
    let (x0, y0) = ((cx - art.w as f32 / 2.0) as i64, (top + (bh - art.h as f32) / 2.0 - 2.0 * k) as i64);
    let painted = Buf::from_fn(s.w, s.h, |x, y| {
        let a = mask.sample(x, y);
        if a <= 0.0 { return Px::default(); }
        let n = z.normal(x, y, 1.0);
        let age = fbm(x / (40.0 * k), y / (40.0 * k), 5, s.seed(5));
        let texture = mix(1.0, grain.uv(y / h, x / w).rgb().luma() / 0.18, 0.18);
        if d.sample(x, y) < rim {
            return Px::new(Metal::Gold.shade(n, 0.42) * (0.80 + 0.12 * age), a);
        }
        let shade = 1.0 - 0.45 * smooth(rim + 13.0 * k, rim, d.sample(x, y));
        let c = art.at(x as i64 - x0, y as i64 - y0).over(Px::new(board, 1.0)).rgb();
        let gloss = studio(V3(0.1, -0.45 - 0.4 * (y - top) / bh, 0.8), 0.6) * 0.012;
        Px::new(c * (texture * shade * (1.0 + 0.06 * age)) + gloss, a)
    });

    // Wrought iron: a bar from the wall with a scroll below it and two hangers.
    let bar_y = 168.0 * k;
    let tube = |path: &dyn Fn(f32) -> (f32, f32), r: f32, steps: usize| {
        Grid::new(14, steps, |u, v| {
            let (a, b) = (path(v - 0.002), path(v + 0.002));
            let (tx, ty) = (b.0 - a.0, b.1 - a.1);
            let l = tx.hypot(ty).max(1e-5);
            let p = path(v);
            let (sa, ca) = (PI * (1.0 + u)).sin_cos();
            let taper = r * mix(1.0, 0.45, smooth(0.86, 1.0, v));
            V3(p.0 - ty / l * taper * ca, p.1 + tx / l * taper * ca, -taper * sa)
        })
    };
    let spiral = |cx: f32, cy: f32, r0: f32, a0: f32, turns: f32| move |v: f32| {
        let a = a0 + turns * TAU * v;
        let r = r0 * (1.0 - 0.86 * v.clamp(0.0, 1.0));
        (cx + r * a.cos(), cy + r * a.sin())
    };
    let end_x = cx + bw / 2.0 + 26.0 * k;
    let hang = [cx - bw * 0.36, cx + bw * 0.36];
    let mut iron = vec![
        tube(&|v| (mix(wall_x - 10.0 * k, end_x + 60.0 * k, v), bar_y), 8.5 * k, 8),
        tube(&|v| {
            // Brace: a rising S from the wall to the bar.
            let (p0, p1, p2, p3) = ((wall_x - 4.0 * k, top + 150.0 * k), (wall_x + 6.0 * k, top + 10.0 * k), (wall_x + 40.0 * k, bar_y + 30.0 * k), (wall_x + 190.0 * k, bar_y + 6.0 * k));
            let q = 1.0 - v;
            let f = |a: f32, b: f32, c: f32, d: f32| q * q * q * a + 3.0 * q * q * v * b + 3.0 * q * v * v * c + v * v * v * d;
            (f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1))
        }, 7.0 * k, 60),
        tube(&spiral(end_x + 60.0 * k, bar_y - 28.0 * k, 28.0 * k, PI / 2.0, -1.5), 7.0 * k, 90),
        tube(&spiral(wall_x + 62.0 * k, bar_y + 62.0 * k, 40.0 * k, PI * 1.15, 1.6), 5.5 * k, 90),
        tube(&spiral(cx - 58.0 * k, bar_y - 48.0 * k, 46.0 * k, PI * 0.42, 1.6), 5.5 * k, 90),
        tube(&spiral(cx + 58.0 * k, bar_y - 48.0 * k, 46.0 * k, PI * 0.58, -1.6), 5.5 * k, 90),
    ];
    for x in hang {
        for i in 0..5 {
            // Chain links, alternately seen flat and edge-on.
            let (y0, y1) = (bar_y, top + 6.0 * k);
            let len = (y1 - y0) / 5.0;
            let c = y0 + len * (i as f32 + 0.5);
            let wide = if i % 2 == 0 { 8.5 * k } else { 2.2 * k };
            iron.push(tube(&move |v| { let a = TAU * v; (x + wide * a.cos(), c + len * 0.66 * a.sin()) }, 3.6 * k, 40));
        }
    }
    let metal = mesh::draw(s.w, s.h, &iron, |_, f| {
        let g = 0.85 + 0.3 * hash((f.pos.0 / k) as i32 / 3, (f.pos.1 / k) as i32 / 3, 3);
        Px::new(Metal::Silver.shade(f.n, 0.55) * V3(0.115, 0.112, 0.115) * g + V3(0.004, 0.004, 0.005), 1.0)
    });
    // Shadow of bracket and board on the wall.
    let on_wall = metal.alpha();
    let limit = (wall_x + 2.0) as usize;
    let mut soft = on_wall.zip(&mask, f32::max).blur(9.0 * k);
    soft.v.iter_mut().enumerate().for_each(|(i, v)| if i % s.w >= limit { *v = 0.0 });
    b.shade_by(&soft, 0.0, 14.0 * k, 0.5);
    b.over(&painted, 0, 0);
    b.over(&metal, 0, 0);
    b.finish(0.22, 0.018)
}
