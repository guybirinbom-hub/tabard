//! What survives between runs: the design on the desk, and earlier states of designs.

use crate::app::App;
use crate::theme::{self, tones};
use crate::widgets::{dialog_width, heading, tile};
use eframe::egui::{self, vec2, Ui};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};
use tabard_core::Document;

/// How the last run ended. The design itself is stored beside this.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    /// File the design belongs to.
    pub path: Option<String>,
    pub unsaved: bool,
    /// False until the app is closed in an orderly way.
    pub closed: bool,
}

/// A design as it was at some time.
#[derive(Clone, Serialize, Deserialize)]
pub struct Version {
    /// Seconds since 1970.
    pub when: u64,
    pub name: String,
    json: String,
}

/// Earlier states, newest first, limited so that they fit into a browser's storage too.
#[derive(Default)]
pub struct Versions {
    list: Vec<Version>,
    /// Not stored yet.
    pub changed: bool,
}

const MOST: usize = 24;
const BYTES: usize = 1_500_000;

impl Versions {
    pub fn load(json: Option<String>) -> Versions {
        let mut v = Versions { list: json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default(), changed: false };
        v.trim();
        v
    }

    pub fn save(&mut self) -> String {
        self.changed = false;
        serde_json::to_string(&self.list).unwrap_or_default()
    }

    /// Keeps a design unless it is the newest one already.
    pub fn keep(&mut self, doc: &Document, now: u64) {
        let Ok(json) = serde_json::to_string(doc) else { return };
        if self.list.first().is_some_and(|v| v.json == json) || json.len() > BYTES / 2 {
            return;
        }
        // The same state further down is of no use any more.
        self.list.retain(|v| v.json != json);
        self.list.insert(0, Version { when: now, name: doc.name.clone(), json });
        self.trim();
        self.changed = true;
    }

    /// Takes in what another window has kept.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn adopt(&mut self, json: Option<String>) {
        let theirs = Versions::load(json).list;
        self.list.extend(theirs);
        self.list.sort_by_key(|v| std::cmp::Reverse(v.when));
        let mut seen = std::collections::HashSet::new();
        self.list.retain(|v| seen.insert(v.json.clone()));
        self.trim();
        self.changed = true;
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
        let (this, others): (Vec<_>, Vec<_>) = versions.list.iter().partition(|v| v.name == studio.doc.name);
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
    if let Some(doc) = chosen {
        app.styles.close_views();
        app.swap(doc);
        app.canvas.fit();
        crate::panels::start::leave(app);
        close = true;
    }
    close
}

/// Returns the design that was clicked.
fn pictures(thumbs: &mut crate::preview::Thumbs, ui: &mut Ui, list: &[&Version]) -> Option<Document> {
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
                    let mut h = std::hash::DefaultHasher::new();
                    v.json.hash(&mut h);
                    let tex = thumbs.live(&format!("version:{:x}", h.finish()), 0, 220, || Document::from_json(&v.json).unwrap_or_default());
                    let name = if v.name.trim().is_empty() { "Unnamed" } else { &v.name };
                    if tile(ui, tex.as_ref(), name, size, false).clicked() {
                        chosen = Document::from_json(&v.json).ok();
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
            v.keep(&Document { notes: "x".repeat(400_000), ..named(&i.to_string()) }, i);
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
}
