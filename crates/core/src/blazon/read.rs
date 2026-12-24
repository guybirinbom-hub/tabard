//! Reads blazon. Forgiving by design: whatever is not understood is noted and skipped.

use super::ast::*;
use super::catalogue::{self, Hit};
use super::lexer::{self, Tok, MAX_TOKENS};
use super::words::{self, Index, Join};
use super::outside::{self, Outside};
use super::{Note, NoteKind, Word, WordKind};
use crate::color::{Ink, Rgb, Tincture};
use crate::model::*;
use crate::externals::{COLLARS, COMPARTMENTS, CREST_SURROUNDS, CROWNS, HELMS, PAVILIONS, WREATHS};
use crate::{charges, divisions, ordinaries, patterns, Info};
use std::ops::Range;

/// Coats inside coats; also what keeps brackets from exhausting the stack.
const MAX_DEPTH: usize = 5;
const MAX_ITEMS: usize = 60;
/// Spelling searches per text, which are the slow part.
const MAX_GUESSES: usize = 40;

/// Everything a text says: the arms, what is around them, remarks, and what each word was taken for.
/// Artwork that it names is looked for in `doc`.
pub fn text(src: &str, doc: &Document) -> (Option<Arms>, Outside, Vec<Note>, Vec<Word>) {
    let mut r = Reader::new(src, doc);
    let sections = r.sections();
    let mut arms = None;
    let mut outside = Outside::default();
    for (head, toks) in sections {
        r.toks = toks;
        r.pos = 0;
        r.open.clear();
        r.seen.clear();
        match head.as_str() {
            "arm" => arms = r.whole(),
            "crest" => r.crest(&mut outside),
            "supporter" => r.supporters(&mut outside),
            "mantling" => r.mantling(&mut outside),
            "motto" => outside.motto = r.motto(),
            "slogan" => outside.slogan = r.motto(),
            "helm" => outside.helm = r.registered(HELMS).map(|x| x.0),
            "crown" => outside.crown = r.registered(CROWNS),
            "compartment" => outside.compartment = r.registered(COMPARTMENTS),
            "mounting" => outside.mounting = r.mounting(),
            _ => r.around_shield(&mut outside),
        }
        r.leftovers();
    }
    let arms = arms.filter(|_| r.understood > 0);
    r.words.sort_by_key(|w| w.at.start);
    (arms, outside, r.notes, r.words)
}

/// Where the arms stand in a text that may go on to a crest and the like: without their heading, and
/// without the full stop before the next one.
pub fn arms_in(src: &str) -> Range<usize> {
    let toks = lexer::split(src).0;
    let heads: Vec<_> = (0..toks.len()).filter_map(|i| Some((i, heading(&toks, i)?))).collect();
    let own = heads.iter().rposition(|(i, _)| toks[*i].s == "arm");
    let after = |i: usize| toks.get(i).map_or(src.len(), |t| t.at.start);
    let start = own.map_or(0, |n| after(heads[n].0 + heads[n].1));
    let end = heads.get(own.map_or(0, |n| n + 1)).map_or(src.len(), |(i, _)| i.checked_sub(1).map_or(0, after));
    start.min(end)..end
}

/// How many words and marks the heading of a section takes up, such as "Crest:", if there is one at `i`.
fn heading(toks: &[Tok], i: usize) -> Option<usize> {
    let t = &toks[i];
    let after_stop = i == 0 || matches!(toks[i - 1].w.as_str(), "." | ";");
    // "Around the shield:" is the one heading of several words.
    let colon = toks[i + 1..].iter().take(if t.s == "around" { 3 } else { 1 }).position(|n| n.w == ":");
    let comma = toks.get(i + 1).is_some_and(|n| matches!(n.w.as_str(), "," | "\""));
    // "Mantling Gules", at the start of a sentence, needs no mark.
    let sentence = i > 0 && toks[i - 1].w == "." && !matches!(t.s.as_str(), "arm" | "around" | "crown" | "helm");
    let is_one = after_stop && outside::head(&t.s) && (colon.is_some() || comma || sentence);
    is_one.then(|| 1 + colon.map_or(usize::from(toks.get(i + 1).is_some_and(|n| n.w == ",")), |c| c + 1))
}

struct Reader<'a> {
    src: &'a str,
    doc: &'a Document,
    toks: Vec<Tok>,
    pos: usize,
    depth: usize,
    pub words: Vec<Word>,
    pub notes: Vec<Note>,
    /// Colours named so far in the coat being read, for "of the first".
    seen: Vec<Fill>,
    /// Quarters still to be described, innermost last.
    open: Vec<Quarters>,
    guesses: usize,
    /// Parts of the text that meant something.
    understood: usize,
}

struct Quarters {
    left: Vec<usize>,
    /// Told apart as dexter and sinister instead of by number.
    halves: bool,
}

struct Mark {
    pos: usize,
    words: usize,
    notes: usize,
    seen: usize,
    understood: usize,
}

/// A colour, and small charges strewn over it.
struct Paint {
    fill: Fill,
    strewn: Option<Item>,
}

/// What a colour is for.
#[derive(Clone, Copy, PartialEq)]
enum Area {
    Field,
    /// One of the colours of a divided field.
    Share,
    /// Something on the field, where stripes and checks have to be patterns.
    Thing,
}

