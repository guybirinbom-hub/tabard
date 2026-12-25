//! Settings of whatever is selected.

use super::field::{coat_sample, edit_part, line_editor};
use super::{place, shape, Tool};
use crate::anatomy::part_names;
use crate::app::App;
use crate::controls::{self, amount, choice, stepper, stepper_by, Unit};
use crate::library::{self, with_site};
use crate::several::{coat_geom, part_name};
use crate::studio::{layer_label, Selection, Studio};
use crate::theme::{self, tones};
use crate::widgets::{self, count, fill_editor, ink_button, kind_picker, optional_ink, row, section, slider, Kit};
use crate::{icons, inks};
use eframe::egui::{self, RichText, Ui};
use tabard_core::*;

pub fn show(app: &mut App, ui: &mut Ui) {
    match app.studio.selection {
        Selection::None => overview(app, ui),
        Selection::Part(i) => part(app, ui, i),
        Selection::Layer(_) if app.studio.selected_ids().len() > 1 => place::group(app, ui),
        Selection::Layer(id) => layer(app, ui, id),
    }
}

/// Nothing selected: the colours of the whole design, and how to get further.
fn overview(app: &mut App, ui: &mut Ui) {
    widgets::heading(ui, "Colours in use");
    let kind = app.studio.doc.style.kind.clone();
    // Where none can be seen there are none to change.
    let used = if inks::shows(&kind, true) { inks::used(&app.studio.doc) } else { vec![] };
    let on_field = inks::used_on_field(&app.studio.doc);
    let palette = app.studio.doc.palette.clone();
    let mut swap = None;
    for (i, ink) in used.iter().enumerate() {
        ui.horizontal(|ui| {
            // By place: named after the colour, the picker would close at the first change of it.
            ui.push_id(("colour in use", i), |ui| {
                let mut new = *ink;
                if inks::of_field(ui, on_field.contains(ink), |ui| ink_button(ui, &palette, &mut new)) {
                    swap = Some((*ink, new));
                }
                ui.label(inks::describe(*ink));
            });
        });
    }
    if let Some((from, to)) = swap {
        inks::replace(&mut app.studio.doc, from, to);
        if used.contains(&to) {
            // The two are one from now on, so this place in the list is gone.
            egui::Popup::close_all(ui.ctx());
        }
    }
    if !used.is_empty() {
        ui.weak("Changing a colour here changes it everywhere.");
        ui.add_space(4.0);
    }
    note(app, ui);
    ui.add_space(10.0);
    let t = tones(ui);
    for (icon, text) in [
        (icons::CURSOR, "Click anything on the design to change it."),
        (icons::CURSOR_CLICK, "Double-click arms or text to work inside them."),
        (icons::HAND, if used.is_empty() { "Drag bands and charges onto the design." } else { "Drag bands, charges and colours onto the design." }),
    ] {
        ui.horizontal(|ui| {
            ui.label(RichText::new(icon).font(theme::icon(17.0)).color(t.weak));
            ui.add(egui::Label::new(RichText::new(text).color(t.weak)).wrap());
        });
    }
}

/// What the style makes of colours, with a way to another one.
fn note(app: &mut App, ui: &mut Ui) {
    let kind = app.studio.doc.style.kind.clone();
    if inks::note_fate(ui, &kind, true) {
        app.show_tool(Tool::Look);
    }
}

fn part(app: &mut App, ui: &mut Ui, i: usize) {
    widgets::heading(ui, &part_name(app.studio.coat(), i));
    edit_part(app, ui, i);
    if !inks::shows(&app.studio.doc.style.kind, inks::is_field(&app.studio.path)) {
        ui.add_space(6.0);
        note(app, ui);
    }
}

