//! Puts arms into everyday English.

use super::ast::*;
use super::words::{self, article, ink_plain, number, pattern, term};
use super::write::{self, capital, charge_names, list, quoted, Voice};
use crate::color::Ink;
use crate::model::*;
use crate::{charges, divisions, ordinaries, patterns};

pub fn arms(a: &Arms, v: &Voice) -> String {
    format!("{}.", capital(&raw(a, v)))
}

fn raw(a: &Arms, v: &Voice) -> String {
    let mut out = field(a, v);
    let things = things(&a.items, None, v);
    if !things.is_empty() {
        let whole = a.parts.iter().any(|p| !p.is_plain());
        out.push_str(if whole { "; over the whole, " } else { ", with " });
        out.push_str(&list(&things));
    }
    out
}

fn field(a: &Arms, v: &Voice) -> String {
    if a.parts.is_empty() {
        return fill(&a.fill);
    }
    let d = &a.division;
    let mut out = division(d);
    let uses = divisions::uses(&d.kind);
    if a.parts.iter().all(Arms::is_plain) {
        let fills: Vec<String> = a.parts.iter().map(|p| fill(&p.fill)).collect();
        return match (fills.as_slice(), sides(&d.kind, v.flag)) {
            ([x, y], Some((s, t))) => format!("{out}, {x} {s} and {y} {t}"),
            ([x, y], None) if uses.count => format!("{out}, alternately {x} and {y}"),
            _ => format!("{out}: {}", list(&fills)),
        };
    }
    let mut groups: Vec<(Vec<usize>, String)> = vec![];
    for (p, l) in a.parts.iter().zip(write::labels(d, a.parts.len())).filter(|(_, l)| !l.is_empty()) {
        let text = raw(p, v);
        match groups.iter_mut().find(|g| g.1 == text) {
            Some(g) => g.0.extend(l),
            None => groups.push((l, text)),
        }
    }
    let parts: Vec<String> = groups
        .iter_mut()
        .map(|(l, text)| {
            l.sort_unstable();
            match sides(&d.kind, v.flag) {
                Some((s, t)) if a.parts.len() == 2 => format!("{} {text}", if l[0] == 1 { s } else { t }),
                _ => format!("{} {text}", list(&l.iter().map(|n| ordinal(*n)).collect::<Vec<_>>())),
            }
        })
        .collect();
    out.push_str(&format!(": {}", parts.join("; ")));
    out
}

fn ordinal(n: usize) -> String {
    const WORDS: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    WORDS.get(n.wrapping_sub(1)).map_or_else(|| format!("{n}{end}"), |w| (*w).into())
}

/// Where the first and second colour of a halved field are.
fn sides(kind: &str, flag: bool) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        "per_pale" | "per_pale_arrondi" if flag => ("on the pole side", "on the outer side"),
        "per_pale" | "per_pale_arrondi" => ("on the left", "on the right"),
        "per_fess" | "per_fess_arrondi" | "per_chevron" | "per_chevron_ploye" | "per_chevron_inverted" => ("above", "below"),
        "per_bend" | "per_bend_arrondi" => ("at the upper right", "at the lower left"),
        "per_bend_sinister" => ("at the upper left", "at the lower right"),
        _ => return None,
    })
}

fn division(d: &Division) -> String {
    let uses = divisions::uses(&d.kind);
    let words = term(words::DIVISIONS, &d.kind).map_or("divided", |t| t.plain);
    let mut out = if uses.count { format!("{} {words}", number(d.count.clamp(1, 64))) } else { words.to_string() };
    // "six a chequerboard" says nothing.
    if uses.count && words.starts_with("a ") {
        out = words.to_string();
    }
    if let Some(l) = term(words::LINES, &d.line.kind).filter(|l| uses.line && l.id != "plain") {
        out.push_str(&format!(" with {} edges", l.plain));
    }
    out
}

pub fn fill(f: &Fill) -> String {
    match f {
        Fill::Solid { ink } => ink_plain(*ink).into(),
        Fill::Gradient { a, b, .. } => format!("{} fading to {}", ink_plain(*a), ink_plain(*b)),
        Fill::Pattern { kind, a, b, angle, .. } => {
            let (x, y) = (ink_plain(*a), ink_plain(*b));
            if kind == "diagonal_stripes" && matches!(*angle, 45.0 | -45.0) {
                return format!("{} stripes of {x} and {y}", if *angle > 0.0 { "horizontal" } else { "upright" });
            }
            let Some(p) = pattern(kind) else { return x.into() };
            match p.join {
                words::Join::Fur(_) | words::Join::Vair(_) if patterns::default_inks(kind) == Some((*a, *b)) => p.term.plain.into(),
                words::Join::Fur(_) => format!("{x} with {y} ermine tails"),
                words::Join::Over => format!("{x} with {} in {y}", p.term.plain),
                _ => format!("{} of {x} and {y}", p.term.plain),
            }
        }
    }
}

