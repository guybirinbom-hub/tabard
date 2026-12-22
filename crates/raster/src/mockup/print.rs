//! Letters, stamps, covers and stickers.

use super::subject::{foil, relief};
use super::surface::{falloff, leather, paper, wood};
use super::{cast, ring_text, stencil, straight_text, Stage, ROMAN, SANS};
use crate::gfx::light::{diffuse, lit, seen_from};
use crate::gfx::noise::{fbm, noise};
use crate::gfx::{hex, mix, smooth, Buf, Field, Mat, Metal, Px, V3};
use crate::Image;
use tabard_core::util::Rng;

/// Lines of quick cursive writing as an SVG path, in scene units.
fn handwriting(x: f32, y: f32, width: f32, lines: usize, size: f32, seed: u64) -> String {
    let mut rng = Rng::new(seed);
    let mut d = String::new();
    for line in 0..lines {
        let base = y + line as f32 * size * 2.1;
        let end = if line + 1 == lines { width * 0.45 } else { width * rng.range(0.90, 1.0) as f32 };
        let mut at = 0.0f32;
        while at < end {
            let letters = 2 + rng.below(8);
            let mut p = vec![(at, 0.0f32)];
            for _ in 0..letters {
                let w = size * rng.range(0.36, 0.50) as f32;
                let tilt = |h: f32| h * 0.38;
                let mut stroke = |points: &[(f32, f32)]| p.extend(points.iter().map(|q| (at + q.0 * w + tilt(q.1 * size), q.1 * size)));
                match rng.below(9) {
                    // Tall loop: l, b, h
                    0 | 1 => stroke(&[(0.35, 0.5), (0.75, 1.35), (0.45, 1.55), (0.25, 1.0), (0.3, 0.1), (0.7, 0.0), (1.0, 0.2)]),
                    // Tail: g, y
                    2 => stroke(&[(0.2, 0.5), (0.5, 0.45), (0.5, 0.0), (0.75, 0.5), (0.6, -0.6), (0.3, -0.85), (0.25, -0.5), (1.0, 0.15)]),
                    // e
                    3 | 4 => stroke(&[(0.35, 0.18), (0.75, 0.42), (0.5, 0.58), (0.25, 0.3), (0.45, 0.0), (1.0, 0.18)]),
                    // n, m
                    5 | 6 => stroke(&[(0.15, 0.5), (0.2, 0.05), (0.45, 0.5), (0.65, 0.48), (0.7, 0.05), (1.0, 0.12)]),
                    // u, i
                    _ => stroke(&[(0.15, 0.5), (0.2, 0.08), (0.45, 0.02), (0.7, 0.48), (0.75, 0.05), (1.0, 0.15)]),
                }
                at += w;
            }
            at += size * rng.range(0.45, 0.75) as f32;
            // Catmull-Rom through the points.
            let n = p.len();
            let q = |i: isize| { let (a, b) = p[i.clamp(0, n as isize - 1) as usize]; (x + a, base - b) };
            d.push_str(&format!("M{:.1} {:.1}", q(0).0, q(0).1));
            for i in 0..n as isize - 1 {
                let (a, b, c, e) = (q(i - 1), q(i), q(i + 1), q(i + 2));
                d.push_str(&format!("C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", b.0 + (c.0 - a.0) / 6.0, b.1 + (c.1 - a.1) / 6.0, c.0 - (e.0 - b.0) / 6.0, c.1 - (e.1 - b.1) / 6.0, c.0, c.1));
            }
        }
    }
    format!("<path d=\"{d}\" fill=\"none\" stroke=\"#000\" stroke-width=\"{:.2}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", size * 0.085)
}

/// Iron-gall ink soaked into the paper.
fn ink(b: &mut Buf, mask: &Field, color: V3, seed: u32) {
    let k = b.w as f32 / 1000.0;
    b.each(|x, y, p| {
        let load = 0.62 + 0.38 * noise(x / (30.0 * k), y / (12.0 * k), seed);
        let m = mask.v[y as usize * mask.w + x as usize] * load;
        Px::new(p.rgb().lerp(color, m.clamp(0.0, 1.0)), 1.0)
    });
}

