//! Flags, banners and tapestries.

use super::surface::{falloff, plaster, sky, stone_wall, wood};
use super::{cast, Stage};
use crate::animation::{cloth, cloth_light, view, weave_tone, FlagSheet, WaveOptions};
use crate::gfx::light::{lit, studio};
use crate::gfx::noise::{fbm, hash, noise};
use crate::gfx::{hex, mesh, mix, smooth, Buf, Frag, Grid, Mat, Metal, Px, V3};
use crate::Image;
use std::f32::consts::{PI, TAU};

/// Upright cylinder seen from the front.
pub(crate) fn cylinder(x: f32, y0: f32, y1: f32, r: f32) -> Grid {
    Grid::new(28, 1, move |u, v| {
        let a = PI * (1.0 + u);
        V3(x + r * a.cos(), mix(y0, y1, v), -r * a.sin())
    })
}

/// Turned shape around a vertical axis. `profile(v)` gives (radius, height); `tilt` looks at it from
/// above, in radians.
pub(crate) fn turned(x: f32, y: f32, tilt: f32, steps: usize, profile: impl Fn(f32) -> (f32, f32)) -> Grid {
    let (s, c) = tilt.sin_cos();
    Grid::new(72, steps, move |u, v| {
        let (r, h) = profile(v);
        let (sa, ca) = (u * TAU).sin_cos();
        V3(x + r * ca, y + h * c + r * sa * s, r * sa * c - h * s)
    })
}

/// Radius profile from corner points (radius, height), joined by straight lines.
pub(crate) fn polyline(points: &'static [(f32, f32)], k: f32) -> impl Fn(f32) -> (f32, f32) {
    move |v| {
        let t = v.clamp(0.0, 1.0) * (points.len() - 1) as f32;
        let i = (t as usize).min(points.len() - 2);
        let (a, b, f) = (points[i], points[i + 1], t - i as f32);
        (mix(a.0, b.0, f) * k, mix(a.1, b.1, f) * k)
    }
}

pub(crate) fn sphere(x: f32, y: f32, r: f32, squash: f32) -> Grid {
    turned(x, y, 0.0, 24, move |v| (r * (PI * v).sin(), -r * squash * (PI * v).cos()))
}

pub fn flag_pole(s: &Stage) -> Image {
    let (w, h) = (s.w as f32, s.h as f32);
    let mut b = match s.o.background {
        None => sky(s.w, s.h, s.seed(3)),
        Some(_) => super::surface::studio_sweep(s.w, s.h, s.background(V3::default()), 1.4),
    };
    let flag = s.s.flag(s.o.color.map(|_| s.color(V3::default())));
    let o = WaveOptions { wind: 0.86, amplitude: 1.12, aspect: flag.aspect, ..Default::default() };
    let height = (h * 0.60).min(w * 0.78 / o.aspect);
    let (px, py) = (w * 0.5 - height * o.aspect * 0.5 + 0.02 * w, h * 0.115);
    let art = flag.art.resized((height * o.aspect * 1.4) as usize, (height * 1.4) as usize);
    let sheet = FlagSheet { art: &art, hemmed: flag.rectangular };
    let t = 0.13 + 0.17 * s.o.seed as f32;
    let r = 7.5 * s.k;
    let pole = px - r * 0.9;
    let cap = py - 22.0 * s.k;
    let sheets = [
        Grid::new(150, 80, |u, v| cloth(u, v, t.fract(), &o) * height).project(|p| view(p) + V3(px, py, 0.0)),
        cylinder(pole, cap, h + 10.0, r),
        turned(pole, cap - 3.0 * s.k, 0.0, 12, polyline(&[(0.0, -5.0), (6.0, -5.0), (9.5, -2.0), (9.5, 2.0), (6.0, 5.0), (0.0, 5.0)], s.k)),
        sphere(pole, cap - 20.0 * s.k, 13.5 * s.k, 1.0),
    ];
    let front = mesh::draw(s.w, s.h, &sheets, |id, f| match id {
        0 => sheet.shade(f, height),
        1 => {
            // The flag shades its pole a little.
            let shade = 1.0 - 0.25 * smooth(height * 1.05, 0.0, f.pos.1 - py) * smooth(-0.4, 0.9, f.n.0);
            Px::new(lit(Mat::new(hex(0xd8d9d8), 0.30, 0.8), f.n) * shade, 1.0)
        }
        _ => Px::new(Metal::Gold.shade(f.n, 0.16), 1.0),
    });
    b.over(&front, 0, 0);
    b.finish(0.20, 0.018)
}

