//! Everything outside the field: helm, crest, mantling, supporters, motto, flag hardware…
//!
//! * [`art`] is the drawing kit: materials with light and shadow, and drawings given as data.
//! * [`curve`] bends ornament along curves.
//! * The other modules draw one kind of thing each, in their own small coordinate systems.
//! * This file measures the field and stacks the pieces around it.

mod art;
mod behind;
mod collars;
mod compartments;
mod crest;
mod crowns;
mod curve;
mod hardware;
mod helms;
mod long;
mod mantling;
mod pavilions;
mod pieces;
mod scrolls;
mod sets;
mod wreaths;

use crate::charges::{self, Look};
use crate::geom::Geom;
use crate::model::*;
use crate::render::{Ctx, Place};
use crate::style::Surface;
use art::Art;
use kurbo::{Affine, Point, Rect, Vec2};

pub use behind::BEHINDS;
pub use collars::COLLARS;
pub use compartments::{compartment_inks, COMPARTMENTS};
pub use crest::CREST_SURROUNDS;
pub use crowns::{crown_inks, CROWNS};
pub use hardware::{FINIALS, POLES, STUB as STUB_POLE};
pub use helms::HELMS;
pub use mantling::MANTLINGS;
pub use pavilions::PAVILIONS;
pub use pieces::{is_turned, livery, shown, Livery, Piece, PieceBox, Shown};
pub use scrolls::SCROLLS;
pub use sets::{apply_set, SETS};
pub use wreaths::WREATHS;

#[derive(Default)]
pub struct Externals {
    /// Drawn before the field.
    pub behind: String,
    /// Drawn after the field.
    pub front: String,
    /// Box around all externals; `None` when there are none.
    pub bounds: Option<Rect>,
    /// Boxes of the separate pieces, back to front.
    pub pieces: Vec<PieceBox>,
}

/// Markup and boxes of the pieces, sorted out as they are drawn.
struct Parts {
    /// Draw nothing but this piece.
    only: Option<Piece>,
    boxes: Vec<PieceBox>,
}

impl Parts {
    /// Notes where a piece is.
    fn at(&mut self, piece: Piece, rect: Option<Rect>) {
        self.boxes.extend(rect.filter(|r| r.is_finite()).map(|rect| PieceBox { piece, rect }));
    }

    /// The markup of a piece, or nothing when only another one is wanted.
    fn show(&self, piece: Piece, markup: String) -> String {
        if self.only.is_none_or(|p| p == piece) { markup } else { String::new() }
    }

    /// The box around what is shown.
    fn bounds(&self, all: Option<Rect>) -> Option<Rect> {
        match self.only {
            None => all.filter(|b| b.is_finite()),
            Some(p) => self.boxes.iter().filter(|b| b.piece == p).map(|b| b.rect).reduce(|a, b| a.union(b)),
        }
    }
}

/// Groups of the charge library whose members can stand beside a shield.
const SUPPORTER_IDS: &[&str] = &[
    "lion_rampant", "griffin_rampant", "dragon_rampant", "unicorn_rampant", "horse_rampant", "bear_rampant", "boar_rampant",
    "wolf_rampant", "greyhound_rampant", "rat_rampant", "horse_salient", "lion_sejant", "talbot_sejant", "greyhound_sejant",
    "wyvern", "wyvern_with_wings_displayed", "pegasus", "centaur", "eagle", "falcon", "owl", "cock", "heron", "stork", "swan",
    "parrot", "peacock", "angel", "archer", "monk", "hermit", "skeleton", "seahorse", "stag_passant", "bull_passant", "goat",
    "elephant", "rhinoceros", "camel", "ram_passant", "bear_passant", "talbot_passant", "mastiff_statant", "wolf_statant",
    "basilisk", "squirrel", "rabbit_sejant",
];

