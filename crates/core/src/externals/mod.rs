//! Everything outside the field: helm, crest, mantling, supporters, motto, flag hardware…

use crate::geom::Geom;
use crate::render::Ctx;
use crate::util::Info;
use kurbo::Rect;

mod art;
mod crowns;
mod curve;
mod helms;
mod mantling;
mod scrolls;

pub use crowns::{crown_inks, CROWNS};
pub use helms::HELMS;
pub use mantling::MANTLINGS;
pub use scrolls::SCROLLS;

/// Things a crest can sit between.
pub const CREST_SURROUNDS: &[Info] = &[];
pub const COMPARTMENTS: &[Info] = &[];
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
pub fn draw(ctx: &mut Ctx, geom: &Geom) -> Externals {
    let doc = ctx.doc;
    let mut a = art::Art::new(ctx, geom.unit);
    if let Some(m) = &doc.achievement.mantling {
        let room = mantling::Room { geom, root: kurbo::Point::new(500.0, -380.0), half: 170.0, drop: 0.6 };
        mantling::draw(&mut a, m, &room);
    }
    let behind = a.take();
    if let Some(h) = &doc.achievement.helm {
        use kurbo::Affine;
        let k = 1.05;
        let cx = geom.rect.center().x;
        a.with(Affine::translate((cx, 40.0)) * Affine::scale(k), |a| {
            helms::draw(a, h, !h.torse);
            let s = helms::seat(h);
            if h.torse {
                a.with(Affine::translate((0.0, s.y)) * Affine::rotate(s.tilt.to_radians()), |a| helms::torse(a, h.torse_inks, s.half));
            }
        });
    }
    if let Some(c) = &doc.achievement.crown {
        use kurbo::Affine;
        a.with(Affine::translate((geom.rect.center().x, -40.0)) * Affine::scale(1.6), |a| {
            crowns::draw(a, c, &mut |_| {});
            let n = crowns::tassel_rows(&c.kind);
            if n > 0 {
                a.twice(|a| crowns::cords(a, c.cap, n, kurbo::Point::new(300.0, -40.0), kurbo::Point::new(420.0, 60.0), 40.0));
            }
        });
    }
    if let Some(m) = &doc.achievement.motto {
        a.with(kurbo::Affine::translate((geom.rect.center().x, geom.rect.y1 + 60.0)), |a| scrolls::draw(a, m, 105.0, geom.rect.width() * 1.3));
    }
    let front = a.take();
    Externals { behind, front, bounds: a.bounds }
}
