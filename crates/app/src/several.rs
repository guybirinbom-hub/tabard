//! Working on several layers at once, moving layers between coats, and rearranging a field's parts.

use crate::studio::{Selection, Studio};
use tabard_core::*;

/// Where a group is lined up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
    Top,
    Middle,
    Bottom,
}

/// Extent of a layer in fractions of the field it lies on.
pub type Extent = (u64, kurbo::Rect);

impl Studio {
    /// Ids of all selected layers, back to front.
    pub fn selected_ids(&self) -> Vec<u64> {
        let Selection::Layer(id) = self.selection else { return vec![] };
        if !self.several.contains(&id) {
            return vec![id];
        }
        self.coat().layers.iter().map(|l| l.id).filter(|i| self.several.contains(i)).collect()
    }

    pub fn selected_layers(&self) -> Vec<&Layer> {
        let ids = self.selected_ids();
        self.coat().layers.iter().filter(|l| ids.contains(&l.id)).collect()
    }

    pub fn is_selected(&self, id: u64) -> bool {
        self.selection == Selection::Layer(id) || self.selected_ids().contains(&id)
    }

    /// Selects layers of the active coat; the last one is what the inspector shows.
    pub fn select_many(&mut self, ids: Vec<u64>) {
        self.selection = ids.last().map_or(Selection::None, |id| Selection::Layer(*id));
        self.several = if ids.len() > 1 { ids } else { vec![] };
    }

    /// Adds a layer to the selection or takes it out. Layers of another coat start a new selection.
    pub fn toggle_selected(&mut self, id: u64) {
        if !self.coat().layers.iter().any(|l| l.id == id) {
            return self.select_layer(id);
        }
        let mut ids = self.selected_ids();
        match ids.iter().position(|i| *i == id) {
            Some(i) => {
                ids.remove(i);
            }
            None => ids.push(id),
        }
        self.select_many(ids);
    }

    pub fn select_all(&mut self) {
        let ids = self.coat().layers.iter().filter(|l| !l.locked && l.visible).map(|l| l.id).collect();
        self.select_many(ids);
    }

    pub fn each_selected(&mut self, mut f: impl FnMut(&mut Layer)) {
        let ids = self.selected_ids();
        self.coat_mut().layers.iter_mut().filter(|l| ids.contains(&l.id) && !l.locked).for_each(|l| f(l));
    }

    /// Moves everything selected by fractions of the field.
    pub fn nudge(&mut self, dx: f64, dy: f64) {
        self.each_selected(|l| shift(l, dx, dy));
    }

    /// Lines the selected layers up with the outermost of them.
    pub fn align(&mut self, to: Align, extents: &[Extent]) {
        let Some(all) = extents.iter().map(|e| e.1).reduce(|a, b| a.union(b)) else { return };
        for (id, r) in extents {
            let (dx, dy) = match to {
                Align::Left => (all.x0 - r.x0, 0.0),
                Align::Center => (all.center().x - r.center().x, 0.0),
                Align::Right => (all.x1 - r.x1, 0.0),
                Align::Top => (0.0, all.y0 - r.y0),
                Align::Middle => (0.0, all.center().y - r.center().y),
                Align::Bottom => (0.0, all.y1 - r.y1),
            };
            self.shift_layer(*id, dx, dy);
        }
    }

    /// Makes the gaps between the selected layers equal; the outermost two stay.
    pub fn distribute(&mut self, across: bool, extents: &[Extent]) {
        let span = |r: &kurbo::Rect| if across { (r.x0, r.x1) } else { (r.y0, r.y1) };
        let mut v: Vec<_> = extents.iter().map(|(id, r)| (*id, span(r))).collect();
        if v.len() < 3 {
            return;
        }
        v.sort_by(|a, b| (a.1 .0 + a.1 .1).total_cmp(&(b.1 .0 + b.1 .1)));
        let used: f64 = v.iter().map(|(_, (a, b))| b - a).sum();
        let gap = (v[v.len() - 1].1 .1 - v[0].1 .0 - used) / (v.len() - 1) as f64;
        let mut at = v[0].1 .0;
        for (id, (a, b)) in v {
            let by = at - a;
            self.shift_layer(id, if across { by } else { 0.0 }, if across { 0.0 } else { by });
            at += b - a + gap;
        }
    }

    fn shift_layer(&mut self, id: u64, dx: f64, dy: f64) {
        if let Some(l) = self.coat_mut().layers.iter_mut().find(|l| l.id == id && !l.locked) {
            shift(l, dx, dy);
        }
    }

