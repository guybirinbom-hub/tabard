//! Puts arms into heraldic English.

use super::ast::*;
use super::compose;
use super::words::{self, article, ink_name, number, term, Join};
use crate::color::{Ink, Tincture};
use crate::geom::Geom;
use crate::model::*;
use crate::{charges, divisions, ordinaries, patterns};
use kurbo::Rect;

/// What the words depend on besides the arms.
pub struct Voice<'a> {
    pub doc: &'a Document,
    /// Flags have a hoist and a fly instead of dexter and sinister.
    pub flag: bool,
}

/// Blazon of a coat, starting with a capital.
pub fn arms(a: &Arms, v: &Voice) -> String {
    capital(&raw(a, v))
}

pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// "a", "a and b", "a, b and c".
pub fn list(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn raw(a: &Arms, v: &Voice) -> String {
    let mut out = field(a, v);
    let marshalled = a.parts.iter().any(|p| !p.is_plain());
    let clauses = clauses(a, v);
    if clauses.is_empty() {
        return out;
    }
    if marshalled {
        // Everything after "over all" belongs to the whole, not to the last quarter.
        let first = clauses[0].text.trim_start_matches("over all ");
        out.push_str("; over all ");
        out.push_str(first);
        for c in &clauses[1..] {
            out.push_str(&format!("; {}", c.text));
        }
        return out;
    }
    let busy = clauses.iter().any(|c| c.text.contains(','));
    for (i, c) in clauses.iter().enumerate() {
        let last_of_two = i == 1 && clauses.len() == 2 && c.simple && clauses[0].simple && !busy;
        let joint = match (i, c.frame) {
            (1, true) if clauses.len() == 2 && !busy => " ",
            (0, _) => ", ",
            _ if last_of_two => " and ",
            _ if busy => "; ",
            _ => ", ",
        };
        let all = if c.frame && !(i == 1 && joint == " ") { "all " } else { "" };
        out.push_str(&format!("{joint}{all}{}", c.text));
    }
    out
}

/// A field that is more than colours needs brackets inside another blazon.
fn nested(a: &Arms, v: &Voice) -> String {
    let text = arms(a, v);
    let complicated = a.parts.iter().any(|p| !p.is_plain()) || a.items.iter().any(|i| i.place == Place::OverAll);
    if complicated { format!("({text})") } else { text }
}

fn field(a: &Arms, v: &Voice) -> String {
    if a.parts.is_empty() {
        return fill(&a.fill);
    }
    let d = &a.division;
    let name = division(d);
    if a.parts.iter().all(Arms::is_plain) {
        let fills: Vec<String> = a.parts.iter().map(|p| fill(&p.fill)).collect();
        return format!("{name} {}{}", list(&fills), proportions(&d.weights));
    }
    if d.kind == "per_pale" && d.line.kind == "plain" && a.parts.len() == 2 && a.items.is_empty() {
        let left = nested(&a.parts[0], v);
        return format!("{left}{} impaling {}", if left.contains(',') { "," } else { "" }, nested(&a.parts[1], v));
    }
    if let Some(text) = in_quarters(a, v) {
        return text;
    }
    let halves = d.kind == "per_pale" && a.parts.len() == 2;
    // Quarters with the same arms are named together.
    let mut groups: Vec<(Vec<usize>, String)> = vec![];
    for (p, l) in a.parts.iter().zip(labels(d, a.parts.len())).filter(|(_, l)| !l.is_empty()) {
        let text = nested(p, v);
        match groups.iter_mut().find(|g| g.1 == text) {
            Some(g) => g.0.extend(l),
            None => groups.push((l, text)),
        }
    }
    let parts: Vec<String> = groups
        .iter_mut()
        .map(|(l, text)| {
            l.sort_unstable();
            let label = if halves { ["dexter", "sinister"][l[0] - 1].to_string() } else { list(&l.iter().map(|n| n.to_string()).collect::<Vec<_>>()) };
            format!("{label}, {text}")
        })
        .collect();
    format!("{name}: {}", parts.join("; "))
}

/// "Quarterly Gules and Or, in the first quarter a mullet Argent": a plain quartering with the
/// same thing in one or two quarters.
fn in_quarters(a: &Arms, v: &Voice) -> Option<String> {
    let all: Vec<&Arms> = match a.parts.as_slice() {
        [x, y] => vec![x, y, y, x],
        [p, q, r, s] => vec![p, q, r, s],
        _ => return None,
    };
    let plain = all.iter().all(|p| p.parts.is_empty()) && all[0].fill == all[3].fill && all[1].fill == all[2].fill;
    if a.division.kind != "quarterly" || !plain || !a.items.is_empty() {
        return None;
    }
    let text = |p: &Arms| clauses(p, v).into_iter().map(|c| c.text).collect::<Vec<_>>().join(", ");
    let texts: Vec<String> = all.iter().map(|p| text(p)).collect();
    let filled: Vec<usize> = (0..4).filter(|i| !texts[*i].is_empty()).collect();
    let same = filled.iter().all(|i| texts[*i] == texts[filled[0]]);
    let simple = all[filled[0]].items.len() == 1;
    if !same || !simple || filled.len() > 2 {
        return None;
    }
    const ORDINALS: [&str; 4] = ["first", "second", "third", "fourth"];
    let names: Vec<String> = filled.iter().map(|i| ORDINALS[*i].into()).collect();
    let word = if filled.len() > 1 { "quarters" } else { "quarter" };
    Some(format!("{} {} and {}, in the {} {word} {}", division(&a.division), fill(&all[0].fill), fill(&all[1].fill), list(&names), texts[filled[0]]))
}

/// Numbers of the areas that show each part.
pub fn labels(d: &Division, parts: usize) -> Vec<Vec<usize>> {
    let regions = divisions::regions(d, &Geom::rect(Rect::new(0.0, 0.0, 1000.0, 1000.0)));
    let coat = Coat { parts: vec![Part::default(); parts], ..Default::default() };
    let mut out = vec![vec![]; parts];
    for r in &regions {
        if let Some(l) = out.get_mut(coat.part_index(r.index, r.slot, regions.len())) {
            l.push(r.index + 1);
        }
    }
    out.iter_mut().for_each(|l| l.sort_unstable());
    out
}

/// "barry wavy of six"
pub fn division(d: &Division) -> String {
    let mut out = term(words::DIVISIONS, &d.kind).map_or_else(|| d.kind.replace('_', " "), |t| t.one.to_string());
    let uses = divisions::uses(&d.kind);
    if uses.line && d.line.kind != "plain" {
        if let Some(l) = term(words::LINES, &d.line.kind) {
            out = format!("{out} {}", l.one);
        }
    }
    // Nobody counts the checks of a chequerboard.
    let net = matches!(d.kind.as_str(), "chequy" | "lozengy" | "fusily" | "fusily_bendy" | "barry_bendy" | "paly_bendy" | "triangly" | "sunburst");
    if uses.count && !(net && d.count == 6) {
        out = format!("{out} of {}", number(d.count.clamp(1, 64)));
    }
    out
}

fn proportions(w: &[f64]) -> String {
    if w.len() < 2 || w.iter().all(|x| (x - w[0]).abs() < 1e-6) {
        return String::new();
    }
    // Small whole numbers say it best: 2:1:1 rather than 50:25:25.
    let least = w.iter().copied().fold(f64::MAX, f64::min).max(1e-6);
    let whole = |k: f64| w.iter().all(|x| (x / least * k - (x / least * k).round()).abs() < 0.02);
    let k = (1..=12).map(f64::from).find(|k| whole(*k)).unwrap_or(1.0) / least;
    let show = |x: &f64| format!("{}", (x * k * 10.0).round() / 10.0);
    format!(" in the proportions {}", w.iter().take(24).map(show).collect::<Vec<_>>().join(":"))
}

pub fn fill(f: &Fill) -> String {
    match f {
        Fill::Solid { ink } => ink_name(*ink),
        Fill::Gradient { a, b, .. } => format!("{} shading to {}", ink_name(*a), ink_name(*b)),
        Fill::Pattern { kind, a, b, angle, .. } if kind == "diagonal_stripes" && angle.is_finite() => {
            let word = ["bendy", "barry", "bendy sinister", "paly"][(angle / 45.0).round().rem_euclid(4.0) as usize];
            format!("{word} {} and {}", ink_name(*a), ink_name(*b))
        }
        Fill::Pattern { kind, a, b, .. } => patterned(kind, *a, *b),
    }
}

/// Ids of the plain furs, which are one pattern in four pairs of tinctures.
pub const ERMINES: [&str; 4] = ["ermine", "ermines", "erminois", "pean"];

fn patterned(kind: &str, a: Ink, b: Ink) -> String {
    let Some(p) = words::pattern(kind) else { return ink_name(a) };
    let (na, nb) = (ink_name(a), ink_name(b));
    let usual = patterns::default_inks(kind) == Some((a, b));
    match p.join {
        Join::Fur(word) => match ERMINES.iter().find(|k| patterns::default_inks(k) == Some((a, b))) {
            Some(k) => words::pattern(k).map_or_else(String::new, |p| capital(p.term.one)),
            None => format!("{na} {word} {nb}"),
        },
        Join::Vair(_) if usual => capital(p.term.one),
        Join::Vair(word) => format!("{word} {na} and {nb}"),
        Join::Both => format!("{} {na} and {nb}", p.term.one),
        Join::Over if kind == "bezanty" && b == Ink::T(Tincture::Or) => format!("{na} bezanty"),
        Join::Over if kind == "bezanty" && b == Ink::T(Tincture::Argent) => format!("{na} platy"),
        Join::Over => format!("{na} {} {nb}", p.term.one),
    }
}

/// One thing on the field, with what is on and around it.
struct Clause {
    text: String,
    /// Can be joined to its neighbour with "and".
    simple: bool,
    /// A border: "within a bordure".
    frame: bool,
}

pub const FRAMES: &[&str] = &["bordure", "orle", "tressure", "tressure_flory"];

fn clauses(a: &Arms, v: &Voice) -> Vec<Clause> {
    let field = if a.parts.is_empty() { Some(&a.fill) } else { None };
    let mut out: Vec<Clause> = vec![];
    let mut i = 0;
    while i < a.items.len() {
        let host = &a.items[i];
        let around = a.items[i + 1..].iter().take_while(|x| x.place == Place::Between).count();
        let around = &a.items[i + 1..i + 1 + around];
        i += 1 + around.len();
        let semy = host.charges().is_some_and(|g| g.arrangement.kind == "semy");
        let frame = host.is(FRAMES) && !out.is_empty();
        let mut text = with_company(host, around, field, v);
        let simple = !semy && !frame && matches!(host.place, Place::Field) && around.is_empty() && host.on.is_empty();
        match host.place {
            Place::OverAll => text = format!("over all {text}"),
            // The place of a canton is in its name.
            Place::Spot("dexter_chief") if matches!(&host.what, What::Shield(i, _) if CANTONS.contains(&i.shape.kind.as_str())) => {}
            Place::Spot("base") if matches!(&host.what, What::Shield(i, _) if based(i)) => {}
            Place::Spot(s) => {
                let s = words::spot(s);
                text = format!("{} {text}", if v.flag { s.flag } else { s.arms });
            }
            _ => {}
        }
        if frame {
            text = format!("within {text}");
        }
        out.push(Clause { text, simple, frame });
    }
    out
}

fn with_company(host: &Item, around: &[Item], field: Option<&Fill>, v: &Voice) -> String {
    let near = list(&around.iter().map(|i| coloured(i, None, v)).collect::<Vec<_>>());
    // "a chevron between three escallops Or": one colour for both, said once.
    let shared = match (host.ordinary(), around) {
        (Some(o), [one]) if host.on.is_empty() && host.cotises.is_none() && o.edge.width <= 0.0 && !o.counterchanged => {
            one.charges().is_some_and(|g| g.fill == o.fill && !g.proper && !g.counterchanged)
        }
        _ => false,
    };
    let body = if shared { bare(host) } else { coloured(host, None, v) };
    let kind = host.ordinary().map(|o| o.kind.as_str());
    let on = carried(&host.on, kind, field, v);
    let banded = host.ordinary().is_some_and(|o| !FRAMES.contains(&o.kind.as_str()) && o.kind != "escutcheon");
    match (on.is_empty(), near.is_empty(), banded) {
        (true, true, _) => body,
        (true, false, _) => format!("{body} between {near}"),
        (false, true, true) => format!("on {body} {on}"),
        (false, false, true) => format!("on {body}, between {near}, {on}"),
        (false, true, false) => format!("{body} {} {on}", charged(host)),
        (false, false, false) => format!("{body} {} {on}, between {near}", charged(host)),
    }
}

fn charged(host: &Item) -> &'static str {
    let each = host.on.iter().any(|i| i.charges().is_some_and(|g| g.arrangement.kind == EACH));
    if each { "each charged with" } else { "charged with" }
}

