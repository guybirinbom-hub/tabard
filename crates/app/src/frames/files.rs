//! Designs, their files, and what is kept of them without a file.

use super::*;
use crate::app::{name_id, Dialog};
use std::path::PathBuf;

/// A folder of its own for one test.
pub(super) struct Folder(PathBuf);

impl Folder {
    pub(super) fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("tabard-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    pub(super) fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn design(name: &str, charge: &str) -> Document {
    Document::new(name, "heater", Coat::plain("azure").with(Layer::charge(charge, "or").at(0.5, 0.5, 0.6)))
}

fn charge_in(d: &Document) -> &str {
    let LayerKind::Charges(g) = &d.coat.layers[0].kind else { panic!("no charge") };
    &g.charge
}

pub(super) fn read(file: &PathBuf) -> Document {
    Document::from_json(&std::fs::read_to_string(file).unwrap()).unwrap()
}

impl User {
    /// Waits for work with files, which other threads do.
    pub(super) fn until(&mut self, what: &str, done: impl Fn(&App) -> bool) {
        for _ in 0..1000 {
            if done(&self.app) {
                return;
            }
            self.wait(1);
        }
        panic!("never {what}");
    }

    pub(super) fn save(&mut self) {
        self.app.save();
        self.until("saved", |a| !a.is_saving());
    }

    /// As if the place had been chosen in the window for that.
    pub(super) fn save_as(&mut self, file: &std::path::Path) {
        self.app.studio.file = Some(file.into());
        self.save();
    }

    pub(super) fn undo(&mut self) {
        let ctx = self.ctx.clone();
        commands::run(&mut self.app, &ctx, Action::Undo);
        self.wait(2);
    }

    /// The safety copy that is made every few seconds.
    fn safety_copy(&mut self) {
        self.app.settings.safety = 3600;
        eframe::App::save(&mut self.app, &mut Store::default());
    }

    pub(super) fn change(&mut self, notes: &str) {
        self.app.studio.doc.notes = notes.into();
        self.wait(2);
    }

    pub(super) fn press(&mut self, label: &str) {
        self.wait(3);
        let at = self.find(label);
        self.click(at);
        self.wait(2);
    }

    /// Clicks what is furthest down of all that is called `label`.
    fn press_lowest(&mut self, label: &str) {
        self.ctx.enable_accesskit();
        self.frame();
        let nodes = self.frame().map(|t| t.nodes).unwrap_or_default();
        self.ctx.disable_accesskit();
        let hits = nodes.iter().filter(|(_, n)| n.label() == Some(label)).filter_map(|(_, n)| n.bounds());
        let b = hits.max_by(|a, b| a.y0.total_cmp(&b.y0)).expect("something of that name");
        self.click(pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0));
        self.wait(2);
    }

    /// Names and notes of the user's designs.
    pub(super) fn entries(&self) -> Vec<(String, String)> {
        let mut all: Vec<_> = self.app.recents.list.iter().map(|r| (r.doc.name.clone(), r.doc.notes.clone())).collect();
        all.sort();
        all
    }
}

pub(super) fn pair(name: &str, notes: &str) -> (String, String) {
    (name.into(), notes.into())
}

#[test]
fn undo_across_designs_keeps_files_apart() {
    let dir = Folder::new("undo");
    let (a, b) = (dir.file("a.tabard"), dir.file("b.tabard"));
    let mut u = User::new(design("A", "lion_rampant"));
    u.save_as(&a);
    u.app.swap(design("B", "mullet"), None);
    u.wait(2);
    assert_eq!(u.app.studio.file, None);
    u.save_as(&b);
    u.undo();
    assert_eq!((charge_in(&u.app.studio.doc), u.app.studio.file.as_ref()), ("lion_rampant", Some(&a)));
    u.change("changed");
    u.save();
    assert_eq!((charge_in(&read(&a)), read(&a).notes.as_str(), charge_in(&read(&b))), ("lion_rampant", "changed", "mullet"));
}

#[test]
fn files_written_at_the_same_time_are_kept_apart() {
    let dir = Folder::new("quick");
    let mut u = User::new(design("A", "lion_rampant"));
    let mut all = vec![];
    for i in 0..5 {
        let file = dir.file(&format!("{i}.tabard"));
        u.app.swap(Document { notes: i.to_string(), ..design("A", "mullet") }, None);
        u.app.studio.file = Some(file.clone());
        u.app.save();
        all.push((u.app.studio.design(), file));
    }
    u.until("saved", |a| !a.is_saving());
    for (i, (id, file)) in all.iter().enumerate().rev() {
        assert_eq!((u.app.studio.design(), u.app.studio.file.as_ref(), u.app.studio.is_dirty()), (*id, Some(file), false), "{i}");
        assert_eq!(read(file).notes, i.to_string());
        assert_eq!(u.app.recents.get(*id).unwrap().path.as_deref(), Some(&*file.to_string_lossy()));
        u.undo();
    }
}