/// Hanging cloth: folds that start small at the top and open towards the hem.
struct Hanging {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// Depth of the folds in pixels at the hem.
    depth: f32,
    folds: f32,
    seed: u32,
}

impl Hanging {
    fn depth_at(&self, u: f32, v: f32) -> f32 {
        let open = 0.35 + 0.65 * v.clamp(0.0, 1.0).powf(0.8);
        let bend = 0.22 * noise(u * 2.0, v * 1.4, self.seed) + 0.10 * v * noise(u * 3.0 + 9.0, v * 2.0, self.seed + 1);
        let f = (TAU * (self.folds * (u + bend * 0.35) + 0.13 * self.seed as f32)).sin();
        let g = (TAU * (self.folds * 1.73 * (u + bend * 0.3) + 0.4)).sin();
        let slack = 0.35 * fbm(u * 2.2, v * 1.8, 2, self.seed + 5);
        self.depth * open * (0.55 * f + 0.25 * g + slack)
    }

    fn grid(&self) -> Grid {
        Grid::new(170, 120, |u, v| {
            let z = self.depth_at(u, v);
            let gather = 1.0 - 0.018 * v * (1.0 - v) * 4.0;
            // Seen from slightly above the hem, so the folds show there.
            V3(self.x + self.w * (0.5 + (u - 0.5) * gather) + z * 0.12, self.y + self.h * v + z * 0.42 * v * v, z)
        })
    }
}

/// Woollen or damask cloth in a banner: tone-on-tone figure plus thread.
pub fn damask(c: V3, x: f32, y: f32, scale: f32) -> V3 {
    // Ogival net with a leaf in each cell.
    let (u, v) = (x / scale, y / scale * 0.62);
    let figure = {
        let (fu, fv) = (u - u.floor() - 0.5, v - v.floor() - 0.5);
        let ogive = (fu.abs() * 2.0 + (1.0 - (fv.abs() * 2.0 * PI * 0.5).cos()) - 1.0).abs();
        let leaf = (fu.abs() * (3.6 + 5.0 * (fv + 0.2).max(0.0)) + (fv + 0.02).abs() * 2.6).min(1.2);
        let vein = smooth(0.03, 0.012, fu.abs());
        smooth(0.10, 0.05, ogive).max(smooth(0.62, 0.52, leaf) * (1.0 - vein))
    };
    let k = if c.luma() > 0.35 { 0.92 } else { 1.17 };
    c * mix(1.0, k, figure)
}

/// Cloth of a hanging banner with woven gold border; the design goes on top.
pub(crate) fn banner_art(s: &super::Subject, w: f32, h: f32, share: f32, color: V3) -> Buf {
    let gold = hex(0xb98a34);
    let t = w.min(h);
    let ground = Buf::paint(w as usize, h as usize, |x, y| {
        let e = x.min(w - x).min(y.min(h - y)) / t;
        let c = damask(color, x - w / 2.0, y, t * 0.17);
        let band = smooth(0.032, 0.034, e) * smooth(0.062, 0.060, e);
        let line = smooth(0.070, 0.0715, e) * smooth(0.0775, 0.076, e);
        let twist = 0.80 + 0.35 * (((x + y) / t * 95.0).sin() * 0.5 + 0.5);
        c.lerp(gold * twist, band.max(line))
    });
    let art = s.fit(w * share, h * share);
    let mut b = ground;
    let (x, y) = ((w - art.w as f32) / 2.0, (h - art.h as f32) * 0.46);
    let shadow = art.alpha().placed(b.w, b.h, x as i64, y as i64, 0.0);
    cast(&mut b, &shadow, &[(0.003 * t, 0.005 * t, 0.006 * t, 0.55)]);
    b.over(&art, x as i64, y as i64);
    b
}

