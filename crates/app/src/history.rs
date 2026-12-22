//! Undo and redo by snapshot.

use tabard_core::Document;

const LIMIT: usize = 200;

/// The document as it was after each finished change.
pub struct History {
    undo: Vec<Document>,
    redo: Vec<Document>,
    current: Document,
}

impl History {
    pub fn new(doc: &Document) -> History {
        History { undo: vec![], redo: vec![], current: doc.clone() }
    }

    /// Records a step if `doc` changed. Call once per frame, but not in the middle of a drag, so
    /// that a whole drag is one step.
    pub fn record(&mut self, doc: &Document) -> bool {
        if *doc == self.current {
            return false;
        }
        self.undo.push(std::mem::replace(&mut self.current, doc.clone()));
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        true
    }

    pub fn can_undo(&self, doc: &Document) -> bool {
        !self.undo.is_empty() || *doc != self.current
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> Option<Document> {
        let d = self.undo.pop()?;
        self.redo.push(std::mem::replace(&mut self.current, d.clone()));
        Some(d)
    }

    pub fn redo(&mut self) -> Option<Document> {
        let d = self.redo.pop()?;
        self.undo.push(std::mem::replace(&mut self.current, d.clone()));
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
