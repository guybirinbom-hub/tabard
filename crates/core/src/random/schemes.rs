//! Layouts. Each one is a composition that heralds, flag makers or badge designers really use;
//! the generator only fills in colours, charges and lines.

use super::fit::{fraction, half, Room};
use super::maker::Maker;
use crate::color::Ink;
use crate::geom::{boolean, BoolOp, Geom};
use crate::model::*;
use crate::{divisions, ordinaries};
use kurbo::{Point, Vec2};

pub struct Scheme {
    pub id: &'static str,
    /// How much is going on, 0..1.
    pub rich: f64,
    pub needs: Needs,
    build: fn(&mut Maker, &Geom) -> Coat,
}

impl Scheme {
    pub fn build(&self, m: &mut Maker, geom: &Geom) -> Coat {
        (self.build)(m, geom)
    }
}

/// What a layout is good for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Needs {
    /// Shows the principal charge.
    Charge,
    /// Shows no charge, or not the principal one.
    Bare,
    /// Shows the principal charge, on a round field only.
    Round,
    /// The same, and with no corners to speak of.
    Disc,
    /// Shows the principal charge, on fields about as wide as tall.
    Even,
    /// Shows the principal charge, on fields with a broad top.
    Head,
}
use Needs::*;

const fn s(id: &'static str, rich: f64, needs: Needs, build: fn(&mut Maker, &Geom) -> Coat) -> Scheme {
    Scheme { id, rich, needs, build }
}

pub const ALL: &[Scheme] = &[
    // Arms
    s("lone", 0.05, Charge, lone),
    s("triple", 0.25, Charge, triple),
    s("bare_ordinary", 0.0, Bare, bare_ordinary),
    s("party", 0.25, Charge, party),
    s("countered", 0.35, Charge, countered),
    s("striped", 0.2, Charge, striped),
    s("between", 0.5, Charge, between),
    s("charged", 0.45, Charge, charged),
    s("chief", 0.5, Charge, chief),
    s("stacked", 0.55, Charge, stacked),
    s("bordered", 0.5, Charge, bordered),
    s("tressured", 0.35, Charge, tressured),
    s("pile", 0.4, Charge, pile),
    s("flaunches", 0.5, Charge, flaunches),
    s("chevron_field", 0.55, Charge, chevron_field),
    s("semy", 0.6, Charge, semy),
    s("canton", 0.5, Charge, canton),
    s("crossed", 0.5, Charge, crossed),
    s("scene", 0.55, Charge, scene),
    s("waves", 0.5, Charge, waves),
    s("galley", 0.5, Charge, galley),
    s("mark", 0.3, Charge, mark),
    s("circled", 0.55, Charge, circled),
    s("mantled", 0.45, Charge, mantled),
    s("rags", 0.35, Charge, rags),
    s("learned", 0.55, Charge, learned),
    s("quarterly", 0.85, Charge, quarterly),
    s("impaled", 0.7, Charge, impaled),
    s("grand", 0.9, Charge, grand),
    s("heart", 0.9, Charge, heart),
    // Flags
    s("tribar", 0.05, Bare, |m, g| tribar(m, g, "tierced_per_fess", false)),
    s("pales", 0.05, Bare, |m, g| tribar(m, g, "tierced_per_pale", false)),
    s("tribar_charged", 0.4, Charge, |m, g| tribar(m, g, "tierced_per_fess", true)),
    s("pales_charged", 0.4, Charge, |m, g| tribar(m, g, "tierced_per_pale", true)),
    s("bicolour", 0.1, Bare, bicolour),
    s("nordic", 0.15, Bare, nordic),
    s("nordic_canton", 0.45, Charge, nordic_canton),
    s("cross", 0.2, Bare, cross),
    s("canton_flag", 0.5, Charge, canton_flag),
    s("triangle", 0.4, Charge, triangle),
    s("disc", 0.35, Charge, disc),
    s("rays", 0.5, Charge, rays),
    s("corner_rays", 0.5, Charge, corner_rays),
    s("saltire", 0.3, Bare, saltire),
    s("diagonal", 0.45, Charge, diagonal),
    s("stripes", 0.45, Charge, stripes),
    s("band", 0.5, Charge, band),
    s("serrated", 0.2, Charge, serrated),
    s("lone_flag", 0.1, Charge, lone_flag),
    s("lozenge", 0.5, Charge, lozenge),
    s("star_ring", 0.4, Charge, star_ring),
    s("border", 0.4, Charge, border),
    s("wave", 0.45, Charge, wave),
    s("pall", 0.45, Charge, pall),
    s("hoist", 0.4, Charge, hoist),
    s("quarters", 0.6, Charge, quarters),
    s("waves_flag", 0.6, Charge, waves_flag),
    s("scene_flag", 0.65, Charge, scene_flag),
    s("jolly", 0.3, Charge, jolly),
    s("jolly_crossed", 0.45, Charge, jolly_crossed),
    // Seals and badges
    s("ring", 0.5, Round, ring),
    s("plain_ring", 0.25, Round, plain_ring),
    s("roped", 0.6, Round, roped),
    s("scene_ring", 0.8, Disc, scene_ring),
    s("orbit", 0.6, Charge, orbit),
    s("circled_badge", 0.5, Round, circled_badge),
    s("rosette", 0.5, Even, rosette),
    s("iconic", 0.45, Charge, iconic),
    s("topped", 0.5, Head, topped),
    s("mascot", 0.35, Charge, mascot),
    s("insignia", 0.45, Charge, insignia),
    s("flash", 0.6, Charge, flash),
    s("split_mark", 0.3, Charge, split_mark),
    s("landscape", 0.7, Charge, landscape),
    s("sign", 0.45, Charge, sign),
    s("label", 0.6, Charge, label),
    s("crest_top", 0.4, Head, crest_top),
    s("crest_stripes", 0.65, Head, crest_stripes),
    s("crest_party", 0.5, Head, crest_party),
    s("mon_wheel", 0.4, Round, mon_wheel),
    s("mon_lone", 0.1, Charge, mon_lone),
    s("mon_ring", 0.25, Round, mon_ring),
];

pub fn get(id: &str) -> Option<&'static Scheme> {
    ALL.iter().find(|s| s.id == id)
}

/// Nothing but the principal charge.
pub fn simple(m: &mut Maker, geom: &Geom) -> Coat {
    lone(m, geom)
}

// ---- Shared pieces ----

fn ord(kind: &str, fill: impl Into<Fill>, size: f64) -> Layer {
    Layer::ordinary(kind, fill).ord(|o| o.size = size)
}

fn lined(l: Layer, line: Line) -> Layer {
    l.ord(|o| o.line = line)
}

fn divided(kind: &str, line: Line, inks: &[Ink]) -> Coat {
    let mut c = Coat::divided(kind, inks.iter().map(|i| Fill::from(*i)).collect());
    c.division.line = line;
    c
}

fn striped_field(kind: &str, count: u32, inks: &[Ink]) -> Coat {
    let mut c = divided(kind, Line::default(), inks);
    c.division.count = count;
    c
}

fn outlined(l: Layer, ink: Ink, width: f64) -> Layer {
    l.grp(|g| g.outline = Stroke { ink, width })
}

fn add(coat: &mut Coat, l: Option<Layer>) {
    coat.layers.extend(l);
}

/// Region of a divided field, cut to the outline.
fn region(coat: &Coat, geom: &Geom, index: usize) -> Option<Geom> {
    let r = divisions::regions(&coat.division, geom).into_iter().find(|r| r.index == index)?;
    let p = boolean(&r.path, &geom.path, BoolOp::Intersect);
    (!p.elements().is_empty()).then(|| Geom::new(p, None))
}

/// Room inside one region, measured in the coordinates of the whole field.
fn room_in(coat: &Coat, geom: &Geom, index: usize) -> Room {
    match region(coat, geom, index) {
        Some(g) => Room::field(geom).within(g.path),
        None => Room::field(geom),
    }
}

/// Wide fields hold wide things; a single tall charge need not fill them.
fn wide(geom: &Geom) -> bool {
    geom.rect.width() > geom.rect.height() * 1.15
}

fn half_of(l: &Layer, geom: &Geom) -> Option<(Point, Vec2)> {
    let LayerKind::Charges(g) = &l.kind else { return None };
    let t = &g.transform;
    Some((geom.at(t.x, t.y), half(super::maker::aspect(&g.charge), t.stretch) * t.size * geom.unit))
}

/// Things that can stand in a landscape are planted on the ground instead of floating.
fn planted(l: Layer, geom: &Geom, ground: f64) -> Layer {
    let Some((_, h)) = half_of(&l, geom) else { return l };
    let mut l = l;
    if let Some(t) = l.transform_mut() {
        t.y = ground - h.y / geom.rect.height();
    }
    l
}

// ---- Arms ----

fn lone(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let l = m.principal(g, &c, if wide(g) { 0.8 } else { 0.94 });
    c.layers.push(l);
    c
}

/// Two and one, or in pale when the beast is long, in fess when it is tall.
fn threes(m: &mut Maker, id: &str) -> Arrangement {
    let a = m.aspect(id);
    if a > 1.45 {
        Arrangement::of("in_pale", if m.rng.chance(0.65) { 3 } else { 2 })
    } else if a < 0.42 {
        Arrangement::of("in_fess", 3)
    } else {
        Arrangement { rows: vec![2, 1], ..Arrangement::of("rows", 3) }
    }
}

fn triple(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let id = m.main.clone();
    let arr = if wide(g) && m.aspect(&id) <= 1.45 { Arrangement::of("in_fess", 3) } else { threes(m, &id) };
    let l = m.group(g, &Room::field(g), &id, m.ink.figure, arr, 0.7);
    add(&mut c, l);
    c
}

fn bare_ordinary(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let kind = *m.rng.weighted(&[(4.0, "fess"), (4.0, "bend"), (4.0, "chevron"), (3.0, "cross"), (3.0, "saltire"), (3.0, "pale"), (2.0, "pall"),
        (2.0, "chief"), (1.0, "bend_sinister"), (1.0, "fret"), (1.0, "pile"), (1.0, "bars"), (1.0, "chevrons"), (1.0, "bendlets")]);
    let (kind, count) = match kind {
        "bars" => ("bar", 2),
        "chevrons" => ("chevronel", 3),
        "bendlets" => ("bendlet", 3),
        k => (k, 1),
    };
    let line = if count > 1 { Line::default() } else { m.line() };
    let plain = line.kind == "plain";
    let fancy = m.rng.f64();
    let mut l = lined(ord(kind, m.fur(m.ink.figure, 0.2), 1.0), line).ord(|o| o.count = count);
    let can = ordinaries::supports(kind);
    if plain && count == 1 && fancy < 0.2 + 0.4 * m.complexity {
        l = l.ord(|o| match (can.cotises, fancy < 0.12, can.voided) {
            (true, false, _) => (o.size, o.cotises) = (0.75, 1),
            (_, true, _) => o.edge = Stroke { ink: m.ink.other, width: 0.02 },
            _ => {}
        });
        // An edge in a colour like the field's would only blur the ordinary.
        l = l.ord(|o| if m.ink.other == m.ink.field { o.edge.width = 0.0 });
    }
    c.layers.push(l);
    let _ = g;
    c
}

