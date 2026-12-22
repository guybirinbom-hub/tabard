//! Where the coat being worked on lies in the document.

use super::layer_box;
use crate::app::App;
use crate::several::coat_geom;
use tabard_core::kurbo::{Affine, Point, Rect};
use tabard_core::{shapes, CoatStep, Geom, LayerKind};

/// The box of a field in axes of its own, and the way from there to the document.
#[derive(Clone, Copy)]
pub struct Frame {
    pub field: Rect,
    pub to_doc: Affine,
}

impl Frame {
    /// From the coordinates of the coat's outline to the axes of this frame.
    pub fn from_geom(&self, g: &Geom) -> Affine {
        stretch(g.rect, self.field)
    }

    /// Position in fractions of the field.
    pub fn share(&self, doc: Point) -> (f64, f64) {
        let p = self.to_doc.inverse() * doc;
        ((p.x - self.field.x0) / self.field.width().max(1e-6), (p.y - self.field.y0) / self.field.height().max(1e-6))
    }
}

fn stretch(from: Rect, to: Rect) -> Affine {
    Affine::translate(to.origin().to_vec2())
        * Affine::scale_non_uniform(to.width() / from.width().max(1e-6), to.height() / from.height().max(1e-6))
        * Affine::translate(-from.origin().to_vec2())
}

/// Frame of the coat at `path`; `None` while the picture does not show it yet.
pub fn of(app: &App, path: &[CoatStep]) -> Option<Frame> {
    let geom = coat_geom(&app.studio.doc, path);
    let inset = path.iter().rev().find_map(|s| match s {
        CoatStep::Inset(id) => Some(*id),
        CoatStep::Part(_) => None,
    });
    let Some(id) = inset else { return Some(Frame { field: geom.rect, to_doc: Affine::IDENTITY }) };
    let b = layer_box(app, id)?;
    let (_, layer) = app.studio.doc.find_layer(id)?;
    let LayerKind::Inset(i) = &layer.kind else { return None };
    // The outline's own size is kept as the unit, so that lengths mean the same as in a main field.
    let own = shapes::geom(&i.shape).rect;
    let [o, x, _, y] = b.quad;
    let (u, v) = ((x - o) / own.width().max(1e-6), (y - o) / own.height().max(1e-6));
    let to_doc = Affine::new([u.x, u.y, v.x, v.y, o.x, o.y]) * Affine::translate(-own.origin().to_vec2());
    Some(Frame { field: geom.rect, to_doc })
}

pub fn active(app: &App) -> Option<Frame> {
    of(app, &app.studio.path)
}
