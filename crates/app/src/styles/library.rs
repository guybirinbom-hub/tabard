//! Looks and palettes the user has saved, favourite styles, and everything about them that needs
//! no interface: importing, exporting, colour lists, clashes, surprises.

use crate::merge::lists;
use serde::{Deserialize, Serialize};
use tabard_core::color::TinctureClass;
use tabard_core::{palettes, style, util, Document, Palette, Rgb, Rng, Style, Tincture};

const MAX_ENTRIES: usize = 400;
const MAX_NAME: usize = 60;

/// Everything that decides how a design is drawn, but not what it shows.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub name: String,
    pub style: Style,
    /// `None` leaves the colours of the design alone.
    pub palette: Option<Palette>,
}

impl Look {
    pub fn of(doc: &Document, name: &str) -> Look {
        Look { name: name.into(), style: doc.style.clone(), palette: Some(doc.palette.clone()) }
    }

    /// The design's own look with another style.
    pub fn with_kind(doc: &Document, id: &str) -> Look {
        let style = Style { kind: id.into(), ..doc.style.clone() };
        Look { name: style_name(id).into(), style, palette: None }
    }

    pub fn apply(&self, doc: &mut Document) {
        doc.style = self.style.clone();
        if let Some(p) = &self.palette {
            doc.palette = p.clone();
        }
    }

    /// The design looks like this already.
    pub fn is_of(&self, doc: &Document) -> bool {
        self.style == doc.style && self.palette.as_ref().is_none_or(|p| p.colors == doc.palette.colors)
    }

    pub fn applied(&self, doc: &Document) -> Document {
        let mut d = doc.clone();
        self.apply(&mut d);
        d
    }
}

pub fn style_name(id: &str) -> &'static str {
    util::find(style::ALL, id).unwrap_or(&style::ALL[0]).name
}

/// The style `step` places further on in the list, going around at the ends.
pub fn neighbour(id: &str, step: i32) -> &'static str {
    let at = style::ALL.iter().position(|i| i.id == id).unwrap_or(0) as i32;
    style::ALL[(at + step).rem_euclid(style::ALL.len() as i32) as usize].id
}

/// A look nobody asked for: always another style, sometimes other light, surface and colours.
pub fn surprise(doc: &Document, seed: u64) -> Look {
    let mut rng = Rng::new(seed);
    let mut look = Look::with_kind(doc, &doc.style.kind);
    while look.style.kind == doc.style.kind {
        look.style.kind = rng.pick(style::ALL).id.into();
    }
    let s = &mut look.style;
    s.amount = rng.range(0.3, 0.85);
    s.seed = rng.below(10_000) as u32;
    s.frame = Style::default().frame;
    let pick = |rng: &mut Rng, odds: f64, ids: &[&str]| if rng.chance(odds) { rng.pick(ids).to_string() } else { "none".into() };
    s.shading = pick(&mut rng, 0.3, &["fall", "sheen", "sidelight", "curved", "candle", "vignette"]);
    s.shading_amount = rng.range(0.3, 0.6);
    s.texture = pick(&mut rng, 0.2, &["paper", "linen"]);
    s.texture_amount = rng.range(0.2, 0.45);
    if rng.chance(0.4) {
        look.palette = Some(rng.pick(&palettes::all()).clone());
    }
    look.name = style_name(&look.style.kind).into();
    look
}

/// Kept in the app's own storage, and passed on in files.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub favourites: Vec<String>,
    pub looks: Vec<Look>,
    pub palettes: Vec<Palette>,
}

/// Key under which a design file carries looks and palettes along. Older files hold all the user had.
const ATTACHED: &str = "library";

