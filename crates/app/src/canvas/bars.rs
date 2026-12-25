//! Controls that float over the drawing area.

use super::{drag, drop, menu, Map, BAR};
use crate::app::App;
use crate::carry::{self, What};
use crate::commands::{self, Action};
use crate::panels::place::align_buttons;
use crate::several::part_name;
use crate::studio::{layer_label, Selection};
use crate::theme::{self, tones};
use crate::widgets::{icon_button, menu_item};
use crate::{icons, inks};
use eframe::egui::{self, pos2, vec2, Align, Frame, Layout, Margin, Popup, Rect, RichText, Sense, Stroke, Ui, UiBuilder, Vec2};
use tabard_core::{color::Tincture, CoatStep, Fill, Ink, Layer, LayerKind};

pub fn show(app: &mut App, ui: &mut Ui, area: Rect, map: Map) {
    app.canvas.covered = vec![Rect::from_min_max(pos2(area.min.x, area.max.y - BAR), area.max)];
    bottom(app, ui, area);
    if !app.studio.path.is_empty() {
        way_out(app, ui, area);
    }
    // The pen has a bar of its own.
    if app.canvas.drag.is_none() && app.canvas.typing.is_none() && !app.pen.is_on() && !inks::is_probing(ui.ctx()) {
        toolbar(app, ui, area, map);
    }
}

/// A raised strip that keeps clicks from reaching the design. Returns the size of its contents.
fn strip(ui: &mut Ui, at: Rect, salt: &str, add: impl FnOnce(&mut Ui)) -> Vec2 {
    let t = tones(ui);
    let _ = ui.interact(at, ui.scope_id().with((salt, "ground")), Sense::click_and_drag());
    let mut inner = ui.new_child(UiBuilder::new().id_salt(salt).max_rect(at).layout(Layout::left_to_right(Align::Center)));
    let out = Frame::new().fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(10.0).inner_margin(Margin::symmetric(5, 3)).show(&mut inner, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        add(ui);
    });
    out.response.rect.size()
}

// ---- Below the design ----

fn bottom(app: &mut App, ui: &mut Ui, area: Rect) {
    let t = tones(ui);
    let bar = Rect::from_min_max(pos2(area.min.x, area.max.y - BAR), area.max);
    let _ = ui.interact(bar, ui.scope_id().with("bar ground"), Sense::click_and_drag());
    ui.painter().rect_filled(bar, 0.0, t.panel);
    ui.painter().hline(bar.x_range(), bar.min.y, Stroke::new(1.0, t.line));
    let mut inner = ui.new_child(UiBuilder::new().id_salt("bar").max_rect(bar.shrink2(vec2(10.0, 0.0))).layout(Layout::right_to_left(Align::Center)));
    inner.spacing_mut().item_spacing.x = 2.0;
    view_controls(app, &mut inner);
    inner.with_layout(Layout::left_to_right(Align::Center), |ui| pots(app, ui));
}

fn view_controls(app: &mut App, ui: &mut Ui) {
    commands::button(app, ui, icons::CORNERS_OUT, Action::Fit);
    commands::button(app, ui, icons::PLUS, Action::ZoomIn);
    let zoom = ui.add(egui::Button::new(format!("{:.0} %", app.canvas.zoom * 100.0)).min_size(vec2(62.0, 28.0)).frame_when_inactive(false));
    Popup::menu(&zoom.on_hover_text("Zoom, grid and rulers")).show(|ui| view_menu(app, ui));
    commands::button(app, ui, icons::MINUS, Action::ZoomOut);
}

fn view_menu(app: &mut App, ui: &mut Ui) {
    ui.set_min_width(210.0);
    ui.set_max_width(230.0);
    let c = &mut app.canvas;
    if menu_item(ui, icons::CORNERS_OUT, "Fit to window", true) {
        c.fit();
    }
    for z in [0.5, 1.0, 2.0, 4.0] {
        if menu_item(ui, icons::MAGNIFYING_GLASS, &format!("{:.0} %", z * 100.0), true) {
            let k = z / c.zoom;
            c.zoom_by(k, Vec2::ZERO);
        }
    }
    let quad = drag::outfit(app).map(|o| o.quad);
    if menu_item(ui, icons::TARGET, "Zoom to selection", quad.is_some()) {
        if let Some(q) = quad {
            zoom_to(app, q);
        }
    }
    ui.separator();
    ui.checkbox(&mut app.canvas.snap, "Snap to guides").on_hover_text("Hold Ctrl while dragging to switch it off for a moment");
    ui.checkbox(&mut app.canvas.grid, "Grid");
    ui.checkbox(&mut app.canvas.rulers, "Rulers");
    ui.checkbox(&mut app.show_transparency, "Mark transparent areas");
}

