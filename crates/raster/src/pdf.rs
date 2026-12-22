//! Vector PDF. Parts that use filters (relief, grain) become high-resolution pictures inside it.

use base64::Engine;
use serde::{Deserialize, Serialize};
use crate::Svg;
use svg2pdf::usvg;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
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

impl PdfOptions {
    /// Page and design size in millimetres for a design of any proportions. The design sits in the
    /// middle.
    pub fn layout(&self, design_w: f32, design_h: f32) -> ((f32, f32), (f32, f32)) {
        let ratio = design_h / design_w;
        // PDF pages may not exceed 200 inches.
        let (page_w, page_h) = match self.page.mm() {
            Some((w, h)) => {
                let (w, h) = (clean(w, 10.0, 5000.0), clean(h, 10.0, 5000.0));
                if self.auto_rotate && (ratio < 1.0) != (w > h) { (h, w) } else { (w, h) }
            }
            None => {
                let w = clean(self.width_mm, 5.0, 4000.0);
                let m = clean(self.margin_mm, 0.0, 450.0) * 2.0;
                let k = (4000.0 / (w * ratio)).min(1.0);
                (w * k + m, w * k * ratio + m)
            }
        };
        let margin = clean(self.margin_mm, 0.0, page_w.min(page_h) * 0.45);
        let w = (page_w - 2.0 * margin).min((page_h - 2.0 * margin) / ratio);
        ((page_w, page_h), (w, w * ratio))
    }
}

const POINTS_PER_MM: f32 = 72.0 / 25.4;

/// Finite value within limits; NaN gives `lo`.
fn clean(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_nan() { lo } else { v.clamp(lo, hi) }
}

const SVG: &str = "http://www.w3.org/2000/svg";

/// The same drawing, written so that it converts well:
/// - Patterns become one tile that covers the page. PDF viewers smooth the edges of each repeat,
///   so white hairlines would show between tiles. What lies under a filter becomes a picture
///   anyway, and there the small tile is much faster.
/// - Blend modes move to a group of their own, as [`pictured`] cannot keep them otherwise.
fn prepared(svg: &str, tree: &usvg::Tree) -> Option<String> {
    let doc = usvg::roxmltree::Document::parse(svg).ok()?;
    let root = doc.root_element();
    let view: Vec<f32> = root.attribute("viewBox").unwrap_or("").split([' ', ',']).filter_map(|v| v.parse().ok()).collect();
    let view = match view[..] {
        [x, y, w, h] => usvg::Rect::from_xywh(x, y, w, h)?,
        _ => usvg::Rect::from_xywh(0.0, 0.0, tree.size().width(), tree.size().height())?,
    };
    let filtered = |n: &usvg::roxmltree::Node| n.ancestors().any(|a| a.has_attribute("filter"));
    let mut vector_paints = std::collections::HashSet::new();
    for node in doc.descendants().filter(|n| n.is_element() && !filtered(n)) {
        let paints = ["fill", "stroke"].into_iter().filter_map(|a| node.attribute(a));
        vector_paints.extend(paints.filter_map(|p| p.strip_prefix("url(#")?.strip_suffix(')')));
    }
    let mut edits: Vec<(std::ops::Range<usize>, String)> = vec![];
    for node in doc.descendants().filter(|n| n.is_element()) {
        let in_pattern = node.ancestors().skip(1).any(|n| n.has_tag_name((SVG, "pattern")));
        if in_pattern {
            continue;
        }
        if node.has_tag_name((SVG, "pattern")) && node.attribute("patternUnits") == Some("userSpaceOnUse") && !node.has_attribute("viewBox") {
            if !node.attribute("id").is_some_and(|id| vector_paints.contains(id)) {
                continue;
            }
            let known = tree.patterns().iter().find(|p| Some(p.id()) == node.attribute("id"));
            edits.extend(known.and_then(|p| wide_tile(svg, &node, p, view)).map(|t| (node.range(), t)));
        } else if let Some(style) = node.attribute_node("style").filter(|s| node.has_attribute("filter") && s.value().contains("mix-blend-mode")) {
            let (at, value) = (node.range(), style.value());
            let mode = value.split(';').find(|p| p.trim_start().starts_with("mix-blend-mode"))?;
            edits.push((at.start..at.start, format!("<g style=\"{mode}\">")));
            edits.push((style.range_value(), value.replace(mode, "mix-blend-mode:normal")));
            edits.push((at.end..at.end, "</g>".into()));
        }
    }
    // Back to front, so that earlier positions stay valid.
    edits.sort_by_key(|(at, _)| at.start);
    let mut out = svg.to_string();
    for (at, text) in edits.iter().rev() {
        out.replace_range(at.clone(), text);
    }
    Some(out)
}

