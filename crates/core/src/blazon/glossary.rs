//! The words of heraldry with what they mean and how they look.

use super::words::{self, Join};
use crate::color::Tincture;
use crate::model::{Coat, Fill, Layer, Line};
use crate::{divisions, lines, ordinaries, patterns};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chapter {
    Tinctures,
    Furs,
    Divisions,
    Lines,
    Ordinaries,
    Postures,
}

impl Chapter {
    pub const ALL: [Chapter; 6] = [Chapter::Tinctures, Chapter::Ordinaries, Chapter::Divisions, Chapter::Lines, Chapter::Furs, Chapter::Postures];

    pub fn name(self) -> &'static str {
        match self {
            Chapter::Tinctures => "Tinctures",
            Chapter::Furs => "Furs and patterns",
            Chapter::Divisions => "Divided fields",
            Chapter::Lines => "Edges",
            Chapter::Ordinaries => "Ordinaries",
            Chapter::Postures => "Postures",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Chapter::Tinctures => "The colours. Or and Argent are the metals; they stand out against the others.",
            Chapter::Furs => "Surfaces made of small repeated figures.",
            Chapter::Divisions => "Ways of splitting the field. The first colour named is the upper or left one.",
            Chapter::Lines => "Shapes for the edges of bands and divisions, named after them: “a fess wavy”.",
            Chapter::Ordinaries => "Bands, crosses and borders: the oldest and simplest figures.",
            Chapter::Postures => "How beasts and birds hold themselves, named after them: “a lion passant”.",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub chapter: Chapter,
    pub id: String,
    /// "a bend", "per pale", "Or".
    pub word: String,
    /// What it means in everyday words.
    pub plain: String,
    /// What to put into a blazon.
    pub insert: String,
    /// A coat that shows it.
    pub picture: Coat,
}

/// Postures with a charge that shows them.
const POSTURES: &[(&str, &str, &str)] = &[
    ("rampant", "rearing up on one hind leg, the usual way for lions", "lion_rampant"),
    ("passant", "walking, one forepaw raised", "lion_passant"),
    ("passant guardant", "walking and looking at the viewer", "lion_passant_guardant"),
    ("sejant", "sitting", "lion_sejant"),
    ("statant", "standing on all four feet", "hind_statant"),
    ("courant", "running", "greyhound_courant"),
    ("displayed", "spread out flat, as eagles usually are", "eagle"),
    ("embowed", "arched, as dolphins usually are", "dolphin"),
    ("erased", "a head torn off, with a ragged edge", "lion_head_erased"),
    ("couped", "cut off cleanly", "horse_head_couped"),
    ("caboshed", "a head seen from the front, without a neck", "stag_head_caboshed"),
    ("nowed", "tied in a knot", "serpent"),
];

/// Words that have no picture of their own.
const OTHERS: &[(&str, &str)] = &[
    ("counterchanged", "in the colours of the field, swapped over where it changes"), ("proper", "in natural colours"), ("impaling", "side by side with, as of husband and wife"),
    ("overall", "lying across everything else"), ("over all", "lying across everything else"), ("in chief", "at the top"), ("in base", "at the bottom"),
    ("dexter", "left as you look at it, the right of whoever holds the shield"), ("sinister", "right as you look at it"), ("in dexter chief", "at the top left"),
    ("in sinister chief", "at the top right"), ("in dexter base", "at the bottom left"), ("in sinister base", "at the bottom right"), ("in pale", "one above the other"),
    ("in fess", "side by side"), ("in bend", "in a line from the top left to the bottom right"), ("in saltire", "crossed, or placed like an X"), ("in cross", "placed like a +"),
    ("in orle", "around the edge"), ("cotised", "with thin stripes along both sides"), ("voided", "with the middle cut out"), ("fimbriated", "with a thin edge in another colour"),
    ("armed", "claws, teeth, horns or beak in this colour"), ("langued", "tongue in this colour"), ("semy", "scattered all over with"), ("pierced", "with a round hole"),
];

/// One word or phrase of a blazon explained.
#[derive(Clone, Debug)]
pub struct Meaning {
    /// Names the picture.
    pub id: String,
    pub plain: String,
    pub picture: Option<Coat>,
}

/// What a phrase, as marked by the reader, means.
pub fn explain(phrase: &str) -> Option<Meaning> {
    let bare = |s: &str| {
        let k = words::key(s);
        k.strip_prefix("a ").or(k.strip_prefix("an ")).unwrap_or(&k).to_string()
    };
    let wanted = bare(phrase);
    if let Some(e) = all().iter().find(|e| bare(&e.word) == wanted) {
        return Some(Meaning { id: e.picture_name(), plain: e.plain.clone(), picture: Some(e.picture.clone()) });
    }
    if let Some((_, plain)) = OTHERS.iter().find(|o| o.0 == wanted) {
        return Some(Meaning { id: wanted, plain: (*plain).into(), picture: None });
    }
    let hit = super::catalogue::find(&wanted.split(' ').collect::<Vec<_>>())?;
    let layer = Layer::charge(hit.id, "azure").at(0.5, 0.5, 0.8);
    Some(Meaning { id: format!("charge:{}", hit.id), plain: super::plain::noun(hit.id), picture: Some(Coat::plain("argent").with(layer)) })
}

/// The whole glossary, chapter by chapter.
pub fn all() -> &'static [Entry] {
    static ALL: OnceLock<Vec<Entry>> = OnceLock::new();
    ALL.get_or_init(entries)
}