fn zoom_to(app: &mut App, q: [tabard_core::kurbo::Point; 4]) {
    let Some(view) = app.preview.picture.as_ref().map(|p| p.output.view) else { return };
    let r = q[1..].iter().fold(tabard_core::kurbo::Rect::from_points(q[0], q[2]), |r, p| r.union_pt(*p));
    let whole = super::content(app, view);
    let c = &mut app.canvas;
    let fit = c.scale / c.zoom;
    let k = (whole.width() / r.width().max(1.0)).min(whole.height() / r.height().max(1.0)) * 0.7;
    c.zoom = (k as f32).clamp(0.2, 24.0);
    let off = whole.center() - r.center();
    c.pan = vec2(off.x as f32, off.y as f32) * fit * c.zoom;
}

pub const LOCKED: &str = "This is locked. Unlock it to change it here.";

/// Pots of paint: click to colour what is selected, drag onto anything to colour that.
fn pots(app: &mut App, ui: &mut Ui) {
    let t = tones(ui);
    let kind = app.studio.doc.style.kind.clone();
    let fate = inks::fate(&kind).unwrap_or_default();
    if !inks::shows(&kind, true) {
        ui.label(RichText::new(icons::LOCK_SIMPLE).font(theme::icon(15.0)).color(t.weak));
        let text = egui::Label::new(RichText::new(&fate).color(t.weak)).truncate().selectable(false);
        ui.add(text).on_hover_text(inks::why_locked(&kind).unwrap_or_default());
        return;
    }
    let palette = app.studio.doc.palette.clone();
    let mut list: Vec<Ink> = Tincture::ALL.iter().take(8).map(|t| Ink::T(*t)).collect();
    list.extend(inks::used(&app.studio.doc).into_iter().filter(|i| !list.contains(i)).collect::<Vec<_>>());
    let room = ((ui.available_width() - 4.0) / 29.0).max(0.0) as usize;
    for ink in list.into_iter().take(room.min(14)) {
        let (rect, resp) = ui.allocate_exact_size(vec2(27.0, 32.0), Sense::click_and_drag());
        let r = if resp.hovered() { 12.0 } else { 10.5 };
        carry::pot(ui.painter(), rect.center(), ink, &palette, r, if resp.hovered() { t.text } else { t.line });
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColorWell, true, inks::describe(ink)));
        carry::offer(&resp, None, || What::Fill(ink.into()));
        if resp.clicked() && !drop::paint_selection(app, &Fill::from(ink)) {
            app.say(ui.ctx(), match app.studio.selection {
                Selection::Layer(_) if !inks::shows(&kind, false) => &fate,
                Selection::Layer(_) if app.studio.selected_layers().iter().all(|l| !l.visible) => "This is hidden. Show it to change it.",
                Selection::Layer(_) => LOCKED,
                Selection::Part(_) => "There are arms in here. Double-click them to colour what is in them.",
                Selection::None => "Select something to colour first, or drag the colour onto it.",
            });
        }
        resp.on_hover_text(format!("{}. Click to colour the selection, or drag it onto the design. {}", inks::describe(ink), fate));
    }
}

// ---- Way back from nested arms ----

fn way_out(app: &mut App, ui: &mut Ui, area: Rect) {
    let inset = if app.canvas.rulers { super::RULER } else { 0.0 };
    let at = Rect::from_min_size(area.min + vec2(10.0 + inset, 10.0 + inset), vec2(area.width() - 20.0 - inset, 36.0));
    let names = step_names(app);
    let mut go = None;
    let used = ui.data(|d| d.get_temp::<Vec2>(egui::Id::unique("way out"))).unwrap_or(vec2(1.0, 1.0));
    let size = strip(ui, Rect::from_min_size(at.min, used), "way out", |ui| {
        if icon_button(ui, icons::ARROW_ELBOW_UP_LEFT, "Back out of these arms (Esc)").clicked() {
            go = Some(app.studio.path.len() - 1);
        }
        for (i, name) in names.iter().enumerate() {
            let last = i + 1 == names.len();
            if i > 0 {
                ui.label(RichText::new(icons::CARET_RIGHT).font(theme::icon(12.0)).weak());
            }
            let text = RichText::new(name);
            let b = egui::Button::new(if last { text.font(theme::bold(15.0)) } else { text }).frame_when_inactive(false);
            if ui.add(b).clicked() && !last {
                go = Some(i);
            }
        }
        ui.add_space(4.0);
    });
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("way out"), size));
    app.canvas.covered.push(Rect::from_min_size(at.min, size));
    if let Some(n) = go {
        leave(app, n);
    }
}

