//! Laying out copies of a charge.

use crate::geom::Geom;
use crate::model::{Arrangement, Transform};
use crate::render::{quad_of, Place};
use crate::util::Info;
use kurbo::Point;

pub const ALL: &[Info] = &[Info::new("single", "Single", "Basic")];

/// Places for each copy, back to front. `aspect` is the charge's width / height.
pub fn places(_arr: &Arrangement, t: &Transform, geom: &Geom, _aspect: f64) -> Vec<Place> {
    vec![Place {
        center: geom.at(t.x, t.y),
        size: t.size * geom.unit,
        stretch: t.stretch,
        rotate: t.rotate,
        flip_x: t.flip_x,
        flip_y: t.flip_y,
    }]
}

/// Selection box around a multi-copy arrangement.
pub fn frame(_arr: &Arrangement, _t: &Transform, _geom: &Geom, places: &[Place]) -> [Point; 4] {
    places.first().map_or([Point::ORIGIN; 4], |p| quad_of(p, 1.0))
}