fn layer(app: &mut App, ui: &mut Ui, id: u64) {
    let Some(kind) = app.studio.selected_layer().map(|l| l.kind.clone()) else { return };
    let ground = ground_under(app, ui, id);
    ui.push_id(id, |ui| {
        title(app, ui);
        let Some(layer) = app.studio.selected_layer_mut() else { return };
        if !layer.visible {
            ui.add_space(2.0);
            ui.label("This is hidden. Show it to change it.");
            if ui.button(format!("{}  Show", icons::EYE)).clicked() {
                layer.visible = true;
            }
            return;
        }
        if !inks::shows(&app.studio.doc.style.kind, false) {
            note(app, ui);
            ui.add_space(4.0);
        }
        inks::on_ground(ui, ground, |ui| match &kind {
            LayerKind::Ordinary(o) => band(app, ui, id, o),
            LayerKind::Charges(g) => charge(app, ui, g),
            LayerKind::Inset(_) => inset(app, ui, id),
            LayerKind::Text(_) => text_item(app, ui),
            LayerKind::Drawing(_) => {
                let (studio, mut kit) = app.split();
                if let Some(LayerKind::Drawing(d)) = studio.selected_layer_mut().map(|l| &mut l.kind) {
                    drawing(ui, &mut kit, d);
                }
            }
        });
        place::show(app, ui);
        let Some(layer) = app.studio.selected_layer_mut() else { return };
        section(ui, "Effects", false, |ui| {
            amount(ui, "Opacity", &mut layer.opacity, 0.0..=1.0, 1.0, Unit::Percent);
            amount(ui, "Shadow", &mut layer.shadow, 0.0..=1.0, 0.0, Unit::Percent);
        });
    });
}

/// The colour that a layer lies on and has to stand out from. None if there are several.
fn ground_under(app: &App, ui: &Ui, id: u64) -> Option<Ink> {
    // Only an open picker tells.
    if !egui::Popup::is_any_open(ui.ctx()) {
        return None;
    }
    let under = with_site(app, |s| s.beneath(id))?;
    let first = under.first()?.main_ink();
    under.iter().all(|f| f.main_ink() == first).then_some(first)
}

fn title(app: &mut App, ui: &mut Ui) {
    let Some(layer) = app.studio.selected_layer_mut() else { return };
    let hint = layer_label(&Layer { name: String::new(), ..layer.clone() });
    ui.horizontal(|ui| {
        let width = ui.available_width() - 88.0;
        ui.add(egui::TextEdit::singleline(&mut layer.name).hint_text(hint).font(theme::bold(16.0)).desired_width(width)).on_hover_text("Name of this layer");
        ui.spacing_mut().item_spacing.x = 2.0;
        layer_switches(ui, layer);
    });
    if layer.locked {
        ui.weak("Locked: unlock it to move it on the canvas.");
    }
}

/// Eye and padlock.
fn layer_switches(ui: &mut Ui, l: &mut Layer) {
    let (icon, tip) = if l.visible { (icons::EYE, "Hide") } else { (icons::EYE_SLASH, "Show") };
    if widgets::icon_button(ui, icon, tip).clicked() {
        l.visible = !l.visible;
    }
    let (icon, tip) = if l.locked { (icons::LOCK_SIMPLE, "Unlock") } else { (icons::LOCK_SIMPLE_OPEN, "Lock") };
    if widgets::icon_button(ui, icon, tip).clicked() {
        l.locked = !l.locked;
    }
}

/// Line around something: whether there is one, its colour and its width.
pub fn stroke(ui: &mut Ui, palette: &Palette, label: &str, s: &mut Stroke, usual: f64, most: f64) {
    let label_width = |on| if on { label.to_string() } else { format!("{label}: none") };
    let on = s.width > 0.0;
    let mut wanted = on;
    ui.horizontal(|ui| {
        ui.checkbox(&mut wanted, label_width(on));
        if on {
            ink_button(ui, palette, &mut s.ink);
            controls::number(ui, &mut s.width, 0.001..=most, Unit::Percent, 60.0);
        }
    });
    if wanted != on {
        s.width = if wanted { usual } else { 0.0 };
    }
}

// ---- Bands ----

