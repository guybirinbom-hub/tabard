//! Vector PDF. Parts that use filters (relief, grain) become high-resolution pictures inside it.

use crate::Svg;
use svg2pdf::usvg;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PageSize {
    /// As large as the design at [`PdfOptions::width_mm`].
    #[default]
    Design,
    A3,
    A4,
    A5,
    Letter,
    Legal,
    Tabloid,
    /// Width and height in millimetres.
    Custom(f32, f32),
}

impl PageSize {
    /// Choices for a picker; `Custom` is left out.
    pub const ALL: [(PageSize, &'static str); 7] = [
        (PageSize::Design, "Fit the design"),
        (PageSize::A5, "A5"),
        (PageSize::A4, "A4"),
        (PageSize::A3, "A3"),
        (PageSize::Letter, "US Letter"),
        (PageSize::Legal, "US Legal"),
        (PageSize::Tabloid, "US Tabloid"),
    ];

    fn mm(self) -> Option<(f32, f32)> {
        Some(match self {
            PageSize::Design => return None,
            PageSize::A3 => (297.0, 420.0),
            PageSize::A4 => (210.0, 297.0),
            PageSize::A5 => (148.0, 210.0),
            PageSize::Letter => (215.9, 279.4),
            PageSize::Legal => (215.9, 355.6),
            PageSize::Tabloid => (279.4, 431.8),
            PageSize::Custom(w, h) => (w, h),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PdfOptions {
    pub page: PageSize,
    /// Turn the page to match the design. With `false` the page is always upright.
    pub auto_rotate: bool,
    /// White space around the design.
    pub margin_mm: f32,
    /// Width of the design when the page fits the design.
    pub width_mm: f32,
    /// Resolution of parts that cannot stay vectors.
    pub dpi: f32,
    /// Page colour; `None` leaves the paper blank.
    pub background: Option<[u8; 3]>,
    pub title: String,
}

impl Default for PdfOptions {
    fn default() -> Self {
        PdfOptions { page: PageSize::Design, auto_rotate: true, margin_mm: 0.0, width_mm: 200.0, dpi: 300.0, background: None, title: String::new() }
    }
}

const POINTS_PER_MM: f32 = 72.0 / 25.4;

/// Finite value within limits; NaN gives `lo`.
fn clean(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_nan() { lo } else { v.clamp(lo, hi) }
}

pub fn to_pdf(svg: &str, o: &PdfOptions) -> Result<Vec<u8>, String> {
    use pdf_writer::{Finish, Name, Pdf, Rect, Ref, TextStr};
    // Checks the input with the same parser as every other export.
    Svg::parse(svg)?;
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let (sw, sh) = (tree.size().width(), tree.size().height());

    // PDF pages may not exceed 200 inches.
    let (page_w, page_h) = match o.page.mm() {
        Some((w, h)) => {
            let (w, h) = (clean(w, 10.0, 5000.0), clean(h, 10.0, 5000.0));
            if o.auto_rotate && (sw > sh) != (w > h) { (h, w) } else { (w, h) }
        }
        None => {
            let w = clean(o.width_mm, 5.0, 4000.0);
            let m = clean(o.margin_mm, 0.0, 450.0) * 2.0;
            let k = (4000.0 / (w * sh / sw)).min(1.0);
            (w * k + m, w * k * sh / sw + m)
        }
    };
    let margin = clean(o.margin_mm, 0.0, page_w.min(page_h) * 0.45);
    let k = ((page_w - 2.0 * margin) / sw).min((page_h - 2.0 * margin) / sh);
    let (w, h) = (sw * k, sh * k);

    // Pixels per user unit, bounded so that filters on huge sheets stay affordable.
    let scale = (clean(o.dpi, 36.0, 1200.0) / 25.4 * k).min(5000.0 / sw.max(sh));
    let conversion = svg2pdf::ConversionOptions { compress: true, raster_scale: scale, embed_text: false, pdfa: false };
    let (chunk, art) = svg2pdf::to_chunk(&tree, conversion).map_err(|e| format!("{e:?}"))?;

    let mut next = Ref::new(1);
    let (catalog, pages, page, content, info) = (next.bump(), next.bump(), next.bump(), next.bump(), next.bump());
    let mut ids = std::collections::HashMap::new();
    let chunk = chunk.renumber(|r| *ids.entry(r).or_insert_with(|| next.bump()));
    let art = *ids.get(&art).ok_or("the design is empty")?;

    let pt = |mm: f32| mm * POINTS_PER_MM;
    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(pages);
    pdf.pages(pages).kids([page]).count(1);
    let mut p = pdf.page(page);
    p.parent(pages).media_box(Rect::new(0.0, 0.0, pt(page_w), pt(page_h))).contents(content);
    p.resources().x_objects().pair(Name(b"Art"), art);
    p.finish();
    let mut c = pdf_writer::Content::new();
    if let Some(bg) = o.background {
        let [r, g, b] = bg.map(|v| v as f32 / 255.0);
        c.set_fill_rgb(r, g, b).rect(0.0, 0.0, pt(page_w), pt(page_h)).fill_nonzero();
    }
    c.save_state();
    c.transform([pt(w), 0.0, 0.0, pt(h), pt((page_w - w) / 2.0), pt((page_h - h) / 2.0)]);
    c.x_object(Name(b"Art")).restore_state();
    pdf.stream(content, &c.finish());
    let mut i = pdf.document_info(info);
    i.producer(TextStr("Tabard"));
    if !o.title.is_empty() {
        i.title(TextStr(&o.title));
    }
    i.finish();
    pdf.extend(&chunk);
    Ok(pdf.finish())
}