const PARTITIONS: &[(f64, &str)] = &[
    (5.0, "per_pale"), (3.0, "per_fess"), (3.0, "per_bend"), (2.0, "per_bend_sinister"), (2.0, "quarterly"), (2.0, "per_saltire"), (1.5, "per_chevron"),
];

fn party(m: &mut Maker, g: &Geom) -> Coat {
    let kind = *m.rng.weighted(PARTITIONS);
    let line = m.line();
    let mut c = if m.ink.other == m.ink.field { Coat::plain(m.ground()) } else { divided(kind, line, &[m.ink.field, m.ink.other]) };
    let l = m.principal(g, &c, if wide(g) { 0.8 } else { 0.9 });
    c.layers.push(l);
    c
}

/// Field and charge swap colours along the partition line.
fn countered(m: &mut Maker, g: &Geom) -> Coat {
    let kind = *m.rng.weighted(&[(5.0, "per_pale"), (2.0, "per_fess"), (2.0, "per_bend"), (1.0, "per_bend_sinister")]);
    let line = m.line();
    let mut c = divided(kind, line, &[m.ink.field, m.ink.figure]);
    let l = m.principal(g, &c, 0.9).grp(|g| g.counterchanged = true);
    c.layers.push(l);
    c
}

fn striped(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let kind = *m.rng.weighted(&[(4.0, "barry"), (3.0, "paly"), (3.0, "bendy"), (3.0, "chequy"), (3.0, "lozengy"), (2.0, "gyronny"), (1.0, "chevronny"),
        (1.0, "fusily"), (1.0, "barry_wavy")]);
    let (kind, line) = if kind == "barry_wavy" { ("barry", Line::from("wavy")) } else { (kind, Line::default()) };
    let n = match kind {
        "gyronny" => 8,
        "chequy" | "lozengy" | "fusily" => *m.rng.pick(&[6, 7, 8]),
        _ => *m.rng.pick(&[6, 6, 8, 5]),
    };
    let mut c = striped_field(kind, n, &[a, b]);
    c.division.line = line;
    // A third colour on top holds the charge; with only two the stripes stay alone.
    if k == a {
        return c;
    }
    let top = match *m.rng.weighted(&[(3.0, "chief"), (3.0, "bend"), (2.0, "escutcheon"), (1.0, "fess"), (1.5, "canton")]) {
        "bend" => ord("bend", k, 1.1),
        "chief" => ord("chief", k, 1.15),
        "canton" => ord("canton", k, 1.15),
        "fess" => ord("fess", k, 1.1),
        _ => ord("escutcheon", k, 1.15),
    };
    let on = Room::on(g, &top);
    let LayerKind::Ordinary(o) = &top.kind else { return c };
    let arr = match o.kind.as_str() {
        "bend" => Some("in_bend"),
        "chief" | "fess" => Some("in_fess"),
        _ => None,
    };
    c.layers.push(top);
    let charge = match arr {
        Some(arr) => {
            let id = m.either(0.4);
            m.along(g, &on, &id, b, arr)
        }
        None => Some(m.one(g, &on, &m.main, b, 0.6)),
    };
    add(&mut c, charge);
    c
}

struct Livery3 {
    a: Ink,
    b: Ink,
    c: Ink,
}

fn inks(m: &Maker) -> Livery3 {
    Livery3 { a: m.ink.field, b: m.ink.figure, c: m.ink.other }
}

fn between(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let b = m.ink.figure;
    let id = m.either(0.6);
    let long = m.aspect(&id) > 1.5;
    let options: &[(f64, (&str, f64, &str, u32))] = if wide(g) {
        &[(3.0, ("pale", 0.8, "in_fess", 2)), (3.0, ("bend", 0.8, "in_bend_sinister", 2)), (3.0, ("cross", 0.7, "corners", 4)), (2.0, ("saltire", 0.75, "in_cross", 4))]
    } else {
        &[(5.0, ("chevron", 0.85, "rows", 3)), (4.0, ("fess", 0.8, "rows", 3)), (4.0, ("bend", 0.85, "in_bend_sinister", 2)),
            (2.0, ("saltire", 0.75, "in_cross", 4)), (2.0, ("cross", 0.65, "in_saltire", 4)), (1.5, ("pale", 0.8, "in_fess", 2)), (1.0, ("cotised", 0.55, "in_bend_sinister", 2))]
    };
    let (mut kind, size, arr, n) = *m.rng.weighted(options);
    if long && matches!(arr, "in_cross" | "in_saltire" | "corners") {
        kind = "fess";
    }
    let cotised = kind == "cotised";
    if cotised {
        kind = "bend";
    }
    let line = if cotised { Line::default() } else { m.line() };
    let top = lined(ord(kind, m.fur(b, 0.25), size), line).ord(|o| o.cotises = cotised.into());
    let charges = Arrangement { rows: if arr == "rows" { vec![2, 1] } else { vec![] }, ..Arrangement::of(if kind == "fess" { "rows" } else { arr }, if kind == "fess" { 3 } else { n }) };
    c.layers.push(top);
    let room = Room::free(g, &c);
    let l = m.group(g, &room, &id, b, charges, 0.7);
    add(&mut c, l);
    if m.complexity > 0.55 && m.rng.chance(0.6) && matches!(kind, "chevron" | "fess" | "bend") && !cotised {
        charge_ordinary(m, g, &mut c, 0);
    }
    c
}

/// Puts small charges on the ordinary at `index`.
fn charge_ordinary(m: &mut Maker, g: &Geom, c: &mut Coat, index: usize) {
    let on = Room::on(g, &c.layers[index]);
    let LayerKind::Ordinary(o) = &c.layers[index].kind else { return };
    let arr = match o.kind.as_str() {
        "bend" => "in_bend",
        "bend_sinister" => "in_bend_sinister",
        "pale" => "in_pale",
        "chevron" => "in_chevron",
        _ => "in_fess",
    };
    let ink = if o.fill.main_ink() == m.ink.figure && m.rng.chance(0.5) { m.ink.other } else { m.ink.field };
    let id = m.small.clone();
    let l = if arr == "in_chevron" {
        let n = if m.rng.chance(0.7) { 3 } else { 5 };
        let at = fraction(g, on.center);
        m.group_at(g, &on, &id, ink, Arrangement::of(arr, n), (at.0, at.1, 0.75))
    } else {
        m.along(g, &on, &id, ink, arr)
    };
    add(c, l);
}

fn charged(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let kind = *m.rng.weighted(&[(4.0, "fess"), (4.0, "bend"), (3.0, "pale"), (3.0, "cross"), (2.0, "escutcheon"), (2.0, "chief"), (1.0, "pile")]);
    let line = m.line();
    let b = m.ink.figure;
    let on_top = if m.rng.chance(0.5) { m.ink.other } else { m.ink.field };
    let size = match kind {
        "cross" => 1.15,
        "escutcheon" => 1.45,
        "chief" => 1.3,
        "pile" => 1.15,
        _ => 1.3,
    };
    c.layers.push(lined(ord(kind, b, size), line));
    match kind {
        "fess" | "bend" | "chief" => {
            // Long beasts lie alone on a fess; compact charges come in threes.
            let id = if m.aspect(&m.main) < 1.4 { m.either(0.55) } else { m.either(0.0) };
            let on = Room::on(g, &c.layers[0]);
            let l = m.along(g, &on, &id, on_top, if kind == "bend" { "in_bend" } else { "in_fess" });
            add(&mut c, l);
        }
        "pale" => {
            let on = Room::on(g, &c.layers[0]);
            let id = m.main.clone();
            let l = if m.aspect(&id) < 0.5 { Some(m.one(g, &on, &id, on_top, 0.95)) } else { m.group_at(g, &on, &m.small, on_top, Arrangement::of("in_pale", 3), (0.5, 0.5, 0.7)) };
            add(&mut c, l);
        }
        "cross" => {
            // On a cross the middle is the seat of honour.
            let (x, y) = fraction(g, g.center);
            let on = Room::on(g, &c.layers[0]);
            let id = m.small.clone();
            let id = if m.wanted { m.main.clone() } else { id };
            let n = if m.rng.chance(0.6) { 5 } else { 1 };
            let l = if n == 5 { m.group_at(g, &on, &id, on_top, Arrangement::of("in_cross", 5), (x, y, 0.75)) } else { Some(m.one(g, &on, &id, on_top, 0.3)) };
            add(&mut c, l);
        }
        _ => {
            let on = Room::on(g, &c.layers[0]);
            let l = m.one(g, &on, &m.main, on_top, 0.8);
            c.layers.push(l);
        }
    }
    c
}

fn chief(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let line = m.line();
    let kind = if m.rng.chance(0.12) { "chief_enarched" } else { "chief" };
    let fill = m.fur(m.ink.figure, 0.2);
    let bare = matches!(fill, Fill::Pattern { .. });
    c.layers.push(lined(ord(kind, fill, 1.1), line));
    let l = m.principal(g, &c, 0.85);
    c.layers.push(l);
    if !bare {
        charge_ordinary(m, g, &mut c, 0);
    }
    c
}

/// Per fess: small charges above, the principal one below.
fn stacked(m: &mut Maker, g: &Geom) -> Coat {
    let line = m.line();
    let mut c = divided("per_fess", line, &[m.ink.field, m.ink.other]);
    let up = m.rng.chance(0.5);
    c.division.offset = if up { 0.14 } else { -0.2 };
    let (big, little) = if up { (0, 1) } else { (1, 0) };
    let l = m.one(g, &room_in(&c, g, big), &m.main, m.ink.figure, 0.8);
    c.layers.push(l);
    let id = m.small.clone();
    let l = m.along(g, &room_in(&c, g, little), &id, m.ink.figure, "in_fess");
    add(&mut c, l);
    c
}