pub fn wax_seal(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let tint = s.background(hex(0xe5d5b2));
    // A folded letter: two creases and the edge of the flap.
    let fold = [h * 0.245, h * 0.965];
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let mut l = 1.0;
        for f in fold {
            let d = (y - f - 3.0 * k * noise(x / (160.0 * k), f, 3)) / k;
            l += 0.10 * smooth(26.0, 0.0, d.abs()) * d.signum() - 0.12 * smooth(2.2, 0.0, d.abs());
        }
        let foxing = smooth(0.45, 0.8, fbm(x / (90.0 * k), y / (90.0 * k), 4, s.seed(5))) * 0.16;
        let worn = tint.lerp(tint * V3(0.80, 0.66, 0.46), foxing);
        let crinkle = fbm(x / (240.0 * k), y / (200.0 * k), 4, s.seed(8)) * 0.05;
        paper(x, y, 500.0 * k, worn, s.seed(1)) * (l + crinkle)
    });
    let words = handwriting(90.0, 62.0, 830.0, 4, 23.0, s.seed(2) as u64) + &handwriting(90.0, 330.0, 830.0, 11, 23.0, s.seed(3) as u64);
    ink(&mut b, &stencil(s, &words).blur(0.45 * k), hex(0x2c1a10), s.seed(4));

    let wax = s.color(hex(0x7d0c12));
    let (cx, cy, r) = (w * 0.5, h * 0.565, 262.0 * k);
    // Ribbon tails under the seal.
    let ribbon = |x: f32, y: f32| {
        [(-0.30f32, 1.0f32), (0.34, 0.86)].iter().fold((0.0f32, 0.0f32), |best, &(slope, len)| {
            let t = (y - cy) / k;
            let sway = 9.0 * (t / 60.0).sin();
            let c = (x - cx) / k - slope * t - sway;
            let end = 372.0 * len - 26.0 * (1.0 - (c.abs() / 33.0)) ;
            let m = smooth(33.5, 32.5, c.abs()) * smooth(end + 1.0, end - 1.0, t) * (t > 0.0) as i32 as f32;
            if m > best.0 { (m, c / 33.0) } else { best }
        })
    };
    let mask = Field::from_fn(s.w, s.h, |x, y| ribbon(x, y).0);
    cast(&mut b, &mask, &[(7.0 * k, 10.0 * k, 7.0 * k, 0.5)]);
    let silk = s.s.deep_livery().lerp(wax, 0.35);
    b.each(|x, y, p| {
        let (m, c) = ribbon(x, y);
        if m <= 0.0 { return p; }
        let wave = 0.80 + 0.30 * ((y - cy) / (60.0 * k)).cos();
        let rib = 1.0 + 0.10 * (y / k * 1.5).sin();
        let selvedge = 1.0 - 0.25 * smooth(0.86, 0.95, c.abs());
        Px::new(silk * (wave * rib * selvedge), 1.0).lerp_over(p, m)
    });

    let art = s.s.fit_circle(r * 0.655);
    let (x0, y0) = ((cx - art.w as f32 / 2.0) as i64, (cy - art.h as f32 / 2.0) as i64);
    let shape = relief(&art, 3.6 * k);
    let edge = art.alpha().placed(s.w, s.h, x0, y0, 0.0).distance().blur(1.8 * k);
    let blob = |x: f32, y: f32| {
        let (dx, dy) = (x - cx, y - cy);
        let (sa, ca) = dy.atan2(dx).sin_cos();
        let wobble = 0.115 * noise(ca * 1.35 + 3.0, sa * 1.35, s.seed(6)) + 0.040 * noise(ca * 4.0, sa * 4.0 + 7.0, s.seed(7));
        r * (1.02 + wobble) - dx.hypot(dy)
    };
    let press = 0.755 * r;
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let d = blob(x, y);
        if d < -3.0 * k { return 0.0; }
        let q = (x - cx).hypot(y - cy);
        let t = (d / (46.0 * k)).clamp(0.0, 1.0);
        let body = 34.0 * (1.0 - (1.0 - t).powi(2)).sqrt();
        // The matrix pushed the middle down and squeezed up a lip.
        let sunk = smooth(press + 7.0 * k, press - 4.0 * k, q);
        let lip = 7.0 * smooth(26.0 * k, 0.0, (q - press - 11.0 * k).abs());
        let v = edge.sample(x, y) / k;
        let rope = 4.0 * smooth(4.0 * k, 0.0, (q - press * 0.935).abs()) * (0.7 + 0.3 * ((y - cy).atan2(x - cx) * 60.0 + q / k * 0.35).sin());
        let figure = 17.0 * shape.sample(x - x0 as f32, y - y0 as f32) * smooth(2.0, 7.0, v) + 5.0 * smooth(6.0, 1.0, (v - 3.0).abs());
        let melt = 3.0 * fbm(x / (70.0 * k), y / (70.0 * k), 3, s.seed(8)) + 0.35 * fbm(x / (7.0 * k), y / (7.0 * k), 2, s.seed(9));
        k * (body + lip * (1.0 - sunk) + melt - sunk * 17.0 + sunk * (figure + rope))
    })
    .blur(1.3 * k);
    let around = z.clone().blur(9.0 * k);
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let a = smooth(-0.7, 0.7, blob(x, y));
        if a <= 0.0 { return Px::default(); }
        let i = y as usize * s.w + x as usize;
        let hollow = ((around.v[i] - z.v[i]) / (9.0 * k)).clamp(-0.5, 1.0);
        let n = seen_from(z.normal(x, y, 1.0), x / w, y / h);
        // Wax glows where it is thin or lit from the side.
        let c = wax * (1.0 - 0.45 * hollow.max(0.0)) + wax * V3(1.0, 0.75, 0.6) * (0.35 * (-hollow).max(0.0));
        let shade = 1.0 - 0.45 * z.shadow(x, y, 26.0 * k);
        Px::new(lit(Mat::new(c, 0.34, 1.0), n) * shade + V3(1.0, 0.92, 0.86) * (0.05 * smooth(0.88, 1.0, n.dot(V3(-0.36, -0.42, 0.83).norm()))), a)
    });
    cast(&mut b, &front.alpha(), &[(13.0 * k, 18.0 * k, 13.0 * k, 0.55), (4.0 * k, 6.0 * k, 4.0 * k, 0.55)]);
    b.over(&front, 0, 0);
    falloff(&mut b, 0.4);
    b.finish(0.26, 0.018)
}

