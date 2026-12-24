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
/// Where the numbers of forgotten designs are kept.
pub const FORGOTTEN: &str = "forgotten";
/// How many of those.
const MOST_FORGOTTEN: usize = 100;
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
    pub written: u64,
    json: String,
    /// Of `json`.
    hash: u64,
    /// Number of the design; see [`crate::studio::new_design`].
    pub id: u64,
    /// When it last changed or was saved, in any window. Rises with each time, even within a second.
    at: u64,
    /// This window has worked on it.
    ours: bool,
    /// Changed here since the list was last stored, so no other window can have gone on from this.
    unseen: bool,
    /// The design has grown too large for the list since, and this is an older state of it.
    pub outdated: bool,
}

pub fn hash(data: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    data.hash(&mut h);
    h.finish()
}

/// The time now, but later than `last` in any case.
fn next(last: u64) -> u64 {
    crate::session::now().max(last.saturating_add(1))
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
    /// 0 in lists from before this was stored.
    #[serde(default)]
    at: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    outdated: bool,
}

/// Newest first.
#[derive(Default)]
pub struct Recents {
    pub list: Vec<Recent>,
    /// Entry of the design on the canvas, if it has one.
    current: Option<u64>,
    /// Hashes of all states this window has known: what another one still has of them is no news.
    known: HashSet<u64>,
    /// Numbers of designs the user wants off the list, newest first, for the other windows.
    forgotten: Vec<u64>,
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
    /// changed over there too, it is another design from now on, with another number. A state that was
    /// known before is news only if the design has come back to it since, as by undoing. If both windows
    /// have worked on it and neither state comes from the other, both are kept.
    pub fn adopt(&mut self, json: Option<String>) {
        let stored: Vec<Stored> = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        for s in stored.into_iter().rev() {
            let last = self.get(s.id).map_or(0, |r| r.at);
            let is_newer = s.at > last && self.get(s.id).is_some();
            if let Some(r) = self.list.iter_mut().find(|r| r.id == s.id && r.json == s.doc) {
                // Saved to a file over there, perhaps.
                if s.file.is_some() && (is_newer || r.file.is_none()) {
                    (r.file, r.path, r.written) = (s.file, s.path, s.written);
                    self.changed = true;
                }
                if !r.ours {
                    let outdated = s.outdated || (r.outdated && !is_newer);
                    self.changed |= outdated != r.outdated;
                    r.outdated = outdated;
                }
                r.unseen = false;
                if is_newer {
                    r.at = s.at;
                    self.changed = true;
                }
                continue;
            }
            if self.known.contains(&hash(s.doc.as_bytes())) && !is_newer {
                continue;
            }
            let Ok(doc) = Document::from_json(&s.doc) else { continue };
            let is_current = self.current == Some(s.id);
            let is_apart = |r: &Recent| r.ours && (r.unseen || (s.at > 0 && !is_newer));
            if is_current || self.get(s.id).is_some_and(is_apart) {
                let new = new_design();
                match self.list.iter().position(|r| r.id == s.id) {
                    Some(i) if self.list[i].ours => self.list[i].id = new,
                    Some(i) => drop(self.list.remove(i)),
                    None => {}
                }
                if is_current {
                    self.current = Some(new);
                }
            }
            // An older Tabard stores no time. What it has changed is still later than what was here.
            let at = if s.at == 0 && last > 0 { next(last) } else { s.at };
            let id = if s.id == 0 { new_design() } else { s.id };
            self.put(&doc, s.doc, id, s.file, false);
            if let Some(r) = self.list.first_mut().filter(|r| r.id == id) {
                (r.outdated, r.at) = (s.outdated, at);
            }
            if let Some(r) = self.list.first_mut().filter(|r| r.id == id && s.path.is_some()) {
                (r.path, r.written) = (s.path, s.written);
            }
        }
    }

    pub fn save(&self) -> String {
        let stored: Vec<_> = self.list.iter().map(|r| Stored { file: r.file.clone(), doc: r.json.clone(), id: r.id, path: r.path.clone(), written: r.written, at: r.at, outdated: r.outdated }).collect();
        serde_json::to_string(&stored).unwrap_or_default()
    }

