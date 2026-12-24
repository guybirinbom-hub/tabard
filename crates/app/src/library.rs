//! The user's own collection (favourites, recent charges, imported art) and putting things from it
//! on the design: in a free place, in a colour that shows.

use crate::app::App;
use crate::merge::lists;
use eframe::egui::{pos2, Rect};
use serde::{Deserialize, Serialize};
use tabard_core::suggest::{ink_on, Site, Spot};
use tabard_core::{Arrangement, ChargeGroup, Coat, CoatStep, CustomArt, Document, Fill, Ink, Layer, LayerKind};

/// Where the collection is kept between sessions.
pub const STORE: &str = "collection";
/// Size of a charge that is dropped on the design.
pub const DROPPED: f64 = 0.34;
const MAX_RECENT: usize = 24;
const MAX_MINE: usize = 200;
/// Limit in bytes of the user's own artwork. Browsers give an app about five
/// megabytes for everything.
const BYTES: usize = if cfg!(target_arch = "wasm32") { 1_000_000 } else { 20_000_000 };

/// What belongs to the user rather than to one design.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct Library {
    pub favourites: Vec<String>,
    pub recent: Vec<String>,
    /// Imported and drawn artwork, newest first.
    pub mine: Vec<CustomArt>,
    pub fonts: Vec<String>,
}

impl Library {
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Library {
        storage.and_then(|s| s.get_string(STORE)).and_then(|s| Library::from_json(&s)).unwrap_or_default()
    }

    pub fn from_json(json: &str) -> Option<Library> {
        serde_json::from_str(json).ok()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    #[cfg(test)]
    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string(STORE, self.to_json());
    }

    /// Takes in what another window has stored since `base` was.
    pub fn merge(&mut self, base: &Library, theirs: &Library) {
        let ids = |base: &[String], ours: &[String], theirs: &[String]| lists(base, ours, theirs, |id| id);
        self.favourites = ids(&base.favourites, &self.favourites, &theirs.favourites);
        self.recent = ids(&base.recent, &self.recent, &theirs.recent);
        self.recent.truncate(MAX_RECENT);
        self.fonts = ids(&base.fonts, &self.fonts, &theirs.fonts);
        // Even if it is more than would be taken in one by one: nobody is there to choose.
        self.mine = lists(&base.mine, &self.mine, &theirs.mine, |art| &art.body);
    }

    pub fn used(&mut self, id: &str) {
        if id.starts_with("custom:") {
            return;
        }
        self.recent.retain(|r| r != id);
        self.recent.insert(0, id.into());
        self.recent.truncate(MAX_RECENT);
    }

    /// Keeps artwork for other designs. The same picture is kept once. False if there is no room for
    /// it: nothing else is thrown away to make some.
    pub fn keep(&mut self, art: &CustomArt) -> bool {
        let others = || self.mine.iter().filter(|m| m.body != art.body);
        if others().count() >= MAX_MINE || others().map(|m| m.body.len()).sum::<usize>() + art.body.len() > BYTES {
            return false;
        }
        self.mine.retain(|m| m.body != art.body);
        self.mine.insert(0, art.clone());
        true
    }
}

pub fn flip(list: &mut Vec<String>, id: &str) {
    match list.iter().position(|f| f == id) {
        Some(i) => {
            list.remove(i);
        }
        None => list.insert(0, id.into()),
    }
}

/// Stores artwork in the design, or finds it there, and gives its charge id.
pub fn asset(doc: &mut Document, art: &CustomArt) -> String {
    if let Some((key, _)) = doc.assets.iter().find(|(_, a)| *a == art) {
        return format!("custom:{key}");
    }
    let key = (1..).map(|i| format!("art{i}")).find(|k| !doc.assets.contains_key(k)).expect("endless");
    doc.assets.insert(key.clone(), art.clone());
    format!("custom:{key}")
}

/// The design as it is written to a file: without artwork that nothing in it refers to any more.
/// The open one keeps that, for undo.
pub fn for_file(doc: &Document) -> Document {
    let mut out = Document { assets: Default::default(), ..doc.clone() };
    let text = out.to_json();
    let named = |key: &str| serde_json::to_string(&format!("custom:{key}")).is_ok_and(|id| text.contains(&id));
    out.assets = doc.assets.iter().filter(|(key, _)| named(key)).map(|(key, art)| (key.clone(), art.clone())).collect();
    out
}