/// Shades hanging cloth; `scale` is the pixel size of the banner's shorter side.
fn hung(art: &Buf, f: &Frag, scale: f32, depth: f32, z: f32) -> Px {
    let p = art.uv(f.u, f.v);
    let thread = weave_tone(f.u * 330.0, f.pos.1 / scale * 330.0);
    let pit = 1.0 - 0.38 * smooth(0.15, -0.8, z / depth);
    let light = cloth_light(f.n) * thread * pit;
    let c = p.rgb().saturate(1.0 + 0.2 * (1.0 - light).clamp(-0.5, 0.8));
    Px::new(c * light + V3(1.0, 0.95, 0.85) * (0.016 * smooth(1.05, 1.4, light)), p.a())
}

pub fn crossbar_banner(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let mut b = plaster(s.w, s.h, 260.0 * k, s.background(hex(0xb9ab95)), s.seed(1));
    falloff(&mut b, 0.42);
    let aspect = if s.s.hangs { s.s.aspect().clamp(0.5, 1.45) } else { 0.74 };
    let (bw, bh) = if aspect > 0.80 { (620.0 * k, 620.0 * k / aspect) } else { (740.0 * k * aspect, 740.0 * k) };
    let top = (h - bh) * 0.52 + 26.0 * k;
    let art = if s.s.hangs {
        s.s.art.resized((bw * 1.3) as usize, (bh * 1.3) as usize)
    } else {
        banner_art(s.s, bw * 1.3, bh * 1.3, 0.74, s.color(s.s.livery()))
    };
    let cloth = Hanging { x: (w - bw) / 2.0, y: top, w: bw, h: bh, depth: 30.0 * k, folds: 3.4, seed: s.seed(5) };
    let (bar, r) = (top - 4.0 * k, 10.0 * k);
    let (x0, x1) = (cloth.x - 38.0 * k, cloth.x + bw + 38.0 * k);
    let (nail_x, nail_y) = (w / 2.0, bar - 0.20 * bw);
    let rod = Grid::new(1, 24, |u, v| {
        let a = PI * (1.0 + v);
        V3(mix(x0, x1, u), bar + r * a.cos(), -r * a.sin())
    });
    let finial = |x: f32, dir: f32| {
        Grid::new(48, 40, move |u, v| {
            let rr = r * (0.9 + 0.55 * (PI * v).sin() + 0.22 * (3.0 * PI * v).sin()) * if v > 0.92 { ((1.0 - v) / 0.08).sqrt() } else { 1.0 };
            let (sa, ca) = (u * TAU).sin_cos();
            V3(x + dir * v * 46.0 * k, bar + rr * ca, rr * sa)
        })
    };
    let cord = |x: f32| {
        Grid::new(2, 200, move |u, v| {
            let (cx, cy) = (mix(x, nail_x, v), mix(bar - r * 0.4, nail_y, v) + 5.0 * k * (PI * v).sin());
            let a = PI * (1.0 + u);
            V3(cx + 2.8 * k * a.cos(), cy, 2.0 * k - 2.8 * k * a.sin())
        })
    };
    let loops = (0..7).map(|i| {
        let c = cloth.x + bw * (0.045 + 0.91 * i as f32 / 6.0);
        let (half, rr) = (bw * 0.028, r + 3.5 * k);
        // Over the front of the bar, then straight down onto the banner.
        Grid::new(6, 30, move |u, v| {
            let a = PI * (1.0 + 0.62 * v.min(0.8) / 0.8);
            let fall = (v - 0.8).max(0.0) / 0.2 * 15.0 * k;
            V3(c + half * (2.0 * u - 1.0) * (1.0 - 0.10 * (PI * v).sin()), bar + rr * a.cos() + fall, cloth.depth - rr * a.sin() + 2.0 * k * (TAU * 1.5 * u + i as f32).sin())
        })
    });
    let mut sheets = vec![cloth.grid(), rod, finial(x0 + 3.0 * k, -1.0), finial(x1 - 3.0 * k, 1.0), cord(x0 + 14.0 * k), cord(x1 - 14.0 * k), sphere(nail_x, nail_y, 8.0 * k, 1.0)];
    let fixed = sheets.len();
    sheets.extend(loops);
    let strap = art.uv(0.02, 0.02).rgb();
    let front = mesh::draw(s.w, s.h, &sheets, |id, f| match id {
        0 => hung(&art, f, bw.min(bh), cloth.depth, cloth.depth_at(f.u, f.v)),
        1..=3 => {
            let grain = 0.8 + 0.3 * fbm(f.pos.0 / (60.0 * k), f.pos.1 / (4.0 * k), 3, 4);
            let c = if id == 1 { hex(0x5b3a20) * grain } else { hex(0xa87a2c) };
            Px::new(if id == 1 { lit(Mat::new(c, 0.3, 0.7), f.n) } else { Metal::Gold.shade(f.n, 0.28) }, 1.0)
        }
        4 | 5 => Px::new(hex(0xa8843f) * (0.65 + 0.5 * ((f.pos.1 / k * 0.9 + f.u * 3.0).sin() * 0.5 + 0.5)) * cloth_light(f.n), 1.0),
        6 => Px::new(Metal::Bronze.shade(f.n, 0.25), 1.0),
        i if i >= fixed => {
            let edge = smooth(0.0, 0.08, f.u.min(1.0 - f.u));
            Px::new(strap * (cloth_light(f.n) * (0.72 + 0.28 * edge) * weave_tone(f.u * 20.0, f.v * 30.0)), 1.0)
        }
        _ => Px::default(),
    });
    let mask = front.alpha();
    cast(&mut b, &mask, &[(24.0 * k, 34.0 * k, 26.0 * k, 0.42), (9.0 * k, 12.0 * k, 8.0 * k, 0.34)]);
    b.over(&front, 0, 0);
    b.finish(0.22, 0.02)
}