/// The drawing with everything that has a filter replaced by pictures of `scale` pixels per unit.
fn pictured(svg: &str, scale: f32) -> Result<String, String> {
    use usvg::roxmltree::{Document, Node};
    const HIDDEN: [&str; 6] = ["defs", "pattern", "clipPath", "mask", "symbol", "marker"];
    let doc = Document::parse(svg).map_err(|e| e.to_string())?;
    let is_filtered = |n: &Node| n.has_attribute("filter");
    let outermost = |n: &Node| is_filtered(n) && !n.ancestors().skip(1).any(|a| is_filtered(&a) || HIDDEN.contains(&a.tag_name().name()));
    // Neighbours share a picture.
    let mut runs: Vec<std::ops::Range<usize>> = vec![];
    for at in doc.descendants().filter(outermost).map(|n| n.range()) {
        match runs.last_mut() {
            Some(last) if svg[last.end..at.start].trim().is_empty() => last.end = at.end,
            _ => runs.push(at),
        }
    }
    let id = |n: usize| format!("tabard-picture-{n}");
    let replaced = |with: &mut dyn FnMut(usize, &str) -> Result<String, String>| -> Result<String, String> {
        let (mut out, mut done) = (String::with_capacity(svg.len()), 0);
        for (n, at) in runs.iter().enumerate() {
            out += &svg[done..at.start];
            out += &with(n, &svg[at.clone()])?;
            done = at.end;
        }
        Ok(out + &svg[done..])
    };
    let marked = Svg::parse(&replaced(&mut |n, inner| Ok(format!("<g id=\"{}\">{inner}</g>", id(n))))?)?;
    replaced(&mut |n, _| {
        let Some((img, (x, y), [a, b, c, d, e, f])) = marked.draw_group(&id(n), scale)? else { return Ok(String::new()) };
        let data = base64::engine::general_purpose::STANDARD.encode(img.to_png());
        let on_page = |px: u32| px as f32 / scale;
        Ok(format!(
            "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" transform=\"matrix({a} {b} {c} {d} {e} {f})\" href=\"data:image/png;base64,{data}\"/>",
            on_page(x), on_page(y), on_page(img.width), on_page(img.height)
        ))
    })
}

/// The pattern element with its tile repeated often enough to cover `view`.
fn wide_tile(svg: &str, node: &usvg::roxmltree::Node, p: &usvg::Pattern, view: usvg::Rect) -> Option<String> {
    const MOST: f32 = 4000.0;
    let (t, tile) = (p.transform(), p.rect());
    let (w, h, id) = (tile.width(), tile.height(), p.id());
    let area = view.transform(t.invert()?)?;
    let shapes: Vec<_> = node.children().filter(|c| c.is_element()).collect();
    // Tile numbers, one spare all round.
    let span = |from: f32, to: f32, size: f32| ((from / size).floor() - 1.0, (to / size).ceil() + 1.0);
    let (x0, x1) = span(area.left() - tile.x(), area.right() - tile.x(), w);
    let (y0, y1) = span(area.top() - tile.y(), area.bottom() - tile.y(), h);
    let (nx, ny) = (x1 - x0, y1 - y0);
    if nx * ny * shapes.len() as f32 > MOST || shapes.is_empty() {
        return None;
    }
    // svg2pdf cuts off tiles that start anywhere but at zero, so the transform carries the offset.
    let t = t.pre_translate(tile.x() + x0 * w, tile.y() + y0 * h);
    let mut out = format!(
        "<pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\" width=\"{}\" height=\"{}\" patternTransform=\"matrix({} {} {} {} {} {})\">",
        nx * w, ny * h, t.sx, t.ky, t.kx, t.sy, t.tx, t.ty
    );
    // Shape by shape, because the ground of one tile must not cover its neighbour's figure.
    for (n, shape) in shapes.iter().enumerate() {
        let solid = !svg[shape.range()].contains("opacity");
        // Solid grounds may overlap widely; anything else just enough to hide the joint.
        let o = if n == 0 && solid { w.min(h) * 0.25 } else { 0.004 * w.min(h) };
        out += &format!(
            "<defs><g id=\"{id}-s{n}\">{}</g><clipPath id=\"{id}-c{n}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath></defs>",
            &svg[shape.range()], tile.x() - o, tile.y() - o, w + 2.0 * o, h + 2.0 * o
        );
        for j in 0..ny as i32 {
            for i in 0..nx as i32 {
                let (x, y) = (i as f32 * w - tile.x(), j as f32 * h - tile.y());
                out += &format!("<g transform=\"translate({x} {y})\" clip-path=\"url(#{id}-c{n})\"><use href=\"#{id}-s{n}\"/></g>");
            }
        }
    }
    Some(out + "</pattern>")
}