impl Px {
    /// Self at strength `m` over `below`.
    fn lerp_over(self, below: Px, m: f32) -> Px { (self * m).over(below) }
}

pub fn postage_stamp(s: &Stage) -> Image {
    let k = s.k;
    let envelope = s.background(hex(0xe9dcc0));
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        let c = paper(x, y, 420.0 * k, envelope, s.seed(1));
        // Airmail border along the top.
        let stripe = ((x + y * 0.6) / (46.0 * k)).rem_euclid(4.0);
        let band = smooth(30.0 * k, 28.5 * k, y);
        let dye = if stripe < 1.0 { Some(hex(0x9c2b27)) } else if (2.0..3.0).contains(&stripe) { Some(hex(0x27457c)) } else { None };
        dye.map_or(c, |d| c.lerp(d * (0.92 + 0.12 * fbm(x / (9.0 * k), y / (9.0 * k), 3, 3)), 0.86 * band))
    });
    let address = handwriting(70.0, 585.0, 420.0, 4, 30.0, s.seed(2) as u64);
    ink(&mut b, &stencil(s, &address).blur(0.5 * k), hex(0x1d2a4a), s.seed(3));

    // The stamp follows the shape of the design.
    let a = s.s.aspect().clamp(0.66, 1.5);
    let pitch = 24.0;
    let teeth = |v: f32| (v / pitch).round() * pitch;
    let (sw, sh) = if a < 1.0 { (teeth(610.0 * a.max(0.78)), teeth(610.0)) } else { (teeth(580.0), teeth(580.0 / a + 60.0)) };
    let (cx, cy, angle) = (612.0, 400.0, 0.045f32);
    let (sin, cos) = angle.sin_cos();
    // Stamp coordinates in scene units, origin in its middle.
    let local = |x: f32, y: f32| {
        let (dx, dy) = (x / k - cx, y / k - cy);
        (dx * cos + dy * sin, dy * cos - dx * sin)
    };
    let cut = |x: f32, y: f32| {
        let (u, v) = local(x, y);
        let body = (sw / 2.0 - u.abs()).min(sh / 2.0 - v.abs());
        let hole = |along: f32, off: f32| (along - (along / pitch).round() * pitch).hypot(off) - 7.6;
        let phase = |half: f32| if ((half * 2.0 / pitch).round() as i32) % 2 == 0 { 0.0 } else { pitch / 2.0 };
        body.min(hole(u - phase(sw / 2.0), sh / 2.0 - v.abs())).min(hole(v - phase(sh / 2.0), sw / 2.0 - u.abs()))
    };
    let mask = Field::from_fn(s.w, s.h, |x, y| smooth(-0.6, 0.6, cut(x, y) * k));
    cast(&mut b, &mask, &[(5.0 * k, 8.0 * k, 6.0 * k, 0.45), (1.5 * k, 2.5 * k, 1.5 * k, 0.4)]);
    let ground = s.color(hex(0xeadfc2));
    let print = if ground.luma() > 0.35 { s.s.deep_livery().lerp(hex(0x3a2418), 0.35) } else { hex(0xf1e6cc) };
    let (iw, ih) = (sw / 2.0 - 30.0, sh / 2.0 - 30.0);
    let caption = 58.0;
    let art = s.s.fit((iw * 2.0 - 60.0) * k, (ih * 2.0 - caption - 56.0) * k);
    let title = s.text(s.name().unwrap_or("POSTAGE"));
    let words = stencil(s, &format!("<g transform=\"translate({cx} {cy}) rotate({})\">{}</g>", angle.to_degrees(), straight_text(title, ROMAN, 38.0, 0.16, iw * 2.0 - 60.0, (0.0, ih - 21.0))));
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let m = mask.sample(x, y);
        if m <= 0.0 { return Px::default(); }
        let (u, v) = local(x, y);
        let mut c = paper(x, y, 300.0 * k, hex(0xf7f2e4), s.seed(5));
        let e = (iw - u.abs()).min(ih - v.abs());
        if e > -1.0 {
            // Engraved ground: fine wavy lines swelling towards the edges, like a banknote.
            let art_y = v + caption * 0.5;
            let rays = (art_y.atan2(u) * 144.0 + 4.0 * (u.hypot(art_y) / 17.0).sin()).sin();
            let line = smooth(-0.15, 0.55, rays) * 0.55;
            let mut g = ground.lerp(print, line * mix(0.35, 0.95, smooth(60.0, 330.0, u.hypot(art_y))));
            let frame = smooth(1.2, 0.0, (e - 7.0).abs() - 1.4).max(smooth(0.9, 0.0, (e - 13.0).abs() - 0.5));
            g = g.lerp(print, frame);
            let label = smooth(-0.6, 0.6, v - (ih - caption));
            if label > 0.0 && e > 14.0 { g = ground.lerp(print, 0.08); }
            g = g.lerp(print, words.sample(x, y));
            c = c.lerp(g, smooth(-0.5, 0.5, e));
            let p = art.sample(u * k + art.w as f32 / 2.0, art_y * k + art.h as f32 / 2.0);
            // A moat of plain colour keeps the emblem clear of the engraving.
            c = p.over(Px::new(c, 1.0)).rgb();
        }
        // Paper edge catches the light.
        let rim = smooth(2.4, 0.4, cut(x, y));
        let lift = 1.0 + 0.05 * rim - 0.10 * smooth(-0.2, 0.9, (u + v) / (sw + sh)) * rim;
        Px::new(c * lift, m)
    });
    b.over(&front, 0, 0);

    // Postmark: rings, date bar and wavy lines, unevenly inked.
    let (px, py, pr) = (330.0, 292.0, 150.0);
    let mut mark = format!("<g fill=\"none\" stroke=\"#000\"><circle cx=\"{px}\" cy=\"{py}\" r=\"{pr}\" stroke-width=\"6\"/><circle cx=\"{px}\" cy=\"{py}\" r=\"{}\" stroke-width=\"3\"/>", pr * 0.66);
    for i in 0..6 {
        let y = py - 100.0 + 40.0 * i as f32;
        let x = px + (pr * pr - (y - py) * (y - py)).max(0.0).sqrt() + 8.0;
        let mut d = format!("M{x} {y}q28 -16 56 0");
        for _ in 0..5 { d.push_str("t56 0"); }
        mark.push_str(&format!("<path d=\"{d}\" stroke-width=\"5.5\"/>"));
    }
    mark.push_str(&format!("</g><path d=\"M{} {}h{}M{} {}h{}\" stroke=\"#000\" stroke-width=\"3\"/>", px - 86.0, py - 26.0, 172.0, px - 86.0, py + 26.0, 172.0));
    let office = s.name().filter(|n| n.chars().count() <= 14).map_or("HERALDS' POST".into(), str::to_uppercase);
    mark.push_str(&ring_text(&office, SANS, 31.0, 0.14, (px, py), pr * 0.755));
    mark.push_str(&straight_text("22 DEC", SANS, 36.0, 0.06, 160.0, (px, py + 13.0)));
    let mark = stencil(s, &format!("<g transform=\"rotate(-7 {px} {py})\">{mark}</g>")).blur(0.6 * k);
    b.each(|x, y, p| {
        let m = mark.v[y as usize * s.w + x as usize];
        if m <= 0.0 { return p; }
        let wear = smooth(-0.42, 0.10, fbm(x / (26.0 * k), y / (26.0 * k), 4, s.seed(7)) + 0.35 * noise(x / (2.6 * k), y / (2.6 * k), 8));
        Px::new(p.rgb().lerp(p.rgb() * hex(0x33302f), m * wear * 0.88), 1.0)
    });
    falloff(&mut b, 0.35);
    b.finish(0.22, 0.02)
}