/// Weathered limestone.
const STONE: V3 = V3(0.366, 0.323, 0.258);

pub fn castle_gate(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let mut b = stone_wall(s.w, s.h, 62.0 * k, s.background(STONE), s.seed(1));
    gate(&mut b, s);
    // The tapestry keeps its own proportions; other designs are set into it.
    let aspect = 0.60;
    let bh = 600.0 * k;
    let bw = bh * aspect;
    let color = s.color(s.s.livery());
    // Wide designs need all the width there is.
    let share = if s.s.aspect() > 1.3 { 0.84 } else { 0.76 };
    let mut art = banner_art(s.s, bw * 1.4, bh * 1.4, share, color);
    // Dovetailed hem.
    let (aw, ah) = (art.w as f32, art.h as f32);
    let cut = |x: f32, y: f32| {
        let tail = 0.80 + 0.19 * ((x / aw - 0.5).abs() * 2.0);
        (tail - y / ah) * ah
    };
    art.each(|x, y, p| {
        let e = cut(x, y);
        let gold = hex(0xb98a34) * (0.8 + 0.3 * ((x * 0.5).sin() * 0.5 + 0.5));
        let band = smooth(aw * 0.028, aw * 0.032, e) * smooth(aw * 0.064, aw * 0.060, e);
        let inside = smooth(-0.5, 0.5, e);
        Px::new(p.rgb().lerp(gold, band), inside)
    });
    let cloth = Hanging { x: (w - bw) / 2.0, y: 78.0 * k, w: bw, h: bh, depth: 23.0 * k, folds: 2.8, seed: s.seed(5) };
    let bar = cloth.y - 3.0 * k;
    let r = 8.0 * k;
    let iron = Grid::new(1, 24, |u, v| {
        let a = PI * (1.0 + v);
        V3(mix(cloth.x - 30.0 * k, cloth.x + bw + 30.0 * k, u), bar + r * a.cos(), 14.0 * k - r * a.sin())
    });
    let sheets = [cloth.grid(), iron, sphere(cloth.x - 32.0 * k, bar, 13.0 * k, 1.0), sphere(cloth.x + bw + 32.0 * k, bar, 13.0 * k, 1.0)];
    let front = mesh::draw(s.w, s.h, &sheets, |id, f| match id {
        0 => hung(&art, f, bw, cloth.depth, cloth.depth_at(f.u, f.v)),
        _ => Px::new(Metal::Silver.shade(f.n, 0.5) * V3(0.20, 0.19, 0.18), 1.0),
    });
    cast(&mut b, &front.alpha(), &[(22.0 * k, 30.0 * k, 22.0 * k, 0.45), (8.0 * k, 11.0 * k, 7.0 * k, 0.36)]);
    b.over(&front, 0, 0);
    falloff(&mut b, 0.5);
    // Warm torchlight from both sides below.
    b.each(|x, y, p| {
        let glow = |cx: f32| (-((x / w - cx).powi(2) * 9.0 + (y / h - 0.62).powi(2) * 7.0)).exp();
        let g = 0.30 * (glow(-0.02) + glow(1.02));
        let c = p.rgb();
        Px::new(c * V3(1.0 + 1.1 * g, 1.0 + 0.55 * g, 1.0 + 0.1 * g), p.a())
    });
    b.finish(0.30, 0.02)
}

