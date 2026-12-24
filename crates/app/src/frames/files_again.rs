//! What several windows and tabs store together, files that somebody else has changed, and storage
//! that is full.

use super::files::{design, pair, read, Folder};
use super::*;
use crate::app::Dialog;
use std::collections::HashMap;

/// A browser's storage, with room for so many bytes.
struct Small(HashMap<String, String>, usize);

impl eframe::Storage for Small {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        let others: usize = self.0.iter().filter(|(k, _)| *k != key).map(|(_, v)| v.len()).sum();
        if others + value.len() <= self.1 {
            self.0.insert(key.into(), value);
        }
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

fn roomy() -> Small {
    Small(HashMap::new(), usize::MAX)
}

/// Starts the app with what is stored.
fn start(storage: &Small) -> User {
    let ctx = egui::Context::default();
    let mut cc = eframe::CreationContext::_new_kittest(ctx.clone());
    cc.storage = Some(storage);
    let mut app = App::new(&cc);
    app.settings.tour_done = true;
    let mut u = User { app, screen: USUAL, ctx, frame: eframe::Frame::_new_kittest(), time: 0.0, events: vec![], pointer: pos2(700.0, 5.0), spent: vec![], sleepy: false, restless: false, look: 0 };
    u.wait(3);
    u
}

impl User {
    /// What a window does every few seconds, and a tab whenever it is left.
    fn share(&mut self, storage: &mut Small) {
        self.app.take_in(&mut |key| storage.0.get(key).cloned());
        self.app.store(storage, None);
    }

