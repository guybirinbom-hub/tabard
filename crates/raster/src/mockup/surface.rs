//! Walls, tables, sky, leather, cloth: the static scenery.

use crate::gfx::light::{self, diffuse, lit, Mat};
use crate::gfx::noise::{cells, fbm, hash, noise};
use crate::gfx::{hex, mix, smooth, Buf, Field, V3};

/// Lights a height field with a colour per pixel.
pub fn lit_field(height: &Field, k: f32, mut color: impl FnMut(f32, f32, f32) -> V3) -> Buf {
    Buf::paint(height.w, height.h, |x, y| {
        let n = height.normal(x, y, k);
        color(x, y, height.v[y as usize * height.w + x as usize]) * diffuse(n)
    })
}

/// Falling light: brighter towards the upper left, darker in the far corners.
pub fn falloff(b: &mut Buf, strength: f32) {
    let (w, h) = (b.w as f32, b.h as f32);
    b.each(|x, y, p| {
        let d = (x / w - 0.32).hypot(y / h - 0.22);
        let mut o = p * (1.0 + strength * (0.32 - 0.85 * d * d.sqrt()));
        o.0[3] = p.a();
        o
    });
}

/// Dressed stone in courses of about `course` pixels.
pub fn stone_wall(w: usize, h: usize, course: f32, tint: V3, seed: u32) -> Buf {
    let block = |x: f32, y: f32| -> (f32, f32) {
        // Wobbly joints: nothing in an old wall is ruler-straight.
        let (wx, wy) = (x + 0.035 * course * fbm(x / course * 1.7, y / course * 1.7, 2, seed + 3), y + 0.03 * course * fbm(x / course * 1.3, y / course * 1.3, 2, seed + 4));
        let row = (wy / course).floor();
        let r = row as i32;
        let fy = wy - row * course;
        let len = course * (1.55 + 0.7 * hash(r, 1, seed));
        let along = wx / len + hash(r, 2, seed);
        let joint = |c: i32| c as f32 + 0.42 * (hash(c, r, seed + 9) - 0.5);
        let mut c = along.floor() as i32;
        if along < joint(c) { c -= 1; }
        if along >= joint(c + 1) { c += 1; }
        let dx = ((along - joint(c)).min(joint(c + 1) - along)) * len;
        let dy = fy.min(course - fy);
        // Rounded corners.
        let r0 = course * 0.10;
        let d = if dx < r0 && dy < r0 { r0 - (r0 - dx).hypot(r0 - dy) } else { dx.min(dy) };
        (d, hash(c, r, seed + 21))
    };
    let height = Field::from_fn(w, h, |x, y| {
        let (d, id) = block(x, y);
        let chip = 0.05 * fbm(x / course * 7.0, y / course * 7.0, 3, seed + 5);
        let face = smooth(0.02, 0.11, d / course + chip);
        let rough = 0.055 * fbm(x / course * 2.4, y / course * 2.4, 5, seed + 6) + 0.022 * fbm(x / course * 14.0, y / course * 14.0, 3, seed + 7);
        let pits = -0.05 * smooth(0.35, 0.7, fbm(x / course * 6.0, y / course * 6.0, 2, seed + 8));
        course * (0.085 * face + rough * (0.5 + 0.5 * face) + pits * face + 0.03 * id)
    });
    let occlusion = height.clone().blur(course * 0.07);
    lit_field(&height, 1.0, |x, y, z| {
        let (d, id) = block(x, y);
        let stain = fbm(x / course * 0.55, y / course * 0.8, 4, seed + 11);
        let warm = tint.lerp(tint * V3(1.12, 0.98, 0.80), hash((id * 997.0) as i32, 3, seed));
        let c = warm * (0.80 + 0.34 * id + 0.22 * stain + 0.10 * fbm(x / course * 18.0, y / course * 18.0, 2, seed + 12));
        let c = c.lerp(tint * V3(0.93, 0.86, 0.74) * 0.80, smooth(0.045, 0.015, d / course));
        let i = y as usize * w + x as usize;
        c * (1.0 + (0.085 * (z - occlusion.v[i])).clamp(-0.45, 0.16))
    })
}

pub fn plaster(w: usize, h: usize, scale: f32, tint: V3, seed: u32) -> Buf {
    let height = Field::from_fn(w, h, |x, y| {
        let trowel = fbm(x / scale * 1.4 + fbm(x / scale, y / scale, 2, seed) * 0.8, y / scale * 2.2, 4, seed + 1);
        scale * (0.045 * trowel + 0.004 * fbm(x / scale * 30.0, y / scale * 30.0, 2, seed + 2))
    });
    lit_field(&height, 1.0, |x, y, _| tint * (1.0 + 0.09 * fbm(x / scale * 0.5, y / scale * 0.5, 4, seed + 3)))
}

