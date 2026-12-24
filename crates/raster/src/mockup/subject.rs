//! What the mockups need to know about the design.

use crate::gfx::{hex, rgb8, smooth, Buf, Field, Px, V3};
use crate::quant::{self, dist2, oklab};
use crate::{dominant_colors, Image, Swatch};

/// The design cropped to its visible part, without the soft shadow around it.
pub struct Subject {
    pub art: Buf,
    pub colors: Vec<Swatch>,
    /// The left edge is cloth from top to bottom: rectangles, swallowtails, pennants.
    pub is_flag: bool,
    /// So is the top edge, by which a banner hangs.
    pub hangs: bool,
    /// Fills its whole box.
    pub is_rect: bool,
}

/// A picture that covers a whole flag.
pub struct FlagArt {
    pub art: Buf,
    pub aspect: f32,
    pub rectangular: bool,
}

impl Subject {
    pub fn new(design: &Image) -> Result<Subject, String> {
        design.check()?;
        let (x, y, w, h) = design.content_box(140).ok_or("the design is empty")?;
        let cut = design.crop(x as i64, y as i64, w, h);
        let mut art = Buf::from_image(&cut);
        art.each(|_, _, p| Px::new(p.rgb(), smooth(0.42, 0.85, p.a())));
        // Anything sharper than this only costs time.
        let longest = art.w.max(art.h);
        if longest > 2400 {
            let k = 2400.0 / longest as f32;
            art = art.resized((art.w as f32 * k) as usize, (art.h as f32 * k) as usize);
        }
        let solid = |it: &mut dyn Iterator<Item = Px>| {
            let (n, sum) = it.fold((0, 0.0), |(n, s), p| (n + 1, s + p.a()));
            sum / n.max(1) as f32
        };
        let inset = (art.w / 100) as i64;
        let left = solid(&mut (0..art.h as i64).map(|y| art.at(inset, y)));
        let top_row = (art.h / 50) as i64;
        let top = solid(&mut (0..art.w as i64 * 9 / 10).map(|x| art.at(x, top_row)));
        let all = solid(&mut art.px.iter().copied());
        Ok(Subject { colors: dominant_colors(&cut, 6), is_flag: left > 0.93, hangs: left > 0.93 && top > 0.97, is_rect: all > 0.985, art })
    }

    pub fn aspect(&self) -> f32 { self.art.w as f32 / self.art.h as f32 }

    /// The design scaled to fit a box, with its size.
    pub fn fit(&self, w: f32, h: f32) -> Buf {
        let k = (w / self.art.w as f32).min(h / self.art.h as f32);
        self.art.resized((self.art.w as f32 * k).round() as usize, (self.art.h as f32 * k).round() as usize)
    }

    /// The design scaled so that all of it lies within a circle around its middle.
    pub fn fit_circle(&self, radius: f32) -> Buf {
        let (cx, cy) = (self.art.w as f32 / 2.0, self.art.h as f32 / 2.0);
        let far = self.art.px.iter().enumerate().filter(|(_, p)| p.a() > 0.5).map(|(i, _)| {
            let (x, y) = ((i % self.art.w) as f32 + 0.5 - cx, (i / self.art.w) as f32 + 0.5 - cy);
            x * x + y * y
        });
        let k = radius / far.fold(1.0, f32::max).sqrt();
        self.art.resized((self.art.w as f32 * k).round() as usize, (self.art.h as f32 * k).round() as usize)
    }

    /// Whether the scene shows the design as the cloth itself instead of putting it on one.
    pub fn is_cloth_of(&self, scene: &str) -> bool {
        match scene {
            "flag_pole" | "desk_flag" => self.flies(),
            "crossbar_banner" => self.hangs,
            _ => false,
        }
    }

    fn flies(&self) -> bool { self.is_flag && (0.4..=3.5).contains(&self.aspect()) }

    /// The design as the cloth of a flag; anything that is not a flag is centred on a plain one.
    pub fn flag(&self, color: Option<V3>) -> FlagArt {
        if self.flies() {
            return FlagArt { art: self.art.clone(), aspect: self.aspect(), rectangular: self.is_rect };
        }
        let h = 1000.0;
        FlagArt { art: self.on_cloth(h * 1.5, h, 0.80, color.unwrap_or_else(|| self.bunting())), aspect: 1.5, rectangular: true }
    }