enum Noun {
    Ordinary(&'static str),
    Charge(Hit),
}

/// Words that join things and mean nothing on their own.
const JOINTS: &[&str] = &["and", "another", "with", "between", "within", "on", "upon", "charged", "over", "overall", "in", "each", "all", "both", "the", "of", "a", "an"];
const FILLER: &[&str] = &[
    "the", "of", "with", "and", "being", "is", "all", "whole", "field", "arm", "shield", "respectively", "therein", "also", "plus", "its", "his", "their",
    "as", "from", "to", "are", "viz", "for", "same", "bearing", "having", "together", "then", "a", "an", "by", "point", "piece", "that", "which", "has", "enclosed",
    "growing", "out", "issuing", "issuant", "standing", "placed", "set", "there", "tinctured", "colour",
];
/// Word, meaning, and what might do instead.
type Absent = (&'static str, &'static str, &'static str);
/// What a blazon written by the program says of shapes drawn by hand.
const DRAWN: &str = "drawn figure";
/// Things of heraldry that the library has no drawing of.
pub const ABSENT: &[Absent] = &[
    ("chaplet", "a wreath of flowers", "annulet"), ("shuttle", "a weaver’s shuttle", "fusil"), ("leek", "a vegetable", "garb"), ("spur", "a horseman’s spur", "mullet"),
    ("hawk lure", "two wings joined by a cord", "wing"), ("falcon lure", "two wings joined by a cord", "wing"), ("lure", "two wings joined by a cord", "wing"),
    ("gurge", "a whirlpool", "annulet"), ("cockatrice", "a cock with a dragon’s tail", "basilisk"), ("fraise", "a strawberry flower", "cinquefoil"),
];
/// Words for parts of a charge, by the colour they stand for.
const SECOND: &[&str] = &[
    "armed", "beaked", "membered", "hilted", "hafted", "barbed", "slipped", "attired", "unguled", "crowned", "crined", "maned", "ported", "garnished",
    "stringed", "leaved", "banded", "winged", "legged", "bezanted", "rigged", "pommelled", "shafted", "tusked", "horned", "hooved", "hoofed", "collared", "belled", "stalked", "headed", "steeled", "port",
];
const THIRD: &[&str] = &["langued", "seeded", "masoned", "jewelled", "gemmed", "fructed", "flagged", "feathered", "flighted", "embellished", "eyed", "windowed", "window", "jessed"];

/// Words of the grammar itself.
const GRAMMAR: &[&str] = &[
    "counterchanged", "proper", "impaling", "surmounted", "debruised", "oppressed", "thereon", "bearing", "charged", "semy", "fimbriated", "edged", "outlined", "pierced", "unpierced",
    "inverted", "reversed", "contourny", "conjoined", "voided", "cotised", "enhanced", "abased", "throughout", "couped", "bendwise", "fesswise", "palewise", "bendways", "fessways",
    "paleways", "barwise", "barways", "crossed", "quarter", "grand", "proportion", "shading", "fading", "coloured", "colour", "dexter", "sinister", "compony", "gobony", "bezanty",
    "platy", "ermined", "breast", "shoulder", "wing", "neck", "body", "wreath", "torse", "word", "letter", "text", "inscription", "small", "large", "great", "little", "plain",
    "field", "shield", "background", "banner", "blazon", "escutcheon", "strand", "pendant", "petal", "spoke", "tooth", "double", "doubly", "treble", "triple", "quadruple", "endorsed",
    "charge", "doubled", "lined", "upper", "lower", "half", "side", "flank", "canton", "overall",
];
pub const OWN_WORDS: [&[&str]; 5] = [GRAMMAR, JOINTS, FILLER, SECOND, THIRD];

impl<'a> Reader<'a> {
    pub fn new(src: &'a str, doc: &'a Document) -> Reader<'a> {
        let (toks, cut) = lexer::split(src);
        let mut r = Reader {
            src,
            doc,
            toks,
            pos: 0,
            depth: 0,
            words: vec![],
            notes: vec![],
            seen: vec![],
            open: vec![],
            guesses: 0,
            understood: 0,
        };
        if cut {
            r.note(NoteKind::Unknown, "The text is too long; only the beginning was read.".into(), None, vec![]);
        }
        r
    }

    // ---- The parts of an achievement ----

    /// Splits the text at headings such as "Crest:".
    fn sections(&mut self) -> Vec<(String, Vec<Tok>)> {
        let mut out = vec![("arm".to_string(), vec![])];
        let toks = std::mem::take(&mut self.toks);
        let mut i = 0;
        while i < toks.len() {
            let t = &toks[i];
            if let Some(len) = heading(&toks, i) {
                out.push((t.s.clone(), vec![]));
                i += len;
                continue;
            }
            out.last_mut().expect("starts with one").1.push(t.clone());
            i += 1;
        }
        if out.len() > 1 && out[0].1.is_empty() && out.iter().skip(1).any(|s| s.0 == "arm") {
            out.remove(0);
        }
        out
    }

    /// The arms, and a remark for every word after them.
    fn whole(&mut self) -> Option<Arms> {
        self.correct();
        self.field_first();
        // Words before the field that mean nothing are stepped over.
        for _ in 0..MAX_TOKENS {
            if let Some(mut a) = self.arms() {
                while !self.at_end() {
                    let from = self.pos;
                    self.items(&mut a);
                    if self.pos == from {
                        self.pos += 1;
                    }
                }
                self.settle(&mut a);
                return Some(a);
            }
            if self.at_end() {
                return None;
            }
            self.unknown(false);
        }
        None
    }

    /// "A red lion on a gold shield" names the field last; it is moved to where a blazon has it.
    fn field_first(&mut self) {
        let end = self.toks.iter().rposition(|t| t.is_word()).map_or(0, |i| i + 1);
        let ground = |t: &Tok| matches!(t.w.as_str(), "field" | "shield" | "flag" | "banner" | "background" | "ground");
        if end < 4 || !ground(&self.toks[end - 1]) || self.field_starts(0) {
            return;
        }
        let at = (1..end - 2).rev().find(|i| self.toks[*i].w == "on" && self.tincture_at(i + 1 + usize::from(matches!(self.w(i + 1), "a" | "an" | "the"))).is_some());
        let Some(at) = at else { return };
        let mut field = self.toks.split_off(at);
        field.truncate(end - at - 1);
        field.push(Tok { w: ",".into(), s: ",".into(), at: field[0].at.clone() });
        field.drain(..1 + usize::from(matches!(field[1].w.as_str(), "a" | "an" | "the")));
        field.append(&mut self.toks);
        self.toks = field;
    }

    /// Remarks on whatever a section still says once it was read.
    fn leftovers(&mut self) {
        while !self.at_end() {
            let from = self.pos;
            if !self.skip_syms() {
                self.unknown(false);
            }
            self.pos = self.pos.max(from + 1);
        }
    }

    fn one_figure(&mut self) -> Option<Figurine> {
        self.skip_syms();
        let mut i = self.item(true)?;
        if i.pending {
            i.pending = false;
        }
        outside::figurine(&i)
    }

    /// "on a wreath Or and Azure, a demi-lion Gules"
    fn crest(&mut self, out: &mut Outside) {
        self.correct();
        for _ in 0..60 {
            self.skip_syms();
            if self.at_end() {
                return;
            }
            let from = self.pos;
            self.eat(&["on", "upon"]);
            self.eat(&["a", "the"]);
            if self.eat(&["wreath", "torse"]) {
                for w in ["of", "the", "colour"] {
                    self.eat(&[w]);
                }
                out.torse = out.torse.or(self.pair());
                continue;
            }
            self.pos = from;
            if out.crest.is_none() {
                out.crest = self.one_figure();
            }
            if self.pos == from {
                self.unknown(true);
            }
            if out.crest.is_some() {
                self.comma();
                if self.eat(&["between", "before"]) {
                    out.between = self.registered(CREST_SURROUNDS);
                }
                return;
            }
        }
    }

    /// "dexter, a lion Or; sinister, a unicorn Argent" or "two lions Or"
    fn supporters(&mut self, out: &mut Outside) {
        self.correct();
        let mut found: Vec<(Option<bool>, Figurine)> = vec![];
        // The side that was named last, whether it is still without a figure, and whether both share
        // one: "dexter and sinister, a lion".
        let mut right = None;
        let mut bare = false;
        let mut both = false;
        let mut pair = false;
        for _ in 0..60 {
            self.skip_syms();
            if self.at_end() || found.len() == 2 {
                break;
            }
            for w in ["on", "to", "the", "and"] {
                self.eat(&[w]);
            }
            if self.eat(&["dexter"]) || self.eat(&["sinister"]) {
                right = Some(self.words.last().is_some_and(|w| self.src.get(w.at.clone()).is_some_and(|s| words::word(s) == "sinister")));
                both |= bare;
                bare = true;
                continue;
            }
            bare = false;
            pair |= words::read_number(self.w(0)) == Some(2);
            let from = self.pos;
            match self.one_figure() {
                Some(f) => found.push((right, f)),
                // Artwork that is not there was read and remarked on.
                None if self.pos > from => {}
                None => self.unknown(true),
            }
        }
        let mut found = found.into_iter();
        let Some((side, first)) = found.next() else { return };
        let other = match found.next() {
            Some(f) if !pair => Some(f.1),
            // "Dexter, a lion" leaves the other side empty.
            None if side.is_some() && !both && !pair => None,
            _ => Some(first.clone()),
        };
        out.supporters = Some(if side == Some(true) { (other, Some(first)) } else { (Some(first), other) });
    }

    /// A kind from a registry and its colour, from the whole rest of the section.
    fn registered(&mut self, list: &'static [Info]) -> Option<(&'static str, Option<Ink>)> {
        let rest: Vec<&str> = self.toks[self.pos..].iter().filter(|t| t.is_word()).map(|t| t.s.as_str()).collect();
        let kind = outside::kind_named(list, &rest.join(" "));
        if kind.is_none() {
            self.unknown(false);
            return None;
        }
        let from = self.pos;
        let mut ink = None;
        // The colour comes last: "a collar of roses Or".
        let n = self.toks.iter().rposition(|t| t.is_word()).map_or(from, |i| i + 1);
        if let Some(at) = (from..n).find(|i| self.tincture_at(i - from).is_some_and(|(_, k)| i + k == n)) {
            self.pos = at;
            ink = self.tincture();
        }
        let to = if ink.is_some() { self.toks.len().min(self.pos) } else { self.toks.len() };
        self.words.push(Word { at: self.range(from, to), kind: WordKind::Detail, ink: None });
        self.pos = self.toks.len();
        kind.map(|k| (k, ink))
    }

    /// "Gules doubled Argent"
    fn mantling(&mut self, out: &mut Outside) {
        self.skip_syms();
        let Some(outer) = self.paint(Area::Field) else { return self.unknown(false) };
        self.skip_syms();
        while !self.at_end() && self.tincture_at(0).is_none() && self.phrase(words::patterns()).is_none() {
            self.pos += 1;
        }
        let lining = self.paint(Area::Field).map_or_else(|| Fill::from("argent"), |p| p.fill);
        out.mantling = Some((outer.fill, lining));
    }

    /// "a robe of estate Gules doubled Ermine; behind it two swords in saltire Argent"
    fn around_shield(&mut self, out: &mut Outside) {
        let all = std::mem::take(&mut self.toks);
        for clause in all.split(|t| t.w == ";") {
            self.toks = clause.to_vec();
            self.pos = 0;
            let has = |list: &[&str]| clause.iter().any(|t| list.contains(&t.s.as_str()));
            if has(&["behind"]) {
                out.behind = self.behind().or(out.behind.take());
            } else if has(&["wreath", "garland"]) {
                out.wreath = self.registered(WREATHS);
            } else if has(&["collar", "ribbon", "riband", "garter", "rosary", "chain", "bead", "chaplet"]) {
                out.collar = self.registered(COLLARS);
            } else {
                let rest: Vec<&str> = clause.iter().map(|t| t.s.as_str()).collect();
                let Some(kind) = outside::kind_named(PAVILIONS, &rest.join(" ")) else {
                    self.leftovers();
                    continue;
                };
                while !self.at_end() && self.tincture_at(0).is_none() && self.phrase(words::patterns()).is_none() {
                    self.pos += 1;
                }
                let before = out.mantling.take();
                self.mantling(out);
                out.pavilion = out.mantling.take().map(|(outer, lining)| (kind, outer, lining));
                out.mantling = before;
            }
            self.leftovers();
        }
    }

    /// "behind it two swords in saltire Argent"
    fn behind(&mut self) -> Option<(&'static str, Figurine)> {
        for w in ["behind", "it", "the", "shield"] {
            self.eat(&[w]);
        }
        let words = self.ahead(0).join(" ");
        if let Some(kind) = ["flag cross", "spear and flag"].iter().position(|w| words.contains(w)) {
            self.take(self.toks.len() - self.pos, WordKind::Detail, None);
            return Some((["flags", "spears"][kind], Behind::default().figure));
        }
        let mut item = self.item(true)?;
        let What::Charges(g) = &mut item.what else { return None };
        let mut n = g.arrangement.count;
        // Crossed pairs may be one drawing of the library.
        if let Some(pair) = catalogue::CROSSED.iter().find(|c| c.1 == g.charge) {
            (g.charge, n) = (pair.0.into(), 2);
        }
        let kind = match n {
            1 => "pale",
            2 => "saltire",
            3 => "saltire_and_pale",
            _ => "fan",
        };
        self.pos = self.toks.len();
        outside::figurine(&item).map(|f| (kind, f))
    }

    /// "flown from a pole, fringed Or"
    fn mounting(&mut self) -> Option<(&'static str, Option<Ink>)> {
        let pole = if self.toks.iter().any(|t| t.s == "crossbar") { "crossbar" } else if self.toks.iter().any(|t| t.s == "pole") { "side" } else { "none" };
        let fringe = self.toks.iter().position(|t| t.s == "fringed").and_then(|i| self.tincture_at(i + 1));
        self.take(self.toks.len() - self.pos, WordKind::Detail, None);
        Some((pole, fringe.map(|f| f.0)))
    }

    fn motto(&mut self) -> Option<String> {
        self.skip_syms();
        if self.w(0) == "\"" {
            let text = self.s(0).to_string();
            self.take(1, WordKind::Arms, None);
            return Some(text);
        }
        let n = self.toks.len() - self.pos;
        if n == 0 {
            return None;
        }
        let text: String = self.original(self.pos, self.toks.len()).trim_end_matches('.').into();
        self.take(n, WordKind::Arms, None);
        Some(text)
    }

    // ---- Moving through the words ----

    fn w(&self, i: usize) -> &str {
        self.toks.get(self.pos + i).map_or("", |t| t.w.as_str())
    }

    fn s(&self, i: usize) -> &str {
        self.toks.get(self.pos + i).map_or("", |t| t.s.as_str())
    }

    pub fn at_end(&self) -> bool {
        self.pos >= self.toks.len()
    }

    fn at_sym(&self) -> bool {
        self.toks.get(self.pos).is_some_and(|t| !t.is_word() && t.w != "\"")
    }

    fn save(&self) -> Mark {
        Mark { pos: self.pos, words: self.words.len(), notes: self.notes.len(), seen: self.seen.len(), understood: self.understood }
    }

    fn back(&mut self, m: Mark) {
        self.pos = m.pos;
        self.words.truncate(m.words);
        self.notes.truncate(m.notes);
        self.seen.truncate(m.seen);
        self.understood = m.understood;
    }

    fn range(&self, from: usize, to: usize) -> Range<usize> {
        let last = self.toks.len().saturating_sub(1);
        match (self.toks.get(from), self.toks.get((to.max(from + 1) - 1).min(last))) {
            (Some(a), Some(b)) => a.at.start..b.at.end.max(a.at.end),
            _ => self.src.len()..self.src.len(),
        }
    }

    /// Takes `n` words and remembers what they were.
    fn take(&mut self, n: usize, kind: WordKind, fill: Option<&Fill>) {
        let at = self.range(self.pos, self.pos + n);
        self.words.push(Word { at, kind, ink: fill.map(Fill::main_ink) });
        self.pos += n;
        if !matches!(kind, WordKind::Joint | WordKind::Number) {
            self.understood += 1;
        }
    }

    pub fn note(&mut self, kind: NoteKind, text: String, at: Option<Range<usize>>, suggestions: Vec<String>) {
        if self.notes.len() < 40 && !self.notes.iter().any(|n| n.text == text && n.kind == kind) {
            self.notes.push(Note { kind, text, at, suggestions });
        }
    }

    fn original(&self, from: usize, to: usize) -> String {
        self.src.get(self.range(from, to)).unwrap_or("").to_string()
    }

    /// Takes the word if it is one of these.
    fn eat(&mut self, list: &[&str]) -> bool {
        let hit = list.contains(&self.w(0)) || list.contains(&self.s(0));
        if hit && !self.at_end() {
            self.take(1, WordKind::Joint, None);
        }
        hit
    }

    /// Takes a sequence of words.
    fn eat_all(&mut self, phrase: &str) -> bool {
        let n = phrase.split(' ').count();
        let hit = phrase.split(' ').enumerate().all(|(i, p)| self.w(i) == p || self.s(i) == p);
        if hit {
            self.take(n, WordKind::Joint, None);
        }
        hit
    }

    fn skip_syms(&mut self) -> bool {
        let from = self.pos;
        while self.at_sym() && !matches!(self.w(0), "(" | ")") {
            self.pos += 1;
        }
        self.pos > from
    }

    fn comma(&mut self) -> bool {
        let hit = self.w(0) == ",";
        self.pos += usize::from(hit);
        hit
    }

    /// Words from here to the next mark, in the singular.
    fn ahead(&self, skip: usize) -> Vec<&str> {
        self.toks[(self.pos + skip).min(self.toks.len())..].iter().take(9).take_while(|t| t.is_word()).map(|t| t.s.as_str()).collect()
    }

    /// Longest phrase of an index that starts here, unless its words are the beginning of a colour:
    /// "pale green".
    fn phrase(&self, index: &Index) -> Option<(&'static str, usize)> {
        self.phrase_at(index, 0).filter(|(_, n)| self.tincture_at(0).is_none_or(|c| c.1 <= *n))
    }

    fn phrase_at(&self, index: &Index, skip: usize) -> Option<(&'static str, usize)> {
        let words = self.ahead(skip);
        (1..=words.len()).rev().find_map(|n| index.get(&words[..n].join(" ")).map(|id| (*id, n)))
    }

    // ---- Colours ----

    fn tincture_at(&self, skip: usize) -> Option<(Ink, usize)> {
        let t = self.toks.get(self.pos + skip)?;
        if t.w.starts_with('#') {
            return Rgb::parse(&t.w).map(|c| (Ink::Custom(c), 1));
        }
        let free = self.phrase_at(words::colours(), skip).and_then(|(id, n)| words::colour(id).map(|c| (Ink::Custom(c), n)));
        let named = self.phrase_at(words::tinctures(), skip).and_then(|(id, n)| Tincture::from_id(id).map(|t| (Ink::T(t), n)));
        match (free, named) {
            (Some(a), Some(b)) => Some(if a.1 > b.1 { a } else { b }),
            (a, b) => a.or(b),
        }
    }

    fn tincture(&mut self) -> Option<Ink> {
        let (ink, n) = self.tincture_at(0)?;
        self.take(n, WordKind::Tincture, Some(&ink.into()));
        // "blue-coloured", "of gold colour"
        if matches!(self.w(0), "coloured" | "colour") {
            self.pos += 1;
        }
        Some(ink)
    }

    /// "of the field", "of the second".
    fn of_the(&mut self, field: Option<&Fill>) -> Option<Fill> {
        let at = usize::from(self.w(0) == "of");
        let at = at + usize::from(self.w(at) == "the");
        if at == 0 {
            return None;
        }
        let fill = match self.w(at) {
            "field" => field.cloned().or_else(|| self.seen.first().cloned()),
            "last" | "same" | "like" => self.seen.last().cloned(),
            w => {
                let n = words::read_ordinal(w).filter(|_| at > 0 && self.w(at + 1) != "quarter")? as usize;
                if self.seen.get(n - 1).is_none() {
                    let (from, to) = (self.pos, self.pos + at + 1);
                    let text = format!("“{}” points to a colour that has not been named.", self.original(from, to));
                    let at = self.range(from, to);
                    self.note(NoteKind::Unknown, text, Some(at), vec![]);
                }
                self.seen.get(n - 1).cloned().or_else(|| self.seen.last().cloned())
            }
        }?;
        self.take(at + 1, WordKind::Tincture, Some(&fill));
        Some(fill)
    }

    fn remember(&mut self, f: &Fill) {
        if !self.seen.contains(f) {
            self.seen.push(f.clone());
        }
    }

    /// A colour, fur or pattern.
    fn paint(&mut self, area: Area) -> Option<Paint> {
        let plain = |fill| Some(Paint { fill, strewn: None });
        if let Some(f) = self.of_the(None) {
            return plain(f);
        }
        if let Some(f) = self.fur() {
            self.remember(&f);
            return plain(f);
        }
        if area == Area::Thing {
            if let Some(f) = self.small_pattern() {
                return plain(f);
            }
        }
        if let Some((id, n)) = self.phrase(words::patterns()).filter(|(id, _)| words::pattern(id).is_some_and(|p| p.join == Join::Both)) {
            // "scaly" and so on always name two colours; without them it is another word.
            let m = self.save();
            self.take(n, WordKind::Division, None);
            if let Some((a, b)) = self.pair() {
                return plain(Fill::pattern(id, a, b));
            }
            self.back(m);
        }
        let a = self.tincture()?;
        self.remember(&a.into());
        if self.eat_all("shading to") || self.eat_all("fading to") {
            if let Some(b) = self.tincture() {
                return plain(Fill::Gradient { a, b, angle: 0.0, radial: false });
            }
        }
        let (fill, strewn) = self.strewn_over(a, area == Area::Field);
        Some(Paint { fill, strewn })
    }

    /// "Ermine", "vairy Or and Gules".
    fn fur(&mut self) -> Option<Fill> {
        if let Some((id, n)) = self.phrase(words::vairy()) {
            let m = self.save();
            self.take(n, WordKind::Division, None);
            match self.pair() {
                Some((a, b)) => return Some(Fill::pattern(id, a, b)),
                None => self.back(m),
            }
        }
        let (id, n) = self.phrase(words::patterns())?;
        let join = words::pattern(id)?.join;
        if !matches!(join, Join::Fur(_) | Join::Vair(_)) {
            return None;
        }
        // An ermine spot is a charge.
        if self.s(n) == "spot" {
            return None;
        }
        let (a, b) = patterns::default_inks(id)?;
        let fill = Fill::pattern(id, a, b);
        self.take(n, WordKind::Tincture, Some(&fill));
        if matches!(join, Join::Vair(_)) {
            if let Some((a, b)) = self.pair() {
                return Some(Fill::pattern(id, a, b));
            }
        }
        Some(fill)
    }

    /// "Or and Gules"
    fn pair(&mut self) -> Option<(Ink, Ink)> {
        let m = self.save();
        self.eat(&["of"]);
        let a = self.tincture();
        self.comma();
        self.eat(&["and"]);
        match (a, self.tincture()) {
            (Some(a), Some(b)) => {
                self.remember(&a.into());
                self.remember(&b.into());
                Some((a, b))
            }
            _ => {
                self.back(m);
                None
            }
        }
    }

    /// Checks and stripes for the surface of a band or a charge.
    fn small_pattern(&mut self) -> Option<Fill> {
        const SMALL: &[(&str, &str, f64)] = &[
            ("chequy", "checks", 0.0), ("lozengy", "lozenges", 0.0), ("fusily", "lozenges", 0.0), ("fusily_bendy", "lozenges", 0.0),
            ("chevronny", "zigzag", 0.0), ("bendy", "diagonal_stripes", 0.0), ("bendy_sinister", "diagonal_stripes", 90.0),
            ("barry", "diagonal_stripes", 45.0), ("paly", "diagonal_stripes", -45.0), ("gyronny", "triangles", 0.0),
        ];
        let m = self.save();
        let compony = matches!(self.w(0), "compony" | "gobony" | "componee" | "gobonated" | "gobonee" | "compone" | "countercompony");
        let (kind, angle, n) = if compony {
            ("checks", 0.0, 1)
        } else {
            let (id, n) = self.phrase(words::divisions())?;
            let s = SMALL.iter().find(|s| s.0 == id)?;
            (s.1, s.2, n)
        };
        self.take(n, WordKind::Division, None);
        self.line_word();
        self.pieces();
        let Some((a, b)) = self.pair() else {
            self.back(m);
            return None;
        };
        let scale = if compony { 1.6 } else { 1.0 };
        Some(Fill::Pattern { kind: kind.into(), a, b, scale, angle })
    }

    /// "… semy-de-lis Or", "… billety Or", "… semy of mullets Or" after the colour of the ground.
    fn strewn_over(&mut self, a: Ink, field: bool) -> (Fill, Option<Item>) {
        let plain = Fill::from(a);
        let m = self.save();
        // After a comma it could only be the whole field that is strewn, and a fret is a thing on it.
        if self.comma() && (!field || self.w(0) == "fretty") {
            self.back(m);
            return (plain, None);
        }
        for (word, ink) in [("bezanty", Tincture::Or), ("besanty", Tincture::Or), ("platy", Tincture::Argent)] {
            if self.w(0) == word {
                self.take(1, WordKind::Charge, None);
                return (Fill::pattern("bezanty", a, ink), None);
            }
        }
        if self.w(0) == "ermined" && self.tincture_at(1).is_some() {
            self.take(1, WordKind::Division, None);
            let b = self.tincture().unwrap_or(a);
            return (Fill::pattern("ermine", a, b), None);
        }
        if let Some((id, n)) = self.phrase(words::patterns()).filter(|(id, _)| words::pattern(id).is_some_and(|p| p.join == Join::Over)) {
            self.take(n, WordKind::Charge, None);
            if let Some(b) = self.tincture() {
                self.remember(&b.into());
                return (Fill::pattern(id, a, b), None);
            }
            // "goutty de sang" and friends name the colour by the liquid.
            if id == "goutty" {
                const DROPS: &[(&str, Tincture)] = &[
                    ("sang", Tincture::Gules), ("eau", Tincture::Argent), ("deau", Tincture::Argent), ("larme", Tincture::Azure), ("poix", Tincture::Sable),
                    ("or", Tincture::Or), ("dor", Tincture::Or), ("olive", Tincture::Vert), ("dolive", Tincture::Vert), ("huile", Tincture::Vert),
                ];
                let skip = usize::from(matches!(self.w(0), "de" | "d"));
                if let Some(d) = DROPS.iter().find(|d| d.0 == self.s(skip)) {
                    self.take(skip + 1, WordKind::Tincture, Some(&d.1.into()));
                    return (Fill::pattern(id, a, d.1), None);
                }
            }
            self.back(m);
            return (plain, None);
        }
        if self.eat(&["semy"]) {
            if let Some(item) = self.semy() {
                return (plain, Some(item));
            }
        }
        self.back(m);
        (plain, None)
    }

    /// The charges after "semy".
    fn semy(&mut self) -> Option<Item> {
        for w in ["with", "of", "de"] {
            self.eat(&[w]);
        }
        let mut i = self.item(true)?;
        let What::Charges(g) = &mut i.what else { return None };
        g.arrangement = Arrangement::of("semy", 5);
        Some(i)
    }

    // ---- The field ----

    /// One coat of arms.
    pub fn arms(&mut self) -> Option<Arms> {
        if self.depth >= MAX_DEPTH {
            return None;
        }
        self.depth += 1;
        let seen = std::mem::take(&mut self.seen);
        let mut out = self.one_coat();
        self.seen = seen;
        self.depth -= 1;
        if let Some(a) = out.take() {
            let m = self.save();
            self.skip_syms();
            if matches!(self.w(0), "impaling" | "impale" | "impaled") {
                self.take(1, WordKind::Division, None);
                for w in ["with", "by"] {
                    self.eat(&[w]);
                }
                self.skip_syms();
                let right = self.arms().unwrap_or_else(|| self.blank("the arms on the right"));
                let division = Division { kind: "per_pale".into(), ..Default::default() };
                return Some(Arms { division, parts: vec![a, right], ..Default::default() });
            }
            self.back(m);
            return Some(a);
        }
        None
    }

    fn one_coat(&mut self) -> Option<Arms> {
        self.skip_syms();
        if self.w(0) == "(" {
            let mut a = self.bracketed()?;
            self.items(&mut a);
            self.settle(&mut a);
            return Some(a);
        }
        let mut a = self.field()?;
        self.items(&mut a);
        self.settle(&mut a);
        Some(a)
    }

    /// Arms in brackets, and no further.
    fn bracketed(&mut self) -> Option<Arms> {
        self.pos += 1;
        let inner = self.arms();
        self.pos += usize::from(self.w(0) == ")");
        inner
    }

    fn blank(&mut self, what: &str) -> Arms {
        let at = self.range(self.pos.saturating_sub(1), self.pos);
        self.note(NoteKind::Missing, format!("Nothing was said about {what}."), Some(at), vec![]);
        Arms::plain(Fill::default())
    }

    /// Arms of the roll used by name.
    fn named(&mut self) -> Option<Arms> {
        let words = self.ahead(0);
        let (entry, n) = (1..=words.len().min(4)).rev().find_map(|n| super::roll::quoted(&words[..n].join(" ")).map(|e| (e, n)))?;
        // "Fusily bendwise" is no name, but "England" may be followed by anything.
        self.take(n, WordKind::Arms, None);
        let mut inner = Reader::new(entry.blazon, self.doc);
        inner.depth = self.depth;
        inner.arms()
    }

    fn field(&mut self) -> Option<Arms> {
        self.preamble();
        if let Some(a) = self.named() {
            return Some(a);
        }
        if let Some(a) = self.divided() {
            return Some(a);
        }
        if let Some(p) = self.paint(Area::Field) {
            let mut a = Arms::plain(p.fill);
            a.items.extend(p.strewn);
            return Some(a);
        }
        // Straight to the charges: leave the field to be guessed.
        let m = self.save();
        let mut probe = Arms::default();
        self.items(&mut probe);
        let any = !probe.items.is_empty();
        self.back(m);
        if any {
            let at = self.range(self.pos, self.pos + 1);
            self.note(NoteKind::Missing, "The colour of the field comes first in a blazon, and none was given. Drawn on Argent (white).".into(), Some(at), vec!["Argent,".into()]);
            return Some(Arms::plain(Fill::default()));
        }
        None
    }

    /// "Arms:", "on a field", "a shield".
    fn preamble(&mut self) {
        while matches!(self.s(0), "arm" | "blazon" | "coat" | "escutcheon") && (self.w(1) == ":" || self.w(1) == "of") {
            self.pos += 2;
        }
        let mut n = usize::from(self.w(0) == "on");
        n += usize::from(matches!(self.w(n), "a" | "an" | "the"));
        if matches!(self.w(n), "field" | "shield" | "flag" | "banner" | "background") {
            self.take(n + 1, WordKind::Joint, None);
            self.eat(&["of"]);
            self.skip_syms();
        } else if n > 0 && self.tincture_at(n).is_some_and(|(_, k)| matches!(self.w(n + k), "field" | "shield" | "flag" | "banner" | "background")) {
            // "a blue shield with …"
            self.pos += n;
        }
    }

    /// Field words after a plain colour: "azure field with".
    fn after_paint(&mut self) {
        if matches!(self.w(0), "field" | "shield" | "flag" | "banner" | "background") {
            self.pos += 1;
            self.eat(&["with"]);
        }
    }

    fn line_word(&mut self) -> Option<&'static str> {
        let (id, n) = self.phrase(words::lines())?;
        self.take(n, WordKind::Line, None);
        Some(id)
    }