fn bordered(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let line = m.line();
    let rich = m.rng.chance(0.25 + 0.6 * m.complexity);
    let kind = if rich { "bordure" } else { *m.rng.pick(&["bordure", "bordure", "orle"]) };
    let size = if rich { 1.3 } else { 1.0 };
    c.layers.push(lined(ord(kind, m.ink.figure, size), if rich { Line::default() } else { line }));
    let l = m.principal(g, &c, 0.8);
    c.layers.push(l);
    if rich {
        let on = Room::on(g, &c.layers[0]);
        let id = m.small.clone();
        let ink = if m.rng.chance(0.5) { m.ink.other } else { m.ink.field };
        if let Some(l) = around(m, g, &on, &id, ink, 0.065) {
            c.layers.push(l);
        }
    }
    c
}

/// Eight small charges on a border.
fn around(m: &Maker, g: &Geom, on: &Room, id: &str, ink: Ink, size: f64) -> Option<Layer> {
    let mut l = Layer::charge(id, ink).grp(|c| {
        c.arrangement = Arrangement::of("in_orle", 8);
        (c.transform.x, c.transform.y) = fraction(g, g.center);
    });
    // Push the ring outwards until it lies on the border.
    let LayerKind::Charges(c) = &mut l.kind else { return None };
    let h = half(m.aspect(id), 1.0);
    let mut best = (0.0, 1.0, 0.7);
    for spread in [0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4] {
        for area in [0.7, 0.8, 0.9] {
            (c.arrangement.spread, c.transform.size) = (spread, area);
            let places = crate::arrange::places(&c.arrangement, &c.transform, g, m.aspect(id));
            let fit = places.iter().map(|p| on.fits(p.center, h)).fold(f64::INFINITY, f64::min);
            let own = places.first().map_or(1.0, |p| p.size);
            if fit.is_finite() && fit > best.0 {
                best = (fit, spread, area);
                c.arrangement.item = (fit * 1.15).min(size * 1.6 * g.unit) / own;
            }
        }
    }
    if best.0 < size * 0.7 * g.unit {
        return None;
    }
    (c.arrangement.spread, c.transform.size) = (best.1, best.2);
    Some(l)
}

fn tressured(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let kind = if m.rng.chance(0.6) { "tressure_flory" } else { "tressure" };
    c.layers.push(ord(kind, m.ink.figure, 1.0));
    // The tressure's outline is all gaps; keep to the middle of the field.
    let mut l = m.one(g, &Room::field(g), &m.main, m.ink.figure, 0.9);
    if let Some(t) = l.transform_mut() {
        t.size *= if kind == "tressure" { 0.76 } else { 0.68 };
    }
    c.layers.push(l);
    c
}

fn pile(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let line = m.line();
    c.layers.push(lined(ord("pile", m.ink.figure, 1.35), line));
    let on = Room::on(g, &c.layers[0]);
    let ink = if m.rng.chance(0.5) { m.ink.other } else { m.ink.field };
    let l = m.one(g, &on, &m.main, ink, 0.6);
    c.layers.push(l);
    if m.complexity > 0.4 {
        let (y, id) = (0.68, m.small.clone());
        let l = m.group_at(g, &Room::free(g, &c), &id, m.ink.figure, Arrangement::of("in_fess", 2), (0.5, y, 0.7));
        add(&mut c, l.filter(|l| copy_size(m, g, l) > 0.11));
    }
    c
}

/// Size of the copies in a group, in fractions of the unit.
fn copy_size(m: &Maker, g: &Geom, l: &Layer) -> f64 {
    let LayerKind::Charges(c) = &l.kind else { return 0.0 };
    crate::arrange::places(&c.arrangement, &c.transform, g, m.aspect(&c.charge)).first().map_or(0.0, |p| p.size / g.unit)
}

fn flaunches(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    c.layers.push(ord("flaunches", m.ink.figure, 1.0));
    let l = m.principal(g, &c, 0.85);
    c.layers.push(l);
    let on = Room::on(g, &c.layers[0]);
    let (_, y) = fraction(g, g.center);
    if m.rng.chance(0.4 + m.complexity * 0.5) {
        let l = m.group_at(g, &on, &m.small, m.ink.field, Arrangement::of("flanking", 2), (0.5, y, 0.78));
        add(&mut c, l);
    }
    c
}

/// Per chevron: two above, one below.
fn chevron_field(m: &mut Maker, g: &Geom) -> Coat {
    let line = m.line();
    let mut c = divided("per_chevron", line, &[m.ink.field, m.ink.other]);
    let below = m.one(g, &room_in(&c, g, 1), &m.main, m.ink.figure, 0.6);
    let id = m.either(0.4);
    let above = m.group_at(g, &room_in(&c, g, 0), &id, m.ink.figure, Arrangement::of("in_fess", 2), (0.5, 0.25, 0.75));
    c.layers.push(below);
    add(&mut c, above);
    c
}

/// A field strewn with small charges behind one that differs from both.
fn semy(m: &mut Maker, g: &Geom) -> Coat {
    let kind = *m.rng.weighted(&[(4.0, "semy_de_lis"), (3.0, "crusily"), (2.0, "crusily_fitchy"), (2.0, "billety"), (2.0, "mullety"), (1.0, "estoilly"),
        (1.0, "trefly"), (1.0, "goutty"), (1.0, "bezanty")]);
    let (a, b) = (m.ink.field, m.ink.figure);
    let strewn = Fill::pattern(kind, a, b);
    // The charge sits on a plain chief, canton or inescutcheon, or stands alone in the companion colour.
    let mut c = Coat::plain(strewn);
    let hold = *m.rng.pick(&["chief", "escutcheon", "bend", "bordure"]);
    if m.ink.other == a {
        return c;
    }
    if hold == "bordure" {
        c = m.flat();
        c.layers.push(ord("bordure", Fill::pattern(kind, m.ink.other, b), 1.35));
        let l = m.principal(g, &c, 0.8);
        c.layers.push(l);
        return c;
    }
    c.layers.push(ord(hold, m.ink.other, if hold == "escutcheon" { 1.4 } else { 1.2 }));
    let on = Room::on(g, &c.layers[0]);
    let l = match hold {
        "chief" => m.along(g, &on, &m.main.clone(), b, "in_fess"),
        "bend" => m.along(g, &on, &m.small.clone(), b, "in_bend"),
        _ => Some(m.one(g, &on, &m.main, b, 0.7)),
    };
    add(&mut c, l);
    c
}

fn canton(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let bars = m.rng.chance(0.5);
    let l = if bars { ord("bar", m.ink.figure, 0.75).ord(|o| o.count = 3) } else { ord("bend", m.ink.figure, 1.0) };
    c.layers.push(l);
    c.layers.push(ord("canton", if bars { m.ink.other } else { m.ink.figure }, 1.15));
    let on = Room::on(g, &c.layers[1]);
    let ink = if bars { m.ink.figure } else { m.ink.field };
    let l = m.one(g, &on, &m.main, ink, 0.4);
    c.layers.push(l);
    c
}

/// Two long things in saltire with something in the angles.
fn crossed(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let a = m.aspect(&m.main);
    let slim = if a < 0.45 { m.main.clone() } else { crossing(m) };
    let (x, y) = fraction(g, g.center);
    let reach = g.rect.height().min(g.rect.width() * 1.2) / g.unit;
    for flip in [false, true] {
        let l = Layer::charge(&slim, m.ink.figure).at(x, y, 0.86 * reach).grp(|g| {
            g.transform.rotate = if flip { -42.0 } else { 42.0 };
            g.transform.flip_x = flip;
        });
        c.layers.push(l);
    }
    let above = if slim == m.main { m.small.clone() } else { m.main.clone() };
    let mut room = Room::field(g);
    for deg in [42.0f64, -42.0] {
        let turn = kurbo::Affine::rotate_about(deg.to_radians(), g.center);
        let h = half(m.aspect(&slim), 1.0) * (0.86 * reach * g.unit);
        room.avoid(turn * kurbo::Shape::to_path(&kurbo::Rect::from_center_size(g.center, (2.0 * h.x, 2.0 * h.y)), 0.1));
    }
    if m.complexity > 0.3 || slim != m.main {
        let l = m.one(g, &room, &above, m.ink.figure, 0.42);
        c.layers.push(l);
    }
    if m.complexity > 0.6 {
        let l = m.group(g, &room, &m.small, m.ink.figure, Arrangement::of("in_fess", 2), 0.8);
        add(&mut c, l);
    }
    c
}

/// Something slim to cross behind a principal charge that is not.
fn crossing(m: &mut Maker) -> String {
    let list = match m.theme.info.id {
        "abbey" => "key*3 crosier*3",
        "guild" => "axe key sword mallet",
        "orc_warband" | "dwarven" => "axe*3 mace spear",
        "necromancer" => "bone*3 sword key scythe",
        "german_city" => "key*4 sword*2 axe",
        "french_commune" | "italian_comune" => "key*3 sword*2 palm_frond",
        _ => "sword*5 key*2 arrow*2 spear axe",
    };
    let v: Vec<_> = super::themes::words(list).into_iter().filter(|w| crate::charges::get(w.1).is_some()).collect();
    m.rng.weighted(&v).to_string()
}

/// A building, tree or beast on the ground.
fn scene(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ink.field);
    let b = m.ink.figure;
    let ground = *m.rng.weighted(&[(4.0, "mount"), (3.0, "water"), (2.0, "trimount"), (2.0, "waves"), (1.0, "hills")]);
    let ink = if ground == "waves" || ground == "water" { m.ink.other } else { b };
    let ink = if ink == m.ink.field { b } else { ink };
    let base = ord(ground, ink, 1.0);
    let top = Room::on(g, &base);
    c.layers.push(base);
    let mut chief = m.complexity > 0.5 && m.rng.chance(0.7);
    if chief {
        c.layers.push(ord("chief", b, 0.95));
    }
    let mut l = m.principal(g, &c, 0.8);
    if chief && l.transform().is_some_and(|t| t.size < 0.36) {
        // Too crowded: the scene matters more than the chief.
        c.layers.pop();
        chief = false;
        l = m.principal(g, &c, 0.8);
    }
    // On a mount of its own colour the charge stands; on water it floats just above.
    let l = if ground == "mount" {
        let y = summit(g, &top);
        planted(l, g, y + 0.015)
    } else {
        l
    };
    c.layers.push(l);
    if chief {
        charge_ordinary(m, g, &mut c, 1);
    }
    c
}

/// Height of the top of an area on the axis, as a fraction of the box.
fn summit(g: &Geom, area: &Room) -> f64 {
    let x = g.center.x;
    (0..200).map(|i| i as f64 / 200.0).find(|f| area.contains(Point::new(x, g.rect.y0 + g.rect.height() * f))).unwrap_or(0.8)
}