    /// Call when what [`Recents::save`] gave is where the other windows can read it.
    pub fn stored(&mut self) {
        self.list.iter_mut().for_each(|r| r.unseen = false);
    }

    pub fn save_forgotten(&self) -> String {
        serde_json::to_string(&self.forgotten).unwrap_or_default()
    }

    /// Takes in which designs were forgotten in another window. Those that this one has worked on, or
    /// has on its canvas, stay. Call before [`Recents::adopt`], or the entries come back with that.
    pub fn adopt_forgotten(&mut self, json: Option<String>) {
        let theirs: Vec<u64> = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        for id in theirs.into_iter().rev() {
            let is_ours = self.current == Some(id) || self.list.iter().any(|r| r.id == id && r.ours);
            if !is_ours && !self.forgotten.contains(&id) {
                self.note_forgotten(id);
            }
        }
    }

    fn note_forgotten(&mut self, id: u64) {
        self.list.retain(|r| r.id != id);
        self.forgotten.retain(|f| *f != id);
        self.forgotten.insert(0, id);
        self.forgotten.truncate(MOST_FORGOTTEN);
        self.changed = true;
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
        // One that never was on the list is nothing to the other windows.
        if let Some(id) = self.current.take().filter(|id| self.get(*id).is_some()) {
            self.note_forgotten(id);
        }
    }

    /// Keeps the design on the canvas. Says whether it was small enough.
    pub fn keep(&mut self, doc: &Document, file: Option<String>) -> bool {
        // As in its file, or it would seem to be changed when it is opened again.
        let doc = &for_file(doc);
        // Writing out large artwork takes long, so do not even begin.
        if doc.assets.values().map(|a| a.body.len()).sum::<usize>() > LARGEST {
            return self.outgrow();
        }
        let json = doc.to_json();
        if json.len() > LARGEST {
            return self.outgrow();
        }
        // Two designs may look the same for a while, so that matters only if this one is not known.
        let same = |r: &&Recent| self.current.is_none() && r.json == json;
        let id = self.current.or(self.list.iter().find(same).map(|r| r.id)).unwrap_or_else(new_design);
        self.current = Some(id);
        self.put(doc, json, id, file, true);
        true
    }

    /// Marks what the list still has of a design that is too large for it now.
    fn outgrow(&mut self) -> bool {
        let current = self.current;
        if let Some(r) = self.list.iter_mut().find(|r| Some(r.id) == current && !r.outdated) {
            r.outdated = true;
            self.changed = true;
        }
        false
    }

    fn put(&mut self, doc: &Document, json: String, id: u64, file: Option<String>, ours: bool) {
        let old = self.list.iter().position(|r| r.id == id).map(|i| self.list.remove(i));
        // Keeping it as it was is no change, and must not count against one made in another window.
        let (at, unseen) = match &old {
            Some(old) if old.json == json && !old.outdated => (old.at, old.unseen),
            _ => (next(old.as_ref().map_or(0, |r| r.at)), ours),
        };
        let (file, path, written) = match old {
            Some(old) if file.is_none() || file == old.file => (old.file, old.path, old.written),
            _ => (file, None, 0),
        };
        let hash = hash(json.as_bytes());
        self.known.insert(hash);
        self.list.insert(0, Recent { doc: doc.clone(), file, path, written, json, hash, id, at, ours, unseen, outdated: false });
        self.forgotten.retain(|f| *f != id);
        self.trim();
        self.changed = true;
    }

    /// The design on the canvas is in this file now, which has data with the given hash.
    pub fn note_file(&mut self, file: String, path: Option<&Path>, written: u64) {
        let current = self.current;
        if let Some(r) = self.list.iter_mut().find(|r| Some(r.id) == current) {
            let now = (Some(file), path.map(|p| p.to_string_lossy().into_owned()), written);
            if (&r.file, &r.path, r.written) != (&now.0, &now.1, now.2) {
                (r.file, r.path, r.written) = now;
                r.at = next(r.at);
                self.changed = true;
            }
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
            self.note_forgotten(self.list[index].id);
        }
    }