    /// "of six", "of eight pieces"
    fn pieces(&mut self) -> Option<u32> {
        let at = usize::from(self.w(0) == "of");
        let (n, len) = self.number_at(at)?;
        if at == 0 && !matches!(self.s(len), "piece") {
            return None;
        }
        self.take(at + len, WordKind::Number, None);
        if matches!(self.s(0), "piece" | "quarter") {
            self.pos += 1;
        }
        Some(n)
    }

    fn number_at(&self, skip: usize) -> Option<(u32, usize)> {
        let n = words::read_number(self.w(skip))?;
        // "twenty one", from "twenty-one"
        match words::read_number(self.w(skip + 1)) {
            Some(m) if n >= 20 && n % 10 == 0 && m < 10 && self.w(skip).chars().all(char::is_alphabetic) => Some((n + m, 2)),
            _ => Some((n, 1)),
        }
    }

    /// Name of a division; some have a comma in them, as "per fess, the chief per pale".
    fn division_name(&self) -> Option<(&'static str, usize)> {
        let plain = self.phrase(words::divisions())?;
        if self.w(plain.1) != "," {
            return Some(plain);
        }
        let words: Vec<&str> = self.ahead(0).into_iter().chain(self.ahead(plain.1 + 1)).collect();
        let longer = (plain.1 + 1..=words.len().min(9)).rev().find_map(|n| words::divisions().get(&words[..n].join(" ")).map(|id| (*id, n + 1)));
        Some(longer.unwrap_or(plain))
    }