/// Looks up where things are, from the last drawn picture; `None` before the first one. In the
/// gallery, where the canvas may never have been drawn, it is worked out on the spot.
pub fn with_site<R>(app: &App, f: impl FnOnce(&Site) -> R) -> Option<R> {
    let doc = &app.studio.doc;
    if app.tool == crate::panels::Tool::Start {
        return Some(f(&Site::new(doc, &tabard_core::render(doc, &Default::default()), &app.studio.path)));
    }
    let out = &app.preview.picture.as_ref()?.output;
    Some(f(&Site::new(doc, out, &app.studio.path)))
}

/// Free place in the active coat, and a colour for it.
pub fn free_place(app: &App) -> (Spot, Ink) {
    with_site(app, |s| {
        let spot = s.free_spot();
        (spot, s.ink_on(&s.under(spot.x, spot.y, spot.size)))
    })
    .unwrap_or((Spot { x: 0.5, y: 0.5, size: 0.6 }, "or".into()))
}

/// Adds a charge in the given arrangement at a place in some arms, or in a free place of those being
/// worked on.
pub fn place_charge(app: &mut App, id: &str, arrangement: &Arrangement, at: Option<(Vec<CoatStep>, Spot)>) {
    let group = arrangement.kind != "single";
    let strewn = arrangement.kind == "semy";
    let empty = app.studio.coat().layers.iter().all(|l| matches!(l.kind, LayerKind::Ordinary(_)) || !l.visible);
    let free = at.is_none();
    let mut spot = match at {
        Some((path, spot)) => {
            app.studio.work_in(path);
            spot
        }
        None => free_place(app).0,
    };
    if !free {
        // As chosen.
    } else if group && (empty || strewn) {
        spot = Spot { x: 0.5, y: 0.5, size: 0.9 };
    } else if group {
        spot.size = (spot.size * 1.15).max(0.4);
    }
    let under = with_site(app, |s| s.under(spot.x, spot.y, if group { 1.0 } else { spot.size })).unwrap_or_default();
    let mut g = ChargeGroup {
        charge: id.into(),
        fill: Fill::from(ink_on(&app.studio.doc, &under)),
        arrangement: arrangement.clone(),
        ..Default::default()
    };
    (g.transform.x, g.transform.y, g.transform.size) = (spot.x, spot.y, spot.size);
    // On a field of metal and colour no single tincture shows everywhere.
    g.counterchanged = free && hidden(app, &g.fill, &under) && app.studio.coat().parts.len() == 2;
    app.library.used(id);
    let mut layer = Layer::new(LayerKind::Charges(g));
    layer.name = own_name(&app.studio.doc, id);
    app.studio.add(layer);
    if strewn {
        // Part of the field, so under everything else.
        let id = app.studio.selected_layer().map(|l| l.id);
        let layers = &mut app.studio.coat_mut().layers;
        if let Some(i) = layers.iter().position(|l| Some(l.id) == id) {
            layers[..=i].rotate_right(1);
        }
    }
}

/// Imported artwork has no entry in the catalogue, so its layer carries the name.
fn own_name(doc: &Document, id: &str) -> String {
    id.strip_prefix("custom:").and_then(|k| doc.assets.get(k)).map(|a| a.name.clone()).unwrap_or_default()
}

fn hidden(app: &App, fill: &Fill, under: &[Fill]) -> bool {
    let p = &app.studio.doc.palette;
    let c = p.resolve(fill.main_ink());
    under.iter().any(|u| c.contrast(p.resolve(u.main_ink())) < 2.0)
}

