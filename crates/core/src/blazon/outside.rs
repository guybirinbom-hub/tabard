//! Everything around the shield, in heraldic and in everyday words.

use super::ast::{Item, What};
use super::words::{article, key, ink_name, ink_plain};
use super::write::{self, capital, fill, in_full, quoted, Voice};
use super::{plain, voice};
use crate::color::Ink;
use crate::externals::{compartment_inks, BEHINDS, COLLARS, COMPARTMENTS, CREST_SURROUNDS, CROWNS, HELMS, MANTLINGS, PAVILIONS, WREATHS};
use crate::model::*;
use crate::{util, Info};

/// Externals that a blazon spoke of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outside {
    pub crest: Option<Figurine>,
    /// Colours of the wreath under the crest.
    pub torse: Option<(Ink, Ink)>,
    /// Dexter and sinister; one side may be empty.
    pub supporters: Option<(Option<Figurine>, Option<Figurine>)>,
    pub mantling: Option<(Fill, Fill)>,
    pub motto: Option<String>,
    pub slogan: Option<String>,
    /// Kinds from the registries in [`crate::externals`], with their colour where one was named.
    pub helm: Option<&'static str>,
    pub crown: Option<(&'static str, Option<Ink>)>,
    pub compartment: Option<(&'static str, Option<Ink>)>,
    /// What stands on both sides of the crest.
    pub between: Option<(&'static str, Option<Ink>)>,
    /// Robe or tent, with its lining.
    pub pavilion: Option<(&'static str, Fill, Fill)>,
    pub behind: Option<(&'static str, Figurine)>,
    pub wreath: Option<(&'static str, Option<Ink>)>,
    pub collar: Option<(&'static str, Option<Ink>)>,
    /// Kind of pole, and the colour of the fringe.
    pub mounting: Option<(&'static str, Option<Ink>)>,
}

impl Outside {
    pub fn is_empty(&self) -> bool {
        *self == Outside::default()
    }

    /// Puts what was spoken of into a design and leaves the rest as it is.
    pub fn apply(&self, a: &mut Achievement) {
        if let Some(f) = &self.crest {
            a.crest.get_or_insert_default().figure = f.clone();
            a.helm.get_or_insert_default();
        }
        if let Some(inks) = self.torse {
            let h = a.helm.get_or_insert_default();
            (h.torse, h.torse_inks) = (true, inks);
        }
        if let Some((d, s)) = &self.supporters {
            a.supporters = Some(Supporters { dexter: d.clone(), sinister: s.clone() });
        }
        if let Some((outer, lining)) = &self.mantling {
            a.helm.get_or_insert_default();
            let m = a.mantling.get_or_insert_default();
            (m.outer, m.lining) = (outer.clone(), lining.clone());
        }
        if let Some((kind, ink)) = self.between {
            if let Some(c) = &mut a.crest {
                (c.between, c.between_fill) = (kind.into(), ink.map(Fill::from));
            }
        }
        for (text, scroll) in [(&self.motto, &mut a.motto), (&self.slogan, &mut a.slogan)] {
            if let Some(text) = text {
                let s = scroll.get_or_insert_default();
                // Quotation marks within a motto are not told apart in a blazon, so what reads the
                // same stays as it was written.
                if in_full(&s.text) != in_full(text) {
                    s.text = text.clone();
                }
            }
        }
        if let Some(kind) = self.helm {
            a.helm.get_or_insert_default().kind = kind.into();
        }
        if let Some((kind, ink)) = self.crown {
            let c = a.crown.get_or_insert_default();
            (c.kind, c.metal) = (kind.into(), ink.unwrap_or(c.metal));
        }
        if let Some((kind, ink)) = self.compartment {
            let c = a.compartment.get_or_insert_default();
            let usual = compartment_inks(kind);
            let new = c.kind != kind;
            c.kind = kind.into();
            if ink.is_some() || new {
                c.fill = ink.unwrap_or(usual.0).into();
            }
            if new {
                c.second = usual.1;
            }
        }
        if let Some((kind, outer, lining)) = &self.pavilion {
            let p = a.pavilion.get_or_insert_default();
            (p.kind, p.outer, p.lining) = (kind.to_string(), outer.clone(), lining.clone());
        }
        if let Some((kind, figure)) = &self.behind {
            a.behind = Some(Behind { kind: kind.to_string(), figure: figure.clone() });
        }
        if let Some((kind, ink)) = self.wreath {
            let w = a.wreath.get_or_insert_default();
            (w.kind, w.fill) = (kind.into(), ink.map_or_else(|| w.fill.clone(), Fill::from));
        }
        if let Some((kind, ink)) = self.collar {
            let c = a.collar.get_or_insert_default();
            (c.kind, c.metal) = (kind.into(), ink.unwrap_or(c.metal));
        }
        if let Some((pole, fringe)) = self.mounting {
            let h = a.hardware.get_or_insert_default();
            (h.pole, h.fringe, h.fringe_ink) = (pole.into(), fringe.is_some(), fringe.unwrap_or(h.fringe_ink));
        }
    }
}

/// A group of one, or a pair, as a figure outside the shield.
pub fn figurine(i: &Item) -> Option<Figurine> {
    let What::Charges(g) = &i.what else { return None };
    Some(Figurine { charge: g.charge.clone(), fill: g.fill.clone(), second: g.second, third: g.third, proper: g.proper, demi: g.params.demi, ..Default::default() })
}

fn item(f: &Figurine, n: u32) -> Item {
    Item::new(What::Charges(ChargeGroup {
        charge: f.charge.clone(),
        fill: f.fill.clone(),
        second: f.second,
        third: f.third,
        proper: f.proper,
        params: ChargeParams { demi: f.demi, ..Default::default() },
        arrangement: Arrangement { kind: String::new(), count: n, ..Default::default() },
        ..Default::default()
    }))
}

/// Two crossed behind the shield.
fn crossed(f: &Figurine) -> Item {
    let mut i = item(f, 2);
    if let What::Charges(g) = &mut i.what {
        g.arrangement.kind = write::CROSSED.into();
    }
    i
}

fn name(list: &[Info], id: &str) -> String {
    util::find(list, id).or(list.first()).map_or_else(String::new, |i| i.name.to_lowercase())
}

fn compartment(kind: &str) -> String {
    match name(COMPARTMENTS, kind).as_str() {
        "snow" => "a field of snow".into(),
        // Only one of a thing has an article.
        n if n.ends_with('s') || n == "scrolled ironwork" => n.into(),
        n => some(n),
    }
}

/// Names for sentences, where that in the list of kinds does not fit into one.
const TITLES: &[(&[Info], &[(&str, &str)])] = &[
    (HELMS, &[
        ("barred", "a barred helm affronty"), ("barred_profile", "a barred helm"), ("royal", "a royal helm affronty"), ("tilting", "a tilting helm"), ("sallet", "a sallet and bevor"),
        ("corinthian", "a Corinthian helmet"), ("galea", "a Roman galea"), ("kabuto", "a samurai kabuto"), ("norman", "a Norman nasal helm"), ("viking", "a Norse spectacle helm"),
    ]),
    (CROWNS, &[
        ("st_edward", "Saint Edward’s crown"), ("tudor", "a Tudor crown"), ("spanish", "a Spanish royal crown"), ("duke", "a duke’s coronet"), ("marquess", "a marquess’s coronet"),
        ("earl", "an earl’s coronet"), ("viscount", "a viscount’s coronet"), ("baron", "a baron’s coronet"), ("french_duke", "a French duke’s coronet"),
        ("french_marquis", "a French marquis’s coronet"), ("french_count", "a French count’s coronet"), ("german_noble", "a coronet of five points"),
        ("german_baron", "a baron’s coronet of seven points"), ("german_count", "a count’s coronet of nine points"), ("eastern", "an eastern crown"), ("celestial", "a celestial crown"),
        ("astral", "an astral crown"), ("mural", "a mural crown"), ("naval", "a naval crown"), ("vallary", "a crown vallary"), ("palisado", "a crown palisado"),
        ("galero_cardinal", "a cardinal’s galero"), ("galero_archbishop", "an archbishop’s galero"), ("galero_bishop", "a bishop’s galero"), ("galero_priest", "a priest’s galero"),
        ("phrygian", "a Phrygian cap"),
    ]),
];

/// "an earl's coronet"
fn title(list: &'static [Info], id: &str) -> String {
    let own = TITLES.iter().filter(|t| t.0 == list).flat_map(|t| t.1).find(|t| t.0 == id);
    own.map_or_else(|| some(&name(list, id)), |t| t.1.into())
}

/// The kind that a text names, given in the form of [`key`].
pub fn kind_named(list: &'static [Info], text: &str) -> Option<&'static str> {
    let text = format!(" {text} ");
    let bare = |s: &str| {
        let k = key(s);
        ["a ", "an "].iter().find_map(|a| k.strip_prefix(a)).unwrap_or(&k).to_string()
    };
    let whole = list
        .iter()
        .flat_map(|i| [bare(&title(list, i.id)), bare(i.name)].map(|k| (k, i.id)))
        .filter(|(k, _)| text.contains(&format!(" {k} ")))
        .max_by_key(|(k, _)| k.len());
    if let Some((_, id)) = whole {
        return Some(id);
    }
    // "a grassy mount" is near enough to "a grassy mound".
    let shared = |i: &Info| bare(&title(list, i.id)).split(' ').filter(|w| w.len() > 2 && !matches!(*w, "the" | "and" | "with") && text.contains(&format!(" {w} "))).count();
    list.iter().rev().max_by_key(|i| shared(i)).filter(|i| shared(i) > 0).map(|i| i.id)
}

/// "a grassy mound" and "a pair of wings", but "flames" and "rays of glory".
fn some(name: &str) -> String {
    let head = name.split(" of ").next().unwrap_or(name);
    if head.ends_with('s') && !head.ends_with("ss") { name.into() } else { format!("{} {name}", article(name)) }
}

/// How the two ways of describing differ.
struct Tongue<'a> {
    figure: &'a dyn Fn(&Figurine, u32) -> String,
    /// Two crossed.
    pair: &'a dyn Fn(&Figurine) -> String,
    fill: &'a dyn Fn(&Fill) -> String,
    ink: &'a dyn Fn(Ink) -> String,
    plain: bool,
}

/// Headings and texts, in the usual order.
type Sections = Vec<(&'static str, String)>;

pub fn blazon(doc: &Document) -> Sections {
    let v: Voice = voice(doc);
    sections(doc, &Tongue { figure: &|f, n| write::item(&item(f, n), &v), pair: &|f| write::item(&crossed(f), &v), fill: &fill, ink: &ink_name, plain: false })
}

pub fn plain(doc: &Document) -> Sections {
    let v: Voice = voice(doc);
    sections(doc, &Tongue { figure: &|f, n| plain::item(&item(f, n), &v), pair: &|f| plain::item(&crossed(f), &v), fill: &plain::fill, ink: &|i| ink_plain(i).into(), plain: true })
}

fn sections(doc: &Document, t: &Tongue) -> Sections {
    let a = &doc.achievement;
    let mut out: Sections = vec![];
    if let Some(c) = &a.crown {
        out.push(("Crown", format!("{} {}", title(CROWNS, &c.kind), (t.ink)(c.metal))));
    }
    if let Some(h) = &a.helm {
        out.push(("Helm", title(HELMS, &h.kind)));
    }
    if let Some(m) = &a.mantling {
        let lined = if t.plain { "lined with" } else { "doubled" };
        let kind = if t.plain { format!("{}, ", name(MANTLINGS, &m.kind)) } else { String::new() };
        out.push(("Mantling", format!("{kind}{} {lined} {}", (t.fill)(&m.outer), (t.fill)(&m.lining))));
    }
    if let Some(c) = &a.crest {
        out.push(("Crest", crest(c, a.helm.as_ref(), t)));
    }
    if let Some(s) = supporters(a.supporters.as_ref(), t) {
        out.push(("Supporters", s));
    }
    if let Some(c) = &a.compartment {
        out.push(("Compartment", format!("{} {}", compartment(&c.kind), (t.fill)(&c.fill))));
    }
    let around = around(a, t);
    if !around.is_empty() {
        out.push(("Around the shield", around.join("; ")));
    }
    for (heading, m) in [("Motto", &a.motto), ("Slogan", &a.slogan)] {
        if let Some(m) = m.as_ref().filter(|m| !m.text.trim().is_empty()) {
            out.push((heading, if t.plain { quoted(&m.text) } else { format!("“{}”", in_full(&m.text)) }));
        }
    }
    if let Some(h) = a.hardware.as_ref().filter(|h| h.fringe || h.pole != "none") {
        let pole = match h.pole.as_str() {
            "crossbar" => "hung from a crossbar",
            "none" => "",
            _ => "flown from a pole",
        };
        let fringe = if h.fringe { format!("fringed {}", (t.ink)(h.fringe_ink)) } else { String::new() };
        out.push(("Mounting", [pole.to_string(), fringe].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")));
    }
    out
}

fn crest(c: &Crest, helm: Option<&Helm>, t: &Tongue) -> String {
    let mut s = String::new();
    if let Some(h) = helm.filter(|h| h.torse) {
        let what = if t.plain { "on a twisted wreath of" } else { "on a wreath" };
        s = format!("{what} {} and {}, ", (t.ink)(h.torse_inks.0), (t.ink)(h.torse_inks.1));
    }
    s.push_str(&(t.figure)(&c.figure, 1));
    if !c.between.is_empty() {
        // Some stand on either side of the figure, some are one piece behind it.
        let sides = matches!(c.between.as_str(), "wings" | "horns" | "bull_horns" | "antlers" | "flags" | "laurel");
        s.push_str(&format!(" {} {}", if sides { "between" } else { "before" }, some(&name(CREST_SURROUNDS, &c.between))));
        if let Some(f) = &c.between_fill {
            s.push_str(&format!(" {}", (t.fill)(f)));
        }
    }
    s
}

fn supporters(s: Option<&Supporters>, t: &Tongue) -> Option<String> {
    let s = s?;
    let (left, right) = if t.plain { ("left", "right") } else { ("dexter", "sinister") };
    match (&s.dexter, &s.sinister) {
        // The art faces the shield either way.
        (Some(d), Some(x)) if (Figurine { flip: false, scale: 1.0, ..d.clone() }) == (Figurine { flip: false, scale: 1.0, ..x.clone() }) => Some((t.figure)(d, 2)),
        (Some(d), Some(x)) => Some(format!("{left}, {}; {right}, {}", (t.figure)(d, 1), (t.figure)(x, 1))),
        (Some(d), None) => Some(format!("{left}, {}", (t.figure)(d, 1))),
        (None, Some(x)) => Some(format!("{right}, {}", (t.figure)(x, 1))),
        (None, None) => None,
    }
}

fn around(a: &Achievement, t: &Tongue) -> Vec<String> {
    let mut out = vec![];
    if let Some(p) = &a.pavilion {
        let lined = if t.plain { "lined with" } else { "doubled" };
        out.push(format!("{} {} {lined} {}", some(&name(PAVILIONS, &p.kind)), (t.fill)(&p.outer), (t.fill)(&p.lining)));
    }
    if let Some(b) = &a.behind {
        out.push(match b.kind.as_str() {
            "pale" => format!("behind it {}", (t.figure)(&b.figure, 1)),
            "saltire_and_pale" => format!("behind it {}, two crossed and one upright", (t.figure)(&b.figure, 3)),
            "fan" => format!("behind it {} in a fan", (t.figure)(&b.figure, 5)),
            "flags" | "spears" => format!("behind it {}", name(BEHINDS, &b.kind)),
            _ => format!("behind it {}", (t.pair)(&b.figure)),
        });
    }
    if let Some(w) = &a.wreath {
        let n = name(WREATHS, &w.kind);
        out.push(format!("a wreath of {n} {}", (t.fill)(&w.fill)));
    }
    if let Some(c) = &a.collar {
        let n = name(COLLARS, &c.kind);
        let what = if matches!(c.kind.as_str(), "ribbon" | "riband" | "garter" | "rosary" | "chain") { some(&n) } else { format!("a collar of {n}") };
        out.push(format!("{what} {}", (t.ink)(c.metal)));
    }
    out
}

/// Text of the coat followed by the headed sections.
pub fn add(coat: String, sections: Sections) -> String {
    if sections.is_empty() {
        return coat;
    }
    let mut out = format!("Arms: {coat}.");
    for (h, s) in sections {
        out.push_str(&format!(" {h}: {}.", capital(&s)));
    }
    out
}

pub fn add_plain(coat: String, sections: Sections) -> String {
    let mut out = coat;
    for (h, s) in sections {
        out.push_str(&format!(" {h}: {s}."));
    }
    out
}

/// Whether a word (in the singular) is a heading of a part of an achievement.
pub fn head(w: &str) -> bool {
    matches!(w, "arm" | "crest" | "supporter" | "mantling" | "motto" | "helm" | "crown" | "compartment" | "slogan" | "mounting" | "around")
}
