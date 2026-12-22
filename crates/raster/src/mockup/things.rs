//! Mug and phone.

use super::surface::{studio_sweep, wood};
use super::{cast, stencil, straight_text, Stage};
use crate::gfx::light::{lit, seen_from, studio};
use crate::gfx::noise::fbm;
use crate::gfx::{hex, mesh, mix, smooth, Buf, Field, Grid, Mat, Metal, Px, V3};
use crate::Image;
use std::f32::consts::{PI, TAU};

/// Height profile of a mug from the foot over the rim to the inside bottom: (radius, height).
const MUG: &[(f32, f32)] = &[
    (0.0, 0.0), (0.88, 0.0), (0.93, 0.01), (0.975, 0.045), (0.995, 0.10), (1.0, 0.18), (1.0, 0.50), (1.0, 0.90), (1.0, 1.96), (0.996, 2.0), (0.975, 2.018),
    (0.945, 2.012), (0.93, 1.99), (0.925, 1.90), (0.925, 1.0), (0.92, 0.22), (0.80, 0.10), (0.0, 0.09),
];

pub fn mug(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let mut b = studio_sweep(s.w, s.h, s.background(hex(0xb9b2a4)), 0.60);
    let r = 208.0 * k;
    let (cx, cy, pitch) = (w * 0.455, h * 0.775, 0.26f32);
    let (sp, cp) = pitch.sin_cos();
    // y up from the table in world space; screen y points down.
    let cam = move |p: V3| V3(cx + p.0, cy - p.1 * cp + p.2 * sp, p.2 * cp + p.1 * sp);
    let profile = |v: f32| {
        // Spend the steps evenly over the corner points.
        let t = v.clamp(0.0, 1.0) * (MUG.len() - 1) as f32;
        let i = (t as usize).min(MUG.len() - 2);
        let f = t - i as f32;
        (mix(MUG[i].0, MUG[i + 1].0, f) * r, mix(MUG[i].1, MUG[i + 1].1, f) * r)
    };
    let body = move |u: f32, v: f32| {
        let (rr, y) = profile(v);
        let (sa, ca) = (u * TAU).sin_cos();
        V3(-rr * sa, y, -rr * ca)
    };
    let handle = move |u: f32, v: f32| {
        // Ear-shaped loop to the right, a little towards the viewer, flat-oval in section.
        let a = mix(-0.60 * PI, 0.56 * PI, u);
        let (x, y) = (r * (0.90 + 0.60 * a.cos().max(-0.35) * 1.08), r * (1.02 + 0.66 * a.sin()));
        let (tx, ty) = (-a.sin(), a.cos());
        let (sv, cv) = (v * TAU).sin_cos();
        let grow = 1.0 + 0.45 * (2.0 * (u - 0.5)).abs().powi(6);
        let (thin, wide) = (0.075 * r * grow, 0.125 * r * grow);
        let (px, py) = (x + ty * thin * cv, y - tx * thin * cv);
        let yaw = 0.30f32;
        V3(px * yaw.cos() - wide * sv * yaw.sin(), py, px * yaw.sin() + wide * sv * yaw.cos())
    };
    let build = |f: &dyn Fn(V3) -> V3| {
        [Grid::new(200, (MUG.len() - 1) * 4, |u, v| f(body(u, v))), Grid::new(90, 40, |u, v| f(handle(u, v)))]
    };
    // Print area on the front.
    let (print_w, print_h) = (2.05 * r, 1.52 * r);
    let art = s.s.fit(print_w * 1.15, print_h * 1.15);
    let scale = 1.0 / 1.15;
    let glaze = s.color(hex(0xf2efe8));
    let ceramic = |c: V3, n: V3| {
        let env = studio(V3(2.0 * n.2 * n.0, 2.0 * n.2 * n.1, 2.0 * n.2 * n.2 - 1.0), 0.04);
        let fresnel = 0.05 + 0.6 * (1.0 - n.2.clamp(0.0, 1.0)).powi(4);
        lit(Mat::matt(c), n) * 0.93 + env * (fresnel * 0.75)
    };
    let front = mesh::draw(s.w, s.h, &build(&cam), |id, f| {
        let mut c = glaze;
        let mut dim = 1.0;
        if id == 0 {
            let t = f.v * (MUG.len() - 1) as f32;
            if t > 11.5 {
                // Inside: darker with depth.
                dim = mix(0.80, 0.42, smooth(12.0, 15.0, t));
            } else {
                let y = profile(f.v).1;
                let a = (f.u - 0.5) * TAU;
                let p = art.sample(a * r / scale + art.w as f32 / 2.0, (r * 1.02 - y) / scale + art.h as f32 / 2.0);
                c = p.over(Px::new(c, 1.0)).rgb();
                dim = 1.0 - 0.30 * smooth(0.35 * r, 0.0, y);
            }
        } else {
            dim = 0.94;
        }
        Px::new(ceramic(c, f.n) * dim, 1.0)
    });
    let ground = move |p: V3| cam(V3(p.0 + p.1 * 0.62, 0.0, p.2 - p.1 * 0.55));
    let shadow = mesh::draw(s.w, s.h, &build(&ground), |_, _| Px([1.0; 4])).alpha();
    cast(&mut b, &shadow, &[(0.0, 0.0, 30.0 * k, 0.40), (0.0, 0.0, 9.0 * k, 0.22)]);
    let foot = Field::from_fn(s.w, s.h, |x, y| smooth(1.10, 0.85, ((x - cx) / (0.97 * r)).hypot((y - cy) / (0.97 * r * sp))));
    cast(&mut b, &foot, &[(3.0 * k, 3.0 * k, 6.0 * k, 0.6)]);
    b.over(&front, 0, 0);
    b.finish(0.20, 0.015)
}

