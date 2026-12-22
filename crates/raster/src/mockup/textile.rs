//! Embroidery and clothing.

use super::subject::Areas;
use super::surface::{falloff, twill, weave};
use super::{cast, stencil, Stage};
use crate::gfx::light::diffuse;
use crate::gfx::noise::{fbm, hash, noise};
use crate::gfx::{hex, mix, smooth, Buf, Contour, Field, Px, V3};
use crate::Image;

/// Rayon thread: height profile across, light along. Returns (height 0..1, brightness).
fn thread(across: f32, along: f32, id: f32) -> (f32, f32) {
    let round = (1.0 - 4.0 * across * across).max(0.0).sqrt();
    // Each stitch dives into the cloth at its ends.
    let dive = smooth(0.0, 0.16, along.min(1.0 - along));
    (round * (0.45 + 0.55 * dive), (0.90 + 0.20 * id) * (0.72 + 0.28 * dive))
}

/// Fill stitches at an angle; coordinates in stitch widths.
fn fill_stitch(x: f32, y: f32, angle: f32, len: f32, seed: u32) -> (f32, f32) {
    let (s, c) = angle.sin_cos();
    let (l, a) = ((x * c + y * s) / len, y * c - x * s);
    let row = a.floor();
    let l = l + 0.38 * row + 0.12 * hash(row as i32, 1, seed);
    let n = l.floor();
    thread(a - row - 0.5, l - n, hash(row as i32, n as i32, seed + 2))
}

/// Nobody can overlock the edge of every leaf: designs with a busy outline are sewn onto a piece of
/// cloth that follows them loosely.
fn backed(art: Buf, cloth: V3, room: f32) -> Buf {
    let m = room.ceil() as i64 * 2;
    let (w, h) = (art.w + 2 * m as usize, art.h + 2 * m as usize);
    let d = art.alpha().placed(w, h, m, m, 0.0).distance();
    let busy = Contour::longest(&d, 0.0, 2.0).is_some_and(|c| c.points.len() as f32 * 2.0 > 1.5 * 2.0 * (art.w + art.h) as f32);
    if !busy {
        return art;
    }
    let line = crate::sheet::bridge(&d, room, art.w.max(art.h) as f32 * 0.2);
    let inside = crate::sheet::filled(&line, w, h);
    let mask = Field { w, h, v: inside.iter().map(|i| *i as u8 as f32).collect() }.blur(room * 0.45);
    let mut out = Buf::from_fn(w, h, |x, y| Px::new(cloth, smooth(0.35, 0.65, mask.v[y as usize * w + x as usize])));
    out.over(&art, m, m);
    out
}