fn waves(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = Coat::plain(m.ground());
    // Barry wavy in base, the sign for a river town.
    let mut base = Inset { shape: Shape::of("flag"), ..Default::default() };
    base.coat = Box::new(striped_field("barry", 6, &[b, if k == a { a } else { k }]));
    base.coat.division.line = "wavy".into();
    let depth = 0.32;
    let w = g.rect.width() / g.unit * 1.04;
    base.shape.ratio = g.rect.width() * 1.04 / (g.rect.height() * depth);
    base.transform = Transform { x: 0.5, y: 1.0 - depth / 2.0, size: w, ..Default::default() };
    let line = g.rect.y1 - g.rect.height() * depth;
    c.layers.push(Layer::new(LayerKind::Inset(base)).named("River"));
    let mut room = Room::field(g);
    room.avoid(kurbo::Shape::to_path(&kurbo::Rect::new(g.rect.x0 - 9.0, line, g.rect.x1 + 9.0, g.rect.y1 + 9.0), 0.1));
    let l = m.one(g, &room, &m.main, b, 0.85);
    c.layers.push(l);
    c
}

/// Ship in base, beast in chief.
fn galley(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = divided("per_fess", Line::default(), &[m.ink.field, m.ink.other]);
    let line = m.line();
    c.division.line = line;
    let up = m.one(g, &room_in(&c, g, 0), &m.main, m.ink.figure, 0.7);
    let ship = if m.main == "lymphad" { m.small.clone() } else { "lymphad".into() };
    let down = m.one(g, &room_in(&c, g, 1), &ship, m.ink.figure, 0.6);
    c.layers.extend([up, down]);
    c
}

/// A house mark: one simple thing with another in or above it.
fn mark(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let b = m.ink.figure;
    let second = if m.rng.chance(0.4) && m.ink.other != m.ink.field { b } else { m.ink.figure };
    let hollow = matches!(m.main.as_str(), "horseshoe" | "lucky_horseshoe" | "crescent" | "cow_horns" | "chain_ring" | "annulet");
    let l = m.principal(g, &c, 0.78);
    let Some((at, h)) = half_of(&l, g) else { return c };
    if hollow {
        let rise = if m.main == "crescent" { -0.12 } else { 0.0 };
        let (x, y) = fraction(g, at + Vec2::new(0.0, h.y * rise));
        let size = h.y.min(h.x) * 0.95 / g.unit;
        c.layers.push(l);
        c.layers.push(Layer::charge(&m.small, second).at(x, y, size));
        return c;
    }
    let l = m.principal(g, &c, 0.7);
    let l = planted(l, g, 0.88);
    let Some((at, h)) = half_of(&l, g) else { return c };
    let mut room = Room::field(g);
    room.avoid_ellipse(at, h * 0.94);
    c.layers.push(l);
    // Something spindly would be lost above a large charge.
    if m.aspect(&m.small) < 0.5 && !m.wanted {
        m.small = "cross_paty".into();
    }
    let slim = h.x < h.y * 0.6;
    let extra = if slim {
        m.group(g, &room, &m.small, second, Arrangement::of("in_fess", 2), 0.75)
    } else {
        Some(m.one(g, &room, &m.small, second, 0.3)).filter(|l| l.transform().is_some_and(|t| t.size > 0.1))
    };
    add(&mut c, extra);
    c
}

/// The principal charge inside a ring of small ones.
fn circled(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let (x, y) = fraction(g, g.center);
    let radius = inner_radius(g);
    let n = *m.rng.pick(&[7, 8, 9, 10, 12]);
    let id = m.small.clone();
    // Leaves and stars turn with the ring, beasts and bells do not.
    let follow = m.aspect(&id) < 1.2 && !["skull", "raven", "anvil", "castle"].iter().any(|w| id.contains(w));
    let copy = if n > 9 { 0.28 } else { 0.33 } * radius;
    let ring = ring_of(m, g, Layer::charge(&id, m.ink.figure).at(x, y, radius * 1.8), (radius - 0.03 - copy * 0.55, copy), n, follow);
    let h = half(m.aspect(&m.main), 1.0);
    let inner = radius - 0.05 - copy * 1.25;
    let size = inner / (h.x.powi(3) + h.y.powi(3)).cbrt();
    c.layers.push(Layer::charge(&m.main, m.ink.figure).at(x, y, size));
    c.layers.push(ring);
    c
}

/// Arranges a layer in a circle of a given radius with copies of a given size, both in fractions
/// of the unit.
fn ring_of(m: &Maker, g: &Geom, l: Layer, (radius, copy): (f64, f64), n: u32, follow: bool) -> Layer {
    let mut l = l;
    if let LayerKind::Charges(c) = &mut l.kind {
        c.arrangement = Arrangement { follow, item: 0.5, ..Arrangement::of("circle", n) };
        for _ in 0..3 {
            let places = crate::arrange::places(&c.arrangement, &c.transform, g, m.aspect(&c.charge));
            let Some(p) = places.first() else { break };
            let now = (p.center - g.center).hypot() / g.unit;
            c.transform.size *= (radius / now.max(1e-3)).clamp(0.3, 3.0);
            c.arrangement.item *= (copy * g.unit / p.size.max(1e-3) / (radius / now.max(1e-3))).clamp(0.1, 5.0);
        }
    }
    l
}

/// The field parted like an open cloak.
fn mantled(m: &mut Maker, g: &Geom) -> Coat {
    let kind = *m.rng.pick(&["mantele", "chausse_ploye", "vetu", "chape", "chausse"]);
    let mut c = divided(kind, Line::default(), &[m.ink.field, m.ink.other]);
    let l = m.one(g, &room_in(&c, g, 0), &m.main, m.ink.figure, 0.8);
    c.layers.push(l);
    if matches!(kind, "mantele" | "chape") {
        let side = room_in(&c, g, 1);
        let other = room_in(&c, g, 2);
        for r in [side, other] {
            let l = m.spot(g, &r, &m.small, m.ink.figure, 0.2, true);
            if l.transform().is_some_and(|t| t.size > 0.08) {
                c.layers.push(l);
            }
        }
    }
    c
}

/// Torn and jagged.
fn rags(m: &mut Maker, g: &Geom) -> Coat {
    let line = if m.lines.is_empty() { "indented" } else { *m.rng.weighted(&m.lines) };
    let line = Line { depth: 1.5, scale: 1.3, ..line.into() };
    let kind = *m.rng.pick(&["base", "chief", "base", "bordure"]);
    let mut c = m.flat();
    c.layers.push(lined(ord(kind, m.ink.figure, if kind == "bordure" { 0.8 } else { 1.0 }), line));
    let l = m.principal(g, &c, 0.85);
    c.layers.push(l);
    c
}

/// The usual arms of learning: a chevron between stars, or a book under a chief.
fn learned(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let b = m.ink.figure;
    if m.rng.chance(0.45) {
        let line = m.line();
        c.layers.push(lined(ord("chevron", b, 0.8), line));
        let rows = Arrangement { rows: vec![2, 1], ..Arrangement::of("rows", 3) };
        let l = m.group(g, &Room::free(g, &c), &m.small, b, rows, 0.7);
        add(&mut c, l);
        return c;
    }
    c.layers.push(ord("chief", b, 1.05));
    let book = m.rng.chance(0.6) && m.main != "open_book";
    let (low, high) = if book { ("open_book".into(), m.main.clone()) } else { (m.main.clone(), m.small.clone()) };
    let l = m.one(g, &Room::free(g, &c), &low, b, 0.85);
    c.layers.push(l);
    let on = Room::on(g, &c.layers[0]);
    let l = m.along(g, &on, &high, m.ink.field, "in_fess");
    add(&mut c, l);
    c
}

/// Arms for one quarter: a plain design in the maker's colours, turned round for the second.
fn quarter(m: &mut Maker, g: &Geom, main: bool) -> Coat {
    let saved = (m.ink, m.main.clone());
    if !main {
        // The same colours the other way round, or the companion as the field.
        let i = m.ink;
        m.ink = if i.other != i.field { super::maker::Livery { field: i.other, figure: i.figure, other: i.field } } else { super::maker::Livery { field: i.figure, figure: i.field, other: i.figure } };
        m.main = m.small.clone();
    }
    let id = if main { "lone" } else { *m.rng.weighted(&[(3.0, "lone"), (3.0, "triple"), (2.0, "bare_ordinary"), (1.5, "striped_plain")]) };
    let c = if id == "striped_plain" {
        let kind = *m.rng.pick(&["barry", "paly", "bendy", "chequy", "lozengy"]);
        striped_field(kind, 6, &[m.ink.field, m.ink.figure])
    } else {
        match get(id) {
            Some(s) => s.build(m, g),
            None => m.flat(),
        }
    };
    (m.ink, m.main) = saved;
    c
}

fn nest(m: &mut Maker, g: &Geom, kind: &str) -> Coat {
    let mut c = Coat::divided(kind, vec![m.ink.field.into(), m.ink.other.into()]);
    let first = region(&c, g, 0).unwrap_or_else(|| g.clone());
    // The narrower quarter in base decides how large things may be.
    let second = region(&c, g, if kind == "quarterly" { 2 } else { 1 }).unwrap_or_else(|| g.clone());
    let (one, two) = (quarter(m, &first, true), quarter(m, &second, false));
    c.parts[0].coat = Some(Box::new(one));
    c.parts[1].coat = Some(Box::new(two));
    c
}

fn quarterly(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = nest(m, g, "quarterly");
    // Each design appears twice, and the quarters in base are narrower.
    for (part, low) in [(0, 3), (1, 2)] {
        let (Some(high), Some(low)) = (region(&c, g, part), region(&c, g, low)) else { continue };
        if let Some(coat) = &mut c.parts[part].coat {
            fit_both(coat, &high, &low);
        }
    }
    c
}

/// Places single charges where they fit two fields, meeting halfway between the two best spots.
fn fit_both(coat: &mut Coat, high: &Geom, low: &Geom) {
    let rooms = [high, low].map(|g| (g, Room::free(g, coat)));
    for l in &mut coat.layers {
        let LayerKind::Charges(c) = &mut l.kind else { continue };
        if c.arrangement.kind != "single" {
            continue;
        }
        let h = half(super::maker::aspect(&c.charge), 1.0);
        let spots: Vec<_> = rooms.iter().map(|(g, r)| r.best(g, h, true)).collect();
        let (x, y) = ((spots[0].0 + 2.0 * spots[1].0) / 3.0, (spots[0].1 + 2.0 * spots[1].1) / 3.0);
        let size = rooms.iter().map(|(g, r)| r.fits(g.at(x, y), h) / g.unit).fold(f64::INFINITY, f64::min);
        if size > 0.1 {
            (c.transform.x, c.transform.y, c.transform.size) = (x, y, size.min(0.95));
        }
    }
}

fn impaled(m: &mut Maker, g: &Geom) -> Coat {
    nest(m, g, "per_pale")
}

