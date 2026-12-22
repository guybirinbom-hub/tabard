//! Random designs.

use crate::model::Document;
use crate::util::{Info, Rng};

pub const THEMES: &[Info] = &[];

/// What to generate. Everything left at its default is chosen at random.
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
}

pub fn generate(_recipe: &Recipe, seed: u64) -> Document {
    let _ = Rng::new(seed);
    Document::default()
}