/// Oiled planks running across the picture. `plank` = width of one in pixels, 0 = a single board.
pub fn wood(w: usize, h: usize, scale: f32, plank: f32, tint: V3, seed: u32) -> Buf {
    let info = |y: f32| {
        if plank <= 0.0 { return (0, scale); }
        let r = (y / plank).floor();
        let f = y - r * plank;
        (r as i32, f.min(plank - f))
    };
    let grain = |x: f32, y: f32| {
        let (r, _) = info(y);
        let (sx, sy) = (x / scale + 31.0 * hash(r, 0, seed), y / scale + 17.0 * hash(r, 1, seed));
        let bend = fbm(sx * 0.35, sy * 1.1, 3, seed + 1);
        let rings = ((sy * 5.5 + bend * 3.6 + sx * 0.12) * 1.6).sin() * 0.5 + 0.5;
        let fibre = fbm(sx * 1.6, sy * 70.0, 3, seed + 2);
        let pores = 0.6 * smooth(0.38, 0.75, noise(sx * 3.2, sy * 130.0, seed + 3));
        (rings, fibre, pores)
    };
    let height = Field::from_fn(w, h, |x, y| {
        let (_, fibre, pores) = grain(x, y);
        let (_, d) = info(y);
        scale * (0.0035 * fibre - 0.004 * pores + 0.030 * smooth(0.0, 0.022, d / scale))
    });
    Buf::paint(w, h, |x, y| {
        let (rings, fibre, pores) = grain(x, y);
        let (r, d) = info(y);
        let tone = 0.86 + 0.28 * hash(r, 7, seed);
        let c = (tint * V3(0.62, 0.52, 0.42)).lerp(tint * V3(1.16, 1.10, 1.02), 0.25 + 0.55 * rings + 0.20 * fibre);
        let c = c * (tone * (1.0 - 0.45 * pores)) * mix(0.25, 1.0, smooth(0.004, 0.018, d / scale));
        lit(Mat::new(c, 0.5, 0.35), height.normal(x, y, 1.0))
    })
}

/// Threads crossing over and under; returns height 0..1 and the thread's random number.
pub fn weave(x: f32, y: f32, pitch: f32, seed: u32) -> (f32, f32) {
    let (tx, ty) = (x / pitch, y / pitch);
    let (ix, iy) = (tx.floor() as i32, ty.floor() as i32);
    let over = (ix + iy).rem_euclid(2) == 0;
    let (a, b) = (tx.fract() - 0.5, ty.fract() - 0.5);
    let (across, along, id) = if over { (a, b, hash(ix, 0, seed)) } else { (b, a, hash(0, iy, seed)) };
    ((1.0 - 4.0 * across * across) * (0.55 + 0.45 * (1.0 - 4.0 * along * along)), id)
}

/// Denim or gabardine: diagonal ribs with paler weft in between.
pub fn twill(w: usize, h: usize, pitch: f32, tint: V3, seed: u32) -> Buf {
    let rib = |x: f32, y: f32| {
        let s = (x * 0.80 + y * 0.60) / pitch;
        let along = (x * -0.60 + y * 0.80) / pitch;
        let k = s + 0.10 * noise(x / pitch * 0.4, y / pitch * 0.4, seed);
        let f = k - k.floor() - 0.5;
        let seg = along * 0.55 + hash(k.floor() as i32, 1, seed);
        let part = seg - seg.floor() - 0.5;
        ((1.0 - 4.0 * f * f) * (1.0 - 1.6 * part * part), hash(k.floor() as i32, seg.floor() as i32, seed + 2))
    };
    let height = Field::from_fn(w, h, |x, y| pitch * 0.30 * rib(x, y).0 + pitch * 1.2 * fbm(x / pitch / 40.0, y / pitch / 40.0, 3, seed + 5));
    lit_field(&height, 1.0, |x, y, _| {
        let (z, id) = rib(x, y);
        let worn = 0.5 + 0.5 * fbm(x / pitch / 24.0, y / pitch / 24.0, 4, seed + 4);
        let pale = tint.lerp(V3(0.62, 0.64, 0.66), 0.42);
        pale.lerp(tint, smooth(0.05, 0.6, z)) * (0.70 + 0.35 * id + 0.18 * worn)
    })
}

