//! The parts of an achievement as things that can be listed, switched on and pointed at, and the
//! colours they take from the arms.

use super::{crest_ids, supporter_ids};
use crate::color::{Ink, TinctureClass};
use crate::model::*;
use kurbo::Rect;

/// One part of an achievement; each is a field of [`Achievement`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Piece {
    Slogan,
    Crest,
    Crown,
    Helm,
    Mantling,
    Supporters,
    Wreath,
    Collar,
    Compartment,
    Motto,
    Behind,
    Pavilion,
    Hardware,
}

/// Where a piece ended up, in document coordinates.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PieceBox {
    pub piece: Piece,
    pub rect: Rect,
}

impl Piece {
    /// Top to bottom, then what lies behind.
    pub const ALL: [Piece; 13] = [
        Piece::Slogan, Piece::Crest, Piece::Crown, Piece::Helm, Piece::Mantling, Piece::Supporters, Piece::Wreath,
        Piece::Collar, Piece::Compartment, Piece::Motto, Piece::Behind, Piece::Pavilion, Piece::Hardware,
    ];

    pub fn is_on(self, a: &Achievement) -> bool {
        match self {
            Piece::Slogan => a.slogan.is_some(),
            Piece::Crest => a.crest.is_some(),
            Piece::Crown => a.crown.is_some(),
            Piece::Helm => a.helm.is_some(),
            Piece::Mantling => a.mantling.is_some(),
            Piece::Supporters => a.supporters.is_some(),
            Piece::Wreath => a.wreath.is_some(),
            Piece::Collar => a.collar.is_some(),
            Piece::Compartment => a.compartment.is_some(),
            Piece::Motto => a.motto.is_some(),
            Piece::Behind => a.behind.is_some(),
            Piece::Pavilion => a.pavilion.is_some(),
            Piece::Hardware => a.hardware.is_some(),
        }
    }

    pub fn remove(self, a: &mut Achievement) {
        match self {
            Piece::Slogan => a.slogan = None,
            Piece::Crest => a.crest = None,
            Piece::Crown => a.crown = None,
            Piece::Helm => a.helm = None,
            Piece::Mantling => a.mantling = None,
            Piece::Supporters => a.supporters = None,
            Piece::Wreath => a.wreath = None,
            Piece::Collar => a.collar = None,
            Piece::Compartment => a.compartment = None,
            Piece::Motto => a.motto = None,
            Piece::Behind => a.behind = None,
            Piece::Pavilion => a.pavilion = None,
            Piece::Hardware => a.hardware = None,
        }
    }

    /// Gives the piece a fill, as far as it is on: its cloth, metal, figure or words' scroll.
    /// Parts that are drawn in one plain colour take the main colour of the fill.
    pub fn paint(self, a: &mut Achievement, fill: &Fill) {
        let ink = fill.main_ink();
        let figure = |f: &mut Figurine| (f.fill, f.proper) = (fill.clone(), false);
        match self {
            Piece::Slogan => a.slogan.iter_mut().for_each(|m| m.scroll = ink),
            Piece::Crest => a.crest.iter_mut().for_each(|c| figure(&mut c.figure)),
            Piece::Crown => a.crown.iter_mut().for_each(|c| c.metal = ink),
            Piece::Helm => a.helm.iter_mut().for_each(|h| h.metal = ink),
            Piece::Mantling => a.mantling.iter_mut().for_each(|m| m.outer = fill.clone()),
            Piece::Supporters => a.supporters.iter_mut().flat_map(|s| [&mut s.dexter, &mut s.sinister]).flatten().for_each(figure),
            Piece::Wreath => a.wreath.iter_mut().for_each(|w| w.fill = fill.clone()),
            Piece::Collar => a.collar.iter_mut().for_each(|c| c.metal = ink),
            Piece::Compartment => a.compartment.iter_mut().for_each(|c| c.fill = fill.clone()),
            Piece::Motto => a.motto.iter_mut().for_each(|m| m.scroll = ink),
            Piece::Behind => a.behind.iter_mut().for_each(|b| figure(&mut b.figure)),
            Piece::Pavilion => a.pavilion.iter_mut().for_each(|p| p.outer = fill.clone()),
            Piece::Hardware => a.hardware.iter_mut().for_each(|h| h.pole_ink = ink),
        }
    }