    fn divided(&mut self) -> Option<Arms> {
        let (id, n) = self.division_name()?;
        self.take(n, WordKind::Division, None);
        let mut d = Division { kind: id.into(), ..Default::default() };
        if id == "gyronny" {
            // Of eight, unless another number is given.
            d.count = 8;
        }
        let count = |r: &mut Self, d: &mut Division| {
            if let Some(n) = r.pieces() {
                d.count = n.clamp(1, 64);
                if d.kind == "quarterly" && n > 4 {
                    d.kind = ["quarterly_of_six", "quarterly_of_eight", "quarterly_of_nine", "quarterly_of_twelve"]
                        [match n { 5..=6 => 0, 7..=8 => 1, 9 => 2, _ => 3 }].into();
                }
            }
        };
        for _ in 0..2 {
            // "potenty" is a line, but "potenty Or and Vert" a pattern.
            let pattern = self.phrase(words::vairy()).is_some_and(|(_, n)| self.tincture_at(n).is_some_and(|(_, k)| self.w(n + k) == "and" && self.tincture_at(n + k + 1).is_some()));
            let line = if pattern && d.kind != "plain" { None } else { self.line_word() };
            if let Some(l) = line {
                d.line.kind = l.into();
            }
            count(self, &mut d);
        }
        if matches!(d.kind.as_str(), "barry" | "paly") {
            // "barry of six per pale Or and Azure counterchanged"
            let other = if d.kind == "barry" { ("per_pale", "barry_per_pale") } else { ("per_fess", "paly_per_fess") };
            if let Some((_, n)) = self.phrase(words::divisions()).filter(|(k, _)| *k == other.0) {
                self.take(n, WordKind::Division, None);
                d.kind = other.1.into();
            }
        }
        self.eat(&["counterchanged"]);
        let m = self.save();
        self.skip_syms();
        if self.label(d.kind == "per_pale").is_some() {
            return Some(self.marshalled(d));
        }
        self.back(m);
        let from = self.pos;
        let mut parts = self.shares(&d);
        // "Barry of ten Or and Sable" may also be said "of ten pieces" at the end.
        if let Some(n) = self.pieces() {
            d.count = n.clamp(1, 64);
        }
        if self.w(0) == "in" && matches!(self.s(1), "proportion") || self.w(1) == "the" && self.s(2) == "proportion" {
            d.weights = self.proportions();
        }
        self.eat(&["counterchanged"]);
        let wanted = if divisions::uses(&d.kind).fills > 2 { 3 } else { 2 };
        if parts.len() < wanted.min(2) {
            let at = self.range(from.saturating_sub(n), from);
            self.note(NoteKind::Missing, format!("“{}” needs two colours.", self.original(from.saturating_sub(n), from)), Some(at), vec![]);
            while parts.len() < 2 {
                let taken = parts.first().map(|p| p.fill.main_ink());
                let spare = ["argent", "azure"].map(Ink::from).into_iter().find(|i| Some(*i) != taken).unwrap_or_default();
                parts.push(Arms::plain(spare.into()));
            }
        }
        Some(Arms { division: d, parts, ..Default::default() })
    }

    /// "in the proportions 2:1:1"
    fn proportions(&mut self) -> Vec<f64> {
        let from = self.pos;
        self.pos += 1;
        self.pos += usize::from(self.w(0) == "the") + 1;
        let mut v = vec![];
        while let Some(x) = self.w(0).parse::<f64>().ok().filter(|x| x.is_finite() && *x > 0.0 && v.len() < 24) {
            v.push(x.min(1e4));
            self.pos += 1;
            if matches!(self.w(0), ":" | "," | "to") && self.w(1).parse::<f64>().is_ok() {
                self.pos += 1;
            }
        }
        let n = self.pos - from;
        self.pos = from;
        self.take(n, WordKind::Number, None);
        // Per cent and the like: brought down to small numbers.
        let least = v.iter().copied().fold(f64::MAX, f64::min);
        if v.iter().any(|x| *x > 50.0) {
            v.iter_mut().for_each(|x| *x /= least);
        }
        v
    }

    /// Colours of a divided field.
    fn shares(&mut self, d: &Division) -> Vec<Arms> {
        let usual = divisions::uses(&d.kind).fills.max(2);
        let stripes = super::write::labels(d, 2)[0].len() > 2;
        let mut parts: Vec<Arms> = vec![];
        while parts.len() < 24 {
            let m = self.save();
            if !parts.is_empty() {
                let comma = self.comma();
                let and = self.eat(&["and"]);
                if !(comma || and) && self.tincture_at(0).is_none() {
                    self.back(m);
                    break;
                }
            }
            let part = if parts.len() < usual { self.share(stripes) } else { self.extra_share(stripes) };
            match part {
                Some(p) => parts.push(p),
                None => {
                    self.back(m);
                    break;
                }
            }
        }
        parts
    }

    /// `stripes`: the area is cut into many pieces, which take a pattern better than a division.
    fn share(&mut self, stripes: bool) -> Option<Arms> {
        if self.w(0) == "(" || self.w(0) == "in" && self.w(1) == "chief" {
            return if self.w(0) == "(" { self.arms() } else { None };
        }
        if let Some(a) = self.named() {
            return Some(a);
        }
        if let Some(f) = stripes.then(|| self.small_pattern()).flatten() {
            return Some(Arms::plain(f));
        }
        if self.depth < MAX_DEPTH && self.phrase(words::divisions()).is_some() {
            self.depth += 1;
            let a = self.divided();
            self.depth -= 1;
            return a;
        }
        let p = self.paint(Area::Share)?;
        let mut a = Arms::plain(p.fill);
        a.items.extend(p.strewn);
        Some(a)
    }

    /// A colour beyond the usual number, only when it is clearly part of the list.
    fn extra_share(&mut self, stripes: bool) -> Option<Arms> {
        let (_, n) = self.tincture_at(0)?;
        let next = self.w(n);
        if !(next.is_empty() || matches!(next, "," | ";" | "." | "and" | ")" | "in")) {
            return None;
        }
        self.share(stripes)
    }

    // ---- Quarters ----

    /// Numbers of quarters that come next, if they are still wanted: "1 and 4", "second quarter".
    fn label(&self, halves: bool) -> Option<(Vec<usize>, usize)> {
        let mut p = 0;
        if halves {
            let skip = usize::from(self.w(p) == "the");
            let n = ["dexter", "sinister"].iter().position(|d| *d == self.w(p + skip))?;
            // "in dexter chief" is a place, not a half.
            if matches!(self.w(p + skip + 1), "chief" | "base" | "hand" | "flank" | "arm") {
                return None;
            }
            let mut end = p + skip + 1;
            end += usize::from(matches!(self.s(end), "half" | "side" | "part"));
            return Some((vec![n + 1], end + usize::from(matches!(self.w(end), "," | ":" | "."))));
        }
        p += usize::from(matches!(self.w(p), "in"));
        p += usize::from(self.w(p) == "the");
        let mut v = vec![];
        let mut digits = false;
        loop {
            let w = self.w(p);
            let n = words::read_ordinal(w).or_else(|| w.parse().ok().inspect(|_| digits = true));
            match n {
                Some(n) if (1..=20).contains(&n) => v.push(n as usize),
                _ => break,
            }
            p += 1;
            let sep = matches!(self.w(p), "and" | ",");
            let more = |i: usize| words::read_ordinal(self.w(i)).is_some() || self.w(i).parse::<u32>().is_ok();
            let skip = usize::from(sep) + usize::from(sep && self.w(p + 1) == "and");
            if skip == 0 || !more(p + skip) {
                break;
            }
            p += skip;
        }
        if v.is_empty() {
            return None;
        }
        let bare = v.len() == 1 && digits;
        for w in ["grand", "quarter", "grandquarter"] {
            p += usize::from(self.s(p) == w);
        }
        let mut marked = false;
        while matches!(self.w(p), "," | ":" | "." | ")" | ";") {
            p += 1;
            marked = true;
        }
        // "2 lions" is a number of lions.
        if bare && !marked && !self.field_starts(p) {
            return None;
        }
        Some((v, p))
    }

    fn field_starts(&self, skip: usize) -> bool {
        self.tincture_at(skip).is_some()
            || self.phrase_at(words::divisions(), skip).is_some()
            || self.phrase_at(words::patterns(), skip).is_some()
            || self.w(skip) == "("
            || (1..=3).any(|n| super::roll::quoted(&self.ahead(skip).into_iter().take(n).collect::<Vec<_>>().join(" ")).is_some())
    }

    /// Whether the numbers that come next belong to a quartering that is being read.
    fn at_label(&self) -> bool {
        self.open.iter().any(|q| self.label(q.halves).is_some_and(|(v, _)| v.iter().all(|n| q.left.contains(n))))
    }

    fn marshalled(&mut self, d: Division) -> Arms {
        let total = divisions::uses(&d.kind).regions.unwrap_or(d.count.clamp(2, 24) as usize).clamp(2, 24);
        self.open.push(Quarters { left: (1..=total).collect(), halves: d.kind == "per_pale" });
        let mut groups: Vec<(Vec<usize>, Arms)> = vec![];
        loop {
            let m = self.save();
            self.skip_syms();
            self.eat(&["and"]);
            let left = &self.open.last().expect("pushed above").left;
            let Some((v, n)) = self.label(d.kind == "per_pale").filter(|(v, _)| v.iter().all(|n| left.contains(n))) else {
                self.back(m);
                break;
            };
            self.take(n, WordKind::Number, None);
            let left = &mut self.open.last_mut().expect("pushed above").left;
            left.retain(|n| !v.contains(n));
            let arms = self.arms().unwrap_or_else(|| self.blank("one of the quarters"));
            groups.push((v, arms));
        }
        self.open.pop();
        let parts = self.assign(&d, total, groups);
        Arms { division: d, parts, ..Default::default() }
    }

    /// Parts in the order of the model: two when they alternate as in a plain quartering.
    fn assign(&mut self, d: &Division, total: usize, mut groups: Vec<(Vec<usize>, Arms)>) -> Vec<Arms> {
        for (v, _) in &mut groups {
            v.sort_unstable();
            v.dedup();
        }
        groups.sort_by_key(|g| g.0.first().copied());
        if groups.len() == 2 && total > 2 {
            let labels = super::write::labels(d, 2);
            if groups.iter().zip(&labels).all(|(g, l)| g.0 == *l) {
                return groups.into_iter().map(|g| g.1).collect();
            }
        }
        (1..=total)
            .map(|n| match groups.iter().find(|g| g.0.contains(&n)) {
                Some(g) => g.1.clone(),
                None => self.blank(&format!("quarter {n}")),
            })
            .collect()
    }

    // ---- Things on the field ----

    fn items(&mut self, a: &mut Arms) {
        self.after_paint();
        while a.items.len() < MAX_ITEMS && !self.at_end() {
            self.skip_syms();
            if matches!(self.w(0), ")" | "impaling" | "impale" | "impaled") || self.at_label() || self.whole_follows() {
                return;
            }
            let from = self.pos;
            self.next(a);
            if self.pos == from {
                self.unknown(true);
            }
        }
    }

