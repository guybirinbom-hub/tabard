//! Blazon: the formal language of heraldry, written and read.

use crate::model::{Coat, Document};

/// Blazon of the field and its contents.
pub fn describe_coat(_doc: &Document, _coat: &Coat) -> String {
    String::new()
}

/// Blazon of the whole achievement, externals included.
pub fn describe(doc: &Document) -> String {
    describe_coat(doc, &doc.coat)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub coat: Coat,
    /// Things that were not understood or were guessed, for showing to the user.
    pub notes: Vec<String>,
}

/// Reads a blazon such as "Azure, a bend Or between two mullets Argent".
pub fn parse(_text: &str) -> Result<Parsed, String> {
    Err("not implemented".into())
}