/// Goes back out to the first `n` steps and selects the arms that were left.
fn leave(app: &mut App, n: usize) {
    let step = app.studio.path.get(n).cloned();
    app.studio.path.truncate(n);
    app.studio.selection = match step {
        Some(CoatStep::Part(i)) => Selection::Part(i),
        Some(CoatStep::Inset(id)) => Selection::Layer(id),
        None => Selection::None,
    };
}

fn step_names(app: &App) -> Vec<String> {
    let mut names = vec!["Whole design".to_string()];
    for (i, step) in app.studio.path.iter().enumerate() {
        let coat = app.studio.doc.coat_at(&app.studio.path[..i]);
        names.push(match step {
            CoatStep::Part(p) => coat.map_or("Arms".into(), |c| part_name(c, *p)),
            CoatStep::Inset(id) => app.studio.doc.find_layer(*id).map_or("Arms".into(), |(_, l)| layer_label(l)),
        });
    }
    names
}

// ---- Beside the selection ----

/// Where the selection is on the screen: its frame, or the pieces of the selected part.
fn anchor(app: &App, map: Map) -> Option<Rect> {
    match app.studio.selection {
        Selection::Layer(_) => drag::screen_box(app, map),
        Selection::Part(i) if app.studio.coat().division.kind != "plain" => {
            use tabard_core::kurbo::Shape;
            let pic = app.preview.picture.as_ref()?;
            let mut own = pic.output.regions.iter().filter(|r| r.coat == app.studio.path && r.part == i);
            own.next().map(|r| map.screen_rect(r.path.bounding_box()))
        }
        _ => None,
    }
}

fn toolbar(app: &mut App, ui: &mut Ui, area: Rect, map: Map) {
    let Some(target) = anchor(app, map) else { return };
    let id = egui::Id::unique("toolbar");
    let size = ui.data(|d| d.get_temp::<Vec2>(id)).unwrap_or(vec2(260.0, 38.0));
    let room = Rect::from_min_max(area.min + vec2(8.0, 8.0), area.max - vec2(8.0, BAR + 8.0));
    // Above, else below, else inside, clear of the handles along the top.
    let above = target.min.y - size.y - 10.0;
    let crumbs = if app.studio.path.is_empty() { 0.0 } else { super::CRUMBS };
    let y = if above >= room.min.y + crumbs { above } else if target.max.y + size.y + 14.0 < room.max.y { target.max.y + 14.0 } else { (target.min.y + 24.0).max(room.min.y + crumbs) };
    let x = (target.center().x - size.x / 2.0).clamp(room.min.x, (room.max.x - size.x).max(room.min.x));
    let at = Rect::from_min_size(pos2(x, y).round(), size);
    let used = strip(ui, at, "toolbar", |ui| match app.studio.selection {
        Selection::Part(i) => part_tools(app, ui, i),
        _ => layer_tools(app, ui),
    });
    ui.data_mut(|d| d.insert_temp(id, used));
    app.canvas.covered.push(Rect::from_min_size(at.min, used));
}

fn part_tools(app: &mut App, ui: &mut Ui, i: usize) {
    let own = app.studio.coat().parts.get(i).is_some_and(|p| p.coat.is_some());
    if !own && inks::shows(&app.studio.doc.style.kind, inks::is_field(&app.studio.path)) {
        let mut fill = app.studio.coat().parts.get(i).map(|p| p.fill.clone()).unwrap_or_default();
        if paint_button(app, ui, fill.main_ink()).is_some_and(|ink| set_main(&mut fill, ink)) {
            if let Some(p) = app.studio.coat_mut().parts.get_mut(i) {
                p.fill = fill;
            }
        }
    }
    let text = if own { "Work on these arms" } else { "Put arms in here" };
    if ui.add(egui::Button::new(format!("{}  {text}", icons::SHIELD)).frame_when_inactive(false)).clicked() {
        app.studio.enter_part(i);
    }
}

