//! Invented designs.
//!
//! A design is chosen the way a herald would: a theme sets the vocabulary ([`themes`]), a livery
//! of two or three colours is picked ([`tint`]), a principal charge and a companion that go
//! together, then one of the hand-written layouts ([`schemes`]), which finds the room for
//! everything ([`fit`]). [`vary`] and [`recolour`] rework an existing design by the same rules.

mod around;
pub(crate) mod fit;
mod maker;
mod schemes;
mod themes;
mod tint;
mod vary;
mod words;

use crate::color::{Ink, Palette};
use crate::lint;
use crate::model::*;
use crate::util::{find, Info, Rng};
use crate::{arrange, charges, palettes, shapes, style};
use maker::Maker;
use schemes::{Needs, Scheme};
use std::sync::OnceLock;
use themes::{phrases, pick, Mood, Realm, Theme};

pub use themes::INFOS as THEMES;
pub use themes::MOOD_INFOS as MOODS;
pub use vary::{recolour, vary};

/// What to generate. Everything left empty is chosen at random.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Recipe {
    /// Theme id; empty = any.
    pub theme: String,
    /// 0 = as simple as possible, 1 = very busy.
    pub complexity: f64,
    /// Follow the rule of tincture.
    pub strict: bool,
    /// Add helm, crest, supporters…
    pub achievement: bool,
    /// Colours to use: "blue and gold".
    pub colours: Vec<Ink>,
    /// Principal charge: "with a lion".
    pub charge: String,
    /// Shape id, or a group of shapes in lower case ("flags"): "on a flag".
    pub shape: String,
    /// Rendering style id.
    pub style: String,
    /// Mood id from [`MOODS`].
    pub mood: String,
}

/// One line about a theme, for pickers.
pub fn about(theme: &str) -> &'static str {
    themes::ALL.iter().find(|t| t.info.id == theme).map_or("", |t| t.about)
}

/// Tries before the best attempt so far is accepted.
const TRIES: u64 = 6;

/// Makes a design. The same recipe and seed always give the same one.
pub fn generate(recipe: &Recipe, seed: u64) -> Document {
    let mut best: Option<(usize, Document)> = None;
    for attempt in 0..TRIES {
        let mut doc = attempt_at(recipe, seed ^ attempt.wrapping_mul(0xa076_1d64_78bd_642f));
        doc.assign_ids();
        let faults = lint::check(&doc).iter().filter(|f| f.severity == lint::Severity::Warning && (recipe.strict || f.rule != "tincture")).count();
        let faults = faults + specks(&doc);
        if faults == 0 {
            return doc;
        }
        if best.as_ref().is_none_or(|b| faults < b.0) {
            best = Some((faults, doc));
        }
    }
    best.map(|b| b.1).unwrap_or_default()
}

/// How many groups of charges are too small to be told apart.
fn specks(doc: &Document) -> usize {
    let geom = shapes::geom(&doc.shape);
    let small = |l: &&Layer| {
        let LayerKind::Charges(g) = &l.kind else { return false };
        let aspect = charges::aspect(doc, &g.charge, &g.params);
        let size = arrange::places(&g.arrangement, &g.transform, &geom, aspect).first().map_or(1.0, |p| p.size / geom.unit);
        // Side of a square of the same area. A spear is all shaft and needs more of it than a star.
        let slim = aspect.min(1.0 / aspect);
        g.arrangement.kind != "semy" && size * slim.sqrt() < if slim < 0.4 { 0.18 } else { 0.07 }
    };
    doc.coat.layers.iter().filter(small).count()
}

fn all_palettes() -> &'static [Palette] {
    static ALL: OnceLock<Vec<Palette>> = OnceLock::new();
    ALL.get_or_init(palettes::all)
}

fn palette(name: &str) -> Palette {
    let all = all_palettes();
    all.iter().find(|p| p.name == name).unwrap_or(&all[0]).clone()
}

