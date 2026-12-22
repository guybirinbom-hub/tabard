//! Everything lying on the design as a tree, top first, with arms inside arms indented below.

use super::place::charge_picture;
use crate::app::App;
use crate::canvas::layer_menu;
use crate::library::with_site;
use crate::preview::fingerprint;
use crate::several::part_name;
use crate::studio::{layer_label, name_in, Selection};
use crate::theme::{self, tones};
use crate::widgets::{self, icon_button_if, plain_sample};
use crate::icons;
use eframe::egui::{self, vec2, Align2, Color32, Key, Rect, Response, Sense, Stroke, Ui};
use std::collections::HashSet;
use tabard_core::{divisions, Coat, CoatStep, Document, Layer, LayerKind, Shape};

#[derive(Default)]
pub struct State {
    /// Arms whose contents are shown, besides those being worked on.
    open: HashSet<Vec<CoatStep>>,
    renaming: Option<(u64, String)>,
}

enum What {
    Layer(Box<Layer>),
    /// The coat's division and colours.
    Field(String),
    /// Arms inside a part of the field.
    Part(usize, String),
}

struct Row {
    depth: usize,
    /// The coat this row belongs to.
    path: Vec<CoatStep>,
    what: What,
    /// The arms this row leads to, and whether their contents are listed.
    inside: Option<(Vec<CoatStep>, bool)>,
}

const ROW: f32 = 36.0;

pub fn show(app: &mut App, ui: &mut Ui) {
    widgets::heading(ui, "Layers");
    let rows = tree(app);
    let height = (ui.available_height() * 0.42).max(150.0);
    egui::ScrollArea::vertical().id_salt("layers").max_height(height).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for r in &rows {
            row(app, ui, r);
        }
    });
    if app.studio.doc.coat.layers.is_empty() && rows.len() == 1 {
        ui.weak("Nothing lies on the field yet. Add bands, charges or text from the left.");
    }
    actions(app, ui);
}

fn tree(app: &App) -> Vec<Row> {
    let mut rows = vec![];
    walk(app, &app.studio.doc.coat, &mut vec![], &mut rows);
    rows
}

fn walk(app: &App, coat: &Coat, path: &mut Vec<CoatStep>, rows: &mut Vec<Row>) {
    let depth = path.len();
    let is_open = |p: &[CoatStep]| app.studio.path.starts_with(p) || app.panels.layers.open.contains(p);
    let nested = |step: CoatStep, coat: Option<&Coat>, what: What, path: &mut Vec<CoatStep>, rows: &mut Vec<Row>| {
        let mut inside = path.clone();
        inside.push(step);
        let open = is_open(&inside);
        rows.push(Row { depth, path: path.clone(), what, inside: coat.map(|_| (inside.clone(), open)) });
        if let (Some(c), true) = (coat, open) {
            walk(app, c, &mut inside, rows);
        }
    };
    for l in coat.layers.iter().rev() {
        let inner = match &l.kind {
            LayerKind::Inset(i) => Some(&*i.coat),
            _ => None,
        };
        nested(CoatStep::Inset(l.id), inner, What::Layer(Box::new(l.clone())), path, rows);
    }
    let field = name_in(divisions::ALL, &coat.division.kind).to_lowercase();
    rows.push(Row { depth, path: path.clone(), what: What::Field(format!("Field: {field}")), inside: None });
    for (i, p) in coat.parts.iter().enumerate() {
        if let Some(c) = &p.coat {
            nested(CoatStep::Part(i), Some(c), What::Part(i, part_name(coat, i)), path, rows);
        }
    }
}

/// A layer being dragged to another place in the list.
struct LayerNo(u64);