    /// The design centred on a plain ground, filling the given share of it.
    pub fn on_cloth(&self, w: f32, h: f32, share: f32, color: V3) -> Buf {
        let art = self.fit(w * share, h * share);
        let mut b = Buf::from_fn(w as usize, h as usize, |_, _| Px::new(color, 1.0));
        let (x, y) = ((w as i64 - art.w as i64) / 2, (h as i64 - art.h as i64) / 2);
        // Appliqué: the emblem lies on the cloth and casts a hairline of shadow.
        let shadow = art.alpha().placed(b.w, b.h, x, y, 0.0).blur(h * 0.006);
        b.shade_by(&shadow, h * 0.003, h * 0.005, 0.45);
        b.over(&art, x, y);
        b
    }

    /// A cloth or paint colour that sets off the design.
    pub fn livery(&self) -> V3 { self.pick(&[0x22335c, 0x6e1c1b, 0x1f4032, 0xe6dcc3, 0x2a2a2e, 0x4a2149]) }

    /// Like [`Subject::livery`], but always a deep colour.
    pub fn deep_livery(&self) -> V3 { self.pick(&[0x1d2f58, 0x621918, 0x1c4034, 0x46204a, 0x20434f]) }

    /// Colour for a flag that carries the design.
    fn bunting(&self) -> V3 { self.pick(&[0x22335c, 0x6e1c1b, 0x1f4032, 0xe6dcc3, 0x4a2149]) }