pub fn phone(s: &Stage) -> Image {
    let (w, h, k, metal) = (s.w as f32, s.h as f32, s.k, s.metal(Metal::Silver));
    let mut b = wood(s.w, s.h, 520.0 * k, 0.0, s.background(hex(0xa98c6c)), s.seed(1));
    let (hw, hh, angle) = (216.0, 446.0, 0.13f32);
    let (sin, cos) = angle.sin_cos();
    let local = |x: f32, y: f32| {
        let (dx, dy) = ((x - w / 2.0) / k, (y - h / 2.0) / k);
        (dx * cos + dy * sin, dy * cos - dx * sin)
    };
    let rounded = |u: f32, v: f32, inset: f32| {
        let r = 66.0 - inset;
        let (ex, ey) = (u.abs() - hw + inset + r, v.abs() - hh + inset + r);
        r - ex.max(0.0).hypot(ey.max(0.0)) - ex.max(ey).min(0.0)
    };
    let ground = s.color({
        let c = s.s.livery();
        if c.luma() > 0.3 { s.s.main_color() * 0.55 } else { c }
    });
    // Small repeat of the design as tone-on-tone pattern.
    let tile = s.s.fit(74.0, 74.0);
    let motif = Field { w: tile.w, h: tile.h, v: tile.px.iter().map(|p| p.a() * (0.35 + 0.65 * p.rgb().luma().cbrt())).collect() };
    let pattern = |u: f32, v: f32| {
        let (pu, pv) = (112.0, 128.0);
        let row = (v / pv).floor();
        let shift = if (row as i32).rem_euclid(2) == 0 { 0.0 } else { pu / 2.0 };
        let (fu, fv) = ((u + shift).rem_euclid(pu) - pu / 2.0, v - row * pv - pv / 2.0);
        motif.sample(fu + tile.w as f32 / 2.0, fv + tile.h as f32 / 2.0)
    };
    let art = s.s.fit(300.0 * k * 1.3, 380.0 * k * 1.3);
    let clock = straight_text("10:24", "sans", 86.0, 0.0, w / k / 2.0, h / k / 2.0 - 268.0);
    let day = straight_text("Tuesday 22 December", "sans", 21.0, 0.5, w / k / 2.0, h / k / 2.0 - 352.0);
    let words = stencil(s, &format!("<g transform=\"rotate({} {} {})\">{clock}{day}</g>", angle.to_degrees(), w / k / 2.0, h / k / 2.0));
    let screen = |u: f32, v: f32| {
        let glow = 1.45 - 1.0 * (u / 330.0).hypot((v - 60.0) / 560.0);
        let mut c = ground * glow.max(0.25);
        c = c + (ground * 1.2 + V3(0.02, 0.02, 0.02)) * (0.42 * pattern(u, v) * smooth(100.0, 330.0, u.hypot(v - 70.0)));
        let (au, av) = (u * k * 1.3 + art.w as f32 / 2.0, (v - 70.0) * k * 1.3 + art.h as f32 / 2.0);
        art.sample(au, av).over(Px::new(c, 1.0)).rgb()
    };
    let edge = Field::from_fn(s.w, s.h, |x, y| {
        let (u, v) = local(x, y);
        let d = rounded(u, v, 0.0);
        k * 9.0 * (1.0 - (1.0 - (d / 9.0).clamp(0.0, 1.0)).powi(2)).sqrt()
    });
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let (u, v) = local(x, y);
        let d = rounded(u, v, 0.0) * k;
        let a = smooth(-0.6, 0.6, d);
        if a <= 0.0 { return Px::default(); }
        let frame = metal.shade(seen_from(edge.normal(x, y, 1.0), x / w, y / h), 0.22) * 0.72;
        let glass = smooth(-0.6, 0.6, d - 7.0 * k);
        let lit_area = smooth(-0.6, 0.6, rounded(u, v, 17.0) * k);
        let island = smooth(-0.6, 0.6, (15.0 - (u.abs() - 38.0).max(0.0).hypot(v + hh - 48.0)) * k);
        let mut c = hex(0x08080a);
        c = c.lerp(screen(u, v), lit_area);
        c = c.lerp(hex(0xffffff) * 0.92, words.sample(x, y) * lit_area);
        c = c.lerp(hex(0x030304), island);
        // Long soft reflection of a window.
        let q = (u + v * 0.42) / 260.0;
        let sheen = 0.050 * smooth(-0.35, 0.10, q) * smooth(0.52, 0.50, q);
        c = c + V3(0.95, 0.98, 1.0) * sheen;
        Px::new(frame.lerp(c, glass), a)
    });
    // Buttons on the side.
    let buttons = Buf::from_fn(s.w, s.h, |x, y| {
        let (u, v) = local(x, y);
        let right = (u - hw).abs() < 4.0 && (v + 150.0).abs() < 46.0;
        let left = (u + hw).abs() < 4.0 && ((v + 190.0).abs() < 30.0 || (v + 112.0).abs() < 30.0);
        if right || left { Px::new(metal.shade(V3(u.signum() * 0.6, 0.1, 0.78), 0.3) * 0.55, 1.0) } else { Px::default() }
    });
    let mask = front.alpha();
    cast(&mut b, &mask, &[(26.0 * k, 36.0 * k, 26.0 * k, 0.55), (8.0 * k, 12.0 * k, 8.0 * k, 0.5)]);
    b.over(&buttons, 0, 0);
    b.over(&front, 0, 0);
    super::surface::falloff(&mut b, 0.4);
    let _ = fbm(0.0, 0.0, 1, 0);
    b.finish(0.25, 0.016)
}