    /// In the last quarter: whether what comes next lies over the whole.
    fn whole_follows(&self) -> bool {
        let last = self.open.last().is_some_and(|q| q.left.is_empty());
        last && (self.over_all().is_some() || self.w(0) == "the" && self.w(1) == "whole")
    }

    fn over_all(&self) -> Option<usize> {
        match (self.w(0), self.w(1)) {
            ("over", "all") => Some(2),
            ("overall" | "surtout", _) => Some(1),
            ("en", "surtout") => Some(2),
            _ => None,
        }
    }

    /// One step of the list of charges.
    fn next(&mut self, a: &mut Arms) {
        let field = a.parts.is_empty().then(|| a.fill.clone());
        if let Some(n) = self.over_all() {
            self.take(n, WordKind::Joint, None);
            self.skip_syms();
            let from = a.items.len();
            self.one(a, false);
            if let Some(i) = a.items.get_mut(from) {
                i.place = Place::OverAll;
            }
            return;
        }
        for p in ["surmounted by", "debruised by", "oppressed by", "surmounted of", "debruised of"] {
            if self.eat_all(p) {
                if let Some(mut i) = self.item(false) {
                    i.place = Place::OverAll;
                    a.items.push(i);
                }
                return;
            }
        }
        // "both Gules", "all counterchanged", "Or" after a comma: colours what is still without one.
        let m = self.save();
        self.eat_all("the whole");
        self.eat(&["all", "both"]);
        if a.items.iter().any(|i| i.pending) && self.colour_all(a, field.as_ref()) {
            return;
        }
        self.back(m);
        if self.eat(&["between"]) {
            self.around(&mut a.items);
        } else if self.eat_all("each charged with") {
            let mut on = self.carried();
            for g in on.iter_mut().filter_map(|i| if let What::Charges(g) = &mut i.what { Some(g) } else { None }) {
                g.arrangement.kind = super::write::EACH.into();
            }
            match a.items.last_mut() {
                Some(host) => attach(host, on, &mut self.notes),
                None => a.items.extend(on),
            }
        } else if self.on_body() || self.eat_all("charged with") || self.eat(&["thereon", "bearing", "charged"]) {
            for w in ["with", "by"] {
                self.eat(&[w]);
            }
            let on = self.carried();
            match a.items.iter_mut().rev().find(|i| i.place != Place::Between) {
                Some(host) if host.is(GROUND) => a.items.extend(on),
                Some(host) => attach(host, on, &mut self.notes),
                None => a.items.extend(on),
            }
        } else if let Some(v) = self.quarter_places(a) {
            let from = a.items.len();
            self.one(a, true);
            let items: Vec<Item> = a.items.drain(from..).collect();
            put_in_quarters(a, &v, items);
        } else if let Some((spot, n)) = self.leading_spot() {
            self.take(n, WordKind::Place, None);
            self.skip_syms();
            self.at_spot(a, spot);
        } else {
            self.one(a, false);
        }
    }

    /// "on its breast", "charged on the shoulder with"
    fn on_body(&mut self) -> bool {
        let skip = usize::from(self.w(0) == "charged");
        let body = self.w(skip) == "on"
            && matches!(self.w(skip + 1), "the" | "its" | "his" | "her" | "their")
            && matches!(self.s(skip + 2), "breast" | "shoulder" | "body" | "wing" | "neck" | "sail");
        if body {
            self.take(skip + 3, WordKind::Joint, None);
        }
        body
    }

    fn colour_all(&mut self, a: &mut Arms, field: Option<&Fill>) -> bool {
        let swapped = matches!(self.w(0), "counterchanged");
        let proper = self.w(0) == "proper";
        let fill = if swapped || proper {
            self.take(1, WordKind::Tincture, None);
            None
        } else if let Some(f) = self.of_the(field) {
            Some(f)
        } else {
            // Only a colour that ends the clause; otherwise it starts something new.
            let Some((_, n)) = self.tincture_at(0) else { return false };
            if self.toks.get(self.pos + n).is_some_and(|t| t.is_word() && t.w != "and") {
                return false;
            }
            self.paint(Area::Thing).map(|p| p.fill)
        };
        for i in a.items.iter_mut().filter(|i| i.pending) {
            set_look(i, fill.as_ref(), swapped, proper);
        }
        true
    }

    /// "in the second and third quarters", on a plain quartering.
    fn quarter_places(&mut self, a: &Arms) -> Option<Vec<usize>> {
        let quartered = a.division.kind == "quarterly" && a.parts.len() >= 2;
        if !quartered || self.w(0) != "in" {
            return None;
        }
        let (v, n) = self.label(false).filter(|(v, _)| v.iter().all(|n| (1..=4).contains(n)))?;
        self.take(n, WordKind::Place, None);
        Some(v)
    }

    /// A place named before the thing: "in chief three mullets".
    fn leading_spot(&self) -> Option<(&'static str, usize)> {
        let (id, n) = self.phrase(words::spots())?;
        Some((id, n))
    }

    fn at_spot(&mut self, a: &mut Arms, spot: &'static str) {
        let from = a.items.len();
        // Water and mounts belong at the foot anyway.
        let ground = self.phrase_at(words::ordinaries(), usize::from(matches!(self.w(0), "a" | "an"))).is_some_and(|(id, _)| GROUND.contains(&id));
        if spot == "base" && (ground || self.wavy_bars(a)) {
            if ground {
                self.one(a, false);
            }
            return;
        }
        self.one(a, true);
        for i in &mut a.items[from..] {
            i.place = match i.place {
                Place::Field if i.ordinary().is_none() => Place::Spot(spot),
                // "in chief a star between a sun and a moon"
                Place::Spot("dexter") if spot == "chief" => Place::Spot("dexter_chief"),
                Place::Spot("sinister") if spot == "chief" => Place::Spot("sinister_chief"),
                Place::Spot("dexter") if spot == "base" => Place::Spot("dexter_base"),
                Place::Spot("sinister") if spot == "base" => Place::Spot("sinister_base"),
                p => p,
            };
        }
    }

    /// "in base three bars wavy Azure"
    fn wavy_bars(&mut self, a: &mut Arms) -> bool {
        let m = self.save();
        if let Some(mut i) = self.item(false) {
            if let What::Ordinary(o) = &mut i.what {
                if matches!(o.kind.as_str(), "bar" | "barrulet") && matches!(o.line.kind.as_str(), "wavy" | "wavy_crested") {
                    *o = Ordinary { kind: "waves".into(), fill: o.fill.clone(), count: o.count, ..Default::default() };
                    a.items.push(i);
                    return true;
                }
            }
        }
        self.back(m);
        false
    }

    /// The next item, with whatever it carries and stands between.
    fn one(&mut self, a: &mut Arms, charge: bool) {
        self.eat(&["and"]);
        for w in ["with", "within", "also", "all"] {
            self.eat(&[w]);
        }
        if self.over_all().is_some() {
            return;
        }
        if self.eat(&["semy"]) {
            if let Some(i) = self.semy() {
                a.items.insert(0, i);
            }
            return;
        }
        if matches!(self.w(0), "on" | "upon") {
            self.take(1, WordKind::Joint, None);
            self.on(a);
            return;
        }
        if let Some(i) = self.item(charge) {
            a.items.push(i);
            let m = self.save();
            self.comma();
            if self.eat(&["between"]) {
                self.around(&mut a.items);
            } else {
                self.back(m);
            }
        }
    }

    /// After "on": the band, perhaps what it stands between, and what lies on it.
    fn on(&mut self, a: &mut Arms) {
        // "on each", "on the last" speak of what is there already.
        if self.eat(&["each"]) || self.eat_all("the last") {
            let on = self.carried();
            if let Some(host) = a.items.last_mut() {
                attach(host, on, &mut self.notes);
            }
            return;
        }
        let from = a.items.len();
        let Some(host) = self.item(false) else { return };
        a.items.push(host);
        self.comma();
        if self.eat(&["between"]) {
            self.surround(a);
            self.comma();
        }
        self.eat(&["and"]);
        if self.at_label() {
            return;
        }
        if self.eat(&["another"]) {
            // "on a cross Gules another Argent"
            let What::Ordinary(o) = &a.items[from].what else { return };
            let inner = Ordinary { edge: Stroke::default(), cotises: 0, ..o.clone() };
            let mut inner = Item { pending: true, ..Item::new(What::Ordinary(inner)) };
            self.tail(&mut inner);
            return a.items[from].on.push(inner);
        }
        let ground = a.items[from].is(GROUND);
        // A small field of its own can have bands on it.
        let field = a.items[from].is(&["canton", "canton_sinister", "quarter", "escutcheon"]);
        let on = if field { self.item(false).into_iter().collect() } else { self.carried() };
        if on.is_empty() {
            return;
        }
        if ground {
            a.items.extend(on);
        } else {
            attach(&mut a.items[from], on, &mut self.notes);
        }
    }

    /// Things on an ordinary: "a crescent between two mullets Or".
    fn carried(&mut self) -> Vec<Item> {
        let mut out: Vec<Item> = vec![];
        let Some(first) = self.item(true) else { return out };
        out.push(first);
        loop {
            let m = self.save();
            if self.eat(&["between"]) {
                if let Some(mut i) = self.item(true) {
                    i.place = Place::Between;
                    out.push(i);
                    continue;
                }
            } else if self.eat(&["and"]) {
                // "… three mullets Or and a chief Gules": the chief is not on the bend.
                if let Some(i) = self.item(true).filter(|i| i.charges().is_some() && i.place == Place::Field) {
                    out.push(i);
                    continue;
                }
            }
            self.back(m);
            return out;
        }
    }

    /// The same, where the sides may be told apart: "between in chief two mullets and in base a rose".
    fn surround(&mut self, a: &mut Arms) {
        if self.leading_spot().is_none() {
            return self.around(&mut a.items);
        }
        while let Some((spot, n)) = self.leading_spot() {
            self.take(n, WordKind::Place, None);
            self.comma();
            self.at_spot(a, spot);
            let m = self.save();
            self.comma();
            self.eat(&["and"]);
            if self.leading_spot().is_none() {
                return self.back(m);
            }
        }
    }

    /// After "between": what stands on both sides of the last thing.
    fn around(&mut self, items: &mut Vec<Item>) {
        let host = items.iter().rposition(|i| i.place != Place::Between);
        let Some(mut i) = self.item(false).or_else(|| self.item(true)) else { return };
        if let (What::Ordinary(o), Some(h)) = (&i.what, host) {
            // "a bend between two cotises", "a fess between two barrulets"
            if let What::Ordinary(band) = &mut items[h].what {
                if ordinaries::supports(&band.kind).cotises && o.count == 2 && CENTRAL.contains(&o.kind.as_str()) {
                    band.cotises = if o.kind == "bars_gemel" { 2 } else { 1 };
                    if !i.pending && o.fill != band.fill {
                        items[h].cotises = Some(o.fill.clone());
                    }
                    return;
                }
            }
            items.push(i);
            return;
        }
        let lone = |i: &Item| i.place == Place::Field && i.charges().is_some_and(|g| g.arrangement.count <= 1);
        if let (true, Some(h)) = (lone(&i), host) {
            // "between a sun and a moon": one on each side.
            let m = self.save();
            self.comma();
            let other = if self.eat(&["and"]) { self.item(true).filter(lone) } else { None };
            if let Some(mut other) = other {
                let (a, b) = sides(&items[h]);
                (i.place, other.place) = (Place::Spot(a), Place::Spot(b));
                return items.extend([i, other]);
            }
            self.back(m);
        }
        if i.place == Place::Field && host.is_some() {
            i.place = Place::Between;
        }
        items.push(i);
    }

    // ---- One thing ----

    fn count(&mut self) -> Option<u32> {
        if matches!(self.w(0), "a" | "an" | "the") {
            self.take(1, WordKind::Number, None);
            // "a pair of", but not "a pair of scales".
            if self.s(0) == "pair" && self.w(1) == "of" && self.noun(true, 1).is_none() {
                self.take(2, WordKind::Number, None);
                return Some(2);
            }
            return Some(1);
        }
        let (n, len) = self.number_at(0)?;
        self.take(len, WordKind::Number, None);
        Some(n.min(400))
    }

    /// What the next words name. `charge` prefers charges to ordinaries of the same name.
    fn noun(&self, charge: bool, n: u32) -> Option<Noun> {
        let ordinary = self.phrase(words::ordinaries());
        let hit = catalogue::find(&self.ahead(0));
        match (ordinary, hit) {
            (Some((id, len)), Some(h)) => {
                let countable = n <= 1 || ordinaries::supports(id).count || words::term(words::ORDINARIES, id).is_some_and(|t| t.many.is_empty());
                let longer = h.len - h.unused.len() > len;
                // Shields and mounts are charges when there are several, or when on something.
                if longer || charge || !countable { Some(Noun::Charge(h)) } else { Some(Noun::Ordinary(id)) }
            }
            (Some((id, _)), None) => Some(Noun::Ordinary(id)),
            (None, Some(h)) => Some(Noun::Charge(h)),
            (None, None) => None,
        }
    }