    fn pick(&self, cloths: &[u32]) -> V3 {
        let edge = self.edge_color();
        let contrast = |c: u32| {
            let lab = oklab([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
            let mut d = 1.6 * dist2(lab, edge).sqrt();
            for s in self.colors.iter().take(3) {
                d = d.min(0.35 + dist2(lab, oklab(s.rgb)).sqrt() + 0.25 * (1.0 - s.share));
            }
            d
        };
        hex(cloths.iter().copied().max_by(|a, b| contrast(*a).total_cmp(&contrast(*b))).unwrap_or(0x22335c))
    }

    /// Mean colour just inside the outline.
    fn edge_color(&self) -> quant::Lab {
        let small = self.art.resized(self.art.w.min(200), (200 * self.art.h / self.art.w.max(1)).clamp(1, 400));
        let d = small.alpha().distance();
        let (mut sum, mut n) = (V3::default(), 0.0);
        for (p, d) in small.px.iter().zip(&d.v) {
            if (1.0..5.0).contains(d) {
                sum = sum + p.rgb();
                n += 1.0;
            }
        }
        let c = Buf { w: 1, h: 1, px: vec![Px::new(sum * (1.0 / f32::max(n, 1.0)), 1.0)] }.to_image();
        oklab([c.rgba[0], c.rgba[1], c.rgba[2]])
    }

    /// Commonest colour with real chroma, or the commonest of all.
    pub fn main_color(&self) -> V3 {
        let chroma = |s: &&Swatch| { let l = oklab(s.rgb); l[1].hypot(l[2]) > 0.05 && s.share > 0.08 };
        self.colors.iter().find(chroma).or(self.colors.first()).map_or(hex(0x7a2020), |s| rgb8(s.rgb))
    }
}

/// Heights 0..1 for casting a picture in metal, wax or stone: light tinctures (metals) stand up from
/// dark ones, or the other way round when the ground is light. `soften` in pixels.
pub fn relief(art: &Buf, soften: f32) -> Field {
    let f = raised_parts(art);
    // Rounded bodies from the distance to the edge, plus the drawing inside them.
    let fine = f.blur(soften * 0.35).map(|a| smooth(0.05, 0.95, a));
    let body = fine.clone().map(|a| smooth(0.35, 0.65, a)).distance();
    let reach = soften * 5.0;
    let shape = fine.clone().zip(&body, |a, d| {
        let t = (d / reach).clamp(0.0, 1.0);
        a * (0.45 + 0.55 * (1.0 - (1.0 - t) * (1.0 - t)).sqrt())
    });
    let line = contours(art, &fine, soften * 0.5);
    shape.zip(&line, |a, l| if a > 0.5 { a - 0.45 * l } else { a + 0.45 * l }).blur(soften * 0.18)
}

/// 1 along the borders of colours that `parts` does not tell apart, such as red upon blue.
fn contours(art: &Buf, parts: &Field, line: f32) -> Field {
    let areas = Areas::new(art, 6, line * 0.8);
    let mean = parts.clone().blur(line * 1.4);
    let spread = parts.clone().map(|a| a * a).blur(line * 1.4).zip(&mean, |sq, m| sq - m * m);
    let inside = art.alpha();
    areas.margin.zip(&spread, |m, v| smooth(0.75, 0.45, m) * smooth(0.05, 0.02, v)).zip(&inside, |l, a| l * smooth(0.6, 1.0, a))
}

/// 1 where the tincture contrasts with the ground, 0 on the ground and outside.
fn raised_parts(art: &Buf) -> Field {
    let lightness = |p: &Px| p.rgb().luma().max(0.0).cbrt();
    let mut f = Field { w: art.w, h: art.h, v: art.px.iter().map(lightness).collect() };
    let mut inside: Vec<f32> = art.px.iter().zip(&f.v).filter(|(p, _)| p.a() > 0.9).map(|(_, v)| *v).collect();
    if inside.is_empty() {
        return f;
    }
    inside.sort_by(f32::total_cmp);
    let at = |q: f32| inside[((inside.len() - 1) as f32 * q) as usize];
    let (lo, hi, median) = (at(0.04), at(0.96), at(0.5));
    let range = (hi - lo).max(0.08);
    let light_ground = median - lo > hi - median;
    for (v, p) in f.v.iter_mut().zip(&art.px) {
        let x = ((*v - lo) / range).clamp(0.0, 1.0);
        *v = if p.a() < 0.5 { 0.0 } else if light_ground { 1.0 - x } else { x };
    }
    flag_figures(art, &f).unwrap_or(f)
}

/// Raised parts of a flag whose figure is as light or dark as part of its ground, like the red
/// dragon on white and green: there only the colours that do not reach the edges stand up.
fn flag_figures(art: &Buf, heights: &Field) -> Option<Field> {
    let (w, h) = (art.w, art.h);
    let inset = w.min(h) / 50;
    let row = |y| (inset..w - inset).map(move |x| y * w + x);
    let column = |x| (inset..h - inset).map(move |y| y * w + x);
    let edge: Vec<usize> = row(inset).chain(row(h - 1 - inset)).chain(column(inset)).chain(column(w - 1 - inset)).collect();
    if edge.iter().any(|i| art.px[*i].a() < 0.5) {
        return None;
    }
    let areas = Areas::new(art, 6, w.max(h) as f32 / 400.0);
    let n = areas.colors.len();
    let (mut size, mut height, mut touch) = (vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]);
    for (l, v) in areas.label.iter().zip(&heights.v) {
        size[*l as usize] += 1.0;
        height[*l as usize] += v;
    }
    edge.iter().for_each(|i| touch[areas.label[*i] as usize] += 1.0);
    let ground = |i: usize| touch[i] > 0.04 * edge.len() as f32;
    let mean = |i: usize| height[i] / size[i].max(1.0);
    let large = |i: usize| size[i] > 0.05 * (w * h) as f32;
    let lost = (0..n).filter(|i| !ground(*i) && large(*i)).any(|i| (0..n).any(|g| ground(g) && (mean(i) - mean(g)).abs() < 0.3));
    lost.then(|| Field { w, h, v: areas.label.iter().map(|l| if ground(*l as usize) { 0.0 } else { 1.0 }).collect() })
}

/// Where a gold-blocking die would touch: raised parts plus a line along the outline.
pub fn foil(art: &Buf, line: f32) -> Field {
    // A margin all round, or a design that fills its box would have no edge.
    let m = line.ceil() as i64 + 1;
    let (w, h) = (art.w + 2 * m as usize, art.h + 2 * m as usize);
    let d = art.alpha().placed(w, h, m, m, 0.0).distance().blur(line * 0.3).placed(art.w, art.h, -m, -m, 0.0);
    let parts = raised_parts(art).blur(line * 0.45);
    let die = parts.zip(&d, |a, d| {
        let edge = smooth(line * 1.15, line * 0.85, d) * smooth(-0.5, 0.5, d);
        let gap = smooth(line * 1.9, line * 2.3, d);
        edge.max(smooth(0.42, 0.62, a) * gap)
    });
    let line = contours(art, &die, line * 0.8);
    die.zip(&line, |a, l| if a > 0.5 { a * (1.0 - l) } else { a.max(l) })
}

/// The design reduced to a few clean areas of flat colour, as an enameller or embroiderer needs it.
pub struct Areas {
    pub w: usize,
    pub colors: Vec<V3>,
    /// Index into `colors` per pixel.
    pub label: Vec<u8>,
    /// How clearly the pixel belongs to its area: 0 on a boundary, 1 well inside.
    pub margin: Field,
}

impl Areas {
    /// `soften` is the smallest detail kept, in pixels.
    pub fn new(art: &Buf, max: usize, soften: f32) -> Areas {
        let mut smooth_art = art.clone();
        smooth_art.blur(soften * 0.4);
        let small = smooth_art.to_image();
        let shades = dominant_colors(&small, max * 3);
        let lab: Vec<_> = shades.iter().map(|c| oklab(c.rgb)).collect();
        // Light and dark of one tincture belong together: brightness counts little, hue a lot.
        let alike = |a: quant::Lab, b: quant::Lab| dist2([a[0] * 0.35, a[1], a[2]], [b[0] * 0.35, b[1], b[2]]) < 0.0045;
        let mut families: Vec<Swatch> = vec![];
        for (s, l) in shades.iter().zip(&lab) {
            match families.iter_mut().find(|c| alike(oklab(c.rgb), *l)) {
                Some(f) => f.share += s.share,
                None => families.push(*s),
            }
        }
        // A small blue star matters more than one more shade of grey.
        let weight = |s: &Swatch| { let l = oklab(s.rgb); s.share.sqrt() * (0.04 + l[1].hypot(l[2])) };
        families.sort_by(|a, b| b.share.total_cmp(&a.share));
        let (main, mut rest) = (families.iter().take(3).copied().collect::<Vec<_>>(), families.split_off(families.len().min(3)));
        rest.retain(|s| s.share > 0.002);
        rest.sort_by(|a, b| weight(b).total_cmp(&weight(a)));
        let mut colors = main;
        colors.extend(rest);
        colors.truncate(max.max(1));
        let chosen: Vec<_> = colors.iter().map(|c| oklab(c.rgb)).collect();
        let mut group: Vec<u8> = lab.iter().map(|l| chosen.iter().position(|c| alike(*c, *l)).unwrap_or_else(|| quant::nearest(&chosen, *l)) as u8).collect();
        if colors.is_empty() {
            colors.push(Swatch { rgb: [128; 3], share: 1.0 });
            group.push(0);
        }
        let mut matcher = quant::Matcher::new(&shades.iter().map(|s| s.rgb).collect::<Vec<_>>());
        let raw: Vec<u8> = small.pixels().map(|p| group[matcher.find([p[0], p[1], p[2]].map(|v| v & 0xfc)) as usize]).collect();
        // Blurring the membership of each area and keeping the strongest rounds off ragged edges.
        let (mut label, mut best, mut second) = (raw.clone(), vec![0.0f32; raw.len()], vec![0.0f32; raw.len()]);
        for c in 0..colors.len() as u8 {
            let member = Field { w: art.w, h: art.h, v: raw.iter().map(|l| (*l == c) as u8 as f32).collect() }.blur(soften);
            for (i, m) in member.v.into_iter().enumerate() {
                if m > best[i] {
                    second[i] = best[i];
                    best[i] = m;
                    label[i] = c;
                } else {
                    second[i] = second[i].max(m);
                }
            }
        }
        let margin = Field { w: art.w, h: art.h, v: best.iter().zip(&second).map(|(a, b)| a - b).collect() };
        Areas { w: art.w, colors: colors.iter().map(|c| rgb8(c.rgb)).collect(), label, margin }
    }

    pub fn color(&self, x: usize, y: usize) -> V3 { self.colors[self.label[y * self.w + x] as usize] }

    /// Areas that a metalworker would leave as bare metal: gold and yellow.
    pub fn is_golden(&self, x: usize, y: usize) -> bool {
        let c = self.color(x, y);
        c.0 > 0.25 && c.1 > c.0 * 0.40 && c.1 < c.0 * 0.90 && c.2 < c.1 * 0.55
    }
}