fn band(app: &mut App, ui: &mut Ui, id: u64, old: &Ordinary) {
    let ground = {
        let mut c = app.studio.coat().clone();
        c.layers.clear();
        c
    };
    let divided = ground.division.kind != "plain" && ground.parts.len() > 1;
    let (geom, shown) = (coat_geom(&app.studio.doc, &app.studio.path), old.clone());
    let base = coat_sample(app, ground);
    let make = |kind: &str| {
        let own = Layer::ordinary(kind, old.fill.clone());
        Document { coat: base.coat.clone().with(own), ..base.clone() }
    };
    let (studio, mut kit) = app.split();
    let Some(LayerKind::Ordinary(o)) = studio.selected_layer_mut().map(|l| &mut l.kind) else { return };
    let has = ordinaries::supports(&o.kind);
    kind_picker(ui, &mut kit, "Band", ordinaries::ALL, &mut o.kind, &make);
    counterchanged(ui, divided, &mut o.counterchanged);
    if !o.counterchanged {
        fill_editor(ui, &mut kit, "Colour", &mut o.fill);
    }
    amount(ui, "Size", &mut o.size, 0.1..=place::most_size(ui, &shown, &geom), 1.0, Unit::Percent);
    if has.line {
        let shows: Vec<&str> = lines::ALL.iter().map(|i| i.id).filter(|line| place::takes_line(ui, &shown, &geom, line)).collect();
        line_editor(ui, &mut kit, &mut o.line, &|line| shows.contains(&line));
    }
    if has.count {
        repeats(ui, o, has);
    }
    section(ui, "Trimming", o.cotises > 0 || o.voided || o.edge.width > 0.0, |ui| {
        stroke(ui, &kit.palette, "Contrasting edge", &mut o.edge, 0.012, ordinaries::MOST_EDGE);
        if has.cotises {
            row(ui, "Cotises", |ui| choice(ui, &mut o.cotises, &[
                (0, "None", "No strips alongside"),
                (1, "Single", "Cotised: a thin strip on either side"),
                (2, "Double", "Double cotised: two strips on either side"),
            ]));
        }
        if has.voided {
            ui.checkbox(&mut o.voided, "Hollow (voided)").on_hover_text("Shows the field through the middle");
        }
    });
    section(ui, "Charges on it", true, |ui| place::on_band(app, ui, id));
}

fn repeats(ui: &mut Ui, o: &mut Ordinary, has: ordinaries::Supports) {
    // Labels and frets come in several pieces to begin with, which the model stores as 1.
    let mut n = if o.count <= 1 { has.default_count.max(1) } else { o.count };
    if stepper(ui, "How many", &mut n, if has.default_count > 1 { 2..=has.most_count } else { 1..=has.most_count }) {
        o.count = n;
    }
    if has.gap && n > 1 {
        amount(ui, "Spacing", &mut o.gap, 0.2..=3.0, 1.0, Unit::Percent);
    }
}

fn counterchanged(ui: &mut Ui, divided: bool, on: &mut bool) {
    if divided || *on {
        ui.checkbox(on, "Counterchanged").on_hover_text("Takes the field’s own colours, swapped along its division");
    }
}

// ---- Charges ----

fn charge(app: &mut App, ui: &mut Ui, old: &ChargeGroup) {
    let name = charges::get(&old.charge).map(|c| c.name.clone());
    let name = name.or_else(|| old.charge.strip_prefix("custom:").and_then(|k| app.studio.doc.assets.get(k)).map(|a| a.name.clone()));
    let picked = place::charge_button(app, ui, &old.charge, &name.unwrap_or_else(|| "Charge".into()));
    if let Some(id) = &picked {
        library::replace_charge(app, id);
    }
    let divided = app.studio.coat().division.kind != "plain" && app.studio.coat().parts.len() > 1;
    let palette = app.studio.doc.palette.clone();
    let ground = app.studio.coat().parts.first().map_or_else(|| "azure".into(), |p| p.fill.main_ink());
    let assets = app.studio.doc.assets.clone();
    let (studio, mut kit) = app.split();
    let art = picked.as_ref().unwrap_or(&old.charge).strip_prefix("custom:").and_then(|k| studio.doc.assets.get_mut(k));
    let mut own = false;
    if let Some(art) = art {
        own = !art.tintable;
        let why = inks::locked(ui.ctx());
        let tick = ui.add_enabled(why.is_none(), egui::Checkbox::new(&mut own, "Keep its own colours"));
        tick.on_hover_text("Off lets this artwork take the colours you choose for it, wherever this design uses it").on_disabled_hover_text(why.unwrap_or_default());
        if own == art.tintable {
            art.tintable = !own;
        }
    }
    let Some(LayerKind::Charges(g)) = studio.selected_layer_mut().map(|l| &mut l.kind) else { return };
    let natural = charges::get(&g.charge).is_some_and(|c| c.proper);
    if natural {
        inks::natural(ui, &mut g.proper);
    }
    // A silhouette is of one colour in any case.
    let own = own && g.detail;
    let proper = g.proper && natural;
    if !own && !proper {
        counterchanged(ui, divided, &mut g.counterchanged);
    }
    if !(g.counterchanged || proper || own) {
        fill_editor(ui, &mut kit, "Colour", &mut g.fill);
    }
    // Nor has it claws or a tongue.
    if !proper && !own && g.detail {
        let [second, third] = part_names(&g.charge);
        for (name, ink, start) in [(second, &mut g.second, "gules"), (third, &mut g.third, "azure")] {
            if let Some(name) = name {
                ui.push_id(start, |ui| row(ui, name, |ui| optional_ink(ui, &palette, ink, start.into())));
            }
        }
    }
    ui.checkbox(&mut g.detail, "Inner lines").on_hover_text("Off leaves a clean silhouette");
    stroke(ui, &kit.palette, "Outline", &mut g.outline, 0.012, charges::MOST_OUTLINE);
    charge_shape(ui, g);
    section(ui, "Arrangement", true, |ui| {
        let field = Document { shape: studio_shape(studio), palette, assets, ..Default::default() };
        let Some(LayerKind::Charges(g)) = studio.selected_layer_mut().map(|l| &mut l.kind) else { return };
        arrangement(ui, &mut kit, g, &field, ground);
    });
}