#[test]
fn saving_before_the_same_file_is_opened_again_keeps_the_changes() {
    let dir = Folder::new("again");
    let a = dir.file("a.tabard");
    let mut u = User::new(design("A", "mullet"));
    u.save_as(&a);
    u.change("changed");
    u.app.files.open_path(a.clone());
    u.until("asked", |a| a.has_dialog());
    u.press("Save");
    u.until("saved", |a| !a.studio.is_dirty() && !a.has_dialog());
    u.wait(5);
    assert_eq!((u.app.studio.doc.notes.as_str(), read(&a).notes.as_str()), ("changed", "changed"));
    assert_eq!(u.app.studio.file, Some(a.clone()));
    assert_eq!(u.entries(), [pair("A", "changed")]);
    // Without saving, the file comes back, and the changes stay on the list.
    u.change("changed again");
    u.app.files.open_path(a.clone());
    u.until("asked", |a| a.has_dialog());
    u.press("Don’t save");
    assert_eq!(u.app.studio.doc.notes, "changed");
    assert_eq!(u.entries(), [pair("A", "changed"), pair("A", "changed again")]);
}

#[test]
fn unwanted_changes_do_not_get_into_the_file() {
    let dir = Folder::new("unwanted");
    let a = dir.file("a.tabard");
    let mut u = User::new(design("A", "mullet"));
    u.save_as(&a);
    u.app.settings.save_file = true;
    u.change("wanted");
    u.safety_copy();
    u.until("saved", |a| !a.studio.is_dirty());
    assert_eq!(read(&a).notes, "wanted");
    u.change("unwanted");
    u.app.open(design("B", "lion_rampant"), None);
    assert!(u.app.has_dialog());
    u.safety_copy();
    u.wait(30);
    assert_eq!(read(&a).notes, "wanted");
    u.app.dialog = None;
    // The window is closed.
    let mut input = RawInput::default();
    let window = input.viewports.entry(egui::ViewportId::ROOT).or_default();
    window.events.push(egui::ViewportEvent::Close);
    window.minimized = Some(true);
    let (app, frame) = (&mut u.app, &mut u.frame);
    let out = u.ctx.run_logic(&input, |ctx| app.logic(ctx, frame));
    let asked = &out.viewport_commands[&egui::ViewportId::ROOT];
    assert!(asked.contains(&egui::ViewportCommand::CancelClose) && asked.contains(&egui::ViewportCommand::Minimized(false)), "{asked:?}");
    assert!(matches!(u.app.dialog, Some(Dialog::Leave(_))));
    u.press("Don’t save");
    u.safety_copy();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(read(&a).notes, "wanted");
}

#[test]
fn a_copy_and_its_original_are_both_kept() {
    let mut u = User::new(design("A", "mullet"));
    u.change("drawn");
    u.safety_copy();
    let ctx = u.ctx.clone();
    commands::run(&mut u.app, &ctx, Action::SaveCopy);
    u.wait(2);
    u.change("in the copy");
    u.safety_copy();
    assert_eq!(u.entries(), [pair("A", "drawn"), pair("A copy", "in the copy")]);
}

#[test]
fn designs_of_the_same_name_are_not_mixed_up() {
    let dir = Folder::new("same");
    let (a, b) = (dir.file("lion.tabard"), dir.file("star.tabard"));
    let mut u = User::new(design("Blank shield", "lion_rampant"));
    u.save_as(&a);
    u.app.open(design("Blank shield", "mullet"), None);
    u.wait(2);
    u.save_as(&b);
    let ctx = u.ctx.clone();
    commands::run(&mut u.app, &ctx, Action::Versions);
    u.settle();
    // Below the one of this design.
    u.press_lowest("Blank shield");
    assert_eq!((charge_in(&u.app.studio.doc), u.app.studio.file.as_ref()), ("lion_rampant", None));
    u.safety_copy();
    assert_eq!(u.app.recents.list.len(), 2);
    assert_eq!(charge_in(&read(&b)), "mullet");
}

#[test]
fn undoing_a_restored_version_leaves_the_other_design_on_the_list() {
    let mut u = User::new(design("B", "mullet"));
    u.change("b");
    let b = (u.app.studio.doc.clone(), u.app.studio.design());
    u.safety_copy();
    u.app.open(design("A", "lion_rampant"), None);
    u.press("Don’t save");
    u.change("a");
    u.safety_copy();
    u.app.swap(b.0, Some(b.1));
    u.wait(2);
    u.safety_copy();
    u.undo();
    u.change("a, changed");
    u.safety_copy();
    assert_eq!(u.entries(), [pair("A", "a, changed"), pair("B", "b")]);
}