const CREST_IDS: &[&str] = &[
    "lion_rampant", "lion_sejant", "lion_passant", "lion_passant_guardant", "lion_head_erased", "griffin_rampant", "griffin_passant",
    "dragon_rampant", "dragon_passant", "wyvern", "unicorn_rampant", "horse_head_couped", "wolf_head_erased", "boar_head_erased",
    "ram_head_erased", "elephant_head_erased", "stag_lodged_regardant", "stag_passant", "stag_attires_scalp", "attire", "bear_rampant",
    "eagle", "falcon", "owl", "raven", "swan", "swan_erased", "cock", "dove", "peacock", "peacock_in_pride", "heron", "stork", "parrot",
    "arm_embowed_vambraced_holding_sword", "arm_embowed_vambraced", "arm_embowed_holding_sabre", "hand", "gauntlet", "castle", "tower",
    "tree", "oak", "pine_tree", "garb", "rose", "thistle", "fleur_de_lis", "estoile", "mullet", "sun_in_glory", "crescent",
    "anchor", "ships_wheel", "lymphad", "caravel", "key", "sword", "arrows_sheaf", "open_book", "harp", "wing", "feather", "bee",
    "squirrel", "rabbit_sejant", "porcupine", "hedgehog", "talbot_sejant", "greyhound_courant", "agnus_dei", "seahorse", "dolphin",
];

fn known(ids: &'static [&'static str]) -> Vec<&'static str> {
    ids.iter().copied().filter(|id| charges::get(id).is_some()).collect()
}

/// Charge ids that work well as supporters.
pub fn supporter_ids() -> Vec<&'static str> {
    known(SUPPORTER_IDS)
}

/// Charge ids that work well as crests.
pub fn crest_ids() -> Vec<&'static str> {
    known(CREST_IDS)
}

/// Charge ids that work well behind the field.
pub fn behind_ids() -> &'static [&'static str] {
    long::LONG_IDS
}

/// Whether a charge behind the shield is drawn as a long object of its own, which has no natural colours.
pub fn is_long(charge: &str) -> bool {
    long::is_long(charge)
}

/// Model numbers come from files; anything odd becomes something usable.
fn scale(v: f64) -> f64 {
    if v.is_finite() { v.clamp(0.2, 3.0) } else { 1.0 }
}

/// Upper or lower boundary of what has been placed so far, sampled across the page.
#[derive(Clone)]
struct Skyline {
    x0: f64,
    step: f64,
    /// Lowest occupied y in each column; −∞ where empty.
    low: Vec<f64>,
}

impl Skyline {
    fn new(g: &Geom, rim: f64) -> Skyline {
        let w = g.rect.width();
        let (x0, n) = (g.rect.x0 - 2.0 * w, 200);
        let step = 5.0 * w / n as f64;
        let mut s = Skyline { x0, step, low: vec![f64::NEG_INFINITY; n] };
        for i in 0..n {
            let x = x0 + (i as f64 + 0.5) * step;
            if let Some((_, y)) = g.span_at_x(x.clamp(g.rect.x0 + 1.0, g.rect.x1 - 1.0)) {
                if x > g.rect.x0 - rim && x < g.rect.x1 + rim {
                    s.low[i] = y + rim;
                }
            }
        }
        s
    }

    fn add(&mut self, r: Rect) {
        for i in 0..self.low.len() {
            let x = self.x0 + (i as f64 + 0.5) * self.step;
            if x > r.x0 - self.step && x < r.x1 + self.step {
                self.low[i] = self.low[i].max(r.y1);
            }
        }
    }

    fn at(&self, x: f64) -> f64 {
        let i = ((x - self.x0) / self.step).floor();
        if i < 0.0 || i >= self.low.len() as f64 { f64::NEG_INFINITY } else { self.low[i as usize] }
    }
}

/// Draws a charge standing on `foot` (middle of its lower edge), at most `max` in size.
struct Figure {
    markup: String,
    rect: Rect,
}

