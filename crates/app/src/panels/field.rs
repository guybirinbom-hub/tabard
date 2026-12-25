//! Division of the field and its colours, and ordinaries laid over it.

use super::{add, shape::group_tabs};
use crate::app::App;
use crate::carry::What;
use crate::controls::{amount, small_icon, stepper, stepper_by, weight_bar, Unit};
use crate::fingerprint;
use crate::several::{self, coat_geom, next_ink, part_name, region_count};
use crate::studio::{name_in, Selection};
use crate::theme::{self, tones};
use crate::widgets::{self, carried_grid, fill_editor, heading, kind_picker, plain_sample, section, Kit};
use crate::{icons, inks};
use eframe::egui::{self, pos2, vec2, Color32, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use tabard_core::{divisions, lines, ordinaries as ord, util, Coat, CoatStep, Division, Document, Fill, Info, Ink, Layer, LayerKind, Line, Palette, Part, Shape};

/// Parts that get a row each; more are shown as small numbered swatches.
const ROWS: usize = 6;

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Field");
    parts(app, ui);
    let coat = app.studio.coat().clone();
    if coat.division.kind != "plain" {
        section(ui, "Dividing lines", true, |ui| {
            let (studio, mut kit) = app.split();
            division_options(ui, &mut kit, studio.coat_mut());
        });
    }
    hold_still(ui, "division tiles", &coat.division.kind);
    section(ui, "Division", true, |ui| {
        let base = coat_sample(app, Coat::default());
        let spare = app.studio.spare_parts().to_vec();
        let make = |id: &str| Document { coat: recoloured(&coat, id, &spare), ..base.clone() };
        // No single tile has every colour.
        let shown = Coat { division: Division { weights: vec![], ..coat.division.clone() }, parts: coat.parts.clone(), layers: vec![] };
        let version = fingerprint::of(&(fingerprint::fingerprint(&Document { coat: shown, ..base.clone() }), &spare));
        let group = group_tabs(ui, "division", divisions::ALL);
        let list = in_group(divisions::ALL, group);
        let (studio, mut kit) = app.split();
        if let Some(id) = carried_grid(ui, &mut kit, "division", &list, &coat.division.kind, &make, Some(version), None) {
            studio.divide(&id);
            if !matches!(studio.selection, Selection::Part(i) if i < studio.coat().parts.len()) {
                studio.selection = Selection::Part(0);
            }
        }
    });
}

/// Keeps what follows under the pointer when a change of `kind`, such as choosing a tile, makes the
/// controls above it grow.
pub fn hold_still(ui: &Ui, salt: impl std::hash::Hash + std::fmt::Debug, kind: &str) {
    let id = egui::Id::unique(("hold still", salt));
    let top = ui.cursor().min.y;
    let now = ui.ctx().cumulative_frame_nr();
    let before = ui.data(|d| d.get_temp::<(String, f32, u64)>(id));
    // Only while it is in view: a change made elsewhere is no reason to scroll.
    if let Some((_, y, _)) = before.filter(|(k, y, seen)| k != kind && y != &top && seen + 1 >= now) {
        ui.scroll_with_delta_animation(vec2(0.0, y - top), egui::style::ScrollAnimation::none());
    }
    ui.data_mut(|d| d.insert_temp(id, (kind.to_string(), top, now)));
}

fn in_group(list: &[Info], group: &str) -> Vec<Info> {
    list.iter().filter(|i| group.is_empty() || i.group == group).copied().collect()
}

/// A document showing `coat` with the outline of the coat being edited, in the design's style.
pub fn coat_sample(app: &App, coat: Coat) -> Document {
    let doc = &app.studio.doc;
    let shape = if app.studio.path.is_empty() {
        doc.shape.clone()
    } else {
        let inset = match app.studio.path.last() {
            Some(CoatStep::Inset(id)) => doc.find_layer(*id),
            _ => None,
        };
        match inset.map(|(_, l)| &l.kind) {
            Some(LayerKind::Inset(i)) => i.shape.clone(),
            _ => {
                let r = coat_geom(doc, &app.studio.path).rect;
                Shape { ratio: (r.width() / r.height()).clamp(0.3, 3.0), ..Shape::of("flag") }
            }
        }
    };
    let mut d = Document { shape, coat, style: doc.style.clone(), palette: doc.palette.clone(), assets: doc.assets.clone(), ..Default::default() };
    d.background.margin = 0.02;
    d
}