impl Library {
    pub fn from_json(s: &str) -> Library {
        serde_json::from_str(s).unwrap_or_default()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn is_favourite(&self, id: &str) -> bool {
        self.favourites.iter().any(|f| f == id)
    }

    pub fn toggle_favourite(&mut self, id: &str) {
        if self.is_favourite(id) {
            self.favourites.retain(|f| f != id);
        } else {
            self.favourites.push(id.into());
        }
    }

    /// Adds a look unless the same one is there already. Names stay unique.
    pub fn add_look(&mut self, mut look: Look) -> bool {
        if self.looks.len() >= MAX_ENTRIES || self.looks.iter().any(|l| (&l.style, &l.palette) == (&look.style, &look.palette)) {
            return false;
        }
        look.name = free_name(&look.name, "My look", |n| self.looks.iter().any(|l| l.name == n));
        self.looks.push(look);
        true
    }

    pub fn add_palette(&mut self, mut p: Palette) -> bool {
        if self.palettes.len() >= MAX_ENTRIES || self.palettes.iter().any(|q| q.colors == p.colors) {
            return false;
        }
        p.name = free_name(&p.name, "My palette", |n| self.palettes.iter().any(|q| q.name == n));
        self.palettes.push(p);
        true
    }

    /// Takes in what another window has stored since `base` was.
    pub fn take_in(&mut self, base: &Library, theirs: &Library) {
        self.favourites = lists(&base.favourites, &self.favourites, &theirs.favourites, |id| id);
        let looks = lists(&base.looks, &self.looks, &theirs.looks, |l| &l.name);
        let palettes = lists(&base.palettes, &self.palettes, &theirs.palettes, |p| &p.name);
        let (old_looks, old_palettes) = (std::mem::replace(&mut self.looks, looks), std::mem::replace(&mut self.palettes, palettes));
        // If both have changed the same one, or used the same name, theirs comes under another name.
        for l in theirs.looks.iter().filter(|l| !base.looks.contains(l) && old_looks.iter().any(|o| o.name == l.name)) {
            self.add_look(l.clone());
        }
        for p in theirs.palettes.iter().filter(|p| !base.palettes.contains(p) && old_palettes.iter().any(|o| o.name == p.name)) {
            self.add_palette(p.clone());
        }
    }

    /// Reads looks from a file of looks or from a design, whose own look is then taken over.
    /// Says how many looks and palettes were new.
    pub fn import(&mut self, text: &str) -> Result<(usize, usize), String> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(|_| "it holds no looks.".to_string())?;
        let mut added = self.merge(v.get(ATTACHED).unwrap_or(&v))?;
        if v.get("coat").is_some() {
            let doc = Document::from_json(text)?;
            added.0 += self.add_look(Look::of(&doc, &doc.name)) as usize;
        } else if v.get("looks").is_none() && v.get("palettes").is_none() {
            return Err("it holds no looks.".into());
        }
        Ok(added)
    }

    fn merge(&mut self, v: &serde_json::Value) -> Result<(usize, usize), String> {
        let other: Library = serde_json::from_value(v.clone()).map_err(|_| "its looks are damaged.".to_string())?;
        let looks = other.looks.into_iter().filter(|l| self.add_look(l.clone())).count();
        let palettes = other.palettes.into_iter().filter(|p| self.add_palette(p.clone())).count();
        Ok((looks, palettes))
    }

    /// The design as a file that carries those of the user's looks and palettes along that it uses.
    pub fn attach(&self, doc: &Document) -> String {
        let json = doc.to_json();
        let looks = self.looks.iter().filter(|l| l.is_of(doc)).cloned().collect();
        let palettes = self.palettes.iter().filter(|p| p.colors == doc.palette.colors).cloned().collect();
        let along = Library { favourites: vec![], looks, palettes };
        if along.looks.is_empty() && along.palettes.is_empty() {
            return json;
        }
        let (Ok(mut v), Ok(along)) = (serde_json::from_str::<serde_json::Value>(&json), serde_json::to_value(along)) else { return json };
        v[ATTACHED] = along;
        serde_json::to_string_pretty(&v).unwrap_or(json)
    }

    /// Takes over what [`Library::attach`] put into a design file.
    pub fn detach(&mut self, text: &str) -> usize {
        let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        let (looks, palettes) = v.get(ATTACHED).and_then(|a| self.merge(a).ok()).unwrap_or_default();
        looks + palettes
    }
}

fn free_name(wish: &str, fallback: &str, taken: impl Fn(&str) -> bool) -> String {
    let wish: String = wish.trim().chars().take(MAX_NAME).collect();
    let wish = if wish.is_empty() { fallback.to_string() } else { wish };
    if !taken(&wish) {
        return wish;
    }
    (2..).map(|i| format!("{wish} {i}")).find(|n| !taken(n)).expect("endless")
}

// ---- Colours ----

/// Tinctures that occur in the design itself, in the usual order.
pub fn used_tinctures(doc: &Document) -> Vec<Tincture> {
    let text = serde_json::to_string(&(&doc.coat, &doc.achievement, &doc.background)).unwrap_or_default();
    Tincture::ALL.iter().copied().filter(|t| text.contains(&format!("\"{}\"", t.id()))).collect()
}

/// One line per tincture, readable for people and for [`parse_colors`].
pub fn palette_text(p: &Palette) -> String {
    Tincture::ALL.iter().map(|&t| format!("{} {}\n", t.name(), p.get(t).css())).collect()
}

/// Finds colours in any text: `Gules #a01020`, `red: a01020`, a bare list, a palette link.
pub fn parse_colors(text: &str) -> Vec<(Option<Tincture>, Rgb)> {
    let mut found = vec![];
    for line in text.lines() {
        let mut name = None;
        for word in line.split(|c: char| !(c.is_alphanumeric() || c == '#')).filter(|w| !w.is_empty()) {
            let hex = word.trim_start_matches('#');
            let is_hex = hex.chars().all(|c| c.is_ascii_hexdigit()) && (hex.len() == 6 || (hex.len() == 3 && word.starts_with('#')));
            if let Some(c) = is_hex.then(|| Rgb::parse(&format!("#{hex}"))).flatten() {
                found.push((name.take(), c));
            } else {
                name = tincture_named(word).or(name);
            }
        }
        if found.len() >= 64 {
            break;
        }
    }
    found
}