/// Things on an ordinary: "a crescent between two mullets Gules".
fn carried(on: &[Item], host: Option<&str>, field: Option<&Fill>, v: &Voice) -> String {
    let mut out = String::new();
    for (i, x) in on.iter().enumerate() {
        let joint = match (i, x.place) {
            (0, _) => "",
            (_, Place::Between) => " between ",
            _ => " and ",
        };
        out.push_str(joint);
        let text = on_host(x, host.or(Some("")), field, v);
        // "on a cross Gules another Argent"
        let twin = x.ordinary().map(|o| (o, ordinary(o))).filter(|(o, _)| Some(o.kind.as_str()) == host);
        out.push_str(&twin.map_or(text.clone(), |(_, name)| text.replacen(&name, "another", 1)));
    }
    out
}

/// Name and colour; `field` allows "of the field".
fn coloured(i: &Item, field: Option<&Fill>, v: &Voice) -> String {
    on_host(i, None, field, v)
}

/// The same for something on `host`, which makes some layouts go without saying.
fn on_host(i: &Item, host: Option<&str>, field: Option<&Fill>, v: &Voice) -> String {
    match &i.what {
        What::Ordinary(o) => {
            let colour = match &o.fill {
                _ if o.counterchanged => "counterchanged".into(),
                // The usual word for a single row of checks.
                Fill::Pattern { kind, a, b, .. } if kind == "checks" && o.kind == "bordure" => format!("compony {} and {}", ink_name(*a), ink_name(*b)),
                f => fill(f),
            };
            let mut out = format!("{} {colour}", bare(i));
            if let (Some(f), Some(word)) = (&i.cotises, cotised(o)) {
                out.push_str(&format!(" {word} {}", fill(f)));
            }
            if o.edge.width > 0.0 {
                out.push_str(&format!(" fimbriated {}", ink_name(o.edge.ink)));
            }
            out
        }
        What::Charges(g) => group(g, i.place, host, field, v),
        What::Shield(inset, arms) => shield(inset, arms, v),
        What::Text(t) => lettering(t),
        What::Drawn(n, f) => format!("{} {}", counted(*n, "drawn figure", "drawn figures"), fill(f)),
    }
}

