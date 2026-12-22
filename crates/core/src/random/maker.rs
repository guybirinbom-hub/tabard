//! The hand that puts a coat together: knows the colours, charges and lettering chosen for a
//! design and finds room for things.

use super::fit::{fraction, half, settle, Room};
use super::themes::{self, Theme};
use super::words::Name;
use crate::color::{Ink, Tincture, TinctureClass};
use crate::geom::Geom;
use crate::model::*;
use crate::util::Rng;
use crate::{charges, text};

/// Three inks: the figure stands out from both others.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Livery {
    pub field: Ink,
    pub figure: Ink,
    pub other: Ink,
}

/// Copies below this fraction of the field are left out.
const SMALLEST: f64 = 0.075;

pub struct Maker<'a> {
    pub rng: Rng,
    pub theme: &'a Theme,
    pub complexity: f64,
    pub ink: Livery,
    /// Principal charge and its companion.
    pub main: String,
    pub small: String,
    /// The principal charge was asked for and has to appear.
    pub wanted: bool,
    pub name: Name,
    pub font: String,
    /// Lines of partition that suit; may be empty.
    pub lines: Vec<(f64, &'static str)>,
    /// Furs are part of the theme's vocabulary.
    pub furs: bool,
}

impl Maker<'_> {
    pub fn aspect(&self, id: &str) -> f64 {
        aspect(id)
    }

    /// The principal charge with the given chance, otherwise its companion.
    pub fn either(&mut self, chance: f64) -> String {
        // A small book is only a rectangle.
        let clear = self.main != "open_book";
        if self.wanted || clear && self.rng.chance(chance) { self.main.clone() } else { self.small.clone() }
    }

    /// A line for a partition or ordinary: fancier designs have fancier lines.
    pub fn line(&mut self) -> Line {
        let p = 0.12 + 0.5 * self.complexity;
        if self.lines.is_empty() || !self.rng.chance(p) {
            return Line::default();
        }
        Line::from(*self.rng.weighted(&self.lines))
    }

    /// The field: usually plain, now and then a fur.
    pub fn ground(&mut self) -> Fill {
        self.fur(self.ink.field, 0.1)
    }

    /// `ink`, or a fur of the same main colour.
    pub fn fur(&mut self, ink: Ink, chance: f64) -> Fill {
        use Tincture::*;
        if !self.furs || !self.rng.chance(chance * (0.4 + self.complexity)) {
            return ink.into();
        }
        // The spots must not be lost under a figure of the same colour.
        match ink {
            Ink::T(Argent) if self.ink.figure != Sable.into() => Fill::pattern("ermine", Argent, Sable),
            Ink::T(Or) if self.ink.figure != Sable.into() => Fill::pattern("erminois", Or, Sable),
            _ => ink.into(),
        }
    }

    pub fn flat(&self) -> Coat {
        Coat::plain(self.ink.field)
    }

    /// One copy as large as `room` allows, at most `max`.
    pub fn one(&self, geom: &Geom, room: &Room, id: &str, ink: Ink, max: f64) -> Layer {
        self.spot(geom, room, id, ink, max, false)
    }

    /// The same, anywhere in the room and not only on its axis.
    pub fn spot(&self, geom: &Geom, room: &Room, id: &str, ink: Ink, max: f64, sideways: bool) -> Layer {
        let (x, y, size) = room.best(geom, half(aspect(id), 1.0), sideways);
        Layer::charge(id, ink).at(x, y, size.min(max).max(0.02))
    }

    /// The principal charge in what the ordinaries leave free.
    pub fn principal(&self, geom: &Geom, coat: &Coat, max: f64) -> Layer {
        self.one(geom, &Room::free(geom, coat), &self.main, self.ink.figure, max)
    }

    /// Several copies tuned to fill the room; `None` when they would be too small to see.
    pub fn group(&self, geom: &Geom, room: &Room, id: &str, ink: Ink, arr: Arrangement, size: f64) -> Option<Layer> {
        let c = fraction(geom, geom.center);
        self.group_at(geom, room, id, ink, arr, (c.0, c.1, size))
    }

    pub fn group_at(&self, geom: &Geom, room: &Room, id: &str, ink: Ink, arr: Arrangement, at: (f64, f64, f64)) -> Option<Layer> {
        let mut g = ChargeGroup { charge: id.into(), fill: ink.into(), arrangement: arr, ..Default::default() };
        (g.transform.x, g.transform.y, g.transform.size) = at;
        let copy = settle(&mut g, geom, room, aspect(id));
        (copy > SMALLEST).then(|| Layer::new(LayerKind::Charges(g)))
    }

    /// Small charges in a row along a band such as a chief or fess: as many as look well.
    pub fn along(&mut self, geom: &Geom, room: &Room, id: &str, ink: Ink, kind: &str) -> Option<Layer> {
        let a = aspect(id);
        let n = if a > 1.7 { 1 } else { *self.rng.weighted(&[(5.0, 3), (1.0, 2)]) };
        let c = fraction(geom, room.center);
        if n == 1 {
            let l = self.one(geom, room, id, ink, 0.9);
            return l.transform().is_some_and(|t| t.size > SMALLEST).then_some(l);
        }
        self.group_at(geom, room, id, ink, Arrangement::of(kind, n), (c.0, c.1, 0.7))
    }

    /// Straight text centred at a height, no wider than `width` and no taller than `cap`, both in
    /// fractions of the field's unit.
    pub fn write(&self, words: &str, ink: Ink, y: f64, cap: f64, width: f64) -> Layer {
        let text = self.cased(words);
        let font = self.readable(&text);
        let tracking = if width_of(&text, &font, 0.06) * cap < width * 0.7 { 0.1 } else { 0.03 };
        let size = cap.min(width / width_of(&text, &font, tracking).max(1e-6));
        Layer::text(&text, ink).at(0.5, y, size).txt(|t| {
            t.font = font;
            t.tracking = tracking;
        })
    }

    /// Sizes a line again after its font has changed.
    pub fn refit(&self, l: Layer, cap: f64, width: f64) -> Layer {
        let mut l = l.txt(|t| t.tracking = 0.03);
        if let LayerKind::Text(t) = &mut l.kind {
            t.transform.size = cap.min(width / width_of(&t.text, &t.font, t.tracking).max(1e-6));
        }
        l
    }

    /// Text on a circle around the middle of the field, in the band between two radii.
    pub fn legend(&self, geom: &Geom, words: &str, ink: Ink, band: (f64, f64), top: bool) -> Layer {
        let text = self.cased(words);
        let font = self.readable(&text);
        let mid = (band.0 + band.1) / 2.0;
        let share = if top { 0.56 } else { 0.3 };
        let room = mid * std::f64::consts::TAU * share;
        let tracking = 0.08;
        let cap = ((band.1 - band.0) * 0.52).min(room / width_of(&text, &font, tracking).max(1e-6));
        let (x, y) = fraction(geom, geom.center);
        Layer::text(&text, ink).at(x, y, cap).txt(|t| {
            t.font = font;
            t.tracking = tracking;
            t.path = if top { "circle_top" } else { "circle_bottom" }.into();
            t.bend = mid - cap / 2.0;
        })
    }

    /// Capitals, except in scripts whose capitals cannot be read together.
    fn cased(&self, s: &str) -> String {
        const MIXED: &[&str] = &[
            "unifraktur_cook", "unifraktur_maguntia", "manufacturing_consent", "pirata_one", "grenze_gotisch", "new_rocker", "great_vibes",
            "pinyon_script", "petit_formal", "lobster", "uncial_antiqua", "medieval_sharp", "fondamento", "eagle_lake", "almendra", "jacquard_24",
        ];
        if MIXED.contains(&self.font.as_str()) { s.into() } else { s.to_uppercase() }
    }

    /// Mottoes follow the lettering of the theme.
    pub fn motto_case(&self, s: &str) -> String {
        self.cased(s)
    }

    /// The theme's font, or one that has all the letters.
    pub fn readable(&self, s: &str) -> String {
        readable(s, &self.font)
    }
}

