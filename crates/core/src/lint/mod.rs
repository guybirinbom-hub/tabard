//! Design advice: contrast, simplicity, and mistakes that are easy to overlook.
//!
//! Advice is only worth having when it is right, so the usual exceptions are built in: furs,
//! natural colours, counterchanging, party fields, thin edges, small details, and the ordinaries
//! that heralds have always allowed to break the rule.

mod fix;
mod look;
mod tone;

pub use fix::{apply, without, Change, Fix};
pub use tone::{alike_when_colour_blind, clash, Clash};

use crate::color::{Ink, Palette, Rgb};
use crate::model::*;
use crate::random::fit::{fraction, half, Room};
use crate::{charges, divisions, shapes, text, util};
use look::{Look, Seen};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// Stable id of the check, for ignoring all of its kind.
    pub rule: &'static str,
    pub severity: Severity,
    /// Short headline.
    pub title: String,
    /// What to do about it.
    pub detail: String,
    /// Why it matters, for those who ask.
    pub why: &'static str,
    /// The layer concerned, if any.
    pub layer: Option<u64>,
    pub coat: Vec<CoatStep>,
    pub fix: Option<Fix>,
    key: String,
}

impl Finding {
    /// Tells this finding from others, also across designs, and stays the same until what it is
    /// about changes. Layers are renumbered now and then, so their numbers play no part.
    pub fn key(&self) -> String {
        self.key.clone()
    }

    /// Whether it is colours that this finds fault with.
    pub fn is_about_colour(&self) -> bool {
        matches!(self.rule, "tincture" | "faint" | "colour_blind" | "many_colours")
    }
}

/// Name of a check, for lists of ignored ones.
pub fn rule_name(rule: &str) -> &'static str {
    RULES.iter().find(|r| r.0 == rule).map_or("", |r| r.1)
}

/// Id, name, and the reason behind it.
const RULES: &[(&str, &str, &str)] = &[
    ("tincture", "Rule of tincture", "Heralds put metal (gold, silver) on colour and colour on metal, never like on like, so that a shield could be read across a battlefield. The same contrast makes a flag or badge readable today."),
    ("faint", "Weak contrast", "Shapes are told apart by light and dark before colour. Below about twice the brightness they merge when seen small, far away or in black and white."),
    ("colour_blind", "Colour blindness", "About one man in twelve confuses red and green. A pale line between the two, or a lighter and a darker shade, keeps the design readable for everyone."),
    ("many_colours", "Too many colours", "Two or three colours are easy to remember, cheap to make and clear in the wind. Most national flags use no more than four."),
    ("small", "Too small to see", "A flag is mostly seen from far away and in motion. Anything smaller than about a fifteenth of its height turns into a dot."),
    ("text_on_flag", "Text on a flag", "Lettering reads backwards on the other side, folds away in the wind and is too fine to read from a distance."),
    ("facing", "Facing the wrong way", "Beasts look towards the pole, so that they advance with whoever carries the flag. Turned round they seem to flee."),
    ("cut_off", "Cut off by the edge", "Whole shapes are recognised at a glance. If something is meant to run over the edge, let clearly more of it do so."),
    ("hidden", "Hidden layer", "Hidden layers stay in the file but never appear in an export."),
    ("covered", "Covered layer", "It is drawn, but something in front of it hides it completely."),
    ("off_centre", "Slightly off centre", "The eye notices small misalignments and reads them as mistakes. Either centre a thing exactly or move it clearly aside."),
    ("tilted", "Slightly tilted", "A degree or two looks like an accident. Set it straight or give it a decided angle."),
    ("empty_text", "Empty text", "An empty line of text draws nothing."),
    ("glyphs", "Missing letters", "No font here has these characters, so they are left blank."),
    ("count", "Uneven arrangement", "This arrangement is built on a fixed number of places; with another number it cannot be symmetrical."),
    ("double", "Same thing twice", "Two identical layers lie exactly on top of each other. Edges get rougher and moving one reveals the other."),
    ("missing_art", "Missing artwork", "The picture this layer refers to is not part of the design, so a plain star or nothing is drawn."),
];

