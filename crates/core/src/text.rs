//! Text set as outlines, so exported files need no fonts.

use crate::geom::Geom;
use crate::model::{Document, TextItem};
use crate::render::{corners, Ctx};
use crate::util::Info;
use kurbo::{BezPath, Point, Rect};

pub const FONTS: &[Info] = &[];
pub const PATHS: &[Info] = &[Info::new("straight", "Straight", "Path")];

/// Text converted to outlines in field coordinates.
pub struct TextArt {
    pub path: BezPath,
    pub quad: [Point; 4],
}

/// Outline of a single line of text with its baseline starting at the origin, `size` = em size in
/// user units, and its advance width.
pub fn outline(_doc: &Document, _text: &str, _font: &str, _size: f64, _tracking: f64) -> (BezPath, f64) {
    (BezPath::new(), 0.0)
}

pub fn layout(_doc: &Document, _t: &TextItem, _geom: &Geom) -> TextArt {
    TextArt { path: BezPath::new(), quad: corners(Rect::ZERO) }
}

pub fn draw(_ctx: &mut Ctx, _t: &TextItem, _art: &TextArt, _geom: &Geom) -> String {
    String::new()
}
