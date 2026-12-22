//! Pages with many pictures: stickers to print and cut out, and contact sheets.

use serde::{Deserialize, Serialize};
use crate::gfx::{smooth, Buf, Contour, Field};
use crate::Image;
use tabard_core::{geom, svg, text, Document};

/// How a sticker is cut out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cut {
    /// Along the design, at a little distance.
    #[default]
    Shape,
    Round,
    Square,
}

impl Cut {
    pub const ALL: [(Cut, &'static str); 3] = [(Cut::Shape, "Along the shape"), (Cut::Round, "Round"), (Cut::Square, "Square")];
}

/// Lengths in millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct StickerOptions {
    pub page: (f32, f32),
    pub margin: f32,
    /// Longer side of the design, without the border.
    pub size: f32,
    /// White edge between the design and the cut.
    pub border: f32,
    pub gap: f32,
    pub cut: Cut,
    pub color: [u8; 3],
    /// Draw the cutting line.
    pub line: bool,
}

impl Default for StickerOptions {
    fn default() -> Self {
        StickerOptions { page: (210.0, 297.0), margin: 10.0, size: 50.0, border: 2.5, gap: 4.0, cut: Cut::Shape, color: [255; 3], line: true }
    }
}

/// A laid-out page of equal stickers.
pub struct StickerSheet {
    /// One sticker with its border, transparent outside the cut.
    sticker: Image,
    /// Size of `sticker` on paper.
    cell: (f32, f32),
    /// Cutting line, relative to the sticker's corner.
    cut: Vec<(f32, f32)>,
    /// Corners of the stickers on the page.
    places: Vec<(f32, f32)>,
    page: (f32, f32),
    line: bool,
}

/// Grid positions of as many cells as fit, centred on the page.
fn places(page: (f32, f32), margin: f32, cell: (f32, f32), gap: f32) -> Vec<(f32, f32)> {
    let fit = |page: f32, cell: f32| (((page - 2.0 * margin + gap) / (cell + gap)) as usize).min(60);
    let (nx, ny) = (fit(page.0, cell.0), fit(page.1, cell.1));
    let from = |page: f32, cell: f32, n: usize| (page - n as f32 * (cell + gap) + gap) / 2.0;
    let (x0, y0) = (from(page.0, cell.0, nx), from(page.1, cell.1, ny));
    (0..ny).flat_map(|y| (0..nx).map(move |x| (x0 + x as f32 * (cell.0 + gap), y0 + y as f32 * (cell.1 + gap)))).collect()
}

impl StickerSheet {
    pub fn new(design: &Image, o: &StickerOptions) -> Result<StickerSheet, String> {
        design.check()?;
        let (x, y, w, h) = design.content_box(24).ok_or("the design is empty")?;
        let art = design.crop(x as i64, y as i64, w, h);
        let c = |v: f32, lo: f32, hi: f32| if v.is_nan() { lo } else { v.clamp(lo, hi) };
        let page = (c(o.page.0, 30.0, 2000.0), c(o.page.1, 30.0, 2000.0));
        let (margin, gap) = (c(o.margin, 0.0, page.0.min(page.1) * 0.3), c(o.gap, 0.0, 100.0));
        let (size, border) = (c(o.size, 5.0, 1000.0), c(o.border, 0.0, 30.0));
        let scale = w.max(h) as f32 / size;
        let (sticker, cut) = cut_out(&art, border * scale, o.cut, o.color);
        let cell = (sticker.width as f32 / scale, sticker.height as f32 / scale);
        let mut places_ = places(page, margin, cell, gap);
        let mut page = page;
        // Turning the paper may fit more.
        let turned = places((page.1, page.0), margin, cell, gap);
        if turned.len() > places_.len() {
            (page, places_) = ((page.1, page.0), turned);
        }
        if places_.is_empty() {
            return Err(format!("a sticker of {:.0} × {:.0} mm does not fit on this page; make it smaller", cell.0, cell.1));
        }
        Ok(StickerSheet { sticker, cell, cut: cut.iter().map(|p| (p.0 / scale, p.1 / scale)).collect(), places: places_, page, line: o.line })
    }