/// The coat as [`crate::studio::Studio::divide`] would divide it, without anything lying on it.
fn recoloured(coat: &Coat, kind: &str, spare: &[Part]) -> Coat {
    let parts = several::parts_for(coat, kind, spare).into_iter().map(|p| Part::from(p.fill)).collect();
    Coat { division: Division { kind: kind.into(), weights: vec![], ..coat.division.clone() }, parts, layers: vec![] }
}

// ---- Colours of the parts ----

/// Something to do to the parts after they have been drawn.
enum Act {
    Enter(usize),
    Remove(usize),
    Swap(usize, usize),
}

/// The colours of the parts, each of which can become a coat of its own.
fn parts(app: &mut App, ui: &mut Ui) {
    if app.studio.coat().parts.is_empty() {
        app.studio.coat_mut().parts.push(Part::default());
    }
    let coat = app.studio.coat().clone();
    let plain = coat.division.kind == "plain";
    // A plain field uses only the first; the others wait for the next division.
    let n = if plain { 1 } else { coat.parts.len() };
    let selected = if n == 1 { Some(0) } else { super::is_part_selected(app) };
    let mut act = None;
    if plain && coat.parts.first().is_some_and(|p| p.coat.is_none()) {
        part_editor(app, ui, 0, &mut act);
    } else if n <= ROWS {
        for i in 0..n {
            part_row(app, ui, &coat, i, selected == Some(i), &mut act);
            if selected == Some(i) {
                egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 0, top: 2, bottom: 6 }).show(ui, |ui| part_editor(app, ui, i, &mut act));
            }
        }
    } else {
        part_chips(app, ui, &coat, selected);
        match selected {
            Some(i) if i < n => {
                ui.label(RichText::new(part_name(&coat, i)).font(theme::bold(15.0)));
                part_editor(app, ui, i, &mut act);
            }
            _ => {
                ui.weak("Choose a part here or on the design to change it.");
            }
        }
    }
    if !plain {
        part_actions(app, ui);
    }
    match act {
        Some(Act::Enter(i)) => app.studio.enter_part(i),
        Some(Act::Remove(i)) if n > 1 => {
            app.studio.coat_mut().parts.remove(i);
        }
        Some(Act::Swap(a, b)) if a.max(b) < n => app.studio.coat_mut().parts.swap(a, b),
        _ => {}
    }
}

/// Picture of a part's fill or arms; plain colours are painted directly.
fn part_swatch(app: &mut App, ui: &Ui, rect: Rect, part: &Part, slot: &str) {
    let t = tones(ui);
    let line = Stroke::new(1.0, t.line);
    if let (Fill::Solid { ink }, None) = (&part.fill, &part.coat) {
        return inks::swatch(ui.painter(), rect, app.studio.doc.palette.resolve(*ink), line);
    }
    let ratio = rect.width() / rect.height();
    // Going into a part or out of it changes nothing in the design, but the parts are others then.
    let slot = format!("{slot} {:?}", app.studio.path);
    let version = fingerprint::of(&(app.thumbs.design(), ratio));
    let make = || {
        let coat = part.coat.as_deref().cloned().unwrap_or_else(|| Coat::plain(part.fill.clone()));
        let mut d = plain_sample(coat);
        d.shape = Shape { ratio: f64::from(ratio), ..Shape::of("flag") };
        d.palette = app.studio.doc.palette.clone();
        d.assets = app.studio.doc.assets.clone();
        d
    };
    if let Some(tex) = app.thumbs.live(&slot, version, 96, make) {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(tex.id(), rect, whole, Color32::WHITE);
    }
    ui.painter().rect_stroke(rect, 3.0, line, StrokeKind::Outside);
}

