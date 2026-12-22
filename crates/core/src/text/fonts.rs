//! The embedded fonts and the choice of a stand-in when a font lacks a character.
//!
//! The files are subsets made by `assets/fonts/build.py`, inflated and parsed on first use.

use super::writing::Alphabet;
use crate::util::Info;
use rustybuzz::ttf_parser::{GlyphId, Tag};
use rustybuzz::Feature;
use std::sync::OnceLock;

/// Broad look of a font, used to pick a matching stand-in for characters it lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kin {
    Serif,
    Sans,
    Black,
    /// Connected handwriting: letters must keep touching.
    Script,
}

/// A parsed font with the measurements needed for setting it.
pub(super) struct Font<'a> {
    pub face: rustybuzz::Face<'a>,
    pub kin: Kin,
    pub upem: f64,
    /// Height of a flat capital as a fraction of the em.
    pub cap: f64,
    /// Sets of alternative signs to turn on: numerals as strokes.
    pub features: Vec<Feature>,
}

impl<'a> Font<'a> {
    pub fn parse(data: &'a [u8], kin: Kin) -> Option<Font<'a>> {
        let face = rustybuzz::Face::from_slice(data, 0)?;
        let upem = f64::from(face.units_per_em()).max(1.0);
        let height = |c| Some(f64::from(face.glyph_bounding_box(face.glyph_index(c)?)?.y_max) / upem);
        // Of two flat capitals the lower, as either may carry a swash; else the plainest
        // full-height letter of the font's script.
        let capital = height('H').zip(height('E')).map(|(h, e)| h.min(e));
        let cap = capital.or_else(|| ['א', 'ᚠ', 'ᚏ', 'Ა', 'Հ', 'क', 'ก', 'በ'].into_iter().find_map(height));
        let cap = cap.filter(|c| (0.2..2.0).contains(c)).unwrap_or(0.7);
        Some(Font { face, kin, upem, cap, features: vec![] })
    }

    pub fn glyph(&self, c: char) -> Option<GlyphId> {
        self.face.glyph_index(c).filter(|g| g.0 != 0)
    }
}

struct Embedded {
    id: &'static str,
    kin: Kin,
    /// What typed letters turn into, if not into themselves.
    alphabet: Option<Alphabet>,
    packed: &'static [u8],
    data: OnceLock<Vec<u8>>,
    font: OnceLock<Option<Font<'static>>>,
}

impl Embedded {
    fn data(&'static self) -> &'static [u8] {
        self.data.get_or_init(|| miniz_oxide::inflate::decompress_to_vec(self.packed).unwrap_or_default())
    }

    fn get(&'static self) -> Option<&'static Font<'static>> {
        self.font
            .get_or_init(|| {
                let mut font = Font::parse(self.data(), self.kin)?;
                if self.is_drawn() {
                    // Numbers become strokes on a stave in runes, and tallies in Ogham.
                    let numerals = self.alphabet.map(|a| if a.is_runes() { b"ss01" } else { b"ss02" });
                    font.features.extend(numerals.map(|tag| Feature::new(Tag::from_bytes(tag), 1, ..)));
                    font.cap = 0.7;
                }
                Some(font)
            })
            .as_ref()
    }
}

/// Drawn by tools/carve_font.py, for several entries of the list.
static CARVED: &[u8] = include_bytes!("../../assets/fonts/carved.ttf.z");
static CARVED_ROUGH: &[u8] = include_bytes!("../../assets/fonts/carved_rough.ttf.z");

impl Embedded {
    fn is_drawn(&self) -> bool {
        [CARVED, CARVED_ROUGH].iter().any(|f| std::ptr::eq(self.packed.as_ptr(), f.as_ptr()))
    }
}

macro_rules! embedded {
    ($id:literal, $kin:ident) => {
        embedded!($id, $kin, include_bytes!(concat!("../../assets/fonts/", $id, ".ttf.z")), None)
    };
    ($id:literal, $kin:ident, $packed:expr, $alphabet:expr) => {
        Embedded { id: $id, kin: Kin::$kin, alphabet: $alphabet, packed: $packed, data: OnceLock::new(), font: OnceLock::new() }
    };
}

/// The font file: one of its own, or that of another entry.
macro_rules! file {
    ($id:literal) => { include_bytes!(concat!("../../assets/fonts/", $id, ".ttf.z")) };
    ($id:literal $file:ident) => { $file };
    ($id:literal $file:literal) => { include_bytes!(concat!("../../assets/fonts/", $file, ".ttf.z")) };
}

macro_rules! alphabet {
    () => { None };
    ($a:ident) => { Some(Alphabet::$a) };
}

macro_rules! fonts {
    ($($id:literal $name:literal $group:literal $kin:ident $(in $file:tt)? $(writes $alphabet:ident)?;)*) => {
        /// Fonts people can choose.
        pub const FONTS: &[Info] = &[$(Info::new($id, $name, $group)),*];
        static FILES: [Embedded; FONTS.len()] = [$(embedded!($id, $kin, file!($id $($file)?), alphabet!($($alphabet)?))),*];
    };
}

fonts! {
    "cinzel" "Cinzel" "Roman capitals" Serif;
    "cinzel_black" "Cinzel Black" "Roman capitals" Serif;
    "cinzel_decorative" "Cinzel Decorative" "Roman capitals" Serif;
    "forum" "Forum" "Roman capitals" Serif;
    "marcellus" "Marcellus" "Roman capitals" Serif;
    "cormorant_sc" "Cormorant small caps" "Roman capitals" Serif;
    "limelight" "Limelight" "Roman capitals" Serif;
    "medieval_sharp" "MedievalSharp" "Medieval" Black;
    "almendra" "Almendra" "Medieval" Black;
    "metamorphous" "Metamorphous" "Medieval" Serif;
    "uncial_antiqua" "Uncial Antiqua" "Medieval" Serif;
    "im_fell" "IM Fell English" "Medieval" Serif;
    "fondamento" "Fondamento" "Medieval" Serif;
    "eagle_lake" "Eagle Lake" "Medieval" Serif;
    "futhark" "Runes" "Runes and Viking letters" Black in CARVED writes Elder;
    "futhark_rough" "Runes, rough-cut" "Runes and Viking letters" Black in CARVED_ROUGH writes Elder;
    "futhark_younger" "Runes of the Viking age" "Runes and Viking letters" Black in CARVED writes Younger;
    "futhorc" "Runes, Old English" "Runes and Viking letters" Black in CARVED writes Futhorc;
    "runes_medieval" "Runes, medieval" "Runes and Viking letters" Black in CARVED writes Medieval;
    "runic" "Runes, plain" "Runes and Viking letters" Sans writes Elder;
    "carved" "Viking letters" "Runes and Viking letters" Black in CARVED;
    "carved_rough" "Viking letters, rough-cut" "Runes and Viking letters" Black in CARVED_ROUGH;
    "ogham_carved" "Ogham" "Runes and Viking letters" Black in CARVED writes Ogham;
    "ogham" "Ogham, plain" "Runes and Viking letters" Sans writes Ogham;
    "unifraktur_cook" "UnifrakturCook" "Blackletter" Black;
    "unifraktur_maguntia" "UnifrakturMaguntia" "Blackletter" Black;
    "manufacturing_consent" "Manufacturing Consent" "Blackletter" Black;
    "pirata_one" "Pirata One" "Blackletter" Black;
    "grenze_gotisch" "Grenze Gotisch" "Blackletter" Black;
    "new_rocker" "New Rocker" "Blackletter" Black;
    "germania_one" "Germania One" "Blackletter" Black;
    "jacquard_24" "Jacquard, cross-stitched" "Blackletter" Black;
    "eb_garamond" "EB Garamond" "Book" Serif;
    "playfair" "Playfair Display" "Book" Serif;
    "old_standard" "Old Standard" "Book" Serif;
    "yeseva" "Yeseva One" "Book" Serif;
    "plain" "Plain sans" "Sans" Sans;
    "jost" "Jost, geometric" "Sans" Sans;
    "oswald" "Oswald" "Sans" Sans;
    "bebas_neue" "Bebas Neue" "Sans" Sans;
    "anton" "Anton" "Sans" Sans;
    "graduate" "Graduate, varsity" "Slab and western" Sans;
    "alfa_slab" "Alfa Slab" "Slab and western" Sans;
    "rye" "Rye" "Slab and western" Serif;
    "special_elite" "Special Elite, typewriter" "Slab and western" Serif;
    "black_ops" "Black Ops" "Military" Sans;
    "stardos_stencil" "Stardos Stencil" "Military" Serif;
    "saira_stencil" "Saira Stencil" "Military" Sans;
    "orbitron" "Orbitron" "Space age" Sans;
    "audiowide" "Audiowide" "Space age" Sans;
    "michroma" "Michroma" "Space age" Sans;
    "great_vibes" "Great Vibes" "Script" Script;
    "pinyon_script" "Pinyon Script" "Script" Script;
    "petit_formal" "Petit Formal Script" "Script" Script;
    "lobster" "Lobster" "Script" Script;
    "ruslan" "Ruslan, Old Russian" "Cyrillic and Greek" Black;
    "ponomar" "Ponomar, Church Slavonic" "Cyrillic and Greek" Black;
    "gfs_didot" "GFS Didot, Greek" "Cyrillic and Greek" Serif;
    "greek_letters" "Your words in Greek letters" "Cyrillic and Greek" Serif in "gfs_didot" writes Greek;
    "cyrillic_letters" "Your words in Cyrillic letters" "Cyrillic and Greek" Black in "ruslan" writes Cyrillic;
    "frank_ruhl" "Frank Ruhl, Hebrew" "Hebrew and Arabic" Serif;
    "suez_one" "Suez One, Hebrew" "Hebrew and Arabic" Serif;
    "amiri" "Amiri, Naskh" "Hebrew and Arabic" Serif;
    "reem_kufi" "Reem Kufi, Kufic" "Hebrew and Arabic" Sans;
    "aref_ruqaa" "Aref Ruqaa, Ruqah" "Hebrew and Arabic" Serif;
    "hebrew_letters" "Your words in Hebrew letters" "Hebrew and Arabic" Serif in "frank_ruhl" writes Hebrew;
    "arabic_letters" "Your words in Arabic letters" "Hebrew and Arabic" Serif in "amiri" writes Arabic;
    "georgian" "Georgian" "Other scripts" Serif writes Georgian;
    "armenian" "Armenian" "Other scripts" Serif writes Armenian;
    "devanagari" "Devanagari" "Other scripts" Serif writes Devanagari;
    "thai" "Thai" "Other scripts" Serif writes Thai;
    "ethiopic" "Ethiopic" "Other scripts" Serif writes Ethiopic;
}

/// Stars, crosses, planets and so on; only ever used as stand-ins.
static SYMBOLS: [Embedded; 2] = [embedded!("symbols_2", Sans), embedded!("symbols", Sans)];

/// What a font turns typed letters into.
pub(super) fn alphabet(id: &str) -> Option<Alphabet> {
    FILES.iter().find(|f| f.id == id)?.alphabet
}

/// Whether a font has only signs as tall as capitals, which rest on a line.
pub(super) fn carved(id: &str) -> bool {
    FILES.iter().any(|f| f.id == id && f.is_drawn())
}

/// Words to find a font by that its name lacks.
pub fn keywords(id: &str) -> &'static str {
    match id {
        "futhark" | "futhark_rough" | "runic" => "rune runic viking norse futhark elder germanic odin",
        "futhark_younger" => "rune runic viking norse futhark younger scandinavian danish swedish",
        "futhorc" => "rune runic viking norse futhorc anglo-saxon anglo saxon english",
        "runes_medieval" => "rune runic viking norse futhork middle ages dotted",
        "carved" | "carved_rough" => "rune runic viking norse carved stone chiselled latin readable nordic",
        "ogham" | "ogham_carved" => "irish celtic runic ireland tree strokes",
        "greek_letters" | "gfs_didot" => "greek ancient",
        "unifraktur_cook" | "unifraktur_maguntia" | "manufacturing_consent" | "pirata_one" | "grenze_gotisch" | "new_rocker" | "germania_one" => "gothic german old",
        "cyrillic_letters" | "ruslan" | "ponomar" => "russian slavic cyrillic",
        _ => "",
    }
}

/// Font files that together show every script and sign, for the text fields of an app.
pub fn reading_files() -> Vec<(&'static str, &'static [u8])> {
    const SCRIPTS: &[&str] = &[
        "eb_garamond", "ponomar", "frank_ruhl", "amiri", "runic", "ogham", "georgian", "armenian", "devanagari", "thai", "ethiopic",
    ];
    let scripts = SCRIPTS.iter().filter_map(|id| FILES.iter().find(|f| f.id == *id));
    SYMBOLS.iter().chain(scripts).map(|f| (f.id, f.data())).collect()
}

/// Text in the script a font was chosen for, to preview it with.
pub fn specimen(id: &str) -> &'static str {
    match id {
        "ruslan" => "Новгород",
        "ponomar" => "Царь славы",
        "gfs_didot" => "Ἐλευθερία",
        "frank_ruhl" | "suez_one" => "אריה יהודה",
        "amiri" | "reem_kufi" | "aref_ruqaa" => "ولا غالب إلا الله",
        "runic" | "futhark" | "futhark_rough" => "ᚺᚨᚱᚨᛚᛞ",
        "futhark_younger" => "ᚱᛅᚴᚾᛅᚱ",
        "futhorc" => "ᛒᛠᚹᚢᛚᚠ",
        "runes_medieval" => "ᛋᛁᚵᚱᛁᚦ",
        "carved" | "carved_rough" => "Valhalla",
        "ogham" | "ogham_carved" => "᚛ᚉᚂᚐᚅᚅ᚜",
        "greek_letters" => "Ελλας",
        "cyrillic_letters" => "Новгород",
        "hebrew_letters" => "שלום",
        "arabic_letters" => "سلام",
        "georgian" => "საქართველო",
        "armenian" => "Հայաստան",
        "devanagari" => "सत्यमेव जयते",
        "thai" => "ประเทศไทย",
        "ethiopic" => "ኢትዮጵያ",
        _ => "Tabard 1066",
    }
}