    /// Number of stickers on the page.
    pub fn count(&self) -> usize { self.places.len() }

    /// Paper size in millimetres, turned if that fits more stickers.
    pub fn page(&self) -> (f32, f32) { self.page }

    /// The page as a picture, for a preview.
    pub fn to_image(&self, long_side: u32) -> Image {
        let k = long_side.clamp(64, 8192) as f32 / self.page.0.max(self.page.1);
        let px = |v: f32| (v * k).round() as u32;
        let mut out = Image::new(px(self.page.0), px(self.page.1), [255; 4]);
        let small = Buf::from_image(&self.sticker).resized(px(self.cell.0) as usize, px(self.cell.1) as usize);
        let mut one = small.to_image();
        if self.line {
            one.draw(&outline(&self.cut, self.cell, (one.width, one.height)), 0, 0);
        }
        self.places.iter().for_each(|p| out.draw(&one, px(p.0) as i64, px(p.1) as i64));
        out
    }

    /// Print-ready page; the cutting lines are vectors, which cutting machines can follow.
    pub fn to_pdf(&self, title: &str) -> Vec<u8> {
        use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, TextStr};
        const PT: f32 = 72.0 / 25.4;
        let [catalog, pages, page, content, info, art, mask] = std::array::from_fn(|i| Ref::new(i as i32 + 1));
        let mut pdf = Pdf::new();
        pdf.catalog(catalog).pages(pages);
        pdf.pages(pages).kids([page]).count(1);
        let mut p = pdf.page(page);
        p.parent(pages).media_box(Rect::new(0.0, 0.0, self.page.0 * PT, self.page.1 * PT)).contents(content);
        p.resources().x_objects().pair(Name(b"Art"), art);
        p.finish();

        let pack = |data: Vec<u8>| miniz_oxide::deflate::compress_to_vec_zlib(&data, 6);
        let color = pack(self.sticker.pixels().flat_map(|p| [p[0], p[1], p[2]]).collect());
        let alpha = pack(self.sticker.pixels().map(|p| p[3]).collect());
        let (w, h) = (self.sticker.width as i32, self.sticker.height as i32);
        let mut x = pdf.image_xobject(art, &color);
        x.filter(Filter::FlateDecode);
        x.width(w).height(h).bits_per_component(8).s_mask(mask);
        x.color_space().device_rgb();
        x.finish();
        let mut x = pdf.image_xobject(mask, &alpha);
        x.filter(Filter::FlateDecode);
        x.width(w).height(h).bits_per_component(8);
        x.color_space().device_gray();
        x.finish();

        let mut c = Content::new();
        for &(x, y) in &self.places {
            // PDF counts upwards from the lower edge.
            let at = |px: f32, py: f32| ((x + px) * PT, (self.page.1 - y - py) * PT);
            let corner = at(0.0, self.cell.1);
            c.save_state();
            c.transform([self.cell.0 * PT, 0.0, 0.0, self.cell.1 * PT, corner.0, corner.1]);
            c.x_object(Name(b"Art")).restore_state();
            if self.line && self.cut.len() > 2 {
                c.set_line_width(0.35).set_stroke_rgb(0.55, 0.55, 0.55);
                for (i, p) in self.cut.iter().enumerate() {
                    let p = at(p.0, p.1);
                    if i == 0 { c.move_to(p.0, p.1) } else { c.line_to(p.0, p.1) };
                }
                c.close_and_stroke();
            }
        }
        pdf.stream(content, &c.finish());
        let mut i = pdf.document_info(info);
        i.producer(TextStr("Tabard"));
        i.title(TextStr(title));
        i.finish();
        pdf.finish()
    }
}

