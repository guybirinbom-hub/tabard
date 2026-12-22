//! The words of heraldry with what they mean and how they look.

use super::words::{self, Join};
use crate::color::Tincture;
use crate::model::{Coat, Fill, Layer, Line};
use crate::{divisions, lines, ordinaries, patterns};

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

pub fn entries() -> Vec<Entry> {
    let mut out = vec![];
    let mut push = |chapter, id: &str, word: String, plain: String, insert: String, picture| out.push(Entry { chapter, id: id.into(), word, plain, insert, picture });
    for t in Tincture::ALL {
        push(Chapter::Tinctures, t.id(), t.name().into(), t.plain().into(), t.name().into(), Coat::plain(*t));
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
    /// Whether it answers a search, by either kind of word.
    pub fn matches(&self, query: &str) -> bool {
        let text = words::fold(&format!("{} {}", self.word, self.plain));
        words::fold(query).split_whitespace().all(|w| text.contains(w))
    }
}