fn set_main(fill: &mut Fill, ink: Ink) -> bool {
    if let Some(i) = fill.inks_mut().into_iter().next() {
        *i = ink;
    }
    true
}

/// The colour that stands for a layer, if it has one.
fn main_ink(l: &Layer, assets: &inks::Assets) -> Option<Ink> {
    match &l.kind {
        LayerKind::Ordinary(o) if !o.counterchanged => Some(o.fill.main_ink()),
        LayerKind::Charges(g) if inks::shows_fill(g, assets) => Some(g.fill.main_ink()),
        LayerKind::Text(t) => Some(t.ink),
        LayerKind::Drawing(d) => d.fill.as_ref().map(Fill::main_ink).or((d.stroke.width > 0.0).then_some(d.stroke.ink)),
        _ => None,
    }
}

fn set_layer_ink(l: &mut Layer, ink: Ink) {
    match &mut l.kind {
        LayerKind::Ordinary(o) => {
            set_main(&mut o.fill, ink);
        }
        LayerKind::Charges(g) => {
            set_main(&mut g.fill, ink);
        }
        LayerKind::Text(t) => t.ink = ink,
        LayerKind::Drawing(d) => match &mut d.fill {
            Some(f) => {
                set_main(f, ink);
            }
            None => d.stroke.ink = ink,
        },
        LayerKind::Inset(_) => {}
    }
}

/// Round swatch that opens the colour picker; the new colour when one was chosen.
fn paint_button(app: &App, ui: &mut Ui, now: Ink) -> Option<Ink> {
    let t = tones(ui);
    let palette = app.studio.doc.palette.clone();
    let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 30.0), Sense::click());
    carry::pot(ui.painter(), rect.center(), now, &palette, 10.0, if resp.hovered() { t.text } else { t.line });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColorWell, true, "Colour"));
    let resp = resp.on_hover_text(format!("Colour: {}", inks::describe(now)));
    let mut ink = now;
    inks::attach(ui, &resp, &palette, &mut ink).then_some(ink)
}

fn divider(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(7.0, 26.0), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), Stroke::new(1.0, tones(ui).line));
}

fn layer_tools(app: &mut App, ui: &mut Ui) {
    let many = app.studio.selected_ids().len() > 1;
    let Some(l) = app.studio.selected_layer().cloned() else { return };
    let locked = app.studio.selected_layers().iter().all(|l| l.locked);
    if locked {
        if icon_button(ui, icons::LOCK_SIMPLE, "Unlock").clicked() {
            let ids = app.studio.selected_ids();
            app.studio.coat_mut().layers.iter_mut().filter(|l| ids.contains(&l.id)).for_each(|l| l.locked = false);
        }
        divider(ui);
    } else if let Some(ink) = main_ink(&l, &app.studio.doc.assets).filter(|_| l.visible && inks::shows(&app.studio.doc.style.kind, false)) {
        if let Some(new) = paint_button(app, ui, ink) {
            app.studio.each_selected(|l| set_layer_ink(l, new));
        }
        divider(ui);
    }
    if many && !locked {
        align_buttons(app, ui);
        divider(ui);
    } else if matches!(l.kind, LayerKind::Inset(_)) {
        if icon_button(ui, icons::SHIELD, "Work on these arms (double-click)").clicked() {
            app.studio.enter(CoatStep::Inset(l.id));
            return;
        }
    }
    if !many && !locked && l.visible && l.transform().is_some() {
        commands::button(app, ui, icons::FLIP_HORIZONTAL, Action::FlipAcross);
    }
    commands::button(app, ui, icons::COPY, Action::Duplicate);
    if !many {
        commands::button(app, ui, icons::ARROW_UP, Action::Forward);
        commands::button(app, ui, icons::ARROW_DOWN, Action::Backward);
    }
    commands::button(app, ui, icons::TRASH, Action::Delete);
    let more = icon_button(ui, icons::DOTS_THREE_VERTICAL, "More");
    Popup::menu(&more).show(|ui| menu::layer_menu(app, ui));
}
