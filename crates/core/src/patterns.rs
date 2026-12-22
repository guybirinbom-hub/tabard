//! Furs and repeating patterns.

use crate::model::Fill;
use crate::render::Ctx;
use crate::util::Info;

pub const ALL: &[Info] = &[];

/// SVG paint for a [`Fill::Pattern`]; see [`Ctx::paint`] for `unit`.
pub fn paint(ctx: &mut Ctx, fill: &Fill, unit: f64) -> String {
    ctx.ink(fill.main_ink(), unit)
}
