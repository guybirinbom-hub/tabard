//! The design being edited: document, selection, clipboard, undo. No interface code.

use crate::history::History;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use tabard_core::*;

/// What the inspector shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Selection {
    #[default]
    None,
    Layer(u64),
    /// A part of the active coat's field, by index into `parts`.
    Part(usize),
}

pub struct Studio {
    pub doc: Document,
    /// Which coat is being edited: empty = the main one, longer when inside a quarter or inset.
    pub path: Vec<CoatStep>,
    pub selection: Selection,
    /// Everything selected when that is more than one layer; see [`Studio::selected_ids`].
    pub(crate) several: Vec<u64>,
    /// Colours of a coat that its division has no use for, by their place, for the next one that has.
    pub(crate) spare: (Vec<CoatStep>, Vec<Part>),
    history: History,
    clipboard: Vec<Layer>,
    /// Imported artwork that the clipboard refers to, since it may be pasted into another design.
    artwork: BTreeMap<String, CustomArt>,
    /// Counts jumps to another state (opening, templates, undo), as opposed to edits.
    pub jumps: u32,
    /// File that Save writes to.
    pub file: Option<PathBuf>,
    /// A file, and the hash of what was in it when it was last read or written here.
    written: Option<(PathBuf, u64)>,
    /// Document as last saved or opened. None: it has never been saved.
    saved: Option<Document>,
    /// The same three for designs that undo or redo can bring back.
    places: HashMap<u64, Place>,
    /// The document as [`Studio::version`] last saw it.
    seen: Document,
    version: u64,
}

/// Where a design is kept.
#[derive(Default)]
struct Place {
    file: Option<PathBuf>,
    written: Option<(PathBuf, u64)>,
    saved: Option<Document>,
}

/// A number for a design. Names do not tell designs apart: every blank shield starts with the same.
pub fn new_design() -> u64 {
    crate::session::random().max(1)
}

impl Studio {
    pub fn new(mut doc: Document) -> Studio {
        doc.assign_ids();
        let mut history = History::new(&doc);
        history.begin(new_design());
        Studio {
            history,
            places: HashMap::new(),
            saved: Some(doc.clone()),
            seen: doc.clone(),
            version: 1,
            file: None,
            written: None,
            doc,
            path: vec![],
            selection: Selection::None,
            several: vec![],
            spare: Default::default(),
            clipboard: vec![],
            artwork: BTreeMap::new(),
            jumps: 0,
        }
    }

    /// Starts over with another document; the old one cannot be reached by undo.
    pub fn open(&mut self, doc: Document) {
        let (clipboard, artwork) = (std::mem::take(&mut self.clipboard), std::mem::take(&mut self.artwork));
        *self = Studio { clipboard, artwork, jumps: self.jumps + 1, version: self.version + 1, ..Studio::new(doc) };
    }

    /// Which design is on the canvas; see [`new_design`].
    pub fn design(&self) -> u64 {
        self.history.design
    }

    /// Call after [`Studio::open`] with a design that has a number already.
    pub fn begin(&mut self, design: u64) {
        self.history.begin(design);
    }

    /// Gives the design on the canvas another number. It keeps its file and history.
    pub fn renumber(&mut self, design: u64) {
        self.history.renumber(self.design(), design);
    }

    /// Goes on with what is on the canvas as another design, which has no file yet.
    pub fn split_off(&mut self) {
        self.record();
        self.turn_to(new_design());
    }

    /// Puts away the file of one design and takes up that of another.
    fn turn_to(&mut self, design: u64) {
        let old = std::mem::replace(&mut self.history.design, design);
        self.exchange_places(old);
    }

    fn exchange_places(&mut self, old: u64) {
        let new = self.design();
        if old != new {
            self.places.insert(old, Place { file: self.file.take(), written: self.written.take(), saved: self.saved.take() });
            let Place { file, written, saved } = self.places.remove(&new).unwrap_or_default();
            (self.file, self.written, self.saved) = (file, written, saved);
        }
    }

    /// Swaps in a changed form of the design (blazon) as an undoable step. Another name makes it
    /// another design: saving must not write over the old one's file.
    pub fn replace(&mut self, doc: Document) {
        let design = if doc.name == self.doc.name { self.design() } else { new_design() };
        self.replace_by(doc, design);
    }

