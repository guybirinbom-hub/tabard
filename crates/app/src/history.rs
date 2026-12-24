//! Undo and redo by snapshot.

use tabard_core::Document;

const LIMIT: usize = 200;

/// The document as it was after each finished change.
pub struct History {
    undo: Vec<(u64, Document)>,
    redo: Vec<(u64, Document)>,
    current: Document,
    /// Which design `current` is.
    was: u64,
    /// Which design is on the canvas. Undo and redo may lead to another one.
    pub design: u64,
}

impl History {
    pub fn new(doc: &Document) -> History {
        History { undo: vec![], redo: vec![], current: doc.clone(), was: 0, design: 0 }
    }

    /// Says which design all of this is about.
    pub fn begin(&mut self, design: u64) {
        (self.was, self.design) = (design, design);
    }

    /// Gives a design another number, wherever it occurs.
    pub fn renumber(&mut self, old: u64, new: u64) {
        let steps = self.undo.iter_mut().chain(&mut self.redo).map(|s| &mut s.0);
        steps.chain([&mut self.was, &mut self.design]).filter(|d| **d == old).for_each(|d| *d = new);
    }

    /// Records a step if `doc` changed. Call once per frame, but not in the middle of a drag, so
    /// that a whole drag is one step.
    pub fn record(&mut self, doc: &Document) -> bool {
        if *doc == self.current && self.design == self.was {
            return false;
        }
        self.undo.push((std::mem::replace(&mut self.was, self.design), std::mem::replace(&mut self.current, doc.clone())));
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        true
    }

    /// Whether `doc` has changes that are not a step yet.
    pub fn is_ahead(&self, doc: &Document) -> bool {
        *doc != self.current || self.design != self.was
    }

    pub fn can_undo(&self, doc: &Document) -> bool {
        !self.undo.is_empty() || self.is_ahead(doc)
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> Option<Document> {
        let (design, d) = self.undo.pop()?;
        self.redo.push((std::mem::replace(&mut self.was, design), std::mem::replace(&mut self.current, d.clone())));
        self.design = design;
        Some(d)
    }

    pub fn redo(&mut self) -> Option<Document> {
        let (design, d) = self.redo.pop()?;
        self.undo.push((std::mem::replace(&mut self.was, design), std::mem::replace(&mut self.current, d.clone())));
        self.design = design;
        Some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(n: &str) -> Document {
        Document { name: n.into(), ..Default::default() }
    }

    #[test]
    fn undo_then_redo_round_trips() {
        let mut h = History::new(&named("a"));
        assert!(!h.record(&named("a")));
        h.record(&named("b"));
        h.record(&named("c"));
        assert_eq!(h.undo().unwrap().name, "b");
        assert_eq!(h.undo().unwrap().name, "a");
        assert!(h.undo().is_none());
        assert_eq!(h.redo().unwrap().name, "b");
        h.record(&named("d"));
        assert!(!h.can_redo());
        assert_eq!(h.undo().unwrap().name, "b");
    }
}
