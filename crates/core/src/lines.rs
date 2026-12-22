//! Lines of partition: decorated edges for divisions and ordinaries.

use crate::model::Line;
use crate::util::Info;
use kurbo::Point;

pub const ALL: &[Info] = &[Info::new("plain", "Plain", "Straight")];

/// Points of a decorated line from `a` to `b` (both included). `unit` is the field unit. Teeth
/// point to the left of travel (up, for a line drawn left to right).
pub fn decorate(_line: &Line, a: Point, b: Point, _unit: f64) -> Vec<Point> {
    vec![a, b]
}