pub fn to_pdf(svg: &str, o: &PdfOptions) -> Result<Vec<u8>, String> {
    use pdf_writer::{Finish, Name, Pdf, Rect, Ref, TextStr};
    let parse = |svg: &str| usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|e| e.to_string());
    let tree = parse(svg)?;
    let (sw, sh) = (tree.size().width(), tree.size().height());

    let ((page_w, page_h), (w, h)) = o.layout(sw, sh);
    let k = w / sw;

    // Pixels per user unit, bounded so that filters on huge sheets stay affordable.
    let scale = (clean(o.dpi, 36.0, 1200.0) / 25.4 * k).min(5000.0 / sw.max(sh));
    let svg = prepared(svg, &tree).unwrap_or_else(|| svg.into());
    let tree = parse(&pictured(&svg, scale)?)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepares_patterns_and_blends() {
        let svg = format!(
            "<svg xmlns='{SVG}' viewBox='0 0 100 50'><filter id='f'><feGaussianBlur stdDeviation='1'/></filter>\
             <pattern id='p' width='10' height='10' patternUnits='userSpaceOnUse' patternTransform='rotate(30)'><rect width='10' height='10'/><circle r='4' fill='red'/></pattern>\
             <rect width='100' height='50' fill='url(#p)'/><g filter='url(#f)' style='mix-blend-mode:screen;opacity:.5'><rect width='9' height='9'/></g></svg>"
        );
        let parse = |s: &str| usvg::Tree::from_str(s, &usvg::Options::default()).unwrap();
        let out = prepared(&svg, &parse(&svg)).unwrap();
        assert!(out.contains("<g style=\"mix-blend-mode:screen\"><g filter='url(#f)' style='mix-blend-mode:normal;opacity:.5'>"));
        let tree = parse(&out);
        let wide = &tree.patterns()[0];
        assert!(wide.rect().width() >= 120.0);
        // svg2pdf loses the part of a tile that lies before zero.
        assert_eq!((wide.rect().x(), wide.rect().y()), (0.0, 0.0));
        assert!(wide.transform().tx < 0.0 || wide.transform().ty < 0.0);
        // Under a filter it becomes part of a picture, and the small tile will do.
        let covered = svg.replace("height='50' fill='url(#p)'", "height='50' filter='url(#f)' fill='url(#p)'");
        assert!(!prepared(&covered, &parse(&covered)).unwrap().contains("clipPath"));
        // Too many tiles to repeat: the pattern stays as it was.
        let fine = svg.replace("width='10' height='10' patternUnits", "width='.1' height='.1' patternUnits");
        assert!(!prepared(&fine, &parse(&fine)).unwrap().contains("clipPath"));
    }

    #[test]
    fn filtered_parts_become_pictures() {
        let svg = format!(
            "<svg xmlns='{SVG}' viewBox='0 0 100 50'><defs><filter id='f'><feOffset dx='1'/></filter></defs>\
             <g transform='translate(10 0)'><g filter='url(#f)'><rect x='5' y='10' width='20' height='20' fill='red'/></g>\n<rect filter='url(#f)' x='40' y='10' width='500' height='20'/>\
             <path d='M0 0h5v5z'/><g filter='url(#f)'><rect x='900' width='9' height='9'/></g></g></svg>"
        );
        let out = pictured(&svg, 2.0).unwrap();
        // Neighbours share one, cut to the page; the last is out of sight.
        assert_eq!(out.matches("<image").count(), 1);
        assert!(!out.contains("url(#f)") && out.contains("<path"));
        let dots = |svg: &str| Svg::parse(svg).unwrap().draw(100).unwrap();
        assert!(dots(&out).rgba.iter().zip(&dots(&svg).rgba).all(|(a, b)| a.abs_diff(*b) < 40));
    }
}
