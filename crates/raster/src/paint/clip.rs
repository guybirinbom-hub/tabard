//! Clip paths and masks.

use super::cover::{self, Cover};
use super::{both, cut, nodes, rule, Area, Canvas};
use resvg::{tiny_skia, usvg};
use tiny_skia::{Mask, Transform};

/// Cuts a layer to a clip path.
pub(super) fn apply(clip: &usvg::ClipPath, t: Transform, layer: &mut Canvas) {
    let m = outline(clip, t, layer.area);
    cut(layer.pix.data_mut(), &m.data);
}

/// How much of every pixel of an area is inside a clip path.
fn outline(clip: &usvg::ClipPath, t: Transform, area: Area) -> Cover {
    let mut mask = Cover { area, data: vec![0; area.pixels()] };
    shapes(clip.root(), t.pre_concat(clip.transform()), &mut mask);
    if let Some(m) = clip.clip_path().map(|c| outline(c, t, area)) {
        mask.data.iter_mut().zip(m.data).for_each(|(a, b)| *a = both(*a, b));
    }
    mask
}

fn shapes(g: &usvg::Group, t: Transform, mask: &mut Cover) {
    for n in g.children() {
        match n {
            usvg::Node::Path(p) => {
                if let (true, Some(f)) = (p.is_visible(), p.fill()) {
                    cover::add(mask, p.data(), rule(f.rule()), t);
                }
            }
            usvg::Node::Group(g) => {
                let t = t.pre_concat(g.transform());
                let Some(clip) = g.clip_path() else {
                    shapes(g, t, mask);
                    continue;
                };
                // A shape that is clipped itself.
                let mut own = Cover { area: mask.area, data: vec![0; mask.data.len()] };
                shapes(g, t, &mut own);
                let cut = outline(clip, t, mask.area);
                for ((m, a), b) in mask.data.iter_mut().zip(own.data).zip(cut.data) {
                    *m = 255 - both(255 - *m, 255 - both(a, b));
                }
            }
            usvg::Node::Text(text) => shapes(text.flattened(), t, mask),
            usvg::Node::Image(_) => {}
        }
    }
}

/// Fades a layer by a mask.
pub(super) fn apply_mask(mask: &usvg::Mask, t: Transform, most: Area, layer: &mut Canvas) {
    let Some(mut art) = Canvas::new(layer.area) else { return };
    nodes(mask.root(), t, most, &mut art);
    let edge = tiny_skia::PathBuilder::from_rect(mask.rect().to_rect());
    cut(art.pix.data_mut(), &cover::of(&edge, tiny_skia::FillRule::Winding, t, layer.area).data);
    if let Some(m) = mask.mask() {
        apply_mask(m, t, most, layer);
    }
    let kind = match mask.kind() {
        usvg::MaskType::Luminance => tiny_skia::MaskType::Luminance,
        usvg::MaskType::Alpha => tiny_skia::MaskType::Alpha,
    };
    cut(layer.pix.data_mut(), Mask::from_pixmap(art.pix.as_ref(), kind).data());
}
