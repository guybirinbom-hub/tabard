//! The charge library: lions, eagles, stars, crosses…

use crate::geom::star;
use crate::model::{ChargeParams, Document, Fill, Stroke};
use crate::color::Ink;
use crate::render::{Ctx, Place};
use crate::svg::{d, matrix, num};
use kurbo::{Point, Rect};

/// How to draw a charge.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub charge: &'a str,
    pub fill: &'a Fill,
    pub second: Option<Ink>,
    pub third: Option<Ink>,
    pub proper: bool,
    pub detail: bool,
    pub outline: &'a Stroke,
    pub params: ChargeParams,
}

/// Catalogue entry.
#[derive(Clone, Debug)]
pub struct ChargeInfo {
    pub id: String,
    pub name: String,
    pub group: String,
    /// Extra search words, space separated.
    pub tags: String,
    /// Blazon phrase, singular and plural: "lion rampant" / "lions rampant".
    pub blazon: String,
    pub plural: String,
    /// How many colours the art distinguishes, 1..=3.
    pub colors: u8,
    /// Has natural colours for "proper".
    pub proper: bool,
    /// Uses [`ChargeParams`].
    pub parametric: bool,
    pub author: String,
    pub source: String,
    /// Short licence name ("CC0", "CC BY 3.0", "CC BY-NC-SA 3.0", "own work").
    pub license: String,
    /// Whether the licence allows commercial use.
    pub commercial: bool,
}

pub fn all() -> &'static [ChargeInfo] {
    &[]
}

pub fn get(id: &str) -> Option<&'static ChargeInfo> {
    all().iter().find(|c| c.id == id)
}

/// Width / height of the charge's art. 1.0 for unknown charges.
pub fn aspect(_doc: &Document, _id: &str, _params: &ChargeParams) -> f64 {
    1.0
}

/// Draws one copy. `field_unit` is the unit of the field it sits on. The art is defined once per
/// look and placed with `<use>`, so many copies stay cheap.
pub fn draw(ctx: &mut Ctx, look: &Look, place: &Place, field_unit: f64) -> String {
    let bbox = Rect::new(-0.5, -0.5, 0.5, 0.5);
    let local_unit = field_unit / place.size.max(1e-9);
    let paint = ctx.paint(look.fill, local_unit);
    let (lc, lw) = ctx.line();
    let art = d(&star(Point::ORIGIN, 0.5, look.params.points.unwrap_or(5), look.params.inner.unwrap_or(0.38)));
    let key = format!("charge:{}:{paint}:{:?}:{lw}:{}", look.charge, look.params, num(local_unit));
    let id = ctx.def(&key, |id| {
        format!(
            "<path id=\"{id}\" d=\"{art}\" fill=\"{paint}\" stroke=\"{}\" stroke-width=\"{}\"/>",
            lc.css(), num(lw / place.size)
        )
    });
    format!("<use xlink:href=\"#{id}\" transform=\"{}\"/>", matrix(place.affine(bbox)))
}
