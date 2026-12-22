//! Colours: heraldic tinctures, custom colours, and palettes mapping one to the other.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// Plain 8-bit sRGB colour. Serialises as `"#rrggbb"`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Rgb = Rgb(0, 0, 0);
    pub const WHITE: Rgb = Rgb(255, 255, 255);

    pub const fn hex(v: u32) -> Rgb {
        Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }

    /// Parses `#rgb` or `#rrggbb` (the `#` is optional).
    pub fn parse(s: &str) -> Option<Rgb> {
        let s = s.trim().trim_start_matches('#');
        if !s.is_ascii() {
            return None;
        }
        match s.len() {
            3 => {
                let v = u16::from_str_radix(s, 16).ok()?;
                let (r, g, b) = ((v >> 8) as u8 & 15, (v >> 4) as u8 & 15, v as u8 & 15);
                Some(Rgb(r * 17, g * 17, b * 17))
            }
            6 => u32::from_str_radix(s, 16).ok().map(Rgb::hex),
            _ => None,
        }
    }

    pub fn css(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    /// Linear interpolation in sRGB; `t` = 0 gives `self`, 1 gives `other`.
    pub fn mix(self, other: Rgb, t: f64) -> Rgb {
        let f = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t.clamp(0.0, 1.0)).round() as u8;
        Rgb(f(self.0, other.0), f(self.1, other.1), f(self.2, other.2))
    }

    pub fn darken(self, t: f64) -> Rgb {
        self.mix(Rgb::BLACK, t)
    }

    pub fn lighten(self, t: f64) -> Rgb {
        self.mix(Rgb::WHITE, t)
    }

    /// WCAG relative luminance, 0..1.
    pub fn luminance(self) -> f64 {
        let f = |c: u8| {
            let c = c as f64 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(self.0) + 0.7152 * f(self.1) + 0.0722 * f(self.2)
    }

    /// WCAG contrast ratio, 1..21.
    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Hue 0..360, saturation 0..1, lightness 0..1.
    pub fn to_hsl(self) -> (f64, f64, f64) {
        let (r, g, b) = (self.0 as f64 / 255.0, self.1 as f64 / 255.0, self.2 as f64 / 255.0);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let l = (max + min) / 2.0;
        let d = max - min;
        if d < 1e-9 {
            return (0.0, 0.0, l);
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        (h * 60.0, s, l)
    }

    pub fn from_hsl(h: f64, s: f64, l: f64) -> Rgb {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let hp = h.rem_euclid(360.0) / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        let f = |v: f64| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8;
        Rgb(f(r), f(g), f(b))
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.css())
    }
}

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.css())
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Rgb::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("bad colour {s:?}")))
    }
}

/// Heraldic class of a tincture, used by the rule-of-tincture checks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TinctureClass {
    Metal,
    Colour,
    Stain,
    /// Uncommon or modern tinctures.
    Rare,
}

macro_rules! tinctures {
    ($($var:ident, $id:literal, $name:literal, $plain:literal, $class:ident, $hex:literal;)*) => {
        /// Named heraldic tinctures. What colour each one shows as depends on the [`Palette`].
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
        pub enum Tincture { $($var),* }

        impl Tincture {
            pub const ALL: &'static [Tincture] = &[$(Tincture::$var),*];
            /// Stable lowercase id used in files.
            pub fn id(self) -> &'static str { match self { $(Tincture::$var => $id),* } }
            /// Name as used in blazon ("Or", "Gules").
            pub fn name(self) -> &'static str { match self { $(Tincture::$var => $name),* } }
            /// Everyday colour word ("gold", "red").
            pub fn plain(self) -> &'static str { match self { $(Tincture::$var => $plain),* } }
            pub fn class(self) -> TinctureClass { match self { $(Tincture::$var => TinctureClass::$class),* } }
            /// Colour in the default palette.
            pub fn default_rgb(self) -> Rgb { match self { $(Tincture::$var => Rgb::hex($hex)),* } }
            pub fn from_id(s: &str) -> Option<Tincture> { match s { $($id => Some(Tincture::$var),)* _ => None } }
        }
    };
}