fn studio_shape(studio: &Studio) -> Shape {
    studio.doc.shape.clone()
}

/// Points of a star, petals of a flower and so on, for charges that are computed.
fn charge_shape(ui: &mut Ui, g: &mut ChargeGroup) {
    let c = charges::controls(&g.charge);
    if let Some(r) = c.points {
        let mut n = g.params.points.unwrap_or(r.default);
        if stepper(ui, r.label, &mut n, r.min..=r.max) {
            g.params.points = Some(n);
        }
    }
    if let Some(r) = c.inner {
        let mut v = g.params.inner.unwrap_or(r.default);
        if amount(ui, r.label, &mut v, r.min..=r.max, r.default, Unit::Percent) {
            g.params.inner = Some(v);
        }
    }
    if let Some(default) = c.pierced {
        let mut on = g.params.pierced.unwrap_or(default);
        if ui.checkbox(&mut on, "Pierced").on_hover_text("With a hole in the middle").changed() {
            g.params.pierced = Some(on);
        }
    }
    if charges::halves(&g.charge) {
        ui.checkbox(&mut g.params.demi, "Upper half only").on_hover_text("A demi beast, cut off at the waist");
    }
}

/// Which settings an arrangement has. n = number, f = can turn copies, p = starting angle.
fn arrangement_uses(kind: &str) -> &'static str {
    match kind {
        "single" => "",
        "in_bend" | "in_bend_sinister" | "in_chevron" | "in_chevron_inverted" | "in_cross" | "in_saltire" | "in_pall" | "scatter" | "spiral" => "nf",
        "circle" | "arc" | "in_orle" => "nfp",
        "sunburst" => "np",
        _ => "n",
    }
}

fn arrangement(ui: &mut Ui, kit: &mut Kit, g: &mut ChargeGroup, field: &Document, ground: Ink) {
    let sample = ChargeGroup { transform: Transform { size: 0.85, ..Default::default() }, ..g.clone() };
    let now = g.arrangement.clone();
    let make = |kind: &str| {
        let n = if now.count > 1 { now.count } else { usual_count(kind) };
        let own = ChargeGroup { arrangement: Arrangement { follow: now.follow, ..Arrangement::of(kind, n) }, ..sample.clone() };
        Document { coat: Coat::plain(ground).with(Layer::new(LayerKind::Charges(own))), ..field.clone() }
    };
    let a = &mut g.arrangement;
    if kind_picker(ui, kit, "Layout", arrange::ALL, &mut a.kind, &make) {
        if a.kind != "single" && a.count < 2 {
            a.count = usual_count(&a.kind);
        }
        a.count = a.count.min(most_count(&a.kind));
    }
    let uses = arrangement_uses(&a.kind);
    if !uses.contains('n') {
        return;
    }
    if a.kind == "rows" {
        rows(ui, a);
    }
    if a.rows.is_empty() || a.kind != "rows" {
        // These two fill the field, whatever number that takes.
        let label = if matches!(a.kind.as_str(), "semy" | "grid") { "Columns" } else { "How many" };
        let (range, step) = if in_pairs(&a.kind) { (2..=most_count(&a.kind), 2) } else { (1..=most_count(&a.kind), 1) };
        stepper_by(ui, label, &mut a.count, range, step);
    }
    amount(ui, "Each one", &mut a.item, 0.2..=3.0, 1.0, Unit::Percent);
    amount(ui, "Spacing", &mut a.spread, 0.2..=2.0, 1.0, Unit::Percent);
    if uses.contains('f') {
        ui.checkbox(&mut a.follow, "Turn with the layout").on_hover_text("Each one leans the way the layout runs");
    }
    if uses.contains('p') {
        controls::angle(ui, "Starts at", &mut a.phase);
    }
}