/// Longest list of findings, whatever a file contains.
const MOST: usize = 40;

/// All advice for a design, most serious first.
pub fn check(doc: &Document) -> Vec<Finding> {
    let group = util::find(shapes::ALL, &doc.shape.kind).map_or("", |i| i.group);
    let mut c = Checker { doc, flag: group == "Flags" || group == "Banners", out: vec![] };
    let geom = shapes::geom(&doc.shape);
    c.coat(&doc.coat, &geom, &mut vec![]);
    c.whole();
    let mut seen = std::collections::HashMap::new();
    for f in &mut c.out {
        let nth = seen.entry((f.rule, f.title.clone())).and_modify(|n| *n += 1).or_insert(1);
        f.key = format!("{}:{}:{nth}:{}", f.rule, doc.name, f.title);
    }
    c.out.sort_by_key(|f| std::cmp::Reverse(f.severity));
    c.out.truncate(MOST);
    c.out
}

struct Checker<'a> {
    doc: &'a Document,
    flag: bool,
    out: Vec<Finding>,
}

/// A finding in the making.
struct Note<'a> {
    rule: &'static str,
    severity: Severity,
    title: String,
    detail: String,
    fix: Option<Fix>,
    layer: Option<u64>,
    path: &'a [CoatStep],
}

impl Checker<'_> {
    fn add(&mut self, n: Note) {
        let why = RULES.iter().find(|r| r.0 == n.rule).map_or("", |r| r.2);
        self.out.push(Finding { rule: n.rule, severity: n.severity, title: n.title, detail: n.detail, why, layer: n.layer, coat: n.path.to_vec(), fix: n.fix, key: String::new() });
    }

    fn palette(&self) -> &Palette {
        &self.doc.palette
    }

    fn coat(&mut self, coat: &Coat, geom: &crate::Geom, path: &mut Vec<CoatStep>) {
        if path.len() > 5 || self.out.len() > 4 * MOST {
            return;
        }
        self.pieces(coat, path);
        let look = Look::new(self.doc, coat, geom);
        for (i, l) in coat.layers.iter().enumerate() {
            self.layer(coat, geom, &look, i, l, path);
        }
        for (i, p) in coat.parts.iter().enumerate() {
            let Some(inner) = &p.coat else { continue };
            if let Some(g) = look.region(i) {
                path.push(CoatStep::Part(i));
                self.coat(inner, &g, path);
                path.pop();
            }
        }
        for l in &coat.layers {
            let LayerKind::Inset(inset) = &l.kind else { continue };
            path.push(CoatStep::Inset(l.id));
            self.coat(&inset.coat, &shapes::geom(&inset.shape), path);
            path.pop();
        }
    }

    /// The pieces of a striped or chequered field against each other.
    fn pieces(&mut self, coat: &Coat, path: &[CoatStep]) {
        let fills: Vec<Ink> = coat.parts.iter().filter(|p| p.coat.is_none()).filter_map(|p| solid(&p.fill)).collect();
        if coat.division.kind == "plain" || fills.len() < 2 || fills.len() != coat.parts.len() {
            return;
        }
        let used = divisions::uses(&coat.division.kind);
        let next: Vec<(usize, Ink, Ink)> = fills.windows(2).enumerate().map(|(i, w)| (i + 1, w[0], w[1])).collect();
        for (i, a, b) in next {
            let (ca, cb) = (self.palette().resolve(a), self.palette().resolve(b));
            // Halves of two colours are fine; many narrow stripes of them are not.
            if used.count && ca != cb && clash(self.palette(), a, b).is_some() {
                let ink = self.better(b, &[a], &[]);
                self.add(Note {
                    rule: "faint",
                    severity: Severity::Info,
                    title: format!("{} and {} pieces run together", capital(&plain(a)), plain(b)),
                    detail: "A light and a dark colour side by side show the pattern better.".into(),
                    fix: ink.map(|ink| Fix::new(&format!("Make one {}", plain(ink)), Change::PartInk { coat: path.to_vec(), part: i, ink })),
                    layer: None,
                    path,
                });
                return;
            }
            if alike_when_colour_blind(ca, cb) {
                self.blind(a, b, None, path);
                return;
            }
        }
    }

    fn blind(&mut self, a: Ink, b: Ink, layer: Option<&Layer>, path: &[CoatStep]) {
        let fix = layer.map(|l| Fix::new("Add a pale edge", Change::Edge { layer: l.id, ink: "argent".into(), width: 0.02 }));
        self.add(Note {
            rule: "colour_blind",
            severity: Severity::Info,
            title: format!("{} beside {} is hard for some to tell apart", capital(&plain(a)), plain(b)),
            detail: "Put a pale line between them, or make one lighter and one darker.".into(),
            fix,
            layer: layer.map(|l| l.id),
            path,
        });
    }

    /// A tincture that shows up on `under`, preferring ones the design already has.
    fn better(&self, now: Ink, under: &[Ink], also: &[Ink]) -> Option<Ink> {
        let mut used: Vec<Ink> = also.to_vec();
        self.doc.coat.visit(&mut |c| used.extend(c.parts.iter().flat_map(|p| p.fill.inks())));
        let usual = ["or", "argent", "gules", "azure", "sable", "vert"].map(Ink::from);
        used.into_iter().chain(usual).find(|i| *i != now && under.iter().all(|u| clash(self.palette(), *i, *u).is_none()))
    }

    fn layer(&mut self, coat: &Coat, geom: &crate::Geom, look: &Look, i: usize, l: &Layer, path: &[CoatStep]) {
        let name = label(l);
        let note = |rule, severity, title: String, detail: &str, fix| Note { rule, severity, title, detail: detail.into(), fix, layer: Some(l.id), path };
        if !l.visible || l.opacity < 0.04 {
            self.add(note("hidden", Severity::Info, format!("{name} is hidden"), "Show it again, or delete it if it is no longer needed.",
                Some(Fix::new("Show it", Change::Show { layer: l.id }))));
            return;
        }
        if let LayerKind::Text(t) = &l.kind {
            self.text(t, l, path);
            if t.text.trim().is_empty() {
                return;
            }
        }
        let twin = coat.layers[..i].iter().any(|o| o.visible && o.kind == l.kind);
        if twin {
            self.add(note("double", Severity::Warning, format!("{name} is there twice"), "One of the two can go.", Some(Fix::new("Delete one", Change::Delete { layer: l.id }))));
            return;
        }
        if look.covered(i) {
            self.add(note("covered", Severity::Warning, format!("{name} cannot be seen"), "Bring it to the front, or delete it.",
                Some(Fix::new("Bring to front", Change::ToFront { layer: l.id }))));
            return;
        }
        self.contrast(look, i, l, path);
        if let LayerKind::Charges(g) = &l.kind {
            self.charges(geom, look, i, l, g, path);
        }
        self.alignment(geom, l, path);
    }

    fn contrast(&mut self, look: &Look, i: usize, l: &Layer, path: &[CoatStep]) {
        let Some((on, edge)) = main_inks(l) else { return };
        let seen = look.beneath(i);
        let (bad, good) = seen.iter().filter(|s| !s.neutral).partition::<Vec<&Seen>, _>(|s| clash(self.palette(), on, s.ink).is_some());
        let share = |v: &[&Seen]| v.iter().map(|s| s.share).sum::<f64>();
        let Some(worst) = bad.iter().max_by(|a, b| a.share.total_cmp(&b.share)) else {
            // No fault in general; look again with other eyes.
            let mix = seen.iter().filter(|s| s.share > 0.5 && !s.neutral).map(|s| s.ink).find(|s| alike_when_colour_blind(self.palette().resolve(on), self.palette().resolve(*s)));
            if let (Some(under), true) = (mix, edge.is_none()) {
                self.blind(on, under, Some(l), path);
            }
            return;
        };
        // A field that is half light and half dark carries anything.
        if share(&bad) < 0.6 || share(&good) > 0.3 {
            return;
        }
        // An edge that contrasts holds the two apart.
        if edge.is_some_and(|e| clash(self.palette(), e, worst.ink).is_none()) {
            return;
        }
        let kind = clash(self.palette(), on, worst.ink).unwrap_or(Clash::Faint);
        let small = look.copy_size(i).is_some_and(|s| s < 0.07);
        let excused = small || matches!(&l.kind, LayerKind::Ordinary(o) if EXCUSED.contains(&o.kind.as_str()));
        let severity = if excused || kind == Clash::SameClass && !self.heraldic(on, worst.ink) { Severity::Info } else { Severity::Warning };
        let under: Vec<Ink> = bad.iter().map(|s| s.ink).collect();
        let ink = self.better(on, &under, &[]);
        let same = on == worst.ink;
        let heraldic = self.heraldic(on, worst.ink);
        let title = if same {
            format!("{} on its own colour", label(l))
        } else {
            format!("{}: {} on {}", label(l), plain(on), plain(worst.ink))
        };
        let detail = match (same, heraldic, is_metal(on)) {
            (false, true, true) => "That is metal on metal. Give it a colour, or an edge in one.",
            (false, true, false) => "That is colour on colour. Gold or white would stand out, or add a pale edge.",
            (true, ..) => "It lies on something of the same colour and is lost there.",
            _ => "The two are about equally bright. Choose a clearly lighter or darker one.",
        };
        let fix = ink.map(|ink| Fix::new(&format!("Make it {}", plain(ink)), Change::Ink { layer: l.id, ink }));
        self.add(Note { rule: if heraldic { "tincture" } else { "faint" }, severity, title, detail: detail.into(), fix, layer: Some(l.id), path });
    }

    /// Both are named tinctures to which the rule applies.
    fn heraldic(&self, a: Ink, b: Ink) -> bool {
        use crate::color::TinctureClass::Rare;
        let named = |i: Ink| matches!(i, Ink::T(t) if t.class() != Rare);
        named(a) && named(b)
    }

    fn charges(&mut self, geom: &crate::Geom, look: &Look, i: usize, l: &Layer, g: &ChargeGroup, path: &[CoatStep]) {
        let name = label(l);
        let note = |rule, severity, title: String, detail: &str, fix| Note { rule, severity, title, detail: detail.into(), fix, layer: Some(l.id), path };
        let known = match g.charge.strip_prefix("custom:") {
            Some(key) => self.doc.assets.contains_key(key),
            None => charges::get(&g.charge).is_some(),
        };
        if !known {
            self.add(note("missing_art", Severity::Warning, "The picture for this charge is missing".into(), "Choose another charge or import the artwork again.",
                Some(Fix::new("Delete it", Change::Delete { layer: l.id }))));
            return;
        }
        let strewn = matches!(g.arrangement.kind.as_str(), "semy" | "scatter" | "grid" | "star_field");
        let (inside, partly) = look.inside(i);
        if inside + partly == 0 {
            let (x, y) = fraction(geom, geom.center);
            self.add(note("cut_off", Severity::Warning, format!("{name} lies outside the field"), "Nothing of it can be seen.",
                Some(Fix::new("Bring it back", Change::Place { layer: l.id, x, y, size: 0.6 }))));
            return;
        }
        if partly > 0 && !strewn {
            let fix = refit(geom, g, look.aspect(i)).map(|(x, y, size)| Fix::new("Make it fit", Change::Place { layer: l.id, x, y, size }));
            self.add(note("cut_off", Severity::Info, format!("{name} is cut off by the edge"), "Make it smaller or move it inwards.", fix));
        }
        if let Some(n) = better_count(&g.arrangement) {
            let title = format!("{} do not divide evenly here", g.arrangement.count);
            let detail = format!("{name} would be balanced with {n}.");
            self.add(note("count", Severity::Info, title, &detail, Some(Fix::new(&format!("Use {n}"), Change::Count { layer: l.id, count: n }))));
        }
        if !self.flag || !path.is_empty() {
            return;
        }
        let copy = look.copy_size(i).unwrap_or(1.0);
        if copy < 0.06 && !strewn {
            let k = (0.1 / copy.max(0.005)).min(6.0);
            let change = if g.arrangement.kind == "single" { Change::Scale { layer: l.id, by: k } } else { Change::Item { layer: l.id, by: k.min(1.6) } };
            self.add(note("small", Severity::Info, format!("{name} is too small for a flag"), "From a distance it will be a dot. Make it larger or leave it out.", Some(Fix::new("Make it larger", change))));
        }
        let group = charges::get(&g.charge).map_or("", |c| c.group.as_str());
        if g.transform.flip_x && g.arrangement.kind == "single" && LIVING.contains(&group) {
            self.add(note("facing", Severity::Info, format!("{name} faces away from the pole"), "On a flag, beasts and birds look towards the pole.", Some(Fix::new("Turn it round", Change::Turn { layer: l.id }))));
        }
    }

    fn text(&mut self, t: &TextItem, l: &Layer, path: &[CoatStep]) {
        let note = |rule, severity, title: String, detail: String, fix| Note { rule, severity, title, detail, fix, layer: Some(l.id), path };
        if t.text.trim().is_empty() {
            self.add(note("empty_text", Severity::Warning, "A text layer is empty".into(), "Type something, or delete it.".into(), Some(Fix::new("Delete it", Change::Delete { layer: l.id }))));
            return;
        }
        if let Some((title, chars)) = lost_letters(&t.text, &t.font) {
            let fix = Some(Fix::new("Take it out", Change::Without { layer: l.id, chars }));
            self.add(note("glyphs", Severity::Warning, title, NO_DRAWING.into(), fix));
        }
        if self.flag && path.is_empty() {
            self.add(note("text_on_flag", Severity::Info, "There is lettering on this flag".into(), "A flag should be known without reading it. Consider a symbol instead.".into(),
                Some(Fix::new("Remove the text", Change::Delete { layer: l.id }))));
        }
    }

    fn alignment(&mut self, geom: &crate::Geom, l: &Layer, path: &[CoatStep]) {
        let single = match &l.kind {
            LayerKind::Charges(g) => g.arrangement.kind == "single",
            _ => true,
        };
        let Some(t) = l.transform().filter(|t| single && t.size > 0.08) else { return };
        let note = |rule, title: String, detail: &str, fix| Note { rule, severity: Severity::Info, title, detail: detail.into(), fix, layer: Some(l.id), path };
        let (cx, cy) = fraction(geom, geom.center);
        let near = |v: f64, c: f64| (0.0015..0.022).contains(&(v - c).abs());
        let (sideways, up) = (near(t.x, cx), near(t.y, cy) && (cy - 0.5).abs() < 1e-3);
        if sideways || up {
            let (x, y) = (if sideways { cx } else { t.x }, if up { cy } else { t.y });
            self.add(note("off_centre", format!("{} is off centre by a hair", label(l)), "Centre it, or move it clearly aside.",
                Some(Fix::new("Centre it", Change::Place { layer: l.id, x, y, size: t.size }))));
        }
        let turn = (t.rotate + 45.0).rem_euclid(90.0) - 45.0;
        if (0.05..2.6).contains(&turn.abs()) {
            self.add(note("tilted", format!("{} is slightly tilted", label(l)), "Set it straight, or turn it further.", Some(Fix::new("Straighten", Change::Turned { layer: l.id, degrees: t.rotate - turn }))));
        }
    }

    /// Checks that concern the design as a whole.
    fn whole(&mut self) {
        for (is_motto, m) in [(true, &self.doc.achievement.motto), (false, &self.doc.achievement.slogan)] {
            let Some(m) = m else { continue };
            let what = if is_motto { "The motto" } else { "The war cry" };
            let note = |rule, title: String, detail: &str, fix| Note { rule, severity: Severity::Info, title, detail: detail.into(), fix, layer: None, path: &[] };
            if m.text.trim().is_empty() {
                self.add(note("empty_text", format!("{what} is empty"), "Write something on the scroll, or take it away.", Some(Fix::new("Remove the scroll", Change::NoScroll { motto: is_motto }))));
            } else if let Some((title, chars)) = lost_letters(&m.text, &m.font) {
                let fix = Some(Fix::new("Take it out", Change::ScrollWithout { motto: is_motto, chars }));
                self.add(note("glyphs", title, NO_DRAWING, fix));
            }
        }
        if self.flag {
            let n = colours(self.doc).len();
            if n > 4 {
                self.add(Note {
                    rule: "many_colours",
                    severity: if n > 6 { Severity::Warning } else { Severity::Info },
                    title: format!("{n} colours are a lot for a flag"),
                    detail: "Try to say the same with two, three or at most four.".into(),
                    fix: None,
                    layer: None,
                    path: &[],
                });
            }
        }
    }
}