    fn share_as_tab(&mut self, all: &mut Small, own: &mut Small) {
        self.app.take_in(&mut |key| all.0.get(key).cloned());
        self.app.store(all, Some(own));
    }
}

fn art(name: &str, size: usize) -> CustomArt {
    CustomArt { name: name.into(), body: format!("<!--{name}{}-->", "x".repeat(size)).into(), ..Default::default() }
}

/// A design with so much artwork in it.
fn large(name: &str, size: usize) -> Document {
    let mut doc = design(name, "mullet");
    doc.assets.insert("art1".into(), art(name, size));
    doc.coat.layers.push(Layer::charge("custom:art1", "or"));
    doc
}

#[test]
fn two_windows_keep_the_collection_looks_and_settings_of_both() {
    let mut all = roomy();
    let (mut a, mut b) = (start(&all), start(&all));
    a.app.library.keep(&art("ship", 10));
    a.app.styles.library.add_look(crate::styles::library::Look { name: "House style".into(), ..crate::styles::library::Look::with_kind(&a.app.studio.doc, "neon") });
    a.app.settings.scale = 1.3;
    a.share(&mut all);
    b.app.library.used("lion_rampant");
    b.app.styles.library.toggle_favourite("woodcut");
    b.app.canvas.grid = true;
    b.wait(1);
    b.share(&mut all);
    a.share(&mut all);
    a.wait(2);
    let c = start(&all);
    for u in [&a, &b, &c] {
        assert_eq!((u.app.library.mine.len(), u.app.library.recent.as_slice()), (1, &["lion_rampant".to_string()][..]));
        let styles = &u.app.styles.library;
        assert!(styles.is_favourite("woodcut") && styles.looks[0].name == "House style");
        assert_eq!((u.app.settings.scale, u.app.settings.grid, u.app.canvas.grid), (1.3, true, true));
    }
    // What cannot be read changes nothing.
    b.app.take_in(&mut |_| Some("{".into()));
    assert!(b.app.library.mine.len() == 1 && b.app.styles.library.looks.len() == 1 && b.app.settings.scale == 1.3);
    // What one throws away does not come back from the other.
    a.app.library.mine.clear();
    a.share(&mut all);
    b.app.library.used("mullet");
    b.share(&mut all);
    assert!(b.app.library.mine.is_empty() && start(&all).app.library.mine.is_empty());
}

#[test]
fn an_idle_tab_leaves_the_safety_copy_alone() {
    let mut all = roomy();
    let (mut own_a, mut own_b) = (roomy(), roomy());
    let mut a = User::new(design("A", "mullet"));
    a.app.begin_as_stored();
    a.change("one");
    a.share_as_tab(&mut all, &mut own_a);
    let mut b = start(&all);
    b.app.begin_as_stored();
    assert_eq!(b.app.studio.doc.notes, "one");
    b.share_as_tab(&mut all, &mut own_b);
    a.change("two");
    a.share_as_tab(&mut all, &mut own_a);
    // It learns that the design is worked on elsewhere, but nothing was done in it.
    b.share_as_tab(&mut all, &mut own_b);
    b.share_as_tab(&mut all, &mut own_b);
    assert!(all.0["autosave"].contains("two"));
    assert_eq!(start(&all).entries(), [pair("A", "two")]);
    // Each tab has its own to come back to, whatever was stored last.
    b.change("three");
    b.share_as_tab(&mut all, &mut own_b);
    assert!(all.0["autosave"].contains("three") && own_b.0["autosave"].contains("three") && own_a.0["autosave"].contains("two"));
    assert_eq!(start(&all).entries(), [pair("A", "three"), pair("A", "two")]);
    // A copy that does not fit is better than an old one.
    own_a.1 = 100;
    a.change("four");
    a.share_as_tab(&mut all, &mut own_a);
    assert!(own_a.0.is_empty() && all.0["autosave"].contains("four"));
}

#[test]
fn a_file_changed_elsewhere_is_not_written_over_unasked() {
    let dir = Folder::new("foreign");
    let (a, b) = (dir.file("a.tabard"), dir.file("b.tabard"));
    let mut u = User::new(design("A", "mullet"));
    u.save_as(&a);
    u.change("mine");
    u.save();
    assert!(!u.app.has_dialog(), "its own changes are nothing new");
    let theirs = || std::fs::write(&a, design("theirs", "lion_rampant").to_json()).unwrap();
    theirs();
    u.change("mine, changed");
    u.app.save();
    assert!(matches!(u.app.dialog, Some(Dialog::Changed(_))) && !u.app.is_saving());
    u.press("Keep working");
    assert!(!u.app.has_dialog() && u.app.studio.is_dirty());
    assert_eq!(read(&a).name, "theirs");
    // Nor by itself.
    u.app.settings.save_file = true;
    u.share(&mut roomy());
    assert!(!u.app.is_saving());
    u.wait(2);
    u.app.save();
    u.press("Replace it");
    u.until("saved", |a| !a.is_saving());
    assert_eq!((read(&a).notes.as_str(), u.app.studio.is_dirty()), ("mine, changed", false));
    // By itself again.
    u.change("mine, later");
    u.share(&mut roomy());
    u.until("saved", |a| !a.studio.is_dirty());
    assert_eq!(read(&a).notes, "mine, later");
    // One that was deleted does not come back unasked.
    std::fs::remove_file(&a).unwrap();
    u.change("mine, still later");
    u.share(&mut roomy());
    assert!(!u.app.is_saving() && !a.exists());
    u.save();
    assert!(a.exists());
    // The question also comes on the way to another design, which waits for the answer.
    u.app.settings.save_file = false;
    u.change("mine, last");
    theirs();
    u.app.open(design("B", "mullet"), None);
    u.press("Save");
    assert!(matches!(u.app.dialog, Some(Dialog::Changed(_))) && u.app.studio.doc.name == "A");
    u.press("Replace it");
    u.until("saved", |a| a.studio.doc.name == "B");
    assert_eq!(read(&a).notes, "mine, last");
    // Undo leads back to a design whose file is known as well.
    u.save_as(&b);
    u.app.swap(design("C", "mullet"), None);
    u.wait(2);
    u.undo();
    std::fs::write(&b, "{}").unwrap();
    u.change("b");
    u.app.save();
    assert!(matches!(u.app.dialog, Some(Dialog::Changed(_))));
}

#[test]
fn a_design_comes_back_unsaved_if_its_file_has_changed() {
    let dir = Folder::new("restart");
    let a = dir.file("a.tabard");
    let mut all = roomy();
    let mut u = User::new(design("A", "mullet"));
    u.save_as(&a);
    u.share(&mut all);
    let again = start(&all);
    assert_eq!((again.app.studio.file.as_ref(), again.app.studio.is_dirty()), (Some(&a), false));
    // As an older Tabard has stored it.
    let mut old = roomy();
    old.0 = all.0.clone();
    let mut session: serde_json::Value = serde_json::from_str(&all.0["session"]).unwrap();
    session.as_object_mut().unwrap().remove("written");
    old.0.insert("session".into(), session.to_string());
    assert!(!start(&old).app.studio.is_dirty());
    std::fs::write(&a, design("theirs", "lion_rampant").to_json()).unwrap();
    for stored in [&all, &old] {
        let mut again = start(stored);
        assert!(again.app.studio.is_dirty());
        again.app.save();
        assert!(matches!(again.app.dialog, Some(Dialog::Changed(_))));
    }
    std::fs::remove_file(&a).unwrap();
    let mut again = start(&all);
    assert!(again.app.studio.is_dirty());
    again.save();
    assert_eq!(read(&a).name, "A");
}

#[test]
fn a_full_storage_gives_up_the_oldest_versions_first() {
    let mut u = User::new(design("A", "mullet"));
    let mut all = Small(HashMap::new(), 400_000);
    for i in 0..5 {
        u.app.versions.keep(&large(&format!("version {i}"), 60_000), i);
    }
    u.share(&mut all);
    assert_eq!(u.app.versions.len(), 5);
    u.app.library.keep(&art("ship", 150_000));
    u.share(&mut all);
    assert!(start(&all).app.library.mine.len() == 1);
    let left = &all.0["versions"];
    assert!(left.contains("version 4") && !left.contains("version 0"));
    // What cannot fit in any case costs nothing else, and is tried again.
    let before = u.app.versions.len();
    u.app.library.keep(&art("fleet", 500_000));
    for _ in 0..2 {
        u.share(&mut all);
        assert_eq!((u.app.versions.len(), u.app.library.mine.len()), (before, 2));
        assert!(all.0["versions"].contains("version 4") && !all.0["collection"].contains("fleet"));
    }
    all.1 = 2_000_000;
    u.share(&mut all);
    assert!(all.0["collection"].contains("fleet"));
    // Storage that is switched off takes nothing, and nothing is thrown away for it.
    let mut none = Small(HashMap::new(), 0);
    u.change("changed");
    u.share(&mut none);
    assert_eq!(u.app.versions.len(), before);
}

#[test]
fn a_smaller_collection_makes_room_for_the_design() {
    let mut u = User::new(large("Large", 300_000));
    let mut all = Small(HashMap::new(), 400_000);
    u.app.library.keep(&art("ship", 150_000));
    for i in 0..3 {
        u.app.versions.keep(&large(&format!("version {i}"), 60_000), i);
    }
    let doc = std::mem::replace(&mut u.app.studio.doc, design("Small", "mullet"));
    u.app.studio.mark_saved(u.app.studio.doc.clone());
    u.share(&mut all);
    u.app.studio.doc = doc;
    u.app.studio.mark_saved(u.app.studio.doc.clone());
    u.share(&mut all);
    assert!(all.0["autosave"].contains("Small") && all.0["versions"].contains("version 0"));
    u.app.library.mine.clear();
    u.share(&mut all);
    u.share(&mut all);
    assert!(all.0["autosave"].contains("Large") && !all.0["versions"].contains("version 0"));
}

#[test]
fn a_design_too_large_to_be_kept_is_not_swapped_without_a_question() {
    let mut u = User::new(design("start", "mullet"));
    u.app.swap(large("Huge", 5_000_000), None);
    u.change("drawn");
    let huge = u.app.studio.design();
    u.app.swap(design("Norway", "lion_rampant"), None);
    assert!(matches!(u.app.dialog, Some(Dialog::Leave(_))) && u.app.studio.design() == huge);
    u.press("Keep working");
    assert_eq!((u.app.studio.doc.name.as_str(), u.app.has_dialog()), ("Huge", false));
    u.app.swap(design("Norway", "lion_rampant"), None);
    u.press("Don’t save");
    assert_eq!((u.app.studio.doc.name.as_str(), u.app.has_dialog()), ("Norway", false));
    // It goes on once the design is in a file.
    let dir = Folder::new("huge");
    let file = dir.file("huge.tabard");
    u.undo();
    u.app.studio.file = Some(file.clone());
    u.app.swap(design("Sweden", "lion_rampant"), None);
    u.press("Save");
    u.until("swapped", |a| a.studio.doc.name == "Sweden");
    assert_eq!(read(&file).notes, "drawn");
    // One that has a place is changed for another without a word.
    u.change("small");
    u.app.swap(design("Denmark", "lion_rampant"), None);
    assert!(!u.app.has_dialog() && u.app.studio.doc.name == "Denmark");
}

/// The list of one window holds what the other has done with a design last, and with which file.
#[test]
fn a_design_saved_in_one_window_opens_with_its_file_in_the_other() {
    let dir = Folder::new("two-windows");
    let file = dir.file("lion.tabard");
    let mut all = roomy();
    let mut a = User::new(design("A", "mullet"));
    a.save_as(&file);
    let mut b = start(&all);
    let id = a.app.studio.design();
    for notes in ["one", "two"] {
        a.change(notes);
        a.share(&mut all);
        b.share(&mut all);
        assert_eq!(b.app.recents.get(id).unwrap().doc.notes, notes);
    }
    a.save();
    a.share(&mut all);
    b.share(&mut all);
    let open = |u: &mut User| {
        let doc = u.app.recents.get(id).unwrap().doc.clone();
        u.app.open(doc, Some(id));
        u.wait(2);
        assert_eq!((u.app.studio.file.as_ref(), u.app.studio.is_dirty()), (Some(&file), false));
        u.app.studio.doc.notes.clone()
    };
    assert_eq!(open(&mut b), "two");
    // It goes back to a state that the other window has seen.
    b.app.open(design("B", "mullet"), None);
    a.change("one");
    a.save();
    a.share(&mut all);
    b.share(&mut all);
    assert_eq!(open(&mut b), "one");
    assert_eq!(open(&mut start(&all)), "one");
}

#[test]
fn a_file_that_cannot_be_written_is_complained_about_once() {
    let dir = Folder::new("read-only");
    let file = dir.file("a.tabard");
    let mut u = User::new(design("A", "mullet"));
    u.save_as(&file);
    let allow = |on: bool| {
        let mut p = std::fs::metadata(&file).unwrap().permissions();
        p.set_readonly(!on);
        std::fs::set_permissions(&file, p).unwrap();
    };
    allow(false);
    u.app.settings.save_file = true;
    u.change("changed");
    let said = |u: &mut User, by_user: bool| {
        u.app.take_error();
        if by_user { u.app.save() } else { u.share(&mut roomy()) }
        assert!(u.app.is_saving());
        u.until("tried", |a| !a.is_saving());
        u.app.take_error().is_some()
    };
    assert_eq!([false, false, true, false].map(|by_user| said(&mut u, by_user)), [true, false, true, false]);
    // It is still tried, and works again by itself.
    allow(true);
    assert!(!said(&mut u, false) && !u.app.studio.is_dirty());
    assert_eq!(read(&file).notes, "changed");
    allow(false);
    u.change("changed again");
    assert!(said(&mut u, false));
    allow(true);
}