    /// Swaps in any design as an undoable step.
    pub fn replace_by(&mut self, mut doc: Document, design: u64) {
        self.record();
        doc.assign_ids();
        self.turn_to(design);
        self.doc = doc;
        self.jumps += 1;
        self.path.clear();
        self.spare = Default::default();
        self.selection = Selection::None;
    }

    /// A number for the state of the document, another one after every change however it came
    /// about: for whatever is worked out from the document and kept until that changes.
    pub fn version(&mut self) -> u64 {
        if self.seen != self.doc {
            self.seen = self.doc.clone();
            self.version += 1;
        }
        self.version
    }

    pub fn is_dirty(&self) -> bool {
        self.saved.as_ref() != Some(&self.doc)
    }

    /// `doc` has been written to a file. It may have changed since.
    pub fn mark_saved(&mut self, doc: Document) {
        self.saved = Some(doc);
    }

    /// `doc`, a state of the given design, has been written to this file.
    pub fn saved_to(&mut self, design: u64, doc: Document, file: Option<PathBuf>) {
        // Whatever was in the file before is not there any more.
        for p in self.places.values_mut().filter(|p| file.is_some() && p.file == file) {
            *p = Place::default();
        }
        if design == self.design() {
            self.mark_saved(doc);
            self.file = file.or(self.file.take());
        } else if let Some(p) = self.places.get_mut(&design) {
            *p = Place { file, written: None, saved: Some(doc) };
        }
    }

    /// What the file of the given design holds now, by its hash.
    pub fn note_written(&mut self, design: u64, file: PathBuf, hash: u64) {
        if design == self.design() {
            self.written = Some((file, hash));
        } else if let Some(p) = self.places.get_mut(&design) {
            p.written = Some((file, hash));
        }
    }

    /// Hash of what was in the design's own file when it was last read or written here, if that is known.
    pub fn file_hash(&self) -> Option<u64> {
        self.written.as_ref().filter(|w| Some(&w.0) == self.file.as_ref()).map(|w| w.1)
    }

    pub fn mark_unsaved(&mut self) {
        self.saved = None;
    }

    /// The design as it was before the unsaved changes.
    pub fn last_saved(&self) -> Option<&Document> {
        self.saved.as_ref()
    }

    pub fn coat(&self) -> &Coat {
        self.doc.coat_at(&self.path).unwrap_or(&self.doc.coat)
    }

    pub fn coat_mut(&mut self) -> &mut Coat {
        if self.doc.coat_at(&self.path).is_none() {
            self.path.clear();
        }
        self.doc.coat_at_mut(&self.path).expect("path was checked")
    }

    pub fn selected_layer(&self) -> Option<&Layer> {
        let Selection::Layer(id) = self.selection else { return None };
        self.coat().layers.iter().find(|l| l.id == id)
    }

    pub fn selected_layer_mut(&mut self) -> Option<&mut Layer> {
        let Selection::Layer(id) = self.selection else { return None };
        self.coat_mut().layers.iter_mut().find(|l| l.id == id)
    }

    /// Selects a layer anywhere in the document and makes its coat the active one.
    pub fn select_layer(&mut self, id: u64) {
        if let Some((path, _)) = self.doc.find_layer(id) {
            self.path = path;
            self.select_many(vec![id]);
        }
    }

    pub fn select_part(&mut self, path: Vec<CoatStep>, part: usize) {
        self.path = path;
        self.selection = Selection::Part(part);
    }

    /// Makes the coat at `path` the active one.
    pub fn work_in(&mut self, path: Vec<CoatStep>) {
        if self.path != path {
            self.path = path;
            self.selection = Selection::None;
        }
    }

    /// Edits inside the coat at `step` of the active coat.
    pub fn enter(&mut self, step: CoatStep) {
        self.path.push(step);
        if self.doc.coat_at(&self.path).is_none() {
            self.path.pop();
        }
        self.selection = Selection::None;
    }

    /// Adds a layer above the selected one (or on top) and selects it.
    pub fn add(&mut self, layer: Layer) {
        let at = match self.selection {
            Selection::Layer(id) => self.coat().layers.iter().position(|l| l.id == id).map(|i| i + 1),
            _ => None,
        };
        let mut layer = layer;
        layer.id = 0;
        let coat = self.coat_mut();
        let at = at.unwrap_or(coat.layers.len());
        coat.layers.insert(at, layer);
        self.doc.assign_ids();
        self.selection = Selection::Layer(self.coat().layers[at].id);
    }

