//! Coins, rings, pins and badges.

use super::subject::{relief, Areas};
use super::surface::{falloff, twill, velvet};
use super::{cast, ring_text, stencil, Stage};
use crate::gfx::light::{lit, seen_from, studio};
use crate::gfx::noise::{fbm, hash, noise};
use crate::gfx::{hex, mesh, mix, smooth, Buf, Field, Grid, Mat, Metal, Px, V3};
use crate::Image;
use std::f32::consts::{PI, TAU};

/// Half a circle's profile: 0 at both ends of a..b, 1 in the middle.
fn bump(x: f32, a: f32, b: f32) -> f32 {
    let t = (2.0 * x - a - b) / (b - a);
    (1.0 - t * t).max(0.0).sqrt()
}

/// Metal surface with dirt in the hollows. `z` in pixels.
fn struck(metal: Metal, z: &Field, around: &Field, x: f32, y: f32, depth: f32, rough: f32) -> V3 {
    let i = (y as usize).min(z.h - 1) * z.w + (x as usize).min(z.w - 1);
    let hollow = ((around.v[i] - z.v[i]) / depth).clamp(-0.6, 1.0);
    let c = metal.shade(seen_from(z.normal(x, y, 1.0), x / z.w as f32, y / z.h as f32), rough);
    c.lerp(metal.patina(), (hollow * 1.1).clamp(0.0, 0.72)) * (1.0 + 0.35 * (-hollow).max(0.0))
}

pub fn coin(s: &Stage) -> Image {
    let (k, metal) = (s.k, s.metal(Metal::Gold));
    let mut b = velvet(s.w, s.h, 420.0 * k, s.background(hex(0x3c1220)), s.seed(1));
    let (cx, cy, r) = (s.w as f32 / 2.0, s.h as f32 * 0.485, 400.0 * k);
    let legend = s.text("");
    let has_text = !legend.is_empty();
    let inner = if has_text { 0.70 } else { 0.865 } * r;
    let art = s.s.fit_circle(inner * 0.94);
    let (x0, y0) = ((cx - art.w as f32 / 2.0) as i64, (cy - art.h as f32 / 2.0) as i64);
    let shape = relief(&art, 3.6 * k);
    let edge = art.alpha().placed(s.w, s.h, x0, y0, 0.0).distance().blur(1.6 * k);
    let letters = if has_text {
        let size = 62.0;
        let ring = ring_text(legend, "roman", size, 6.0, (cx / k, cy / k), 0.755 * r / k, false);
        stencil(s, &ring).blur(1.1 * k)
    } else {
        Field::from_fn(1, 1, |_, _| 0.0)
    };
    let beads = 120.0;
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let q = dx.hypot(dy) / r;
        if q > 1.02 { return 0.0; }
        let rim = 13.0 * smooth(1.0, 0.985, q) * smooth(0.930, 0.950, q);
        let a = dy.atan2(dx) / TAU * beads;
        let bead = (q - 0.905).hypot((a - a.round()) / beads * TAU * 0.905);
        let bead = 7.5 * (1.0 - (bead / 0.0205).powi(2)).max(0.0).sqrt();
        let ring = if has_text { 5.0 * bump(q, inner / r + 0.012, inner / r + 0.028) } else { 0.0 };
        let v = edge.sample(x, y) / k;
        let plate = 4.0 * smooth(0.0, 4.0, v) + 3.5 * bump(v, 0.0, 7.0);
        let figure = 12.0 * shape.sample(x - x0 as f32, y - y0 as f32) * smooth(4.0, 8.0, v);
        let text = if has_text { 6.0 * letters.sample(x, y) } else { 0.0 };
        // The die sinks gently towards the middle; tiny flow lines run outwards.
        let flow = 0.10 * noise(dy.atan2(dx) * 130.0, q * 3.0, s.seed(2)) * smooth(0.2, 0.9, q);
        let nicks = -0.35 * smooth(0.72, 0.86, noise(x / (9.0 * k), y / (4.0 * k), s.seed(3)));
        k * (rim + bead + ring + plate + figure + text + flow + nicks + 7.0 * q * q)
    })
    .blur(0.7 * k);
    let around = z.clone().blur(6.0 * k);
    let thick = 17.0 * k;
    let face = Buf::from_fn(s.w, s.h, |x, y| {
        let q = (x - cx).hypot(y - cy);
        let a = smooth(r + 0.7, r - 0.7, q);
        // Milled edge below the coin.
        let e = smooth(r + 0.7, r - 0.7, (x - cx).hypot(((y - cy) - thick).max(0.0).max(y - cy - thick)));
        let side = if y > cy && e > 0.0 {
            let t = ((x - cx) / r).clamp(-1.0, 1.0);
            let mill = (t.asin() * 95.0).sin();
            let n = V3(t * 0.8 + 0.35 * mill, 0.75, 0.35).norm();
            Px::new(metal.shade(n, 0.35) * (0.55 + 0.25 * mill), e)
        } else {
            Px::default()
        };
        if a <= 0.0 { return side; }
        let tone = 1.0 + 0.10 * fbm(x / (120.0 * k), y / (120.0 * k), 4, s.seed(4));
        Px::new(struck(metal, &z, &around, x, y, 7.0 * k, 0.26) * tone, a).over(side)
    });
    let mask = face.alpha();
    cast(&mut b, &mask, &[(26.0 * k, 34.0 * k, 24.0 * k, 0.65), (8.0 * k, 12.0 * k, 8.0 * k, 0.6)]);
    b.over(&face, 0, 0);
    falloff(&mut b, 0.35);
    b.finish(0.35, 0.02)
}

