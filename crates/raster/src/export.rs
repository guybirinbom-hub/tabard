//! What of a design to draw and which kind of file to write, shared by the app and the
//! command line.

use serde::{Deserialize, Serialize};
use crate::{rasterize, to_icns, to_ico, to_pdf, Image, JpegOptions, PdfOptions, PngOptions, Svg};
use tabard_core::{render, shapes, svg, util, Document, Fill, Ink, RenderOptions, RenderOutput, Rgb};

/// Page behind the design.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Page {
    #[default]
    AsDesigned,
    Clear,
    Color([u8; 3]),
}

/// Changes to a design on its way out; the design itself is left alone.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// Style id instead of the design's own.
    pub style: Option<String>,
    /// Plain colours: no light, texture or relief.
    pub flat: bool,
    pub externals: bool,
    pub frame: bool,
    pub page: Page,
    /// Fraction of the design's longer side.
    pub margin: Option<f64>,
}

impl Default for Look {
    fn default() -> Self {
        Look { style: None, flat: false, externals: true, frame: true, page: Page::AsDesigned, margin: None }
    }
}

impl Look {
    /// The design cut out along its edge, as scenes, stickers and icons need it.
    pub fn cut_out() -> Look {
        Look { page: Page::Clear, margin: Some(0.0), ..Default::default() }
    }

    /// The design as it goes into a scene of [`crate::MOCKUPS`].
    pub fn for_mockup(kind: &str, doc: &Document) -> Look {
        let flat = crate::mockup::controls(kind).prefers_flat;
        // Painted boards and mugs do not have the folds that the usual style gives to flags.
        let folds = is_cloth(doc) && doc.style.kind == "armorial" && kind != "framed_print";
        Look { flat: flat || folds, ..Look::cut_out() }
    }

    /// What the options of this look would change in a design: frame, externals, light.
    pub fn choices(doc: &Document) -> (bool, bool, bool) {
        let usual = Look::default().svg(doc);
        let differs = |l: Look| l.svg(doc) != usual;
        let flat = Look { flat: true, ..Default::default() };
        (
            differs(Look { frame: false, ..Default::default() }),
            differs(Look { externals: false, ..Default::default() }),
            differs(flat),
        )
    }

    pub fn dress(&self, doc: &Document) -> Document {
        let mut d = doc.clone();
        let s = &mut d.style;
        if let Some(kind) = &self.style {
            s.kind = kind.clone();
        }
        if self.flat {
            s.kind = "flat".into();
            s.shading = "none".into();
            s.texture = "none".into();
            s.shadow = 0.0;
        }
        if !self.frame {
            s.frame = "none".into();
        }
        if let Some(m) = self.margin {
            d.background.margin = m.clamp(0.0, 1.0);
        }
        if let Page::Color([r, g, b]) = self.page {
            d.background.fill = Some(Fill::from(Ink::Custom(Rgb(r, g, b))));
        }
        d
    }

    /// Markup for any size.
    pub fn svg(&self, doc: &Document) -> String {
        self.svg_at(doc, 0)
    }

    /// The design as a picture whose longer side is `size` pixels.
    pub fn draw(&self, doc: &Document, size: u32) -> Result<Image, String> {
        rasterize(&self.svg_at(doc, size), size)
    }

    /// Markup for a picture whose longer side is `pixels`: hatching, stitches and other fine work
    /// are made for that size. 0 if it is not known.
    pub fn svg_at(&self, doc: &Document, pixels: u32) -> String {
        let out = self.render(doc, pixels);
        let Page::Color([r, g, b]) = self.page else { return out.svg };
        // Some styles bring their own page, so the colour asked for goes in by hand.
        let v = out.view;
        let page = format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
            svg::num(v.x0), svg::num(v.y0), svg::num(v.width()), svg::num(v.height()), Rgb(r, g, b).css()
        );
        out.svg.replacen("</title>", &format!("</title>{page}"), 1)
    }

    fn render(&self, doc: &Document, pixels: u32) -> RenderOutput {
        let opts = RenderOptions { externals: self.externals, background: self.page == Page::AsDesigned, pixels, ..Default::default() };
        render(&self.dress(doc), &opts)
    }
}

/// Flags, banners and pennants.
pub fn is_cloth(doc: &Document) -> bool {
    let group = util::find(shapes::ALL, &doc.shape.kind).map_or("", |i| i.group).to_lowercase();
    ["flag", "banner", "pennant", "pennon"].iter().any(|w| group.contains(w))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    Png,
    Jpeg,
    Webp,
    Svg,
    Pdf,
    Ico,
    Icns,
    Gif,
    Tabard,
}