/// An ordinary or group without its colour.
fn bare(i: &Item) -> String {
    match &i.what {
        What::Ordinary(o) => match cotised(o).filter(|_| i.cotises.is_none()) {
            Some(word) => format!("{} {word}", ordinary(o)),
            None => ordinary(o),
        },
        _ => String::new(),
    }
}

fn counted(n: u32, one: &str, many: &str) -> String {
    let several = ["two ", "three "].iter().any(|k| one.starts_with(k)) || one == many && one.ends_with('s') || many.ends_with(&format!(" of {one}"));
    if n == 1 && several {
        one.into()
    } else if n == 1 { format!("{} {one}", article(one)) } else { format!("{} {many}", number(n)) }
}

fn cotised(o: &Ordinary) -> Option<&'static str> {
    let shown = ordinaries::supports(&o.kind).cotises && o.cotises > 0;
    shown.then(|| ["cotised", "double cotised", "treble cotised", "quadruple cotised"][o.cotises.min(4) as usize - 1])
}

fn is_red(i: Ink) -> bool {
    let c = match i {
        Ink::T(t) => return t == Tincture::Gules,
        Ink::Custom(c) => c,
    };
    let (h, s, _) = c.to_hsl();
    s > 0.4 && !(20.0..335.0).contains(&h)
}