fn part_row(app: &mut App, ui: &mut Ui, coat: &Coat, i: usize, on: bool, act: &mut Option<Act>) {
    let t = tones(ui);
    let alone = coat.division.kind == "plain";
    let part = &coat.parts[i];
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click_and_drag());
    let held = resp.dnd_hover_payload::<PartNo>().is_some();
    let fill = if held { t.accent } else if on && !alone { t.raised } else if resp.hovered() { t.raised.gamma_multiply(0.6) } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 6.0, fill);
    if on && !alone {
        ui.painter().rect_filled(Rect::from_min_size(rect.min + vec2(0.0, 6.0), vec2(3.0, 26.0)), 1.5, t.accent);
    }
    let swatch = Rect::from_min_size(rect.min + vec2(8.0, 5.0), vec2(42.0, 28.0));
    part_swatch(app, ui, swatch, part, &format!("part {i}"));
    let what = match (&part.coat, &part.fill) {
        (Some(c), _) => format!("Own arms, {}", util::find(divisions::ALL, &c.division.kind).map_or("plain", |k| k.name).to_lowercase()),
        (None, Fill::Solid { ink }) => inks::describe(*ink),
        (None, Fill::Pattern { kind, .. }) => name_in(tabard_core::patterns::ALL, kind),
        (None, Fill::Gradient { a, b, .. }) => format!("{} to {}", a.name(), b.name()),
    };
    let name = part_name(coat, i);
    let width = rect.width() - 96.0;
    let a = widgets::one_line(ui, &name, 15.0, t.text, width);
    let b = widgets::one_line(ui, &what, 12.5, t.weak, width);
    ui.painter().galley(rect.min + vec2(58.0, 3.0), a, t.text);
    ui.painter().galley(rect.min + vec2(58.0, 21.0), b, t.weak);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &name));

    if alone {
        return;
    }
    let button = Rect::from_center_size(rect.right_center() - vec2(18.0, 0.0), vec2(30.0, 28.0));
    let tip = if part.coat.is_some() { "Work on these arms" } else { "Put arms of their own in here" };
    let arms = ui.put(button, egui::Button::new(RichText::new(icons::SHIELD).font(theme::icon(17.0)).color(t.weak)).frame_when_inactive(false)).on_hover_text(tip);
    if arms.clicked() || (resp.double_clicked() && part.coat.is_some()) {
        *act = Some(Act::Enter(i));
    } else if resp.clicked() {
        app.studio.selection = Selection::Part(i);
    }
    if !can_swap(app) {
        resp.on_hover_text("Click to change it.");
        return;
    }
    resp.dnd_set_drag_payload(PartNo(i));
    if let Some(from) = resp.dnd_release_payload::<PartNo>() {
        *act = Some(Act::Swap(from.0, i));
    }
    resp.on_hover_text("Click to change it. Drag it onto another part to swap the two.");
}

/// A part being dragged onto another one.
struct PartNo(usize);

fn part_chips(app: &mut App, ui: &mut Ui, coat: &Coat, selected: Option<usize>) {
    let t = tones(ui);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for (i, part) in coat.parts.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 34.0), Sense::click_and_drag());
            part_swatch(app, ui, rect.shrink(2.0), part, &format!("part {i}"));
            if selected == Some(i) || resp.hovered() {
                ui.painter().rect_stroke(rect, 5.0, Stroke::new(2.0, if selected == Some(i) { t.accent } else { t.weak }), StrokeKind::Inside);
            }
            if can_swap(app) {
                resp.dnd_set_drag_payload(PartNo(i));
            }
            if let Some(from) = resp.dnd_release_payload::<PartNo>() {
                if from.0 < coat.parts.len() {
                    app.studio.coat_mut().parts.swap(from.0, i);
                }
            }
            if resp.clicked() {
                app.studio.selection = Selection::Part(i);
            }
            if resp.double_clicked() && part.coat.is_some() {
                app.studio.enter_part(i);
            }
            resp.on_hover_text(part_name(coat, i));
        }
    });
}

/// Fill of one part, or what to do with the arms in it. Also shown by the inspector.
pub fn edit_part(app: &mut App, ui: &mut Ui, i: usize) {
    let mut act = None;
    part_editor(app, ui, i, &mut act);
    match act {
        Some(Act::Enter(i)) => app.studio.enter_part(i),
        Some(Act::Remove(i)) if app.studio.coat().parts.len() > 1 => {
            app.studio.coat_mut().parts.remove(i);
        }
        _ => {}
    }
}