/// Swaps the charge of the selected layer and keeps everything else.
pub fn replace_charge(app: &mut App, id: &str) {
    let Some(LayerKind::Charges(g)) = app.studio.selected_layer().map(|l| &l.kind) else { return };
    let old = g.charge.clone();
    let (was, now) = (own_name(&app.studio.doc, &old), own_name(&app.studio.doc, id));
    let Some(l) = app.studio.selected_layer_mut().filter(|_| old != id) else { return };
    // A name the user gave stays.
    if l.name == was {
        l.name = now;
    }
    if let LayerKind::Charges(g) = &mut l.kind {
        g.charge = id.into();
        g.params = Default::default();
        // Otherwise it would seem to have natural colours that nobody could switch off.
        g.proper &= tabard_core::charges::get(id).is_some_and(|c| c.proper);
    }
    app.library.used(id);
}

/// Colours for pictures of charges: the field of the design and what shows on it.
#[derive(Clone)]
pub struct Livery {
    pub field: Ink,
    pub ink: Ink,
    pub palette: tabard_core::Palette,
    /// Differs whenever pictures would.
    pub key: String,
    /// Without texture and shading, for reading rather than for show.
    pub plain: bool,
}

/// Edge of the pictures that is cut away when they are shown: rounded corners and shaded rims do
/// not belong in tiles.
const TRIM: f32 = 0.1;

/// The part of a [`Livery`] picture to show.
pub fn trimmed() -> Rect {
    Rect::from_min_max(pos2(TRIM, TRIM), pos2(1.0 - TRIM, 1.0 - TRIM))
}

impl Livery {
    pub fn of(app: &App) -> Livery {
        let doc = &app.studio.doc;
        let ground = app.studio.coat().parts.first().map_or_else(Ink::default, |p| p.fill.main_ink());
        let mut ink = ink_on(doc, &[Fill::from(ground)]);
        if let Some(LayerKind::Charges(g)) = app.studio.selected_layer().map(|l| &l.kind) {
            let own = g.fill.main_ink();
            if !g.counterchanged && doc.palette.resolve(own).contrast(doc.palette.resolve(ground)) > 1.5 {
                ink = own;
            }
        }
        let show = |i: Ink| doc.palette.resolve(i).css();
        let companions = ["or", "gules", "azure", "argent"].map(|t| show(t.into())).concat();
        Livery { field: ground, ink, palette: doc.palette.clone(), key: format!("{}{}{companions}", show(ground), show(ink)), plain: false }
    }

    /// For pictures that change with it.
    pub fn version(&self) -> u64 {
        crate::fingerprint::of(&(&self.key, self.plain))
    }

    /// Layers on a plain tile, to be shown [`trimmed`].
    pub fn picture(&self, mut layers: Vec<Layer>) -> Document {
        let k = 1.0 - 2.0 * f64::from(TRIM);
        layers.iter_mut().for_each(|l| shrink(l, k));
        let mut coat = Coat::plain(self.field);
        coat.layers = layers;
        // A squircle at full squareness: a plain tile, not a cloth flag.
        let mut d = Document::new("tile", "squircle", coat);
        d.shape.ratio = 1.0;
        d.shape.param = 1.0;
        d.style.frame = "none".into();
        if self.plain {
            d.style.kind = "flat".into();
            d.style.amount = 0.0;
        }
        d.background.margin = 0.0;
        d.palette = self.palette.clone();
        d
    }

    pub fn charge(&self, id: &str, art: Option<&CustomArt>) -> Document {
        let layer = Layer::charge(if art.is_some() { "custom:art" } else { id }, self.ink).at(0.5, 0.5, 0.8);
        let mut d = self.picture(vec![layer]);
        if let Some(a) = art {
            d.assets.insert("art".into(), a.clone());
        }
        d
    }
}