/// Rotates around x (positive = seen from above) after y.
fn turn(p: V3, yaw: f32, pitch: f32) -> V3 {
    let (s, c) = yaw.sin_cos();
    let q = V3(p.0 * c + p.2 * s, p.1, p.2 * c - p.0 * s);
    let (s, c) = pitch.sin_cos();
    V3(q.0, q.1 * c + q.2 * s, q.2 * c - q.1 * s)
}

pub fn signet_ring(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let r = 232.0 * k;
    let (cx, cy) = (w * 0.47, h * 0.45);
    let (yaw, pitch) = (0.34, 0.52);
    let cam = move |p: V3| turn(p, yaw, pitch) + V3(cx, cy, 0.0);
    let (a, bz) = (0.70 * r, 0.80 * r);
    let front = r * 1.40;
    // The finger's axis is y; angle 0 carries the bezel towards the viewer.
    let band = move |u: f32, v: f32| {
        let t = (u - 0.5) * TAU;
        let near = smooth(1.75, 0.35, t.abs());
        let half = r * mix(0.21, 0.66, near * near);
        let thick = r * mix(0.10, 0.26, near);
        let (sp, cp) = (v * TAU).sin_cos();
        let sq = |x: f32| x.signum() * x.abs().powf(0.82);
        let rr = r + thick * (0.5 + 0.5 * sq(sp));
        V3(rr * t.sin(), half * sq(cp), rr * t.cos())
    };
    let oval = |scale: f32, z: f32| move |u: f32| {
        let (sa, ca) = (u * TAU).sin_cos();
        V3(a * scale * ca, bz * scale * sa, z)
    };
    let side = move |u: f32, v: f32| {
        // Flared walls with a rounded shoulder under the face.
        let flare = 0.72 + 0.28 * smooth(0.0, 0.85, v) - 0.055 * smooth(0.88, 1.0, v);
        oval(flare, mix(r * 0.86, front, v))(u)
    };
    let face = move |u: f32, v: f32| {
        let (x, y) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        V3(a * x, bz * y, front - 0.045 * r * (x * x + y * y - 1.0).clamp(-1.0, 0.0) * 0.6)
    };
    // Engraved field of the face.
    let px = 900usize;
    let art = s.s.fit_circle(px as f32 * 0.40);
    let (ax, ay) = ((px as f32 / 2.0 * a / bz - art.w as f32 / 2.0) as i64, ((px - art.h) / 2) as i64);
    let fw = (px as f32 * a / bz) as usize;
    let shape = relief(&art, 5.0).placed(fw, px, ax, ay, 0.0);
    let edge = art.alpha().placed(fw, px, ax, ay, 0.0).distance().blur(1.6 * k);
    let cut = Field::from_fn(fw, px, |x, y| {
        let v = edge.sample(x, y);
        let (qx, qy) = (x / fw as f32 * 2.0 - 1.0, y / px as f32 * 2.0 - 1.0);
        let q = qx.hypot(qy);
        let rope = 5.0 * bump(q, 0.875, 0.93) * (0.75 + 0.25 * (qy.atan2(qx) * 48.0 + (q - 0.9) * 60.0).sin());
        12.0 * shape.sample(x, y) * smooth(5.0, 12.0, v) + 7.0 * bump(v, 0.0, 9.0) + rope - 5.0 * smooth(0.95, 0.87, q)
    })
    .blur(1.0);
    let cut_around = cut.clone().blur(9.0);

    let build = |cam: &dyn Fn(V3) -> V3| {
        [Grid::new(260, 40, |u, v| cam(band(u, v))), Grid::new(180, 24, |u, v| cam(side(u, v))), Grid::new(60, 60, |u, v| cam(face(u, v)))]
    };
    let sheets = build(&cam);
    let metal = s.metal(Metal::Gold);
    let (tx, ty) = (turn(V3(1.0, 0.0, 0.0), yaw, pitch), turn(V3(0.0, 1.0, 0.0), yaw, pitch));
    let ring = mesh::draw(s.w, s.h, &sheets, |id, f| {
        if id < 2 {
            let brushed = 1.0 + 0.03 * noise(f.v * 90.0, f.u * 6.0, 3);
            // Darker inside the band and where the shoulders meet the bezel.
            let inner = if id == 0 && (f.v > 0.5 && f.v < 1.0) { 0.55 } else { 1.0 };
            let seam = if id == 1 { mix(0.45, 1.0, smooth(0.1, 0.6, f.v)) } else { 1.0 };
            return Px::new(metal.shade(f.n, 0.10) * (brushed * inner * seam), 1.0);
        }
        let q = (f.u * 2.0 - 1.0).hypot(f.v * 2.0 - 1.0);
        if q > 1.0 { return Px::default(); }
        let (x, y) = (f.u * fw as f32, f.v * px as f32);
        let g = cut.normal(x, y, 1.0);
        let n = (f.n + tx * (g.0 / g.2) + ty * (g.1 / g.2)).norm();
        let hollow = ((cut_around.sample(x, y) - cut.sample(x, y)) / 6.0).clamp(-0.5, 1.0);
        let c = metal.shade(seen_from(n, f.pos.0 / w * 1.6 - 0.35, f.pos.1 / h * 1.6 - 0.45), 0.24).lerp(metal.patina(), (hollow * 1.2).clamp(0.0, 0.75));
        Px::new(c * (1.0 + 0.3 * (-hollow).max(0.0)), 1.0)
    });

    let tint = s.background(hex(0x2b3138));
    // Slate table lit from the upper left.
    let table = Field::from_fn(s.w, s.h, |x, y| {
        let (u, v) = (x / k, y / k);
        2.4 * k * fbm(u / 210.0, v / 90.0, 5, s.seed(1)) + 0.5 * k * fbm(u / 9.0, v / 5.0, 3, s.seed(2)) + 2.2 * k * smooth(0.0, 0.05, fbm(u / 260.0, v / 100.0, 4, s.seed(3)))
    });
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let n = table.normal(x, y, 1.6);
        let lamp = (1.15 - ((x / w - 0.30).hypot((y / h - 0.42) * 1.2)) * 1.15).max(0.12);
        let c = tint * (1.0 + 0.22 * fbm(x / (200.0 * k), y / (90.0 * k), 5, s.seed(4)));
        lit(Mat::new(c, 0.55, 0.5), n) * lamp + studio(V3(0.0, -0.4, 0.9), 0.9) * (0.05 * lamp)
    });
    // True shadow: the ring flattened onto the table along the light.
    let floor = bz * 0.995;
    let ground = move |p: V3| {
        let drop = floor - p.1;
        cam(V3(p.0 + drop * 0.62, floor, p.2 - drop * 0.42))
    };
    let shadow = mesh::draw(s.w, s.h, &build(&ground), |_, _| Px([1.0; 4])).alpha();
    cast(&mut b, &shadow, &[(0.0, 0.0, 22.0 * k, 0.55), (0.0, 0.0, 6.0 * k, 0.45)]);
    // Dim reflection in the polished surface.
    let base = cam(V3(0.0, floor, front)).1;
    let mut mirror = Buf::from_fn(s.w, s.h, |x, y| ring.sample(x, 2.0 * base - y - 6.0 * k) * (0.20 * smooth(base + 150.0 * k, base - 30.0 * k, y)));
    mirror.blur(5.0 * k);
    b.over(&mirror, 0, 0);
    b.over(&ring, 0, 0);
    b.finish(0.35, 0.02)
}