/// "two bars wavy"
fn ordinary(o: &Ordinary) -> String {
    let s = ordinaries::supports(&o.kind);
    let n = if !s.count { 1 } else if o.count <= 1 { s.default_count } else { o.count.min(24) };
    // Several broad bands go by the name of the narrower ones.
    let kind = match o.kind.as_str() {
        "fess" if n > 1 => "bar",
        "pale" if n > 1 => "pallet",
        "bend" if n > 1 => "bendlet",
        "bend_sinister" if n > 1 => "bendlet_sinister",
        k => k,
    };
    let t = term(words::ORDINARIES, kind).unwrap_or(&words::ORDINARIES[0]);
    let mut out = match kind {
        _ if t.many.is_empty() => t.one.to_string(),
        "label" => format!("a label of {} points", number(n)),
        // Only the red one is his.
        "st_george_cross" if !is_red(o.fill.main_ink()) => "a narrow cross".into(),
        "tressure" if n == 2 => "a double tressure".into(),
        "tressure" => format!("a tressure of {}", number(n)),
        _ => counted(n, t.one, t.many),
    };
    let mut add = |on: bool, word: &str| {
        if on {
            out.push(' ');
            out.push_str(word);
        }
    };
    if let Some(l) = term(words::LINES, &o.line.kind).filter(|l| s.line && l.id != "plain") {
        add(true, l.one);
    }
    add(s.voided && o.voided, "voided");
    if s.offset && matches!(kind, "fess" | "bar" | "barrulet" | "chevron" | "chevronel" | "bars_gemel") {
        add(o.offset.1 < -0.06, "enhanced");
        add(o.offset.1 > 0.13, "abased");
    }
    out
}

