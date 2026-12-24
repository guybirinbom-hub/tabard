//! What survives between runs: the design on the desk, and earlier states of designs.

use crate::app::App;
use crate::theme::{self, tones};
use crate::widgets::{dialog_width, heading, tile};
use eframe::egui::{self, vec2, Ui};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};
use tabard_core::Document;

/// How the last run ended. The design itself is stored beside this.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    /// File the design belongs to.
    pub path: Option<String>,
    pub unsaved: bool,
    /// False until the app is closed in an orderly way.
    pub closed: bool,
    /// Number of the design; see [`crate::studio::new_design`]. Zero: not known.
    pub design: u64,
    /// Hash of what was in the file when it was last read or written. Zero: not known.
    pub written: u64,
}

impl Session {
    /// As it is stored, or without the number, which other windows may cause to change.
    pub fn text(&self, numbered: bool) -> String {
        let design = if numbered { self.design } else { 0 };
        serde_json::to_string(&Session { design, ..self.clone() }).unwrap_or_default()
    }
}

/// A design as it was at some time.
#[derive(Clone, Serialize, Deserialize)]
pub struct Version {
    /// Seconds since 1970.
    pub when: u64,
    pub name: String,
    json: String,
    /// Number of the design it is a state of, or zero.
    #[serde(default)]
    design: u64,
    /// Of `json`.
    #[serde(skip)]
    hash: u64,
}

/// Earlier states, newest first, limited so that they fit into a browser's storage too.
#[derive(Clone, Default)]
pub struct Versions {
    list: Vec<Version>,
    /// Not stored yet.
    pub changed: bool,
}

const MOST: usize = 24;
/// Limit in bytes of JSON for all of them together.
const BYTES: usize = if cfg!(target_arch = "wasm32") { 1_200_000 } else { 9_000_000 };
/// The most for a single one.
const LARGEST: usize = if cfg!(target_arch = "wasm32") { 750_000 } else { BYTES / 2 };

impl Versions {
    pub fn load(json: Option<String>) -> Versions {
        let mut v = Versions { list: json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default(), changed: false };
        v.trim();
        v.list.iter_mut().for_each(|v| v.hash = hash(&v.json));
        v
    }

    pub fn save(&mut self) -> String {
        self.changed = false;
        serde_json::to_string(&self.list).unwrap_or_default()
    }

    /// Keeps a design unless it is the newest one already.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn keep(&mut self, doc: &Document, now: u64) {
        self.keep_of(doc, now, 0);
    }

    /// Keeps a state of the design with the given number. False if it is too large for that.
    pub fn keep_of(&mut self, doc: &Document, now: u64, design: u64) -> bool {
        // Writing out large artwork takes long, so do not even begin.
        if doc.assets.values().map(|a| a.body.len()).sum::<usize>() > LARGEST {
            return false;
        }
        let Ok(json) = serde_json::to_string(doc) else { return false };
        if json.len() > LARGEST {
            return false;
        }
        if let Some(first) = self.list.first_mut().filter(|v| v.json == json) {
            if design != 0 && first.design != design {
                first.design = design;
                self.changed = true;
            }
            return true;
        }
        // The same state further down is of no use any more.
        self.list.retain(|v| v.json != json);
        self.list.insert(0, Version { when: now, name: doc.name.clone(), hash: hash(&json), json, design });
        self.trim();
        self.changed = true;
        true
    }

    /// Takes in what another window has kept.
    pub fn adopt(&mut self, json: Option<String>) {
        let theirs = Versions::load(json).list;
        let before: Vec<u64> = self.list.iter().map(|v| v.hash).collect();
        self.list.extend(theirs);
        self.list.sort_by_key(|v| std::cmp::Reverse(v.when));
        let mut seen = std::collections::HashSet::new();
        self.list.retain(|v| seen.insert(v.json.clone()));
        self.trim();
        // Two tabs would otherwise answer each other for ever.
        self.changed |= !self.list.iter().map(|v| v.hash).eq(before);
    }

    /// Makes room for something more important. False if there is nothing left to give.
    pub fn drop_oldest(&mut self) -> bool {
        let any = self.list.pop().is_some();
        self.changed |= any;
        any
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    fn trim(&mut self) {
        let mut room = BYTES;
        let fits = self.list.iter().take(MOST).take_while(|v| {
            let ok = v.json.len() <= room;
            room = room.saturating_sub(v.json.len());
            ok
        });
        let n = fits.count();
        self.list.truncate(n);
    }
}

fn hash(text: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// A number that no other window comes up with.
#[cfg(not(target_arch = "wasm32"))]
pub fn random() -> u64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(std::process::id())
}

/// There the standard library has no source of chance.
#[cfg(target_arch = "wasm32")]
pub fn random() -> u64 {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = Math, js_name = random)]
        fn math_random() -> f64;
    }
    (math_random() * (1u64 << 53) as f64) as u64
}

#[cfg(not(target_arch = "wasm32"))]
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(target_arch = "wasm32")]
pub fn now() -> u64 {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = Date, js_name = now)]
        fn date_now() -> f64;
    }
    (date_now() / 1000.0) as u64
}