pub fn enamel_pin(s: &Stage) -> Image {
    let (k, gilt) = (s.k, s.metal(Metal::Gold));
    let mut b = twill(s.w, s.h, 7.5 * k, s.background(hex(0x2a3b58)), s.seed(1));
    falloff(&mut b, 0.45);
    let art = s.s.fit(690.0 * k, 690.0 * k);
    let pad = (16.0 * k) as i64;
    let (x0, y0) = ((s.w - art.w) as i64 / 2, (s.h - art.h) as i64 / 2);
    let areas = Areas::new(&art, 6, 3.2 * k);
    let mask = art.alpha().placed(s.w, s.h, x0, y0, 0.0);
    // The metal base extends a little beyond the design.
    let d = mask.distance().blur(1.6 * k).map(|v| v + pad as f32 * 0.7);
    let inside = |x: f32, y: f32| {
        let (ax, ay) = (x as i64 - x0, y as i64 - y0);
        (ax >= 0 && ay >= 0 && ax < art.w as i64 && ay < art.h as i64).then_some((ax as usize, ay as usize))
    };
    // 1 = metal, 0 = enamel.
    let wire = Field::from_fn(s.w, s.h, |x, y| {
        let rim = smooth(pad as f32 * 1.25, pad as f32 * 1.10, d.sample(x, y));
        let line = inside(x, y).map_or(1.0, |(ax, ay)| {
            if areas.is_golden(ax, ay) { 1.0 } else { smooth(0.66, 0.48, areas.margin.v[ay * areas.w + ax]) }
        });
        rim.max(line)
    });
    let fine = relief(&art, 2.6 * k).placed(s.w, s.h, x0, y0, 0.0);
    let body = wire.clone().map(|v| smooth(0.4, 0.6, v)).distance();
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        let rim = 9.0 * bump(d.v[i], 0.0, pad as f32 * 1.7).powf(0.8);
        let raised = 3.4 * (body.v[i] / (4.0 * k)).clamp(0.0, 1.0).sqrt();
        k * (rim + raised + 2.4 * wire.v[i] * fine.v[i])
    })
    .blur(0.9 * k);
    let pool = wire.clone().blur(4.0 * k);
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        let a = smooth(-0.6, 0.6, d.v[i]);
        if a <= 0.0 { return Px::default(); }
        let m = wire.v[i];
        let metal = gilt.shade(seen_from(z.normal(x, y, 1.0), x / s.w as f32, y / s.h as f32), 0.13);
        if m >= 0.999 { return Px::new(metal, a); }
        // Glass: colour sinks deeper in the middle of a cell, the surface climbs up the wires.
        let (ax, ay) = inside(x, y).unwrap_or((0, 0));
        let color = areas.color(ax, ay).saturate(1.35) * 0.80;
        let wall = pool.v[i];
        let depth = 1.0 - 0.38 * smooth(0.15, 0.75, wall);
        let n = pool.normal(x, y, -5.0 * k);
        let sweep = smooth(0.0, 1.0, 1.0 - ((x * 0.8 + y * 0.6) / s.w as f32 - 0.44).abs() * 5.5);
        let glass = lit(Mat::new(color * depth, 0.06, 1.0), n) + V3(1.0, 0.98, 0.94) * (0.035 * sweep) + color * (0.10 * sweep);
        Px::new(glass.lerp(metal, smooth(0.35, 0.65, m)), a)
    });
    cast(&mut b, &front.alpha(), &[(14.0 * k, 20.0 * k, 14.0 * k, 0.6), (5.0 * k, 7.0 * k, 5.0 * k, 0.6)]);
    b.over(&front, 0, 0);
    b.finish(0.28, 0.018)
}