fn figure(ctx: &mut Ctx, f: &Figurine, foot: Point, max: (f64, f64), mirror: bool, unit: f64) -> Figure {
    let params = ChargeParams { demi: f.demi, ..Default::default() };
    let aspect = charges::aspect(ctx.doc, &f.charge, &params).clamp(0.02, 50.0);
    let h = (max.1).min(max.0 / aspect) * scale(f.scale);
    let w = h * aspect;
    let rect = Rect::new(foot.x - w / 2.0, foot.y - h, foot.x + w / 2.0, foot.y);
    let place = Place {
        center: rect.center(),
        size: w.max(h),
        stretch: 1.0,
        rotate: 0.0,
        flip_x: mirror != f.flip,
        flip_y: false,
    };
    let none = Stroke { width: 0.0, ..Default::default() };
    let look = Look {
        charge: &f.charge,
        fill: &f.fill,
        second: f.second,
        third: f.third,
        proper: f.proper,
        detail: true,
        outline: &none,
        params,
    };
    let art = ctx.painting(Surface::Charge, f.fill.main_ink(), |ctx| charges::draw(ctx, &look, &place, unit));
    Figure { markup: crate::style::relief(ctx, &art, rect, unit), rect }
}

/// Highest y at which something whose lower edge is `sag(x)` below its own origin can rest on the
/// field, `half` wide to each side of the axis.
fn rest_on(g: &Geom, cx: f64, half: f64, sag: impl Fn(f64) -> f64) -> f64 {
    (-10..=10)
        .filter_map(|i| {
            let x = half * i as f64 / 10.0;
            g.span_at_x(cx + x).map(|(top, _)| top - sag(x))
        })
        .fold(f64::INFINITY, f64::min)
}

/// Draws `ctx.doc.achievement` around the field.
pub fn draw(ctx: &mut Ctx, geom: &Geom) -> Externals {
    if ctx.doc.achievement == Achievement::default() {
        return Externals::default();
    }
    // Poles and helms are not sewn, even where the field is cloth.
    let cloth = std::mem::replace(&mut ctx.plan.cloth, false);
    let out = compose(ctx, geom);
    ctx.plan.cloth = cloth;
    out
}

