//! Ordinaries and subordinaries: chief, pale, bend, cross, bordure, canton, Nordic cross…

use crate::geom::Geom;
use crate::model::{Fill, Ordinary};
use crate::render::Ctx;
use crate::svg::path_stroked;
use crate::util::Info;
use kurbo::{BezPath, Rect, Shape as _};

pub const ALL: &[Info] = &[
    Info::new("fess", "Fess", "Ordinaries"),
    Info::new("pale", "Pale", "Ordinaries"),
];

/// Outline of everything the ordinary covers, for hit testing. May extend past the field.
pub fn outline(o: &Ordinary, geom: &Geom) -> BezPath {
    let ov = geom.over();
    let t = geom.unit / 3.0 * o.size;
    let c = geom.center;
    match o.kind.as_str() {
        "pale" => Rect::new(c.x - t / 2.0, ov.y0, c.x + t / 2.0, ov.y1).to_path(0.1),
        _ => Rect::new(ov.x0, c.y - t / 2.0, ov.x1, c.y + t / 2.0).to_path(0.1),
    }
}

/// Draws the ordinary with `fill` (which replaces `o.fill` when counterchanged).
pub fn draw(ctx: &mut Ctx, o: &Ordinary, fill: &Fill, geom: &Geom) -> String {
    let paint = ctx.paint(fill, geom.unit);
    let (c, w) = ctx.line();
    path_stroked(&outline(o, geom), &paint, c, w)
}