fn row(app: &mut App, ui: &mut Ui, r: &Row) {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
    let on = is_on(app, r);
    let fill = if on { t.accent } else if resp.hovered() { t.raised } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 6.0, fill);
    let mut x = rect.min.x + 4.0 + r.depth as f32 * 14.0;
    let ink = |weak: bool| if on { t.on_accent } else if weak { t.weak } else { t.text };

    if let Some((inside, open)) = &r.inside {
        let caret = Rect::from_min_size(egui::pos2(x - 2.0, rect.min.y), vec2(16.0, ROW));
        let c = ui.interact(caret, resp.id.with("caret"), Sense::click()).on_hover_text("Show or hide what is inside");
        ui.painter().text(caret.center(), Align2::CENTER_CENTER, if *open { icons::CARET_DOWN } else { icons::CARET_RIGHT }, theme::icon(12.0), ink(true));
        if c.clicked() {
            let set = &mut app.panels.layers.open;
            if *open { set.remove(inside); } else { set.insert(inside.clone()); }
            if *open && app.studio.path.starts_with(inside) {
                app.studio.path = r.path.clone();
                app.studio.selection = Selection::None;
            }
        }
    }
    x += 15.0;
    let pic = Rect::from_min_size(egui::pos2(x, rect.min.y + 3.0), vec2(30.0, 30.0));
    thumbnail(app, ui, r, pic);
    let label = Rect::from_min_max(egui::pos2(pic.max.x + 8.0, rect.min.y), rect.right_bottom() - vec2(56.0, 0.0));
    let (text, visible) = match &r.what {
        What::Layer(l) => (layer_label(l), l.visible),
        What::Field(s) | What::Part(_, s) => (s.clone(), true),
    };
    if !rename(app, ui, r, label) {
        let g = widgets::one_line(ui, &text, 15.0, ink(!visible || !app.studio.path.starts_with(&r.path)), label.width());
        ui.painter().galley(egui::pos2(label.min.x, label.center().y - g.size().y / 2.0), g, t.text);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &text));
    if let What::Layer(l) = &r.what {
        switches(app, ui, l, rect, &resp, ink(false));
    }
    act(app, ui, r, &resp);
}

fn is_on(app: &App, r: &Row) -> bool {
    match &r.what {
        What::Layer(l) => app.studio.is_selected(l.id),
        What::Field(_) => app.studio.path == r.path && matches!(app.studio.selection, Selection::Part(_)),
        What::Part(..) => false,
    }
}

fn act(app: &mut App, ui: &Ui, r: &Row, resp: &Response) {
    let add = ui.input(|i| i.modifiers.shift || i.modifiers.command);
    match &r.what {
        What::Layer(l) => {
            if resp.double_clicked() {
                app.panels.layers.renaming = Some((l.id, l.name.clone()));
            } else if resp.clicked() && add {
                app.studio.toggle_selected(l.id);
            } else if resp.clicked() || (resp.secondary_clicked() && !app.studio.is_selected(l.id)) {
                app.studio.select_layer(l.id);
            }
            resp.context_menu(|ui| layer_menu(app, ui));
            resp.dnd_set_drag_payload(LayerNo(l.id));
        }
        What::Field(_) if resp.clicked() => {
            app.studio.select_part(r.path.clone(), 0);
            app.tool = super::Tool::Field;
        }
        What::Part(i, _) if resp.clicked() => {
            app.studio.path = r.path.clone();
            app.studio.enter_part(*i);
        }
        _ => {}
    }
    drop_here(app, ui, r, resp);
}

/// Shows where a dragged layer would go and puts it there: above or below a row, or into arms.
fn drop_here(app: &mut App, ui: &Ui, r: &Row, resp: &Response) {
    if resp.dnd_hover_payload::<LayerNo>().is_none() {
        return;
    }
    let Some(p) = ui.ctx().pointer_latest_pos() else { return };
    let f = (p.y - resp.rect.min.y) / resp.rect.height();
    let layers = &app.studio.doc.coat_at(&r.path).unwrap_or(&app.studio.doc.coat).layers;
    let into = matches!(&r.what, What::Part(..)) || (r.inside.is_some() && (0.3..0.7).contains(&f));
    let t = tones(ui);
    let (path, index) = match (&r.what, &r.inside) {
        (_, Some((inside, _))) if into => {
            ui.painter().rect_stroke(resp.rect, 6.0, Stroke::new(2.0, t.accent), egui::StrokeKind::Inside);
            (inside.clone(), usize::MAX)
        }
        (What::Layer(l), _) => {
            let at = layers.iter().position(|x| x.id == l.id).unwrap_or(0);
            let y = if f < 0.5 { resp.rect.min.y } else { resp.rect.max.y };
            ui.painter().hline(resp.rect.x_range(), y, Stroke::new(2.5, t.accent));
            (r.path.clone(), if f < 0.5 { at + 1 } else { at })
        }
        _ => {
            ui.painter().hline(resp.rect.x_range(), resp.rect.min.y, Stroke::new(2.5, t.accent));
            (r.path.clone(), 0)
        }
    };
    if let Some(from) = resp.dnd_release_payload::<LayerNo>() {
        app.studio.move_layer(from.0, &path, index);
    }
}