/// Whether an odd number is rounded up to whole pairs.
fn in_pairs(kind: &str) -> bool {
    matches!(kind, "respectant" | "addorsed" | "flanking")
}

/// The largest number that still makes a difference.
fn most_count(kind: &str) -> u32 {
    match kind {
        "corners" => 4,
        "semy" => 24,
        "grid" => 40,
        _ => 100,
    }
}

fn usual_count(kind: &str) -> u32 {
    match kind {
        "single" => 1,
        "respectant" | "addorsed" | "flanking" => 2,
        "corners" | "in_saltire" => 4,
        "in_cross" => 5,
        "in_orle" => 8,
        "semy" | "scatter" | "sunburst" | "spiral" => 20,
        "circle" => 12,
        "star_field" => 50,
        "grid" | "column_pairs" => 6,
        _ => 3,
    }
}

/// "3, 2, 1" typed as text; empty = worked out from the number.
fn rows(ui: &mut Ui, a: &mut Arrangement) {
    row(ui, "Rows", |ui| {
        let id = ui.scope_id().with("rows");
        let shown = a.rows.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
        let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or(shown);
        let r = ui.add(egui::TextEdit::singleline(&mut text).hint_text("automatic, or 3 2 1").desired_width(f32::INFINITY));
        if r.changed() {
            a.rows = parse_rows(&text);
        }
        let typing = r.has_focus(); // Asking inside `data_mut` would lock up.
        ui.data_mut(|d| {
            if typing {
                d.insert_temp(id, text);
            } else {
                d.remove::<String>(id);
            }
        });
    });
}

fn parse_rows(text: &str) -> Vec<u32> {
    let words = text.split(|c: char| !c.is_ascii_digit()).filter_map(|w| w.parse::<u32>().ok());
    words.filter(|n| *n > 0).map(|n| n.min(40)).take(20).collect()
}

// ---- Insets ----

fn inset(app: &mut App, ui: &mut Ui, id: u64) {
    if widgets::primary(ui, format!("{}  Work on these arms", icons::SHIELD)).clicked() {
        app.studio.enter(CoatStep::Inset(id));
        return;
    }
    let palette = app.studio.doc.palette.clone();
    let style = app.studio.doc.style.clone();
    let (studio, mut kit) = app.split();
    let Some(LayerKind::Inset(i)) = studio.selected_layer_mut().map(|l| &mut l.kind) else { return };
    let coat = (*i.coat).clone();
    let before = i.shape.kind.clone();
    kind_picker(ui, &mut kit, "Shape", shapes::ALL, &mut i.shape.kind, &|id| Document {
        shape: Shape::of(id),
        coat: coat.clone(),
        palette: palette.clone(),
        style: style.clone(),
        ..Default::default()
    });
    if i.shape.kind != before {
        i.shape = Shape::of(&i.shape.kind);
    }
    shape::options(ui, &mut i.shape);
    stroke(ui, &kit.palette, "Border", &mut i.edge, 0.012, 0.15);
}

// ---- Text and drawings ----

/// The words and their colour. Everything else about lettering is in the Text panel, which shows
/// these two as well.
fn text_item(app: &mut App, ui: &mut Ui) {
    if app.tool == Tool::Marks && app.tool_open {
        return;
    }
    let (studio, kit) = app.split();
    let Some((id, LayerKind::Text(t))) = studio.selected_layer_mut().map(|l| (l.id, &mut l.kind)) else { return };
    let before = t.clone();
    ui.add(egui::TextEdit::multiline(&mut t.text).desired_rows(2).desired_width(f32::INFINITY).hint_text(super::marks::hint(&t.font)));
    super::marks::written(ui, &t.text, &t.font, &t.between);
    row(ui, "Colour", |ui| ink_button(ui, &kit.palette, &mut t.ink));
    let changed = *t != before;
    if changed {
        super::marks::keep_inside(app, id, &before);
    }
    if ui.button(format!("{}  Font, size and line", icons::TEXT_AA)).clicked() {
        app.show_tool(Tool::Marks);
    }
}