/// The design on a ground that reaches `border` pixels beyond it, and the outline of that ground.
fn cut_out(art: &Image, border: f32, cut: Cut, color: [u8; 3]) -> (Image, Vec<(f32, f32)>) {
    let (w, h) = (art.width as f32, art.height as f32);
    let pad = border + 2.0;
    let (fw, fh) = (w + 2.0 * pad, h + 2.0 * pad);
    let (size, points) = match cut {
        Cut::Square => {
            let s = fw.max(fh);
            let r = s * 0.04 + border * 0.5;
            ((s, s), rounded(s, r))
        }
        Cut::Round => {
            let s = 2.0 * (reach(art) + pad);
            let c = s / 2.0;
            let ring = (0..180).map(|i| (i as f32 / 180.0 * std::f32::consts::TAU).sin_cos());
            ((s, s), ring.map(|(a, b)| (c + (c - 1.0) * a, c + (c - 1.0) * b)).collect())
        }
        Cut::Shape => ((fw, fh), around(art, pad, border)),
    };
    let pts: Vec<(f64, f64)> = points.iter().map(|p| (p.0 as f64, p.1 as f64)).collect();
    let [r, g, b] = color;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {0} {1}\" width=\"{0}\" height=\"{1}\"><path d=\"{2}\" fill=\"rgb({r},{g},{b})\"/></svg>",
        size.0, size.1, svg::d(&geom::poly(&pts))
    );
    let (pw, ph) = (size.0.round() as u32, size.1.round() as u32);
    let mut out = crate::rasterize_fit(&svg, pw, ph).unwrap_or_else(|_| Image::new(pw, ph, [r, g, b, 255]));
    out.draw(art, (pw as i64 - art.width as i64) / 2, (ph as i64 - art.height as i64) / 2);
    (out, points)
}

/// Distance of the farthest visible pixel from the middle.
fn reach(art: &Image) -> f32 {
    let (cx, cy) = (art.width as f32 / 2.0, art.height as f32 / 2.0);
    let far = art.pixels().enumerate().filter(|(_, p)| p[3] > 128).map(|(i, _)| {
        let (x, y) = (i as u32 % art.width, i as u32 / art.width);
        (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy)
    });
    far.fold(1.0, f32::max)
}

fn rounded(s: f32, r: f32) -> Vec<(f32, f32)> {
    let corners = [(s - r, r, -90.0f32), (s - r, s - r, 0.0), (r, s - r, 90.0), (r, r, 180.0)];
    corners
        .iter()
        .flat_map(|&(x, y, from)| {
            (0..=8).map(move |i| {
                let (sin, cos) = (from + i as f32 * 90.0 / 8.0).to_radians().sin_cos();
                (x + r * cos, y + r * sin)
            })
        })
        .collect()
}

/// One smooth line around all parts of the picture, `border` pixels outside it. The points refer
/// to the picture with `pad` pixels added on every side.
fn around(art: &Image, pad: f32, border: f32) -> Vec<(f32, f32)> {
    // Cutting needs no more detail than this.
    let k = (420.0 / art.width.max(art.height) as f32).min(1.0);
    let small = Buf::from_image(art).resized((art.width as f32 * k) as usize, (art.height as f32 * k) as usize).alpha();
    let extra = (small.w.max(small.h) as f32 * 0.25).max(4.0);
    let m = (pad * k + extra).ceil();
    let (w, h) = (small.w + 2 * m as usize, small.h + 2 * m as usize);
    let d = small.map(|a| smooth(0.3, 0.7, a)).placed(w, h, m as i64, m as i64, 0.0).distance();
    let line = bridge(&d, border * k, extra);
    let shift = pad - m / k;
    line.points.iter().map(|p| (p.0 / k + shift, p.1 / k + shift)).collect()
}

/// Outline at distance `border` from everything where `d` is positive, spanning gaps between
/// separate parts such as a shield and its scroll.
pub(crate) fn bridge(d: &Field, border: f32, most: f32) -> Contour {
    let solid = d.v.iter().filter(|v| **v > 1.0).count();
    let mut reach = border.max(1.5);
    loop {
        // Grown by `reach`, then shrunk again to the border: narrow gaps stay closed.
        let grown = d.clone().map(|v| smooth(-0.5, 0.5, v + reach));
        let back = grown.distance().map(|v| v - (reach - border));
        let line = Contour::longest(&back, 0.0, 2.0);
        if let Some(line) = line {
            let inside = filled(&line, d.w, d.h);
            let held = d.v.iter().zip(&inside).filter(|(v, i)| **v > 1.0 && **i).count();
            if held * 1000 >= solid * 995 || reach > most {
                return line;
            }
        } else if reach > most {
            return Contour { points: vec![] };
        }
        reach *= 1.6;
    }
}

