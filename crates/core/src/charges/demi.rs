//! The upper half of a beast, as crests and many arms have it.

use super::{get, Drawn, Role};
use crate::geom::{boolean, flatten, inset, polygon, BoolOp};
use crate::svg::{d, parse_d};
use kurbo::{BezPath, Point, Rect, Shape as _};

/// Share of the height that is kept.
const KEPT: f64 = 0.57;

/// How art is cut off: what stays, and the line along the cut.
#[derive(Debug)]
pub(super) struct Cut {
    pub clip: String,
    pub edge: String,
}

/// Whether a charge can be shown as a demi: living things that stand upright.
pub fn halves(id: &str) -> bool {
    get(id).is_some_and(|c| {
        matches!(c.group.as_str(), "Lions" | "Beasts" | "Birds" | "Mythical" | "People")
            && super::aspect(&Default::default(), id, &Default::default()) < 1.2
            && !["head", "face", "wing", "feather", "emblem", "symbol", "mask"].iter().any(|w| c.blazon.contains(w))
    })
}

/// Cuts art below the waist in a gentle wave, leaving out what then hangs loose, such as a tail.
pub(super) fn cut(whole: &Drawn) -> Drawn {
    let b = whole.bbox;
    let wave = |x: f64| b.y0 + b.height() * (KEPT + 0.012 * ((x - b.x0) / b.width() * 14.0).sin());
    let far = 100.0;
    let mut region = vec![Point::new(b.x1 + far, b.y0 - far), Point::new(b.x0 - far, b.y0 - far)];
    region.extend((0..=60).map(|i| b.x0 - far + (b.width() + 2.0 * far) * i as f64 / 60.0).map(|x| Point::new(x, wave(x))));
    let region = polygon(&region);

    let polys = flatten(&boolean(&parse_d(whole.silhouette()), &region, BoolOp::Intersect), 0.1);
    let area = |v: &Vec<Point>| polygon(v).area();
    let Some(most) = polys.iter().map(area).max_by(|a, b| a.abs().total_cmp(&b.abs())) else {
        return Drawn::new(b, whole.shapes.clone());
    };
    let low = |p: &Point| (p.y - wave(p.x)).abs() < b.height() * 0.004;
    let mut kept = BezPath::new();
    polys.iter().filter(|p| area(p) * most.signum() > if p.iter().any(low) { most.abs() * 0.25 } else { 0.0 }).for_each(|p| kept.extend(polygon(p)));
    let outer = kept.clone();
    polys.iter().filter(|p| area(p) * most.signum() < 0.0 && outer.winding(p[0]) != 0).for_each(|p| kept.extend(polygon(p)));

    let mut edge = BezPath::new();
    for p in flatten(&kept, 0.1) {
        for (i, a) in p.iter().enumerate() {
            let z = p[(i + 1) % p.len()];
            if low(a) && low(&z) {
                edge.move_to(*a);
                edge.line_to(z);
            }
        }
    }
    let mut rect = kept.bounding_box();
    if !rect.is_finite() || rect.area() <= 0.0 {
        rect = Rect::new(b.x0, b.y0, b.x1, b.y0 + b.height() * KEPT);
    }
    let clip = d(&boolean(&inset(&kept, -12.0), &region, BoolOp::Intersect));
    let mut out = Drawn::new(rect, whole.shapes.iter().filter(|s| s.fill != Role::None || s.stroke > 0.0).cloned().collect());
    let _ = out.silhouette.set(d(&kept));
    out.cut = Some(Cut { clip, edge: d(&edge) });
    out
}