impl Format {
    /// Format and file extensions, the usual one first.
    pub const ALL: [(Format, &'static [&'static str]); 9] = [
        (Format::Png, &["png"]),
        (Format::Jpeg, &["jpg", "jpeg"]),
        (Format::Webp, &["webp"]),
        (Format::Svg, &["svg"]),
        (Format::Pdf, &["pdf"]),
        (Format::Ico, &["ico"]),
        (Format::Icns, &["icns"]),
        (Format::Gif, &["gif"]),
        (Format::Tabard, &["tabard", "json"]),
    ];

    pub fn extension(self) -> &'static str {
        Format::ALL.iter().find(|f| f.0 == self).map_or("png", |f| f.1[0])
    }

    /// From a file name or a bare extension.
    pub fn of(name: &str) -> Option<Format> {
        let ext = name.rsplit('.').next()?.to_lowercase();
        Format::ALL.iter().find(|f| f.1.contains(&ext.as_str())).map(|f| f.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileOptions {
    pub look: Look,
    /// Longer side in pixels, for pictures.
    pub size: u32,
    /// Printing resolution noted in the file.
    pub dpi: Option<f64>,
    /// JPEG, 1 to 100.
    pub quality: u8,
    pub pdf: PdfOptions,
}

impl Default for FileOptions {
    fn default() -> Self {
        FileOptions { look: Look::default(), size: 2048, dpi: None, quality: 92, pdf: PdfOptions::default() }
    }
}

/// The design as a file. Animation has its own function, [`crate::to_gif`].
pub fn encode(doc: &Document, format: Format, o: &FileOptions) -> Result<Vec<u8>, String> {
    let svg = || o.look.svg(doc);
    let picture = || o.look.draw(doc, o.size);
    // The largest pictures in these are the ones worth the finest work.
    let icon = || Svg::parse(&o.look.svg_at(doc, 256));
    match format {
        Format::Tabard => Ok(doc.to_json().into_bytes()),
        Format::Svg => Ok(svg().into_bytes()),
        Format::Png => Ok(picture()?.to_png_with(&PngOptions { dpi: o.dpi, small: true })),
        Format::Jpeg => picture()?.to_jpeg(&JpegOptions { quality: o.quality, dpi: o.dpi, ..Default::default() }),
        Format::Webp => picture()?.to_webp(),
        Format::Pdf => to_pdf(&o.look.svg_at(doc, pdf_pixels(doc, o)), &PdfOptions { title: doc.name.clone(), ..o.pdf.clone() }),
        Format::Ico => to_ico(&icon()?),
        Format::Icns => to_icns(&icon()?),
        Format::Gif => Err("an animated GIF needs frames; use the waving flag".into()),
    }
}

/// Longer side in pixels of what a PDF contains as pictures.
fn pdf_pixels(doc: &Document, o: &FileOptions) -> u32 {
    let v = o.look.render(doc, 0).view;
    let (_, (w, h)) = o.pdf.layout(v.width() as f32, v.height() as f32);
    (w.max(h) / 25.4 * o.pdf.dpi) as u32
}

/// Ids of all charges a design uses, on the field and around it.
pub fn charges_used(doc: &Document) -> Vec<&str> {
    let mut ids: Vec<&str> = vec![];
    collect_charges(&doc.coat, &mut ids);
    let a = &doc.achievement;
    let figures = [
        a.crest.as_ref().map(|c| &c.figure),
        a.supporters.as_ref().and_then(|s| s.dexter.as_ref()),
        a.supporters.as_ref().and_then(|s| s.sinister.as_ref()),
        a.behind.as_ref().map(|b| &b.figure),
    ];
    ids.extend(figures.into_iter().flatten().map(|f| f.charge.as_str()));
    ids.extend(a.collar.as_ref().map(|c| c.badge.as_str()));
    ids.retain(|i| !i.is_empty());
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn collect_charges<'a>(coat: &'a tabard_core::Coat, ids: &mut Vec<&'a str>) {
    for p in &coat.parts {
        if let Some(c) = &p.coat {
            collect_charges(c, ids);
        }
    }
    for l in coat.layers.iter().filter(|l| l.visible) {
        match &l.kind {
            tabard_core::LayerKind::Charges(g) => ids.push(&g.charge),
            tabard_core::LayerKind::Inset(i) => collect_charges(&i.coat, ids),
            _ => {}
        }
    }
}

/// Names of charges whose licence does not allow commercial use.
pub fn non_commercial(doc: &Document) -> Vec<&'static str> {
    charges_used(doc).into_iter().filter_map(tabard_core::charges::get).filter(|c| !c.commercial).map(|c| c.name.as_str()).collect()
}

/// Text file naming the artists of the artwork in a design; `None` when all of it is Tabard's own.
pub fn credits(docs: &[&Document]) -> Option<String> {
    let mut ids: Vec<&str> = docs.iter().flat_map(|d| charges_used(d)).collect();
    ids.sort_unstable();
    ids.dedup();
    let lines = tabard_core::charges::credits(ids);
    if lines.is_empty() {
        return None;
    }
    let name = docs.first().map_or("", |d| d.name.as_str());
    let mut out = format!("Artwork used in {name}\n\n{}\n", lines.join("\n"));
    let barred: Vec<&str> = docs.iter().flat_map(|d| non_commercial(d)).collect();
    if !barred.is_empty() {
        out.push_str("\nArtwork whose licence says NC may not be used commercially.\n");
    }
    Some(out)
}
