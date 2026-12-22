//! Field outlines: shields, flags, seals, badges.

use crate::geom::{Geom, UNIT};
use crate::model::Shape;
use crate::util::Info;
use kurbo::{BezPath, Point, Rect};

pub const ALL: &[Info] = &[
    Info::new("heater", "Heater", "Shields"),
    Info::new("flag", "Rectangle", "Flags"),
];

/// Outline in user units with the shorter side of the box equal to [`UNIT`], top-left at (0, 0).
pub fn geom(shape: &Shape) -> Geom {
    match shape.kind.as_str() {
        "flag" => {
            let r = shape.ratio.clamp(0.2, 5.0);
            let (w, h) = if r >= 1.0 { (UNIT * r, UNIT) } else { (UNIT, UNIT / r) };
            Geom::rect(Rect::new(0.0, 0.0, w, h))
        }
        _ => {
            let mut p = BezPath::new();
            p.move_to((0.0, 0.0));
            p.line_to((1000.0, 0.0));
            p.line_to((1000.0, 380.0));
            p.curve_to((1000.0, 760.0), (740.0, 1050.0), (500.0, 1180.0));
            p.curve_to((260.0, 1050.0), (0.0, 760.0), (0.0, 380.0));
            p.close_path();
            Geom::new(p, Some(Point::new(500.0, 520.0)))
        }
    }
}

/// Whether [`Shape::ratio`] has an effect.
pub fn resizable(kind: &str) -> bool {
    kind == "flag"
}