/// Width of the line of a drawing that is not filled, as of the ready figures.
const LINE: f64 = 0.03;

fn drawing(ui: &mut Ui, kit: &mut Kit, d: &mut Drawing) {
    // A line from one point to another has no inside and no bends.
    let straight = matches!(&d.figure, Figure::Path { points, .. } if points.len() < 3);
    let mut filled = d.fill.is_some();
    if (!straight || filled) && ui.checkbox(&mut filled, "Filled").changed() {
        // What unticking took away, and whether the drawing got a line for want of it.
        let id = ui.scope_id().with("unfilled");
        if filled {
            let old = ui.data(|m| m.get_temp::<(Fill, bool)>(id));
            let same = old.filter(|(f, lined)| !lined || f.main_ink() == d.stroke.ink && d.stroke.width == LINE);
            if same.as_ref().is_some_and(|o| o.1) {
                d.stroke.width = 0.0;
            }
            d.fill = Some(same.map_or_else(|| Fill::from(d.stroke.ink), |o| o.0));
        } else if let Some(f) = d.fill.take() {
            let lined = d.stroke.width <= 0.0;
            if lined {
                (d.stroke.ink, d.stroke.width) = (f.main_ink(), LINE);
            }
            ui.data_mut(|m| m.insert_temp(id, (f, lined)));
        }
    }
    if let Some(f) = &mut d.fill {
        fill_editor(ui, kit, "Colour", f);
    }
    stroke(ui, &kit.palette, "Line", &mut d.stroke, 0.012, 0.15);
    match &mut d.figure {
        Figure::Rect { aspect, round } => {
            slider(ui, "Proportion", aspect, 0.1..=8.0, 1.0);
            slider(ui, "Corners", round, 0.0..=0.5, 0.0);
        }
        Figure::Ellipse { aspect } => {
            slider(ui, "Proportion", aspect, 0.1..=8.0, 1.0);
        }
        Figure::Polygon { sides } => {
            count(ui, "Sides", sides, 3..=16);
        }
        Figure::Star { points, inner } => {
            count(ui, "Points", points, 3..=32);
            slider(ui, "Depth", inner, 0.1..=0.95, 0.4);
        }
        Figure::Path { .. } if straight => {}
        Figure::Path { closed, smooth, .. } => {
            ui.checkbox(closed, "Closed");
            ui.checkbox(smooth, "Smooth");
        }
        Figure::Shape { .. } => {
            ui.weak("Double-click the drawing to move its points.");
        }
        Figure::Arc { sweep, width } => {
            amount(ui, "Length", sweep, 5.0..=360.0, 180.0, Unit::Degrees);
            slider(ui, "Band width", width, 0.02..=1.0, 0.3);
        }
        Figure::Ribbon { bend, tail } => {
            slider(ui, "Bend", bend, -1.0..=1.0, 0.35);
            slider(ui, "Tails", tail, 0.0..=1.0, 0.6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_read_leniently() {
        assert_eq!(parse_rows("3, 2 and 1"), [3, 2, 1]);
        assert!(parse_rows("auto").is_empty());
        assert_eq!(parse_rows("0 9999999 5"), [40, 5]);
    }

    /// The table must not hide a setting that works, nor show one that does nothing.
    #[test]
    fn arrangements_show_the_settings_they_use() {
        let geom = shapes::geom(&Shape::of("flag"));
        let t = Transform::default();
        let mut wrong = vec![];
        for i in arrange::ALL {
            let base = Arrangement { spread: 0.9, ..Arrangement::of(i.id, usual_count(i.id).max(3)) };
            let at = |a: Arrangement| arrange::places(&a, &t, &geom, 0.8);
            let plain = at(base.clone());
            let uses = arrangement_uses(i.id);
            let turned = at(Arrangement { follow: true, ..base.clone() });
            if uses.contains('f') != (turned != plain) {
                wrong.push((i.id, "turning"));
            }
            let started = at(Arrangement { phase: 25.0, ..base.clone() });
            if uses.contains('p') != (started != plain) {
                wrong.push((i.id, "starting angle"));
            }
            let most = most_count(i.id);
            if most < 100 && (at(Arrangement { count: most, ..base.clone() }) != at(Arrangement { count: most + 5, ..base.clone() }) || at(Arrangement { count: most, ..base.clone() }) == at(Arrangement { count: most - 1, ..base.clone() })) {
                wrong.push((i.id, "largest number"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
}
