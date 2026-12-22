//! Built-in palettes.

use crate::color::Palette;

/// Ready-made palettes; the first is the default.
pub fn all() -> Vec<Palette> {
    vec![Palette { name: "Classic".into(), ..Default::default() }]
}