/// Quarters, or a semy or striped field, with an inescutcheon over all.
fn heart(m: &mut Maker, g: &Geom) -> Coat {
    let main = m.main.clone();
    let mut c = if m.rng.chance(0.7) {
        // Quarters show the companions; the principal charge is kept for the heart.
        m.main = m.small.clone();
        let mut c = quarterly(m, g);
        // Quarters must not hide under the heart.
        for p in &mut c.parts {
            for l in p.coat.iter_mut().flat_map(|c| &mut c.layers) {
                if let LayerKind::Charges(g) = &mut l.kind {
                    g.transform.size *= 0.86;
                }
            }
        }
        c
    } else {
        striped_field(m.rng.pick(&["paly", "bendy", "lozengy"]), 8, &[m.ink.other, m.ink.figure])
    };
    m.main = main;
    let i = m.ink;
    let small = Shape::of(if m.theme.shapes.contains("spanish") { "spanish" } else { "heater" });
    let sg = crate::shapes::geom(&small);
    let inner = lone(m, &sg);
    let (x, y) = fraction(g, g.center);
    let l = Layer::new(LayerKind::Inset(Inset {
        shape: small,
        coat: Box::new(inner),
        transform: Transform { x, y, size: 0.44, ..Default::default() },
        edge: Stroke { ink: i.figure, width: 0.014 },
    }));
    c.layers.push(l);
    c
}

/// Everything at once, in good order: an ordinary between charges, charged itself, and a chief.
fn grand(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = Coat::plain(m.ground());
    let b = m.ink.figure;
    let line = m.line();
    c.layers.push(ord("chief", b, 0.95));
    let kind = *m.rng.weighted(&[(4.0, "chevron"), (3.0, "fess"), (2.0, "bordure")]);
    if kind == "bordure" {
        c.layers.insert(0, lined(ord("bordure", b, 0.75), line));
        let l = m.principal(g, &c, 0.7);
        c.layers.push(l);
        charge_ordinary(m, g, &mut c, 1);
        return c;
    }
    c.layers.push(lined(ord(kind, b, 0.62), line).ord(|o| o.offset = (0.0, if kind == "chevron" { 0.14 } else { 0.1 })));
    let room = Room::free(g, &c);
    let pair = Arrangement { rows: vec![2, 1], ..Arrangement::of("rows", 3) };
    let id = if m.aspect(&m.main) < 1.4 { m.main.clone() } else { m.small.clone() };
    let l = m.group_at(g, &room, &id, b, pair, (0.5, 0.6, 0.6));
    if l.is_none() {
        c.layers.pop();
        let l = m.principal(g, &c, 0.8);
        c.layers.push(l);
    }
    add(&mut c, l);
    charge_ordinary(m, g, &mut c, 0);
    c
}

// ---- Flags ----

fn weights(m: &mut Maker, charged: bool) -> Vec<f64> {
    let list: &[(f64, [f64; 3])] = if charged {
        &[(2.0, [1.0, 1.0, 1.0]), (4.0, [1.0, 2.0, 1.0]), (1.0, [2.0, 3.0, 2.0])]
    } else {
        &[(6.0, [1.0, 1.0, 1.0]), (2.0, [2.0, 1.0, 2.0]), (2.0, [2.0, 1.0, 1.0]), (1.0, [1.0, 2.0, 1.0]), (1.0, [3.0, 1.0, 1.0])]
    };
    m.rng.weighted(list).to_vec()
}

fn tribar(m: &mut Maker, g: &Geom, kind: &str, emblem: bool) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = divided(kind, Line::default(), &[a, b, k]);
    c.division.weights = weights(m, emblem);
    if emblem {
        let ink = if m.rng.chance(0.5) { a } else { k };
        let room = room_in(&c, g, 1);
        let l = m.one(g, &room, &m.main, ink, 0.6);
        c.layers.push(l);
    }
    c
}

fn bicolour(m: &mut Maker, _: &Geom) -> Coat {
    let kind = *m.rng.weighted(&[(4.0, "per_fess"), (3.0, "per_pale"), (2.0, "per_bend_sinister"), (1.0, "per_bend")]);
    divided(kind, Line::default(), &[m.ink.field, m.ink.figure])
}

fn nordic(m: &mut Maker, _: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = Coat::plain(a);
    let l = if k != a && m.rng.chance(0.55) { ord("nordic_cross", k, 0.8).ord(|o| o.edge = Stroke { ink: b, width: 0.05 }) } else { ord("nordic_cross", b, 1.1) };
    c.layers.push(l);
    c
}

fn nordic_canton(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    c.layers.push(ord("nordic_cross", m.ink.figure, 1.0));
    let mut room = Room::free(g, &c);
    // Upper hoist quarter only.
    let r = g.rect;
    room.avoid(kurbo::Shape::to_path(&kurbo::Rect::new(r.x0 + r.width() * 0.36, r.y0, r.x1, r.y1), 0.1));
    room.avoid(kurbo::Shape::to_path(&kurbo::Rect::new(r.x0, r.center().y, r.x1, r.y1), 0.1));
    let l = m.spot(g, &room, &m.main, m.ink.figure, 0.4, true);
    c.layers.push(l);
    c
}

fn cross(m: &mut Maker, _: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let l = if k != a && m.rng.chance(0.6) { ord("st_george_cross", k, 0.75).ord(|o| o.edge = Stroke { ink: b, width: 0.045 }) } else { ord("st_george_cross", b, 1.0) };
    Coat::plain(a).with(l)
}

fn canton_flag(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = if m.rng.chance(0.6) {
        let n = *m.rng.pick(&[5, 7, 9, 11, 13]);
        striped_field("canton_stripes", n, &[a, if k == a { b } else { k }, if k == a { a } else { b }])
    } else {
        // Canton of the companion colour on a plain field of the figure colour.
        let mut c = Coat::plain(b);
        c.layers.push(ord("quarter", a, 1.0));
        c
    };
    let room = if c.layers.is_empty() { room_in(&c, g, 0) } else { Room::on(g, &c.layers[0]) };
    let at = fraction(g, room.center);
    let stars = m.small == "mullet" && m.rng.chance(0.55);
    let l = if stars {
        let (kind, n) = *m.rng.pick(&[("circle", 7), ("circle", 6), ("star_field", 9), ("triangle", 3), ("star_field", 5), ("circle", 8)]);
        m.group_at(g, &room, "mullet", b, Arrangement::of(kind, n), (at.0, at.1, 0.45))
    } else {
        None
    };
    let l = l.unwrap_or_else(|| m.one(g, &room, &m.main, b, 0.5));
    c.layers.push(l);
    c
}

fn triangle(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let edge = Stroke { ink: b, width: 0.05 };
    let (mut c, ink, edge) = if k != a && m.rng.chance(0.5) {
        // Edged with the pale colour, so that it stands off every band.
        (divided("tierced_per_fess", Line::default(), &[k, b, k]), a, Stroke { ink: b, width: 0.0 })
    } else if k != a {
        (divided("per_fess", Line::default(), &[k, a]), a, edge)
    } else {
        (divided("per_fess", Line::default(), &[b, a]), a, edge)
    };
    let mut l = ord("hoist_triangle", ink, *m.rng.pick(&[0.8, 0.9, 1.0])).ord(|o| o.edge = edge);
    if m.rng.chance(0.15) {
        l = l.ord(|o| o.line = "wavy".into());
    }
    c.layers.push(l);
    let room = Room::on(g, &c.layers[0]);
    let l = m.spot(g, &room, &m.main, b, 0.42, true);
    c.layers.push(l);
    c
}

fn disc(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = match m.rng.below(3) {
        0 if k != a => divided("per_fess", Line::default(), &[a, k]),
        _ => Coat::plain(a),
    };
    let dx = if m.rng.chance(0.3) { -0.06 } else { 0.0 };
    c.layers.push(ord("sun_disc", b, *m.rng.pick(&[0.95, 1.05, 1.15])).ord(|o| o.offset.0 = dx));
    if m.rng.chance(0.75) {
        let room = Room::on(g, &c.layers[0]);
        let ink = if m.rng.chance(0.5) { a } else { k };
        let l = m.one(g, &room, &m.main, ink, 0.55);
        c.layers.push(l);
    }
    c
}

fn rays(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, .. } = inks(m);
    let n = *m.rng.pick(&[16, 24, 12, 32]);
    let mut c = striped_field("sunburst", n, &[a, b]);
    c.layers.push(ord("sun_disc", b, 0.9).ord(|o| o.edge = Stroke { ink: a, width: 0.04 }));
    let room = Room::on(g, &c.layers[0]);
    let l = m.one(g, &room, &m.main, a, 0.45);
    c.layers.push(l);
    c
}

fn corner_rays(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, .. } = inks(m);
    let mut c = m.flat();
    c.layers.push(ord("corner_triangle", b, 1.25).ord(|o| o.edge = Stroke { ink: b, width: 0.0 }));
    let on = Room::on(g, &c.layers[0]);
    let l = m.spot(g, &on, &m.main, a, 0.5, true);
    c.layers.push(l);
    let room = Room::free(g, &c);
    if m.complexity > 0.4 {
        let l = m.spot(g, &room, &m.small, b, 0.3, true);
        c.layers.push(l);
    }
    c
}

fn saltire(m: &mut Maker, _: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = if k != a && m.rng.chance(0.5) { divided("per_saltire", Line::default(), &[a, k]) } else { Coat::plain(a) };
    c.layers.push(ord("saltire", b, *m.rng.pick(&[0.6, 0.75, 0.9])));
    c
}

fn diagonal(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let kind = if m.rng.chance(0.5) { "sash" } else { "sash_sinister" };
    let mut c = divided(kind, Line::default(), &[a, b, k]);
    let l = m.spot(g, &room_in(&c, g, 0), &m.main, b, 0.45, true);
    c.layers.push(l);
    if m.complexity > 0.6 && m.rng.chance(0.5) {
        let l = m.spot(g, &room_in(&c, g, 2), &m.small, b, 0.3, true);
        c.layers.push(l);
    }
    c
}

fn stripes(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let n = *m.rng.pick(&[5, 7, 9]);
    let mut c = striped_field("barry", n, &[if k == a { a } else { k }, b]);
    c.layers.push(ord("hoist_band", a, 1.15));
    let room = Room::on(g, &c.layers[0]);
    let l = m.one(g, &room, &m.main, b, 0.5);
    c.layers.push(l);
    c
}