fn entries() -> Vec<Entry> {
    let mut out = vec![];
    let mut push = |chapter, id: &str, word: String, plain: String, insert: String, picture| out.push(Entry { chapter, id: id.into(), word, plain, insert, picture });
    for t in Tincture::ALL {
        let plain = match t {
            Tincture::Or => "gold, which may be shown as yellow",
            Tincture::Argent => "silver, usually shown as white",
            t => t.plain(),
        };
        push(Chapter::Tinctures, t.id(), t.name().into(), plain.into(), t.name().into(), Coat::plain(*t));
    }
    for i in ordinaries::ALL {
        let Some(t) = words::term(words::ORDINARIES, i.id) else { continue };
        let word = if t.many.is_empty() { t.one.to_string() } else { format!("{} {}", words::article(t.one), t.one) };
        let insert = format!("{word} Or");
        push(Chapter::Ordinaries, i.id, word, t.plain(false), insert, Coat::plain("azure").with(Layer::ordinary(i.id, "or")));
    }
    for i in divisions::ALL.iter().filter(|i| i.id != "plain") {
        let Some(t) = words::term(words::DIVISIONS, i.id) else { continue };
        let uses = divisions::uses(i.id);
        let fills = ["gules", "argent", "azure", "or"].map(Fill::from)[..uses.fills.clamp(2, 4)].to_vec();
        let names: Vec<String> = fills.iter().map(super::write::fill).collect();
        let count = if uses.count { " of six" } else { "" };
        let insert = format!("{}{count} {}", super::write::capital(t.one), super::write::list(&names));
        push(Chapter::Divisions, i.id, t.one.into(), t.plain.into(), insert, Coat::divided(i.id, fills));
    }
    for i in lines::ALL.iter().filter(|i| i.id != "plain") {
        let Some(t) = words::term(words::LINES, i.id) else { continue };
        let fess = Layer::ordinary("fess", "gules").ord(|o| o.line = Line::from(i.id));
        push(Chapter::Lines, i.id, t.one.into(), format!("{} edges", t.plain), t.one.into(), Coat::plain("argent").with(fess));
    }
    for i in patterns::ALL {
        let Some(p) = words::pattern(i.id) else { continue };
        let (a, b) = patterns::default_inks(i.id).unwrap_or(("argent".into(), "azure".into()));
        let f = Fill::pattern(i.id, a, b);
        let word = match p.join {
            Join::Over => p.term.one.to_string(),
            _ => super::write::capital(p.term.one),
        };
        push(Chapter::Furs, i.id, word, p.term.plain.into(), super::write::fill(&f), Coat::plain(f));
    }
    for (word, plain, charge) in POSTURES {
        push(Chapter::Postures, word, (*word).into(), (*plain).into(), (*word).into(), Coat::plain("argent").with(Layer::charge(charge, "gules").at(0.5, 0.5, 0.8)));
    }
    out
}

impl Entry {
    /// Tells the pictures of all entries apart.
    pub fn picture_name(&self) -> String {
        format!("{:?}:{}", self.chapter, self.id)
    }

    /// Whether it answers a search, by either kind of word.
    pub fn matches(&self, query: &str) -> bool {
        let text = words::fold(&format!("{} {}", self.word, self.plain));
        words::fold(query).split_whitespace().all(|w| text.contains(w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_can_be_read() {
        for e in all().iter().filter(|e| matches!(e.chapter, Chapter::Ordinaries | Chapter::Divisions | Chapter::Tinctures | Chapter::Furs)) {
            let text = match e.chapter {
                Chapter::Ordinaries => format!("Azure, {}", e.insert),
                _ => e.insert.clone(),
            };
            let p = crate::blazon::parse(&text).unwrap_or_else(|m| panic!("{text}: {m}"));
            assert!(p.notes.is_empty(), "{text}: {:?}", p.notes);
            assert!(!e.plain.is_empty(), "{text}");
        }
    }

    #[test]
    fn explains_words() {
        assert!(explain("a fess").unwrap().plain.contains("horizontal"));
        assert!(explain("lions rampant").unwrap().picture.is_some());
        assert_eq!(explain("counterchanged").unwrap().picture, None);
        assert!(explain("xyzzy").is_none());
    }
}