    pub fn item(&mut self, charge: bool) -> Option<Item> {
        let m = self.save();
        if let Some(i) = self.lettering() {
            return Some(i);
        }
        if let Some(i) = self.own_charge() {
            return i;
        }
        // "two maces in saltire" is one figure of the library.
        let pair = catalogue::find(&self.ahead(0)).filter(|h| h.len > 2 && words::read_number(self.w(0)).is_some());
        if let Some(hit) = pair {
            let mut item = self.charge(hit, 1);
            self.tail(&mut item);
            return Some(item);
        }
        // "four corner triangles" are one thing too.
        if words::read_number(self.w(0)).is_some() {
            if let Some((id, _)) = self.phrase(words::ordinaries()) {
                let mut item = self.ordinary(id, 1);
                self.tail(&mut item);
                return Some(item);
            }
        }
        let n = self.count();
        while matches!(self.w(0), "small" | "large" | "great" | "big" | "little" | "single" | "plain") && self.noun(charge, 1).is_none() {
            self.pos += 1;
        }
        let number = n.unwrap_or(1).max(1);
        // "a gold lion"
        let mut early = None;
        if self.noun(charge, number).is_none() || self.tincture_at(0).is_some_and(|(_, k)| !catalogue::find(&self.ahead(0)).is_some_and(|h| h.len > k) && self.noun(charge, number).is_some_and(|_| self.w(0) != "rose") && catalogue::find(&self.ahead(k)).is_some()) {
            early = self.tincture();
        }
        if self.absent().is_some() {
            self.back(m);
            return None;
        }
        let mut demi = false;
        if self.w(0) == "demi" && self.phrase(words::ordinaries()).is_none() {
            if let Some(hit) = catalogue::find(&self.ahead(1)) {
                demi = charges::halves(hit.id);
                let at = self.range(self.pos, self.pos + 2);
                self.pos += 1;
                if !demi {
                    self.note(NoteKind::Guess, "There is no upper half of this, so the whole of it is drawn.".into(), Some(at), vec![]);
                }
            }
        }
        let Some(noun) = self.noun(charge, number).or_else(|| self.misspelt()) else {
            self.back(m);
            return None;
        };
        let mut item = match noun {
            Noun::Ordinary(id) => self.ordinary(id, number),
            Noun::Charge(hit) => self.charge(hit, number),
        };
        if let What::Charges(g) = &mut item.what {
            g.params.demi = demi;
        }
        if let Some(ink) = early {
            self.remember(&ink.into());
            set_look(&mut item, Some(&ink.into()), false, false);
        }
        self.tail(&mut item);
        Some(item)
    }

    /// "two charges “Dragon” Or": artwork that belongs to the design. The inner `None` if it has none
    /// of that name.
    fn own_charge(&mut self) -> Option<Option<Item>> {
        let m = self.save();
        let n = self.count();
        let early = self.tincture();
        if !self.at_own_charge() {
            self.back(m);
            return None;
        }
        let at = self.range(self.pos, self.pos + 2);
        let said = super::write::one_line(self.s(1));
        self.take(2, WordKind::Charge, None);
        let names = super::write::own_names(self.doc);
        let key = names.iter().find(|n| n.1 == said).or_else(|| names.iter().find(|n| n.1.to_lowercase() == said.to_lowercase())).map(|n| n.0);
        let charge = key.map_or_else(|| ChargeGroup::default().charge, |k| format!("custom:{k}"));
        let arrangement = Arrangement { kind: String::new(), count: n.unwrap_or(1).max(1), ..Default::default() };
        let mut item = Item { pending: true, ..Item::new(What::Charges(ChargeGroup { charge, arrangement, ..Default::default() })) };
        if let Some(ink) = early {
            self.remember(&ink.into());
            set_look(&mut item, Some(&ink.into()), false, false);
        }
        // Also of one that is not there, or its colour would be taken for that of something else.
        self.tail(&mut item);
        let Some(key) = key else {
            let text = format!("This design has no artwork of its own called “{said}”, so it was left out.");
            self.note(NoteKind::Unknown, text, Some(at), vec![]);
            return Some(None);
        };
        // Artwork with colours of its own needs no other.
        item.pending &= self.doc.assets.get(key).is_some_and(|a| a.tintable);
        Some(Some(item))
    }

    fn at_own_charge(&self) -> bool {
        self.s(0) == "charge" && self.w(1) == "\""
    }

    fn ordinary(&mut self, id: &'static str, n: u32) -> Item {
        let len = self.phrase(words::ordinaries()).map_or(1, |p| p.1);
        self.take(len, WordKind::Ordinary, None);
        let count = if ordinaries::supports(id).count { n.min(24) } else { 1 };
        let o = Ordinary { kind: id.into(), count, fill: Fill::from("or"), ..Default::default() };
        Item { pending: true, ..Item::new(What::Ordinary(o)) }
    }

    fn charge(&mut self, hit: Hit, n: u32) -> Item {
        let from = self.pos;
        let blazon = charges::get(hit.id).map_or_else(String::new, |c| words::key(&c.blazon));
        // "Issuant" and the like speak of where it comes from, not of the drawing.
        let shown = |w: &str| blazon.split(' ').any(|b| b == w) || matches!(w, "issuant" | "naissant");
        let unused: Vec<String> = hit.unused.iter().filter(|i| !shown(self.s(**i))).map(|i| self.original(from + i, from + i + 1)).collect();
        let at = self.range(from, from + hit.len);
        let said = self.original(from, from + 1).to_lowercase();
        self.take(hit.len, WordKind::Charge, None);
        let name = charges::get(hit.id).map_or("", |c| c.blazon.as_str());
        if !unused.is_empty() {
            let text = format!("“{}” is not in the library for this charge; drawn as “{name}”.", unused.join(" "));
            self.note(NoteKind::Guess, text, Some(at), vec![]);
        }
        if matches!(self.s(0), "head" | "face") && !name.contains("head") {
            let to = self.pos + 1;
            let text = format!("There is no drawing of “{}” yet, so the whole of it is drawn.", self.original(from, to));
            self.note(NoteKind::Guess, text, Some(self.range(from, to)), vec![]);
            self.take(1, WordKind::Charge, None);
        }
        let mut g = ChargeGroup { charge: hit.id.into(), arrangement: Arrangement { kind: String::new(), count: n, ..Default::default() }, ..Default::default() };
        // Bezants and the like have their colour in the name; a plate gauntlet is no plate.
        let coloured = roundel(&words::key(&said)).filter(|_| hit.len == 1);
        if let Some(t) = coloured {
            g.charge = "roundel".into();
            g.fill = t.into();
            self.remember(&t.into());
        }
        Item { pending: coloured.is_none(), ..Item::new(What::Charges(g)) }
    }

    /// Roundels named by colour, which the catalogue does not know as charges of their own.
    fn misspelt(&mut self) -> Option<Noun> {
        if roundel(self.s(0)).is_some() {
            return Some(Noun::Charge(Hit { id: "roundel", len: 1, unused: vec![] }));
        }
        self.guess()
    }

    /// A charge that is tagged with the word, though it goes by another name.
    fn guess(&mut self) -> Option<Noun> {
        if self.known(0) || matches!(self.s(0), "head" | "face") || FILLER.contains(&self.s(0)) || SECOND.contains(&self.s(0)) || THIRD.contains(&self.s(0)) || self.absent().is_some() {
            return None;
        }
        let id = catalogue::tagged(self.s(0))?;
        let name = charges::get(id).map_or("", |c| c.blazon.as_str());
        let at = self.range(self.pos, self.pos + 1);
        let text = format!("Drew “{}” as “{name}”.", self.original(self.pos, self.pos + 1));
        self.note(NoteKind::Guess, text, Some(at), vec![name.to_string()]);
        Some(Noun::Charge(Hit { id, len: 1, unused: vec![] }))
    }

    /// Replaces words nobody knows by the nearest one that has a meaning here.
    fn correct(&mut self) {
        let vocabulary = catalogue::vocabulary();
        for i in 0..self.toks.len() {
            let t = &self.toks[i];
            let odd = t.is_word() && t.w.len() > 4 && !t.w.chars().any(|c| c.is_ascii_digit() || c == '#');
            // "In runes", after words in quotes.
            let hand = crate::text::HANDS.iter().any(|h| h.1.to_lowercase().split(' ').any(|w| w == t.w));
            if !odd || hand || vocabulary.knows(&t.w) || vocabulary.knows(&t.s) || self.guesses >= MAX_GUESSES {
                continue;
            }
            self.guesses += 1;
            let Some(word) = vocabulary.nearest(&t.s) else { continue };
            let text = format!("Read “{}” as “{word}”.", self.original(i, i + 1));
            self.note(NoteKind::Guess, text, Some(self.range(i, i + 1)), vec![word.to_string()]);
            (self.toks[i].w, self.toks[i].s) = (word.into(), word.into());
        }
    }

    /// A proper heraldic word for something the library cannot draw.
    fn absent(&self) -> Option<(&'static Absent, usize)> {
        const HAND: Absent = (DRAWN, "", "");
        let words = self.ahead(0);
        ABSENT.iter().chain([&HAND]).find_map(|a| {
            let n = a.0.split(' ').count();
            (words.len() >= n && words[..n].join(" ") == a.0).then_some((a, n))
        })
    }

    /// Whether the word at `skip` has a meaning by itself.
    fn known(&self, skip: usize) -> bool {
        JOINTS.contains(&self.w(skip))
            || words::read_number(self.w(skip)).is_some()
            || self.tincture_at(skip).is_some()
            || self.phrase_at(words::lines(), skip).is_some()
            || self.phrase_at(words::divisions(), skip).is_some()
            || self.phrase_at(words::spots(), skip).is_some()
            || self.phrase_at(words::arrangements(), skip).is_some()
            || matches!(self.w(skip), "semy" | "counterchanged" | "proper" | "impaling" | "surmounted" | "debruised" | "thereon" | "bearing")
    }

    /// "the word “Libertas” Or"
    fn lettering(&mut self) -> Option<Item> {
        let skip = usize::from(matches!(self.w(0), "the" | "a"));
        let named = matches!(self.s(skip), "word" | "letter" | "text" | "inscription" | "motto");
        let at = if named { skip + 1 } else { 0 };
        if self.w(at) != "\"" {
            return None;
        }
        let text = self.s(at).to_string();
        self.take(at + 1, WordKind::Charge, None);
        let path = super::write::LETTERING.iter().rev().find(|l| self.eat_all(l.1)).map_or("straight", |l| l.0);
        let hand = crate::text::HANDS.iter().find(|h| self.eat_all(&h.1.to_lowercase()));
        let font = hand.map_or_else(|| TextItem::default().font, |h| h.0.into());
        let ink = self.tincture().unwrap_or(Ink::T(Tincture::Sable));
        let t = TextItem { text, ink, path: path.into(), font, ..Default::default() };
        Some(Item::new(What::Text(t)))
    }

    // ---- What follows a thing ----

    fn tail(&mut self, i: &mut Item) {
        for _ in 0..40 {
            let m = self.save();
            let comma = self.comma();
            if self.at_end() || self.at_label() || !self.tail_step(i, comma) {
                self.back(m);
                return;
            }
        }
    }

    /// One description of the thing just named; false when what follows is something else.
    fn tail_step(&mut self, i: &mut Item, comma: bool) -> bool {
        // A coat of its own, in brackets or by name.
        if i.is(&["escutcheon", "canton", "canton_sinister", "quarter", "base"]) && i.pending {
            if self.own_arms(i) {
                return true;
            }
        }
        if self.look_word(i, comma) || self.detail(i) {
            return true;
        }
        // "a pelican vulning herself"
        if self.w(0) == "vulning" {
            self.take(1 + usize::from(matches!(self.w(1), "herself" | "itself" | "himself" | "themselves" | "themselve")), WordKind::Detail, None);
            return true;
        }
        // "couped at the wrist"
        let skip = usize::from(self.w(1) == "the");
        if self.w(0) == "at" && matches!(self.s(1 + skip), "wrist" | "neck" | "shoulder" | "elbow" | "ankle" | "knee" | "thigh" | "top" | "end") {
            self.take(2 + skip, WordKind::Detail, None);
            return true;
        }
        if let Some(n) = self.over_all().filter(|n| matches!(self.w(*n), "" | "." | ";" | ")")) {
            self.take(n, WordKind::Joint, None);
            i.place = Place::OverAll;
            return true;
        }
        if !comma || matches!(self.w(0), "cotised" | "double" | "doubly" | "fimbriated" | "voided") {
            let done = match &mut i.what {
                What::Ordinary(_) => self.band_word(i),
                What::Charges(_) => self.figure_word(i),
                _ => false,
            };
            if done {
                return true;
            }
        }
        if let What::Charges(_) = &i.what {
            if self.layout_word(i, comma) {
                return true;
            }
            if !comma && self.trailing_spot(i) {
                return true;
            }
        }
        false
    }