fn tincture_named(word: &str) -> Option<Tincture> {
    let w = word.to_lowercase();
    Tincture::ALL.iter().copied().find(|t| w == t.id() || w == t.name().to_lowercase() || w == t.plain())
}

/// The seven tinctures of the old books, which nearly every design is made of.
pub const MAIN: [Tincture; 7] =
    [Tincture::Or, Tincture::Argent, Tincture::Gules, Tincture::Azure, Tincture::Vert, Tincture::Purpure, Tincture::Sable];

/// Turns a list of colours into a palette. Colours without a name go to the tincture they resemble
/// most, the main ones first; tinctures without a colour keep that of `base`.
pub fn palette_from(name: &str, colors: &[(Option<Tincture>, Rgb)], base: &Palette) -> Palette {
    let mut p = Palette { name: name.into(), colors: base.colors.clone() };
    let mut open: Vec<Tincture> = Tincture::ALL.to_vec();
    let mut loose = vec![];
    for &(t, c) in colors {
        match t {
            Some(t) => {
                p.set(t, c);
                open.retain(|o| *o != t);
            }
            None => loose.push(c),
        }
    }
    for main in [true, false] {
        let mut slots: Vec<Tincture> = open.iter().copied().filter(|t| MAIN.contains(t) == main).collect();
        // The closest match of all is settled first.
        while let Some((i, j)) = closest(&loose, &slots) {
            p.set(slots.remove(j), loose.remove(i));
        }
    }
    p
}

fn closest(colors: &[Rgb], slots: &[Tincture]) -> Option<(usize, usize)> {
    let pairs = (0..colors.len()).flat_map(|i| (0..slots.len()).map(move |j| (i, j)));
    pairs.min_by(|a, b| {
        let far = |&(i, j): &(usize, usize)| distance(colors[i], slots[j].default_rgb());
        far(a).total_cmp(&far(b))
    })
}

/// How different two colours look, 0 to about 760.
fn distance(a: Rgb, b: Rgb) -> f64 {
    let d = |x: u8, y: u8| x as f64 - y as f64;
    let red = (a.0 as f64 + b.0 as f64) / 2.0;
    let (r, g, b) = (d(a.0, b.0), d(a.1, b.1), d(a.2, b.2));
    ((2.0 + red / 256.0) * r * r + 4.0 * g * g + (2.0 + (255.0 - red) / 256.0) * b * b).sqrt()
}

/// A metal and a colour that are too much alike to be told apart from afar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Clash {
    pub metal: Tincture,
    pub colour: Tincture,
    pub contrast: f64,
}

/// Below this contrast ratio a charge no longer stands out from its field.
pub const LEAST_CONTRAST: f64 = 2.2;