fn part_editor(app: &mut App, ui: &mut Ui, i: usize, act: &mut Option<Act>) {
    let ground = neighbour(app.studio.coat(), i);
    let field = inks::is_field(&app.studio.path);
    let free = inks::shows(&app.studio.doc.style.kind, field);
    let hidden = is_nowhere(app, i);
    let (studio, mut kit) = app.split();
    let coat = studio.coat_mut();
    let wanted = divisions::uses(&coat.division.kind).fills;
    let (n, divided) = (coat.parts.len(), coat.division.kind != "plain");
    let quartered = coat.division.kind.starts_with("quarterly");
    let Some(p) = coat.parts.get_mut(i) else { return };
    ui.push_id(("part editor", i), |ui| {
        if p.coat.is_some() {
            ui.horizontal(|ui| {
                if widgets::primary(ui, "Work on these arms").clicked() {
                    *act = Some(Act::Enter(i));
                }
                if ui.button("Clear").on_hover_text("Take the arms out and go back to a colour").clicked() {
                    p.coat = None;
                }
            });
            return;
        }
        if hidden {
            ui.weak("There are too few pieces for this colour to show.");
        }
        ui.add_enabled_ui(!hidden, |ui| {
            inks::on_ground(ui, ground, |ui| inks::of_field(ui, field, |ui| fill_editor(ui, &mut kit, "Colour", &mut p.fill)));
        });
        ui.horizontal(|ui| {
            let label = if quartered { "Put arms in this quarter" } else { "Put arms in this part" };
            if divided && !hidden && ui.button(format!("{}  {label}", icons::SHIELD)).clicked() {
                *act = Some(Act::Enter(i));
            }
            if n > wanted.max(1) && divided && small_icon(ui, icons::TRASH, "Take this colour out", free).clicked() {
                *act = Some(Act::Remove(i));
            }
        });
    });
}

/// Whether a part is left without a piece of the field, as when stripes have been taken away.
fn is_nowhere(app: &App, i: usize) -> bool {
    // While a new picture is being drawn the last one tells nothing.
    if app.preview.is_working() || app.thumbs.is_design_changing() {
        return false;
    }
    let Some(pic) = &app.preview.picture else { return false };
    let mut here = pic.output.regions.iter().filter(|r| r.coat == app.studio.path).peekable();
    here.peek().is_some() && here.all(|r| r.part != i)
}

/// The colour next to a part, to judge contrast against.
fn neighbour(coat: &Coat, i: usize) -> Option<Ink> {
    let n = coat.parts.len();
    if coat.division.kind == "plain" || n < 2 {
        return None;
    }
    let other = if i == 0 { 1 } else { i - 1 };
    coat.parts.get(other).filter(|p| p.coat.is_none()).map(|p| p.fill.main_ink())
}

/// Whether it can be seen that parts change places. Arms in them always can, colours not in every style.
pub fn can_swap(app: &App) -> bool {
    app.studio.coat().parts.iter().any(|p| p.coat.is_some()) || inks::shows(&app.studio.doc.style.kind, inks::is_field(&app.studio.path))
}

fn part_actions(app: &mut App, ui: &mut Ui) {
    let geom = coat_geom(&app.studio.doc, &app.studio.path);
    let turns = can_swap(app);
    let kind = &app.studio.doc.style.kind;
    let locked = inks::why_locked(kind).filter(|_| !inks::shows(kind, inks::is_field(&app.studio.path)));
    let coat = app.studio.coat_mut();
    let why = locked.unwrap_or_default();
    let free = why.is_empty();
    let n = coat.parts.len();
    let regions = region_count(coat, &geom);
    let uses = divisions::uses(&coat.division.kind);
    let usual = uses.fills;
    // Where the number of pieces can change, buttons that come and go with it would move the rest.
    let countable = uses.regions.is_none();
    let mut added = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        if n > 1 {
            let (icon, text, tip) = if n == 2 { (icons::SWAP, "Swap", "Exchange the two colours") } else { (icons::ARROW_CLOCKWISE, "Rotate", "Move every colour on to the next part") };
            if ui.add_enabled(turns, egui::Button::new(format!("{icon}  {text}"))).on_hover_text(tip).on_disabled_hover_text(&why).clicked() {
                coat.parts.rotate_right(1);
            }
        }
        let more = n < regions.min(24);
        if (more || countable) && ui.add_enabled(more && free, egui::Button::new(format!("{}  Colour", icons::PLUS))).on_hover_text("Let one more colour take turns").on_disabled_hover_text(&why).clicked() {
            let ink = next_ink(coat);
            coat.parts.push(Part::from(Fill::from(ink)));
            added = true;
        }
        let apart = n < regions && regions <= 24;
        if (apart || countable) && ui.add_enabled(apart && free, egui::Button::new("Each piece by itself")).on_hover_text(format!("Give all {regions} pieces a colour of their own")).on_disabled_hover_text(&why).clicked() {
            several::separate_parts(coat, &geom);
        }
        if n > usual.max(1) && ui.add_enabled(free, egui::Button::new(format!("Back to {usual}"))).on_hover_text(format!("Use only the first {usual} colours again")).on_disabled_hover_text(&why).clicked() {
            coat.parts.truncate(usual.max(1));
        }
    });
    if added {
        app.studio.selection = Selection::Part(n);
    }
}