/// Roundels have a name for each colour.
pub const ROUNDELS: &[(Tincture, &str, &str)] = &[
    (Tincture::Or, "bezant", "bezants"),
    (Tincture::Argent, "plate", "plates"),
    (Tincture::Gules, "torteau", "torteaux"),
    (Tincture::Azure, "hurt", "hurts"),
    (Tincture::Vert, "pomme", "pommes"),
    (Tincture::Purpure, "golpe", "golpes"),
    (Tincture::Sable, "pellet", "pellets"),
];

/// Blazon where the library's own phrase is not quite one.
const NAMES: &[(&str, &str, &str)] = &[
    ("rose", "rose", "roses"),
    ("castle_twin_towered", "castle twin-towered", "castles twin-towered"),
    ("escutcheon", "inescutcheon", "escutcheons"),
    ("small_fire", "small flame", "small flames"),
    ("spade_suit", "card spade", "card spades"),
    ("club_suit", "card club", "card clubs"),
];

/// What the imported artwork of a design is called in its blazon, by key. The same name is never
/// given twice, so that each can be found again.
pub fn own_names(doc: &Document) -> Vec<(&str, String)> {
    let mut out: Vec<(&str, String)> = vec![];
    for (key, art) in &doc.assets {
        let name = Some(in_full(&one_line(&art.name))).filter(|n| !n.is_empty()).unwrap_or_else(|| "figure".into());
        let unique = (1..).map(|n| if n == 1 { name.clone() } else { format!("{name} {n}") }).find(|u| out.iter().all(|o| o.1 != *u));
        out.extend(unique.map(|u| (key.as_str(), u)));
    }
    out
}