pub fn clashes(p: &Palette, among: &[Tincture]) -> Vec<Clash> {
    let of = |metals: bool| among.iter().copied().filter(move |t| (t.class() == TinctureClass::Metal) == metals);
    let mut found: Vec<Clash> = of(true)
        .flat_map(|metal| of(false).map(move |colour| Clash { metal, colour, contrast: p.get(metal).contrast(p.get(colour)) }))
        .filter(|c| c.colour.class() != TinctureClass::Rare && c.contrast < LEAST_CONTRAST)
        .collect();
    found.sort_by(|a, b| a.contrast.total_cmp(&b.contrast));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::Coat;

    fn doc() -> Document {
        Document::new("Test", "heater", Coat::plain("gules"))
    }

    #[test]
    fn looks_change_the_drawing_but_not_the_design() {
        let d = doc();
        for seed in 0..50 {
            let look = surprise(&d, seed);
            assert_ne!(look.style.kind, d.style.kind);
            let e = look.applied(&d);
            assert_eq!((&e.coat, &e.shape, &e.achievement, &e.name), (&d.coat, &d.shape, &d.achievement, &d.name));
        }
        assert_eq!(surprise(&d, 7), surprise(&d, 7));
    }

    #[test]
    fn styles_go_round() {
        let first = style::ALL[0].id;
        let mut id = first;
        for _ in style::ALL {
            id = neighbour(id, 1);
        }
        assert_eq!(id, first);
        assert_eq!(neighbour(neighbour(first, -1), 1), first);
        assert_eq!(neighbour("no such style", 1), style::ALL[1].id);
    }

    #[test]
    fn looks_travel_with_the_design() {
        let mut lib = Library::default();
        let mut d = doc();
        d.style.kind = "engraving".into();
        assert!(lib.add_look(Look::of(&d, "Mine")));
        assert!(!lib.add_look(Look::of(&d, "Same again")));
        d.style.amount = 0.9;
        assert!(lib.add_look(Look::of(&d, "Mine")));
        assert_eq!(lib.looks[1].name, "Mine 2");

        lib.add_palette(Palette { name: "Unused".into(), colors: [("gules".to_string(), Rgb::hex(0x123456))].into() });
        let file = lib.attach(&d);
        assert_eq!(Document::from_json(&file).unwrap().style, d.style);
        let mut other = Library::default();
        assert_eq!(other.detach(&file), 1);
        assert_eq!(other.detach(&file), 0);
        assert_eq!(other.looks, lib.looks[1..], "only what the design uses goes along");
        assert_eq!(lib.attach(&doc()), doc().to_json());

        // Files of earlier versions hold everything.
        let mut old: serde_json::Value = serde_json::from_str(&d.to_json()).unwrap();
        old[ATTACHED] = serde_json::to_value(&lib).unwrap();
        assert_eq!(Library::default().detach(&old.to_string()), 3);
        lib.palettes.clear();

        let mut third = Library::default();
        assert_eq!(third.import(&lib.to_json()), Ok((2, 0)));
        assert_eq!(third.import(&doc().to_json()), Ok((1, 0)));
        assert!(third.import("{}").is_err());
        assert!(third.import("no json").is_err());
        assert!(third.import(r#"{"looks": 7}"#).is_err());
        // What is told apart by the parts it has must have them.
        assert!(doc().to_json().contains("\"coat\"") && lib.to_json().contains("\"looks\""));
    }

    #[test]
    fn colour_lists_are_understood() {
        let p = palette_from("p", &parse_colors("Gules: #112233\nblue = 445566, #abc\n"), &Palette::default());
        assert_eq!(p.get(Tincture::Gules), Rgb::hex(0x112233));
        assert_eq!(p.get(Tincture::Azure), Rgb::hex(0x445566));
        assert_eq!(p.get(Tincture::Argent), Rgb::hex(0xaabbcc));
        assert_eq!(parse_colors("https://coolors.co/264653-2a9d8f-e9c46a").len(), 3);
        assert!(parse_colors("nothing to see here").is_empty());

        let q = palette_from("q", &parse_colors(&palette_text(&p)), &Palette::default());
        assert!(Tincture::ALL.iter().all(|&t| q.get(t) == p.get(t)));
    }

    #[test]
    fn loose_colours_find_their_tincture() {
        let list = [0xf4d03f, 0xffffff, 0xd02020, 0x1030a0, 0x107030, 0x050505].map(|c| (None, Rgb::hex(c)));
        let p = palette_from("p", &list, &Palette::default());
        for (t, (_, c)) in [Tincture::Or, Tincture::Argent, Tincture::Gules, Tincture::Azure, Tincture::Vert, Tincture::Sable].iter().zip(list) {
            assert_eq!(p.get(*t), c, "{}", t.name());
        }
    }

    #[test]
    fn clashes_are_found() {
        let used = [Tincture::Or, Tincture::Gules, Tincture::Azure];
        let mut p = Palette::default();
        assert!(clashes(&p, &used).is_empty());
        p.set(Tincture::Gules, Rgb::hex(0xe0a040));
        let c = clashes(&p, &used);
        assert_eq!((c.len(), c[0].colour), (1, Tincture::Gules));
        assert!(palettes::all().iter().all(|p| clashes(p, &MAIN).is_empty()), "built-in palettes keep metals and colours apart");
    }

    #[test]
    fn used_tinctures_come_from_the_design() {
        assert_eq!(used_tinctures(&doc()), vec![Tincture::Gules]);
    }

    #[test]
    fn two_windows_keep_the_looks_of_both() {
        let look = |name: &str, kind: &str| Look { name: name.into(), ..Look::with_kind(&doc(), kind) };
        let base = Library { looks: vec![look("Old", "chalk")], ..Default::default() };
        let (mut a, mut b) = (base.clone(), base.clone());
        a.add_look(look("House style", "etching"));
        b.toggle_favourite("woodcut");
        b.take_in(&base, &a);
        assert!(b.is_favourite("woodcut") && b.looks == a.looks);
        // The same name for two looks.
        let both = b.clone();
        a = b.clone();
        a.add_look(look("Mine", "neon"));
        b.add_look(look("Mine", "linocut"));
        b.take_in(&both, &a);
        assert_eq!(b.looks.iter().map(|l| (l.name.as_str(), l.style.kind.as_str())).collect::<Vec<_>>(), [("Old", "chalk"), ("House style", "etching"), ("Mine", "linocut"), ("Mine 2", "neon")]);
        let stored = a.clone();
        a.take_in(&stored, &b);
        assert_eq!(a, b);
    }
}