/// Pointed archway with a studded oak door at the bottom of the picture.
fn gate(b: &mut Buf, s: &Stage) {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let (cx, spring, half) = (w / 2.0, h - 150.0 * k, 235.0 * k);
    // Two-centred arch: positive inside the opening.
    let inside = |x: f32, y: f32| {
        let dx = (x - cx).abs();
        if y > spring { half - dx } else { half * 1.45 - (dx + half * 0.45).hypot(y - spring) }
    };
    let door = wood(s.w, s.h, 210.0 * k, 0.0, hex(0x5a3a22), s.seed(9));
    let ring = 58.0 * k;
    let stone_tint = s.background(STONE) * V3(1.04, 0.98, 0.88);
    b.each(|x, y, p| {
        let d = inside(x, y);
        if d < -ring - 6.0 * k {
            return p;
        }
        if d < 0.0 {
            // Voussoirs: wedge stones around the opening.
            let a = if y > spring { (spring - y) / (62.0 * k) } else { (spring - y).atan2((x - cx).abs() + half * 0.45) * half * 1.45 / (58.0 * k) };
            let id = a.floor();
            let joint = (a - id).min(1.0 - (a - id)) * 58.0 * k;
            let rough = |x: f32, y: f32| fbm(x / (26.0 * k) + id * 9.0, y / (26.0 * k), 5, s.seed(6)) + 0.25 * fbm(x / (4.0 * k), y / (4.0 * k), 2, s.seed(7));
            // Same light as on the wall: slope towards the upper left.
            let relief = rough(x + 1.5 * k, y + 2.0 * k) - rough(x - 1.5 * k, y - 2.0 * k);
            let stone = stone_tint * (1.0 + 1.1 * relief.clamp(-0.4, 0.4) + 0.18 * rough(x * 0.3, y * 0.3));
            let tone = 0.95 + 0.25 * hash(id as i32, (x > cx) as i32, s.seed(4));
            let lip = smooth(-ring, -ring + 7.0 * k, d) * smooth(0.5 * k, 3.5 * k, joint);
            let roll = 0.5 + 0.6 * smooth(0.0, 1.0, ((d + ring) / ring * PI * 1.5).sin() * 0.5 + 0.5);
            return Px::new(stone * (tone * roll * mix(0.35, 1.0, lip)), 1.0);
        }
        // Vertical planks, sampled sideways from a horizontal board.
        let plank = (x - cx) / (52.0 * k);
        let id = plank.floor();
        let e = (plank - id).min(1.0 - (plank - id)) * 52.0 * k;
        let c = door.sample((y + id * 131.0 * k).rem_euclid(w), (x + id * 71.0 * k).rem_euclid(h)).rgb() * (0.8 + 0.35 * hash(id as i32, 2, 8));
        let mut c = c * mix(0.2, 1.0, smooth(0.5 * k, 3.0 * k, e));
        // Iron straps with studs.
        let sy = (y - (spring + 20.0 * k)).rem_euclid(120.0 * k) - 16.0 * k;
        let strap = smooth(17.0 * k, 15.5 * k, sy.abs());
        let stud = ((x - cx).rem_euclid(52.0 * k) - 26.0 * k).hypot(sy);
        let dome = smooth(8.0 * k, 6.5 * k, stud);
        let iron = hex(0x34312f) * (0.8 + 0.5 * smooth(-14.0 * k, 12.0 * k, -sy) + 0.25 * fbm(x / (9.0 * k), y / (9.0 * k), 3, 5));
        c = c.lerp(iron, strap);
        c = c.lerp(hex(0x57524e) * (1.0 + 0.9 * smooth(5.0 * k, -5.0 * k, sy + (x - cx).rem_euclid(52.0 * k) - 26.0 * k)), dome);
        // The door stands deep in the wall.
        let shade = smooth(0.0, 70.0 * k, d) * mix(0.45, 1.0, smooth(-0.1, 0.55, (y - spring + half) / (half * 1.6)));
        Px::new(c * (0.10 + 0.62 * shade), 1.0)
    });
}