pub fn readable(s: &str, font: &str) -> String {
    let fits = |f: &&str| text::missing(s, f).is_empty();
    [font, "cinzel", "eb_garamond", "plain"].iter().find(|f| fits(f)).map_or(font, |f| f).to_string()
}

/// Width of a line whose capitals are one high.
fn width_of(s: &str, font: &str, tracking: f64) -> f64 {
    let m = text::measure(&Document::default(), s, font, 100.0, tracking);
    m.advance / m.cap.max(1e-6)
}

pub fn aspect(id: &str) -> f64 {
    thread_local! { static BLANK: Document = Document::default(); }
    BLANK.with(|d| charges::aspect(d, id, &ChargeParams::default()))
}

pub fn class(ink: Ink) -> Option<TinctureClass> {
    match ink {
        Ink::T(t) => Some(t.class()),
        Ink::Custom(_) => None,
    }
}

/// Small charges that go with a principal one, by its group in the library.
pub fn companions(id: &str) -> &'static str {
    match charges::get(id).map_or("", |c| c.group.as_str()) {
        "Lions" => "fleur_de_lis*3 mullet*3 crescent*2 rose billet crown cross_crosslet*2",
        "Beasts" | "Heads and limbs" => "mullet*2 oak_leaf*2 trefoil acorn*2 crescent*2 arrow roundel cinquefoil",
        "Birds" => "mullet*3 estoile*2 feather*2 crescent roundel rose cross_crosslet",
        "Mythical" => "mullet*3 estoile*2 crescent*2 lozenge flame billet",
        "Sea life" | "Ships" => "escallop*4 mullet*2 anchor*3 estoile annulet fountain",
        "Crosses" | "Faith" => "escallop*3 fleur_de_lis*3 rose*2 cross_crosslet*2 mullet",
        "Flowers" => "crescent mullet*2 trefoil*2 bee*2 roundel lozenge",
        "Trees and plants" => "bee*2 roundel*2 mullet*2 acorn*2 dove trefoil",
        "Weapons" | "Armour" => "mullet*4 roundel*2 crescent*2 lozenge*2 billet cross_paty",
        "Buildings" => "key*3 mullet*2 rose*2 roundel lozenge fleur_de_lis",
        "Stars and sky" | "Science" | "Vehicles" => "mullet*5 crescent annulet star",
        "Tools" => "mullet*2 wheel*2 gear lozenge*2 billet rose roundel",
        "Household" | "Music" => "mullet*2 rose*2 lozenge roundel fleur_de_lis trefoil",
        "Crowns and regalia" => "fleur_de_lis*3 rose*2 mullet",
        _ => "mullet*3 roundel crescent lozenge",
    }
}

pub fn choose_small(rng: &mut Rng, list: &'static str, main: &str) -> String {
    let v: Vec<_> = themes::words(if list.is_empty() { companions(main) } else { list }).into_iter().filter(|w| w.1 != main).collect();
    if v.is_empty() { "mullet".into() } else { rng.weighted(&v).to_string() }
}