/// Singular and plural phrase of a charge.
pub fn charge_names(doc: &Document, id: &str) -> (String, String) {
    if let Some(key) = id.strip_prefix("custom:") {
        let name = own_names(doc).into_iter().find(|n| n.0 == key).map_or_else(|| "figure".into(), |n| n.1);
        return (format!("charge “{name}”"), format!("charges “{name}”"));
    }
    if let Some(n) = NAMES.iter().find(|n| n.0 == id) {
        return (n.1.into(), n.2.into());
    }
    if let Some(c) = super::catalogue::CROSSED.iter().find(|c| c.1 == id) {
        let (_, many) = charge_names(doc, c.0);
        return (format!("two {many} in saltire"), format!("pairs of {many} in saltire"));
    }
    // An unknown id is drawn as the first charge of the library.
    let c = charges::get(id).unwrap_or(&charges::all()[0]);
    (c.blazon.clone(), c.plural.clone())
}

/// What the second and third colour of a charge are called.
pub fn detail_words(id: &str) -> (&'static str, &'static str) {
    const OWN: &[(&str, &str, &str)] = &[("harp", "stringed", "embellished"), ("garb", "banded", "embellished"), ("hunting_horn", "stringed", "garnished"), ("bugle_horn", "stringed", "garnished")];
    if let Some(o) = OWN.iter().find(|o| o.0 == id) {
        return (o.1, o.2);
    }
    match charges::get(id).map_or("", |c| c.group.as_str()) {
        "Lions" | "Beasts" | "Mythical" | "Heads and limbs" | "Insects and reptiles" => ("armed", "langued"),
        "Birds" => ("beaked and membered", "langued"),
        "Weapons" => ("hilted", "garnished"),
        "Flowers" => ("barbed", "seeded"),
        "Trees and plants" => ("leaved", "fructed"),
        "Buildings" => ("ported", "masoned"),
        "Ships" => ("rigged", "flagged"),
        "Crowns and regalia" => ("garnished", "jewelled"),
        _ => ("garnished", "embellished"),
    }
}

/// Charges drawn facing one way, for which being turned round means something.
pub fn faces(id: &str) -> bool {
    charges::get(id).is_some_and(|c| {
        matches!(c.group.as_str(), "Lions" | "Beasts" | "Birds" | "Mythical" | "Sea life" | "Heads and limbs" | "Ships" | "Vehicles")
            && !["displayed", "caboshed", "face", "eagle two", "mask"].iter().any(|w| c.blazon.contains(w))
    })
}

fn group(g: &ChargeGroup, place: Place, host: Option<&str>, field: Option<&Fill>, v: &Voice) -> String {
    let layout = layout(g, place, host);
    let semy = g.arrangement.kind == "semy";
    let n = g.arrangement.count.max(1);
    let solid = match g.fill {
        Fill::Solid { ink: Ink::T(t) } if !g.proper && !g.counterchanged => Some(t),
        _ => None,
    };
    let roundel = (g.charge == "roundel").then(|| ROUNDELS.iter().find(|r| Some(r.0) == solid)).flatten();
    let (one, many) = roundel.map_or_else(|| charge_names(v.doc, &g.charge), |r| (r.1.into(), r.2.into()));
    let half = |s: String| if g.params.demi && charges::halves(&g.charge) { format!("demi-{s}") } else { s };
    let (one, many) = (half(one), half(many));
    let mut out = if semy { format!("semy of {many}") } else { counted(n, &one, &many) };
    for w in shape_words(g, host) {
        out.push(' ');
        out.push_str(&w);
    }
    if !layout.is_empty() {
        out.push(' ');
        out.push_str(&layout);
    }
    if roundel.is_none() {
        out.push(' ');
        out.push_str(&if g.counterchanged {
            "counterchanged".into()
        } else if g.proper && charges::get(&g.charge).is_some_and(|c| c.proper) {
            "proper".into()
        } else if field.is_some_and(|f| *f == g.fill && matches!(f, Fill::Solid { .. })) {
            "of the field".into()
        } else {
            fill(&g.fill)
        });
    }
    out + &details(g)
}

fn details(g: &ChargeGroup) -> String {
    let (second, third) = detail_words(&g.charge);
    let mut out = match (g.second, g.third) {
        (Some(a), Some(b)) if a == b => format!(" {second} and {third} {}", ink_name(a)),
        (a, b) => {
            let one = |i: Option<Ink>, w: &str| i.map(|i| format!("{w} {}", ink_name(i)));
            let both: Vec<String> = [one(a, second), one(b, third)].into_iter().flatten().collect();
            if both.is_empty() { String::new() } else { format!(" {}", both.join(" ")) }
        }
    };
    if g.outline.width > 0.0 {
        out.push_str(&format!(" fimbriated {}", ink_name(g.outline.ink)));
    }
    out
}

