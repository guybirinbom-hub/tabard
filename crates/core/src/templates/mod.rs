//! Ready-made designs to start from.
//!
//! Each file holds one table of [`Template`]s. The designs are built only when somebody looks at
//! them, so the list itself costs nothing.

mod achievements;
mod arms;
mod blank;
mod build;
mod fantasy;
mod historic;
mod modern;
mod national;
mod regions;
mod signals;

use crate::model::Document;
use std::sync::OnceLock;

pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    /// One of [`GROUPS`].
    pub group: &'static str,
    /// More words to search for, space separated.
    pub tags: &'static str,
    pub build: fn() -> Document,
}

/// Headings in the order they are shown.
pub const GROUPS: &[&str] =
    &[BLANK, ACHIEVEMENTS, ARMS, MODERN, FANTASY, NATIONAL, REGIONS, HISTORIC, SIGNALS];

const BLANK: &str = "Blank";
const ACHIEVEMENTS: &str = "Grand arms";
const ARMS: &str = "Medieval arms";
const MODERN: &str = "Clubs and cities";
const FANTASY: &str = "Fantasy";
const NATIONAL: &str = "National flags";
const REGIONS: &str = "Regions";
const HISTORIC: &str = "Historic flags";
const SIGNALS: &str = "Signal flags";

/// All designs, group by group.
pub fn all() -> &'static [Template] {
    static ALL: OnceLock<Vec<Template>> = OnceLock::new();
    ALL.get_or_init(|| {
        let tables = [
            (BLANK, blank::LIST),
            (ACHIEVEMENTS, achievements::LIST),
            (ARMS, arms::LIST),
            (MODERN, modern::LIST),
            (FANTASY, fantasy::LIST),
            (NATIONAL, national::LIST),
            (REGIONS, regions::LIST),
            (HISTORIC, historic::LIST),
            (SIGNALS, signals::LIST),
        ];
        let row = |group, &(id, name, tags, build): &Row| Template { id, name, group, tags, build };
        tables.iter().flat_map(|(group, list)| list.iter().map(|r| row(group, r))).collect()
    })
}

pub fn get(id: &str) -> Option<&'static Template> {
    all().iter().find(|t| t.id == id)
}

/// Id, name, tags and the design.
type Row = (&'static str, &'static str, &'static str, fn() -> Document);

#[cfg(test)]
mod tests;
