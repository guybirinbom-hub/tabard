//! What has been dealt, kept and used, apart from how it looks on screen.

use std::collections::{hash_map::DefaultHasher, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use crate::preview::clock;
use tabard_core::random::{self, Recipe};
use tabard_core::Document;

/// Where the designs of a deal come from.
#[derive(Clone, PartialEq)]
pub enum Source {
    Recipe(Recipe),
    /// Variations of a design.
    Like { of: Saved, amount: f64, colours_only: bool },
}

/// An endless row of designs: a source and where to start.
#[derive(Clone, PartialEq)]
pub struct Deal {
    pub source: Source,
    pub seed: u64,
}

/// A finished design with a short name for its pictures.
#[derive(Clone)]
pub struct Saved {
    pub doc: Rc<Document>,
    pub key: u64,
    /// Number of the design it is a state or a variation of, if it was on the canvas.
    pub design: Option<u64>,
}

impl PartialEq for Saved {
    fn eq(&self, other: &Saved) -> bool {
        self.key == other.key
    }
}

impl Saved {
    pub fn new(mut doc: Document) -> Saved {
        // Layer ids depend on what else was open and make no difference to the picture.
        doc.assign_ids();
        Saved { key: hash(&doc.to_json()), doc: Rc::new(doc), design: None }
    }

    pub fn of(studio: &crate::studio::Studio) -> Saved {
        Saved { design: Some(studio.design()), ..Saved::new(studio.doc.clone()) }
    }

    pub fn copy(&self) -> Document {
        (*self.doc).clone()
    }

    pub fn thumb(&self) -> String {
        format!("saved:{:x}", self.key)
    }
}

fn hash(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

impl Deal {
    /// Tells the designs of this deal from those of others.
    fn key(&self) -> u64 {
        hash(&match &self.source {
            Source::Recipe(r) => format!("{r:?}"),
            Source::Like { of, amount, colours_only } => format!("{} {amount} {colours_only}", of.key),
        })
    }

    fn make(&self, n: u64) -> Document {
        match &self.source {
            Source::Recipe(r) => random::generate(r, n),
            Source::Like { of, colours_only: true, .. } => random::recolour(&of.doc, n),
            Source::Like { of, amount, .. } => random::vary(&of.doc, n, *amount),
        }
    }
}

/// Designs that were made already.
#[derive(Default)]
pub struct Made {
    designs: HashMap<(u64, u64), Saved>,
    /// Deal and design, to avoid showing the same twice in one deal.
    shown: HashSet<(u64, u64)>,
    /// Tries so far for designs that are not good enough yet.
    tries: HashMap<(u64, u64), u64>,
    /// When to stop for this frame: making one takes a few milliseconds.
    until: f64,
    /// How many more may be made in this frame.
    left: u32,
}

const MOST_MADE: usize = 1200;
const PER_FRAME: u32 = 2;
/// Tries to find one that was not shown yet. A small design has only so many variations.
const TRIES: u64 = 6;

impl Made {
    /// `time` is in milliseconds.
    pub fn start_frame(&mut self, time: f64) {
        self.left = PER_FRAME;
        self.until = clock() + time;
        if self.designs.len() > MOST_MADE {
            self.designs.clear();
            self.shown.clear();
            self.tries.clear();
        }
    }

    /// The `n`th design of a deal, or `None` if it has to wait for the next frame.
    pub fn get(&mut self, deal: &Deal, n: u64) -> Option<Saved> {
        let seed = deal.seed.wrapping_add(n);
        let key = (deal.key(), seed);
        if let Some(d) = self.designs.get(&key) {
            return Some(d.clone());
        }
        self.left = self.left.checked_sub(1)?;
        let mut salt = self.tries.remove(&key).unwrap_or(0);
        let made = loop {
            if self.until < clock() {
                // Goes on from here in the next frame.
                self.tries.insert(key, salt);
                return None;
            }
            let design = if let Source::Like { of, .. } = &deal.source { of.design } else { None };
            let made = Saved { design, ..Saved::new(deal.make(seed ^ (salt << 48))) };
            salt += 1;
            if self.shown.insert((key.0, made.key)) || salt == TRIES {
                break made;
            }
        };
        self.designs.insert(key, made.clone());
        Some(made)
    }
}

/// Deals one can leaf through like pages.
pub struct Deals {
    list: Vec<Deal>,
    at: usize,
}

const MOST_DEALS: usize = 200;

impl Deals {
    pub fn new(first: Deal) -> Deals {
        Deals { list: vec![first], at: 0 }
    }

    pub fn now(&self) -> &Deal {
        &self.list[self.at]
    }

    /// Changes the current deal instead of starting another.
    pub fn adjust(&mut self, source: Source) {
        self.list[self.at].source = source;
    }

    pub fn push(&mut self, deal: Deal) {
        self.list.truncate(self.at + 1);
        self.list.push(deal);
        if self.list.len() > MOST_DEALS {
            self.list.remove(0);
        }
        self.at = self.list.len() - 1;
    }

    pub fn can_go(&self, back: bool) -> bool {
        if back { self.at > 0 } else { self.at + 1 < self.list.len() }
    }

    pub fn go(&mut self, back: bool) {
        if self.can_go(back) {
            self.at = if back { self.at - 1 } else { self.at + 1 };
        }
    }

    /// Goes back to the last deal that was invented from a recipe.
    pub fn leave_variations(&mut self) {
        while matches!(self.now().source, Source::Like { .. }) && self.at > 0 {
            self.at -= 1;
        }
    }
}

/// Newest first, without repeats.
pub fn remember(list: &mut Vec<Saved>, design: Saved, most: usize) {
    list.retain(|d| *d != design);
    list.insert(0, design);
    list.truncate(most);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deal(seed: u64) -> Deal {
        Deal { source: Source::Recipe(Recipe::default()), seed }
    }

    #[test]
    fn leafing_through_deals() {
        let mut d = Deals::new(deal(0));
        assert!(!d.can_go(true) && !d.can_go(false));
        d.push(deal(1));
        d.push(deal(2));
        d.go(true);
        d.go(true);
        d.go(true);
        assert_eq!(d.now().seed, 0);
        d.go(false);
        d.push(deal(9));
        assert!(d.now().seed == 9 && !d.can_go(false));
        let of = Saved::new(Document::default());
        d.push(Deal { source: Source::Like { of, amount: 0.5, colours_only: false }, seed: 4 });
        d.leave_variations();
        assert_eq!(d.now().seed, 9);
    }

    #[test]
    fn designs_are_made_a_few_at_a_time() {
        let mut m = Made::default();
        m.start_frame(f64::INFINITY);
        let got = (0..6).filter(|n| m.get(&deal(0), *n).is_some()).count();
        assert_eq!(got, PER_FRAME as usize);
        m.start_frame(f64::INFINITY);
        assert!(m.get(&deal(0), 0) == m.get(&deal(0), 0));
    }

    #[test]
    fn a_deal_repeats_itself_less_than_chance() {
        let of = Saved::new(random::generate(&Recipe { strict: true, ..Default::default() }, 5));
        let deal = Deal { source: Source::Like { of, amount: 0.5, colours_only: true }, seed: 1 };
        let mut m = Made::default();
        let keys: HashSet<u64> = (0..12).map(|n| {
            m.start_frame(f64::INFINITY);
            m.get(&deal, n).expect("one per frame is allowed").key
        }).collect();
        let by_chance: HashSet<u64> = (1..13).map(|seed| Saved::new(deal.make(seed)).key).collect();
        assert!(keys.len() > by_chance.len(), "{} {}", keys.len(), by_chance.len());
    }

    #[test]
    fn nothing_is_remembered_twice() {
        let named = |n: &str| Saved::new(Document { name: n.into(), ..Default::default() });
        let mut list = vec![];
        for n in ["a", "b", "a", "c"] {
            remember(&mut list, named(n), 3);
        }
        assert_eq!(list.iter().map(|s| s.doc.name.as_str()).collect::<Vec<_>>(), ["c", "a", "b"]);
    }
}