/// Upright book or booklet on a table: returns the distance inside its rounded outline.
fn cover_shape(cx: f32, cy: f32, hw: f32, hh: f32, spine: f32, corner: f32) -> impl Fn(f32, f32) -> f32 {
    move |x: f32, y: f32| {
        let r = if x < cx { spine } else { corner };
        let (dx, dy) = ((x - cx).abs() - hw + r, (y - cy).abs() - hh + r);
        r - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
    }
}

pub fn passport(s: &Stage) -> Image {
    let (w, h, k, metal) = (s.w as f32, s.h as f32, s.k, s.metal(Metal::Gold));
    let mut b = wood(s.w, s.h, 380.0 * k, 0.0, s.background(hex(0x8b6b4c)), s.seed(1));
    let (cx, cy, hw, hh) = (w * 0.5, h * 0.5, 300.0 * k, 424.0 * k);
    let inside = cover_shape(cx, cy, hw, hh, 5.0 * k, 26.0 * k);
    let color = s.color(hex(0x1d2744));
    let art = s.s.fit(330.0 * k, 370.0 * k);
    let (x0, y0) = ((cx - art.w as f32 / 2.0) as i64, (cy - 12.0 * k - art.h as f32 / 2.0) as i64);
    // Lettering, and the chip mark of biometric passports.
    let (ux, uy) = (cx / k, cy / k);
    let mut words = straight_text(s.text("PASSPORT"), ROMAN, 56.0, 0.14, 440.0, (ux, uy + 288.0));
    if let Some(name) = s.name() {
        words += &straight_text(name, ROMAN, 44.0, 0.14, 440.0, (ux, uy - 280.0));
    }
    let chip = format!("<g fill=\"none\" stroke=\"#000\" stroke-width=\"4.5\"><rect x=\"{}\" y=\"{}\" width=\"56\" height=\"34\" rx=\"3\"/><circle cx=\"{ux}\" cy=\"{y}\" r=\"8.5\"/><path d=\"M{} {y}H{}M{} {y}H{}\"/></g>", ux - 28.0, uy + 333.0, ux - 28.0, ux - 8.5, ux + 8.5, ux + 28.0, y = uy + 350.0);
    let print = stencil(s, &(words + &chip));
    let block = foil(&art, 3.4 * k).placed(s.w, s.h, x0, y0, 0.0).zip(&print, f32::max);
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let d = inside(x, y);
        let hinge = 1.6 * smooth(5.0 * k, 0.0, (x - (cx - hw + 34.0 * k)).abs());
        let grain = 0.75 * leather(x, y, 6.5 * k, s.seed(2));
        let i = y as usize * s.w + x as usize;
        k * (6.0 * smooth(0.0, 9.0 * k, d) + grain * (1.0 - 0.9 * block.v[i]) - hinge - 1.6 * block.v[i])
    })
    .blur(0.5 * k);
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let a = smooth(-0.7, 0.7, inside(x, y));
        if a <= 0.0 { return Px::default(); }
        let n = seen_from(z.normal(x, y, 1.0), x / w, y / h);
        let i = y as usize * s.w + x as usize;
        let skin = lit(Mat::new(color * (0.92 + 0.12 * fbm(x / (80.0 * k), y / (80.0 * k), 3, 4)), 0.55, 0.5), n);
        let wear = 1.0 - 0.30 * smooth(0.35, 0.75, fbm(x / (12.0 * k), y / (12.0 * k), 4, s.seed(5)));
        let gold = metal.shade(n, 0.24) * 1.05;
        Px::new(skin.lerp(gold, block.v[i] * wear), a)
    });
    // Pages peeping out below, then the shadow.
    let mask = Field::from_fn(s.w, s.h, |x, y| smooth(-0.7, 0.7, inside(x, y).max(inside(x - 5.0 * k, y - 7.0 * k))));
    cast(&mut b, &mask, &[(20.0 * k, 28.0 * k, 22.0 * k, 0.55), (6.0 * k, 9.0 * k, 6.0 * k, 0.5)]);
    let pages = Buf::from_fn(s.w, s.h, |x, y| {
        let (px, py) = (x - 5.0 * k, y - 7.0 * k);
        let line = 0.75 + 0.25 * ((x - y) / (1.7 * k)).sin();
        Px::new(if inside(px + 1.5 * k, py + 2.0 * k) > 0.0 { hex(0xe6dcc6) * line } else { color * 0.45 }, smooth(-0.7, 0.7, inside(px, py)))
    });
    b.over(&pages, 0, 0);
    b.over(&front, 0, 0);
    falloff(&mut b, 0.42);
    b.finish(0.28, 0.018)
}