pub fn desk_flag(s: &Stage) -> Image {
    let (w, k) = (s.w as f32, s.k);
    let table = 800.0 * k;
    let mut b = room(s, table);
    let flag = s.s.flag(s.o.color.map(|_| s.color(V3::default())));
    let o = WaveOptions { wind: 0.62, amplitude: 0.62, aspect: flag.aspect, ..Default::default() };
    let height = (330.0 * k).min(560.0 * k / o.aspect);
    let (px, py) = (w * 0.5 - height * o.aspect * 0.40, 130.0 * k);
    let art = flag.art.resized((height * o.aspect * 1.4) as usize, (height * 1.4) as usize);
    let t = (0.42 + 0.17 * s.o.seed as f32).fract();
    let r = 5.0 * k;
    let pole = px - r * 0.8;
    let base = table + 70.0 * k;
    const FOOT: &[(f32, f32)] = &[(5.0, -60.0), (9.0, -58.0), (10.0, -52.0), (7.0, -47.0), (9.0, -38.0), (17.0, -31.0), (30.0, -28.0), (34.0, -25.0), (34.0, -22.0), (34.0, -22.0)];
    const PLINTH: &[(f32, f32)] = &[(0.0, -23.0), (72.0, -23.0), (78.0, -21.0), (80.0, -17.0), (80.0, -5.0), (84.0, -2.0), (84.0, 0.0)];
    let sheets = [
        Grid::new(130, 80, |u, v| cloth(u, v, t, &o) * height).project(|p| view(p) + V3(px, py, 0.0)),
        cylinder(pole, py - 16.0 * k, base - 50.0 * k, r),
        turned(pole, base, 0.30, 60, polyline(FOOT, k)),
        turned(pole, base, 0.30, 40, polyline(PLINTH, k)),
        turned(pole, py - 40.0 * k, 0.0, 40, |v| {
            // Spear finial.
            let y = -34.0 + 60.0 * v;
            let blade = if v < 0.72 { 10.5 * (v / 0.72 * PI).sin().powf(0.85) } else { 4.0 + 3.5 * ((v - 0.72) / 0.28 * PI).sin() };
            (blade * k, y * k)
        }),
    ];
    let satin = |f: &Frag| {
        let p = FlagSheet { art: &art, hemmed: flag.rectangular }.shade(f, height);
        let gloss = studio(crate::gfx::light::reflect(f.n), 0.7).luma();
        p + Px([1.0, 0.98, 0.94, 0.0]) * (0.05 * gloss * p.a())
    };
    let metal = s.metal(Metal::Gold);
    let front = mesh::draw(s.w, s.h, &sheets, |id, f| match id {
        0 => satin(f),
        3 => {
            // Polished mahogany plinth.
            let g = fbm(f.pos.0 / (70.0 * k), f.pos.1 / (5.0 * k), 4, 8);
            Px::new(lit(Mat::new(hex(0x5a2a15) * (1.0 + 0.5 * g), 0.25, 0.4), f.n), 1.0)
        }
        _ => Px::new(metal.shade(f.n, 0.14), 1.0),
    });
    // Reflection in the table and the shadow lying on it.
    let mut mirror = Buf::from_fn(s.w, s.h, |x, y| {
        let my = 2.0 * (base + 14.0 * k) - y;
        if y > base { front.sample(x, my) * (0.22 * smooth(base + 130.0 * k, base, y)) } else { Px::default() }
    });
    mirror.blur(3.0 * k);
    b.over(&mirror, 0, 0);
    let shadow = crate::gfx::Field::from_fn(s.w, s.h, |x, y| {
        let d = ((x - pole - 26.0 * k) / (112.0 * k)).hypot((y - base - 6.0 * k) / (34.0 * k));
        smooth(1.25, 0.55, d)
    });
    cast(&mut b, &shadow, &[(0.0, 0.0, 6.0 * k, 0.55)]);
    b.over(&front, 0, 0);
    b.finish(0.28, 0.02)
}