    fn trim(&mut self) {
        let mut used = 0;
        // Only what does not fit has to go, not the smaller ones behind it.
        self.list.retain(|r| {
            let fits = used + r.json.len() < TOTAL;
            used += if fits { r.json.len() } else { 0 };
            fits
        });
        self.list.truncate(MOST);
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
    fn a_file_saved_in_another_window_is_known_with_what_is_in_it_now() {
        let lion = Path::new("/lion.tabard");
        let mut a = Recents::default();
        a.open_file(&named("lion"), "lion.tabard".into(), Some(lion), 1);
        let id = a.design();
        a.keep(&named("lion, changed"), None);
        let mut b = Recents::load(Some(a.save()));
        let before = b.save();
        a.note_file("lion.tabard".into(), Some(lion), 2);
        b.changed = false;
        b.adopt(Some(a.save()));
        assert!(b.changed && b.get(id).unwrap().written == 2);
        // What a third window still has from before does not bring the old one back.
        b.changed = false;
        b.adopt(Some(before));
        assert!(!b.changed && b.get(id).unwrap().written == 2);
        // Even if it is on the canvas there.
        a.note_file("lion.tabard".into(), Some(lion), 3);
        b.turn_to(id);
        b.adopt(Some(a.save()));
        assert_eq!((b.get(id).unwrap().written, b.design()), (3, id));
    }

    #[test]
    fn what_was_undone_in_another_window_is_undone_here() {
        let mut a = Recents::default();
        a.keep(&named("one"), None);
        let id = a.design();
        let mut b = Recents::load(Some(a.save()));
        a.keep(&named("two"), None);
        b.adopt(Some(a.save()));
        let two = b.save();
        a.keep(&named("one"), None);
        a.note_file("one.tabard".into(), Some(Path::new("/one.tabard")), 1);
        b.adopt(Some(a.save()));
        assert_eq!((names(&b), b.list[0].path.as_deref(), b.list[0].written), (vec!["one"], Some("/one.tabard"), 1));
        // The state before that is no news to either.
        a.adopt(Some(two.clone()));
        b.adopt(Some(two));
        assert_eq!((names(&a), names(&b)), (vec!["one"], vec!["one"]));
        // Nor does it matter to a list that the same is stored again.
        (a.changed, b.changed) = (false, false);
        a.adopt(Some(b.save()));
        b.adopt(Some(a.save()));
        assert!(!a.changed && !b.changed);
        // With the design on the canvas over there, both are kept as after any other change.
        a.keep(&named("two"), None);
        b.adopt(Some(a.save()));
        b.turn_to(id);
        a.keep(&named("one"), None);
        b.adopt(Some(a.save()));
        assert!(b.design() != id && b.get(id).unwrap().doc.name == "one");
    }

    #[test]
    fn what_was_done_here_unseen_is_not_replaced() {
        let mut a = Recents::default();
        a.keep(&named("one"), None);
        let id = a.design();
        a.stored();
        let mut b = Recents::load(Some(a.save()));
        let all = |r: &Recents| r.list.iter().map(|r| (r.id, r.at, r.doc.name.clone())).collect::<HashSet<_>>();
        // Changed in one window and left there, while the other saves the state before that.
        b.turn_to(id);
        b.keep(&named("two"), None);
        b.opened(&named("something else"));
        a.note_file("one.tabard".into(), Some(Path::new("/one.tabard")), 1);
        a.list[0].at = b.list[0].at + 1;
        b.adopt(Some(a.save()));
        assert_eq!((names(&b), b.get(id).unwrap().doc.name.as_str(), b.current), (vec!["one", "two"], "one", None));
        // They agree after one exchange, and nothing goes back and forth.
        a.adopt(Some(b.save()));
        (a.changed, b.changed) = (false, false);
        b.adopt(Some(a.save()));
        a.adopt(Some(b.save()));
        assert!(all(&a) == all(&b) && !a.changed && !b.changed);
        // An older state that was never seen here does not take the place of a later one.
        b.turn_to(id);
        b.keep(&named("three"), None);
        b.stored();
        b.opened(&named("something else"));
        a.keep(&named("before three"), None);
        a.list[0].at = b.list[0].at - 1;
        b.adopt(Some(a.save()));
        assert!(b.find(&named("three")).is_some() && b.find(&named("before three")) == Some(id));
        // What has gone on from here takes its place.
        let count = b.list.len();
        a.keep(&named("four"), None);
        b.adopt(Some(a.save()));
        assert!(b.list.len() == count && b.get(id).unwrap().doc.name == "four");
    }

    #[test]
    fn looking_at_a_design_is_no_change_to_it() {
        let lion = Path::new("/lion.tabard");
        let mut a = Recents::default();
        a.open_file(&named("lion"), "lion.tabard".into(), Some(lion), 1);
        let id = a.design();
        let mut b = Recents::load(Some(a.save()));
        a.keep(&named("lion, changed"), None);
        let at = b.list[0].at;
        b.open_file(&named("lion"), "lion.tabard".into(), Some(lion), 1);
        assert_eq!((b.design(), b.list[0].at), (id, at));
        a.adopt(Some(b.save()));
        assert_eq!((a.design(), names(&a)), (id, vec!["lion, changed"]));
    }

    #[test]
    fn what_an_older_tabard_changes_stays() {
        let mut a = Recents::default();
        a.keep(&named("one"), None);
        a.stored();
        let mut b = Recents::load(Some(a.save()));
        let before = a.save();
        // It writes no time.
        a.keep(&named("two"), None);
        a.list[0].at = 0;
        b.adopt(Some(a.save()));
        b.adopt(Some(before));
        assert_eq!(names(&b), ["two"]);
    }

    #[test]
    fn lists_of_older_versions_are_read() {
        let old = |name: &str| Some(format!(r#"[{{"file":"a.tabard","doc":{},"id":7,"path":"/a.tabard","written":5}}]"#, serde_json::to_string(&named(name).to_json()).unwrap()));
        let mut r = Recents::load(old("a"));
        assert_eq!((names(&r), r.list[0].written, r.list[0].at), (vec!["a"], 5, 0));
        r.turn_to(7);
        r.keep(&named("b"), None);
        r.adopt(old("a"));
        assert_eq!((names(&r), r.current), (vec!["b"], Some(7)));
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

    #[test]
    fn large_designs_do_not_push_out_small_ones() {
        let mut r = Recents::default();
        let mut add = |name: &str, notes: usize| {
            r.current = None;
            r.keep(&Document { notes: "x".repeat(notes), ..named(name) }, None);
        };
        (0..10).for_each(|i| add(&format!("small {i}"), 0));
        (0..4).for_each(|i| add(&format!("large {i}"), LARGEST * 4 / 5));
        let names = names(&r);
        assert_eq!(names[..3], ["large 3", "large 2", "large 1"]);
        assert_eq!(names[3..], (0..10).rev().map(|i| format!("small {i}")).collect::<Vec<_>>());
    }

    #[test]
    fn an_older_state_is_marked_until_the_design_fits_again() {
        let mut r = Recents::default();
        r.keep(&named("a"), None);
        assert!(!r.keep(&Document { notes: "x".repeat(LARGEST), ..named("a") }, None));
        assert!(r.list[0].outdated && Recents::load(Some(r.save())).list[0].outdated);
        r.keep(&named("a, smaller"), None);
        assert!(!r.list[0].outdated && !Recents::load(Some(r.save())).list[0].outdated);
    }

    #[test]
    fn forgotten_designs_stay_away() {
        let mut a = Recents::default();
        a.keep(&named("old"), None);
        let mut b = Recents::load(Some(a.save()));
        b.keep(&named("b"), None);
        a.adopt(Some(b.save()));
        a.forget(1);
        assert_eq!(names(&a), ["b"]);
        // The other window learns of it, whatever it does next.
        b.adopt_forgotten(Some(a.save_forgotten()));
        b.adopt(Some(a.save()));
        b.keep(&named("b, changed"), None);
        assert_eq!(names(&b), ["b, changed"]);
        // Its own work does not vanish, and is remembered again.
        a.adopt(Some(b.save()));
        a.forget(0);
        b.adopt_forgotten(Some(a.save_forgotten()));
        assert_eq!(names(&b), ["b, changed"]);
        // Lists from before this.
        let mut old = Recents::load(Some(b.save()));
        old.adopt_forgotten(None);
        assert_eq!(names(&old), ["b, changed"]);
    }
}
