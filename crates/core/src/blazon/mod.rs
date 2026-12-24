//! Blazon, the language of heraldry, written and read.
//!
//! Text and drawing meet in the middle, in [`ast::Arms`]: reading goes text → [`read`] → arms →
//! [`compose`] → coat, and writing goes coat → [`analyse`] → arms → [`write`] (or [`plain`], for
//! everyday English) → text.

mod analyse;
mod ast;
mod catalogue;
mod compose;
mod drawn;
pub mod glossary;
mod lexer;
mod outside;
mod plain;
mod read;
pub mod roll;
mod words;
mod write;

#[cfg(test)]
mod tests;

pub use outside::Outside;
pub use read::arms_in;

use crate::color::Ink;
use crate::model::{Coat, Document, Shape};
use crate::{shapes, util};
use std::ops::Range;

/// Blazon of the field and its contents.
pub fn describe_coat(doc: &Document, coat: &Coat) -> String {
    let arms = analyse::arms(doc, coat, &shapes::geom(&doc.shape));
    write::arms(&arms, &voice(doc))
}

/// Blazon of the whole achievement, externals included.
pub fn describe(doc: &Document) -> String {
    outside::add(describe_coat(doc, &doc.coat), outside::blazon(doc))
}

/// The whole design in everyday words, for people who do not read blazon.
pub fn describe_plain(doc: &Document) -> String {
    let arms = analyse::arms(doc, &doc.coat, &shapes::geom(&doc.shape));
    outside::add_plain(plain::arms(&arms, &voice(doc)), outside::plain(doc))
}

fn voice(doc: &Document) -> write::Voice<'_> {
    write::Voice { doc, flag: is_flag(&doc.shape.kind) }
}

fn is_flag(shape: &str) -> bool {
    util::find(shapes::ALL, shape).is_some_and(|i| matches!(i.group, "Flags" | "Banners"))
}

/// What the words of a blazon mean, without working out how the coat looks. Quick enough for every
/// key stroke.
pub fn words_of(text: &str) -> Vec<Word> {
    read::text(text, &Document::default()).3
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub coat: Coat,
    /// Crest, supporters, mantling and motto, where the text goes on to them.
    pub outside: Outside,
    /// Things that were not understood or were guessed, for showing to the user.
    pub notes: Vec<Note>,
    /// What each understood word was taken for, in the order of the text.
    pub words: Vec<Word>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub kind: NoteKind,
    /// A whole sentence.
    pub text: String,
    /// The words it is about, as bytes of the source.
    pub at: Option<Range<usize>>,
    /// Texts that could stand there instead, best first.
    pub suggestions: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    /// Taken for something similar.
    Guess,
    /// Something the blazon has to say was missing, and a choice was made.
    Missing,
    /// Skipped.
    Unknown,
}

/// A run of words with one meaning.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    /// Bytes of the source.
    pub at: Range<usize>,
    pub kind: WordKind,
    /// The colour, for tinctures.
    pub ink: Option<Ink>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordKind {
    Tincture,
    Division,
    Line,
    Ordinary,
    Charge,
    /// Arms used by name.
    Arms,
    Number,
    Place,
    /// "armed", "pierced", "to sinister".
    Detail,
    /// Words that only join others.
    Joint,
    Unknown,
}

/// Reads a blazon such as "Azure, a bend Or between two mullets Argent" for a shield.
///
/// Fails only when nothing at all was understood; the error says what to write instead.
pub fn parse(text: &str) -> Result<Parsed, String> {
    parse_on(text, &Shape::default())
}

/// Reads a blazon and lays it out for a field of the given shape.
pub fn parse_on(text: &str, shape: &Shape) -> Result<Parsed, String> {
    parse_for(text, &Document { shape: shape.clone(), ..Default::default() })
}

/// Reads a blazon for a design: it is laid out for the shape of that, and may name its artwork.
pub fn parse_for(text: &str, doc: &Document) -> Result<Parsed, String> {
    if text.trim().is_empty() {
        return Err("Start with the colour of the field, for example “Azure, a bend Or”.".into());
    }
    let (arms, outside, notes, words) = read::text(text, doc);
    let Some(arms) = arms else {
        return Err("None of this could be read as a blazon. Start with the colour of the field, then say what is on it, for example “Azure, a bend Or”.".into());
    };
    let coat = compose::coat(&arms, &shapes::geom(&doc.shape));
    Ok(Parsed { coat, outside, notes, words })
}
