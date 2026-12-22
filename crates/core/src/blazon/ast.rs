//! What a blazon says, between the words and the drawing.
//!
//! Reading goes text → [`Arms`] → coat ([`super::compose`]); writing goes coat → [`Arms`]
//! ([`super::analyse`]) → text. The model structs are reused; positions and sizes in them mean
//! nothing here, [`Place`] says where a thing goes.

use crate::model::{ChargeGroup, Division, Fill, Inset, Ordinary, TextItem};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arms {
    pub division: Division,
    /// At least one. More than one only when the field is divided.
    pub parts: Vec<Arms>,
    /// The colour; only looked at when `parts` is empty.
    pub fill: Fill,
    pub items: Vec<Item>,
}

impl Arms {
    pub fn plain(fill: Fill) -> Arms {
        Arms { fill, ..Default::default() }
    }

    /// Nothing but one colour or pattern.
    pub fn is_plain(&self) -> bool {
        self.parts.is_empty() && self.items.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub what: What,
    pub place: Place,
    /// Things on it, back to front.
    pub on: Vec<Item>,
    /// Colour of the cotises where it is not that of the band.
    pub cotises: Option<Fill>,
    /// No colour named yet; only while reading.
    pub pending: bool,
}

impl Item {
    pub fn new(what: What) -> Item {
        Item { what, place: Place::Field, on: vec![], cotises: None, pending: false }
    }

    pub fn ordinary(&self) -> Option<&Ordinary> {
        match &self.what {
            What::Ordinary(o) => Some(o),
            _ => None,
        }
    }

    pub fn charges(&self) -> Option<&ChargeGroup> {
        match &self.what {
            What::Charges(g) => Some(g),
            _ => None,
        }
    }

    pub fn is(&self, kinds: &[&str]) -> bool {
        self.ordinary().is_some_and(|o| kinds.contains(&o.kind.as_str()))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Ordinary(Ordinary),
    Charges(ChargeGroup),
    /// A coat of its own: inescutcheon, canton with arms. The inset's own coat is ignored.
    Shield(Inset, Arms),
    /// Lettering, which has no place in blazon proper.
    Text(TextItem),
    /// That many drawings by hand that look like nothing with a name.
    Drawn(u32, Fill),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The usual place for its kind and number.
    Field,
    /// On both sides of the thing below it.
    Between,
    /// Id from [`super::words::SPOTS`].
    Spot(&'static str),
    /// Lying across what is below it.
    OverAll,
}

/// Bands through the middle, which other charges are placed around.
pub const CENTRAL: &[&str] = &[
    "fess", "pale", "bend", "bend_sinister", "chevron", "chevron_inverted", "cross", "saltire", "pall", "pall_reversed", "pile",
    "pile_reversed", "pile_dexter", "pile_sinister", "bar", "barrulet", "bars_gemel", "pallet", "endorse", "bendlet", "bendlet_sinister",
    "ribbon", "baton", "baton_sinister", "chevronel", "fillet_cross", "fillet_saltire", "fret", "fess_couped", "pale_couped",
    "bend_couped", "chevron_couped", "cross_couped", "saltire_couped", "shakefork", "cross_formy", "cross_pointed", "cross_nowy",
    "cross_quadrate", "cross_quarter_pierced", "cross_parted", "saltire_parted", "chevron_throughout", "chevron_couched",
    "pall_couched", "chief_pale", "nordic_cross", "st_george_cross", "st_patrick_saltire", "canadian_pale", "sun_disc", "ring",
    "central_lozenge", "wave_band", "escutcheon",
];

/// Ground for other charges to stand on rather than be drawn on.
pub const GROUND: &[&str] = &["mount", "trimount", "hills", "mountains", "water", "waves", "point", "half_disc"];

/// Rows of a group when the blazon does not say: two and one, three two and one…
pub fn usual_rows(n: u32) -> Vec<u32> {
    match n {
        0 | 1 => vec![n],
        2 => vec![2],
        4 => vec![2, 2],
        5 => vec![2, 2, 1],
        7 => vec![3, 3, 1],
        8 => vec![3, 3, 2],
        9 => vec![3, 3, 3],
        _ => {
            // Shrinking rows, as full as they go.
            let mut top = (1..).find(|k| k * (k + 1) / 2 >= n).unwrap_or(1);
            let (mut left, mut v) = (n, vec![]);
            while left > 0 {
                let row = top.min(left).max(1);
                v.push(row);
                left -= row;
                top = top.saturating_sub(1).max(1);
            }
            v
        }
    }
}
