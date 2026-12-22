//! Charges computed from parameters.
//!
//! Art is drawn around the origin with a radius of about 500. Simple geometry gets the treatment a
//! carver would give it: slightly hollow sides, a ridge with one plane towards the light and one
//! away from it, strokes that swell and taper.

mod build;
mod crosses;
mod devices;
mod flowers;
mod geometric;
mod knots;
mod stars;
mod wreaths;

use super::{ChargeInfo, Drawn};
use crate::color::Rgb;
use crate::model::ChargeParams;
use build::Build;

/// Resolved parameters: always within the limits of the charge.
pub struct P {
    pub n: u32,
    pub inner: f64,
    pub pierced: bool,
}

/// A number the user can change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range<T> {
    pub label: &'static str,
    pub default: T,
    pub min: T,
    pub max: T,
}

pub struct Def {
    pub id: &'static str,
    name: &'static str,
    plural: &'static str,
    group: &'static str,
    tags: &'static str,
    pub natural: &'static [Rgb],
    pub suggested: [&'static str; 2],
    colors: u8,
    pub points: Option<Range<u32>>,
    pub inner: Option<Range<f64>>,
    pub pierced: Option<bool>,
    draw: fn(&mut Build, &P),
}

/// Starts a definition. `name` is in blazon form, lower case except for proper nouns.
const fn def(id: &'static str, name: &'static str, group: &'static str, draw: fn(&mut Build, &P)) -> Def {
    Def {
        id,
        name,
        plural: "",
        group,
        tags: "",
        natural: &[],
        suggested: ["", ""],
        colors: 1,
        points: None,
        inner: None,
        pierced: None,
        draw,
    }
}

impl Def {
    const fn plural(mut self, s: &'static str) -> Def {
        self.plural = s;
        self
    }

    const fn tags(mut self, s: &'static str) -> Def {
        self.tags = s;
        self
    }

    const fn natural(mut self, c: &'static [Rgb]) -> Def {
        self.natural = c;
        self
    }

    /// Number of colours used, and the usual second and third.
    const fn colors(mut self, n: u8, second: &'static str, third: &'static str) -> Def {
        self.colors = n;
        self.suggested = [second, third];
        self
    }

    const fn points(mut self, label: &'static str, default: u32, min: u32, max: u32) -> Def {
        self.points = Some(Range { label, default, min, max });
        self
    }

    const fn inner(mut self, label: &'static str, default: f64, min: f64, max: f64) -> Def {
        self.inner = Some(Range { label, default, min, max });
        self
    }

    const fn pierced(mut self, default: bool) -> Def {
        self.pierced = Some(default);
        self
    }

    pub fn info(&self) -> ChargeInfo {
        ChargeInfo {
            id: self.id.into(),
            name: self.name[..1].to_uppercase() + &self.name[1..],
            group: self.group.into(),
            tags: self.tags.into(),
            blazon: self.name.into(),
            plural: if self.plural.is_empty() { format!("{}s", self.name) } else { self.plural.into() },
            colors: self.colors,
            proper: !self.natural.is_empty(),
            parametric: true,
            author: "Tabard".into(),
            source: String::new(),
            license: "own work".into(),
            commercial: true,
        }
    }

    pub fn draw(&self, p: &ChargeParams) -> Drawn {
        let r = P {
            n: self.points.map_or(1, |r| p.points.unwrap_or(r.default).clamp(r.min, r.max)),
            inner: self.inner.map_or(0.5, |r| p.inner.filter(|v| v.is_finite()).unwrap_or(r.default).clamp(r.min, r.max)),
            pierced: self.pierced.is_some_and(|d| p.pierced.unwrap_or(d)),
        };
        let mut b = Build::default();
        (self.draw)(&mut b, &r);
        b.finish()
    }
}

pub fn find(id: &str) -> Option<&'static Def> {
    all().find(|d| d.id == id)
}

/// Stands in for charges that do not exist.
pub fn fallback() -> &'static Def {
    &stars::DEFS[0]
}

pub fn all() -> impl Iterator<Item = &'static Def> {
    [stars::DEFS, geometric::DEFS, crosses::DEFS, flowers::DEFS, wreaths::DEFS, knots::DEFS, devices::DEFS].into_iter().flatten()
}

const GOLD: Rgb = Rgb::hex(0xd5a23c);
const SILVER: Rgb = Rgb::hex(0xc9ccd0);
const STEEL: Rgb = Rgb::hex(0xaab2bc);
const WOOD: Rgb = Rgb::hex(0x8a5b33);
const LEAF: Rgb = Rgb::hex(0x4c7a3a);
const RED: Rgb = Rgb::hex(0xa3271f);
const WHITE: Rgb = Rgb::hex(0xeee6d6);
const BLUE: Rgb = Rgb::hex(0x2d5490);
const PINK: Rgb = Rgb::hex(0xd08c93);
const BLACK: Rgb = Rgb::hex(0x2b2628);
const STONE: Rgb = Rgb::hex(0x8d8a80);