pub fn book_cover(s: &Stage) -> Image {
    let (w, h, k) = (s.w as f32, s.h as f32, s.k);
    let mut b = wood(s.w, s.h, 420.0 * k, 0.0, s.background(hex(0x5f3f28)), s.seed(1));
    let (cx, cy, hw, hh) = (w * 0.49, h * 0.485, 322.0 * k, 434.0 * k);
    let inside = cover_shape(cx, cy, hw, hh, 14.0 * k, 12.0 * k);
    let color = s.color(hex(0x5b1d18));
    let title = s.text("");
    let (lift, room) = if title.is_empty() { (0.0, 470.0) } else { (62.0 * k, 430.0) };
    let art = s.s.fit(380.0 * k, room * k);
    // The panel leaves room for the joint beside the spine.
    let mx = cx + 26.0 * k;
    let (x0, y0) = ((mx - art.w as f32 / 2.0) as i64, (cy - lift - art.h as f32 / 2.0) as i64);
    let art_mask = art.alpha().placed(s.w, s.h, x0, y0, 0.0);
    let rim = art_mask.distance().blur(1.6 * k);
    let (pw, ph) = (hw - 58.0 * k, hh - 34.0 * k);
    let panel = |x: f32, y: f32| (pw - (x - mx).abs()).min(ph - (y - cy).abs()) / k;
    // Gilt tooling: fillets and a sprig in every corner.
    let (ux, uy, px, py) = (mx / k, cy / k, pw / k - 30.0, ph / k - 30.0);
    // A fan of pointed petals with a dot beyond each tip.
    let fan: String = (0..5)
        .map(|i| {
            let long = [62.0, 86.0, 104.0, 86.0, 62.0][i];
            format!(
                "<g transform=\"rotate({})\"><path d=\"M14 0C{} -11 {} -10 {long} 0C{} 10 {} 11 14 0Z\"/><circle cx=\"{}\" cy=\"0\" r=\"4\"/></g>",
                9.0 + 18.0 * i as f32, long * 0.42, long * 0.75, long * 0.75, long * 0.42, long + 12.0
            )
        })
        .collect::<String>()
        + "<path d=\"M0 0H12A12 12 0 0 1 0 12Z\"/><path d=\"M22 -3H156M-3 22V156\" stroke=\"#000\" stroke-width=\"2\"/><circle cx=\"166\" cy=\"-3\" r=\"4.5\"/><circle cx=\"-3\" cy=\"166\" r=\"4.5\"/>";
    let corners: String = [(1, 1), (-1, 1), (1, -1), (-1, -1)]
        .iter()
        .map(|(a, c)| format!("<g transform=\"translate({} {}) scale({a} {c})\">{fan}</g>", ux - px * *a as f32, uy - py * *c as f32))
        .collect();
    let words = if title.is_empty() { String::new() } else { straight_text(title, ROMAN, 50.0, 0.08, 410.0, (ux, uy + ph / k - 172.0)) };
    let tooling = stencil(s, &(corners + &words));
    let gilt = Field::from_fn(s.w, s.h, |x, y| {
        let e = panel(x, y);
        let fillet = smooth(2.1, 1.3, (e - 4.0).abs()).max(smooth(1.1, 0.5, (e - 11.0).abs())).max(smooth(1.3, 0.6, (e - 22.0).abs()));
        let i = y as usize * s.w + x as usize;
        fillet.max(tooling.v[i])
    });
    let joint = cx - hw + 58.0 * k;
    let z = Field::from_fn(s.w, s.h, |x, y| {
        let d = inside(x, y);
        let i = y as usize * s.w + x as usize;
        let grain = 1.15 * leather(x, y, 9.0 * k, s.seed(2)) + 0.5 * leather(x, y, 4.0 * k, s.seed(3)) + 1.6 * fbm(x / (60.0 * k), y / (60.0 * k), 3, s.seed(6));
        let inlay = smooth(-5.0, -1.0, rim.v[i] / k);
        let groove = 9.0 * smooth(15.0 * k, 0.0, (x - joint).abs());
        let press = smooth(6.0, 0.0, (panel(x, y) - 13.0).abs() - 12.0);
        k * (11.0 * smooth(0.0, 16.0 * k, d) + grain * (1.0 - 0.8 * gilt.v[i].max(inlay)) * (1.0 - 0.5 * press) - groove - 2.0 * gilt.v[i] - 3.0 * inlay)
    })
    .blur(0.6 * k);
    let front = Buf::from_fn(s.w, s.h, |x, y| {
        let a = smooth(-0.7, 0.7, inside(x, y));
        if a <= 0.0 { return Px::default(); }
        let i = y as usize * s.w + x as usize;
        let n = seen_from(z.normal(x, y, 1.0), x / w, y / h);
        // Handling has polished the middle and darkened the edges.
        let age = fbm(x / (110.0 * k), y / (110.0 * k), 5, s.seed(4));
        let edge = smooth(40.0 * k, 0.0, inside(x, y));
        let c = color.lerp(color * V3(0.35, 0.30, 0.28), (0.25 + 0.5 * edge + 0.55 * age).clamp(0.0, 0.8));
        let c = c.lerp(hex(0x9a6a45), smooth(7.0 * k, 1.0 * k, inside(x, y) + 4.0 * k * age) * 0.45);
        let skin = lit(Mat::new(c, 0.42, 0.75), n);
        let wear = 1.0 - 0.45 * smooth(0.10, 0.60, fbm(x / (16.0 * k), y / (16.0 * k), 4, s.seed(5)));
        let c = skin.lerp(s.metal(Metal::Gold).shade(n, 0.22), gilt.v[i] * wear);
        // The design as coloured onlay, slightly sunk, with leather showing through its paint.
        let p = art.at(x as i64 - x0, y as i64 - y0);
        let c = p.over(Px::new(c, 1.0)).rgb().lerp(c, 1.0 - p.a());
        Px::new(c * if p.a() > 0.0 { mix(1.0, diffuse(n), 0.8) } else { 1.0 }, a)
    });
    // Page block under the cover, to the right and below.
    let block = cover_shape(cx + 2.0 * k, cy + 10.0 * k, hw - 1.0 * k, hh - 1.0 * k, 10.0 * k, 5.0 * k);
    let back = cover_shape(cx + 9.0 * k, cy + 21.0 * k, hw, hh, 14.0 * k, 12.0 * k);
    let mask = Field::from_fn(s.w, s.h, |x, y| smooth(-0.7, 0.7, inside(x, y).max(back(x, y))));
    cast(&mut b, &mask, &[(26.0 * k, 36.0 * k, 26.0 * k, 0.6), (8.0 * k, 11.0 * k, 7.0 * k, 0.55)]);
    let under = Buf::from_fn(s.w, s.h, |x, y| {
        let a = smooth(-0.7, 0.7, back(x, y).max(block(x - 4.0 * k, y - 4.0 * k)));
        let page = block(x - 4.0 * k, y - 4.0 * k) > 0.0;
        let line = 0.72 + 0.20 * noise((x - y * 0.02) / (1.4 * k), 0.5, 3) + 0.12 * noise(0.5, y / (1.4 * k), 4);
        Px::new(if page { hex(0xd9c08a) * line } else { color * 0.35 }, a)
    });
    b.over(&under, 0, 0);
    let lip = Field::from_fn(s.w, s.h, |x, y| smooth(-0.7, 0.7, inside(x, y))).blur(3.0 * k);
    b.shade_by(&lip, 2.0 * k, 4.0 * k, 0.45);
    b.over(&front, 0, 0);
    falloff(&mut b, 0.45);
    b.finish(0.30, 0.018)
}