    pub fn delete_selected(&mut self) {
        let ids = self.selected_ids();
        self.coat_mut().layers.retain(|l| l.locked || !ids.contains(&l.id));
        self.check();
    }

    pub fn duplicate_selected(&mut self) {
        let mut copies: Vec<Layer> = self.selected_layers().into_iter().cloned().collect();
        self.set_apart(&mut copies);
        self.add_copies(copies);
    }

    pub fn copy_selected(&mut self) {
        if self.selected_layer().is_some() {
            self.clipboard = self.selected_layers().into_iter().cloned().collect();
            self.artwork = crate::clip::artwork(&self.clipboard, &self.doc);
        }
    }

    pub fn paste(&mut self) {
        let Some(mut copies) = crate::clip::unload(self.clipboard.clone(), self.artwork.clone(), &mut self.doc) else { return };
        self.set_apart(&mut copies);
        self.add_copies(copies);
    }

    /// Shifts copies until none hides exactly behind another layer of the active coat.
    fn set_apart(&self, copies: &mut [Layer]) {
        let same = |a: &Layer, b: &Layer| match (&a.kind, &b.kind) {
            // The layers inside have ids of their own.
            (LayerKind::Inset(a), LayerKind::Inset(b)) => a.transform == b.transform,
            (a, b) => a == b,
        };
        let hidden = |c: &Layer| self.coat().layers.iter().any(|l| same(l, c));
        for _ in 0..12 {
            if !copies.iter().any(hidden) {
                return;
            }
            copies.iter_mut().for_each(|c| crate::several::shift(c, 0.04, 0.04));
        }
    }

