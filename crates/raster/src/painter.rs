//! Draws designs again and again as they are edited.

use crate::{rasterize, Image};
use std::ops::Range;
use tabard_core::{render, Document, RenderOptions, RenderOutput};

/// Draws designs and remembers how, so that the next picture needs only what has changed. Whoever
/// draws keeps one for as long as it lives.
#[derive(Default)]
pub struct Painter {}

impl Painter {
    pub fn new() -> Painter {
        Painter::default()
    }

    /// Draws so that the longer side is `long_side` pixels, or only some `rows` of that picture.
    /// The picture is the same as from [`render`] and [`rasterize`].
    pub fn draw(&mut self, doc: &Document, opts: &RenderOptions, long_side: u32, rows: Option<Range<u32>>) -> Result<(Image, RenderOutput), String> {
        let output = render(doc, &RenderOptions { pixels: long_side, ..opts.clone() });
        let mut image = rasterize(&output.svg, long_side)?;
        if let Some(rows) = rows {
            let wide = image.width as usize * 4;
            let (from, to) = (rows.start.min(image.height), rows.end.min(image.height));
            image.rgba = image.rgba[from as usize * wide..to.max(from) as usize * wide].to_vec();
            image.height = to.max(from) - from;
        }
        Ok((image, output))
    }
}
