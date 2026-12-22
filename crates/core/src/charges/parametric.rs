//! Charges computed from parameters.

use super::{ChargeInfo, Drawn, Role, Shape};
use crate::color::Rgb;
use crate::model::ChargeParams;
use kurbo::{Point, Shape as _};

pub struct Def {
    pub id: &'static str,
    pub natural: &'static [Rgb],
}
pub const DEFS: &[Def] = &[Def { id: "mullet", natural: &[] }];
pub fn find(id: &str) -> Option<&'static Def> { DEFS.iter().find(|d| d.id == id) }
impl Def {
    pub fn info(&self) -> ChargeInfo {
        ChargeInfo { id: self.id.into(), name: "Mullet".into(), group: "Stars and sky".into(), tags: String::new(), blazon: "mullet".into(), plural: "mullets".into(), colors: 1, proper: false, parametric: true, author: "Tabard".into(), source: String::new(), license: "own work".into(), commercial: true }
    }
    pub fn draw(&self, p: &ChargeParams) -> Drawn {
        let s = crate::geom::star(Point::ORIGIN, 500.0, p.points.unwrap_or(5), p.inner.filter(|v| v.is_finite()).unwrap_or(0.38).clamp(0.05, 1.0));
        Drawn::new(s.bounding_box(), vec![Shape { d: crate::svg::d(&s).into(), fill: Role::Main, alpha: 1.0, stroke: 4.0, even_odd: false }])
    }
}