/// A single colour goes before the noun, anything longer after it.
fn painted(noun: &str, before: &str, f: Option<&Fill>) -> String {
    match f {
        Some(Fill::Solid { ink }) => format!("{before}{} {noun}", ink_plain(*ink)),
        Some(f) => format!("{before}{noun} in {}", fill(f)),
        None => format!("{before}{noun}"),
    }
}

/// `host` is what the things are on, if not the field.
fn things(items: &[Item], host: Option<&str>, v: &Voice) -> Vec<String> {
    let mut out = vec![];
    let mut i = 0;
    let under = host;
    while i < items.len() {
        let host = &items[i];
        let around: Vec<String> = items[i + 1..].iter().take_while(|x| x.place == Place::Between).map(|x| one(x, under, v)).collect();
        i += 1 + around.len();
        let mut s = one(host, under, v);
        let band = host.ordinary().map(|o| o.kind.as_str());
        let on = things(&host.on, band.or(Some("")), v);
        if !on.is_empty() {
            let each = host.on.iter().any(|i| i.charges().is_some_and(|g| g.arrangement.kind == write::EACH));
            s.push_str(&format!(", with {}{}", list(&on), if each { "" } else { " on it" }));
        }
        match host.place {
            Place::Spot(id) => s.push_str(&format!(" {}", spot(id, v.flag))),
            Place::OverAll => s.push_str(" lying across everything"),
            _ => {}
        }
        if !around.is_empty() {
            s.push_str(&format!(" between {}", list(&around)));
        }
        out.push(s);
    }
    out
}

fn spot(id: &str, flag: bool) -> &'static str {
    match (id, flag) {
        ("dexter", true) => "on the pole side",
        ("sinister", true) => "on the outer side",
        _ => words::spot(id).plain,
    }
}

pub fn item(i: &Item, v: &Voice) -> String {
    one(i, None, v)
}

fn one(i: &Item, host: Option<&str>, v: &Voice) -> String {
    match &i.what {
        What::Ordinary(o) => band(o, i.cotises.as_ref()),
        What::Charges(g) => group(g, !write::layout(g, i.place, host).is_empty(), v),
        What::Shield(s, arms) => {
            let shape = match s.shape.kind.as_str() {
                "flag" if v.flag => "flag",
                "flag" | "square" => "panel",
                k if super::is_flag(k) => "banner",
                _ => "shield",
            };
            format!("a small {shape} ({})", raw(arms, v))
        }
        What::Text(t) => format!("the text {} in {}", quoted(&t.text), ink_plain(t.ink)),
        What::Drawn(n, f) => {
            let shape = painted(if *n > 1 { "drawn shapes" } else { "drawn shape" }, "", Some(f));
            if *n > 1 { format!("{} {shape}", number(*n)) } else { format!("{} {shape}", article(&shape)) }
        }
    }
}

fn band(o: &Ordinary, cotises: Option<&Fill>) -> String {
    let s = ordinaries::supports(&o.kind);
    let Some(t) = term(words::ORDINARIES, &o.kind) else { return String::new() };
    let n = if s.count && !t.many.is_empty() && o.kind != "label" && o.kind != "tressure" { if o.count <= 1 { s.default_count } else { o.count.min(24) } } else { 1 };
    let colour = if o.counterchanged { None } else { Some(&o.fill) };
    // The colour stands right before the noun, which is the word that can take an "s".
    let words: Vec<&str> = t.plain.split(' ').collect();
    let noun = words.iter().position(|w| w.contains('*')).or_else(|| words.iter().position(|w| *w == "cross"));
    let mut out = match noun {
        Some(k) => {
            let before = words[..k].iter().map(|w| format!("{w} ")).collect::<String>();
            let rest = words[k..].join(" ").replace('*', if n > 1 { "s" } else { "" });
            painted(&rest, &before, colour)
        }
        None => format!("{}{}", t.plain, colour.map_or_else(String::new, |f| format!(", {}", fill(f)))),
    };
    if n > 1 {
        out = format!("{} {out}", number(n));
    } else if !t.many.is_empty() {
        out = format!("{} {out}", article(&out));
    }
    if o.kind == "label" {
        out = format!("{out} ({} of them)", number(if o.count <= 1 { s.default_count } else { o.count }));
    }
    if let Some(l) = term(words::LINES, &o.line.kind).filter(|l| s.line && l.id != "plain") {
        out.push_str(&format!(" with {} edges", l.plain));
    }
    if s.voided && o.voided {
        out.push_str(", hollowed out");
    }
    if s.cotises && o.cotises > 0 {
        let colour = cotises.map_or_else(String::new, |f| format!("{} ", fill(f)));
        out.push_str(&format!(", flanked by {}thin {colour}stripes", if o.cotises == 1 { "" } else { "several " }));
    }
    if o.edge.width > 0.0 {
        out.push_str(&format!(", edged {}", ink_plain(o.edge.ink)));
    }
    if o.counterchanged {
        out.push_str(SWAPPED);
    }
    out
}