/// Styles that show everything in one or two colours of their own.
const TONELESS: &[&str] = &[
    "monochrome", "line_drawing", "engraving", "tinted_engraving", "woodcut", "etching", "rubber_stamp", "gold", "silver", "steel", "bronze", "wax_seal",
    "stone", "wood", "leather", "delft", "cameo", "ink_wash", "pencil", "chalk", "charcoal", "blueprint", "hologram", "stealth", "risograph", "neon",
];

/// Whether [`Recipe::complexity`] can change anything: a theme with one way to compose a design has
/// nothing to choose from.
pub fn takes_richness(recipe: &Recipe) -> bool {
    let theme = themes::ALL.iter().find(|t| t.info.id == recipe.theme);
    // Another shape can bring other ways with it.
    let foreign = |t: &themes::Theme| !recipe.shape.is_empty() && realm_of(&recipe.shape) != t.realm;
    recipe.achievement || !recipe.mood.is_empty() || theme.is_none_or(|t| themes::words(t.schemes).len() > 1 || foreign(t))
}

/// Whether [`Recipe::achievement`] can add anything: some themes put nothing round their arms, except
/// the pole of a flag or banner.
pub fn takes_achievement(recipe: &Recipe) -> bool {
    let theme = themes::ALL.iter().find(|t| t.info.id == recipe.theme);
    let bare = |t: &themes::Theme| {
        let r = &t.regalia;
        t.realm != Realm::Arms && [r.crowns, r.supporters, r.wreaths, r.behind, r.collars, r.pavilions, r.scrolls].iter().all(|l| l.is_empty())
    };
    matches!(group_of(&recipe.shape), "Flags" | "Banners") || !theme.is_some_and(bare)
}

fn realm_of(shape: &str) -> Realm {
    match group_of(shape) {
        "Flags" => Realm::Flag,
        "Shields" | "Banners" => Realm::Arms,
        _ => Realm::Badge,
    }
}

fn attempt_at(recipe: &Recipe, seed: u64) -> Document {
    let mut rng = Rng::new(seed);
    let theme = themes::ALL.iter().find(|t| t.info.id == recipe.theme).unwrap_or_else(|| rng.pick(themes::ALL));
    let mood = themes::MOODS.iter().find(|m| m.info.id == recipe.mood);
    let complexity = if recipe.complexity.is_finite() { recipe.complexity.clamp(0.0, 1.0) } else { 0.5 };

    let palette = palette(leaning(&mut rng, phrases(theme.palettes), mood.map(|m| phrases(m.palettes))));
    let ink = tint::livery(&mut rng, theme, mood, &palette, recipe.strict, &recipe.colours);
    let shape = shape(&mut rng, theme, &recipe.shape);
    let style = style_for(&mut rng, theme, mood, recipe);

    let main = principal(&mut rng, theme, mood, &recipe.charge);
    let small = maker::choose_small(&mut rng, theme.small, &main);
    let plain = words::plain_name(&main);
    let colour = match ink.figure {
        Ink::T(t) => t.plain(),
        Ink::Custom(_) => "old",
    };
    let name = words::name(&mut rng, theme.naming, &words::Subject { charge: &plain, colour });
    let font = pick(&mut rng, theme.fonts).unwrap_or("cinzel").to_string();
    let lines = leaning_words(themes::words(theme.lines), mood.map(|m| themes::words(m.lines)));

    let furs = theme.realm == Realm::Arms && recipe.colours.is_empty();
    let wanted = charges::get(&recipe.charge).is_some();
    let mut m = Maker { rng, theme, complexity, ink, main, small, wanted, name, font, lines, furs };
    let geom = shapes::geom(&shape);
    let scheme = scheme_for(&mut m, &shape, recipe);
    let mut coat = scheme.build(&mut m, &geom);
    if wanted && !shows(&coat, &m.main) {
        // The layout found no room for the charge that was asked for.
        coat = schemes::simple(&mut m, &geom);
    }
    if !recipe.strict && theme.naming != themes::Naming::Mon && m.rng.chance(0.3) {
        embolden(&mut m, &mut coat, &palette);
    }

    let mut doc = Document { name: m.name.full.clone(), shape, coat, style, palette, ..Default::default() };
    if scheme.id == "roped" && doc.style.frame == "auto" {
        doc.style.frame = "rope".into();
    }
    doc.background.margin = 0.03;
    if recipe.achievement {
        let topics: Vec<&str> = mood.map_or("", |m| m.mottoes).split_whitespace().collect();
        let shape = doc.shape.clone();
        let (a, motto) = around::dress(&mut m, &shape, &topics);
        doc.achievement = a;
        if let Some(meaning) = motto.as_ref().and_then(|w| w.meaning) {
            doc.notes = format!("Motto: {} ({meaning}).", motto.as_ref().map_or("", |w| &w.text));
        }
    }
    doc
}