/// Which pixels lie inside a closed line.
pub(crate) fn filled(line: &Contour, w: usize, h: usize) -> Vec<bool> {
    let mut out = vec![false; w * h];
    let edges = || line.points.iter().zip(line.points.iter().cycle().skip(1));
    for (y, row) in out.chunks_exact_mut(w).enumerate() {
        let cy = y as f32 + 0.5;
        let mut cuts: Vec<f32> = edges()
            .filter(|(a, b)| (a.1 <= cy) != (b.1 <= cy))
            .map(|(a, b)| a.0 + (cy - a.1) / (b.1 - a.1) * (b.0 - a.0))
            .collect();
        cuts.sort_by(f32::total_cmp);
        for pair in cuts.chunks_exact(2) {
            let (from, to) = ((pair[0] + 0.5).max(0.0) as usize, (pair[1] + 0.5).max(0.0) as usize);
            row[from.min(w)..to.min(w)].fill(true);
        }
    }
    out
}

/// A thin grey line through `points`, given in units where the picture measures `size`.
fn outline(points: &[(f32, f32)], size: (f32, f32), px: (u32, u32)) -> Image {
    let pts: Vec<(f64, f64)> = points.iter().map(|p| (p.0 as f64, p.1 as f64)).collect();
    let width = size.0 / px.0.max(1) as f32;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {0} {1}\" width=\"{0}\" height=\"{1}\"><path d=\"{2}\" fill=\"none\" stroke=\"#8a8a8a\" stroke-width=\"{width}\" stroke-dasharray=\"{3} {4}\"/></svg>",
        size.0, size.1, svg::d(&geom::poly(&pts)), width * 4.0, width * 2.5
    );
    crate::rasterize_fit(&svg, px.0, px.1).unwrap_or_else(|_| Image::new(1, 1, [0; 4]))
}

#[derive(Clone, Debug, PartialEq)]
pub struct ContactOptions {
    /// Side of the square each picture is fitted into, in pixels.
    pub cell: u32,
    /// 0 = about as wide as high.
    pub columns: u32,
    pub background: [u8; 3],
    pub ink: [u8; 3],
    pub title: String,
    pub label_font: &'static str,
}

impl Default for ContactOptions {
    fn default() -> Self {
        ContactOptions { cell: 400, columns: 0, background: [0xf4, 0xee, 0xe2], ink: [0x2a, 0x21, 0x1b], title: String::new(), label_font: "marcellus" }
    }
}

/// Pictures with captions on one page.
pub fn contact_sheet(items: &[(String, Image)], o: &ContactOptions) -> Result<Image, String> {
    let n = items.len() as u32;
    if n == 0 {
        return Err("nothing to show".into());
    }
    let cell = o.cell.clamp(24, 2000);
    let columns = match o.columns {
        0 => (n as f32).sqrt().ceil() as u32,
        c => c,
    }
    .clamp(1, n);
    let gap = (cell / 14).max(6);
    let label = (cell / 11).clamp(12, 44);
    let title = if o.title.is_empty() { 0 } else { label * 3 };
    let (dx, dy) = (cell + gap, cell + gap + label);
    let (w, h) = (columns * dx + gap, n.div_ceil(columns) * dy + gap + title);
    if w.max(h) > crate::MAX_SIDE {
        return Err(format!("the sheet would measure {w} × {h} pixels; choose smaller pictures"));
    }
    let [r, g, b] = o.background;
    let mut page = Image::new(w, h, [r, g, b, 255]);
    if title > 0 {
        caption(&mut page, &o.title, o, (0, gap + label / 2, w, label * 2));
    }
    for (i, (name, img)) in items.iter().enumerate().map(|(i, v)| (i as u32, v)) {
        let (x, y) = (gap + i % columns * dx, gap + title + i / columns * dy);
        let k = (cell as f32 / img.width.max(img.height).max(1) as f32).min(1.0);
        let art = if k < 1.0 {
            Buf::from_image(img).resized((img.width as f32 * k) as usize, (img.height as f32 * k) as usize).to_image()
        } else {
            img.clone()
        };
        page.draw(&art, (x + (cell - art.width) / 2) as i64, (y + (cell - art.height) / 2) as i64);
        caption(&mut page, name, o, (x, y + cell + label / 6, cell, label));
    }
    Ok(page)
}