const SWAPPED: &str = " in the colours of the field, swapped over";

/// Everyday nouns for heraldic ones, singular and plural.
const NOUNS: &[(&str, &str, &str)] = &[
    ("mullet", "star", "stars"), ("estoile", "star with wavy rays", "stars with wavy rays"), ("garb", "sheaf of wheat", "sheaves of wheat"),
    ("escallop", "scallop shell", "scallop shells"), ("martlet", "footless swallow", "footless swallows"), ("maunch", "lady’s sleeve", "ladies’ sleeves"), ("water_bouget", "pair of water skins on a yoke", "pairs of water skins on yokes"),
    ("millrind", "iron of a millstone", "irons of millstones"), ("escarbuncle", "wheel of eight sceptres", "wheels of eight sceptres"), ("caltrop", "four-spiked iron", "four-spiked irons"), ("fetterlock", "shackle with its lock", "shackles with their locks"), ("chough", "crow with a red bill", "crows with red bills"), ("roundel", "disc", "discs"),
    ("annulet", "ring", "rings"), ("billet", "upright oblong", "upright oblongs"), ("lozenge", "diamond", "diamonds"), ("fusil", "narrow diamond", "narrow diamonds"),
    ("mascle", "hollow diamond", "hollow diamonds"), ("rustre", "diamond with a round hole", "diamonds with a round hole"), ("goutte", "drop", "drops"),
    ("escutcheon", "small shield", "small shields"), ("lymphad", "galley", "galleys"), ("cinquefoil", "five-petalled flower", "five-petalled flowers"),
    ("quatrefoil", "four-petalled flower", "four-petalled flowers"), ("trefoil", "clover leaf", "clover leaves"), ("crancelin", "arched crown of leaves", "arched crowns of leaves"),
    ("lion_passant_guardant", "walking lion looking at you", "walking lions looking at you"), ("cross_couped", "straight-armed cross", "straight-armed crosses"),
    ("cross_crosslet", "cross with crossed arms", "crosses with crossed arms"), ("cross_paty", "cross with flaring arms", "crosses with flaring arms"),
    ("cross_potent", "cross with T-shaped arms", "crosses with T-shaped arms"), ("cross_moline", "cross with split, curling ends", "crosses with split, curling ends"),
    ("crossed_swords", "pair of crossed swords", "pairs of crossed swords"), ("crossed_axes", "pair of crossed axes", "pairs of crossed axes"),
    ("sabres_crossed", "pair of crossed sabres", "pairs of crossed sabres"), ("crossed_bones", "pair of crossed bones", "pairs of crossed bones"),
    ("crossed_pistols", "pair of crossed pistols", "pairs of crossed pistols"), ("rose", "rose", "roses"),
    ("fleur_de_lis", "stylised lily", "stylised lilies"), ("saltire", "diagonal cross", "diagonal crosses"),
];

/// What the postures and cuts mean.
const POSTURES: &[(&str, &str)] = &[
    ("rampant", "rearing up"), ("segreant", "rearing up"), ("salient", "leaping"), ("passant", "walking"), ("trippant", "walking"), ("statant", "standing"),
    ("sejant", "sitting"), ("couchant", "lying down"), ("lodged", "lying down"), ("courant", "running"), ("guardant", "looking at you"), ("regardant", "looking back"),
    ("displayed", "with spread wings"), ("volant", "flying"), ("rising", "about to fly"), ("naiant", "swimming"), ("hauriant", "standing on its tail"),
    ("embowed", "arched"), ("erased", "torn off at the neck"), ("couped", "cut off cleanly"), ("caboshed", "seen from the front"), ("nowed", "knotted"),
    ("slipped", "with a stem"), ("affronty", "facing you"), ("vambraced", "in armour"), ("eradicated", "with bare roots"), ("fructed", "bearing fruit"),
];