/// Charges that lie rather than stand, and so take their directions from their length.
pub fn wide(id: &str) -> bool {
    charges::aspect(&Document::default(), id, &ChargeParams::default()) > 1.25
}

/// What the ways of turning a charge are called: degrees clockwise, longer names first.
pub fn bearings(id: &str) -> &'static [(f64, &'static str)] {
    const STANDING: &[(f64, &str)] = &[
        (225.0, "bendwise sinister inverted"), (45.0, "bendwise sinister"), (135.0, "bendwise inverted"), (315.0, "bendwise"),
        (270.0, "fesswise reversed"), (90.0, "fesswise"), (180.0, "inverted"),
    ];
    const LYING: &[(f64, &str)] = &[
        (135.0, "bendwise sinister inverted"), (315.0, "bendwise sinister"), (225.0, "bendwise inverted"), (45.0, "bendwise"),
        (270.0, "palewise inverted"), (90.0, "palewise"), (180.0, "inverted"),
    ];
    if wide(id) { LYING } else { STANDING }
}

/// The way a charge is turned, or "" when it stands as usual.
pub fn bearing(g: &ChargeGroup) -> &'static str {
    let turn = if g.transform.rotate.is_finite() { g.transform.rotate.rem_euclid(360.0) } else { 0.0 };
    // Round things and stars can only stand on their head.
    let round = charges::controls(&g.charge).points.is_some() || matches!(g.charge.as_str(), "roundel" | "annulet" | "sun" | "fountain");
    let named = bearings(&g.charge).iter().find(|b| (turn - b.0).abs() < 11.25).map_or("", |b| b.1);
    if round && named != "inverted" { "" } else { named }
}

/// "of six points", "pierced", "bendwise", "to sinister".
fn shape_words(g: &ChargeGroup, host: Option<&str>) -> Vec<String> {
    let mut out = vec![];
    let c = charges::controls(&g.charge);
    if let (Some(n), Some(r)) = (g.params.points, c.points) {
        let n = n.clamp(r.min, r.max);
        if n != r.default {
            out.push(format!("of {} {}", number(n), r.label.to_lowercase()));
        }
    }
    if let (Some(p), Some(usual)) = (g.params.pierced, c.pierced) {
        if p != usual {
            out.push(if p { "pierced".into() } else { "unpierced".into() });
        }
    }
    let turn = if g.transform.rotate.is_finite() { g.transform.rotate.rem_euclid(360.0) } else { 0.0 };
    // On a bend, things lie along it as a matter of course.
    let natural = wide(&g.charge) && match host.unwrap_or_default() {
        "bend" | "bendlet" | "ribbon" => (turn - 45.0).abs() < 11.25,
        "bend_sinister" | "bendlet_sinister" => (turn - 315.0).abs() < 11.25,
        _ => false,
    };
    let named = if natural { "" } else { bearing(g) };
    if !named.is_empty() {
        out.push(named.into());
    }
    if g.transform.flip_y && named != "inverted" {
        out.push("inverted".into());
    }
    if g.transform.flip_x && faces(&g.charge) {
        out.push("to sinister".into());
    }
    out
}