fn shrink(l: &mut Layer, k: f64) {
    if let Some(t) = l.transform_mut() {
        (t.x, t.y, t.size) = (0.5 + (t.x - 0.5) * k, 0.5 + (t.y - 0.5) * k, t.size * k);
    }
    match &mut l.kind {
        LayerKind::Text(t) if t.path.starts_with("circle") => t.bend *= k,
        LayerKind::Drawing(d) => d.stroke.width *= k,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_charges_are_unique_and_newest_first() {
        let mut l = Library::default();
        for id in ["lion", "eagle", "lion", "custom:art1"] {
            l.used(id);
        }
        assert_eq!(l.recent, ["lion", "eagle"]);
        flip(&mut l.favourites, "lion");
        flip(&mut l.favourites, "eagle");
        flip(&mut l.favourites, "lion");
        assert_eq!(l.favourites, ["eagle"]);
    }

    #[test]
    fn the_collection_and_the_looks_are_stored_side_by_side() {
        #[derive(Default)]
        struct Store(std::collections::HashMap<String, String>);
        impl eframe::Storage for Store {
            fn get_string(&self, key: &str) -> Option<String> {
                self.0.get(key).cloned()
            }
            fn set_string(&mut self, key: &str, value: String) {
                self.0.insert(key.into(), value);
            }
            fn remove_string(&mut self, key: &str) {
                self.0.remove(key);
            }
            fn flush(&mut self) {}
        }
        let mut store = Store::default();
        let mut styles = crate::styles::State::default();
        styles.library.toggle_favourite("woodcut");
        Library { favourites: vec!["lion".into()], ..Default::default() }.save(&mut store);
        styles.save(&mut store);
        assert_eq!(Library::load(Some(&store)).favourites, ["lion"]);
        assert!(crate::styles::State::load(Some(&store)).library.is_favourite("woodcut"));
    }

    #[test]
    fn files_hold_the_artwork_that_is_used() {
        let mut d = Document::default();
        let [on, hidden, crest, _gone] = ["a", "b", "c", "d"].map(|b| asset(&mut d, &CustomArt { body: b.into(), ..Default::default() }));
        let mut unseen = Layer::charge(&hidden, "or");
        unseen.visible = false;
        d.coat.layers.push(Layer::inset("heater", Coat::plain("or").with(Layer::charge(&on, "or")).with(unseen)));
        d.achievement.crest = Some(tabard_core::Crest { figure: tabard_core::Figurine::new(&crest, "or"), ..Default::default() });
        let file = for_file(&d);
        assert_eq!(file.assets.keys().collect::<Vec<_>>(), ["art1", "art2", "art3"]);
        assert_eq!(Document { assets: d.assets.clone(), ..file }, d);
    }

    #[test]
    fn artwork_is_stored_once() {
        let mut d = Document::default();
        let art = CustomArt { body: "<path/>".into(), ..Default::default() };
        let id = asset(&mut d, &art);
        assert_eq!((asset(&mut d, &art), d.assets.len()), (id, 1));
        asset(&mut d, &CustomArt { body: "<g/>".into(), ..art.clone() });
        assert_eq!(d.assets.len(), 2);
        let mut l = Library::default();
        l.keep(&art);
        l.keep(&CustomArt { name: "Again".into(), ..art });
        assert_eq!((l.mine.len(), l.mine[0].name.as_str()), (1, "Again"));
        // What does not fit is refused, and nothing has to go for it.
        let kept: Vec<_> = (0..5).map(|i| l.keep(&CustomArt { body: format!("{i}{}", " ".repeat(BYTES / 3)).into(), ..Default::default() })).collect();
        assert_eq!(kept, [true, true, false, false, false]);
        assert!(!l.keep(&CustomArt { body: "x".repeat(BYTES + 1).into(), ..Default::default() }));
        assert_eq!((l.mine.len(), l.mine[2].name.as_str()), (3, "Again"));
    }

    #[test]
    fn two_windows_keep_the_artwork_of_both() {
        let art = |n: &str| CustomArt { name: n.into(), body: format!("<{n}/>").into(), ..Default::default() };
        let base = Library { favourites: vec!["lion".into()], mine: vec![art("old")], ..Default::default() };
        let (mut a, mut b) = (base.clone(), base.clone());
        a.keep(&art("ship"));
        b.used("mullet");
        flip(&mut b.favourites, "lion");
        b.merge(&base, &a);
        assert_eq!(b.mine.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["ship", "old"]);
        assert!(b.favourites.is_empty() && b.recent == ["mullet"]);
        // The first one has done nothing since, and takes it all over.
        let stored = a.clone();
        a.merge(&stored, &b);
        assert!(a == b);
        // What is removed stays away.
        let both = a.clone();
        a.mine.retain(|m| m.name != "old");
        b.used("fess");
        b.merge(&both, &a);
        assert_eq!(b.mine.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["ship"]);
    }
}