/// A broad band edged with the pale colour between two others.
fn band(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let upright = m.rng.chance(0.3);
    let mut c = divided(if upright { "per_pale" } else { "per_fess" }, Line::default(), &[a, if m.rng.chance(0.5) { k } else { a }]);
    let ink = if k == a { b } else if m.rng.chance(0.5) { a } else { k };
    c.layers.push(ord(if upright { "pale" } else { "fess" }, ink, if upright { 1.5 } else { 1.25 }).ord(|o| o.edge = Stroke { ink: b, width: 0.045 }));
    let on = if ink == b { a } else { b };
    let room = Room::on(g, &c.layers[0]);
    let l = m.one(g, &room, &m.main, on, 0.5);
    c.layers.push(l);
    c
}

fn serrated(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, .. } = inks(m);
    let line = *m.rng.pick(&["indented", "indented", "wavy", "embattled"]);
    let mut c = m.flat();
    c.layers.push(ord("hoist_band", b, 1.05).ord(|o| o.line = Line { scale: 1.6, depth: 1.5, ..line.into() }));
    let on = m.rng.chance(0.5);
    let room = if on { Room::on(g, &c.layers[0]) } else { Room::free(g, &c) };
    let l = m.spot(g, &room, &m.main, if on { a } else { b }, 0.5, true);
    if m.complexity > 0.25 {
        c.layers.push(l);
    }
    c
}

fn lone_flag(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let l = m.principal(g, &c, 0.8);
    c.layers.push(l);
    c
}

fn lozenge(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = m.flat();
    c.layers.push(ord("central_lozenge", b, 1.0));
    let mut on = Room::on(g, &c.layers[0]);
    let mut ink = a;
    if m.complexity > 0.45 && k != a {
        c.layers.push(ord("sun_disc", k, 0.78));
        on = Room::on(g, &c.layers[1]);
        ink = b;
    }
    let l = m.one(g, &on, &m.main, ink, 0.5);
    c.layers.push(l);
    c
}

fn star_ring(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let n = *m.rng.pick(&[5, 7, 8, 10, 12]);
    let id = if m.aspect(&m.small) > 1.5 { "mullet".into() } else { m.small.clone() };
    c.layers.push(Layer::charge(&id, m.ink.figure).at(0.5, 0.5, 0.76).grp(|g| g.arrangement = Arrangement { item: if n > 9 { 0.75 } else { 0.62 }, ..Arrangement::of("circle", n) }));
    if m.complexity > 0.3 {
        let l = m.one(g, &Room::field(g), &m.main, m.ink.figure, 0.32);
        c.layers.push(l);
    }
    c
}

fn border(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    c.layers.push(ord("bordure", m.ink.figure, 0.9));
    let l = m.principal(g, &c, 0.62);
    c.layers.push(l);
    c
}

fn wave(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = Coat::divided("per_fess", vec![a.into(), k.into()]);
    c.layers.push(ord("wave_band", b, 0.85));
    let r = g.rect;
    let mut room = Room::free(g, &c);
    room.avoid(kurbo::Shape::to_path(&kurbo::Rect::new(r.x0, r.center().y, r.x1, r.y1), 0.1));
    let l = m.spot(g, &room, &m.main, b, 0.42, true);
    c.layers.push(l);
    c
}

fn pall(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = divided("per_pall_couched", Line::default(), &[a, a, k]);
    c.layers.push(ord("pall_couched", b, 0.85));
    let r = g.rect;
    let mut room = Room::free(g, &c);
    room.avoid(kurbo::Shape::to_path(&kurbo::Rect::new(r.x0 + r.width() * 0.4, r.y0, r.x1, r.y1), 0.1));
    let l = m.spot(g, &room, &m.main, b, 0.36, true);
    if m.complexity > 0.25 {
        c.layers.push(l);
    }
    c
}

fn hoist(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = if k != a { divided("per_fess", Line::default(), &[a, k]) } else { m.flat() };
    c.layers.push(ord("hoist_band", b, 1.05));
    let on = m.rng.chance(0.75);
    let room = if on { Room::on(g, &c.layers[0]) } else { Room::free(g, &c) };
    let l = m.spot(g, &room, &m.main, if on { a } else { b }, 0.5, true);
    c.layers.push(l);
    c
}

fn quarters(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = divided("quarterly", Line::default(), &[a, k]);
    c.layers.push(ord("st_george_cross", b, 0.8));
    let l = m.one(g, &Room::field(g), &m.main, a, 0.3);
    let room = Room::free(g, &c);
    let stars = m.group(g, &room, &m.small, b, Arrangement::of("corners", 4), 0.7);
    let _ = l;
    add(&mut c, stars);
    c
}

fn waves_flag(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = m.flat();
    if k != a {
        c.layers.push(ord("base", b, 1.35).ord(|o| o.line = "wavy".into()));
        c.layers.push(ord("base", k, 1.05).ord(|o| o.line = "wavy".into()));
    } else {
        c.layers.push(ord("water", b, 1.0));
    }
    let l = m.principal(g, &c, 0.6);
    c.layers.push(l);
    c
}

/// Sun rising from the sea.
fn scene_flag(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = m.flat();
    c.layers.push(ord("half_disc", b, 1.45).ord(|o| o.offset.1 = -0.12));
    let sea = if k == a { b } else { k };
    c.layers.push(ord("base", sea, 1.0).ord(|o| o.line = "wavy".into()));
    let mut room = Room::on(g, &c.layers[0]);
    if let LayerKind::Ordinary(o) = &c.layers[1].kind {
        room.avoid(ordinaries::outline(o, g));
    }
    let l = m.one(g, &room, &m.main, a, 0.5);
    if l.transform().is_some_and(|t| t.size > 0.12) {
        c.layers.push(l);
    }
    c
}

/// Skull over bones.
fn jolly(m: &mut Maker, g: &Geom) -> Coat {
    let b = m.ink.figure;
    if !m.main.contains("skull") || m.main.contains("bones") {
        return lone_flag(m, g);
    }
    let mut c = m.flat();
    let (x, y, s) = emblem(g);
    c.layers.push(Layer::charge("crossed_bones", b).at(x, y + 0.2 * s, 0.76 * s).grp(|g| g.transform.stretch = 1.1));
    c.layers.push(outlined(Layer::charge(&m.main, b).at(x, y - 0.14 * s, 0.6 * s), m.ink.field, 0.02));
    c
}

/// Centre and size of a square emblem on a flag of any outline.
fn emblem(g: &Geom) -> (f64, f64, f64) {
    let (x, y, size) = Room::field(g).best(g, Vec2::new(0.5, 0.5), true);
    (x, y, size.min(0.88) * g.unit / g.rect.height())
}

fn jolly_crossed(m: &mut Maker, g: &Geom) -> Coat {
    let (a, b) = (m.ink.field, m.ink.figure);
    let arms = *m.rng.pick(&["crossed_swords", "crossed_sabres", "sabres_crossed", "crossed_axes", "crossed_pistols"]);
    let head = if m.main.contains("skull") && !m.main.contains("bones") { m.main.clone() } else { "skull".into() };
    let (x, y, s) = emblem(g);
    let mut c = Coat::plain(a);
    c.layers.push(Layer::charge(arms, b).at(x, y + 0.14 * s, 0.72 * s));
    c.layers.push(outlined(Layer::charge(&head, b).at(x, y - 0.23 * s, 0.48 * s), a, 0.02));
    c
}

// ---- Seals and badges ----

/// Radius of the largest circle round the middle of the field, in fractions of the unit.
fn inner_radius(g: &Geom) -> f64 {
    let near = |a: Point, b: Point| {
        let d = b - a;
        let t = ((g.center - a).dot(d) / d.hypot2().max(1e-9)).clamp(0.0, 1.0);
        (a + d * t - g.center).hypot()
    };
    let r = g.polys.iter().flat_map(|p| (0..p.len()).map(move |i| near(p[i], p[(i + 1) % p.len()]))).fold(f64::INFINITY, f64::min);
    if r.is_finite() { (r / g.unit).clamp(0.05, 1.0) * 0.97 } else { 0.4 }
}

/// Room for a line of text of height `cap` centred at `y`, keeping a margin to the edge.
fn line_room(g: &Geom, y: f64, cap: f64, margin: f64) -> f64 {
    let middle = g.rect.y0 + g.rect.height() * y;
    let axis = g.at(0.5, y).x;
    let half = [-0.5, 0.0, 0.5].iter().map(|k| match g.span_at_y(middle + k * cap * g.unit) {
        Some((a, b)) => (axis - a).min(b - axis),
        None => 0.0,
    }).fold(f64::INFINITY, f64::min);
    (2.0 * (half / g.unit - margin)).max(0.0)
}

/// A line of text, unless it would come out too small to read.
fn title(m: &Maker, words: &str, ink: Ink, y: f64, cap: f64, width: f64) -> Option<Layer> {
    if width < 0.1 || words.is_empty() {
        return None;
    }
    let size = |l: &Layer| l.transform().map_or(0.0, |t| t.size);
    let mut l = m.write(words, ink, y, cap, width);
    if size(&l) < 0.06 {
        // Long names need narrow letters.
        let narrow = m.write(words, ink, y, cap, width).txt(|t| t.font = super::maker::readable(&t.text, "oswald"));
        l = m.refit(narrow, cap, width);
    }
    (size(&l) > 0.035).then_some(l)
}

/// Everything below a height, for keeping charges out of it.
fn below(g: &Geom, y: f64) -> kurbo::BezPath {
    let r = g.rect;
    kurbo::Shape::to_path(&kurbo::Rect::new(r.x0 - 9.0, y, r.x1 + 9.0, r.y1 + 9.0), 0.1)
}

/// Whether rings of lettering look right on a field.
pub fn is_round(g: &Geom) -> bool {
    is_even(g) && inner_radius(g) > 0.41
}

/// A disc or nearly: a border runs parallel to a ring of lettering.
pub fn is_disc(g: &Geom) -> bool {
    let far = g.polys.iter().flatten().map(|p| (*p - g.center).hypot()).fold(0.0, f64::max);
    is_round(g) && far < 1.25 * inner_radius(g) * g.unit
}

/// About as wide as tall, with room for a disc.
pub fn is_even(g: &Geom) -> bool {
    let r = g.rect.width() / g.rect.height();
    (0.8..1.25).contains(&r) && inner_radius(g) > 0.33
}

/// A disc of a given radius.
fn round(ink: impl Into<Fill>, radius: f64) -> Layer {
    ord("sun_disc", ink, radius * 2.0 / 0.6)
}

/// How the band, the middle, the lettering and the charge share the colours.
struct Scheme4 {
    band: Ink,
    middle: Ink,
    figure: Ink,
    text: Ink,
    rule: Ink,
}