    /// Adds the piece in a form that suits the arms. Leaves one that is already there alone.
    pub fn add(self, doc: &mut Document) {
        if self.is_on(&doc.achievement) {
            return;
        }
        let livery = livery(doc);
        let figure = main_figure(doc);
        let a = &mut doc.achievement;
        match self {
            Piece::Slogan => a.slogan = Some(Motto { text: "DEFEND".into(), back: livery.colour, ..Default::default() }),
            Piece::Crest => a.crest = Some(Crest { figure: figure.crest, ..Default::default() }),
            Piece::Crown => a.crown = Some(Crown::default()),
            Piece::Helm => a.helm = Some(Helm { torse_inks: (livery.metal, livery.colour), ..Default::default() }),
            Piece::Mantling => a.mantling = Some(livery.mantling("acanthus")),
            Piece::Supporters => a.supporters = Some(Supporters::pair(figure.supporter)),
            Piece::Wreath => a.wreath = Some(Wreath::default()),
            Piece::Collar => a.collar = Some(Collar { enamel: livery.colour, ..Default::default() }),
            Piece::Compartment => a.compartment = Some(Compartment::default()),
            Piece::Motto => a.motto = Some(Motto { back: livery.colour, ..Default::default() }),
            Piece::Behind => a.behind = Some(Behind::default()),
            Piece::Pavilion => a.pavilion = Some(Pavilion::default()),
            Piece::Hardware => a.hardware = Some(Hardware { cords: true, ..Default::default() }),
        }
    }
}

impl Supporters {
    /// The same figure on both sides.
    pub fn pair(f: Figurine) -> Supporters {
        Supporters { dexter: Some(f.clone()), sinister: Some(f) }
    }
}

/// The principal colour and metal of the arms, which mantling, torse and ribbons take up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Livery {
    pub colour: Ink,
    pub metal: Ink,
}

impl Livery {
    pub fn mantling(&self, kind: &str) -> Mantling {
        Mantling { kind: kind.into(), outer: self.colour.into(), lining: self.metal.into(), scale: 1.0 }
    }

    /// Whether the cloth around the helm shows these colours.
    pub fn is_worn_by(&self, a: &Achievement) -> bool {
        let m = a.mantling.as_ref().is_none_or(|m| m.outer == self.colour.into() && m.lining == self.metal.into());
        let t = a.helm.as_ref().is_none_or(|h| h.torse_inks == (self.metal, self.colour));
        m && t
    }

    /// Dyes mantling and torse.
    pub fn put_on(&self, a: &mut Achievement) {
        if let Some(m) = &mut a.mantling {
            (m.outer, m.lining) = (self.colour.into(), self.metal.into());
        }
        if let Some(h) = &mut a.helm {
            h.torse_inks = (self.metal, self.colour);
        }
    }

    /// Dyes whatever shows these colours in those of `to`, for when the arms change.
    pub fn change(&self, to: &Livery, a: &mut Achievement) {
        if let Some(m) = a.mantling.as_mut().filter(|m| m.outer == self.colour.into() && m.lining == self.metal.into()) {
            (m.outer, m.lining) = (to.colour.into(), to.metal.into());
        }
        if let Some(h) = a.helm.as_mut().filter(|h| h.torse_inks == (self.metal, self.colour)) {
            h.torse_inks = (to.metal, to.colour);
        }
        for m in [&mut a.motto, &mut a.slogan].into_iter().flatten().filter(|m| m.back == self.colour) {
            m.back = to.colour;
        }
    }
}

/// Livery colours of a design: whatever covers most of its field, one dark and one light.
pub fn livery(doc: &Document) -> Livery {
    let mut seen: Vec<(Ink, f64)> = vec![];
    weigh(&doc.coat, 1.0, 0, &mut |ink, w| match seen.iter_mut().find(|s| s.0 == ink) {
        Some(s) => s.1 += w,
        None => seen.push((ink, w)),
    });
    let light = |ink: Ink| match ink {
        Ink::T(t) if t.class() == TinctureClass::Metal => true,
        _ => doc.palette.resolve(ink).luminance() > 0.45,
    };
    // Strictly greater, so that the first of equals wins.
    let best = |want: bool| {
        let mut top: Option<(Ink, f64)> = None;
        for s in seen.iter().filter(|s| light(s.0) == want) {
            if top.is_none_or(|t| s.1 > t.1 + 1e-9) {
                top = Some(*s);
            }
        }
        top.map(|t| t.0)
    };
    Livery { colour: best(false).unwrap_or("gules".into()), metal: best(true).unwrap_or("argent".into()) }
}

