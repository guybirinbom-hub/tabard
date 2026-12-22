//! Importing the user's own SVG artwork.

use crate::model::CustomArt;

/// Reads an SVG file into sanitised artwork (no scripts, links, or external references).
pub fn svg(_name: &str, _data: &str) -> Result<CustomArt, String> {
    Err("not implemented".into())
}
