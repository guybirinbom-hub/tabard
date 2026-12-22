//! Designs the user worked on lately, one entry per design. They are kept whole in the app's own
//! storage, so they come back even if they were never saved to a file.

use crate::session::now;
use serde::{Deserialize, Serialize};
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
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
    /// Of `json`.
    hash: u64,
    /// Its own in every window.
    id: u64,
}

impl Recent {
    /// Identifies the picture: changes whenever the design does.
    pub fn key(&self) -> String {
        format!("recent:{:x}", self.hash)
    }
}

#[derive(Serialize, Deserialize)]
struct Stored {
    file: Option<String>,
    doc: String,
    #[serde(default)]
    id: u64,
}

/// Newest first.
#[derive(Default)]
pub struct Recents {
    pub list: Vec<Recent>,
    /// Entry of the design on the canvas, if it has one.
    current: Option<u64>,
    made: u64,
    /// Differs from what was last written out.
    pub changed: bool,
}

impl Recents {
    pub fn load(json: Option<String>) -> Recents {
        let mut r = Recents::default();
        r.adopt(json);
        r
    }

    /// Takes in what another window has kept. The design on this canvas stays as it is.
    pub fn adopt(&mut self, json: Option<String>) {
        let stored: Vec<Stored> = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        let on_canvas = self.current;
        for s in stored.into_iter().rev() {
            let known = self.list.iter().any(|r| r.json == s.doc) || on_canvas == Some(s.id);
            let doc = if known { None } else { Document::from_json(&s.doc).ok() };
            if let Some(doc) = doc {
                self.current = Some(s.id).filter(|id| *id != 0);
                self.keep(&doc, s.file);
            }
        }
        self.current = on_canvas;
    }

    pub fn save(&self) -> String {
        let stored: Vec<_> = self.list.iter().map(|r| Stored { file: r.file.clone(), doc: r.json.clone(), id: r.id }).collect();
        serde_json::to_string(&stored).unwrap_or_default()
    }

    /// Call when `doc` has been put on the canvas, so that changes to it update its entry. Says
    /// whether it has one.
    pub fn opened(&mut self, doc: &Document) -> bool {
        self.current = self.list.iter().find(|r| r.doc == *doc).map(|r| r.id);
        self.current.is_some()
    }

    /// Drops the entry of the design on the canvas.
    pub fn forget_current(&mut self) {
        if let Some(id) = self.current.take() {
            self.list.retain(|r| r.id != id);
            self.changed = true;
        }
    }

    /// Keeps the design on the canvas. Says whether it was small enough.
    pub fn keep(&mut self, doc: &Document, file: Option<String>) -> bool {
        // Writing out large artwork takes long, so do not even begin.
        if doc.assets.values().map(|a| a.body.len()).sum::<usize>() > LARGEST {
            return false;
        }
        let json = doc.to_json();
        if json.len() > LARGEST {
            return false;
        }
        let mut hash = DefaultHasher::new();
        json.hash(&mut hash);
        let same = |r: &Recent| Some(r.id) == self.current || r.json == json;
        let old = self.list.iter().position(same).map(|i| self.list.remove(i));
        let id = old.as_ref().map(|r| r.id).or(self.current).unwrap_or_else(|| self.new_id());
        self.current = Some(id);
        self.changed = true;
        self.list.insert(0, Recent { doc: doc.clone(), file: file.or(old.and_then(|r| r.file)), json, hash: hash.finish(), id });
        self.trim();
        true
    }

    fn new_id(&mut self) -> u64 {
        self.made += 1;
        RandomState::new().hash_one((now(), self.made))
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
            self.changed = true;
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
        assert!(r.opened(&named("a, changed again")));
        r.keep(&named("a"), None);
        assert_eq!(names(&r), ["a", "b"]);
        // Something only looked at leaves no trace.
        assert!(!r.opened(&named("c")));
        r.keep(&named("c"), None);
        r.forget_current();
        assert_eq!(names(&r), ["a", "b"]);
        r.forget_current();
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
    fn two_windows_share_their_designs() {
        let mut a = Recents::default();
        a.keep(&named("old"), None);
        let mut b = Recents::load(Some(a.save()));
        b.keep(&named("b"), None);
        a.keep(&named("old, changed"), None);
        b.adopt(Some(a.save()));
        assert_eq!(names(&b), ["old, changed", "b"]);
        // The one on the canvas is not replaced, and goes on as itself.
        b.keep(&named("b, changed"), None);
        a.adopt(Some(b.save()));
        a.keep(&named("old, changed again"), None);
        b.adopt(Some(a.save()));
        assert_eq!(names(&b), ["old, changed again", "b, changed"]);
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
