//! Ready-made designs to start from.

use crate::model::{Coat, Document};

pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub build: fn() -> Document,
}

pub fn all() -> &'static [Template] {
    &[Template { id: "blank_shield", name: "Blank shield", group: "Blank", build: || Document::new("Blank shield", "heater", Coat::default()) }]
}