// ---- Where and how the lines run ----

fn division_options(ui: &mut Ui, kit: &mut Kit, coat: &mut Coat) {
    let uses = divisions::uses(&coat.division.kind);
    let n = if uses.count { coat.division.count.clamp(1, 60) as usize } else { 3 };
    if uses.weights {
        stripes(ui, kit, coat, n, uses.count);
    } else if uses.count {
        let (range, step) = divisions::counts(&coat.division.kind);
        stepper_by(ui, "Pieces", &mut coat.division.count, range, step);
    }
    let d = &mut coat.division;
    if uses.offset {
        amount(ui, "Shift", &mut d.offset, divisions::offsets(&d.kind), 0.0, Unit::Percent);
    }
    if uses.line {
        let as_is = d.clone();
        line_editor(ui, kit, &mut d.line, &|line| divisions::takes_line(&as_is, line));
    }
    if !uses.weights && !uses.count && !uses.offset && !uses.line {
        ui.weak("Nothing to adjust here.");
    }
}

/// Stripes as a bar to drag, with buttons for more, fewer and equal ones.
fn stripes(ui: &mut Ui, kit: &Kit, coat: &mut Coat, mut n: usize, countable: bool) {
    if countable {
        let d = &mut coat.division;
        let mut count = n as u32;
        if stepper(ui, "Stripes", &mut count, 2..=40) {
            if !d.weights.is_empty() {
                // All widths there were, and what is left of them. Whoever types 12 comes by 1, and
                // whoever drags may go too far, so those that were cut off come back.
                let id = ui.scope_id().with("stripe widths");
                let known = ui.data(|m| m.get_temp::<(Vec<f64>, Vec<f64>)>(id)).filter(|k| k.1 == d.weights);
                let mut all = known.map_or_else(|| d.weights.clone(), |k| k.0);
                // New stripes are as wide as the average one.
                let mean = all.iter().sum::<f64>() / all.len() as f64;
                all.resize(all.len().max(count as usize), mean);
                d.weights = all[..count as usize].to_vec();
                ui.data_mut(|m| m.insert_temp(id, (all, d.weights.clone())));
            }
            d.count = count;
            n = count as usize;
        }
    }
    let inks: Vec<Color32> = (0..n)
        .map(|i| {
            let part = coat.parts.get(coat.part_index(i, i % 2, n));
            widgets::color(kit.palette.resolve(part.map_or_else(Default::default, |p| p.fill.main_ink())))
        })
        .collect();
    let d = &mut coat.division;
    weight_bar(ui, n, &mut d.weights, &|i| inks[i.min(inks.len() - 1)]);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Drag the joints to make stripes wider.").size(13.0).color(tones(ui).weak));
        if !d.weights.is_empty() && ui.small_button("Equal").on_hover_text("All stripes the same width").clicked() {
            d.weights.clear();
        }
    });
}

pub fn line_editor(ui: &mut Ui, kit: &mut Kit, line: &mut Line, shows: &dyn Fn(&str) -> bool) {
    let list: Vec<Info> = lines::ALL.iter().filter(|i| shows(i.id) || i.id == line.kind).copied().collect();
    kind_picker(ui, kit, "Line", &list, &mut line.kind, &|id| {
        let mut d = plain_sample(Coat::divided("per_fess", vec![Fill::from("gules"), Fill::from("argent")]).line(id));
        d.style.kind = "flat".into();
        d
    });
    // Where it is unseen at its usual size, a design made elsewhere can still have it in one that shows.
    if line.kind != "plain" && (shows(&line.kind) || (line.scale, line.depth) != (1.0, 1.0)) {
        let size = if lines::is_single(&line.kind) { "Width" } else { "Wave size" };
        if lines::has_width(&line.kind) {
            amount(ui, size, &mut line.scale, 0.3..=3.0, 1.0, Unit::Percent);
        }
        amount(ui, "Depth", &mut line.depth, 0.1..=2.5, 1.0, Unit::Percent);
    }
}

