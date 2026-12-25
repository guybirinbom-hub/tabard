//! Right-click menus.

use super::{pick, Map};
use crate::app::App;
use crate::studio::{layer_label, Selection};
use crate::widgets::menu_item;
use crate::{commands, icons, theme};
use eframe::egui::{self, Response, RichText, Ui};
use tabard_core::{CoatStep, LayerKind};

pub fn context(app: &mut App, resp: &Response, map: Map) {
    if resp.secondary_clicked() && !app.canvas.pinched {
        if let Some(p) = resp.interact_pointer_pos() {
            let things = pick::things_at(app, map.doc(p));
            let own = things.iter().any(|t| matches!(t, pick::Thing::Layer(id) if app.studio.is_selected(*id)));
            if !own {
                pick::click(app, map, p, Default::default());
            }
            app.canvas.beneath = pick::all_at(app, map.doc(p));
        }
    }
    resp.context_menu(|ui| {
        layer_menu(app, ui);
        beneath(app, ui);
    });
}

/// Everything under the pointer, for reaching what lies below something else.
fn beneath(app: &mut App, ui: &mut Ui) {
    if app.canvas.beneath.len() < 2 {
        return;
    }
    ui.separator();
    ui.label(RichText::new("Under the pointer").size(12.5).weak());
    for t in app.canvas.beneath.clone().into_iter().take(7) {
        let icon = if matches!(t, pick::Thing::Layer(_)) { icons::STACK } else { icons::PAINT_BUCKET };
        if menu_item(ui, icon, &pick::label(app, &t), true) {
            pick::select(app, &t);
        }
    }
}

/// Commands for the selection, shared with the layer list and the toolbar.
pub fn layer_menu(app: &mut App, ui: &mut Ui) {
    ui.set_min_width(200.0);
    ui.set_max_width(230.0);
    match app.studio.selection {
        Selection::Layer(id) => {
            let n = app.studio.selected_ids().len();
            let label = app.studio.selected_layer().map(layer_label).unwrap_or_default();
            title(ui, &if n > 1 { format!("{n} layers") } else { label });
            if n == 1 {
                go_inside(app, ui, id);
            }
            layer_commands(app, ui, n);
        }
        Selection::Part(i) => {
            title(ui, &crate::several::part_name(app.studio.coat(), i));
            part_commands(app, ui, i);
        }
        Selection::None => paste(app, ui),
    }
}

fn title(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(theme::bold(14.0))).truncate());
    ui.separator();
}

fn paste(app: &mut App, ui: &mut Ui) {
    let s = &mut app.studio;
    if menu_item(ui, icons::CLIPBOARD, "Paste", s.can_paste()) {
        s.paste();
    }
    if menu_item(ui, icons::SELECTION_ALL, "Select all", !s.coat().layers.is_empty()) {
        s.select_all();
    }
}

fn go_inside(app: &mut App, ui: &mut Ui, id: u64) {
    match app.studio.selected_layer().map(|l| &l.kind) {
        Some(LayerKind::Inset(_)) if menu_item(ui, icons::SHIELD, "Work on these arms", true) => app.studio.enter(CoatStep::Inset(id)),
        Some(LayerKind::Text(_)) if menu_item(ui, icons::PENCIL_SIMPLE, "Edit text", true) => super::type_in(app, id),
        _ => {}
    }
}

fn layer_commands(app: &mut App, ui: &mut Ui, n: usize) {
    let s = &mut app.studio;
    if menu_item(ui, icons::COPY, "Duplicate", true) {
        s.duplicate_selected();
    }
    if menu_item(ui, icons::CLIPBOARD, "Copy", true) {
        commands::copy(s, ui.ctx());
    }
    if menu_item(ui, icons::CLIPBOARD, "Paste", s.can_paste()) {
        s.paste();
    }
    ui.separator();
    if menu_item(ui, icons::ARROW_UP, "Bring forward", s.can_restack(true)) {
        s.restack(1);
    }
    if menu_item(ui, icons::ARROW_DOWN, "Send backward", s.can_restack(false)) {
        s.restack(-1);
    }
    let Some(l) = s.selected_layer().cloned() else { return };
    let free = s.selected_layers().iter().any(|l| !l.locked);
    let seen = s.selected_layers().iter().any(|l| !l.locked && l.visible);
    if l.transform().is_some() {
        ui.separator();
        if menu_item(ui, icons::FLIP_HORIZONTAL, "Mirror sideways", seen) {
            s.each_selected(|l| super::flip(l, true));
        }
        if menu_item(ui, icons::FLIP_VERTICAL, "Mirror upside down", seen) {
            s.each_selected(|l| super::flip(l, false));
        }
        // Some layouts have their place on the field.
        let goes = !matches!(&l.kind, LayerKind::Charges(g) if !tabard_core::arrange::moves(&g.arrangement.kind));
        let away = l.transform().is_some_and(|t| (t.x, t.y) != (0.5, 0.5));
        if n == 1 && menu_item(ui, icons::FRAME_CORNERS, "Centre on the field", seen && goes && away) {
            s.each_selected(|l| {
                if let Some(t) = l.transform_mut() {
                    (t.x, t.y) = (0.5, 0.5);
                }
            });
        }
    }
    ui.separator();
    let ids = s.selected_ids();
    let mut all = |f: &dyn Fn(&mut tabard_core::Layer)| s.coat_mut().layers.iter_mut().filter(|l| ids.contains(&l.id)).for_each(f);
    let (icon, text) = if l.visible { (icons::EYE_SLASH, "Hide") } else { (icons::EYE, "Show") };
    if menu_item(ui, icon, text, true) {
        all(&|x| x.visible = !l.visible);
    }
    let (icon, text) = if l.locked { (icons::LOCK_SIMPLE_OPEN, "Unlock") } else { (icons::LOCK_SIMPLE, "Lock") };
    if menu_item(ui, icon, text, true) {
        all(&|x| x.locked = !l.locked);
    }
    if menu_item(ui, icons::TRASH, "Delete", free) {
        s.delete_selected();
    }
}

fn part_commands(app: &mut App, ui: &mut Ui, i: usize) {
    let own = app.studio.coat().parts.get(i).is_some_and(|p| p.coat.is_some());
    let divided = app.studio.coat().division.kind != "plain";
    if (own || divided) && menu_item(ui, icons::SHIELD, if own { "Work on these arms" } else { "Put arms in here" }, true) {
        app.studio.enter_part(i);
        return;
    }
    let turns = crate::panels::field::can_swap(app);
    if own && menu_item(ui, icons::DROP, "Back to a plain colour", true) {
        app.studio.coat_mut().parts[i].coat = None;
    }
    if divided && app.studio.coat().parts.len() > 1 && menu_item(ui, icons::ARROW_CLOCKWISE, "Rotate the colours", turns) {
        app.studio.coat_mut().parts.rotate_right(1);
    }
    paste(app, ui);
}