/// "5 minutes ago".
fn ago(seconds: u64) -> String {
    let (n, unit) = match seconds {
        0..=59 => return "Just now".into(),
        60..=3599 => (seconds / 60, "minute"),
        3600..=86_399 => (seconds / 3600, "hour"),
        86_400..=172_799 => return "Yesterday".into(),
        _ => (seconds / 86_400, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

/// Content of the "Earlier versions" window. True when it should close.
pub fn window(app: &mut App, ui: &mut Ui) -> bool {
    dialog_width(ui, 560.0);
    heading(ui, "Earlier versions");
    let mut chosen = None;
    if app.versions.list.is_empty() {
        ui.label("Nothing here yet. Tabard keeps a copy each time you save, open another design, or have worked for ten minutes.");
    } else {
        ui.weak("How your designs looked before. Click one to put it back; you can undo that.");
        let App { versions, studio, thumbs, .. } = &mut *app;
        let (this, others): (Vec<_>, Vec<_>) = versions.list.iter().partition(|v| v.design == studio.design());
        let room = (ui.ctx().content_rect().height() - 220.0).clamp(160.0, 470.0);
        egui::ScrollArea::vertical().max_height(room).show(ui, |ui| {
            for (title, list) in [("Of this design", this), ("Of other designs", others)] {
                if !list.is_empty() {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(title).font(theme::heading(15.0)).color(tones(ui).weak));
                    chosen = pictures(thumbs, ui, &list).or(chosen.take());
                }
            }
        });
    }
    ui.add_space(8.0);
    let mut close = ui.add(egui::Button::new("Close").min_size(vec2(0.0, 32.0))).clicked();
    if let Some((doc, design)) = chosen {
        // One kept by an older Tabard has no number.
        let design = if design == 0 { app.recents.find(&doc) } else { Some(design) };
        app.styles.close_views();
        app.swap(doc, design);
        app.canvas.fit();
        crate::panels::start::leave(app);
        close = true;
    }
    close
}

/// Returns the design that was clicked, and its number.
fn pictures(thumbs: &mut crate::preview::Thumbs, ui: &mut Ui, list: &[&Version]) -> Option<(Document, u64)> {
    let time = now();
    let cols = (ui.available_width() / 130.0).floor().max(2.0);
    let size = (ui.available_width() + 8.0) / cols - 8.0;
    let mut chosen = None;
    for chunk in list.chunks(cols as usize) {
        ui.horizontal(|ui| {
            for v in chunk {
                ui.vertical(|ui| {
                    ui.set_width(size);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let tex = thumbs.live(&format!("version:{:x}", v.hash), 0, 220, || Document::from_json(&v.json).unwrap_or_default());
                    let name = if v.name.trim().is_empty() { "Unnamed" } else { &v.name };
                    if tile(ui, tex.as_ref(), name, size, false).clicked() {
                        chosen = Document::from_json(&v.json).ok().map(|d| (d, v.design));
                    }
                    ui.vertical_centered(|ui| ui.label(egui::RichText::new(ago(time.saturating_sub(v.when))).font(theme::bold(12.0)).color(tones(ui).weak)));
                });
            }
        });
        ui.add_space(4.0);
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(n: &str) -> Document {
        Document { name: n.into(), ..Default::default() }
    }

    #[test]
    fn versions_are_unique_and_few() {
        let mut v = Versions::default();
        v.keep(&named("a"), 1);
        v.keep(&named("a"), 2);
        v.keep(&named("b"), 3);
        v.keep(&named("a"), 4);
        assert_eq!(v.list.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        for i in 0..100 {
            v.keep(&named(&i.to_string()), i);
        }
        assert_eq!(v.list.len(), MOST);
        let again = Versions::load(Some(v.save()));
        assert_eq!(again.list.len(), MOST);
        assert_eq!(again.list[0].name, "99");
        assert!(Versions::load(Some("{".into())).list.is_empty());
    }

    #[test]
    fn two_windows_keep_the_versions_of_both() {
        let (mut a, mut b) = (Versions::default(), Versions::default());
        a.keep(&named("both"), 1);
        b.adopt(Some(a.save()));
        a.keep(&named("a"), 2);
        b.keep(&named("b"), 3);
        b.adopt(Some(a.save()));
        assert_eq!(b.list.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["b", "a", "both"]);
    }

    #[test]
    fn big_designs_do_not_fill_the_storage() {
        let mut v = Versions::default();
        for i in 0..10 {
            v.keep(&Document { notes: "x".repeat(BYTES * 4 / 15), ..named(&i.to_string()) }, i);
        }
        assert_eq!(v.list.len(), 3);
        v.keep(&Document { notes: "x".repeat(BYTES), ..named("huge") }, 99);
        assert_eq!(v.list[0].name, "9");
    }

    #[test]
    fn ages_read_naturally() {
        assert_eq!(ago(5), "Just now");
        assert_eq!(ago(61), "1 minute ago");
        assert_eq!(ago(7300), "2 hours ago");
        assert_eq!(ago(90_000), "Yesterday");
        assert_eq!(ago(260_000), "3 days ago");
    }

    #[test]
    fn it_is_known_whether_a_design_was_kept() {
        let mut v = Versions::default();
        assert!(v.keep_of(&named("a"), 1, 7) && v.keep_of(&named("a"), 2, 7));
        assert!(!v.keep_of(&Document { notes: "x".repeat(BYTES / 2), ..named("huge") }, 3, 8));
        let art = tabard_core::CustomArt { body: "x".repeat(BYTES / 2 + 1).into(), ..Default::default() };
        assert!(!v.keep_of(&Document { assets: [("art1".to_string(), art)].into(), ..named("huge") }, 3, 8));
        assert_eq!(Versions::load(Some(v.save())).list[0].design, 7);
        // The same news twice is none.
        let same = v.save();
        v.adopt(Some(same));
        assert!(!v.changed);
    }
}