/// Vegetable-tanned leather height, about 0..1 at the given grain size.
pub fn leather(x: f32, y: f32, grain: f32, seed: u32) -> f32 {
    let (wx, wy) = (x / grain + 0.5 * noise(x / grain / 2.5, y / grain / 2.5, seed + 1), y / grain + 0.5 * noise(x / grain / 2.5, y / grain / 2.5, seed + 2));
    let (a, b, id) = cells(wx, wy, seed);
    let pebble = smooth(0.02, 0.42, b - a) * (0.75 + 0.25 * id);
    0.75 * pebble + 0.25 * (0.5 + 0.5 * fbm(x / grain * 0.13, y / grain * 0.13, 3, seed + 3))
}

/// Laid writing paper with a few fibres.
pub fn paper(x: f32, y: f32, scale: f32, tint: V3, seed: u32) -> V3 {
    let cloud = fbm(x / scale * 1.3, y / scale * 1.3, 4, seed);
    let tooth = noise(x / scale * 130.0, y / scale * 130.0, seed + 1) * 0.5 + noise(x / scale * 60.0, y / scale * 60.0, seed + 2) * 0.5;
    let laid = (y / scale * 95.0).sin() * 0.008;
    tint * (1.0 + 0.035 * cloud + 0.020 * tooth + laid)
}

/// Deep pile that catches light where it is brushed.
pub fn velvet(w: usize, h: usize, scale: f32, tint: V3, seed: u32) -> Buf {
    let height = Field::from_fn(w, h, |x, y| scale * 0.24 * fbm(x / scale * 0.75 + 0.6 * y / scale, y / scale * 0.55, 3, seed));
    Buf::paint(w, h, |x, y| {
        let n = height.normal(x, y, 1.0);
        let rim = (1.0 - n.2).max(0.0).powf(0.55);
        let brushed = 0.5 + 0.5 * fbm(x / scale * 2.4, y / scale * 2.0, 4, seed + 4);
        let pile = 0.86 + 0.28 * hash(x as i32, y as i32, seed);
        let light = n.dot(light::key()).max(0.0);
        tint * ((0.30 + 0.55 * light + 0.35 * brushed) * pile) + (tint * 1.6 + V3(0.02, 0.02, 0.02)) * (rim * (0.5 + 0.6 * light))
    })
}

/// Summer sky with cumulus, a little out of focus.
pub fn sky(w: usize, h: usize, seed: u32) -> Buf {
    let k = 1.0 / h as f32;
    // Clouds are soft: a reduced picture is enough.
    let (sw, sh) = (w / 2, h / 2);
    let k2 = k * 2.0;
    let cover = Field::from_fn(sw, sh, |x, y| {
        let (u, v) = (x * k2 * 1.5, y * k2 * 2.5);
        let warp = (fbm(u * 1.3, v * 1.3, 3, seed + 1), fbm(u * 1.3 + 7.0, v * 1.3, 3, seed + 2));
        let f = fbm(u + 0.22 * warp.0 + 3.0, v + 0.18 * warp.1, 6, seed);
        let billow = 1.0 - noise(u * 5.0 + warp.0, v * 5.0 + warp.1, seed + 5).abs() * 1.4;
        f * 1.35 + 0.17 * billow - 0.13 + 0.20 * smooth(0.35, 1.0, y * k2)
    });
    let density = cover.clone().map(|v| smooth(0.06, 0.46, v));
    let thick = density.clone().blur(h as f32 * 0.012);
    let mut b = Buf::paint(sw, sh, |x, y| {
        let v = y * k2;
        let air = hex(0x2f659f).lerp(hex(0x7fabcf), smooth(0.0, 0.62, v)).lerp(hex(0xc9dbe4), smooth(0.45, 1.05, v));
        let i = y as usize * sw + x as usize;
        let d = density.v[i];
        // Light comes from the upper left: thick cloud on that side means shade here.
        let s = h as f32 * 0.018;
        let shade = (thick.sample(x - s, y - s * 1.4) + thick.sample(x - 2.4 * s, y - 3.0 * s)) * 0.5;
        let cloud = hex(0xfffaf0).lerp(hex(0x9db0c4), smooth(0.25, 1.05, shade) * 0.85);
        air.lerp(cloud, d * 0.96)
    });
    b.blur(h as f32 * 0.0016);
    b.resized(w, h)
}

/// Plain studio backdrop: a seamless sweep with a soft horizon.
pub fn studio_sweep(w: usize, h: usize, tint: V3, horizon: f32) -> Buf {
    let (fw, fh) = (w as f32, h as f32);
    Buf::paint(w, h, |x, y| {
        let (u, v) = (x / fw, y / fh);
        let wall = 0.86 + 0.22 * (1.0 - ((u - 0.35) * 1.3).hypot(v - 0.25).min(1.2));
        let floor = 1.05 - 0.30 * smooth(horizon, 1.15, v) - 0.10 * (u - 0.4).abs();
        tint * mix(wall, floor, smooth(horizon - 0.10, horizon + 0.12, v))
    })
}