pub fn car_badge(s: &Stage) -> Image {
    let (w, h, k, metal) = (s.w as f32, s.h as f32, s.k, s.metal(Metal::Silver));
    let paint = s.background(hex(0x4a0f14));
    // Bonnet: a gentle crown with a swage line, clear coat and metal flake.
    let body = Field::from_fn(s.w, s.h, |x, y| {
        let (u, v) = (x / w - 0.5, y / h - 0.5);
        let crease = (v + 0.16 * u * u + 0.36).abs();
        k * (-420.0 * (v + 0.1) * (v + 0.1) - 200.0 * u * u + 8.0 * (1.0 - smooth(0.0, 0.05, crease)))
    })
    .blur(4.0 * k);
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let n = body.normal(x, y, 1.0);
        let flake = hash((x / (1.6 * k)) as i32, (y / (1.6 * k)) as i32, s.seed(1));
        let sparkle = smooth(0.965, 1.0, flake) * 0.35 * smooth(0.6, 0.0, (x / w - 0.35).hypot(y / h - 0.3));
        // Garage lights and a soft horizon in the lacquer.
        let r = V3(2.0 * n.0, 2.0 * n.1, 1.0).norm();
        let up = r.1 + 0.10 * r.0;
        let band = smooth(-0.34, -0.37, up) * smooth(-0.66, -0.36, up) * 0.75;
        let base = paint * (0.62 + 0.95 * n.dot(V3(-0.4, -0.55, 0.73)).max(0.0) + sparkle * 2.0 + 0.10 * flake);
        base + V3(0.90, 0.95, 1.0) * (0.16 * band)
    });
    let (cx, cy, r) = (w * 0.5, h * 0.50, 318.0 * k);
    let text = s.text("");
    let inner = if text.is_empty() { 0.865 } else { 0.68 } * r;
    let art = s.s.fit_circle(inner * 0.92);
    let (x0, y0) = ((cx - art.w as f32 / 2.0) as i64, (cy - art.h as f32 / 2.0) as i64);
    let ground = s.color(s.s.livery());
    let letters = if text.is_empty() { Field::from_fn(1, 1, |_, _| 0.0) } else {
        stencil(s, &ring_text(text, "sans", 44.0, 9.0, (cx / k, cy / k), 0.745 * r / k, false))
    };
    let q = |x: f32, y: f32| (x - cx).hypot(y - cy) / r;
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let q = q(x, y);
        let i = inner / r;
        let rim = 26.0 * bump(q, 0.90, 1.0) + 9.0 * bump(q, i, i + 0.035);
        let shape = 2.5 * smooth(-1.0 * k, 3.0 * k, art.at(x as i64 - x0, y as i64 - y0).a());
        k * (rim + shape - 16.0 * q * q)
    })
    .blur(0.9 * k);
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let t = q(x, y);
        let a = smooth(r + 0.7, r - 0.7, t * r);
        if a <= 0.0 { return Px::default(); }
        let i = inner / r;
        let n = z.normal(x, y, 1.0);
        let m = smooth(0.897, 0.902, t).max(smooth(i - 0.002, i + 0.002, t) * smooth(i + 0.037, i + 0.033, t));
        let chrome = metal.shade(n, 0.05);
        let letter = if text.is_empty() { 0.0 } else { letters.sample(x, y) };
        let under = art.at(x as i64 - x0, y as i64 - y0);
        // Engine turning under translucent enamel.
        let ray = ((y - cy).atan2(x - cx) * 72.0 + 1.6 * (t * 58.0).sin()).sin();
        let guilloche = 1.0 + 0.16 * ray * smooth(0.10, 0.45, t);
        let ring = t > i;
        let base = ground * if ring { 1.0 } else { guilloche };
        let c = under.over(Px::new(base, 1.0)).rgb();
        let c = if ring { ground } else { c };
        // Domed glass over everything inside the rim.
        let dome = V3((x - cx) / r * 0.55, (y - cy) / r * 0.55, 1.0).norm();
        let glass = studio(crate::gfx::light::reflect(dome), 0.05);
        let edge = 1.0 - 0.35 * smooth(0.90, 0.84, t).mul_add(-1.0, 1.0);
        let c = c * edge + glass * 0.055;
        Px::new(c.lerp(chrome, m.max(letter)), a)
    });
    cast(&mut b, &front.alpha(), &[(16.0 * k, 24.0 * k, 16.0 * k, 0.55), (5.0 * k, 8.0 * k, 6.0 * k, 0.5)]);
    b.over(&front, 0, 0);
    let _ = PI;
    b.finish(0.30, 0.015)
}