/// "in pale", "two and two"; empty when it is what one expects there.
pub fn layout(g: &ChargeGroup, place: Place, host: Option<&str>) -> String {
    let a = &g.arrangement;
    let n = a.count.max(1);
    // Rows of one, or one row, have names of their own.
    let kind = match (a.kind.as_str(), a.rows.as_slice()) {
        ("rows", [_]) => "in_fess",
        ("in_chief" | "in_base", _) if host.is_some() => "in_fess",
        ("rows", rows) if rows.len() > 1 && rows.iter().all(|r| *r == 1) => "in_pale",
        (k, _) => k,
    };
    if n == 1 || place == Place::Between || matches!(kind, "" | "single" | "semy" | EACH) {
        return String::new();
    }
    if kind == CROSSED {
        return "in saltire".into();
    }
    let aspect = charges::aspect(&Document::default(), &g.charge, &g.params);
    if compose::expected(host, place, n, aspect).iter().any(|t| t.kind == kind && (kind != "rows" || t.rows == a.rows || a.rows.is_empty())) {
        return String::new();
    }
    if kind == "rows" {
        return if n > 16 { String::new() } else { list(&a.rows.iter().map(|r| number(*r)).collect::<Vec<_>>()) };
    }
    term(words::ARRANGEMENTS, kind).map_or("", |t| t.one).into()
}

const CANTONS: &[&str] = &["flag", "square"];

/// A field of its own that fills the foot of the shield, such as waves for a river.
fn based(i: &Inset) -> bool {
    CANTONS.contains(&i.shape.kind.as_str()) && i.transform.y > 0.7 && i.transform.size > 0.6
}

fn shield(inset: &Inset, arms: &Arms, v: &Voice) -> String {
    let kind = inset.shape.kind.as_str();
    let name = match kind {
        _ if based(inset) => "base",
        k if CANTONS.contains(&k) => "canton",
        "circle" | "round" => "disc",
        "lozenge" | "diamond" => "lozenge",
        "ellipse" | "oval" => "oval",
        _ if super::is_flag(kind) => "banner",
        _ => "inescutcheon",
    };
    let start = format!("{} {name}", article(name));
    let simple = !arms.items.is_empty() && arms.parts.iter().all(Arms::is_plain) && arms.items.len() == 1;
    let edge = if inset.edge.width > 0.0 { format!(" fimbriated {}", ink_name(inset.edge.ink)) } else { String::new() };
    if arms.items.is_empty() && arms.parts.iter().all(Arms::is_plain) {
        format!("{start} {}{edge}", field(arms, v))
    } else if simple && arms.items[0].on.is_empty() && arms.items[0].place == Place::Field {
        let inner = coloured(&arms.items[0], None, v);
        if matches!(name, "canton" | "base") { format!("on {start} {}{edge} {inner}", field(arms, v)) } else { format!("{start} {}{edge} charged with {inner}", field(arms, v)) }
    } else {
        format!("{start}{edge} ({})", self::arms(arms, v))
    }
}

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The words as they stand between quotation marks. Nothing else is changed, as they are read back.
pub fn in_full(text: &str) -> String {
    text.trim().replace(['“', '”', '"'], "'")
}

/// Words cut to a length that still reads.
pub fn quoted(text: &str) -> String {
    let one_line = one_line(text);
    let short: String = one_line.chars().take(80).collect();
    format!("“{}{}”", in_full(&short), if short.len() < one_line.len() { "…" } else { "" })
}

fn lettering(t: &TextItem) -> String {
    let what = match t.text.split_whitespace().collect::<Vec<_>>()[..] {
        [w] if w.chars().count() == 1 => "letter",
        [_] => "word",
        _ => "words",
    };
    let along = LETTERING.iter().find(|l| l.0 == t.path).map_or_else(String::new, |l| format!(" {}", l.1));
    let hand = crate::text::HANDS.iter().find(|h| h.0 == t.font).map_or_else(String::new, |h| format!(" {}", h.1));
    format!("the {what} “{}”{along}{hand} {}", in_full(&t.text), ink_name(t.ink))
}

/// Lines that lettering can follow, by the id of the path.
pub const LETTERING: &[(&str, &str)] = &[
    ("circle_top", "round the top"), ("circle_bottom", "round the foot"), ("circle_full", "all round"), ("arc_up", "arched"), ("arc_down", "arched downwards"),
];

/// One thing by itself, with its colour.
pub fn item(i: &Item, v: &Voice) -> String {
    coloured(i, None, v)
}

/// Two charges laid across each other, which the model draws as two separate ones.
pub const CROSSED: &str = "crossed";
/// A charge on every copy of the one below.
pub const EACH: &str = "each";