/// An embedded font; unknown ids give the default.
pub(super) fn embedded(id: &str) -> Option<&'static Font<'static>> {
    FILES.iter().find(|f| f.id == id).and_then(Embedded::get).or_else(|| FILES[0].get())
}

/// Font for characters that `kin`'s own font lacks: first the closest in character, then any.
pub(super) fn stand_in(kin: Kin, c: char) -> Option<&'static Font<'static>> {
    let preferred: &[&str] = match kin {
        Kin::Serif => &["eb_garamond", "old_standard", "frank_ruhl", "amiri"],
        Kin::Sans => &["oswald", "plain", "suez_one", "reem_kufi"],
        Kin::Black => &["grenze_gotisch", "ruslan", "eb_garamond", "frank_ruhl", "aref_ruqaa"],
        Kin::Script => &["lobster", "eb_garamond", "frank_ruhl", "aref_ruqaa"],
    };
    let near = preferred.iter().filter_map(|id| FILES.iter().find(|f| f.id == *id));
    // The plain runes come before the carved ones, which would stand out in an ordinary font.
    near.chain(&SYMBOLS).chain(FILES.iter().filter(|f| !f.is_drawn())).filter_map(Embedded::get).find(|f| f.glyph(c).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_loads_and_has_its_specimen() {
        for f in FILES.iter().chain(&SYMBOLS) {
            let font = f.get().unwrap_or_else(|| panic!("{} does not parse", f.id));
            assert!((0.4..1.1).contains(&font.cap), "{} cap {}", f.id, font.cap);
        }
        for i in FONTS {
            let font = embedded(i.id).unwrap();
            let missing: String = specimen(i.id).chars().filter(|&c| font.glyph(c).is_none()).collect();
            assert!(missing.is_empty(), "{} lacks {missing:?}", i.id);
        }
    }

    #[test]
    fn stays_small() {
        let total: usize = FILES.iter().chain(&SYMBOLS).map(|f| f.packed.len()).sum();
        assert!(total < 3_500_000, "{total}");
    }
}