    /// Colour, "proper", "counterchanged".
    fn look_word(&mut self, i: &mut Item, comma: bool) -> bool {
        if !i.pending {
            return false;
        }
        if matches!(self.w(0), "counterchanged") || self.eat_all("of the one and the other") {
            if self.w(0) == "counterchanged" {
                self.take(1, WordKind::Tincture, None);
            }
            set_look(i, None, true, false);
            return true;
        }
        if self.w(0) == "proper" {
            self.take(1, WordKind::Tincture, None);
            let coloured = i.charges().is_some_and(|g| charges::get(&g.charge).is_some_and(|c| c.proper));
            if !coloured {
                let text = "This has no natural colours in the library, so a heraldic colour is used.".into();
                self.note(NoteKind::Guess, text, None, vec![]);
            }
            set_look(i, None, false, true);
            return true;
        }
        // "a lion, or and azure"? A colour after a comma counts when it ends there.
        if comma && self.tincture_at(0).is_some_and(|(_, n)| self.toks.get(self.pos + n).is_some_and(|t| t.is_word() && !matches!(t.w.as_str(), "and" | "between"))) {
            return false;
        }
        let field = self.seen.first().cloned();
        if let Some(f) = self.of_the(field.as_ref()) {
            set_look(i, Some(&f), false, false);
            return true;
        }
        // An escutcheon "barry of ten Or and Sable" has a field of its own.
        if i.is(&["escutcheon"]) && self.phrase(words::divisions()).is_some() && self.own_arms(i) {
            return true;
        }
        match self.paint(Area::Thing) {
            Some(p) => {
                set_look(i, Some(&p.fill), false, false);
                true
            }
            None => false,
        }
    }

    /// Engrailed, voided, cotised, fimbriated…
    fn band_word(&mut self, i: &mut Item) -> bool {
        let What::Ordinary(o) = &mut i.what else { return false };
        let s = ordinaries::supports(&o.kind);
        if self.w(0) == "of" && s.count {
            if let Some((n, len)) = self.number_at(1) {
                if matches!(self.s(1 + len), "point" | "piece" | "tag" | "pendant" | "strand") || matches!(o.kind.as_str(), "tressure" | "label") {
                    self.take(1 + len + usize::from(self.toks.get(self.pos + 1 + len).is_some_and(|t| t.is_word() && t.s != "or" && matches!(t.s.as_str(), "point" | "piece" | "tag" | "pendant" | "strand"))), WordKind::Number, None);
                    o.count = n.clamp(1, 24);
                    return true;
                }
            }
        }
        const COTISES: &[(&str, u32)] = &[
            ("double cotised", 2), ("doubly cotised", 2), ("cotised double", 2), ("treble cotised", 3), ("triple cotised", 3), ("quadruple cotised", 4), ("cotised", 1), ("endorsed", 1),
        ];
        for (p, n) in COTISES {
            if self.eat_all(p) {
                if s.cotises {
                    o.cotises = *n;
                }
                // "a bend Argent cotised Or": the cotises have a colour of their own.
                if !i.pending && self.tincture_at(0).is_some() {
                    i.cotises = self.paint(Area::Thing).map(|p| p.fill);
                }
                return true;
            }
        }
        let own = usize::from(matches!(self.w(0), "couped" | "throughout" | "enhanced" | "abased" | "voided"));
        match self.w(0) {
            "voided" if s.voided => o.voided = true,
            "enhanced" => o.offset.1 = -0.14,
            "abased" => o.offset.1 = 0.16,
            "throughout" | "couped" => {}
            "fimbriated" | "edged" => {
                self.take(1, WordKind::Detail, None);
                if let Some(ink) = self.tincture() {
                    o.edge = Stroke { ink, width: 0.022 };
                }
                return true;
            }
            _ => {
                if self.w(0) == "potent" {
                    return false;
                }
                let Some((line, n)) = self.phrase(words::lines()) else { return false };
                self.take(n, WordKind::Line, None);
                if s.line {
                    if let What::Ordinary(o) = &mut i.what {
                        o.line.kind = line.into();
                    }
                }
                return true;
            }
        }
        if own > 0 {
            self.take(1, WordKind::Line, None);
        }
        true
    }

    /// Points, piercing, direction, outline of a charge.
    fn figure_word(&mut self, i: &mut Item) -> bool {
        let What::Charges(g) = &mut i.what else { return false };
        if self.w(0) == "of" {
            if let Some((n, len)) = self.number_at(1) {
                let unit = self.s(1 + len);
                let label = charges::controls(&g.charge).points;
                let unit_fits = matches!(unit, "point" | "ray" | "petal" | "leaf" | "spoke" | "tooth" | "leave") || label.is_some_and(|l| words::key(l.label).ends_with(unit) && !unit.is_empty());
                if unit_fits {
                    self.take(2 + len, WordKind::Number, None);
                    if label.is_some() {
                        g.params.points = Some(n);
                    }
                    return true;
                }
            }
        }
        let single = g.arrangement.count <= 1;
        for p in ["in bend sinister", "in bend", "bendways", "fessways", "barwise", "barways", "paleways"] {
            // "in bend" of a single long charge is its direction.
            if (!p.starts_with("in ") || single) && self.eat_all(p) {
                let word = match p {
                    "in bend sinister" => "bendwise sinister",
                    "in bend" | "bendways" => "bendwise",
                    "paleways" => "palewise",
                    _ => "fesswise",
                };
                g.transform.rotate = super::write::bearings(&g.charge).iter().find(|b| b.1 == word).map_or(0.0, |b| b.0);
                return true;
            }
        }
        for (deg, word) in super::write::bearings(&g.charge) {
            if self.eat_all(word) {
                g.transform.rotate = *deg;
                return true;
            }
        }
        match self.w(0) {
            "pierced" => g.params.pierced = charges::controls(&g.charge).pierced.map(|_| true),
            "unpierced" => g.params.pierced = charges::controls(&g.charge).pierced.map(|_| false),
            "inverted" | "reversed" => {
                if self.w(0) == "reversed" && super::write::faces(&g.charge) { g.transform.flip_x = true } else { g.transform.rotate = 180.0 }
            }
            "contourny" | "contourne" | "counterpassant" => g.transform.flip_x = true,
            "to" if self.w(1) == "sinister" => {
                self.take(2, WordKind::Detail, None);
                g.transform.flip_x = true;
                return true;
            }
            "fimbriated" | "edged" | "outlined" => {
                self.take(1, WordKind::Detail, None);
                if let Some(ink) = self.tincture() {
                    g.outline = Stroke { ink, width: 0.012 };
                }
                return true;
            }
            "conjoined" => {}
            _ => return false,
        }
        self.take(1, WordKind::Detail, None);
        true
    }

    /// "in pale", "two and one", "four, three, two and one".
    fn layout_word(&mut self, i: &mut Item, comma: bool) -> bool {
        let What::Charges(g) = &mut i.what else { return false };
        let n = g.arrangement.count;
        if n <= 1 || !(g.arrangement.kind.is_empty() || g.arrangement.kind == "rows") {
            return false;
        }
        let mut p = 0;
        let mut rows: Vec<u32> = vec![];
        while let Some(r) = words::read_number(self.w(p)) {
            rows.push(r);
            p += 1;
            let sep = matches!(self.w(p), "," | "and");
            let skip = usize::from(sep) + usize::from(sep && self.w(p + 1) == "and");
            if words::read_number(self.w(p + skip)).is_none() {
                break;
            }
            p += skip;
        }
        if rows.len() > 1 && rows.iter().sum::<u32>() == n {
            self.take(p, WordKind::Place, None);
            g.arrangement.kind = "rows".into();
            g.arrangement.rows = rows;
            return true;
        }
        // Crossed things are one figure in the library, or two laid across each other.
        if n == 2 && (self.phrase(words::arrangements()).is_some_and(|a| a.0 == "in_saltire") || self.w(0) == "crossed") {
            let len = if self.w(0) == "crossed" { 1 } else { 2.min(self.ahead(0).len()) };
            self.take(len, WordKind::Place, None);
            match catalogue::CROSSED.iter().find(|c| c.0 == g.charge) {
                Some(c) => {
                    g.charge = c.1.into();
                    g.arrangement.count = 1;
                }
                None => g.arrangement.kind = super::write::CROSSED.into(),
            }
            return true;
        }
        let Some((id, len)) = self.phrase(words::arrangements()) else { return false };
        // After a comma, "in chief" and the like begin something new.
        if comma && matches!(id, "in_chief" | "in_base") {
            return false;
        }
        self.take(len, WordKind::Place, None);
        g.arrangement.kind = id.into();
        true
    }

    /// A place named after the thing: "two mullets in chief", but not "a lion, in chief a label".
    fn trailing_spot(&mut self, i: &mut Item) -> bool {
        let Some((id, n)) = self.phrase(words::spots()) else { return false };
        if i.place != Place::Field || self.item_starts(n) {
            return false;
        }
        self.take(n, WordKind::Place, None);
        i.place = Place::Spot(id);
        true
    }

    fn item_starts(&self, skip: usize) -> bool {
        matches!(self.w(skip), "a" | "an" | "the") || words::read_number(self.w(skip)).is_some() || self.toks.get(self.pos + skip).is_some_and(|t| t.w == ",") && self.item_starts(skip + 1)
    }

    /// "armed and langued Azure"
    fn detail(&mut self, i: &mut Item) -> bool {
        let What::Charges(g) = &mut i.what else { return false };
        let mut p = 0;
        let (mut second, mut third) = (false, false);
        loop {
            let w = self.s(p);
            if SECOND.contains(&w) {
                second = true;
            } else if THIRD.contains(&w) {
                third = true;
            } else {
                break;
            }
            p += 1;
            let skip = if self.w(p) == "," { 1 + usize::from(self.w(p + 1) == "and") } else { usize::from(self.w(p) == "and") };
            let more = self.s(p + skip);
            if SECOND.contains(&more) || THIRD.contains(&more) {
                p += skip;
            }
        }
        if p == 0 {
            return false;
        }
        // A rose has its sepals first and its seeds second; most charges only one extra colour.
        self.take(p, WordKind::Detail, None);
        let ink = match self.of_the(None) {
            Some(f) => Some(f.main_ink()),
            None if self.w(0) == "proper" => {
                self.take(1, WordKind::Tincture, None);
                return true;
            }
            None => self.tincture(),
        };
        if let Some(ink) = ink {
            self.remember(&ink.into());
            if second {
                g.second.get_or_insert(ink);
            }
            if third {
                g.third.get_or_insert(ink);
            }
        }
        true
    }

    /// Turns "a canton …" or "an inescutcheon …" into a coat of its own.
    fn own_arms(&mut self, i: &mut Item) -> bool {
        let m = self.save();
        self.eat(&["of"]);
        let bracket = self.w(0) == "(";
        let named = self.field_is_named();
        let divided = self.phrase(words::divisions()).is_some();
        if !(bracket || named || divided) {
            self.back(m);
            return false;
        }
        let inner = if bracket {
            self.bracketed()
        } else if self.depth + 1 < MAX_DEPTH {
            self.depth += 1;
            let a = self.field();
            self.depth -= 1;
            a
        } else {
            None
        };
        let Some(a) = inner else {
            self.back(m);
            return false;
        };
        let kind = i.ordinary().map_or("escutcheon", |o| o.kind.as_str()).to_string();
        *i = into_shield(&kind, a);
        true
    }

    fn field_is_named(&self) -> bool {
        let words = self.ahead(0);
        (1..=words.len().min(3)).any(|n| super::roll::quoted(&words[..n].join(" ")).is_some())
    }

    // ---- When nothing fits ----