pub fn patch(s: &Stage) -> Image {
    let k = s.k;
    let mut b = twill(s.w, s.h, 9.0 * k, s.background(hex(0x4b4a3a)), s.seed(1));
    falloff(&mut b, 0.45);
    let art = backed(s.s.fit(700.0 * k, 700.0 * k), hex(0x1b1c22), 14.0 * k);
    let (x0, y0) = ((s.w - art.w) as i64 / 2, (s.h - art.h) as i64 / 2);
    let areas = Areas::new(&art, 8, 2.6 * k);
    let mask = art.alpha().placed(s.w, s.h, x0, y0, 0.0);
    let d = mask.distance().blur(3.0 * k);
    let border = 15.0 * k;
    let rim = s.color(hex(0x9c7228));
    let step = 5.6 * k;
    let outline = Contour::longest(&d, -border * 0.35, step);
    let along = outline.map(|c| c.along(s.w, s.h, border * 1.6)).unwrap_or_else(|| Field::from_fn(s.w, s.h, |_, _| 0.0));
    let pitch = 4.6 * k;
    let cell = |x: f32, y: f32| ((x as i64 - x0).clamp(0, art.w as i64 - 1) as usize, (y as i64 - y0).clamp(0, art.h as i64 - 1) as usize);
    let in_border = |v: f32| v < border * 0.55;
    // Height and colour of the thread at a point.
    let stitch = |x: f32, y: f32| -> (f32, f32, V3) {
        let i = y as usize * s.w + x as usize;
        let v = d.v[i];
        if in_border(v) {
            // Overlocked edge: threads wrap around a cord, slightly slanted.
            let t = (v + border * 0.35) / (border * 0.95);
            let a = along.v[i] + 0.9 * t;
            let (z, l) = thread(a - a.floor() - 0.5, 0.5, hash(a.floor() as i32, 0, 5));
            let cord = (1.0 - t * t).max(0.0).sqrt();
            return (cord * 9.0 + z * 1.6, l * (0.75 + 0.25 * cord), rim);
        }
        let (cx, cy) = cell(x, y);
        let label = areas.label[cy * areas.w + cx] as f32;
        let angle = [0.35, -0.50, 1.15, -1.05, 0.05, 1.45, -0.20][label as usize % 7];
        let (z, l) = fill_stitch(x / pitch, y / pitch, angle, 5.5, label as u32);
        let m = areas.margin.v[cy * areas.w + cx];
        // Areas stand up as low cushions, with a crease between them. The ground colour lies lowest.
        let raise = if label == 0.0 { 0.0 } else { 3.2 };
        (z * 1.7 + raise * smooth(0.15, 0.95, m) - 1.4 * smooth(0.5, 0.05, m), l * mix(0.72, 1.0, smooth(0.05, 0.6, m)), areas.colors[label as usize])
    };
    let z = Field::from_fn(s.w, s.h, |x, y| if d.v[y as usize * s.w + x as usize] < -border * 1.4 { 0.0 } else { k * stitch(x, y).0 }).blur(0.55 * k);
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let v = d.v[y as usize * s.w + x as usize];
        // Threads give the edge its small bumps.
        let bumps = 0.8 * k * (along.v[y as usize * s.w + x as usize] * std::f32::consts::TAU).cos();
        let a = smooth(-0.8, 0.8, v + border * 1.28 + bumps);
        if a <= 0.0 { return Px::default(); }
        let (_, l, c) = stitch(x, y);
        let n = z.normal(x, y, 1.0);
        let sheen = n.dot(V3(-0.32, -0.40, 0.86)).max(0.0).powi(14);
        let light = diffuse(n) * l;
        Px::new(c.saturate(1.12) * light + (c * 0.5 + V3(0.10, 0.10, 0.09)) * (0.34 * sheen * l), a)
    });
    cast(&mut b, &front.alpha(), &[(10.0 * k, 15.0 * k, 11.0 * k, 0.55), (4.0 * k, 6.0 * k, 4.0 * k, 0.55)]);
    b.over(&front, 0, 0);
    b.finish(0.26, 0.02)
}

/// A crease in cloth along a curve: three control points, width and height in scene units.
struct Fold([(f32, f32); 3], f32, f32);

impl Fold {
    fn mirrored(&self, axis: f32) -> Fold { Fold(self.0.map(|(x, y)| (2.0 * axis - x, y)), self.1, self.2) }

    /// Height at a point in scene units: a rounded ridge with a soft trough on one side.
    fn height(&self, x: f32, y: f32) -> f32 {
        const N: usize = 18;
        let [a, b, c] = self.0;
        let at = |t: f32| {
            let q = 1.0 - t;
            (q * q * a.0 + 2.0 * q * t * b.0 + t * t * c.0, q * q * a.1 + 2.0 * q * t * b.1 + t * t * c.1)
        };
        let (mut best, mut t0, mut side) = (f32::MAX, 0.0, 0.0);
        let mut p = at(0.0);
        for i in 1..=N {
            let q = at(i as f32 / N as f32);
            let (vx, vy) = (q.0 - p.0, q.1 - p.1);
            let f = (((x - p.0) * vx + (y - p.1) * vy) / (vx * vx + vy * vy).max(1e-6)).clamp(0.0, 1.0);
            let (dx, dy) = (x - p.0 - vx * f, y - p.1 - vy * f);
            let d = dx * dx + dy * dy;
            if d < best {
                (best, t0, side) = (d, (i as f32 - 1.0 + f) / N as f32, (dx * vy - dy * vx).signum());
            }
            p = q;
        }
        let taper = smooth(0.0, 0.25, t0) * smooth(1.0, 0.55, t0);
        let w = self.1 * (0.6 + 0.6 * t0);
        let r = side * best.sqrt() / w;
        self.2 * taper * ((-r * r).exp() - 0.55 * (-(r - 1.35) * (r - 1.35) * 1.4).exp())
    }
}