/// Things that custom allows to be of the same class as the field: marks of cadency, borders and
/// chiefs "cousu".
const EXCUSED: &[&str] = &["chief", "chief_enarched", "chief_triangular", "bordure", "canton", "canton_sinister", "label", "baton", "baton_sinister", "ribbon",
    "mount", "trimount", "hills", "mountains", "water", "waves", "base", "base_arched", "orle", "tressure"];

const LIVING: &[&str] = &["Lions", "Beasts", "Birds", "Mythical", "Heads and limbs", "People"];

fn solid(f: &Fill) -> Option<Ink> {
    match f {
        Fill::Solid { ink } => Some(*ink),
        // Furs and patterns count as both light and dark.
        _ => None,
    }
}

/// Ink a layer is judged by and the ink of its contrasting edge; `None` when the rule does not
/// apply to it.
fn main_inks(l: &Layer) -> Option<(Ink, Option<Ink>)> {
    let edge = |s: &Stroke| (s.width > 0.004).then_some(s.ink);
    match &l.kind {
        LayerKind::Ordinary(o) if !o.counterchanged => Some((solid(&o.fill)?, edge(&o.edge))),
        LayerKind::Charges(g) if !g.counterchanged && !g.proper && !g.charge.starts_with("custom:") => Some((solid(&g.fill)?, edge(&g.outline))),
        LayerKind::Text(t) => Some((t.ink, edge(&t.outline))),
        LayerKind::Drawing(d) => match &d.fill {
            Some(f) => Some((solid(f)?, edge(&d.stroke))),
            None => Some((d.stroke.ink, None)),
        },
        _ => None,
    }
}