#[test]
fn designs_on_the_list_still_know_their_file() {
    let dir = Folder::new("list");
    let a = dir.file("a.tabard");
    let mut u = User::new(design("A", "mullet"));
    u.save_as(&a);
    let id = u.app.studio.design();
    u.change("changed");
    u.app.open(design("B", "lion_rampant"), None);
    u.press("Don’t save");
    let entry = |u: &User| u.app.recents.get(id).unwrap().doc.clone();
    let doc = entry(&u);
    u.app.open(doc, Some(id));
    assert_eq!((u.app.studio.file.as_ref(), u.app.studio.is_dirty()), (Some(&a), true));
    u.save();
    assert_eq!(read(&a).notes, "changed");
    // Not if somebody else has written there meanwhile.
    u.app.open(design("C", "lion_rampant"), None);
    std::fs::write(&a, design("other", "mullet").to_json()).unwrap();
    let doc = entry(&u);
    u.app.open(doc, Some(id));
    assert_eq!((u.app.studio.doc.name.as_str(), u.app.studio.file.as_ref()), ("A", None));
}

#[test]
fn an_earlier_state_does_not_replace_another_design() {
    let dir = Folder::new("earlier");
    let b = dir.file("b.tabard");
    let mut u = User::new(design("B", "mullet"));
    u.change("early");
    let early = u.app.studio.doc.clone();
    u.change("late");
    u.save_as(&b);
    let id = u.app.studio.design();
    u.app.open(design("A", "lion_rampant"), None);
    u.wait(2);
    u.app.swap(early, Some(id));
    u.wait(2);
    assert_eq!(u.app.studio.file, None);
    u.safety_copy();
    u.undo();
    assert_eq!(u.app.recents.get(id).unwrap().doc.notes, "late");
    // Opened without having been changed, it is as saved as before.
    let doc = u.app.recents.get(id).unwrap().doc.clone();
    u.app.open(doc, Some(id));
    assert_eq!((u.app.studio.file.as_ref(), u.app.studio.is_dirty()), (Some(&b), false));
}

#[test]
fn a_design_that_outgrew_the_list_keeps_its_file() {
    let dir = Folder::new("large");
    let a = dir.file("a.tabard");
    let mut u = User::new(design("A", "mullet"));
    u.save_as(&a);
    let id = u.app.studio.design();
    let art = CustomArt { body: "x".repeat(4_000_000).into(), ..Default::default() };
    u.app.studio.doc.assets.insert("art1".into(), art);
    u.app.studio.doc.coat.layers.push(Layer::charge("custom:art1", "or"));
    u.save();
    let small = u.app.recents.get(id).unwrap().doc.clone();
    assert!(small.assets.is_empty());
    u.app.open(small, Some(id));
    assert_eq!((u.app.studio.design(), u.app.studio.file.as_ref()), (id, None));
    assert_eq!(read(&a).assets.len(), 1);
}

#[test]
fn leftover_artwork_does_not_make_a_saved_design_look_changed() {
    let dir = Folder::new("leftover");
    let a = dir.file("a.tabard");
    let mut u = User::new(design("A", "mullet"));
    u.app.studio.doc.assets.insert("art1".into(), CustomArt { body: "<path/>".into(), ..Default::default() });
    u.save_as(&a);
    let id = u.app.studio.design();
    u.app.open(design("B", "lion_rampant"), None);
    let doc = u.app.recents.get(id).unwrap().doc.clone();
    u.app.open(doc, Some(id));
    assert_eq!((u.app.studio.file.as_ref(), u.app.studio.is_dirty()), (Some(&a), false));
}

#[test]
fn windows_open_over_the_view_of_a_design_in_use() {
    let mut u = User::new(design("A", "mullet"));
    let ctx = u.ctx.clone();
    u.app.in_use.open = true;
    commands::run(&mut u.app, &ctx, Action::Artwork);
    u.press("Close");
    assert!(!u.app.panels.charges.credits_open && u.app.in_use.open);
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path fill="#c00" d="M0 0h10v10z"/></svg>"##;
    panels::import::open(&mut u.app, &ctx, "flag.svg", svg);
    u.press("Add to the design");
    assert!(u.app.panels.import.is_none() && !u.app.in_use.open);
    assert_eq!(u.app.studio.doc.coat.layers.len(), 2);
    u.app.in_use.open = true;
    commands::run(&mut u.app, &ctx, Action::New);
    assert!(!u.app.in_use.open && u.app.tool == Tool::Start);
    u.wait(2);
    assert!(u.ctx.read_response(name_id()).is_some());
}