/// Folds are smooth, so a quarter-size field is enough.
fn fold_field(s: &Stage, folds: &[Fold], drift: f32, seed: u32) -> Field {
    let q = 4;
    let small = Field::from_fn(s.w / q + 1, s.h / q + 1, |x, y| {
        let (u, v) = (x * q as f32 / s.k, y * q as f32 / s.k);
        // Bending the coordinates keeps folds from looking ruled.
        let (bu, bv) = (u + 14.0 * noise(u / 120.0, v / 120.0, seed), v + 14.0 * noise(u / 120.0 + 9.0, v / 120.0, seed));
        folds.iter().map(|f| f.height(bu, bv)).sum::<f32>() + drift * fbm(u / 260.0 + 0.4 * v / 260.0, v / 340.0, 3, seed + 1)
    });
    Field::from_fn(s.w, s.h, |x, y| small.sample(x / q as f32, y / q as f32) * s.k).blur(2.5 * s.k)
}

/// Jersey knit: fine columns of little v's.
fn jersey(x: f32, y: f32, pitch: f32) -> f32 {
    let u = x / pitch;
    let f = u - u.floor() - 0.5;
    let v = (y / pitch * 0.9 + f.abs() * 1.3).fract() - 0.5;
    (1.0 - 2.0 * f.abs()) * 0.5 + (1.0 - 4.0 * v * v) * 0.5
}

const SHIRT: &str = "M392 86C326 104 254 122 210 146C160 176 122 244 42 384C82 414 130 438 180 456C204 424 220 398 238 368C247 480 240 700 230 928C318 948 396 954 480 954C564 954 642 948 730 928C720 700 713 480 722 368C740 398 756 424 780 456C830 438 878 414 918 384C838 244 800 176 750 146C706 122 634 104 568 86C552 142 520 168 480 168C440 168 408 142 392 86Z";
const NECK_BACK: &str = "M392 86C420 74 450 70 480 70C510 70 540 74 568 86C552 142 520 168 480 168C440 168 408 142 392 86Z";

/// Smooth sheet with a few long, shallow ripples.
fn linen(s: &Stage, tint: V3) -> Buf {
    let k = s.k;
    let ripple = |x: f32, y: f32| 26.0 * k * fbm((x + 0.6 * y) / (520.0 * k), (y - 0.3 * x) / (900.0 * k), 2, s.seed(1));
    Buf::paint(s.w, s.h, |x, y| {
        let slope = ripple(x + 3.0 * k, y + 3.0 * k) - ripple(x - 3.0 * k, y - 3.0 * k);
        let (z, id) = weave(x, y, 2.6 * k, 7);
        tint * ((1.0 + 0.55 * (slope / k).clamp(-0.4, 0.4)) * (0.93 + 0.07 * z + 0.05 * id))
    })
}