fn shows(coat: &Coat, charge: &str) -> bool {
    let mut found = false;
    coat.visit(&mut |c| found |= c.layers.iter().any(|l| matches!(&l.kind, LayerKind::Charges(g) if g.charge == charge)));
    found
}

/// A pick from the theme's list, bent towards the mood's.
fn leaning(rng: &mut Rng, own: Vec<(f64, &'static str)>, mood: Option<Vec<(f64, &'static str)>>) -> &'static str {
    let v = leaning_words(own, mood);
    if v.is_empty() { "" } else { rng.weighted(&v) }
}

/// Where theme and mood agree, that; otherwise a mix of both.
fn leaning_words(own: Vec<(f64, &'static str)>, mood: Option<Vec<(f64, &'static str)>>) -> Vec<(f64, &'static str)> {
    let Some(mood) = mood.filter(|m| !m.is_empty()) else { return own };
    let shared: Vec<_> = own.iter().filter(|w| mood.iter().any(|m| m.1 == w.1)).copied().collect();
    let total: f64 = own.iter().map(|w| w.0).sum::<f64>().max(1.0);
    let of_mood: f64 = mood.iter().map(|w| w.0).sum::<f64>().max(1.0);
    let mut v: Vec<_> = shared.iter().map(|w| (w.0 * 3.0, w.1)).collect();
    v.extend(mood.into_iter().map(|(w, s)| (w * total / of_mood, s)));
    v
}

fn principal(rng: &mut Rng, theme: &Theme, mood: Option<&Mood>, locked: &str) -> String {
    if charges::get(locked).is_some() {
        return locked.into();
    }
    let own = themes::words(theme.charges);
    let Some(mood) = mood else { return rng.weighted(&own).to_string() };
    let groups: Vec<&str> = mood.groups.split(',').map(str::trim).collect();
    let liked = themes::words(mood.charges);
    let fits = |id: &str| liked.iter().any(|l| l.1 == id) || charges::get(id).is_some_and(|c| groups.contains(&c.group.as_str()));
    let shared: Vec<_> = own.iter().filter(|w| fits(w.1)).copied().collect();
    if !shared.is_empty() && rng.chance(0.8) {
        return rng.weighted(&shared).to_string();
    }
    rng.weighted(&liked).to_string()
}

fn group_of(shape: &str) -> &'static str {
    find(shapes::ALL, shape).map_or("", |i| i.group)
}

fn shape(rng: &mut Rng, theme: &Theme, locked: &str) -> Shape {
    let kind = if let Some(i) = find(shapes::ALL, locked) {
        i.id
    } else {
        let own = themes::words(theme.shapes);
        let inside: Vec<_> = own.iter().filter(|w| group_of(w.1).eq_ignore_ascii_case(locked)).copied().collect();
        if locked.is_empty() {
            rng.weighted(&own)
        } else if !inside.is_empty() {
            rng.weighted(&inside)
        } else {
            usual_shape(rng, locked)
        }
    };
    let mut s = Shape::of(kind);
    if kind == "flag" {
        s.ratio = if theme.info.id == "nordic" { *rng.pick(&[1.375, 1.4, 1.6]) } else { *rng.weighted(&[(5.0, 1.5), (2.0, 5.0 / 3.0), (2.0, 2.0), (1.0, 4.0 / 3.0)]) };
    }
    s
}