    /// Steps over words that mean nothing here, noting them unless they are mere filler.
    pub fn unknown(&mut self, tail: bool) {
        if self.at_end() {
            return;
        }
        if !self.toks[self.pos].is_word() || FILLER.contains(&self.s(0)) {
            self.pos += 1;
            return;
        }
        // The number belongs to whatever is not known.
        let start = self.pos;
        let numbered = self.count().is_some();
        if self.at_end() || !self.toks[self.pos].is_word() {
            return;
        }
        let from = self.pos;
        self.pos += 1;
        while !self.at_end() && self.toks[self.pos].is_word() && !self.known(0) && !SECOND.contains(&self.s(0)) && self.noun(false, 1).is_none() && !self.at_own_charge() && self.pos - from < 8 {
            self.pos += 1;
        }
        let end = self.pos;
        self.pos = from;
        let absent = self.absent();
        self.pos = absent.map_or(end, |(_, n)| from + n);
        let said = self.original(from, self.pos);
        let at = self.range(from, self.pos);
        let (text, suggestions) = match absent {
            Some(((DRAWN, ..), _)) => ("A shape drawn by hand has no words that could bring it back, so it was left out.".into(), vec![]),
            Some(((_, meaning, instead), _)) => {
                let other: Vec<String> = Some(instead.to_string()).filter(|s| !s.is_empty()).into_iter().collect();
                (format!("There is no drawing of “{said}” ({meaning}) yet, so it was left out."), other)
            }
            None => {
                let key = self.toks[from].s.clone();
                (format!("Did not understand “{said}”."), self.suggest(&key))
            }
        };
        self.note(NoteKind::Unknown, text, Some(at.clone()), suggestions);
        self.words.push(Word { at, kind: WordKind::Unknown, ink: None });
        // Its colour would otherwise be taken for something else.
        if tail && (numbered || start == from) {
            let mut lost = Item::new(What::Charges(ChargeGroup::default()));
            lost.pending = true;
            let understood = self.understood;
            self.tail(&mut lost);
            self.understood = understood;
        }
    }

    /// Known words near an unknown one.
    fn suggest(&mut self, w: &str) -> Vec<String> {
        if self.guesses >= MAX_GUESSES || w.len() < 3 {
            return vec![];
        }
        self.guesses += 1;
        let limit = (w.chars().count() / 3).clamp(1, 2);
        let mut v: Vec<(usize, String)> = catalogue::nearest(w, limit).into_iter().map(|(d, name, _)| (d, name.to_string())).collect();
        let lists: [&Index; 4] = [words::ordinaries(), words::lines(), words::divisions(), words::tinctures()];
        for k in lists.iter().flat_map(|l| l.keys()).filter(|k| !k.contains(' ')) {
            let d = catalogue::distance(w, k, limit);
            if d <= limit && k.len() > 2 {
                v.push((d, k.clone()));
            }
        }
        v.sort();
        v.dedup_by(|a, b| a.1 == b.1);
        v.into_iter().take(3).map(|x| x.1).collect()
    }

    // ---- Colours left open ----

    /// Gives things without a colour the next one named, as in "a chevron between three escallops
    /// Or", or failing that one that shows up on the field.
    fn settle(&mut self, a: &mut Arms) {
        let known = |i: &Item| match &i.what {
            _ if i.pending => None,
            What::Ordinary(o) if !o.counterchanged => Some((o.fill.clone(), false)),
            What::Ordinary(_) => Some((Fill::default(), true)),
            What::Charges(g) if g.counterchanged => Some((Fill::default(), true)),
            What::Charges(g) if !g.proper => Some((g.fill.clone(), false)),
            _ => None,
        };
        let ground = a.parts.first().map_or(a.fill.main_ink(), |p| p.fill.main_ink());
        for n in 0..a.items.len() {
            let next = a.items[n + 1..].iter().take_while(|i| !i.pending || known(i).is_none()).find_map(known).or_else(|| a.items[n + 1..].iter().find_map(known));
            let host = known(&a.items[n]).map_or_else(|| next.as_ref().map_or(ground, |f| f.0.main_ink()), |f| f.0.main_ink());
            let on = &mut a.items[n].on;
            for k in 0..on.len() {
                if on[k].pending {
                    let look = on[k + 1..].iter().find_map(known).or_else(|| on[..k].iter().find_map(known));
                    self.fill_in(&mut on[k], look, host);
                }
            }
            if a.items[n].pending {
                self.fill_in(&mut a.items[n], next, ground);
            }
        }
        enclose(&mut a.items);
    }

    fn fill_in(&mut self, i: &mut Item, look: Option<(Fill, bool)>, ground: Ink) {
        match look {
            Some((f, swapped)) => set_look(i, (!swapped).then_some(&f), swapped, false),
            None => {
                let ink = contrast(ground);
                let what = match &i.what {
                    What::Ordinary(o) => words::term(words::ORDINARIES, &o.kind).map_or("", |t| t.one).to_string(),
                    What::Charges(g) => match g.charge.strip_prefix("custom:") {
                        Some(key) => self.doc.assets.get(key).map_or_else(String::new, |a| a.name.clone()),
                        None => charges::get(&g.charge).map_or("", |c| c.blazon.as_str()).to_string(),
                    },
                    _ => return,
                };
                set_look(i, Some(&ink.into()), false, false);
                self.note(NoteKind::Missing, format!("No colour was given for “{what}”; {} is used.", ink.name()), None, vec![]);
            }
        }
    }
}

/// Where two different things stand that something is between.
fn sides(host: &Item) -> (&'static str, &'static str) {
    match host.ordinary().map_or("", |o| o.kind.as_str()) {
        "fess" | "bar" | "barrulet" | "chevron" | "chevronel" | "chevron_inverted" | "fess_couped" => ("chief", "base"),
        "bend" | "bendlet" | "ribbon" | "baton" | "bend_couped" => ("sinister_chief", "dexter_base"),
        "bend_sinister" | "bendlet_sinister" | "baton_sinister" => ("dexter_chief", "sinister_base"),
        _ => ("dexter", "sinister"),
    }
}

/// Things in orle stand around a lone figure, whichever was named first.
fn enclose(items: &mut Vec<Item>) {
    let orle = |i: &Item| i.place == Place::Field && i.charges().is_some_and(|g| g.arrangement.kind == "in_orle");
    let lone = |i: &Item| i.place == Place::Field && i.charges().is_some_and(|g| g.arrangement.count <= 1);
    let (Some(ring), Some(figure)) = (items.iter().position(orle), items.iter().position(lone)) else { return };
    let mut i = items.remove(ring);
    i.place = Place::Between;
    items.insert(if ring < figure { figure } else { figure + 1 }, i);
}

/// Colour of a roundel that goes by a name of its own.
fn roundel(word: &str) -> Option<Tincture> {
    let word = match word {
        "ogress" | "gunstone" => "pellet",
        "besant" => "bezant",
        w => w,
    };
    super::write::ROUNDELS.iter().find(|r| words::key(r.1) == word).map(|r| r.0)
}

/// A tincture that shows up on another: metal on colour and colour on metal.
fn contrast(ground: Ink) -> Ink {
    let rgb = match ground {
        Ink::T(t) => t.default_rgb(),
        Ink::Custom(c) => c,
    };
    if rgb.luminance() > 0.3 { "gules".into() } else { "or".into() }
}

fn set_look(i: &mut Item, fill: Option<&Fill>, swapped: bool, proper: bool) {
    i.pending = false;
    match &mut i.what {
        What::Ordinary(o) => {
            o.counterchanged = swapped;
            if let Some(f) = fill {
                o.fill = f.clone();
            }
        }
        What::Charges(g) => {
            g.counterchanged = swapped;
            g.proper = proper;
            // The colour of a bezant is not up for discussion.
            if let Some(f) = fill {
                g.fill = f.clone();
            }
        }
        _ => {}
    }
}

fn into_shield(kind: &str, a: Arms) -> Item {
    let (shape, place) = match kind {
        "canton" | "quarter" => ("flag", Place::Spot("dexter_chief")),
        "canton_sinister" => ("flag", Place::Spot("sinister_chief")),
        "base" => ("flag", Place::Spot("base")),
        _ => ("heater", Place::Field),
    };
    let mut i = Item::new(What::Shield(Inset { shape: Shape::of(shape), ..Default::default() }, a));
    i.place = place;
    i
}

/// Puts things on their host. Bands can only lie on something that has a field of its own.
fn attach(host: &mut Item, mut on: Vec<Item>, notes: &mut Vec<Note>) {
    if host.is(&["bend", "bendlet", "bend_sinister", "bendlet_sinister", "ribbon"]) {
        // They follow the bend already.
        on.iter_mut().filter_map(|i| if let What::Charges(g) = &mut i.what { Some(g) } else { None }).filter(|g| super::write::wide(&g.charge)).for_each(|g| g.transform.rotate = 0.0);
    }
    if let What::Shield(_, a) = &mut host.what {
        a.items.extend(on);
        return;
    }
    let bands = on.iter().any(|i| i.ordinary().is_some());
    if let (true, What::Ordinary(o)) = (bands, &host.what) {
        if matches!(o.kind.as_str(), "canton" | "canton_sinister" | "quarter" | "escutcheon") {
            let place = host.place;
            let mut a = Arms::plain(o.fill.clone());
            a.items = on;
            *host = into_shield(&o.kind.clone(), a);
            if place != Place::Field {
                host.place = place;
            }
            return;
        }
    }
    if let What::Ordinary(o) = &mut host.what {
        on.retain_mut(|i| simplified(o, i, notes));
    }
    host.on.extend(on);
}

/// Bands on a band are drawn as stripes or as small figures. False if that is not possible either.
fn simplified(host: &mut Ordinary, i: &mut Item, notes: &mut Vec<Note>) -> bool {
    let What::Ordinary(o) = &i.what else { return true };
    let named = |id: &str| words::term(words::ORDINARIES, id).map_or_else(|| id.replace('_', " "), |t| t.one.to_string());
    let small = match o.kind.as_str() {
        "cross" => "cross_couped",
        "saltire" => "saltire",
        _ => "",
    };
    if charges::get(small).is_some() {
        i.what = What::Charges(ChargeGroup { charge: small.into(), fill: o.fill.clone(), arrangement: Arrangement { kind: String::new(), count: 1, ..Default::default() }, ..Default::default() });
        return true;
    }
    // A narrow band along a broad one.
    let along = match o.kind.as_str() {
        "bar" | "barrulet" | "fess" => "fess",
        "pallet" | "endorse" | "pale" => "pale",
        "bendlet" | "ribbon" | "bend" => "bend",
        "bendlet_sinister" | "bend_sinister" => "bend_sinister",
        "chevronel" | "chevron" => "chevron",
        "fillet_cross" => "cross",
        "fillet_saltire" => "saltire",
        k => k,
    };
    if along == host.kind && o.count <= 1 {
        if let What::Ordinary(o) = &mut i.what {
            o.kind = host.kind.clone();
        }
        return true;
    }
    let angle = match o.kind.as_str() {
        "pale" | "pallet" => Some(-45.0),
        "bar" | "barrulet" => Some(45.0),
        "bendlet" | "bend" => Some(0.0),
        _ => None,
    };
    let text = match (angle.filter(|_| o.count > 1), &host.fill, &o.fill) {
        (Some(angle), Fill::Solid { ink: a }, Fill::Solid { ink: b }) => {
            host.fill = Fill::Pattern { kind: "diagonal_stripes".into(), a: *a, b: *b, scale: 1.0, angle };
            format!("The stripes on the {} are drawn as a pattern, so their number may differ.", named(&host.kind))
        }
        _ => format!("A {} cannot be drawn on a {} yet, so it was left out.", named(&o.kind), named(&host.kind)),
    };
    notes.push(Note { kind: NoteKind::Missing, text, at: None, suggestions: vec![] });
    false
}

/// Moves things into some quarters of a quartering.
fn put_in_quarters(a: &mut Arms, quarters: &[usize], items: Vec<Item>) {
    let same = super::write::labels(&a.division, 2);
    let half = same.iter().position(|l| l == quarters);
    if a.parts.len() == 2 && half.is_none() {
        // Tell the four quarters apart.
        a.parts = [0, 1, 1, 0].map(|i| a.parts[i].clone()).into();
    }
    for (i, p) in a.parts.iter_mut().enumerate() {
        let hit = if let (Some(h), true) = (half, same.len() == 2) { i == h } else { quarters.contains(&(i + 1)) };
        if hit {
            p.items.extend(items.iter().cloned());
        }
    }
}