fn seal_inks(m: &mut Maker) -> Scheme4 {
    let Livery3 { a, b, c: k } = inks(m);
    let s = |band, middle, figure, text, rule| Scheme4 { band, middle, figure, text, rule };
    let v = [
        (3.0, s(b, a, b, a, a)),
        (3.0, s(a, b, a, b, b)),
        (3.0, s(k, a, b, b, b)),
        (2.0, s(a, a, b, b, b)),
        (1.5, s(a, b, k, b, b)),
    ];
    let i = *m.rng.weighted(&[(v[0].0, 0), (v[1].0, 1), (v[2].0, 2), (v[3].0, 3), (v[4].0, 4)]);
    v.into_iter().nth(i).expect("five schemes").1
}

/// Band with a legend, the charge in the middle.
fn ring(m: &mut Maker, g: &Geom) -> Coat {
    let i = seal_inks(m);
    let (outer, radius, mut c) = legend_ring(m, g, &i);
    let on = Room::on(g, &c.layers[0]);
    let l = m.one(g, &on, &m.main, i.figure, 1.6 * radius);
    c.layers.push(l);
    write_ring(m, g, &mut c, i.text, (radius, outer));
    c
}

fn legend_ring(m: &mut Maker, g: &Geom, i: &Scheme4) -> (f64, f64, Coat) {
    let outer = inner_radius(g);
    let radius = outer * *m.rng.pick(&[0.68, 0.71, 0.74]);
    let mut c = Coat::plain(i.band);
    c.layers.push(round(i.middle, radius).ord(|o| o.edge = Stroke { ink: i.rule, width: if i.band == i.middle || i.rule != i.middle { 0.012 } else { 0.0 } }));
    (outer, radius, c)
}

fn write_ring(m: &mut Maker, g: &Geom, c: &mut Coat, ink: Ink, band: (f64, f64)) {
    let name = m.name.clone();
    c.layers.push(m.legend(g, &name.top, ink, band, true));
    let below = !name.bottom.is_empty();
    if below {
        c.layers.push(m.legend(g, &name.bottom, ink, band, false));
    }
    // Something small where the two lines meet.
    let (x, y) = fraction(g, g.center);
    let mid = (band.0 + band.1) / 2.0 * g.unit;
    let id = if m.aspect(&m.small) < 1.6 { m.small.clone() } else { "mullet".into() };
    let drop = if below { 0.24f64 } else { 0.45 };
    for side in [-1.0, 1.0] {
        let at = g.center + Vec2::new(side * mid * drop.cos(), mid * drop.sin());
        let (fx, fy) = fraction(g, at);
        c.layers.push(Layer::charge(&id, ink).at(fx, fy, (band.1 - band.0) * 0.52));
    }
    let _ = (x, y);
}

fn plain_ring(m: &mut Maker, g: &Geom) -> Coat {
    let i = seal_inks(m);
    let outer = inner_radius(g);
    let radius = outer * 0.86;
    let mut c = Coat::plain(i.band);
    if i.band == i.middle {
        c.layers.push(ord("ring", i.rule, 0.25).ord(|o| o.edge.width = 0.0));
        c.layers.pop();
    }
    c.layers.push(round(i.middle, radius).ord(|o| o.edge = Stroke { ink: i.rule, width: 0.012 }));
    let on = Room::on(g, &c.layers[0]);
    let l = m.one(g, &on, &m.main, i.figure, 1.6 * radius);
    c.layers.push(l);
    c
}

/// A ship's badge: rope round the edge, waves below.
fn roped(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = m.flat();
    let sea = if k == a { b } else { k };
    if m.rng.chance(0.6) {
        c.layers.push(ord("base", b, 1.15).ord(|o| o.line = "wavy".into()));
        c.layers.push(ord("base", sea, 0.95).ord(|o| o.line = "wavy".into()));
    }
    c.layers.push(ord("ring", b, 0.35));
    c.layers.pop();
    let l = m.principal(g, &c, 0.8);
    c.layers.push(l);
    c
}

/// Layers of hills or water behind the charge, inside a band with a legend.
fn scene_ring(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let far = if k == a { b } else { k };
    let mut c = m.flat();
    c.layers.push(ord("half_disc", b, 1.0));
    let ground = *m.rng.pick(&["hills", "mountains", "base"]);
    c.layers.push(ord(ground, far, if ground == "base" { 1.4 } else { 1.25 }).ord(|o| if ground == "base" { o.line = "wavy".into() }));
    // The band covers what the landscape spills over.
    let outer = inner_radius(g);
    let width = 0.145;
    let rim = ord("bordure", a, width / 0.12).ord(|o| o.edge = Stroke { ink: b, width: 0.012 });
    c.layers.push(rim);
    let mut room = Room::field(g);
    if let LayerKind::Ordinary(o) = &c.layers[2].kind {
        room.avoid(ordinaries::outline(o, g));
    }
    let l = m.one(g, &room, &m.main, a, 0.5);
    let l = outlined(l, b, 0.014);
    c.layers.push(l);
    write_ring(m, g, &mut c, b, (outer - width, outer));
    c
}

fn orbit(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = m.flat();
    let (x, y) = fraction(g, g.center);
    let r = inner_radius(g);
    let path = |ink: Ink, width: f64, size: f64, turn: f64, aspect: f64| {
        Layer::new(LayerKind::Drawing(Drawing {
            figure: Figure::Ellipse { aspect },
            fill: None,
            stroke: Stroke { ink, width },
            transform: Transform { x, y, size, rotate: turn, ..Default::default() },
        }))
        .named("Orbit")
    };
    let turn = *m.rng.pick(&[-28.0, -20.0, 24.0, -35.0]);
    if k != a {
        c.layers.push(ord("half_disc", k, 1.5).ord(|o| o.offset.1 = 0.28));
    }
    c.layers.push(path(b, 0.016, 1.86 * r, turn, 2.6));
    if m.complexity > 0.5 {
        c.layers.push(path(b, 0.01, 1.5 * r, -turn, 3.0));
    }
    let l = m.one(g, &Room::field(g), &m.main, b, 1.05 * r);
    c.layers.push(outlined(l, a, 0.022));
    let n = 3 + m.rng.below(4) as u32;
    for i in 0..n {
        // Stars keep to the upper half, off the orbit.
        let t = std::f64::consts::PI * (1.12 + 0.76 * (i as f64 + 0.25 + 0.5 * m.rng.f64()) / n as f64);
        let d = r * m.rng.range(0.66, 0.8);
        let p = g.center + Vec2::new(t.cos(), t.sin()) * d * g.unit;
        let (fx, fy) = fraction(g, p);
        c.layers.push(Layer::charge("mullet", b).at(fx, fy, m.rng.range(0.035, 0.07)));
    }
    if m.rng.chance(0.65) {
        let y = 1.0 - 0.14 * g.unit / g.rect.height();
        if let Some(l) = title(m, &m.name.top, a, y, 0.085, line_room(g, y, 0.09, 0.07)) {
            c.layers.push(ord("base", b, 0.87));
            c.layers.push(l);
        }
    }
    c
}

fn circled_badge(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = circled(m, g);
    let r = inner_radius(g);
    c.layers.insert(0, round(m.ink.field, r * 0.99).ord(|o| o.edge = Stroke { ink: m.ink.figure, width: 0.012 }));
    c
}

/// Four small charges in the lobes or corners round a large one.
fn rosette(m: &mut Maker, g: &Geom) -> Coat {
    let i = seal_inks(m);
    let mut c = Coat::plain(i.band);
    let r = inner_radius(g);
    c.layers.push(round(i.middle, r * 0.72).ord(|o| o.edge = Stroke { ink: i.rule, width: 0.014 }));
    let on = Room::on(g, &c.layers[0]);
    let l = m.one(g, &on, &m.main, i.figure, 1.2 * r);
    c.layers.push(l);
    let n = *m.rng.pick(&[4, 8, 6]);
    let (x, y) = fraction(g, g.center);
    let id = if m.aspect(&m.small) < 1.5 { m.small.clone() } else { "mullet".into() };
    let ring = ring_of(m, g, Layer::charge(&id, i.text).at(x, y, 2.0 * r), (r * 0.86, 0.2 * r), n, true);
    c.layers.push(ring);
    c
}

/// Icon in a border with small crosses in the corners.
fn iconic(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    c.layers.push(ord("bordure", m.ink.figure, 0.7));
    let on = Room::on(g, &c.layers[0]);
    let l = m.principal(g, &c, 0.85);
    c.layers.push(l);
    let _ = on;
    if m.complexity > 0.45 {
        let l = Room::free(g, &c);
        let group = m.group(g, &l, &m.small, m.ink.figure, Arrangement::of("corners", 4), 0.7);
        if let Some(mut s) = group {
            if let LayerKind::Charges(q) = &mut s.kind {
                q.arrangement.item *= 0.7;
            }
            // Only where the corners are free of the icon.
            if !overlaps(&c, &s, g) {
                c.layers.push(s);
            }
        }
    }
    c
}

/// Whether any copies of a group reach into the charges already there.
fn overlaps(coat: &Coat, l: &Layer, g: &Geom) -> bool {
    let boxes = |l: &Layer| -> Vec<kurbo::Rect> {
        let LayerKind::Charges(c) = &l.kind else { return vec![] };
        let a = super::maker::aspect(&c.charge);
        let h = half(a, c.transform.stretch);
        crate::arrange::places(&c.arrangement, &c.transform, g, a)
            .iter()
            .map(|p| kurbo::Rect::from_center_size(p.center, (h.x * 1.8 * p.size, h.y * 1.8 * p.size)))
            .collect()
    };
    let new = boxes(l);
    coat.layers.iter().flat_map(boxes).any(|b| new.iter().any(|n| b.intersect(*n).area() > 0.0))
}

/// Name across the top, mascot below.
fn topped(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, .. } = inks(m);
    let Some((depth, y, width)) = head_band(g) else { return lone(m, g) };
    let mut c = m.flat();
    c.layers.push(ord("chief", b, depth / 0.29));
    let l = m.principal(g, &c, 0.85);
    c.layers.push(l);
    add(&mut c, title(m, &m.name.top, a, y, 0.115, width));
    c
}

/// A chief with room for lettering on any outline: its depth, the height of its middle and the
/// width there. `None` on outlines without a broad top, such as wings.
fn head_band(g: &Geom) -> Option<(f64, f64, f64)> {
    let r = g.rect;
    let across = |f: f64| [-0.3, -0.18, 0.0, 0.18, 0.3].iter().all(|x| g.contains(g.at(0.5 + x, f)));
    let clear = (0..40).map(|i| 0.005 + i as f64 * 0.01).find(|f| across(*f) && across(f + 0.12))?;
    if clear > 0.24 {
        return None;
    }
    let tall = r.height() / g.unit;
    let depth = clear * tall + 0.23;
    let y = (clear * tall + 0.105) / tall;
    Some((depth, y, line_room(g, y, 0.12, 0.09)))
}