fn compose(ctx: &mut Ctx, geom: &Geom) -> Externals {
    let ach = &ctx.doc.achievement;
    let u = geom.unit;
    let r = geom.rect;
    let cx = r.center().x;
    let rim = ctx.plan.outset.max(0.0);
    let mut parts = Parts { only: ctx.opts.only, boxes: vec![] };
    let mut a = Art::new(ctx, u);

    // The box around the field grows as things are wrapped around it.
    let mut inner = r.inflate(rim, rim);
    let mut floor = Skyline::new(geom, rim);

    // Around the field.
    let mut around_back = String::new();
    let mut around_front = String::new();
    if let Some(c) = &ach.collar {
        let clear = if ach.helm.is_some() { 0.22 * u } else if ach.crown.is_some() { 0.32 * r.width().min(1.15 * u) } else { 0.0 };
        let (wrap, area) = a.measured(|a| collars::draw(a, c, geom, rim, clear));
        parts.at(Piece::Collar, area);
        around_back.push_str(&parts.show(Piece::Collar, wrap.back));
        around_front.push_str(&parts.show(Piece::Collar, wrap.front));
        for b in &wrap.boxes {
            floor.add(*b);
            inner = inner.union(Rect::new(b.x0, inner.y0, b.x1, inner.y1.max(b.y1)));
        }
    }
    if let Some(w) = &ach.wreath {
        let (_, area) = a.measured(|a| a.raised(|a| wreaths::draw(a, w, geom, (inner.x1 - r.x1).max(rim))));
        parts.at(Piece::Wreath, area);
        around_back.insert_str(0, &parts.show(Piece::Wreath, a.take()));
        let b = area.unwrap_or(inner);
        floor.add(Rect::new(b.x0 + 0.1 * b.width(), b.y0, b.x1 - 0.1 * b.width(), b.y1 - 0.05 * u));
        inner = inner.union(b);
    }

    // Upwards from the field.
    // One crown is enough: a pavilion hangs from the crown that would otherwise be on the shield.
    let galero = |c: &Crown| c.kind.starts_with("galero");
    let hung = ach.pavilion.as_ref().is_some_and(|p| p.crown && pavilions::has_crown(&p.kind));
    let crown = ach.crown.as_ref().filter(|c| !hung || galero(c));
    let head = headgear(&mut a, ach, crown, geom, rim, inner.x1 - r.x1, &mut parts);

    let mut hardware = hardware::Hung::default();
    if let Some(h) = &ach.hardware {
        let area;
        (hardware, area) = a.measured(|a| hardware::draw(a, h, geom, rim));
        parts.at(Piece::Hardware, area);
        if let Some(b) = hardware.beside {
            inner = inner.union(b);
        }
    }

    // Beside the field.
    let mut beside = String::new();
    let mut spread = inner;
    let ground = r.y1 - 0.015 * u;
    let stand = ground.max(r.y0 + 0.5 * u);
    if let Some(s) = &ach.supporters {
        let tall = (r.height() * 1.06).clamp(0.8 * u, 1.5 * u);
        for (f, side) in [(&s.dexter, -1.0), (&s.sinister, 1.0)] {
            let Some(f) = f else { continue };
            // Try once to learn the width, then stand it against the shield.
            let probe = figure(a.ctx, f, Point::ORIGIN, (1.05 * tall, tall), false, u).rect;
            let edge = if side < 0.0 { inner.x0.min(cx - head.flank) } else { inner.x1.max(cx + head.flank) };
            let foot = Point::new(edge + side * (probe.width() * 0.5 - 0.045 * u), stand);
            let fig = figure(a.ctx, f, foot, (1.05 * tall, tall), side < 0.0, u);
            beside.push_str(&fig.markup);
            a.grow(fig.rect);
            parts.at(Piece::Supporters, Some(fig.rect));
            floor.add(fig.rect);
            spread = spread.union(fig.rect);
        }
    }

    // Below.
    let mut under = compartments::Ground::default();
    if let Some(c) = &ach.compartment {
        let half = if ach.supporters.is_some() {
            (cx - spread.x0).max(spread.x1 - cx) + 0.06 * u
        } else {
            0.62 * inner.width().max(u)
        };
        // Grass may cover a shield's point, not a flag's hem.
        let foot = geom.polys.iter().flatten().filter(|p| p.y > r.y1 - 0.03 * u).map(|p| (p.x - cx).abs()).fold(0.0, f64::max);
        let hem = if foot > 0.2 * u { foot + rim } else { 0.0 };
        let area;
        (under, area) = a.measured(|a| compartments::draw(a, c, Point::new(cx, stand), half, hem, u));
        parts.at(Piece::Compartment, area);
        floor.add(Rect::new(cx - half * 0.8, stand, cx + half * 0.8, stand + under.depth));
    }
    let mut motto = String::new();
    if let Some(m) = &ach.motto {
        // Wide achievements get a scroll to match.
        let size = (0.066 * spread.width()).clamp(0.108 * u, 0.2 * u) * scale(m.scale);
        let room = (1.32 * inner.width()).max(0.72 * spread.width()).min(2.6 * u.max(0.7 * r.width())) * (size / (0.108 * u)).max(1.0);
        let floor = &floor;
        let ((), area) = a.measured(|a| {
            a.with(Affine::translate((cx, 0.0)), |a| a.raised(|a| scrolls::draw(a, m, size, room, &|x| floor.at(cx + x) + 0.03 * u)))
        });
        parts.at(Piece::Motto, area);
        motto = a.take();
    }

    // Behind everything that has been placed.
    let hat = crown.is_some_and(galero);
    let mut back = String::new();
    if let Some(b) = &ach.behind {
        let peak = (crown.is_some() && ach.helm.is_none() && !hat).then_some(head.top);
        let ((), area) = a.measured(|a| behind::draw(a, b, geom, peak, u));
        parts.at(Piece::Behind, area);
        back = a.take();
    }
    let mut robe = String::new();
    let mut top = head.top.min(inner.y0);
    if let Some(p) = &ach.pavilion {
        // Supporters keep clear of the swags and the valance; the roof shows above a bare shield.
        let bare = hung && ach.helm.is_none();
        let headroom = match (bare, ach.supporters.is_some()) {
            (true, _) => 0.24,
            (false, true) => 0.16,
            _ => 0.05,
        };
        let peak = if hung { head.top.min(head.cloth) } else { head.top };
        // It hangs straight over the shield even if one supporter reaches out further.
        let half = (cx - spread.x0).max(spread.x1 - cx);
        let whole = Rect::new(cx - half, (peak - 0.02 * u).min(r.y0 - headroom * u), cx + half, stand + under.depth);
        let (peak, area) = a.measured(|a| pavilions::draw(a, p, whole, u));
        parts.at(Piece::Pavilion, area);
        robe = parts.show(Piece::Pavilion, a.take());
        top = area.map_or(top, |b| top.min(b.y0));
        if hung {
            let spare = Crown { metal: p.trim, ..Default::default() };
            let own = ach.crown.as_ref().filter(|c| !galero(c));
            let ((), area) = a.measured(|a| a.with(peak, |a| a.raised(|a| crowns::draw(a, own.unwrap_or(&spare), &mut |_| {}))));
            let piece = if own.is_some() { Piece::Crown } else { Piece::Pavilion };
            parts.at(piece, area);
            robe.push_str(&parts.show(piece, a.take()));
            top = area.map_or(top, |b| top.min(b.y0));
        }
    }
    let mut slogan = String::new();
    if let Some(m) = &ach.slogan {
        let h = (0.052 * spread.width()).clamp(0.085 * u, 0.15 * u) * scale(m.scale);
        let room = (0.95 * r.width()).max(u) * (h / (0.085 * u)).max(1.0);
        let ((), area) = a.measured(|a| {
            a.with(Affine::translate((cx, 0.0)), |a| {
                a.raised(|a| scrolls::draw(a, m, h, room, &|x| if x.abs() < 0.05 * u { top - 0.05 * u - h } else { f64::NEG_INFINITY }))
            })
        });
        parts.at(Piece::Slogan, area);
        slogan = a.take();
    }

    let front = [
        around_front,
        parts.show(Piece::Hardware, hardware.front),
        parts.show(Piece::Compartment, under.front),
        head.front,
        parts.show(Piece::Supporters, beside),
        parts.show(Piece::Compartment, under.over),
        parts.show(Piece::Motto, motto),
        parts.show(Piece::Slogan, slogan),
    ]
    .concat();
    let behind = [
        robe,
        parts.show(Piece::Behind, back),
        parts.show(Piece::Hardware, hardware.back),
        head.back,
        parts.show(Piece::Compartment, under.back),
        around_back,
    ]
    .concat();
    let bounds = parts.bounds(a.bounds);
    let mut pieces = parts.boxes;
    pieces.sort_by_key(|b| depth(b.piece));
    Externals { behind, front, bounds, pieces }
}

