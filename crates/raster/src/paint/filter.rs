//! Filter effects.

use super::{nodes, Area, Canvas};
use filtra::cpu;
use filtra::types::{Input, Primitive};
use resvg::{tiny_skia, usvg};
use std::sync::{Mutex, PoisonError};
use tiny_skia::Transform;
use usvg::filter::Filter;

/// Whether anything of the filtered art shows, or shapes what does.
pub(super) fn reads_source(f: &Filter) -> bool {
    f.nodes().iter().any(|n| n.inputs.iter().any(|i| matches!(i, Input::SourceGraphic | Input::SourceAlpha)))
}

/// How many pixels away something can be that changes a pixel of the result. `None` if a part of
/// the result cannot be worked out by itself.
pub(super) fn reach(f: &Filter, t: Transform) -> Option<i32> {
    let (sx, sy) = t.get_scale();
    let k = sx.max(sy);
    // Beyond this a blur is fainter than one shade.
    let blur = |x: f32, y: f32| if x > 0.0 || y > 0.0 { 4.2 * k * x.max(y) + 4.0 } else { 0.0 };
    let mut far: Vec<f32> = vec![];
    for n in f.nodes() {
        let from = n.inputs.iter().map(|i| if let Input::Result(i) = i { far[*i] } else { 0.0 }).fold(0.0, f32::max);
        far.push(from + match &n.primitive {
            Primitive::GaussianBlur(b) => blur(b.std_dev_x, b.std_dev_y),
            Primitive::DropShadow(s) => blur(s.std_dev_x, s.std_dev_y) + k * s.dx.abs().max(s.dy.abs()) + 1.0,
            Primitive::Offset(o) => k * o.dx.abs().max(o.dy.abs()) + 1.0,
            Primitive::Morphology(m) => k * m.radius_x.max(m.radius_y).max(0.0) + 1.0,
            Primitive::DisplacementMap(d) => 0.5 * k * d.scale.abs() + 1.0,
            Primitive::DiffuseLighting(_) | Primitive::SpecularLighting(_) => 1.0,
            Primitive::ConvolveMatrix(c) => c.order_x.max(c.order_y) as f32,
            Primitive::Tile(_) | Primitive::Image(_) => return None,
            Primitive::Turbulence(t) if t.stitch_tiles => return None,
            _ => 0.0,
        });
    }
    far.last().map_or(Some(0), |r| (*r < 1e6).then_some(r.ceil() as i32))
}

/// Filters need a handful of buffers as big as the picture; new ones cost as much as filling them.
/// Drawing may be spread over threads that do not live long, so they are kept here.
static BUFFERS: Mutex<Vec<cpu::BufferPool>> = Mutex::new(vec![]);

fn with_buffers(pixels: usize, work: impl FnOnce(&mut cpu::BufferPool)) {
    let shelf = || BUFFERS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut pool = shelf().pop().unwrap_or_else(|| cpu::BufferPool::new(6));
    work(&mut pool);
    // Those for large exports are not kept.
    if pixels < 3_000_000 && shelf().len() < 8 {
        shelf().push(pool);
    }
}

pub(super) fn apply(f: &Filter, t: Transform, most: Area, layer: &mut Canvas) {
    let (sx, sy) = t.get_scale();
    let local = layer.local(t);
    let place = filtra::Transform::new(sx, sy, local.tx, local.ty);
    let (w, h) = (layer.area.width(), layer.area.height());
    with_buffers(layer.area.pixels(), |pool| {
        filtra::apply(f, cpu::PixmapMut::from_data(layer.pix.data_mut(), w, h), pool, place, |root, part, r, data| {
            // Places the content at the corner of its part of the filter.
            let area = Area { x0: r.x0, y0: r.y0, x1: r.x1, y1: r.y1 };
            let Some(mut art) = Canvas::new(area) else { return };
            let t = Transform::from_row(sx, 0.0, 0.0, sy, part.x * sx + local.tx, part.y * sy + local.ty);
            nodes(root, t, most, &mut art);
            data.copy_from_slice(art.pix.data());
        })
    });
}