/// Defocused study: window light on the left, shelves on the right, polished table in front.
fn room(s: &Stage, table: f32) -> Buf {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let tint = s.background(hex(0x8a745c));
    let mut b = Buf::paint(s.w / 2, s.h / 2, |x, y| {
        let (x, y) = (x * 2.0, y * 2.0);
        let mut c = tint * (0.55 + 0.30 * smooth(w, 0.0, x));
        let shelf = (y / (150.0 * k)).floor();
        let book = (x / (26.0 * k) + 0.4 * noise(x / (90.0 * k), shelf, 3)).floor();
        if x > 520.0 * k {
            let (r, g) = (hash(book as i32, shelf as i32, s.seed(5)), hash(book as i32, shelf as i32, s.seed(6)));
            let spine = hex([0x6e2a20, 0x27405c, 0x3d5138, 0x8a6a3a, 0x40302a, 0x9b8d74][(r * 6.0) as usize % 6]);
            let top = y - shelf * 150.0 * k;
            if top > (20.0 + 45.0 * g) * k && top < 140.0 * k { c = spine * 0.75 } else { c = c * 0.5 }
        }
        let pane = |x0: f32| smooth(x0 - 2.0, x0 + 2.0, x / k) * smooth(x0 + 122.0, x0 + 118.0, x / k);
        let glass = pane(20.0).max(pane(156.0)) * smooth(60.0, 64.0, y / k) * smooth(610.0, 600.0, y / k);
        let bar = 1.0 - 0.7 * smooth(7.0, 5.0, ((y / k - 60.0).rem_euclid(180.0) - 90.0).abs());
        let garden = hex(0xf6ead2).lerp(hex(0x8fa067), smooth(330.0, 620.0, y / k + 90.0 * fbm(x / (60.0 * k), y / (60.0 * k), 3, 9)));
        c.lerp(garden * 0.95, glass * bar)
    });
    b.blur(15.0 * k);
    let mut b = b.resized(s.w, s.h);
    let mut top = wood(s.w, s.h, 300.0 * k, 0.0, hex(0x8f5a36), s.seed(2));
    top.blur(1.6 * k);
    let back = b.clone();
    let edge = table - 40.0 * k;
    b.each(|x, y, p| {
        let t = smooth(edge - 7.0 * k, edge + 7.0 * k, y);
        if t <= 0.0 { return p; }
        // Squeezed towards the horizon, blurred by the varnish, mirroring the room.
        let depth = (y - edge).max(1.0) / (h - edge);
        let gx = (x - w / 2.0) / (0.45 + 0.55 * depth) + w / 2.0;
        let gy = (depth.powf(0.6) * 330.0 * k).min(h - 1.0);
        let far = back.uv(x / w, ((2.0 * edge - y) / h).clamp(0.0, 1.0)).rgb();
        let c = top.sample(gx.clamp(0.5, w - 0.5), gy).rgb() + far * (0.30 - 0.16 * depth);
        Px::new(p.rgb().lerp(c, t), 1.0)
    });
    b
}