/// "a lion rearing up", without a colour.
pub fn noun(charge: &str) -> String {
    let g = ChargeGroup { charge: charge.into(), proper: true, ..Default::default() };
    let s = group(&g, false, &Voice { doc: &Document::default(), flag: false });
    s.replace(" in natural colours", "")
}

/// `placed`: the layout is not what one would expect, so say it.
fn group(g: &ChargeGroup, placed: bool, v: &Voice) -> String {
    let n = g.arrangement.count.max(1);
    let semy = g.arrangement.kind == "semy";
    let (one, many) = NOUNS.iter().find(|x| x.0 == g.charge).map_or_else(|| charge_names(v.doc, &g.charge), |x| (x.1.into(), x.2.into()));
    let name = if n > 1 || semy { many } else { one };
    let (mut noun, mut after) = (vec![], vec![]);
    for w in name.split(' ') {
        match POSTURES.iter().find(|p| p.0 == w) {
            Some(p) => after.push(p.1),
            None => noun.push(w),
        }
    }
    let mut noun = noun.join(" ");
    if g.params.demi && charges::halves(&g.charge) {
        noun = format!("half-length {noun}");
    }
    // "two maces crossed" is one charge.
    let pair = n == 1 && noun.starts_with("two ");
    if pair {
        noun = noun.split_off(4);
    }
    let fill = (!g.proper && !g.counterchanged).then_some(&g.fill);
    let mut out = painted(&noun, "", fill);
    out = match () {
        _ if pair => format!("two {out}"),
        _ if semy => format!("{out} scattered all over"),
        _ if n > 1 => format!("{} {out}", number(n)),
        _ => format!("{} {out}", article(&out)),
    };
    if !after.is_empty() {
        out.push_str(&format!(" {}", list(&after.iter().map(|s| s.to_string()).collect::<Vec<_>>())));
    }
    if g.proper {
        out.push_str(" in natural colours");
    }
    if g.counterchanged {
        out.push_str(SWAPPED);
    }
    if let (Some(n), Some(r)) = (g.params.points, charges::controls(&g.charge).points) {
        if n != r.default {
            out.push_str(&format!(" with {} {}", number(n.clamp(r.min, r.max)), r.label.to_lowercase()));
        }
    }
    if g.transform.flip_x && write::faces(&g.charge) {
        out.push_str(" facing right");
    }
    if placed || g.arrangement.kind == write::EACH {
        out.push_str(&arranged(&g.arrangement));
    }
    out + &details(g)
}

fn arranged(a: &Arrangement) -> String {
    match a.kind.as_str() {
        write::CROSSED => ", crossed".into(),
        write::EACH => " on each".into(),
        "rows" => format!(", {}", list(&a.rows.iter().map(|r| number(*r)).collect::<Vec<_>>())),
        k => term(words::ARRANGEMENTS, k).map_or_else(String::new, |t| format!(" {}", t.plain)),
    }
}

/// Claws, tongues and the like.
fn details(g: &ChargeGroup) -> String {
    const PLAIN: &[(&str, &str)] = &[
        ("armed", "claws"), ("langued", "tongue"), ("beaked and membered", "beak and legs"), ("hilted", "hilt"), ("barbed", "sepals"), ("seeded", "centre"),
        ("leaved", "leaves"), ("fructed", "fruit"), ("ported", "gate"), ("masoned", "stonework"), ("rigged", "rigging"), ("flagged", "flags"), ("jewelled", "jewels"),
    ];
    let (second, third) = write::detail_words(&g.charge);
    let one = |i: Option<Ink>, w: &str| {
        let what = PLAIN.iter().find(|p| p.0 == w).map_or("details", |p| p.1);
        i.map(|i| format!("{} {what}", ink_plain(i)))
    };
    let mut parts: Vec<String> = [one(g.second, second), one(g.third, third)].into_iter().flatten().collect();
    parts.dedup();
    if g.outline.width > 0.0 {
        parts.push(format!("{} outline", ink_plain(g.outline.ink)));
    }
    if parts.is_empty() { String::new() } else { format!(" ({})", list(&parts)) }
}