/// Text field over the label while a layer is being renamed. True if shown.
fn rename(app: &mut App, ui: &mut Ui, r: &Row, area: Rect) -> bool {
    let What::Layer(l) = &r.what else { return false };
    let Some((_, name)) = app.panels.layers.renaming.as_mut().filter(|(id, _)| *id == l.id) else { return false };
    let hint = layer_label(&Layer { name: String::new(), ..(**l).clone() });
    // A child, because `put` would push the rows below down.
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink2(vec2(0.0, 4.0))));
    let resp = inner.add_sized(area.size() - vec2(0.0, 8.0), egui::TextEdit::singleline(name).hint_text(hint).id_salt("rename"));
    if !resp.has_focus() && !resp.lost_focus() {
        resp.request_focus();
    }
    if resp.lost_focus() {
        let name = std::mem::take(name);
        app.panels.layers.renaming = None;
        if !ui.input(|i| i.key_pressed(Key::Escape)) {
            if let Some(l) = app.studio.doc.find_layer_mut(l.id) {
                l.name = name.trim().into();
            }
        }
    }
    true
}

/// Padlock and eye: always there when they say something, otherwise only under the pointer.
fn switches(app: &mut App, ui: &Ui, l: &Layer, rect: Rect, row: &Response, ink: Color32) {
    let over = ui.rect_contains_pointer(rect);
    let at = |i: f32| Rect::from_center_size(rect.right_center() - vec2(15.0 + i * 25.0, 0.0), vec2(24.0, ROW));
    let (eye, lock) = (if l.visible { icons::EYE } else { icons::EYE_SLASH }, if l.locked { icons::LOCK_SIMPLE } else { icons::LOCK_SIMPLE_OPEN });
    let mut flip = |i: f32, icon: &str, tip: &str, shown: bool, change: fn(&mut Layer)| {
        if !shown && !over {
            return;
        }
        let r = ui.interact(at(i), row.id.with(tip), Sense::click());
        let c = if r.hovered() || shown { ink } else { ink.gamma_multiply(0.6) };
        ui.painter().text(at(i).center(), Align2::CENTER_CENTER, icon, theme::icon(16.0), c);
        if r.on_hover_text(tip).clicked() {
            if let Some(l) = app.studio.doc.find_layer_mut(l.id) {
                change(l);
            }
        }
    };
    flip(0.0, eye, "Show or hide", !l.visible, |l| l.visible = !l.visible);
    flip(1.0, lock, "Lock or unlock", l.locked, |l| l.locked = !l.locked);
}

// ---- Pictures ----

fn thumbnail(app: &mut App, ui: &Ui, r: &Row, area: Rect) {
    if !ui.is_rect_visible(area) {
        return;
    }
    let (slot, doc) = match &r.what {
        What::Layer(l) => (format!("layer {}", l.id), layer_picture(app, l, &r.path)),
        What::Field(_) => {
            let mut coat = app.studio.doc.coat_at(&r.path).cloned().unwrap_or_default();
            coat.layers.clear();
            (format!("field {:?}", r.path), framed(app, coat, r.path.is_empty()))
        }
        What::Part(i, _) => {
            let coat = r.inside.as_ref().and_then(|(p, _)| app.studio.doc.coat_at(p)).cloned().unwrap_or_default();
            (format!("arms {:?} {i}", r.path), framed(app, coat, false))
        }
    };
    ui.painter().rect_filled(area, 4.0, tones(ui).sunken);
    if let Some(tex) = app.thumbs.live(&slot, fingerprint(&doc), 72, || doc) {
        widgets::picture(ui.painter(), &tex, area.shrink(1.0));
    }
}