/// Shapes for a group the theme itself has none of.
fn usual_shape(rng: &mut Rng, group: &str) -> &'static str {
    let list = match group {
        "shields" => "heater*4 french_modern*2 swiss*2 gothic renaissance",
        "flags" => "flag*8 swallowtail burgee pennant",
        "banners" => "banner*2 banner_pointed*2 banner_swallowtail gonfalon banner_ogee",
        _ => "",
    };
    pick(rng, list).unwrap_or_else(|| {
        let v: Vec<&Info> = shapes::ALL.iter().filter(|i| i.group.eq_ignore_ascii_case(group)).collect();
        if v.is_empty() { "heater" } else { rng.pick(&v).id }
    })
}

fn style_for(rng: &mut Rng, theme: &Theme, mood: Option<&Mood>, recipe: &Recipe) -> Style {
    let kind = if find(style::ALL, &recipe.style).is_some() {
        recipe.style.clone()
    } else {
        let mut v = leaning_words(themes::words(theme.styles), mood.map(|m| themes::words(m.styles)));
        if !recipe.colours.is_empty() {
            // Colours that were asked for have to be seen.
            v.retain(|s| !TONELESS.contains(&s.1));
        }
        if v.is_empty() { "armorial".into() } else { rng.weighted(&v).to_string() }
    };
    Style { kind, seed: 1 + rng.below(1000) as u32, ..Default::default() }
}

fn scheme_for(m: &mut Maker, shape: &Shape, recipe: &Recipe) -> &'static Scheme {
    let foreign = !themes::words(m.theme.shapes).iter().any(|w| w.1 == shape.kind);
    let own_realm = realm_of(&shape.kind);
    let list = if foreign && own_realm != m.theme.realm { themes::usual_schemes(own_realm) } else { m.theme.schemes };
    let geom = shapes::geom(shape);
    let (round, even, head) = (schemes::is_round(&geom), schemes::is_even(&geom), schemes::has_head(&geom));
    let fits = |s: &Scheme| match s.needs {
        Needs::Charge => true,
        Needs::Bare => recipe.charge.is_empty(),
        Needs::Round => round,
        Needs::Disc => round && schemes::is_disc(&geom),
        Needs::Even => even,
        Needs::Head => head,
    };
    let mut v: Vec<(f64, &'static Scheme)> = themes::words(list)
        .into_iter()
        .filter_map(|(w, id)| schemes::get(id).map(|s| (w, s)))
        .filter(|(_, s)| fits(s))
        .map(|(w, s)| (w * (0.02 + (-((s.rich - m.complexity) / 0.24).powi(2)).exp()), s))
        .collect();
    if v.is_empty() {
        v = ["lone", "iconic", "insignia"].iter().filter_map(|id| schemes::get(id)).map(|s| (1.0, s)).collect();
    }
    *m.rng.weighted(&v)
}

/// Breaks the rule of tincture on purpose, the way modern badges do: a charge in a colour like
/// the field's, held apart from it by a pale edge.
fn embolden(m: &mut Maker, coat: &mut Coat, p: &Palette) {
    use crate::color::Tincture::*;
    let pale = m.ink.figure;
    let Some(l) = coat.layers.iter_mut().rev().find(|l| matches!(&l.kind, LayerKind::Charges(g) if g.arrangement.kind == "single" && g.transform.size > 0.45)) else { return };
    let LayerKind::Charges(g) = &mut l.kind else { return };
    if g.counterchanged || g.fill.main_ink() != pale || p.resolve(pale).luminance() < 0.3 {
        return;
    }
    let ink = [Gules, Azure, Vert, Purpure, Orange, Teal].map(Ink::T);
    let v: Vec<Ink> = ink.into_iter().filter(|i| *i != m.ink.field && *i != m.ink.other && lint::clash(p, *i, pale).is_none()).collect();
    if !v.is_empty() {
        g.fill = (*m.rng.pick(&v)).into();
        g.outline = Stroke { ink: pale, width: 0.022 };
    }
}

#[cfg(test)]
mod tests;