tinctures! {
    Or, "or", "Or", "gold", Metal, 0xd9a640;
    Argent, "argent", "Argent", "white", Metal, 0xefe8d8;
    Gules, "gules", "Gules", "red", Colour, 0x96211d;
    Azure, "azure", "Azure", "blue", Colour, 0x24407c;
    Vert, "vert", "Vert", "green", Colour, 0x2b5f3a;
    Purpure, "purpure", "Purpure", "purple", Colour, 0x5b2a5e;
    Sable, "sable", "Sable", "black", Colour, 0x221d1f;
    Tenne, "tenne", "Tenné", "tawny", Stain, 0xa3561f;
    Sanguine, "sanguine", "Sanguine", "blood red", Stain, 0x6f1a1e;
    Murrey, "murrey", "Murrey", "mulberry", Stain, 0x6b1f41;
    Celeste, "celeste", "Bleu Celeste", "sky blue", Rare, 0x7fa9c4;
    Cendree, "cendree", "Cendrée", "ash grey", Rare, 0x87898c;
    Brunatre, "brunatre", "Brunâtre", "brown", Rare, 0x5c3b22;
    Carnation, "carnation", "Carnation", "flesh", Rare, 0xdcae8c;
    Orange, "orange", "Orange", "orange", Rare, 0xcc6a24;
    Rose, "rose", "Rose", "pink", Rare, 0xc97b86;
    Copper, "copper", "Copper", "copper", Rare, 0xa9683a;
    Buff, "buff", "Buff", "buff", Rare, 0xd3b27c;
    Teal, "teal", "Teal", "teal", Rare, 0x22666a;
    Navy, "navy", "Navy", "navy blue", Rare, 0x18233f;
}

/// A single colour: a palette-controlled tincture or a fixed custom colour.
/// Serialises to a short string: `"gules"` or `"#c8202f"`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ink {
    T(Tincture),
    Custom(Rgb),
}

impl Default for Ink {
    fn default() -> Self {
        Ink::T(Tincture::Argent)
    }
}

impl Ink {
    /// Tincture id or `#hex`.
    pub fn parse(s: &str) -> Option<Ink> {
        Tincture::from_id(s).map(Ink::T).or_else(|| Rgb::parse(s).map(Ink::Custom))
    }

    pub fn id(self) -> String {
        match self {
            Ink::T(t) => t.id().to_string(),
            Ink::Custom(c) => c.css(),
        }
    }

    pub fn name(self) -> String {
        match self {
            Ink::T(t) => t.name().to_string(),
            Ink::Custom(c) => c.css(),
        }
    }
}

impl From<Tincture> for Ink {
    fn from(t: Tincture) -> Self {
        Ink::T(t)
    }
}

impl From<Rgb> for Ink {
    fn from(c: Rgb) -> Self {
        Ink::Custom(c)
    }
}

/// Panics on an unknown name, so only use it with literals (templates, tests).
impl From<&str> for Ink {
    fn from(s: &str) -> Self {
        Ink::parse(s).unwrap_or_else(|| panic!("unknown ink {s:?}"))
    }
}

impl Serialize for Ink {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.id())
    }
}

impl<'de> Deserialize<'de> for Ink {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ink::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("unknown ink {s:?}")))
    }
}

/// Maps tinctures to colours. Tinctures missing from `colors` use their default.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Palette {
    pub name: String,
    pub colors: std::collections::BTreeMap<String, Rgb>,
}

impl Palette {
    pub fn get(&self, t: Tincture) -> Rgb {
        self.colors.get(t.id()).copied().unwrap_or_else(|| t.default_rgb())
    }

    pub fn set(&mut self, t: Tincture, c: Rgb) {
        self.colors.insert(t.id().to_string(), c);
    }

    pub fn resolve(&self, ink: Ink) -> Rgb {
        match ink {
            Ink::T(t) => self.get(t),
            Ink::Custom(c) => c,
        }
    }
}
