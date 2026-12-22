//! Divisions of the field: per pale, quarterly, barry, gyronny…

use crate::geom::Geom;
use crate::model::Division;
use crate::util::Info;
use kurbo::{BezPath, Rect, Shape as _};

/// One piece of a divided field.
#[derive(Clone, Debug)]
pub struct Region {
    /// Outline; may extend past the field, the renderer clips it.
    pub path: BezPath,
    /// Position in heraldic order (dexter chief first).
    pub index: usize,
    /// 0 or 1: colour when only two tinctures alternate.
    pub slot: usize,
}

pub const ALL: &[Info] = &[
    Info::new("plain", "Plain", "Basic"),
    Info::new("per_pale", "Per pale", "Basic"),
    Info::new("per_fess", "Per fess", "Basic"),
    Info::new("quarterly", "Quarterly", "Basic"),
];

pub fn regions(div: &Division, geom: &Geom) -> Vec<Region> {
    let o = geom.over();
    let c = geom.center;
    let r = |x0, y0, x1, y1, index, slot| Region { path: Rect::new(x0, y0, x1, y1).to_path(0.1), index, slot };
    match div.kind.as_str() {
        "per_pale" => vec![r(o.x0, o.y0, c.x, o.y1, 0, 0), r(c.x, o.y0, o.x1, o.y1, 1, 1)],
        "per_fess" => vec![r(o.x0, o.y0, o.x1, c.y, 0, 0), r(o.x0, c.y, o.x1, o.y1, 1, 1)],
        "quarterly" => vec![
            r(o.x0, o.y0, c.x, c.y, 0, 0),
            r(c.x, o.y0, o.x1, c.y, 1, 1),
            r(o.x0, c.y, c.x, o.y1, 2, 1),
            r(c.x, c.y, o.x1, o.y1, 3, 0),
        ],
        _ => vec![r(o.x0, o.y0, o.x1, o.y1, 0, 0)],
    }
}