pub fn tshirt(s: &Stage) -> Image {
    let (w, k) = (s.w as f32, s.k);
    let mut b = linen(s, s.background(hex(0xc4bcab)));
    let place = |d: &str| stencil(s, &format!("<path d=\"{d}\"/>"));
    let (shirt, neck) = (place(SHIRT), place(NECK_BACK));
    let d = shirt.distance().blur(3.0 * k);
    let cloth = s.s.livery();
    // Ivory suits banners; shirts come in white.
    let color = s.color(if cloth.luma() > 0.5 { hex(0xeeece6) } else { cloth });
    // Pull lines from the armpits, drape along the sides, bunching at the waist.
    let half = [
        Fold([(268.0, 352.0), (330.0, 420.0), (345.0, 560.0)], 15.0, 11.0),
        Fold([(262.0, 372.0), (296.0, 500.0), (285.0, 660.0)], 13.0, 9.0),
        Fold([(250.0, 340.0), (300.0, 300.0), (365.0, 270.0)], 14.0, 7.0),
        Fold([(240.0, 330.0), (225.0, 250.0), (250.0, 175.0)], 15.0, 10.0),
        Fold([(205.0, 400.0), (170.0, 330.0), (190.0, 230.0)], 13.0, 9.0),
        Fold([(140.0, 410.0), (140.0, 340.0), (185.0, 260.0)], 12.0, 7.0),
        Fold([(262.0, 700.0), (330.0, 745.0), (440.0, 730.0)], 16.0, 9.0),
        Fold([(258.0, 780.0), (320.0, 835.0), (400.0, 900.0)], 17.0, 10.0),
        Fold([(256.0, 610.0), (310.0, 640.0), (370.0, 700.0)], 13.0, 6.0),
    ];
    let mut folds: Vec<Fold> = half.iter().map(|f| f.mirrored(480.0)).collect();
    // The two sides are not twins.
    folds.iter_mut().enumerate().for_each(|(i, f)| {
        f.2 *= 0.65 + 0.7 * hash(i as i32, 1, s.seed(3));
        f.0.iter_mut().for_each(|p| p.1 += 40.0 * (hash(i as i32, 2, s.seed(3)) - 0.5));
    });
    folds.extend(half);
    folds.push(Fold([(420.0, 800.0), (450.0, 870.0), (430.0, 950.0)], 18.0, 8.0));
    folds.push(Fold([(560.0, 770.0), (540.0, 850.0), (560.0, 950.0)], 18.0, 8.0));
    let drape = fold_field(s, &folds, 26.0, s.seed(4));
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        let t = (d.v[i] / (26.0 * k)).clamp(0.0, 1.0);
        drape.v[i] + 13.0 * k * (1.0 - (1.0 - t) * (1.0 - t)).sqrt()
    });
    let hollow = z.clone().blur(16.0 * k);
    let art = s.s.fit(270.0 * k * 1.2, 330.0 * k * 1.2);
    let collar = neck.distance().blur(1.2 * k);
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        let a = shirt.v[i];
        if a <= 0.0 { return Px::default(); }
        let (u, v) = (x / k, y / k);
        let n = z.normal(x, y, 1.0);
        let knit = jersey(x, y, 2.6 * k);
        let mut c = color * (0.93 + 0.12 * knit);
        // The print follows the folds.
        let (ax, ay) = ((x - w / 2.0 - z.v[i] * 0.35) * 1.2 + art.w as f32 / 2.0, (y - 395.0 * k - z.v[i] * 0.35) * 1.2 + art.h as f32 / 2.0);
        let p = art.sample(ax, ay);
        c = (p * 0.985).over(Px::new(c, 1.0)).rgb() * (1.0 - 0.05 * (1.0 - knit) * p.a());
        // Ribbed collar and stitched hems.
        let from_neck = -collar.v[i] / k;
        if from_neck < 21.0 && v < 200.0 {
            let rib = ((v - 60.0).atan2(u - 480.0) * 95.0).sin();
            c = c * (0.93 + 0.08 * rib) * (1.0 - 0.35 * smooth(2.0, 0.0, (from_neck - 20.0).abs()));
        }
        let hem = |e: f32| 1.0 - 0.22 * smooth(1.5, 0.3, (e - 24.0).abs()) - 0.10 * smooth(1.2, 0.2, (e - 19.0).abs());
        let bottom = 954.0 - 0.00046 * (u - 480.0) * (u - 480.0) - v;
        c = c * if v > 850.0 { hem(bottom) } else { 1.0 };
        let sleeve = |x: f32| ((x - 42.0) * 0.46 - (v - 384.0) * 0.888).abs();
        let mirrored = if u < 480.0 { u } else { 960.0 - u };
        if mirrored < 196.0 && v > 250.0 { c = c * hem(sleeve(mirrored)); }
        // Shoulder seam into the sleeve.
        let seam = (mirrored - (238.0 - 26.0 * smooth(368.0, 146.0, v))).abs();
        if v < 368.0 && v > 134.0 { c = c * (1.0 - 0.28 * smooth(2.0, 0.4, seam)); }
        let pit = ((hollow.v[i] - z.v[i]) / (15.0 * k)).clamp(-0.4, 1.0);
        let light = diffuse(n).powf(1.25) * (1.0 - 0.42 * pit.max(0.0)) * (1.0 + 0.12 * (-pit).max(0.0));
        Px::new(c * light, a)
    });
    // Inside of the back with its neck tape.
    let inside = Buf::from_fn(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        let v = y / k;
        let tape = smooth(15.0, 14.0, collar.v[i] / k) * smooth(110.0, 90.0, v);
        let c = color * (0.40 + 0.25 * smooth(150.0, 80.0, v)) * (1.0 + 0.35 * tape);
        let label = smooth(26.0, 25.0, (x / k - 480.0).abs()) * smooth(13.0, 12.0, (v - 106.0).abs());
        Px::new(c.lerp(hex(0xe8e4da) * 0.55, label), neck.v[i])
    });
    cast(&mut b, &shirt.clone().zip(&neck, f32::max), &[(16.0 * k, 24.0 * k, 20.0 * k, 0.42), (4.0 * k, 7.0 * k, 5.0 * k, 0.45)]);
    b.over(&inside, 0, 0);
    let edge = shirt.clone().blur(4.0 * k);
    b.shade_by(&edge, 0.0, 5.0 * k, 0.35);
    b.over(&front, 0, 0);
    falloff(&mut b, 0.32);
    b.finish(0.16, 0.018)
}

