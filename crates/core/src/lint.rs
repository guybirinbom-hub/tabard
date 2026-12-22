//! Design advice: rule of tincture, contrast, simplicity.

use crate::model::{CoatStep, Document};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub severity: Severity,
    /// Short headline.
    pub title: String,
    /// One or two sentences: why it matters and what to do.
    pub detail: String,
    /// The layer concerned, if any.
    pub layer: Option<u64>,
    pub coat: Vec<CoatStep>,
}

pub fn check(_doc: &Document) -> Vec<Finding> {
    vec![]
}
