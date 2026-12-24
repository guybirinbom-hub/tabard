//! Designs the user worked on lately, one entry per design. They are kept whole in the app's own
//! storage, so they come back even if they were never saved to a file.

use crate::library::for_file;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
use crate::studio::new_design;
use tabard_core::Document;

pub const STORE: &str = "recent";
const MOST: usize = 24;
/// Limits in bytes of JSON. Browsers give an app about five megabytes for everything.
const LARGEST: usize = if cfg!(target_arch = "wasm32") { 500_000 } else { 3_000_000 };
const TOTAL: usize = 3 * LARGEST;

pub struct Recent {
    pub doc: Document,
    /// Name of the file it was last read from or saved to.
    pub file: Option<String>,
    /// The whole path of that file, where there are paths.
    pub path: Option<String>,
    /// Of what was in the file then; see [`hash`].
    written: u64,
    json: String,
    /// Of `json`.
    hash: u64,
    /// Number of the design; see [`crate::studio::new_design`].
    pub id: u64,
    /// This window has worked on it.
    ours: bool,
}

pub fn hash(data: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    data.hash(&mut h);
    h.finish()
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(default)]
    written: u64,
}

/// Newest first.
#[derive(Default)]
pub struct Recents {
    pub list: Vec<Recent>,
    /// Entry of the design on the canvas, if it has one.
    current: Option<u64>,
    /// Hashes of all states this window has known: what another one still has of them is no news.
    known: HashSet<u64>,
    /// Differs from what was last written out.
    pub changed: bool,
}

impl Recents {
    pub fn load(json: Option<String>) -> Recents {
        let mut r = Recents::default();
        r.adopt(json);
        r
    }

    /// Takes in what another window has kept. The design on this canvas stays as it is. If it was
    /// changed over there too, it is another design from now on, with another number.
    pub fn adopt(&mut self, json: Option<String>) {
        let stored: Vec<Stored> = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        for s in stored.into_iter().rev() {
            if self.known.contains(&hash(s.doc.as_bytes())) {
                // Saved to a file over there, perhaps.
                if let Some(r) = self.list.iter_mut().find(|r| r.id == s.id && r.json == s.doc && r.file.is_none()) {
                    (r.file, r.path, r.written) = (s.file, s.path, s.written);
                }
                continue;
            }
            let Ok(doc) = Document::from_json(&s.doc) else { continue };
            if self.current.is_some_and(|c| c == s.id) {
                let new = new_design();
                match self.list.iter().position(|r| r.id == s.id) {
                    Some(i) if self.list[i].ours => self.list[i].id = new,
                    Some(i) => drop(self.list.remove(i)),
                    None => {}
                }
                self.current = Some(new);
            }
            let id = if s.id == 0 { new_design() } else { s.id };
            self.put(&doc, s.doc, id, s.file, false);
            if let Some(r) = self.list.first_mut().filter(|r| r.id == id && s.path.is_some()) {
                (r.path, r.written) = (s.path, s.written);
            }
        }
    }

    pub fn save(&self) -> String {
        let stored: Vec<_> = self.list.iter().map(|r| Stored { file: r.file.clone(), doc: r.json.clone(), id: r.id, path: r.path.clone(), written: r.written }).collect();
        serde_json::to_string(&stored).unwrap_or_default()
    }

    /// Call when `doc` has been put on the canvas, so that changes to it update its entry. Says
    /// whether it has one.
    pub fn opened(&mut self, doc: &Document) -> bool {
        self.current = self.find(doc);
        self.current.is_some()
    }

    /// Number of the design that looks just like this.
    pub fn find(&self, doc: &Document) -> Option<u64> {
        let doc = for_file(doc);
        self.list.iter().find(|r| r.doc == doc).map(|r| r.id)
    }

    pub fn get(&self, design: u64) -> Option<&Recent> {
        self.list.iter().find(|r| r.id == design)
    }

    /// Call when it is known which design is on the canvas.
    pub fn turn_to(&mut self, design: u64) {
        self.current = Some(design);
    }