    /// Moves a layer to place `index` (counted from the back, before removal) of the coat at `to`,
    /// which may be another one than it lies on. Refuses to put arms inside themselves.
    pub fn move_layer(&mut self, id: u64, to: &[CoatStep], index: usize) {
        let Some((from, _)) = self.doc.find_layer(id) else { return };
        if to.contains(&CoatStep::Inset(id)) || self.doc.coat_at(to).is_none() {
            return;
        }
        let source = self.doc.coat_at_mut(&from).expect("just found");
        let Some(at) = source.layers.iter().position(|l| l.id == id) else { return };
        let layer = source.layers.remove(at);
        let index = if from == to && at < index { index - 1 } else { index };
        let target = self.doc.coat_at_mut(to).expect("checked above");
        target.layers.insert(index.min(target.layers.len()), layer);
        self.select_layer(id);
    }

    // ---- Parts of the field ----

    /// Opens the arms in a part, making the part a coat of its own first if it is just a colour.
    pub fn enter_part(&mut self, i: usize) {
        if let Some(p) = self.coat_mut().parts.get_mut(i) {
            if p.coat.is_none() {
                p.coat = Some(Box::new(Coat::plain(p.fill.clone())));
            }
            self.enter(CoatStep::Part(i));
        }
    }

    /// Swaps in another way of dividing the field, with as many colours as it needs.
    pub fn divide(&mut self, kind: &str) {
        let coat = self.coat_mut();
        coat.division.kind = kind.into();
        coat.division.weights.clear();
        let uses = divisions::uses(kind);
        while coat.parts.len() < uses.fills.max(1) {
            coat.parts.push(Part::from(Fill::from(next_ink(coat))));
        }
    }
}

/// Number of regions the field is cut into.
pub fn region_count(coat: &Coat, geom: &Geom) -> usize {
    divisions::regions(&coat.division, geom).len()
}

/// Gives every region a part of its own, looking the same as before.
pub fn separate_parts(coat: &mut Coat, geom: &Geom) {
    let regions = divisions::regions(&coat.division, geom);
    let n = regions.len();
    let mut parts = vec![Part::default(); n];
    for r in &regions {
        if let (Some(to), Some(from)) = (parts.get_mut(r.index), coat.parts.get(coat.part_index(r.index, r.slot, n))) {
            *to = from.clone();
        }
    }
    if parts.len() > coat.parts.len() {
        coat.parts = parts;
    }
}

/// A tincture the coat does not use yet, metal after colour and the other way round.
pub fn next_ink(coat: &Coat) -> Ink {
    let used: Vec<Ink> = coat.parts.iter().map(|p| p.fill.main_ink()).collect();
    let last_is_metal = used.last().is_some_and(|i| is_metal(*i));
    let order = if last_is_metal { ["gules", "azure", "vert", "sable", "or", "argent"] } else { ["or", "argent", "gules", "azure", "vert", "sable"] };
    order.into_iter().map(Ink::from).find(|i| !used.contains(i)).unwrap_or_else(|| "purpure".into())
}

pub fn is_metal(ink: Ink) -> bool {
    matches!(ink, Ink::T(t) if t.class() == color::TinctureClass::Metal)
}

pub fn shift(l: &mut Layer, dx: f64, dy: f64) {
    if let LayerKind::Ordinary(o) = &mut l.kind {
        o.offset = ((o.offset.0 + dx).clamp(-1.0, 1.0), (o.offset.1 + dy).clamp(-1.0, 1.0));
    } else if let Some(t) = l.transform_mut() {
        (t.x, t.y) = ((t.x + dx).clamp(-1.0, 2.0), (t.y + dy).clamp(-1.0, 2.0));
    }
}

/// The outline a nested coat is drawn on, as the renderer computes it, but upright.
pub fn coat_geom(doc: &Document, path: &[CoatStep]) -> Geom {
    let mut geom = shapes::geom(&doc.shape);
    let mut coat = &doc.coat;
    for step in path {
        let next = match step {
            CoatStep::Part(i) => {
                let regions = divisions::regions(&coat.division, &geom);
                let n = regions.len();
                let own = regions.iter().find(|r| coat.part_index(r.index, r.slot, n) == *i);
                if let (Some(r), true) = (own, n > 1) {
                    let exact = geom::boolean(&r.path, &geom.path, geom::BoolOp::Intersect);
                    if !exact.elements().is_empty() {
                        geom = Geom::new(exact, None);
                    }
                }
                coat.parts.get(*i).and_then(|p| p.coat.as_deref())
            }
            CoatStep::Inset(id) => coat.layers.iter().find(|l| l.id == *id).and_then(|l| match &l.kind {
                LayerKind::Inset(i) => {
                    geom = shapes::geom(&i.shape);
                    Some(&*i.coat)
                }
                _ => None,
            }),
        };
        let Some(next) = next else { break };
        coat = next;
    }
    geom
}