/// One sticker of the sheet: centre, size and rotation in scene units.
struct Sticker(f32, f32, f32, f32);

pub fn stickers(s: &Stage) -> Image {
    let (h, k) = (s.h as f32, s.k);
    let mat = s.background(hex(0x24473f));
    let mut b = Buf::paint(s.w, s.h, |x, y| {
        // Self-healing cutting mat with a printed grid.
        let (u, v) = (x / k + 6.0, y / k + 14.0);
        let grid = |step: f32, half: f32| {
            let near = |c: f32| (c - (c / step).round() * step).abs();
            smooth(half + 0.5, half - 0.3, near(u).min(near(v)))
        };
        let line = grid(110.0, 1.1) * 0.50 + grid(22.0, 0.4) * 0.16;
        let tooth = 1.0 + 0.10 * noise(x / (1.7 * k), y / (1.7 * k), 3) + 0.08 * fbm(x / (200.0 * k), y / (200.0 * k), 4, 5);
        (mat * tooth).lerp(hex(0xd8dfc0), line)
    });
    // The sheet, turned a little.
    let (sheet_w, sheet_h, angle) = (392.0, 392.0, -0.035f32);
    let (sin, cos) = angle.sin_cos();
    let (cx, cy) = (500.0, 450.0);
    let sheet = |x: f32, y: f32| {
        let (dx, dy) = (x / k - cx, y / k - cy);
        let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
        let r = 14.0;
        let (ex, ey) = (u.abs() - sheet_w + r, v.abs() - sheet_h + r);
        r - ex.max(0.0).hypot(ey.max(0.0)) - ex.max(ey).min(0.0)
    };
    let mask = Field::from_fn(s.w, s.h, |x, y| smooth(-0.5, 0.5, sheet(x, y) * k));
    cast(&mut b, &mask, &[(12.0 * k, 18.0 * k, 15.0 * k, 0.45), (3.0 * k, 5.0 * k, 3.5 * k, 0.45)]);
    b.each(|x, y, p| {
        let c = hex(0xe4e1d8) * (0.98 + 0.03 * noise(x / (2.2 * k), y / (2.2 * k), 6) + 0.05 * (0.5 - y / h));
        Px::new(c, 1.0).lerp_over(p, mask.v[y as usize * s.w + x as usize])
    });
    let layout: &[Sticker] = if s.s.aspect() > 1.15 {
        &[Sticker(335.0, 215.0, 350.0, -0.05), Sticker(715.0, 245.0, 260.0, 0.08), Sticker(255.0, 445.0, 210.0, 0.07), Sticker(630.0, 565.0, 440.0, 0.03), Sticker(260.0, 640.0, 220.0, -0.10)]
    } else if s.s.aspect() > 0.86 {
        &[Sticker(285.0, 270.0, 290.0, -0.07), Sticker(545.0, 195.0, 175.0, 0.09), Sticker(760.0, 222.0, 200.0, -0.05), Sticker(655.0, 560.0, 390.0, 0.04), Sticker(245.0, 585.0, 210.0, 0.10), Sticker(402.0, 742.0, 140.0, -0.12)]
    } else {
        &[Sticker(318.0, 300.0, 370.0, -0.07), Sticker(560.0, 205.0, 205.0, 0.09), Sticker(765.0, 230.0, 235.0, -0.05), Sticker(660.0, 572.0, 400.0, 0.04), Sticker(250.0, 670.0, 235.0, 0.10), Sticker(428.0, 715.0, 165.0, -0.12)]
    };
    for (i, st) in layout.iter().enumerate() {
        put_sticker(&mut b, s, st, i == 3);
    }
    falloff(&mut b, 0.35);
    b.finish(0.22, 0.015)
}