/// Writes a line centred in a box (x, y, w, h), set smaller if it is too long.
fn caption(page: &mut Image, line: &str, o: &ContactOptions, (x, y, w, h): (u32, u32, u32, u32)) {
    let doc = Document::default();
    let line: String = line.chars().take(120).collect();
    let set = |size: f64| text::outline(&doc, &line, o.label_font, size, 0.01);
    let (mut path, mut width) = set(h as f64 * 0.72);
    if width > w as f64 {
        (path, width) = set(h as f64 * 0.72 * w as f64 / width);
    }
    if width <= 0.0 {
        return;
    }
    let [r, g, b] = o.ink;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\"><path transform=\"translate({} {})\" d=\"{}\" fill=\"rgb({r},{g},{b})\"/></svg>",
        (w as f64 - width) / 2.0, h as f64 * 0.74, svg::d(&path)
    );
    if let Ok(img) = crate::rasterize_fit(&svg, w, h) {
        page.draw(&img, x as i64, y as i64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two separate discs, like a shield and a scroll below it.
    fn design() -> Image {
        let mut i = Image::new(200, 300, [0; 4]);
        for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
            let (x, y) = ((n % 200) as f32 - 100.0, (n / 200) as f32);
            if x.hypot(y - 110.0) < 90.0 || (x / 2.0).hypot(y - 250.0) < 25.0 {
                p.copy_from_slice(&[180, 20, 20, 255]);
            }
        }
        i
    }

    #[test]
    fn cut_encloses_every_part() {
        let (img, line) = cut_out(&design(), 8.0, Cut::Shape, [255; 3]);
        assert!(line.len() > 50);
        let inside = filled(&Contour { points: line }, img.width as usize, img.height as usize);
        let pad = (img.width as usize - 200) / 2;
        for (x, y) in [(100, 30), (100, 190), (60, 250), (140, 250)] {
            assert!(inside[(y + pad) * img.width as usize + x + pad], "{x} {y}");
        }
        assert!(!inside[0]);
        // White between the parts, clear at the corners.
        assert_eq!(img.pixel(100 + pad as i64, 215 + pad as i64), [255; 4]);
        assert_eq!(img.pixel(1, 1)[3], 0);
    }

    #[test]
    fn pages_hold_as_many_as_fit() {
        for cut in Cut::ALL.map(|c| c.0) {
            let s = StickerSheet::new(&design(), &StickerOptions { cut, ..Default::default() }).unwrap();
            assert!(s.count() >= 9, "{cut:?}: {}", s.count());
            for (x, y) in &s.places {
                assert!(*x >= 9.9 && *y >= 9.9 && x + s.cell.0 <= s.page.0 - 9.9 && y + s.cell.1 <= s.page.1 - 9.9);
            }
            let img = s.to_image(400);
            assert_eq!(img.width.max(img.height), 400);
            assert!(s.to_pdf("Test").starts_with(b"%PDF"));
        }
        assert!(StickerSheet::new(&design(), &StickerOptions { size: 900.0, ..Default::default() }).is_err());
        let odd = StickerOptions { page: (f32::NAN, -4.0), margin: f32::INFINITY, size: f32::NAN, border: 1e9, gap: -1.0, ..Default::default() };
        let _ = StickerSheet::new(&design(), &odd);
    }

    #[test]
    fn contact_sheets_have_room_for_all() {
        let items: Vec<_> = (0..5).map(|i| (format!("No {i}"), Image::new(30 + i, 20, [9, 9, 9, 255]))).collect();
        let p = contact_sheet(&items, &ContactOptions { cell: 40, title: "Five".into(), ..Default::default() }).unwrap();
        assert!(p.width > 3 * 40 && p.height > 2 * 40);
        assert!(contact_sheet(&[], &ContactOptions::default()).is_err());
        assert!(contact_sheet(&items, &ContactOptions { cell: 2000, columns: 20, ..Default::default() }).is_ok());
    }
}