const HALVES: &[(&str, &[&str])] = &[
    ("per_pale", &["Left half", "Right half"]),
    ("per_pale_arrondi", &["Left half", "Right half"]),
    ("per_fess", &["Top half", "Bottom half"]),
    ("per_fess_arrondi", &["Top half", "Bottom half"]),
    ("per_bend", &["Upper right", "Lower left"]),
    ("per_bend_arrondi", &["Upper right", "Lower left"]),
    ("per_bend_sinister", &["Upper left", "Lower right"]),
    ("per_chevron", &["Above", "Below"]),
    ("per_chevron_inverted", &["Above", "Below"]),
    ("per_chevron_ploye", &["Above", "Below"]),
    ("per_saltire", &["Top", "Left", "Right", "Bottom"]),
    ("tierced_per_pale", &["Left third", "Middle third", "Right third"]),
    ("tierced_per_fess", &["Top third", "Middle third", "Bottom third"]),
    ("tierced_per_bend", &["Upper right", "Middle", "Lower left"]),
    ("tierced_per_bend_sinister", &["Upper left", "Middle", "Lower right"]),
    ("sash", &["Upper right", "Sash", "Lower left"]),
    ("sash_sinister", &["Upper left", "Sash", "Lower right"]),
    ("ente_en_point", &["Field", "Point"]),
    ("hoist_triangle", &["Triangle", "Fly"]),
    ("canton_stripes", &["Canton", "Odd stripes", "Even stripes"]),
    ("sunrise", &["Rays", "Sky", "Ground"]),
];

const ORDINALS: [&str; 12] = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th", "10th", "11th", "12th"];