pub fn football_shirt(s: &Stage) -> Image {
    let k = s.k;
    let main = s.color(s.s.main_color());
    let trim = if main.luma() > 0.35 { hex(0x1c2030) } else { hex(0xefe9da) };
    let folds = [
        Fold([(980.0, 150.0), (760.0, 210.0), (560.0, 420.0)], 40.0, 26.0),
        Fold([(1010.0, 430.0), (800.0, 560.0), (560.0, 860.0)], 46.0, 34.0),
        Fold([(990.0, 640.0), (860.0, 720.0), (780.0, 900.0)], 38.0, 26.0),
        Fold([(20.0, 260.0), (190.0, 380.0), (260.0, 620.0)], 40.0, 26.0),
        Fold([(-10.0, 520.0), (130.0, 620.0), (190.0, 890.0)], 36.0, 26.0),
        Fold([(330.0, 330.0), (400.0, 560.0), (380.0, 860.0)], 44.0, 20.0),
        Fold([(560.0, 90.0), (640.0, 150.0), (820.0, 120.0)], 30.0, 14.0),
    ];
    let drape = fold_field(s, &folds, 34.0, s.seed(2));
    let hollow = drape.clone().blur(30.0 * k);
    // Interlock with tiny eyelets.
    let mesh = |x: f32, y: f32| {
        let p = 6.4 * k;
        let row = (y / (p * 0.86)).floor();
        let fx = (x / p + if row as i32 % 2 == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0) - 0.5;
        let fy = y / (p * 0.86) - row - 0.5;
        1.0 - smooth(0.34, 0.16, fx.hypot(fy))
    };
    // V-neck around (270, -40): positive on the shirt.
    let neck = |u: f32, v: f32| {
        let (dx, dy) = ((u - 285.0).abs(), 212.0 - v);
        dx * 0.80 - dy * 0.60
    };
    let art = s.s.fit(300.0 * k * 1.15, 330.0 * k * 1.15);
    let (bx, by) = (640.0 * k, 440.0 * k);
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let i = y as usize * s.w + x as usize;
        // Printed pattern follows the cloth.
        let (sx, sy) = (x - drape.v[i] * 0.22, y - drape.v[i] * 0.22);
        let (u, v) = (sx / k, sy / k);
        let stripe = ((u - 285.0) / 172.0 + 0.5).rem_euclid(2.0);
        let mut c = if stripe < 1.0 { main } else { main * 0.74 };
        c = c * (0.74 + 0.30 * mesh(sx, sy));
        let e = neck(u, v);
        if e < 0.0 {
            // Inside of the back.
            let lit = 0.30 + 0.25 * smooth(-120.0, 0.0, e);
            return main * lit * (0.85 + 0.2 * mesh(sx * 1.3, sy * 1.3));
        }
        if e < 34.0 {
            let rib = 0.92 + 0.10 * ((e / 34.0) * 28.0).sin();
            let t = if (10.0..17.0).contains(&e) { main * 0.7 } else { trim };
            c = t * rib * (0.88 + 0.12 * weave(sx, sy, 3.0 * k, 4).0);
        }
        c = c * (1.0 - 0.35 * smooth(3.0, 0.5, (e - 35.5).abs())) * (1.0 - 0.16 * smooth(16.0, 0.0, e - 36.0) * (e > 36.0) as i32 as f32);
        // Raglan seam with twin stitching.
        let seam = u - 905.0 - (v - 300.0) * -0.32 + 40.0 * (v / 420.0).sin();
        c = c * (1.0 - 0.30 * smooth(2.6, 0.6, seam.abs()));
        let dash = smooth(0.15, 0.25, (v / 9.0).fract()) * smooth(0.95, 0.85, (v / 9.0).fract());
        c = c.lerp(main * 1.5 + V3(0.03, 0.03, 0.03), 0.35 * dash * smooth(1.6, 0.6, (seam.abs() - 9.0).abs()));
        if seam > 0.0 { c = c.lerp(trim * (0.72 + 0.30 * mesh(sx, sy)), smooth(1.0, 2.0, seam)); }
        c
    });
    // Badge: a woven crest with a raised edge, bonded onto the shirt.
    let place = |x: f32, y: f32| {
        let i = y as usize * s.w + x as usize;
        let t = drape.v[i] * 0.22;
        ((x - bx - t) * 1.15 + art.w as f32 / 2.0, (y - by - t) * 1.15 + art.h as f32 / 2.0)
    };
    let mask = Field::from_fn(s.w, s.h, |x, y| { let p = place(x, y); art.sample(p.0, p.1).a() });
    let rim = mask.distance().blur(1.5 * k);
    // A stitched border, so that the badge stands out from a shirt of its own colour.
    let border = 7.0 * k;
    let mask = rim.clone().map(|d| smooth(-border - 0.6, -border + 0.6, d));
    let lip = Field::from_fn(s.w, s.h, |x, y| k * 5.0 * smooth(-border - 1.0 * k, -border + 7.0 * k, rim.sample(x, y)) + 0.5 * k * weave(x + 0.4 * y, y - 0.4 * x, 3.4 * k, 6).0 * smooth(-2.0 * k, 2.0 * k, rim.sample(x, y)));
    cast(&mut b, &mask, &[(5.0 * k, 8.0 * k, 6.0 * k, 0.45), (2.0 * k, 3.0 * k, 2.0 * k, 0.35)]);
    let badge = Buf::from_fn(s.w, s.h, |x, y| {
        let edge = mask.sample(x, y);
        if edge <= 0.0 { return Px::default(); }
        let q = place(x, y);
        let thread = Px::new(trim * 0.92, 1.0);
        let p = art.sample(q.0, q.1).over(thread);
        Px::new(p.rgb() * diffuse(lip.normal(x, y, 1.0)), edge)
    });
    b.over(&badge, 0, 0);
    b.each(|x, y, p| {
        let i = y as usize * s.w + x as usize;
        let n = drape.normal(x, y, 1.15);
        let pit = ((hollow.v[i] - drape.v[i]) / (26.0 * k)).clamp(-0.5, 1.0);
        let light = diffuse(n).powf(1.35) * (1.0 - 0.45 * pit.max(0.0)) * (1.0 + 0.15 * (-pit).max(0.0));
        let gleam = smooth(0.90, 1.0, n.dot(V3(-0.42, -0.50, 0.76).norm())) * 0.012;
        Px::new(p.rgb() * light + V3(1.0, 1.0, 1.0) * gleam, 1.0)
    });
    falloff(&mut b, 0.35);
    b.finish(0.22, 0.018)
}