fn framed(app: &App, coat: Coat, main: bool) -> Document {
    let mut d = plain_sample(coat);
    if main {
        d.shape = app.studio.doc.shape.clone();
    }
    d.palette = app.studio.doc.palette.clone();
    d.assets = app.studio.doc.assets.clone();
    d
}

/// The layer alone, large, on the colour it lies on.
fn layer_picture(app: &App, l: &Layer, path: &[CoatStep]) -> Document {
    let doc = &app.studio.doc;
    let ground = doc.coat_at(path).and_then(|c| c.parts.first()).map(|p| p.fill.clone()).unwrap_or_default();
    let mut own = Layer { visible: true, opacity: 1.0, shadow: 0.0, name: String::new(), ..l.clone() };
    match &mut own.kind {
        LayerKind::Charges(g) => {
            // One is enough to tell what it is; many would be specks.
            g.arrangement = Default::default();
            let mut d = charge_picture(&g.charge, "or".into(), ground.main_ink(), &doc.palette, &doc.assets);
            g.transform = tabard_core::Transform { size: 0.86, rotate: g.transform.rotate, flip_x: g.transform.flip_x, flip_y: g.transform.flip_y, ..Default::default() };
            d.coat.layers = vec![own];
            d
        }
        LayerKind::Inset(i) => {
            let mut d = framed(app, (*i.coat).clone(), false);
            d.shape = i.shape.clone();
            d
        }
        // Counterchanging shows only on the divided field itself.
        LayerKind::Ordinary(o) if o.counterchanged => {
            let field = doc.coat_at(path).cloned().unwrap_or_default();
            framed(app, Coat { layers: vec![own], ..field }, true)
        }
        LayerKind::Ordinary(_) => framed(app, Coat::plain(ground).with(own), true),
        _ => {
            if let Some(t) = own.transform_mut() {
                (t.x, t.y, t.size) = (0.5, 0.5, 0.8);
            }
            if let LayerKind::Text(t) = &mut own.kind {
                // Its first letters; whole words would be specks.
                t.text = t.text.split_whitespace().find(|w| w.contains(char::is_alphanumeric)).unwrap_or("").chars().take(2).collect();
                t.path = "straight".into();
                t.transform.size = 0.5;
            }
            framed(app, Coat::plain(ground).with(own), false)
        }
    }
}

// ---- Below the list ----

fn actions(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let some = app.studio.selected_layer().is_some();
        let s = &mut app.studio;
        if icon_button_if(ui, icons::ARROW_UP, "Bring forward ( ] )", some).clicked() { s.restack(1); }
        if icon_button_if(ui, icons::ARROW_DOWN, "Send backward ( [ )", some).clicked() { s.restack(-1); }
        if icon_button_if(ui, icons::COPY, "Duplicate (Ctrl+D)", some).clicked() { s.duplicate_selected(); }
        if icon_button_if(ui, icons::TRASH, "Delete", some).clicked() { s.delete_selected(); }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let b = ui.button(format!("{}  Inset arms", icons::PLUS));
            if b.on_hover_text("A smaller coat of arms on top of this one (inescutcheon)").clicked() {
                app.studio.add(inset_for(app));
            }
        });
    });
}

/// A small shield, or a canton on a flag, in a colour that shows.
fn inset_for(app: &App) -> Layer {
    let kind = &app.studio.doc.shape.kind;
    let flag = tabard_core::util::find(tabard_core::shapes::ALL, kind).is_some_and(|i| i.group == "Flags");
    let (x, y, size) = (0.5, 0.46, 0.36);
    let ink = with_site(app, |s| s.ink_on(&s.under(x, y, size))).unwrap_or_default();
    let mut l = Layer::inset(if flag { "heater" } else { kind }, Coat::plain(ink)).at(x, y, size);
    if let LayerKind::Inset(i) = &mut l.kind {
        i.shape = Shape { ratio: i.shape.ratio, ..Shape::of(&i.shape.kind) };
    }
    l
}