/// Distinct colours the coat is painted with.
fn colours(doc: &Document) -> Vec<Rgb> {
    let mut v: Vec<Rgb> = vec![];
    let mut add = |i: Ink| {
        let c = doc.palette.resolve(i);
        if !v.contains(&c) {
            v.push(c);
        }
    };
    doc.coat.visit(&mut |c| {
        c.parts.iter().filter(|p| p.coat.is_none()).flat_map(|p| p.fill.inks()).for_each(&mut add);
        for l in c.layers.iter().filter(|l| l.visible) {
            match &l.kind {
                LayerKind::Ordinary(o) if !o.counterchanged => o.fill.inks().into_iter().for_each(&mut add),
                LayerKind::Charges(g) if !g.counterchanged && !g.proper => g.fill.inks().into_iter().for_each(&mut add),
                LayerKind::Text(t) => add(t.ink),
                LayerKind::Drawing(d) => d.fill.iter().flat_map(|f| f.inks()).for_each(&mut add),
                _ => {}
            }
        }
    });
    v
}

/// The nearest number of copies with which an arrangement is balanced, if this one is not.
fn better_count(a: &Arrangement) -> Option<u32> {
    let n = a.count;
    let ok = |n: u32| match a.kind.as_str() {
        "respectant" | "addorsed" | "flanking" | "column_pairs" => n >= 2 && n % 2 == 0,
        "in_cross" | "in_saltire" => n == 2 || n == 3 || n >= 4 && n % 4 <= 1,
        "in_pall" => n >= 3 && n % 3 <= 1,
        "corners" => n == 4 || n == 2,
        "circle" | "sunburst" => n >= 3,
        "in_chevron" | "in_chevron_inverted" => n >= 3,
        "triangle" => (1..15).any(|k| k * (k + 1) / 2 == n) && n >= 3 || n > 120,
        _ => true,
    };
    if n > 60 || ok(n) {
        return None;
    }
    (1..8).flat_map(|d| [n + d, n.saturating_sub(d)]).find(|n| *n > 0 && ok(*n))
}

