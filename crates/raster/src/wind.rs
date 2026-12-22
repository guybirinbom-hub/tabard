//! Flags and banners in moving air: the pieces for showing them live, and finished films.
//!
//! The scenery stands still, so it is painted once as a [`Stage`]; only the cloth moves. A live
//! view bends [`Cloth::image`] over a mesh with [`ripple`]; a [`Film`] draws the same frames.

use serde::{Deserialize, Serialize};
use crate::animation::{cloth, cloth_light, view, wave, FlagSheet, WaveOptions};
use crate::gfx::noise::{fbm, hash, noise};
use crate::gfx::{hex, mesh, mix, rgb8, smooth, Buf, Grid, Mat, Metal, Px, V3};
use crate::gfx::light::lit;
use crate::mockup::cloth::{banner_art, cylinder, polyline, sphere, turned};
use crate::mockup::{surface, Subject};
use crate::Image;
use std::f32::consts::{PI, TAU};

/// What the cloth hangs from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mount {
    /// Flying from an upright pole.
    #[default]
    Pole,
    /// Hanging from a crossbar.
    Crossbar,
}

impl Mount {
    pub const ALL: [(Mount, &'static str); 2] = [(Mount::Pole, "Flying flag"), (Mount::Crossbar, "Hanging banner")];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sky {
    #[default]
    Day,
    Sunset,
    Night,
    Storm,
    /// One colour, or transparent.
    Plain,
}

impl Sky {
    pub const ALL: [(Sky, &'static str); 5] =
        [(Sky::Day, "Day"), (Sky::Sunset, "Sunset"), (Sky::Night, "Night"), (Sky::Storm, "Storm"), (Sky::Plain, "Plain")];

    /// Colour of the light, linear; multiplies the cloth's own colours.
    pub fn light(self) -> [f32; 3] {
        match self {
            Sky::Day | Sky::Plain => [1.0; 3],
            Sky::Sunset => [1.02, 0.78, 0.58],
            Sky::Night => [0.30, 0.36, 0.52],
            Sky::Storm => [0.56, 0.61, 0.66],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub mount: Mount,
    pub sky: Sky,
    /// Wind, depth of the waves and, for [`Sky::Plain`], background colour or transparency.
    pub wave: WaveOptions,
}

/// Cloth lying flat, with hem and weave, ready to be bent.
#[derive(Clone, Debug)]
pub struct Cloth {
    pub image: Image,
    /// Width / height.
    pub aspect: f32,
}

/// The cloth itself, without light. Designs that are not flags are sewn onto one.
struct Bolt {
    art: Buf,
    aspect: f32,
    hemmed: bool,
}

fn bolt(design: &Image, mount: Mount) -> Result<Bolt, String> {
    let s = Subject::new(design)?;
    if mount == Mount::Pole {
        let f = s.flag(None);
        return Ok(Bolt { art: f.art, aspect: f.aspect, hemmed: f.rectangular });
    }
    if s.hangs && (0.3..=1.6).contains(&s.aspect()) {
        return Ok(Bolt { aspect: s.aspect(), art: s.art, hemmed: false });
    }
    // A wide design makes a squarer banner.
    let aspect = if s.aspect() > 1.3 { 0.95 } else { 0.72 };
    let color = s.livery();
    Ok(Bolt { art: banner_art(&s, 1100.0 * aspect, 1100.0, 0.76, color), aspect, hemmed: false })
}

pub fn cloth_picture(design: &Image, mount: Mount, height: u32) -> Result<Cloth, String> {
    let b = bolt(design, mount)?;
    let image = FlagSheet { art: &b.art, hemmed: b.hemmed }.flat(height as usize).to_image();
    Ok(Cloth { image, aspect: b.aspect })
}

/// A banner pinned along its upper edge: position in banner heights.
fn hanging(u: f32, v: f32, t: f32, o: &WaveOptions) -> V3 {
    let s = (u - 0.5) * o.aspect;
    let fall = v.max(0.0);
    let (a, w) = (o.amplitude, o.wind);
    // The whole banner swings out and back; the hem follows a moment later.
    let lift = 0.10 + 0.34 * w;
    let swing = a * lift * fall.powf(1.4) * (0.45 + 0.55 * (TAU * (t - 0.22 * v) + 0.4).sin());
    let folds: f32 = [(1.5, 0.28, 1.0, 1.0, 0.0), (2.7, -0.35, 2.0, 0.42, 1.1), (4.4, 0.55, 3.0, 0.20, 2.0)]
        .iter()
        .map(|&(kx, ky, n, h, p): &(f32, f32, f32, f32, f32)| h * (TAU * (kx * s + ky * v - n * t) + p).sin())
        .sum();
    let z = swing + folds * a * (0.018 + 0.030 * w) * (0.25 + fall.powf(0.8));
    let sway = 0.05 * a * w * fall.powf(1.5) * (TAU * t + 1.2).sin();
    V3(s + sway + o.aspect / 2.0, v - 0.42 * swing * swing - 0.03 * fall * w, z)
}

fn hanging_view(p: V3) -> V3 { V3(p.0 + 0.10 * p.2, p.1 - 0.20 * p.2, p.2) }

/// Motion of the cloth for a textured mesh; see [`wave`], which this is for [`Mount::Pole`].
pub fn ripple(mount: Mount, u: f32, v: f32, t: f32, o: &WaveOptions) -> (f32, f32, f32) {
    if mount == Mount::Pole {
        return wave(u, v, t, o);
    }
    let o = o.clean();
    let c = |x: f32| if x.is_nan() { 0.0 } else { x.clamp(-1.0, 2.0) };
    let (u, v, t) = (c(u), c(v), if t.is_finite() { t.fract() } else { 0.0 });
    const E: f32 = 0.004;
    let n = (hanging(u + E, v, t, &o) - hanging(u - E, v, t, &o)).cross(hanging(u, v + E, t, &o) - hanging(u, v - E, t, &o)).norm();
    let q = hanging_view(hanging(u, v, t, &o));
    (q.0 - u * o.aspect, q.1 - v, cloth_light(if n.2 < 0.0 { -n } else { n }))
}

/// The scenery for a picture of a given size.
#[derive(Clone, Debug)]
pub struct Stage {
    /// Sky, land and whatever is behind the cloth.
    pub back: Image,
    /// Hardware in front of the cloth.
    pub front: Option<Image>,
    /// Upper left corner of the cloth at rest, in pixels.
    pub origin: (f32, f32),
    /// Height of the cloth in pixels.
    pub height: f32,
}

/// Where the cloth goes: its corner and height in pixels. Does not depend on the wind, so that the
/// scenery can stay while the wind changes; there is room below for a flag that droops.
fn place(mount: Mount, aspect: f32, w: f32, h: f32) -> ((f32, f32), f32) {
    match mount {
        Mount::Pole => {
            let k = (h * 0.92 / (1.0 + 0.42 * aspect)).min(w * 0.76 / aspect);
            (((w - k * aspect) / 2.0 + 0.02 * w, (h * 0.42 - k * 0.5).max(h * 0.11)), k)
        }
        Mount::Crossbar => {
            let k = (h * 0.70).min(w * 0.62 / aspect);
            (((w - k * aspect) / 2.0, h * 0.17), k)
        }
    }
}

/// Paints the scenery. `aspect` is that of the cloth.
pub fn stage(scene: &Scene, aspect: f32, w: u32, h: u32) -> Stage {
    let scene = Scene { wave: scene.wave.clean(), ..scene.clone() };
    let (w, h) = (w.clamp(16, 4096), h.clamp(16, 4096));
    let (origin, height) = place(scene.mount, aspect.clamp(0.1, 10.0), w as f32, h as f32);
    let mut back = sky(&scene, w as usize, h as usize);
    let light = scene.sky.light();
    let light = V3(light[0], light[1], light[2]);
    let k = h as f32 / 1000.0;
    let mut front = None;
    match scene.mount {
        Mount::Pole => back.over(&pole(w as usize, h as usize, origin.0, origin.1 - 22.0 * k, 7.5 * k, light), 0, 0),
        Mount::Crossbar => {
            back.over(&pole(w as usize, h as usize, w as f32 / 2.0 + 6.5 * k, origin.1 - 62.0 * k, 7.5 * k, light), 0, 0);
            front = Some(crossbar(w as usize, h as usize, origin, height * aspect, k, light).to_image());
        }
    }
    let clear = scene.sky == Sky::Plain && scene.wave.transparent;
    let back = if clear { back.to_image() } else { back.finish(if scene.sky == Sky::Plain { 0.0 } else { 0.18 }, 0.012) };
    Stage { back, front, origin, height }
}

const KNOB: &[(f32, f32)] = &[(0.0, -5.0), (6.0, -5.0), (9.5, -2.0), (9.5, 2.0), (6.0, 5.0), (0.0, 5.0)];

/// Painted pole with a gilt ball, its right edge at `x`.
fn pole(w: usize, h: usize, x: f32, top: f32, r: f32, light: V3) -> Buf {
    let (cx, s) = (x - r * 0.9, r / 7.5);
    let sheets = [
        cylinder(cx, top, h as f32 + 10.0, r),
        turned(cx, top - 3.0 * s, 0.0, 12, polyline(KNOB, s)),
        sphere(cx, top - 20.0 * s, 13.5 * s, 1.0),
    ];
    mesh::draw(w, h, &sheets, |id, f| {
        let c = if id == 0 { lit(Mat::new(hex(0xd8d9d8), 0.30, 0.8), f.n) } else { Metal::Gold.shade(f.n, 0.16) };
        Px::new(c * light, 1.0)
    })
}

/// Wooden bar with gilt ends, cords and the loops that hold the banner.
fn crossbar(w: usize, h: usize, (x, y): (f32, f32), width: f32, k: f32, light: V3) -> Buf {
    let r = 8.0 * k;
    let (x0, x1) = (x - 26.0 * k, x + width + 26.0 * k);
    let bar = Grid::new(1, 24, move |u, v| {
        let a = PI * (1.0 + v);
        V3(mix(x0, x1, u), y + r * a.cos(), -r * a.sin())
    });
    let middle = w as f32 / 2.0;
    let cord = |from: f32| {
        Grid::new(2, 160, move |u, v| {
            let a = PI * (1.0 + u);
            V3(mix(from, middle, v) + 2.4 * k * a.cos(), mix(y - r * 0.5, y - 66.0 * k, v) + 7.0 * k * (PI * v).sin(), -2.4 * k * a.sin())
        })
    };
    let mut sheets = vec![bar, sphere(x0, y, 13.0 * k, 1.0), sphere(x1, y, 13.0 * k, 1.0), cord(x0 + 12.0 * k), cord(x1 - 12.0 * k)];
    let rings = 9;
    sheets.extend((0..rings).map(|i| {
        let c = x + width * (0.03 + 0.94 * i as f32 / (rings - 1) as f32);
        Grid::new(16, 6, move |u, v| {
            let a = PI * (1.0 + 1.25 * u);
            V3(c + 5.0 * k * (v - 0.5), y + (r + 2.5 * k) * a.cos(), 3.0 * k - (r + 2.5 * k) * a.sin())
        })
    }));
    mesh::draw(w, h, &sheets, |id, f| {
        let c = match id {
            0 => lit(Mat::new(hex(0x5b3a20) * (0.8 + 0.3 * fbm(f.pos.0 / (60.0 * k), f.pos.1 / (4.0 * k), 3, 4)), 0.3, 0.7), f.n),
            3 | 4 => hex(0xb08d48) * ((0.65 + 0.5 * ((f.pos.1 / k + f.u * 3.0).sin() * 0.5 + 0.5)) * cloth_light(f.n)),
            _ => Metal::Gold.shade(f.n, 0.2),
        };
        Px::new(c * light, 1.0)
    })
}

// ---- Skies ----

fn sky(scene: &Scene, w: usize, h: usize) -> Buf {
    let (mut b, ground) = match scene.sky {
        Sky::Plain if scene.wave.transparent => return Buf::new(w, h),
        Sky::Plain => return surface::studio_sweep(w, h, rgb8(scene.wave.background), 1.5),
        Sky::Day => (surface::sky(w, h, 3), Land { near: hex(0x47602f), far: hex(0x8fa9b0), window: None }),
        Sky::Sunset => (painted(w, h, sunset), Land { near: hex(0x1d1a22), far: hex(0x8a5a5c), window: Some(hex(0xffc977)) }),
        Sky::Night => {
            let mut b = painted(w, h, night);
            stars(&mut b);
            (b, Land { near: hex(0x05070d), far: hex(0x18233a), window: Some(hex(0xffbe62)) })
        }
        Sky::Storm => (painted(w, h, storm), Land { near: hex(0x171c1d), far: hex(0x57636a), window: None }),
    };
    land(&mut b, &ground);
    b
}

/// Clouds are soft: half the size is enough.
fn painted(w: usize, h: usize, air: fn(f32, f32) -> V3) -> Buf {
    let s = h as f32;
    Buf::paint(w.div_ceil(2), h.div_ceil(2), |x, y| air((x * 2.0 - w as f32 / 2.0) / s, y * 2.0 / s)).resized(w, h)
}

/// Cloud cover 0..1 with stretched, wind-drawn shapes.
fn cover(x: f32, y: f32, seed: u32, stretch: f32) -> f32 {
    let warp = fbm(x * 1.4, y * 2.0, 3, seed + 1);
    0.5 + 0.9 * fbm(x * 1.3 + 0.35 * warp, y * stretch + 0.3 * warp, 6, seed)
}

/// `x` counts picture heights from the middle, `y` from the top.
fn sunset(x: f32, y: f32) -> V3 {
    let air = hex(0x2b3a63).lerp(hex(0x8b5a7a), smooth(0.05, 0.45, y)).lerp(hex(0xe88a52), smooth(0.35, 0.72, y)).lerp(hex(0xffd08a), smooth(0.62, 0.86, y));
    let sun = (x + 0.52).hypot((y - 0.80) * 1.15);
    let glow = hex(0xffe3a8) * (0.9 * (-sun * sun * 60.0).exp() + 0.35 * (-sun * 3.2).exp());
    let c = smooth(0.50, 0.85, cover(x, y, 21, 5.0));
    // Lit from below: the upper side of each band is dark.
    let under = smooth(-0.05, 0.12, cover(x, y, 21, 5.0) - cover(x, y + 0.025, 21, 5.0));
    let cloud = hex(0x4c3a5a).lerp(hex(0xffa566), 0.25 + 0.75 * under * smooth(0.1, 0.7, y));
    (air + glow).lerp(cloud, c * 0.8)
}

/// Position in picture heights from the middle and the top, and radius.
const MOON: (f32, f32, f32) = (0.50, 0.20, 0.05);

fn night(x: f32, y: f32) -> V3 {
    let air = hex(0x060b1c).lerp(hex(0x13244a), smooth(0.1, 0.8, y)).lerp(hex(0x2c426a), smooth(0.6, 1.0, y));
    let d = (x - MOON.0).hypot(y - MOON.1);
    let halo = hex(0xaec4e6) * (0.16 * (-d * 6.0).exp() + 0.25 * (-d * d * 160.0).exp());
    let c = smooth(0.55, 0.95, cover(x, y, 33, 4.0));
    let lit = hex(0x32456c) * (0.5 + 2.6 * (-d * 3.6).exp());
    (air + halo).lerp(lit, c * 0.75)
}

fn storm(x: f32, y: f32) -> V3 {
    let c = cover(x, y, 47, 3.2);
    let deep = hex(0x20272d).lerp(hex(0x6c777c), smooth(0.15, 0.95, c));
    let swirl = 0.85 + 0.35 * noise(x * 4.0 + c * 3.0, y * 9.0, 8);
    let gap = hex(0xb9b9a2) * smooth(0.55, 0.84, y);
    (deep * swirl).lerp(gap, 0.55 * smooth(0.60, 0.86, y) * smooth(0.25, 0.75, c))
}

/// Stars and the moon, which need every pixel.
fn stars(b: &mut Buf) {
    let cell = b.h as f32 / 30.0;
    let (w, h) = (b.w as f32, b.h as f32);
    b.each(|x, y, p| {
        let (mx, my) = ((x - w / 2.0) / h - MOON.0, y / h - MOON.1);
        let moon = mx.hypot(my);
        if moon < MOON.2 + 2.0 / h {
            let seas = 0.95 + 0.30 * fbm(mx * 24.0, my * 24.0, 4, 5);
            return Px::new(p.rgb().lerp(hex(0xf6efd8) * seas, smooth(1.0 / h, -1.0 / h, moon - MOON.2) * 0.95), 1.0);
        }
        let (cx, cy) = ((x / cell).floor(), (y / cell).floor());
        let r = |n| hash(cx as i32, cy as i32, n);
        if r(5) > 0.42 {
            return p;
        }
        let (sx, sy) = ((cx + 0.15 + 0.7 * r(1)) * cell, (cy + 0.15 + 0.7 * r(2)) * cell);
        let bright = r(4).powi(4);
        let size = ((0.0005 + 0.0012 * bright) * h).max(0.6);
        let d = (x - sx).hypot(y - sy) / size;
        // Fading towards the horizon, the moon and clouds.
        let k = (-d * d).exp() * (0.12 + bright) * smooth(0.80, 0.25, y / h) * smooth(0.06, 0.16, moon) * smooth(0.10, 0.03, p.rgb().luma());
        p + Px([k * 0.95, k * 0.97, k, 0.0])
    });
}

struct Land {
    near: V3,
    far: V3,
    /// Lit windows.
    window: Option<V3>,
}

/// Two ranges of hills, with a castle on the nearer one, a little out of focus.
fn land(b: &mut Buf, l: &Land) {
    let (w, h) = (b.w as f32, b.h as f32);
    let ridge = |x: f32, base: f32, amp: f32, seed: u32| base + amp * fbm(x * 1.7, seed as f32, 4, seed);
    let far = move |x: f32| ridge(x, 0.885, 0.05, 71);
    let near = move |x: f32| ridge(x, 0.945, 0.055, 83);
    let edge = 1.4 / h;
    let castle_x = 0.36 * w / h;
    let foot = near(castle_x) + 0.012;
    b.each(|px, py, p| {
        let (x, y) = ((px - w / 2.0) / h, py / h);
        if y < 0.6 {
            return p;
        }
        let mut c = p.rgb();
        let haze = 0.35 * smooth(0.02, 0.12, y - far(x));
        c = c.lerp(l.far.lerp(l.near, haze), smooth(-edge, edge, y - far(x)));
        let (stone, window) = castle((x - castle_x) / 0.085, (foot - y) / 0.085);
        c = c.lerp(l.near.lerp(l.far, 0.22), stone);
        if let Some(glow) = l.window {
            c = c.lerp(glow, window);
        }
        let tone = 1.0 + 0.25 * fbm(x * 22.0, y * 60.0, 3, 9) - 0.5 * smooth(0.0, 0.10, y - near(x));
        c = c.lerp(l.near * tone, smooth(-edge, edge, y - near(x)));
        Px::new(c, 1.0)
    });
}

/// Silhouette in units of about a tower's height, y upwards: (wall, window) coverage.
fn castle(x: f32, y: f32) -> (f32, f32) {
    // Centre, half width, height, roof height (0 = battlements).
    const TOWERS: [(f32, f32, f32, f32); 5] =
        [(-0.95, 0.15, 0.62, 0.0), (-0.42, 0.13, 0.78, 0.34), (0.02, 0.24, 1.00, 0.0), (0.50, 0.12, 0.74, 0.30), (0.98, 0.17, 0.56, 0.0)];
    const SOFT: f32 = 0.018;
    let inside = |d: f32| smooth(-SOFT, SOFT, d);
    let merlons = |x: f32, top: f32| top + if (x * 9.0).rem_euclid(1.0) < 0.55 { 0.055 } else { 0.0 };
    let mut wall = inside(1.0 - x.abs()) * inside(merlons(x, 0.36) - y);
    let mut window = 0.0f32;
    for (cx, half, top, roof) in TOWERS {
        let dx = (x - cx).abs();
        // Battlements stand out a little.
        let width = half + if roof == 0.0 && y > top - 0.09 { 0.025 } else { 0.0 };
        wall = wall.max(inside(width - dx) * inside(if roof == 0.0 { merlons(x - cx, top) } else { top } - y));
        if roof > 0.0 && y >= top {
            wall = wall.max(inside((half + 0.03) * (1.0 - (y - top) / roof) - dx) * inside(top + roof - y));
        }
        let pane = |at: f32| inside(0.022 - dx) * inside(0.05 - (y - at).abs());
        window = window.max(pane(top - 0.20)).max(pane(top - 0.44) * 0.8);
    }
    (wall, window)
}

// ---- Rain ----

/// Falling drops at time `t` of the loop as lines (x0, y0, x1, y1, strength) in picture heights,
/// for a picture `aspect` times as wide as high.
pub fn rain(t: f32, aspect: f32, wind: f32) -> impl Iterator<Item = (f32, f32, f32, f32, f32)> {
    let wind = if wind.is_nan() { 0.5 } else { wind.clamp(0.0, 1.0) };
    let aspect = if aspect.is_nan() { 1.5 } else { aspect.clamp(0.1, 10.0) };
    let count = (190.0 * aspect) as i32;
    (0..count).map(move |i| {
        let r = |n| hash(i, n, 61);
        let near = r(3);
        // Whole falls per loop, so that the loop closes.
        let falls = 2.0 + (near * 2.99).floor();
        let y = (r(2) + falls * t).fract() * 1.2 - 0.1;
        let slant = 0.10 + 0.45 * wind;
        let x = r(1) * (aspect + slant) - slant + slant * y;
        let len = 0.020 + 0.045 * near;
        (x, y, x + slant * len, y + len, 0.10 + 0.22 * near)
    })
}

fn draw_rain(b: &mut Buf, t: f32, wind: f32) {
    let h = b.h as f32;
    for (x0, y0, x1, y1, a) in rain(t, b.w as f32 / h, wind) {
        let steps = ((y1 - y0) * h).ceil().max(1.0) as i64;
        for i in 0..steps {
            let k = (i as f32 + 0.5) / steps as f32;
            let (x, y) = (mix(x0, x1, k) * h, (mix(y0, y1, k) * h) as i64);
            // Spread over the two pixels it touches.
            let (left, part) = ((x - 0.5).floor(), (x - 0.5).rem_euclid(1.0));
            for (dx, share) in [(0, 1.0 - part), (1, part)] {
                let px = left as i64 + dx;
                if px >= 0 && y >= 0 && px < b.w as i64 && y < b.h as i64 {
                    let p = &mut b.px[y as usize * b.w + px as usize];
                    *p = Px::new(hex(0xcfd8dc), a * share).over(*p);
                }
            }
        }
    }
}

/// Frames of a seamless loop.
pub struct Film {
    scene: Scene,
    bolt: Bolt,
    back: Buf,
    front: Option<Buf>,
    origin: V3,
    height: f32,
}

impl Film {
    pub fn new(design: &Image, scene: &Scene, w: u32, h: u32) -> Result<Film, String> {
        let mut bolt = bolt(design, scene.mount)?;
        let mut scene = scene.clone();
        scene.wave.aspect = bolt.aspect;
        scene.wave = scene.wave.clean();
        let s = stage(&scene, bolt.aspect, w, h);
        bolt.art = bolt.art.resized((s.height * bolt.aspect * 1.2) as usize, (s.height * 1.2) as usize);
        Ok(Film {
            back: Buf::from_image(&s.back),
            front: s.front.map(|f| Buf::from_image(&f)),
            origin: V3(s.origin.0, s.origin.1, 0.0),
            height: s.height,
            scene,
            bolt,
        })
    }

    /// The picture at `t`, 0..1 for one loop.
    pub fn frame(&self, t: f32) -> Image {
        let (o, k) = (&self.scene.wave, self.height);
        let t = if t.is_finite() { t.rem_euclid(1.0) } else { 0.0 };
        let sheet = match self.scene.mount {
            Mount::Pole => Grid::new(90, 48, |u, v| cloth(u, v, t, o) * k).project(|p| view(p) + self.origin),
            Mount::Crossbar => Grid::new(64, 64, |u, v| hanging(u, v, t, o) * k).project(|p| hanging_view(p) + self.origin),
        };
        let flag = FlagSheet { art: &self.bolt.art, hemmed: self.bolt.hemmed };
        let light = self.scene.sky.light();
        let front = mesh::draw(self.back.w, self.back.h, &[sheet], |_, f| {
            let Px([r, g, b, a]) = flag.shade(f, k);
            Px([r * light[0], g * light[1], b * light[2], a])
        });
        let mut out = self.back.clone();
        out.over(&front, 0, 0);
        if let Some(f) = &self.front {
            out.over(f, 0, 0);
        }
        if self.scene.sky == Sky::Storm {
            draw_rain(&mut out, t, o.wind);
        }
        out.to_image()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banners_hang_from_the_bar_and_loop() {
        let o = WaveOptions { aspect: 0.7, ..Default::default() };
        for i in 0..=10 {
            let u = i as f32 / 10.0;
            let (x, y, _) = ripple(Mount::Crossbar, u, 0.0, 0.37, &o);
            assert!(x.abs() < 0.01 && y.abs() < 0.01, "{u}: {x} {y}");
            let (a, b) = (ripple(Mount::Crossbar, u, 0.8, 0.0, &o), ripple(Mount::Crossbar, u, 0.8, 0.99999, &o));
            assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3 && (a.2 - b.2).abs() < 1e-2);
        }
    }

    #[test]
    fn films_accept_anything() {
        let d = Image::new(30, 20, [160, 20, 30, 255]);
        for mount in Mount::ALL.map(|m| m.0) {
            for sky in Sky::ALL.map(|s| s.0) {
                for (wind, amplitude) in [(0.0, 2.0), (1.0, 0.0), (f32::NAN, f32::INFINITY)] {
                    let wave = WaveOptions { wind, amplitude, transparent: false, ..Default::default() };
                    let f = Film::new(&d, &Scene { mount, sky, wave }, 64, 48).unwrap().frame(0.4);
                    assert_eq!((f.width, f.height), (64, 48));
                    assert!(f.is_opaque());
                }
            }
        }
        let clear = Scene { sky: Sky::Plain, ..Default::default() };
        assert!(!Film::new(&d, &clear, 64, 48).unwrap().frame(f32::NAN).is_opaque());
        assert!(Film::new(&Image::new(9, 9, [0; 4]), &clear, 64, 48).is_err());
    }

    #[test]
    fn rain_loops() {
        let (a, b): (Vec<_>, Vec<_>) = (rain(0.0, 1.5, 0.5).collect(), rain(1.0, 1.5, 0.5).collect());
        assert_eq!(a.len(), b.len());
        assert!(a.iter().zip(&b).all(|(p, q)| (p.1 - q.1).abs() < 1e-4));
    }
}