/// Order from back to front, for pointing at things.
fn depth(p: Piece) -> usize {
    use Piece::*;
    [Pavilion, Behind, Mantling, Hardware, Wreath, Collar, Compartment, Supporters, Helm, Crown, Crest, Motto, Slogan]
        .iter()
        .position(|x| *x == p)
        .unwrap_or(0)
}

struct Head {
    back: String,
    front: String,
    /// Highest point on the axis.
    top: f64,
    /// Half the width taken up beside the field by the tassels of a hat; 0 without one.
    flank: f64,
    /// Top of the mantling.
    cloth: f64,
}

/// Helm, torse, crown, crest and mantling, stacked upwards from the field.
/// `girth` is how far things wrapped around the field stick out.
fn headgear(a: &mut Art, ach: &Achievement, crown: Option<&Crown>, g: &Geom, rim: f64, girth: f64, parts: &mut Parts) -> Head {
    let u = g.unit;
    let cx = g.rect.center().x;
    let top_at = |x: f64| g.span_at_x(cx + x).map_or(g.rect.y0, |s| s.0);
    let field_top = rest_on(g, cx, 0.02 * u, |_| 0.0);
    let mut front = String::new();
    // Where the next thing stands, and how wide the seat is.
    let mut seat = Point::new(cx, field_top - rim);
    let mut seat_half = 0.16 * u;
    let mut tilt = 0.0;
    let mut root = Point::new(cx, field_top + 0.08 * u);
    let mut helm_art = String::new();
    let mut torse_art = String::new();

    if let Some(h) = &ach.helm {
        let k = 1.02 * u / 1000.0 * scale(h.scale);
        // The gorget overlaps the field's edge; on a pointed top it sits astride the point.
        let edge = [0.0, 0.12, 0.2].iter().map(|x| top_at(x * u)).fold(f64::INFINITY, f64::min);
        let base = Point::new(cx, edge - rim + 0.035 * u);
        let s = helms::seat(h);
        let bare = !h.torse && crown.is_none() && ach.crest.is_none();
        let ((), area) = a.measured(|a| a.with(Affine::translate(base.to_vec2()) * Affine::scale(k), |a| a.raised(|a| helms::draw(a, h, bare))));
        parts.at(Piece::Helm, area);
        helm_art = parts.show(Piece::Helm, a.take());
        seat = base + Vec2::new(0.0, s.y * k);
        seat_half = s.half * k;
        tilt = s.tilt;
        root = seat;
        if h.torse {
            let place = Affine::translate(seat.to_vec2()) * Affine::rotate(tilt.to_radians());
            let ((), area) = a.measured(|a| a.with(place, |a| a.raised(|a| helms::torse(a, h.torse_inks, seat_half))));
            parts.at(Piece::Helm, area);
            torse_art = parts.show(Piece::Helm, a.take());
            seat.y -= seat_half * helms::TORSE * 0.30;
        }
    }

    let mut top = seat.y;
    let mut flank = 0.0;
    let mut crest_art = String::new();
    let mut crown_art = String::new();
    let mut crest_at = seat;
    let mut crest_scale = 1.1 * u / 1000.0;
    // Returns the art and the box it fills.
    // `seat` limits how wide the figure may be.
    let draw_crest = |a: &mut Art, c: &Crest, at: Point, k: f64, seat: f64| -> (String, Rect) {
        let mut s = String::new();
        let mut area = None;
        let ks = k * scale(c.figure.scale).clamp(0.6, 1.6);
        if !c.between.is_empty() {
            let place = Affine::translate(at.to_vec2()) * Affine::scale(ks);
            ((), area) = a.measured(|a| a.with(place, |a| a.raised(|a| crest::surround(a, &c.between, c.between_fill.as_ref()))));
            s.push_str(&a.take());
        }
        let (half, high) = crest::gap(&c.between);
        let f = figure(a.ctx, &c.figure, at + Vec2::new(0.0, 0.012 * u), ((2.0 * half * k).min(seat), high * k), false, u);
        a.grow(f.rect);
        s.push_str(&f.markup);
        (s, area.map_or(f.rect, |b: Rect| b.union(f.rect)))
    };

    if let Some(c) = crown {
        let on_helm = ach.helm.is_some();
        let hw = crowns::half_width(&c.kind);
        let wanted = if on_helm { seat_half * 1.3 } else { 0.30 * g.rect.width().min(1.15 * u) };
        let hat = c.kind.starts_with("galero");
        let wanted = if hat && !on_helm { 0.40 * g.rect.width().min(1.1 * u) } else { wanted };
        let k = wanted / hw * scale(c.scale);
        let base = if on_helm {
            seat + Vec2::new(0.0, 0.10 * seat_half)
        } else {
            // The circlet's lower edge rises to the sides.
            let sag = |x: f64| -26.0 * k * (1.0 - (1.0 - (x / (hw * k)).powi(2)).max(0.0).sqrt());
            let y = rest_on(g, cx, hw * k * 0.96, sag);
            // A processional cross stands between shield and hat.
            let cross = if hat && ach.behind.as_ref().is_some_and(|b| !matches!(b.kind.as_str(), "saltire" | "flags" | "spears")) { behind::RISE * u } else { 0.0 };
            Point::new(cx, y - cross - rim - 0.022 * u - if crowns::has_ermine(&c.kind) { 38.0 * k } else { 0.0 })
        };
        let place = Affine::translate(base.to_vec2()) * Affine::rotate(if on_helm { tilt.to_radians() * 0.5 } else { 0.0 }) * Affine::scale(k);
        let t = crowns::top(&c.kind);
        let stand = base + Vec2::new(0.0, t.y * k);
        let mut inside = None;
        let mut crest_in_crown = String::new();
        if let (true, Some(crest)) = (t.open, &ach.crest) {
            // Broad things such as towers would hide the crown they stand in.
            let seat = if crest::is_broad(&crest.figure.charge) { 1.5 * hw * k } else { f64::INFINITY };
            let (s, area) = draw_crest(a, crest, stand + Vec2::new(0.0, 0.10 * hw * k), crest_scale, seat);
            parts.at(Piece::Crest, Some(area));
            top = top.min(area.y0);
            crest_in_crown = s.clone();
            inside = parts.only.is_none().then_some((s, area));
        }
        let nested = ach.crest.is_some() && t.open;
        let ((), mut area) = a.measured(|a| a.with(place, |a| {
            a.raised(|a| {
                crowns::draw(a, c, &mut |a| {
                    if let Some((s, area)) = inside.take() {
                        a.out.push_str(&s);
                        a.grow(area);
                    }
                });
            });
            let rows = crowns::tassel_rows(&c.kind);
            if rows > 0 {
                // Tassels hang clear of the field on both sides, starting near its top.
                let pitch = 0.058 * u / k * if rows == 1 { 1.5 } else { 1.0 };
                let out = (g.rect.width() / 2.0 + girth.max(rim)) / k + pitch * (rows as f64 / 2.0 + 0.35);
                flank = (out + pitch * (rows as f64 / 2.0 + 0.2)) * k;
                let y = (g.rect.y0 - base.y) / k + 0.05 * u / k;
                a.twice(|a| a.raised(|a| crowns::cords(a, c.cap, rows, Point::new(hw * 0.82, -34.0), Point::new(out, y), pitch)));
            }
        }));
        if nested {
            // The circlet alone, not the crest rising from it.
            area = Some(place.transform_rect_bbox(Rect::new(-1.1 * hw, 1.6 * t.y, 1.1 * hw, 40.0)));
        }
        parts.at(Piece::Crown, area);
        crown_art = parts.show(Piece::Crown, a.take());
        if parts.only == Some(Piece::Crest) {
            crest_art = crest_in_crown;
        }
        if let Some(b) = area {
            top = top.min(b.y0);
        }
        crest_at = stand;
        if !on_helm {
            root = Point::new(cx, field_top + 0.08 * u);
        }
        if let (false, Some(crest)) = (t.open, &ach.crest) {
            crest_scale *= 0.8;
            let (s, area) = draw_crest(a, crest, crest_at, crest_scale, f64::INFINITY);
            parts.at(Piece::Crest, Some(area));
            crest_art = parts.show(Piece::Crest, s);
            top = top.min(area.y0);
        }
    } else if let Some(c) = &ach.crest {
        let (s, area) = draw_crest(a, c, crest_at, crest_scale, f64::INFINITY);
        parts.at(Piece::Crest, Some(area));
        crest_art = parts.show(Piece::Crest, s);
        top = top.min(area.y0);
    }

    let mut back = String::new();
    let mut cloth = top;
    if let Some(m) = &ach.mantling {
        let drop = if ach.supporters.is_some() { 0.14 } else if ach.wreath.is_some() || ach.collar.is_some() { 0.34 } else { 0.72 };
        let room = mantling::Room { geom: g, root, half: seat_half, drop };
        let ((), area) = a.measured(|a| a.raised(|a| mantling::draw(a, m, &room)));
        parts.at(Piece::Mantling, area);
        cloth = area.map_or(top, |b| b.y0);
        back = parts.show(Piece::Mantling, a.take());
    }
    // The torse hides the foot of the crest; a crown stands in front of it all.
    for s in [helm_art, crest_art, torse_art, crown_art] {
        front.push_str(&s);
    }
    Head { back, front, top, flank, cloth }
}

#[cfg(test)]
mod tests;