// ---- Bands ----

pub fn ordinaries(app: &mut App, ui: &mut Ui) {
    heading(ui, "Bands and borders");
    ui.weak("Click to lay one over the field, or drag it onto the design.");
    let mut ground = app.studio.coat().clone();
    let ink = band_ink(&ground, &app.studio.doc.palette);
    ground.layers.clear();
    let base = coat_sample(app, ground);
    let make = |id: &str| Document { coat: base.coat.clone().with(Layer::ordinary(id, ink)), ..base.clone() };
    let group = group_tabs(ui, "ordinary", ord::ALL);
    let list = in_group(ord::ALL, group);
    let cargo = |id: &str| What::Layer(Box::new(Layer::ordinary(id, ink)));
    let (_, mut kit) = app.split();
    if let Some(id) = carried_grid(ui, &mut kit, "ordinary", &list, "", &make, None, Some(&cargo)) {
        add(app, Layer::ordinary(&id, ink));
    }
}

/// A tincture that shows on the whole field, preferably not that of a band already there.
pub fn band_ink(coat: &Coat, palette: &Palette) -> Ink {
    let fills = |i: &Ink| palette.resolve(*i);
    let ground: Vec<Ink> = coat.parts.iter().take(if coat.division.kind == "plain" { 1 } else { usize::MAX }).flat_map(|p| p.fill.inks()).collect();
    let bands: Vec<Ink> = coat.layers.iter().filter_map(|l| if let LayerKind::Ordinary(o) = &l.kind { Some(o.fill.main_ink()) } else { None }).collect();
    let metal = ground.first().is_some_and(|i| if let Ink::T(_) = i { several::is_metal(*i) } else { fills(i).luminance() > 0.35 });
    let score = |rank: usize, ink: &Ink| {
        let contrast = ground.iter().map(|g| fills(ink).contrast(fills(g))).fold(3.0, f64::min);
        // The very same colour would not show at all.
        let contrast = if contrast < 1.01 { -9.0 } else { contrast };
        contrast - if several::is_metal(*ink) == metal { 1.0 } else { 0.0 } - if bands.contains(ink) { 1.0 } else { 0.0 } - rank as f64 * 0.1
    };
    let choices = ["or", "gules", "argent", "azure", "sable", "vert"].map(Ink::from);
    choices.into_iter().enumerate().max_by(|a, b| score(a.0, &a.1).total_cmp(&score(b.0, &b.1))).map_or_else(Default::default, |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_bands_differ_from_everything_they_lie_on() {
        let p = Palette::default();
        assert_eq!(band_ink(&Coat::plain("azure"), &p), "or".into());
        assert_eq!(band_ink(&Coat::plain("or"), &p), "gules".into());
        // Colours are compared, not names.
        let gold = Ink::Custom(p.resolve("or".into()));
        for parts in [vec!["gules", "or"], vec!["gules", "or", "argent", "sable"], vec!["or", "gules", "azure", "sable"]] {
            let parts: Vec<Fill> = parts.into_iter().map(|i| if i == "or" { gold.into() } else { i.into() }).collect();
            let ink = band_ink(&Coat::divided("barry", parts.clone()), &p);
            assert!(parts.iter().all(|f| p.resolve(f.main_ink()) != p.resolve(ink)), "{}", ink.id());
        }
        let again = Coat::plain("azure").with(Layer::ordinary("fess", "or"));
        assert_eq!(band_ink(&again, &p), "argent".into());
    }

    /// Clicking a tile gives what it shows.
    #[test]
    fn division_tiles_show_what_a_click_gives() {
        let mut coat = Coat::divided("barry", vec!["gules".into(), "or".into(), "vert".into(), "sable".into()]);
        (coat.division.count, coat.division.offset) = (14, 0.2);
        for i in divisions::ALL {
            let mut s = crate::studio::Studio::new(Document::new("t", "heater", coat.clone()));
            for kind in ["per_pale", i.id] {
                let tile = recoloured(s.coat(), kind, s.spare_parts());
                s.divide(kind);
                assert_eq!(&tile, s.coat(), "{kind}");
            }
        }
    }
}