const NO_DRAWING: &str = "It leaves a gap in the text. The signs in the Text panel can take its place.";

/// Characters that no font has, with a headline about them.
fn lost_letters(s: &str, font: &str) -> Option<(String, Vec<char>)> {
    if font.starts_with("custom:") {
        return None;
    }
    let lost = text::missing(s, font);
    if lost.is_empty() {
        return None;
    }
    let list: String = lost.iter().take(6).map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
    Some((format!("There is no drawing of {list}"), lost))
}

/// Place and size at which a group fits the field, staying where it is if possible.
fn refit(geom: &crate::Geom, g: &ChargeGroup, aspect: f64) -> Option<(f64, f64, f64)> {
    let t = &g.transform;
    let room = Room::field(geom);
    if g.arrangement.kind == "single" {
        let h = half(aspect, t.stretch.clamp(0.1, 10.0));
        let here = room.fits(geom.at(t.x, t.y), h) / geom.unit;
        if here > t.size * 0.55 {
            return Some((t.x, t.y, here.min(t.size)));
        }
        let (x, y, size) = room.best(geom, h, false);
        return (size > 0.0).then_some((x, y, size.min(t.size)));
    }
    let (x, y) = fraction(geom, geom.center);
    Some((x, y, t.size.min(1.0) * 0.8))
}

fn is_metal(i: Ink) -> bool {
    matches!(i, Ink::T(t) if t.class() == crate::color::TinctureClass::Metal)
}

/// "gold", "red", or the code of a custom colour.
pub fn plain(i: Ink) -> String {
    match i {
        Ink::T(t) => t.plain().into(),
        Ink::Custom(c) => c.css(),
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

fn label(l: &Layer) -> String {
    if !l.name.is_empty() {
        return l.name.clone();
    }
    match &l.kind {
        LayerKind::Ordinary(o) => util::find(crate::ordinaries::ALL, &o.kind).map_or("Ordinary", |i| i.name).into(),
        LayerKind::Charges(g) => charges::get(&g.charge).map_or("Charge", |c| &c.name).into(),
        LayerKind::Text(t) => {
            let line: String = t.text.lines().next().unwrap_or_default().chars().take(18).collect();
            format!("“{line}”")
        }
        LayerKind::Inset(_) => "Inset".into(),
        LayerKind::Drawing(_) => "Drawing".into(),
    }
}

#[cfg(test)]
mod tests;