/// What to call a part: "1st and 4th quarters", "Top third", "Odd stripes".
pub fn part_name(coat: &Coat, part: usize) -> String {
    let kind = coat.division.kind.as_str();
    if kind == "plain" {
        return "Field".into();
    }
    let uses = divisions::uses(kind);
    let unnamed = format!("Colour {}", part + 1);
    if uses.regions.is_none_or(|n| n > 9) {
        let stripes = matches!(kind, "barry" | "paly" | "bendy" | "bendy_sinister" | "chevronny" | "chevronny_inverted" | "chevronny_couched");
        return match (stripes && coat.parts.len() == 2, part) {
            (true, 0) => "Odd stripes".into(),
            (true, 1) => "Even stripes".into(),
            _ => unnamed,
        };
    }
    // Any upright field gives the same order of regions.
    let regions = divisions::regions(&coat.division, &Geom::rect(kurbo::Rect::new(0.0, 0.0, 1000.0, 1000.0)));
    let n = regions.len();
    let own: Vec<usize> = regions.iter().filter(|r| coat.part_index(r.index, r.slot, n) == part).map(|r| r.index).collect();
    if own.is_empty() {
        return format!("{unnamed} (not used)");
    }
    if kind.starts_with("quarterly") {
        let quarters: Vec<&str> = own.iter().filter_map(|i| ORDINALS.get(*i).copied()).collect();
        let heart = matches!(kind, "quarterly_with_heart" | "quarterly_ente_en_point") && own.contains(&4);
        return match quarters.as_slice() {
            _ if heart && own.len() == 1 => if kind == "quarterly_with_heart" { "Heart shield" } else { "Point" }.into(),
            [one] => format!("{one} quarter"),
            [head @ .., last] if quarters.len() <= 3 => format!("{} and {last} quarters", head.join(", ")),
            _ => if part == 0 { "Odd quarters" } else { "Other quarters" }.into(),
        };
    }
    let Some((_, names)) = HALVES.iter().find(|(k, _)| *k == kind) else { return unnamed };
    let names: Vec<&str> = own.iter().filter_map(|i| names.get(*i).copied()).collect();
    match names.as_slice() {
        [] => unnamed,
        [one] => one.to_string(),
        [head @ .., last] => {
            let last = last.to_lowercase();
            format!("{} and {last}", head.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn studio(n: usize) -> Studio {
        let coat = (0..n).fold(Coat::plain("azure"), |c, i| c.with(Layer::charge("mullet", "or").at(0.1 + 0.1 * i as f64, 0.5, 0.1)));
        Studio::new(Document::new("t", "heater", coat))
    }

    fn extents(s: &Studio) -> Vec<Extent> {
        let r = |l: &Layer| {
            let t = l.transform().unwrap();
            kurbo::Rect::from_center_size((t.x, t.y), (t.size, t.size))
        };
        s.selected_layers().iter().map(|l| (l.id, r(l))).collect()
    }

    #[test]
    fn a_new_selection_forgets_the_group() {
        let mut s = studio(3);
        s.select_all();
        assert_eq!(s.selected_ids().len(), 3);
        let first = s.coat().layers[0].id;
        s.toggle_selected(first);
        assert_eq!(s.selected_ids().len(), 2);
        // As panels do that know nothing about groups.
        s.selection = Selection::Layer(first);
        assert_eq!(s.selected_ids(), [first]);
    }

    #[test]
    fn groups_are_copied_and_deleted_together() {
        let mut s = studio(2);
        s.select_all();
        s.duplicate_selected();
        assert_eq!((s.coat().layers.len(), s.selected_ids().len()), (4, 2));
        s.delete_selected();
        assert_eq!(s.coat().layers.len(), 2);
        assert_eq!(s.selection, Selection::None);
    }

    #[test]
    fn locked_layers_stay() {
        let mut s = studio(2);
        s.select_all();
        s.coat_mut().layers[0].locked = true;
        s.nudge(0.1, 0.0);
        s.delete_selected();
        assert_eq!(s.coat().layers.len(), 1);
        assert_eq!(s.coat().layers[0].transform().unwrap().x, 0.1);
    }

    #[test]
    fn aligning_and_spreading() {
        let mut s = studio(3);
        s.select_all();
        s.coat_mut().layers[1].transform_mut().unwrap().x = 0.13;
        s.distribute(true, &extents(&s));
        assert!((s.coat().layers[1].transform().unwrap().x - 0.2).abs() < 1e-9);
        s.align(Align::Left, &extents(&s));
        assert!(s.coat().layers.iter().all(|l| (l.transform().unwrap().x - 0.1).abs() < 1e-9));
    }

    #[test]
    fn layers_move_between_coats_but_not_into_themselves() {
        let mut s = studio(1);
        s.add(Layer::inset("heater", Coat::plain("or")));
        let (star, inset) = (s.coat().layers[0].id, s.coat().layers[1].id);
        s.move_layer(star, &[CoatStep::Inset(inset)], 0);
        assert_eq!(s.path, [CoatStep::Inset(inset)]);
        assert_eq!((s.coat().layers.len(), s.doc.coat.layers.len()), (1, 1));
        s.move_layer(inset, &[CoatStep::Inset(inset)], 0);
        assert_eq!(s.doc.coat.layers.len(), 1);
    }

    #[test]
    fn parts_have_names() {
        let two = || vec![Fill::from("gules"), Fill::from("or")];
        assert_eq!(part_name(&Coat::divided("quarterly", two()), 0), "1st and 4th quarters");
        assert_eq!(part_name(&Coat::divided("barry", two()), 1), "Even stripes");
        assert_eq!(part_name(&Coat::divided("tierced_per_pale", two()), 0), "Left third and right third");
        for i in divisions::ALL {
            for part in 0..4 {
                assert!(!part_name(&Coat::divided(i.id, two()), part).is_empty());
            }
        }
    }

    #[test]
    fn separating_parts_changes_nothing_visible() {
        let geom = shapes::geom(&Shape::of("heater"));
        let mut c = Coat::divided("quarterly", vec![Fill::from("gules"), Fill::from("or")]);
        separate_parts(&mut c, &geom);
        let inks: Vec<String> = c.parts.iter().map(|p| p.fill.main_ink().id()).collect();
        assert_eq!(inks, ["gules", "or", "or", "gules"]);
    }

    #[test]
    fn nested_fields_have_their_own_outline() {
        let mut c = Coat::divided("per_pale", vec![Fill::from("gules"), Fill::from("or")]);
        c.parts[1].coat = Some(Box::new(Coat::plain("vert")));
        let doc = Document::flag("t", 2.0, c);
        let g = coat_geom(&doc, &[CoatStep::Part(1)]);
        assert!((g.rect.x0 - 1000.0).abs() < 1.0 && (g.rect.width() - 1000.0).abs() < 1.0);
    }
}