    pub fn can_paste(&self) -> bool {
        !self.clipboard.is_empty()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn clipboard(&self) -> &[Layer] {
        &self.clipboard
    }

    #[cfg(target_arch = "wasm32")]
    pub fn set_clipboard(&mut self, layers: Vec<Layer>) {
        self.artwork = crate::clip::artwork(&layers, &self.doc);
        self.clipboard = layers;
    }

    /// Adds copies above the selection and selects them. Nested layers need fresh ids too, or both
    /// copies would share a selection.
    pub(crate) fn add_copies(&mut self, copies: Vec<Layer>) {
        let mut ids = vec![];
        for mut l in copies {
            if let LayerKind::Inset(i) = &mut l.kind {
                i.coat.visit_mut(&mut |c| c.layers.iter_mut().for_each(|l| l.id = 0));
            }
            l.locked = false;
            self.add(l);
            ids.extend(self.selected_layer().map(|l| l.id));
        }
        self.select_many(ids);
    }

    /// Whether anything selected can go further to the front, or to the back.
    pub fn can_restack(&self, forward: bool) -> bool {
        let ids = self.selected_ids();
        let on = |l: &Layer| ids.contains(&l.id);
        // Someone who is not selected lies beyond one who is.
        self.coat().layers.windows(2).any(|w| if forward { on(&w[0]) && !on(&w[1]) } else { !on(&w[0]) && on(&w[1]) })
    }

    /// Moves the selected layers `by` places towards the front.
    pub fn restack(&mut self, by: isize) {
        let mut ids = self.selected_ids();
        if by > 0 {
            ids.reverse();
        }
        let layers = &mut self.coat_mut().layers;
        for (done, id) in ids.into_iter().enumerate() {
            if let Some(i) = layers.iter().position(|l| l.id == id) {
                // Those at the end stay there in their order.
                let to = if by > 0 { (i + by as usize).min(layers.len() - 1 - done) } else { i.saturating_add_signed(by).max(done) };
                let l = layers.remove(i);
                layers.insert(to, l);
            }
        }
    }

    pub fn undo(&mut self) {
        // Whatever has not become a step of its own yet is what gets taken back.
        self.record();
        let design = self.design();
        if let Some(d) = self.history.undo() {
            self.exchange_places(design);
            self.restore(d);
        }
    }

    pub fn redo(&mut self) {
        // What has just been typed becomes a step of its own, and nothing comes after that.
        if self.record() {
            return;
        }
        let design = self.design();
        if let Some(d) = self.history.redo() {
            self.exchange_places(design);
            self.restore(d);
        }
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo(&self.doc)
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo() && !self.history.is_ahead(&self.doc)
    }

    /// Stores an undo step if something changed; see [`History::record`].
    pub fn record(&mut self) -> bool {
        self.history.record(&self.doc)
    }

    fn restore(&mut self, d: Document) {
        self.doc = d;
        self.jumps += 1;
        self.check();
    }

    /// Drops a path or selection that no longer exists.
    pub fn check(&mut self) {
        while self.doc.coat_at(&self.path).is_none() {
            self.path.pop();
            self.selection = Selection::None;
        }
        let ok = match self.selection {
            Selection::None => true,
            Selection::Layer(_) => self.selected_layer().is_some(),
            Selection::Part(i) => i < self.coat().parts.len(),
        };
        if !ok {
            self.selection = Selection::None;
        }
    }
}

/// Label for a layer: the user's name for it, or one made from its content.
pub fn layer_label(l: &Layer) -> String {
    if !l.name.is_empty() {
        return l.name.clone();
    }
    match &l.kind {
        LayerKind::Ordinary(o) => name_in(ordinaries::ALL, &o.kind),
        LayerKind::Charges(g) => {
            let name = charges::get(&g.charge).map_or("Charge", |c| c.name.as_str());
            if g.arrangement.kind == "single" { name.into() } else { format!("{name}, {}", name_in(arrange::ALL, &g.arrangement.kind).to_lowercase()) }
        }
        LayerKind::Text(t) => format!("“{}”", t.text.lines().next().unwrap_or_default()),
        LayerKind::Inset(i) => format!("{} (inset)", name_in(shapes::ALL, &i.shape.kind)),
        LayerKind::Drawing(d) => match &d.figure {
            Figure::Rect { .. } => "Rectangle",
            Figure::Ellipse { .. } => "Ellipse",
            Figure::Polygon { .. } => "Polygon",
            Figure::Star { .. } => "Star",
            Figure::Path { .. } => "Line",
            Figure::Shape { .. } => "Drawing",
            Figure::Arc { sweep, .. } if *sweep >= 360.0 => "Ring",
            Figure::Arc { .. } => "Arc",
            Figure::Ribbon { .. } => "Ribbon",
        }
        .into(),
    }
}

pub fn name_in(list: &[Info], id: &str) -> String {
    util::find(list, id).map_or_else(|| id.replace('_', " "), |i| i.name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn studio() -> Studio {
        Studio::new(Document::new("t", "heater", Coat::plain("azure")))
    }

    #[test]
    fn adding_selects_and_undo_drops_the_selection() {
        let mut s = studio();
        s.add(Layer::ordinary("fess", "or"));
        s.record();
        assert!(s.selected_layer().is_some());
        s.undo();
        assert_eq!(s.selection, Selection::None);
        assert!(s.coat().layers.is_empty());
        s.redo();
        assert_eq!(s.coat().layers.len(), 1);
    }

    #[test]
    fn pasted_insets_get_new_ids() {
        let mut s = studio();
        s.add(Layer::inset("heater", Coat::plain("or").with(Layer::ordinary("fess", "gules"))));
        s.copy_selected();
        s.paste();
        let mut ids = vec![];
        s.doc.coat.visit(&mut |c| ids.extend(c.layers.iter().map(|l| l.id)));
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!((n, ids.len()), (4, 4));
    }

    #[test]
    fn another_design_does_not_overwrite_the_file() {
        let mut s = studio();
        s.file = Some("t.tabard".into());
        s.replace(Document { notes: "changed".into(), ..s.doc.clone() });
        assert!(s.file.is_some() && s.is_dirty());
        s.mark_saved(s.doc.clone());
        assert!(!s.is_dirty());
        s.replace(Document::new("other", "heater", Coat::default()));
        assert_eq!(s.file, None);
    }

    #[test]
    fn copies_can_be_seen() {
        let mut s = studio();
        s.add(Layer::charge("mullet", "or").at(0.5, 0.5, 0.3));
        s.copy_selected();
        s.paste();
        s.paste();
        s.duplicate_selected();
        let mut xs: Vec<i64> = s.coat().layers.iter().map(|l| (l.transform().unwrap().x * 100.0).round() as i64).collect();
        xs.dedup();
        assert_eq!(xs, [50, 54, 58, 62]);
    }

    #[test]
    fn undo_takes_back_unfinished_work_and_redo_returns_it() {
        let mut s = studio();
        s.add(Layer::ordinary("fess", "or"));
        s.record();
        s.doc.name = "half typed".into();
        assert!(s.can_undo());
        s.undo();
        assert_eq!((s.doc.name.as_str(), s.coat().layers.len()), ("t", 1));
        s.redo();
        assert_eq!(s.doc.name, "half typed");
    }

    #[test]
    fn redo_does_not_throw_away_unfinished_work() {
        let mut s = studio();
        s.add(Layer::ordinary("fess", "or"));
        s.record();
        s.undo();
        assert!(s.can_redo());
        s.doc.name = "half typed".into();
        assert!(!s.can_redo());
        s.redo();
        assert_eq!((s.doc.name.as_str(), s.coat().layers.len()), ("half typed", 0));
        s.undo();
        assert_eq!(s.doc.name, "t");
        s.redo();
        assert_eq!(s.doc.name, "half typed");
    }

    #[test]
    fn a_group_keeps_its_order_at_the_ends() {
        let mut s = studio();
        for id in ["fess", "pale", "bend"] {
            s.add(Layer::ordinary(id, "or"));
        }
        let ids: Vec<u64> = s.coat().layers.iter().map(|l| l.id).collect();
        s.select_many(ids[1..].to_vec());
        s.restack(1);
        assert_eq!(s.coat().layers.iter().map(|l| l.id).collect::<Vec<_>>(), ids);
        s.restack(-1);
        s.restack(-1);
        assert_eq!(s.coat().layers.iter().map(|l| l.id).collect::<Vec<_>>(), [ids[1], ids[2], ids[0]]);
    }

    #[test]
    fn restack_stays_in_range() {
        let mut s = studio();
        s.add(Layer::ordinary("fess", "or"));
        s.add(Layer::ordinary("pale", "or"));
        assert!(!s.can_restack(true) && s.can_restack(false));
        s.restack(-5);
        assert_eq!(layer_label(&s.coat().layers[0]), "Pale");
        assert!(s.can_restack(true) && !s.can_restack(false));
        s.restack(9);
        assert_eq!(layer_label(&s.coat().layers[1]), "Pale");
    }

    #[test]
    fn undo_brings_back_the_file_of_the_design_it_leads_to() {
        let mut s = studio();
        s.saved_to(s.design(), s.doc.clone(), Some("a.tabard".into()));
        let first = s.design();
        // Even if it is called the same.
        s.replace_by(Document { notes: "b".into(), ..s.doc.clone() }, new_design());
        assert!(s.file.is_none() && s.is_dirty());
        let second = s.design();
        s.saved_to(second, s.doc.clone(), Some("b.tabard".into()));
        s.undo();
        assert_eq!((s.design(), s.file.as_deref(), s.is_dirty()), (first, Some("a.tabard".as_ref()), false));
        s.redo();
        assert_eq!((s.design(), s.file.as_deref(), s.is_dirty()), (second, Some("b.tabard".as_ref()), false));
        // A file holds one design. Saving over that of the other one takes it away from there.
        s.saved_to(second, s.doc.clone(), Some("a.tabard".into()));
        s.undo();
        assert!(s.file.is_none() && s.is_dirty());
        // A copy goes on alone, and undo leads back.
        s.saved_to(first, s.doc.clone(), Some("c.tabard".into()));
        s.split_off();
        s.doc.name += " copy";
        s.record();
        assert!(s.file.is_none() && s.is_dirty());
        s.undo();
        assert_eq!((s.design(), s.file.as_deref()), (first, Some("c.tabard".as_ref())));
    }

    #[test]
    fn artwork_is_pasted_into_other_designs() {
        let art = |name: &str| CustomArt { name: name.into(), body: format!("<{name}/>").into(), ..Default::default() };
        let mut s = studio();
        s.doc.assets.insert("art1".into(), art("ship"));
        s.add(Layer::inset("heater", Coat::plain("or").with(Layer::charge("custom:art1", "or"))));
        s.copy_selected();
        let shown = |s: &Studio| {
            let LayerKind::Inset(i) = &s.selected_layer().unwrap().kind else { panic!("an inset") };
            let LayerKind::Charges(g) = &i.coat.layers[0].kind else { panic!("a charge") };
            s.doc.assets[g.charge.strip_prefix("custom:").unwrap()].name.clone()
        };
        s.open(Document::default());
        s.paste();
        assert_eq!(shown(&s), "ship");
        s.open(Document { assets: [("art1".to_string(), art("tower"))].into(), ..Default::default() });
        s.paste();
        s.paste();
        assert_eq!((shown(&s).as_str(), s.doc.assets.len(), s.doc.assets["art1"].name.as_str()), ("ship", 2, "tower"));
    }
}
