//! Designs the user worked on lately, one entry per design. They are kept whole in the app's own
//! storage, so they come back even if they were never saved to a file.

use serde::{Deserialize, Serialize};
use std::hash::{DefaultHasher, Hash, Hasher};
use tabard_core::Document;

pub const STORE: &str = "recent";
const MOST: usize = 24;
/// Limits in bytes of JSON. Browsers give an app about five megabytes for everything.
const LARGEST: usize = 500_000;
const TOTAL: usize = 1_500_000;

pub struct Recent {
    pub doc: Document,
    /// Name of the file it was last read from or saved to.
    pub file: Option<String>,
    json: String,
    id: u64,
}

impl Recent {
    /// Identifies the picture: changes whenever the design does.
    pub fn key(&self) -> String {
        let mut h = DefaultHasher::new();
        self.json.hash(&mut h);
        format!("recent:{:x}", h.finish())
    }
}

#[derive(Serialize, Deserialize)]
struct Stored {
    file: Option<String>,
    doc: String,
}

/// Newest first.
#[derive(Default)]
pub struct Recents {
    pub list: Vec<Recent>,
    /// Entry of the design on the canvas, if it has one.
    current: Option<u64>,
    last_id: u64,
}

impl Recents {
    pub fn load(json: Option<String>) -> Recents {
        let stored: Vec<Stored> = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        let mut r = Recents::default();
        for s in stored.into_iter().rev() {
            if let Ok(doc) = Document::from_json(&s.doc) {
                r.current = None;
                r.keep(&doc, s.file);
            }
        }
        r.current = None;
        r
    }

    pub fn save(&self) -> String {
        let stored: Vec<_> = self.list.iter().map(|r| Stored { file: r.file.clone(), doc: r.json.clone() }).collect();
        serde_json::to_string(&stored).unwrap_or_default()
    }

    /// Call when `doc` has been put on the canvas, so that changes to it update its entry.
    pub fn opened(&mut self, doc: &Document) {
        self.current = self.list.iter().find(|r| r.doc == *doc).map(|r| r.id);
    }

    /// Keeps the design on the canvas. Says whether it was small enough.
    pub fn keep(&mut self, doc: &Document, file: Option<String>) -> bool {
        let json = doc.to_json();
        if json.len() > LARGEST {
            return false;
        }
        let same = |r: &Recent| Some(r.id) == self.current || r.json == json;
        let old = self.list.iter().position(same).map(|i| self.list.remove(i));
        let id = old.as_ref().map_or(self.last_id + 1, |r| r.id);
        self.last_id = self.last_id.max(id);
        self.current = Some(id);
        self.list.insert(0, Recent { doc: doc.clone(), file: file.or(old.and_then(|r| r.file)), json, id });
        self.trim();
        true
    }

    /// Adds a design that is not on the canvas yet.
    pub fn add(&mut self, doc: &Document, file: String) {
        let on_canvas = self.current.take();
        self.keep(doc, Some(file));
        self.current = on_canvas;
    }

    pub fn forget(&mut self, index: usize) {
        if index < self.list.len() {
            self.list.remove(index);
        }
    }

    fn trim(&mut self) {
        let mut used = 0;
        let fits = |r: &&Recent| {
            used += r.json.len();
            used < TOTAL
        };
        let n = self.list.iter().take(MOST).take_while(fits).count();
        self.list.truncate(n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Document {
        Document { name: name.into(), ..Default::default() }
    }

    fn names(r: &Recents) -> Vec<&str> {
        r.list.iter().map(|r| r.doc.name.as_str()).collect()
    }

    #[test]
    fn one_entry_per_design() {
        let mut r = Recents::default();
        r.keep(&named("a"), None);
        r.keep(&named("a, changed"), Some("a.tabard".into()));
        r.keep(&named("a, changed again"), None);
        assert_eq!(names(&r), ["a, changed again"]);
        assert_eq!(r.list[0].file.as_deref(), Some("a.tabard"));
        r.opened(&named("b"));
        r.keep(&named("b"), None);
        assert_eq!(names(&r), ["b", "a, changed again"]);
        r.opened(&named("a, changed again"));
        r.keep(&named("a"), None);
        assert_eq!(names(&r), ["a", "b"]);
    }

    #[test]
    fn survives_storage() {
        let mut r = Recents::default();
        for i in 0..40 {
            r.opened(&named("new"));
            r.keep(&named(&i.to_string()), None);
        }
        let back = Recents::load(Some(r.save()));
        assert_eq!(back.list.len(), MOST);
        assert_eq!(names(&back), names(&r));
        assert!(Recents::load(Some("nonsense".into())).list.is_empty());
    }

    #[test]
    fn large_designs_are_left_out() {
        let mut r = Recents::default();
        assert!(!r.keep(&named(&"x".repeat(LARGEST)), None));
        for i in 0..5 {
            r.current = None;
            r.keep(&named(&i.to_string().repeat(LARGEST - 5000)), None);
        }
        assert_eq!(r.list.len(), 3);
    }
}