/// Whether a name can be set across the top.
pub fn has_head(g: &Geom) -> bool {
    g.rect.width() < 1.75 * g.rect.height() && head_band(g).is_some()
}

/// Huge mascot with the name on a band underneath.
fn mascot(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, .. } = inks(m);
    let mut c = m.flat();
    let y = 0.7;
    let width = line_room(g, y, 0.16, 0.06);
    if width < 0.35 {
        return insignia(m, g);
    }
    let middle = g.at(0.5, y).y;
    let mut room = Room::field(g);
    room.avoid(below(g, middle - 0.1 * g.unit));
    let l = m.one(g, &room, &m.main, b, 0.9);
    c.layers.push(l);
    c.layers.push(ord("fess", b, 0.8).ord(|o| o.offset.1 = y - fraction(g, g.center).1));
    add(&mut c, title(m, &m.name.top, a, y, 0.13, width));
    if m.complexity > 0.3 {
        let mut foot = Room::free(g, &c);
        let r = g.rect;
        foot.avoid(kurbo::Shape::to_path(&kurbo::Rect::new(r.x0 - 9.0, r.y0 - 9.0, r.x1 + 9.0, middle), 0.1));
        let l = m.one(g, &foot, "mullet", b, 0.12);
        if l.transform().is_some_and(|t| t.size > 0.06) {
            c.layers.push(l);
        }
    }
    c
}

fn insignia(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = if k != a && m.rng.chance(0.6) { divided(m.rng.pick(&["per_pale", "per_chevron", "per_bend", "per_pall_reversed"]), Line::default(), &[a, k]) } else { m.flat() };
    if c.division.kind == "per_pall_reversed" {
        c.parts = [a, k, a].map(|i| Part::from(Fill::from(i))).to_vec();
    }
    c.layers.push(ord("orle", b, 0.5));
    let mut l = m.one(g, &Room::field(g), &m.main, b, 0.8);
    if let Some(t) = l.transform_mut() {
        t.size *= 0.78;
    }
    c.layers.push(l);
    if m.complexity > 0.35 {
        let mut room = Room::field(g);
        if let Some((p, h)) = half_of(&c.layers[1], g) {
            room.avoid_ellipse(p, h);
        }
        let l = m.one(g, &room, "mullet", b, 0.14);
        if l.transform().is_some_and(|t| t.size > 0.05) {
            c.layers.push(l);
        }
    }
    c
}

/// Diagonal flash behind a large outlined charge.
fn flash(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = divided("per_bend_sinister", Line::default(), &[a, if k == a { a } else { k }]);
    c.layers.push(ord("bendlet_sinister", b, 0.6));
    let l = m.one(g, &Room::field(g), &m.main, b, 0.72);
    c.layers.push(outlined(l, a, 0.03));
    if is_disc(g) && m.rng.chance(0.7) {
        let r = inner_radius(g);
        // Smaller charge, legend round the edge.
        if let Some(t) = c.layers[1].transform_mut() {
            t.size *= 0.72;
        }
        c.layers.push(ord("bordure", a, 0.15 / 0.12).ord(|o| o.edge = Stroke { ink: b, width: 0.012 }));
        write_ring(m, g, &mut c, b, (r - 0.15, r));
    }
    c
}

/// A mark cut in two colours.
fn split_mark(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = divided(m.rng.pick(&["per_pale", "per_bend", "per_bend_sinister", "per_fess"]), Line::default(), &[m.ink.field, m.ink.figure]);
    let l = m.principal(g, &c, 0.72).grp(|g| g.counterchanged = true);
    c.layers.push(l);
    c
}

/// Sun, mountains, and the charge in front.
fn landscape(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let near = if k == a { b } else { k };
    let mut c = m.flat();
    c.layers.push(ord("half_disc", b, 1.3).ord(|o| o.offset.1 = -0.1));
    c.layers.push(ord("mountains", near, 1.1));
    c.layers.push(ord("hills", a, 0.75));
    c.layers.push(ord("bordure", b, 0.4));
    let ground = 0.87;
    let l = m.one(g, &Room::field(g), &m.main, a, 0.55);
    c.layers.push(outlined(planted(l, g, ground), b, 0.016));
    c
}

/// A painted board: picture above, name below, a line round the edge.
fn sign(m: &mut Maker, g: &Geom) -> Coat {
    let b = m.ink.figure;
    let mut c = m.flat();
    c.layers.push(ord("orle", b, 0.35));
    let tall = g.rect.height() / g.unit;
    let y = 0.74;
    let Some(name) = title(m, &m.name.top, b, y, 0.125, line_room(g, y, 0.13, FRAMED)) else { return iconic(m, g) };
    let cap = name.transform().map_or(0.1, |t| t.size);
    let mut room = Room::field(g);
    room.avoid(below(g, g.at(0.5, y).y - cap * g.unit * 0.9));
    let mut l = m.one(g, &room, &m.main, b, 0.95);
    if let Some(t) = l.transform_mut() {
        t.size *= 0.86;
    }
    c.layers.push(l);
    c.layers.push(name);
    let low = y + (cap * 0.5 + 0.075) / tall;
    if m.complexity > 0.2 && g.contains(g.at(0.5, low + 0.13 / tall)) {
        add(&mut c, title(m, &m.name.bottom, b, low, 0.045, line_room(g, low, 0.05, FRAMED)));
    }
    c
}

/// Margin for lettering inside a line that runs round the edge.
const FRAMED: f64 = 0.15;

/// Rules, a small picture, the name of the house, the year.
fn label(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, c: k } = inks(m);
    let mut c = Coat::plain(a);
    let accent = if super::tint::reads(a, k) { k } else { b };
    let tall = g.rect.height() / g.unit;
    c.layers.push(ord("tressure", accent, 0.45).ord(|o| o.count = 2));
    let y = if tall > 0.9 { 0.6 } else { 0.64 };
    let Some(name) = title(m, &m.name.top, b, y, 0.13, line_room(g, y, 0.13, 0.16)) else { return iconic(m, g) };
    let cap = name.transform().map_or(0.1, |t| t.size);
    let mut room = Room::field(g);
    room.avoid(below(g, g.at(0.5, y).y - cap * g.unit));
    let mut l = m.one(g, &room, &m.main, b, 0.6);
    if let Some(t) = l.transform_mut() {
        t.size *= 0.82;
    }
    c.layers.push(l);
    c.layers.push(name);
    // Smaller lines as long as they stay clear of the rules.
    let year = (1978 + m.rng.below(48)).to_string();
    let bottom = m.name.bottom.clone();
    let mut low = y + (cap * 0.5 + 0.09) / tall;
    for (words, ink) in [(bottom, accent), (year, b)] {
        if g.contains(g.at(0.5, low + 0.19 / tall)) && (ink == accent || m.complexity > 0.3) {
            add(&mut c, title(m, &words, ink, low, 0.05, line_room(g, low, 0.05, 0.16)));
            low += 0.115 / tall;
        }
    }
    c
}

/// Name above, charge, and the year at the foot.
fn crest_top(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = topped(m, g);
    let y = 0.86;
    if c.layers.len() < 3 || line_room(g, y, 0.065, 0.05) < 0.25 || m.rng.chance(0.4) {
        return c;
    }
    let mut free = Room::free(g, &c);
    free.avoid(below(g, g.at(0.5, y).y - 0.06 * g.unit));
    c.layers[1] = m.one(g, &free, &m.main, m.ink.figure, 0.8);
    let year = (1868 + m.rng.below(100)).to_string();
    c.layers.push(m.write(&year, m.ink.figure, y, 0.065, 0.3));
    c
}

/// Club stripes with a disc for the badge.
fn crest_stripes(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, b, .. } = inks(m);
    let kind = *m.rng.weighted(&[(6.0, "paly"), (2.0, "barry"), (1.0, "bendy")]);
    let mut c = striped_field(kind, *m.rng.pick(&[5, 7, 9]), &[a, b]);
    // On a round field the disc is enough.
    let head = head_band(g).filter(|_| !is_round(g));
    if let Some((depth, ..)) = head {
        c.layers.push(ord("chief", a, depth / 0.29).ord(|o| o.edge = Stroke { ink: b, width: 0.012 }));
    }
    c.layers.push(round(a, 0.29).ord(|o| {
        o.edge = Stroke { ink: b, width: 0.022 };
        o.offset.1 = head.map_or(0.0, |h| 0.1 + (h.0 - 0.23) * 0.4);
    }));
    let l = m.one(g, &Room::on(g, &c.layers[c.layers.len() - 1]), &m.main, b, 0.5);
    c.layers.push(l);
    if let Some((_, y, width)) = head {
        add(&mut c, title(m, &m.name.top, b, y, 0.115, width));
    }
    c
}

fn crest_party(m: &mut Maker, g: &Geom) -> Coat {
    let Livery3 { a, c: k, .. } = inks(m);
    let mut c = topped(m, g);
    if k != a {
        c.division.kind = m.rng.pick(&["per_pale", "per_bend", "per_bend_sinister"]).to_string();
        c.parts = vec![Part::from(Fill::from(a)), Part::from(Fill::from(k))];
    }
    c
}

// ---- Mon ----

/// Copies turned about the centre, close together.
fn mon_wheel(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let r = inner_radius(g);
    let ringed = m.rng.chance(0.7);
    if ringed {
        c.layers.push(round(m.ink.field, r * 0.9).ord(|o| o.edge = Stroke { ink: m.ink.figure, width: 0.045 }));
    }
    let asp = m.aspect(&m.main);
    let n = if asp > 1.3 { 3 } else { *m.rng.pick(&[3, 3, 4, 5, 6]) };
    let (x, y) = fraction(g, g.center);
    let size = if ringed { 1.62 } else { 1.8 } * r;
    c.layers.push(Layer::charge(&m.main, m.ink.figure).at(x, y, size).grp(|g| {
        g.arrangement = Arrangement { follow: true, item: 0.98, ..Arrangement::of("circle", n) };
        g.detail = true;
    }));
    c
}

fn mon_lone(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let l = m.principal(g, &c, 0.86);
    c.layers.push(l);
    c
}

fn mon_ring(m: &mut Maker, g: &Geom) -> Coat {
    let mut c = m.flat();
    let r = inner_radius(g);
    let width = *m.rng.pick(&[0.03, 0.05, 0.075]);
    c.layers.push(round(m.ink.field, r * 0.9).ord(|o| o.edge = Stroke { ink: m.ink.figure, width }));
    let on = Room::field(g);
    let mut l = m.one(g, &on, &m.main, m.ink.figure, 1.6 * r);
    if let Some(t) = l.transform_mut() {
        t.size *= 0.84;
    }
    c.layers.push(l);
    c
}