fn weigh(c: &Coat, w: f64, depth: usize, add: &mut dyn FnMut(Ink, f64)) {
    if depth > 6 {
        return;
    }
    let fill = |f: &Fill, w: f64, add: &mut dyn FnMut(Ink, f64)| {
        let inks = f.inks();
        inks.iter().for_each(|i| add(*i, w / inks.len() as f64));
    };
    for l in c.layers.iter().filter(|l| l.visible) {
        match &l.kind {
            LayerKind::Ordinary(o) => fill(&o.fill, w * 0.35, add),
            LayerKind::Charges(g) if !g.proper => fill(&g.fill, w * 0.4, add),
            _ => {}
        }
    }
    let n = c.parts.len().max(1) as f64;
    for (i, p) in c.parts.iter().enumerate() {
        // The first quarter carries the most important arms.
        let w = w / n * if i == 0 { 1.05 } else { 1.0 };
        match &p.coat {
            Some(c) => weigh(c, w, depth + 1, add),
            None => fill(&p.fill, w, add),
        }
    }
}

/// Figures for places outside the shield that echo the arms.
pub(super) struct Echo {
    pub crest: Figurine,
    pub supporter: Figurine,
}

pub(super) fn main_figure(doc: &Document) -> Echo {
    let mut found: Vec<Figurine> = vec![];
    doc.coat.visit(&mut |c| {
        found.extend(c.layers.iter().filter_map(|l| match &l.kind {
            LayerKind::Charges(g) => Some(Figurine {
                charge: g.charge.clone(),
                fill: g.fill.clone(),
                second: g.second,
                third: g.third,
                proper: g.proper,
                demi: g.params.demi,
                ..Default::default()
            }),
            _ => None,
        }))
    });
    let pick = |ids: Vec<&str>| found.iter().find(|f| ids.contains(&f.charge.as_str())).cloned().unwrap_or_default();
    Echo { crest: pick(crest_ids()), supporter: pick(supporter_ids()) }
}

/// Which of a piece's other settings can be seen, so that an editor need not offer the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shown {
    /// Cap of a crown, second colour of a compartment, enamel of a collar.
    pub second: bool,
    /// Gems of a crown, words on a collar.
    pub third: bool,
}

pub fn shown(piece: Piece, kind: &str) -> Shown {
    let (second, third) = match (piece, kind) {
        (Piece::Crown, "duke" | "marquess" | "earl" | "viscount" | "baron" | "phrygian") => (true, false),
        (Piece::Crown, k) if k.starts_with("galero") => (true, false),
        (Piece::Crown, "crest_coronet" | "mural" | "vallary" | "palisado") => (false, false),
        (
            Piece::Crown,
            "ancient" | "french_duke" | "french_marquis" | "french_count" | "german_noble" | "german_baron" | "german_count" | "eastern"
            | "celestial" | "astral" | "naval" | "laurel" | "elven",
        ) => (false, true),
        (Piece::Compartment, k) => (!matches!(k, "grassy_mound" | "desert" | "castle_wall"), false),
        // These never show their back.
        (Piece::Motto | Piece::Slogan, "strap" | "arc_down" | "arc_up" | "swallow" | "wave") => (false, false),
        (Piece::Collar, k) => (!matches!(k, "chain" | "escallops"), k == "garter"),
        _ => (true, true),
    };
    Shown { second, third }
}

/// Helms that face sideways, which can look the other way.
pub fn is_turned(helm: &str) -> bool {
    matches!(helm, "barred_profile" | "tilting" | "close_helm" | "armet" | "bascinet" | "sallet" | "galea")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_takes_a_colour() {
        for piece in Piece::ALL {
            let mut doc = Document::default();
            let fill = Fill::from("purpure");
            piece.paint(&mut doc.achievement, &fill);
            assert!(!piece.is_on(&doc.achievement), "{piece:?} was put on by painting it");
            piece.add(&mut doc);
            let before = doc.achievement.clone();
            piece.paint(&mut doc.achievement, &fill);
            assert!(doc.achievement != before, "{piece:?}");
        }
    }
}