/// Draws a die-cut sticker with a white border; `peel` curls its lower right corner.
fn put_sticker(b: &mut Buf, s: &Stage, &Sticker(cx, cy, size, angle): &Sticker, peel: bool) {
    let k = s.k;
    let art = s.s.fit(size * k, size * k);
    let border = 9.0 + size * 0.022;
    let pad = (border * 1.5 * k) as i64 + 2;
    let (w, h) = (art.w + 2 * pad as usize, art.h + 2 * pad as usize);
    let d = art.alpha().placed(w, h, pad, pad, 0.0).distance().blur(2.0 * k);
    let flat = Buf::from_fn(w, h, |x, y| {
        let i = y as usize * w + x as usize;
        let a = smooth(-border * k - 0.7, -border * k + 0.7, d.v[i]);
        let p = art.at(x as i64 - pad, y as i64 - pad);
        // Vinyl edge: a thin bright line above, a darker one below.
        Px::new(p.over(Px::new(hex(0xf6f5f1), 1.0)).rgb(), a)
    });
    let (sin, cos) = angle.sin_cos();
    let (fw, fh) = (w as f32, h as f32);
    let local = move |x: f32, y: f32| {
        let (dx, dy) = (x - cx * k, y - cy * k);
        (dx * cos + dy * sin + fw / 2.0, dy * cos - dx * sin + fh / 2.0)
    };
    // Fold line across the lower right; t grows towards the corner.
    let (nx, ny) = (0.72f32, 0.694f32);
    let corner = flat.px.iter().enumerate().filter(|(_, p)| p.a() > 0.5).map(|(i, _)| (i % w) as f32 * nx + (i / w) as f32 * ny).fold(0.0, f32::max);
    let line = if peel { corner - 62.0 * k } else { 1e9 };
    let rho = 17.0 * k;
    let at = |u: f32, v: f32, t: f32, new_t: f32| flat.sample(u + nx * (new_t - t), v + ny * (new_t - t));
    let layer = Buf::from_fn(s.w, s.h, |x, y| {
        let (u, v) = local(x, y);
        if u < -rho * 4.0 || v < -rho * 4.0 || u > fw + rho * 4.0 || v > fh + rho * 4.0 { return Px::default(); }
        let t = u * nx + v * ny - line;
        let gloss = {
            let q = (u * 0.8 + v * 0.45) / (fw + fh);
            0.055 * smooth(0.20, 0.27, q) * smooth(0.42, 0.33, q) + 0.03 * smooth(0.46, 0.49, q) * smooth(0.56, 0.52, q)
        };
        let front = |p: Px, light: f32| Px([p.0[0] * light + gloss * p.a(), p.0[1] * light + gloss * p.a(), p.0[2] * light + gloss * p.a(), p.a()]);
        if t > rho { return Px::default(); }
        let bend = (t / rho).clamp(0.0, 1.0).asin();
        let below = if t < 0.0 { flat.sample(u, v) } else { at(u, v, t, rho * bend) };
        let mut c = front(below, 1.0 - 0.45 * smooth(0.0, 1.0, bend / 1.57));
        if peel {
            // Underside of the curl, coming back over the sticker.
            let back_t = if t < 0.0 { std::f32::consts::PI * rho - t } else { rho * (std::f32::consts::PI - bend) };
            let over = at(u, v, t, back_t);
            // It shades what it hangs over.
            let near = at(u + 8.0 * k * nx, v + 8.0 * k * ny, t, back_t + 7.0 * k).a();
            let shade = 1.0 - 0.32 * near * (1.0 - over.a());
            c = Px([c.0[0] * shade, c.0[1] * shade, c.0[2] * shade, c.a()]);
            let roll = if t < 0.0 { 1.0 - 0.16 * smooth(-3.5 * rho, 0.0, t) } else { 0.84 - 0.30 * (t / rho) + 0.18 * smooth(0.25, 0.0, (t / rho - 0.35).abs()) };
            c = Px::new(hex(0xd9d5ca) * roll, over.a()).over(c);
        }
        c
    });
    let mask = layer.alpha();
    cast(b, &mask, &[(1.6 * k, 2.6 * k, 2.2 * k, 0.40)]);
    if peel {
        // The lifted corner throws a wider shadow on the sheet.
        let lifted = Field::from_fn(s.w, s.h, |x, y| {
            let (u, v) = local(x, y);
            let t = u * nx + v * ny - line;
            if t < 0.0 || u < 0.0 || v < 0.0 || u > fw || v > fh { 0.0 } else { flat.sample(u, v).a() * smooth(rho * 3.2, 0.0, t) }
        });
        cast(b, &lifted, &[(4.0 * k, 6.0 * k, 9.0 * k, 0.42)]);
    }
    b.over(&layer, 0, 0);
}
