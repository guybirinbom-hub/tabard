//! Working on several layers at once, moving layers between coats, and rearranging a field's parts.

use crate::canvas::follows;
use crate::panels::place;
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

    /// Changes what is selected, except what is locked or hidden: nobody would see it happen.
    pub fn each_selected(&mut self, mut f: impl FnMut(&mut Layer)) {
        let ids = self.selected_ids();
        self.coat_mut().layers.iter_mut().filter(|l| ids.contains(&l.id) && !l.locked && l.visible).for_each(|l| f(l));
    }

    /// Moves everything selected by fractions of the field, right and down as seen on the screen.
    pub fn nudge(&mut self, dx: f64, dy: f64) {
        // Turned back into the field's own axes, whose fractions are of different lengths.
        let ([a, b, c, d, ..], wide) = (self.turned().as_coeffs(), self.field_aspect());
        let exact = |v: f64| if v.abs() < 1e-9 { 0.0 } else { v };
        let (dx, dy) = (exact(a * dx + b * dy / wide), exact(c * dx * wide + d * dy));
        for id in self.selected_ids() {
            self.shift_layer(id, dx, dy);
        }
    }

    /// Lines the selected layers up with the outermost of them.
    pub fn align(&mut self, to: Align, extents: &[Extent]) {
        let Some(all) = extents.iter().map(|e| e.1).reduce(|a, b| a.union(b)) else { return };
        // The side of the field that is nearest to the one meant on the screen.
        let ([a, b, c, d, ..], sideways) = (self.turned().as_coeffs(), self.sideways());
        let across = |v: f64| if v < 0.0 { Align::Left } else { Align::Right };
        let down = |v: f64| if v < 0.0 { Align::Top } else { Align::Bottom };
        let to = match to {
            Align::Left => if sideways { down(-c) } else { across(-a) },
            Align::Right => if sideways { down(c) } else { across(a) },
            Align::Top => if sideways { across(-b) } else { down(-d) },
            Align::Bottom => if sideways { across(b) } else { down(d) },
            Align::Center if sideways => Align::Middle,
            Align::Middle if sideways => Align::Center,
            to => to,
        };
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
        let across = across != self.sideways();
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

    /// How the arms being worked on are turned and mirrored on the screen.
    fn turned(&self) -> kurbo::Affine {
        let mut out = kurbo::Affine::IDENTITY;
        for (i, step) in self.path.iter().enumerate() {
            let CoatStep::Inset(id) = step else { continue };
            let layer = self.doc.coat_at(&self.path[..i]).and_then(|c| c.layers.iter().find(|l| l.id == *id));
            if let Some(t) = layer.and_then(|l| l.transform()) {
                let side = |flip: bool| if flip { -1.0 } else { 1.0 };
                out = out * kurbo::Affine::rotate(t.rotate.to_radians()) * kurbo::Affine::scale_non_uniform(side(t.flip_x), side(t.flip_y));
            }
        }
        out
    }

    /// Whether what runs across the screen is nearer to up and down in the arms being worked on.
    fn sideways(&self) -> bool {
        let [a, _, c, _, ..] = self.turned().as_coeffs();
        c.abs() > a.abs() + 1e-9
    }

    /// Width of the field being worked on as a multiple of its height.
    fn field_aspect(&self) -> f64 {
        let r = coat_geom(&self.doc, &self.path).rect;
        let inset = self.path.iter().rev().find_map(|s| match s {
            CoatStep::Inset(id) => self.doc.find_layer(*id),
            CoatStep::Part(_) => None,
        });
        let stretch = inset.and_then(|(_, l)| l.transform()).map_or(1.0, |t| t.stretch.clamp(0.1, 10.0));
        r.width() * stretch / r.height().max(1e-6)
    }

    fn shift_layer(&mut self, id: u64, dx: f64, dy: f64) {
        let Some(l) = self.coat().layers.iter().find(|l| l.id == id && !l.locked && l.visible) else { return };
        // Not where it makes no difference: that would come to light much later.
        let free = free_ways(&self.doc, &coat_geom(&self.doc, &self.path), l);
        let (dx, dy) = (if free.0 { dx } else { 0.0 }, if free.1 { dy } else { 0.0 });
        // What is left of rounding would be a step to undo that shows nothing.
        if dx.abs().max(dy.abs()) < 1e-6 {
            return;
        }
        if let Some(l) = self.coat_mut().layers.iter_mut().find(|l| l.id == id && !l.locked && l.visible) {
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
        let parts = parts_for(self.coat(), kind, self.spare_parts());
        let had = &self.coat().parts;
        if parts.len() < had.len() {
            let mut all: Vec<Part> = had.iter().map(|p| Part::from(p.fill.clone())).collect();
            all.extend(self.spare_parts().iter().skip(all.len()).cloned());
            self.spare = (self.path.clone(), all);
        }
        let coat = self.coat_mut();
        coat.division.kind = kind.into();
        coat.division.weights.clear();
        coat.parts = parts;
    }

    /// Colours that earlier divisions of this coat had, by their place.
    pub fn spare_parts(&self) -> &[Part] {
        if self.spare.0 == self.path { &self.spare.1 } else { &[] }
    }
}

/// The parts of a coat once it is divided in another way: as many as that needs, though arms are never
/// dropped. Colours that are missing come from `spare`.
pub fn parts_for(coat: &Coat, kind: &str, spare: &[Part]) -> Vec<Part> {
    let mut c = Coat { parts: coat.parts.clone(), ..Default::default() };
    let wanted = divisions::uses(kind).fills.max(1);
    // A plain field shows only the first, and the others wait for the next division.
    if kind != "plain" && kind != coat.division.kind {
        let arms = c.parts.iter().rposition(|p| p.coat.is_some()).map_or(0, |i| i + 1);
        c.parts.truncate(wanted.max(arms));
    }
    while c.parts.len() < wanted {
        let known = spare.get(c.parts.len()).filter(|s| !c.parts.iter().any(|p| p.fill == s.fill)).cloned();
        c.parts.push(known.unwrap_or_else(|| Part::from(Fill::from(next_ink(&c)))));
    }
    c.parts
}

/// How many of a coat's parts there is a piece of the field for.
pub fn parts_shown(coat: &Coat) -> usize {
    let n = coat.parts.len();
    if coat.division.kind == "plain" {
        return n.min(1);
    }
    if n <= 2 {
        return n;
    }
    // Any upright field is cut into the same number of pieces.
    let square = Geom::rect(kurbo::Rect::new(0.0, 0.0, 1000.0, 1000.0));
    n.min(divisions::uses(&coat.division.kind).regions.unwrap_or_else(|| region_count(coat, &square)))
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

/// Directions in which moving a layer on the field `geom` makes a difference.
pub fn free_ways(doc: &Document, geom: &Geom, l: &Layer) -> (bool, bool) {
    match &l.kind {
        LayerKind::Ordinary(o) => place::moves(o, geom),
        LayerKind::Charges(g) if !arrange::moves(&g.arrangement.kind) => follows(g, charges::aspect(doc, &g.charge, &g.params), geom),
        _ => (true, true),
    }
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

const PIECES: &[(&str, &[&str])] = &[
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
    ("per_pile", &["Pile", "Left", "Right"]),
    ("per_pall", &["Top", "Left", "Right"]),
    ("per_pall_reversed", &["Left", "Right", "Bottom"]),
    ("per_pall_couched", &["Triangle", "Top", "Bottom"]),
    ("per_fess_chief_per_pale", &["Upper left", "Upper right", "Bottom half"]),
    ("per_fess_base_per_pale", &["Top half", "Lower left", "Lower right"]),
    ("per_pale_dexter_per_fess", &["Upper left", "Right half", "Lower left"]),
    ("per_pale_sinister_per_fess", &["Left half", "Upper right", "Lower right"]),
    ("per_pale_and_chief", &["Top", "Left", "Right"]),
    ("chape", &["Middle", "Left", "Right"]),
    ("mantele", &["Middle", "Left", "Right"]),
    ("chausse", &["Middle", "Left", "Right"]),
    ("chausse_ploye", &["Middle", "Left", "Right"]),
    ("embrasse", &["Middle", "Top", "Bottom"]),
    ("vetu", &["Lozenge", "Upper left", "Upper right", "Lower left", "Lower right"]),
    ("sunrise", &["Rays", "Sky", "Ground"]),
];

const ORDINALS: [&str; 12] = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th", "10th", "11th", "12th"];

/// "1st stripe", "1st and 4th stripes"; `None` when there are too many to list.
fn listed(own: &[usize], noun: &str) -> Option<String> {
    let names: Vec<&str> = own.iter().map(|i| ORDINALS.get(*i).copied()).collect::<Option<_>>()?;
    match names.as_slice() {
        [one] => Some(format!("{one} {noun}")),
        [head @ .., last] if names.len() <= 3 => Some(format!("{} and {last} {noun}s", head.join(", "))),
        _ => None,
    }
}

/// What to call a part: "1st and 4th quarters", "Top third", "Odd stripes".
pub fn part_name(coat: &Coat, part: usize) -> String {
    let kind = coat.division.kind.as_str();
    if kind == "plain" {
        return "Field".into();
    }
    let unnamed = ORDINALS.get(part).map_or_else(|| format!("Colour {}", part + 1), |o| format!("{o} colour"));
    let two = coat.parts.len() == 2;
    let noun = match kind {
        "barry" | "paly" | "bendy" | "bendy_sinister" | "chevronny" | "chevronny_inverted" | "chevronny_couched" | "barry_flowing" => Some("stripe"),
        "gyronny" | "gyronny_arrondi" | "sunburst" | "corner_rays" => Some("ray"),
        _ => None,
    };
    let device = match kind {
        "hoist_triangle_stripes" => Some("Triangle"),
        "hoist_band_stripes" => Some("Hoist band"),
        _ => None,
    };
    let few = divisions::uses(kind).regions.is_some_and(|n| n <= 9);
    if noun.is_none() && device.is_none() && !few {
        return unnamed;
    }
    // Any upright field gives the same order of regions.
    let regions = divisions::regions(&coat.division, &Geom::rect(kurbo::Rect::new(0.0, 0.0, 1000.0, 1000.0)));
    let n = regions.len();
    let own: Vec<usize> = regions.iter().filter(|r| coat.part_index(r.index, r.slot, n) == part).map(|r| r.index).collect();
    if own.is_empty() {
        return format!("{unnamed} (not used)");
    }
    if let Some(noun) = noun {
        if two && own.len() > 2 {
            return format!("{} {noun}s", if part == 0 { "Odd" } else { "Even" });
        }
        return listed(&own, noun).unwrap_or(unnamed);
    }
    if let Some(device) = device {
        let stripes: Vec<usize> = own.iter().filter(|i| **i > 0).map(|i| i - 1).collect();
        // From five stripes on they come as two halves.
        let mut name = match (n, stripes.as_slice()) {
            (_, []) => return device.into(),
            (3, [i]) if coat.division.count > 4 => format!("{} stripes", if *i == 0 { "Odd" } else { "Even" }),
            _ => listed(&stripes, "stripe").unwrap_or(unnamed),
        };
        if own.contains(&0) {
            name = format!("{device} and {}", name.to_lowercase());
        }
        return name;
    }
    if kind.starts_with("quarterly") {
        let heart = matches!(kind, "quarterly_with_heart" | "quarterly_ente_en_point") && own.contains(&4);
        if heart && own.len() == 1 {
            return if kind == "quarterly_with_heart" { "Heart shield" } else { "Point" }.into();
        }
        return listed(&own, "quarter").unwrap_or_else(|| if part == 0 { "Odd quarters" } else { "Other quarters" }.into());
    }
    let Some((_, names)) = PIECES.iter().find(|(k, _)| *k == kind) else { return unnamed };
    let names: Vec<&str> = own.iter().filter_map(|i| names.get(*i).copied()).collect();
    match names.as_slice() {
        [] => unnamed,
        [one] => one.to_string(),
        ["Upper left", "Upper right", "Lower left", "Lower right"] => "Corners".into(),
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
        s.select_all();
        s.selection = Selection::None;
        s.select_layer(first);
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
        let once = s.doc.clone();
        s.align(Align::Left, &extents(&s));
        assert!(s.doc == once, "a second click changes nothing");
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
        assert_eq!(part_name(&Coat::divided("vetu", two()), 1), "Corners");
        let three = Coat::divided("barry", ["gules", "or", "azure"].map(Fill::from).to_vec());
        assert_eq!(part_name(&three, 0), "1st and 4th stripes");
        assert_eq!(part_name(&Coat::divided("chequy", two()), 1), "2nd colour");
        assert_eq!(part_name(&Coat::divided("tierced_per_pale", two()), 0), "Left third and right third");
        for i in divisions::ALL {
            let fixed = divisions::uses(i.id).regions.is_some_and(|n| n <= 9);
            for part in 0..2 {
                let name = part_name(&Coat::divided(i.id, two()), part);
                assert!(!name.is_empty() && !(fixed && name.contains("colour")), "{} {name}", i.id);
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

    #[test]
    fn bands_with_a_fixed_place_are_not_shifted_unseen() {
        for (kind, dx, dy) in [("bordure", 0.0, 0.0), ("pale", 0.05, 0.0), ("fess", 0.0, 0.05)] {
            let mut s = Studio::new(Document::new("t", "heater", Coat::plain("azure").with(Layer::ordinary(kind, "or"))));
            s.select_all();
            s.nudge(0.05, 0.05);
            let LayerKind::Ordinary(o) = &s.coat().layers[0].kind else { panic!() };
            assert_eq!(o.offset, (dx, dy), "{kind}");
        }
        for kind in ["semy", "in_chief", "in_base"] {
            let strewn = Layer::charge("mullet", "or").grp(|g| g.arrangement = Arrangement::of(kind, 6));
            let mut s = Studio::new(Document::new("t", "heater", Coat::plain("azure").with(strewn)));
            s.select_all();
            s.nudge(0.05, 0.05);
            assert!(!s.is_dirty(), "{kind}");
        }
    }

    #[test]
    fn inside_mirrored_arms_right_is_still_right() {
        let mut inset = Layer::inset("square", Coat::plain("or").with(Layer::charge("mullet", "gules").at(0.5, 0.5, 0.3)));
        inset.transform_mut().unwrap().flip_x = true;
        let mut s = Studio::new(Document::new("t", "square", Coat::plain("azure").with(inset)));
        let id = s.doc.coat.layers[0].id;
        s.enter(CoatStep::Inset(id));
        s.select_all();
        let middle = |s: &Studio| {
            use tabard_core::kurbo::Shape as _;
            let out = render(&s.doc, &RenderOptions { draft: true, ..Default::default() });
            out.layers.iter().find(|b| b.id == s.selected_ids()[0]).unwrap().hit.bounding_box().center()
        };
        let before = middle(&s);
        s.nudge(0.1, 0.1);
        assert!(middle(&s).x > before.x + 1.0 && middle(&s).y > before.y + 1.0);
    }

    #[test]
    fn a_division_takes_the_colours_it_shows() {
        let mut s = studio(0);
        let inks = |s: &Studio| s.coat().parts.iter().map(|p| p.fill.main_ink().id()).collect::<Vec<_>>();
        s.coat_mut().parts = ["gules", "or", "vert"].map(|i| Part::from(Fill::from(i))).to_vec();
        s.coat_mut().division.kind = "tierced_per_pale".into();
        s.divide("chequy");
        assert_eq!(inks(&s), ["gules", "or"]);
        // What there was no use for comes back with a division that has one.
        s.divide("per_pale");
        s.divide("tierced_per_fess");
        assert_eq!(inks(&s), ["gules", "or", "vert"]);
        // A plain field keeps the others, though they are not to be seen.
        s.divide("plain");
        assert_eq!((inks(&s).len(), parts_shown(s.coat())), (3, 1));
        // Arms are never lost.
        s.divide("tierced_per_pale");
        s.coat_mut().parts[2].coat = Some(Box::new(Coat::plain("argent")));
        s.divide("per_pale");
        assert!(s.coat().parts[2].coat.is_some());
        // Another design has other colours.
        s.open(Document::new("t", "heater", Coat::plain("azure")));
        s.divide("tierced_per_pale");
        assert_eq!(inks(&s), ["azure", "or", "gules"]);
    }

    #[test]
    fn inside_turned_arms_right_is_still_right() {
        use tabard_core::kurbo::Shape as _;
        for (turn, flip) in [(180.0, false), (90.0, false), (-90.0, true), (45.0, false), (100.0, true)] {
            let star = |x, y| Layer::charge("mullet", "gules").at(x, y, 0.1);
            let coat = Coat::plain("or").with(star(0.3, 0.35)).with(star(0.5, 0.6)).with(star(0.65, 0.4));
            let mut inset = Layer::inset("flag", coat);
            let t = inset.transform_mut().unwrap();
            (t.rotate, t.flip_x, t.stretch) = (turn, flip, 1.3);
            let mut s = Studio::new(Document::new("t", "square", Coat::plain("azure").with(inset)));
            let id = s.doc.coat.layers[0].id;
            s.enter(CoatStep::Inset(id));
            s.select_all();
            let seen = |s: &Studio| {
                let out = render(&s.doc, &RenderOptions { draft: true, ..Default::default() });
                let own = out.layers.iter().filter(|b| b.coat == s.path);
                own.map(|b| b.hit.bounding_box().center()).collect::<Vec<_>>()
            };
            let before = seen(&s);
            s.nudge(0.05, 0.0);
            let after = seen(&s);
            for (a, b) in before.iter().zip(&after) {
                assert!(b.x > a.x + 1.0 && (b.y - a.y).abs() < 0.1, "{turn} {flip}: {a:?} {b:?}");
            }
            s.nudge(0.0, 0.05);
            assert!(seen(&s).iter().zip(&after).all(|(b, a)| b.y > a.y + 1.0 && (b.x - a.x).abs() < 0.1), "{turn} {flip}");
            if turn % 90.0 != 0.0 {
                continue;
            }
            let ids = s.selected_ids();
            let least = |v: &[kurbo::Point]| v.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
            let (from, mut one) = (seen(&s), s.doc.clone());
            s.align(Align::Left, &place::extents(&s.doc, &ids));
            assert!(seen(&s).iter().all(|p| (p.x - least(&from)).abs() < 0.5), "{turn} {flip}: {from:?} {:?}", seen(&s));
            std::mem::swap(&mut s.doc, &mut one);
            s.distribute(true, &place::extents(&s.doc, &ids));
            let mut x: Vec<f64> = seen(&s).iter().map(|p| p.x).collect();
            x.sort_by(f64::total_cmp);
            assert!((x[1] * 2.0 - x[0] - x[2]).abs() < 0.5, "{turn} {flip}: {x:?}");
        }
    }
}
