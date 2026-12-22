//! Everything outside the field: helm, crest, mantling, supporters, motto, flag hardware…

use crate::geom::Geom;
use crate::render::Ctx;
use crate::util::Info;
use kurbo::Rect;

pub const HELMS: &[Info] = &[];
pub const MANTLINGS: &[Info] = &[];
pub const CROWNS: &[Info] = &[];
/// Things a crest can sit between.
pub const CREST_SURROUNDS: &[Info] = &[];
pub const COMPARTMENTS: &[Info] = &[];
pub const SCROLLS: &[Info] = &[];
pub const PAVILIONS: &[Info] = &[];
pub const BEHINDS: &[Info] = &[];
pub const WREATHS: &[Info] = &[];
pub const COLLARS: &[Info] = &[];
pub const POLES: &[Info] = &[];
pub const FINIALS: &[Info] = &[];

#[derive(Default)]
pub struct Externals {
    /// Drawn before the field.
    pub behind: String,
    /// Drawn after the field.
    pub front: String,
    /// Box around all externals; `None` when there are none.
    pub bounds: Option<Rect>,
}

/// Draws `ctx.doc.achievement` around the field.
pub fn draw(_ctx: &mut Ctx, _geom: &Geom) -> Externals {
    Externals::default()
}
