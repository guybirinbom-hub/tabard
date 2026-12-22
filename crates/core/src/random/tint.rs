//! Choosing colours that work together.

use super::maker::Livery;
use super::themes::{self, Mood, Realm, Theme};
use crate::color::{Ink, Palette, Rgb, Tincture};
use crate::lint::{clash, Clash};
use crate::util::Rng;
use Tincture::*;

/// Combinations outside the heraldic rule that still stand out clearly.
const DARING: &str = "navy/rose/argent teal/buff/murrey orange/navy/teal rose/navy/murrey celeste/sanguine/navy murrey/celeste/navy buff/teal/sanguine \
    purpure/orange/navy carnation/murrey/teal teal/carnation/navy sable/orange/teal cendree/navy/sanguine sanguine/carnation/teal copper/sable/navy \
    navy/copper/murrey celeste/purpure/sable orange/sable/murrey buff/purpure/navy navy/celeste/murrey sable/rose/purpure";

pub fn parse(s: &str) -> Option<Livery> {
    let mut i = s.split('/').map(Ink::parse);
    Some(Livery { field: i.next()??, figure: i.next()??, other: i.next()?? })
}

/// Whether one ink can be told from another at a glance, in the default colours.
pub fn reads(a: Ink, b: Ink) -> bool {
    clash(&Palette::default(), a, b) != Some(Clash::Faint)
}

/// Whether a figure in one ink may lie on another.
pub fn allowed(p: &Palette, strict: bool, on: Ink, under: Ink) -> bool {
    match clash(p, on, under) {
        None => true,
        Some(Clash::SameClass) => !strict,
        Some(Clash::Faint) => false,
    }
}

fn sound(p: &Palette, strict: bool, l: &Livery) -> bool {
    allowed(p, strict, l.figure, l.field) && allowed(p, strict, l.figure, l.other)
}

pub fn livery(rng: &mut Rng, theme: &Theme, mood: Option<&Mood>, p: &Palette, strict: bool, locked: &[Ink]) -> Livery {
    let mut list: Vec<(f64, Livery)> = themes::words(theme.liveries).into_iter().filter_map(|(w, s)| parse(s).map(|l| (w, l))).collect();
    if !strict {
        list.extend(themes::words(DARING).into_iter().filter_map(|(w, s)| parse(s).map(|l| (w * 1.5, l))));
    }
    list.retain(|(_, l)| sound(p, strict, l));
    if let Some(m) = mood {
        let liked: Vec<Ink> = m.inks.split_whitespace().filter_map(Ink::parse).collect();
        for (w, l) in &mut list {
            let hits = [l.field, l.figure, l.other].iter().filter(|i| liked.contains(i)).count();
            *w *= [0.15, 1.0, 4.0, 10.0][hits];
            // The field sets the tone.
            *w *= if liked.contains(&l.field) { 3.0 } else { 1.0 };
        }
    }
    if !locked.is_empty() {
        return with_locked(rng, &list, p, strict, locked);
    }
    // Soft palettes bring gold and red close together; lettering suffers first.
    let least: f64 = if theme.realm == Realm::Badge { 2.8 } else { 2.2 };
    let clear = |l: &Livery| [l.field, l.other].map(|u| p.resolve(l.figure).contrast(p.resolve(u))).into_iter().fold(f64::MAX, f64::min);
    let best = list.iter().map(|(_, l)| clear(l)).fold(0.0, f64::max);
    list.retain(|(_, l)| clear(l) >= least.min(0.85 * best));
    if list.is_empty() {
        return Livery { field: Azure.into(), figure: Or.into(), other: Gules.into() };
    }
    let mut l = *rng.weighted(&list);
    if rng.chance(0.12) && l.field != l.other {
        // The same colours the other way round.
        l = Livery { field: l.other, figure: l.figure, other: l.field };
    }
    l
}

/// A livery of the inks that were asked for, completed only where they cannot stand alone.
fn with_locked(rng: &mut Rng, list: &[(f64, Livery)], p: &Palette, strict: bool, locked: &[Ink]) -> Livery {
    let fits = |on: Ink, under: Ink| on != under && allowed(p, strict, on, under);
    if let [one] = locked {
        let with: Vec<(f64, Livery)> = list.iter().filter(|(_, l)| l.field == *one || l.figure == *one).cloned().collect();
        if !with.is_empty() {
            return *rng.weighted(&with);
        }
        let partner = partner(rng, p, &[*one]);
        return Livery { field: *one, figure: partner, other: *one };
    }
    let mut pairs = vec![];
    for a in locked {
        for b in locked {
            if fits(*b, *a) {
                pairs.push((*a, *b));
            }
        }
    }
    if pairs.is_empty() {
        let (a, c) = (locked[rng.below(locked.len())], locked[rng.below(locked.len())]);
        return Livery { field: a, figure: partner(rng, p, &[a, c]), other: c };
    }
    let (field, figure) = *rng.pick(&pairs);
    let thirds: Vec<Ink> = locked.iter().copied().filter(|i| *i != field && fits(figure, *i)).collect();
    Livery { field, figure, other: if thirds.is_empty() { field } else { *rng.pick(&thirds) } }
}

/// A figure colour for fields that have none among the chosen colours.
fn partner(rng: &mut Rng, p: &Palette, fields: &[Ink]) -> Ink {
    let mut v: Vec<Ink> = [Or, Argent, Argent, Or, Sable, Azure, Gules, Vert].map(Ink::T).to_vec();
    v.retain(|i| fields.iter().all(|f| clash(p, *i, *f).is_none()));
    if v.is_empty() {
        let l = |c: Rgb| c.luminance();
        let mean = fields.iter().map(|f| l(p.resolve(*f))).sum::<f64>() / fields.len().max(1) as f64;
        return if mean > 0.3 { Sable.into() } else { Argent.into() };
    }
    *rng.pick(&v)
}