    /// Number of the design on the canvas. It gets one if it has none.
    pub fn design(&mut self) -> u64 {
        *self.current.get_or_insert_with(new_design)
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
        // As in its file, or it would seem to be changed when it is opened again.
        let doc = &for_file(doc);
        // Writing out large artwork takes long, so do not even begin.
        if doc.assets.values().map(|a| a.body.len()).sum::<usize>() > LARGEST {
            return false;
        }
        let json = doc.to_json();
        if json.len() > LARGEST {
            return false;
        }
        // Two designs may look the same for a while, so that matters only if this one is not known.
        let same = |r: &&Recent| self.current.is_none() && r.json == json;
        let id = self.current.or(self.list.iter().find(same).map(|r| r.id)).unwrap_or_else(new_design);
        self.current = Some(id);
        self.put(doc, json, id, file, true);
        true
    }

    fn put(&mut self, doc: &Document, json: String, id: u64, file: Option<String>, ours: bool) {
        let (file, path, written) = match self.list.iter().position(|r| r.id == id).map(|i| self.list.remove(i)) {
            Some(old) if file.is_none() || file == old.file => (old.file, old.path, old.written),
            _ => (file, None, 0),
        };
        let hash = hash(json.as_bytes());
        self.known.insert(hash);
        self.list.insert(0, Recent { doc: doc.clone(), file, path, written, json, hash, id, ours });
        self.trim();
        self.changed = true;
    }

    /// The design on the canvas is in this file now, which has data with the given hash.
    pub fn note_file(&mut self, file: String, path: Option<&Path>, written: u64) {
        let current = self.current;
        if let Some(r) = self.list.iter_mut().find(|r| Some(r.id) == current) {
            (r.file, r.path, r.written) = (Some(file), path.map(|p| p.to_string_lossy().into_owned()), written);
            self.changed = true;
        }
    }

    /// The design's own file with what is in it, unless something else has been written there since.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn own_file(&self, design: u64) -> Option<(PathBuf, Document)> {
        let r = self.get(design)?;
        let path = PathBuf::from(r.path.as_ref()?);
        let data = std::fs::read(&path).ok().filter(|d| hash(d) == r.written)?;
        Some((path, for_file(&Document::from_json(std::str::from_utf8(&data).ok()?).ok()?)))
    }

    /// Puts a design that was read from a file on the list, and on the canvas. `data` is the hash of
    /// the file.
    pub fn open_file(&mut self, doc: &Document, file: String, path: Option<&Path>, data: u64) {
        let theirs = path.map(|p| p.to_string_lossy());
        let bare = for_file(doc);
        // The same picture in another file is another design.
        let same = |r: &&Recent| r.doc == bare && (r.path.is_none() || theirs.is_none() || r.path.as_deref() == theirs.as_deref());
        self.current = Some(self.list.iter().find(same).map_or_else(new_design, |r| r.id));
        self.keep(doc, None);
        self.note_file(file, path, data);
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

    #[test]
    fn two_windows_on_the_same_design_keep_both() {
        let mut a = Recents::default();
        a.keep(&named("start"), None);
        let start = a.design();
        let mut b = Recents::load(Some(a.save()));
        b.turn_to(start);
        a.keep(&named("a"), None);
        b.keep(&named("b"), None);
        b.adopt(Some(a.save()));
        assert_eq!(names(&b), ["a", "b"]);
        assert!(b.design() != start && b.get(start).unwrap().doc.name == "a");
        b.keep(&named("b, changed"), None);
        a.adopt(Some(b.save()));
        assert_eq!(names(&a), ["b, changed", "a"]);
        assert_eq!(a.design(), start);
        // What the other still has from before is no news.
        a.keep(&named("a, changed"), None);
        a.adopt(Some(b.save()));
        assert_eq!(names(&a), ["a, changed", "b, changed"]);
    }

    #[test]
    fn designs_that_look_alike_are_told_apart() {
        let mut r = Recents::default();
        r.open_file(&named("blank"), "a.tabard".into(), Some(Path::new("/a.tabard")), 1);
        let a = r.design();
        r.open_file(&named("blank"), "b.tabard".into(), Some(Path::new("/b.tabard")), 1);
        assert_ne!(r.design(), a);
        r.keep(&named("b"), None);
        assert_eq!(names(&r), ["b", "blank"]);
        r.open_file(&named("blank"), "a.tabard".into(), Some(Path::new("/a.tabard")), 1);
        assert_eq!((r.design(), r.list.len()), (a, 2));
    }
}
