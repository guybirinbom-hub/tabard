//! List of what lies on the active coat, top first.

use crate::app::App;
use crate::canvas::layer_menu;
use crate::studio::{layer_label, name_in, Selection};
use crate::theme::{self, tones};
use crate::widgets::icon_button_if;
use crate::icons;
use eframe::egui::{self, vec2, Align2, FontId, Rect, Sense, Ui};
use tabard_core::{divisions, CoatStep, LayerKind};

pub fn show(app: &mut App, ui: &mut Ui) {
    breadcrumb(app, ui);
    let rows: Vec<_> = app.studio.coat().layers.iter().rev().map(|l| {
        let icon = match l.kind {
            LayerKind::Ordinary(_) => icons::FLAG_BANNER,
            LayerKind::Charges(_) => icons::BIRD,
            LayerKind::Text(_) => icons::TEXT_T,
            LayerKind::Inset(_) => icons::SHIELD,
            LayerKind::Drawing(_) => icons::POLYGON,
        };
        (l.id, icon, layer_label(l), l.visible, l.locked)
    }).collect();
    let mut moved = None;
    egui::ScrollArea::vertical().id_salt("layers").max_height(230.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (id, icon, label, visible, locked) in &rows {
            let on = app.studio.selection == Selection::Layer(*id);
            let resp = list_row(ui, icon, label, on, *visible);
            let right = Rect::from_min_size(resp.rect.right_top() - vec2(30.0, 0.0), vec2(28.0, resp.rect.height()));
            let eye = ui.interact(right, resp.id.with("eye"), Sense::click()).on_hover_text("Show or hide");
            if *locked || !*visible || resp.hovered() || eye.hovered() {
                let t = tones(ui);
                let i = if !*visible { icons::EYE_SLASH } else if *locked { icons::LOCK_SIMPLE } else { icons::EYE };
                ui.painter().text(right.center(), Align2::CENTER_CENTER, i, theme::icon(16.0), if on { t.on_accent } else { t.weak });
            }
            if eye.clicked() {
                if let Some(l) = app.studio.doc.find_layer_mut(*id) {
                    l.visible = !l.visible;
                }
            } else if resp.clicked() || resp.secondary_clicked() {
                app.studio.selection = Selection::Layer(*id);
            }
            resp.context_menu(|ui| layer_menu(app, ui));
            resp.dnd_set_drag_payload(*id);
            if let Some(from) = resp.dnd_release_payload::<u64>() {
                moved = Some((*from, *id));
            }
        }
        let field = format!("Field: {}", name_in(divisions::ALL, &app.studio.coat().division.kind).to_lowercase());
        let on = matches!(app.studio.selection, Selection::Part(_));
        if list_row(ui, icons::DROP_HALF, &field, on, true).clicked() {
            app.studio.selection = Selection::Part(0);
            app.tool = super::Tool::Field;
        }
    });
    if let Some((from, to)) = moved {
        let layers = &mut app.studio.coat_mut().layers;
        let at = |id| layers.iter().position(|l| l.id == id);
        if let (Some(a), Some(b)) = (at(from), at(to)) {
            let l = layers.remove(a);
            layers.insert(b, l);
        }
    }
    ui.horizontal(|ui| {
        let some = app.studio.selected_layer().is_some();
        if icon_button_if(ui, icons::ARROW_UP, "Bring forward ( ] )", some).clicked() { app.studio.restack(1); }
        if icon_button_if(ui, icons::ARROW_DOWN, "Send backward ( [ )", some).clicked() { app.studio.restack(-1); }
        if icon_button_if(ui, icons::COPY, "Duplicate (Ctrl+D)", some).clicked() { app.studio.duplicate_selected(); }
        if icon_button_if(ui, icons::TRASH, "Delete", some).clicked() { app.studio.delete_selected(); }
    });
}

fn list_row(ui: &mut Ui, icon: &str, label: &str, on: bool, visible: bool) -> egui::Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click_and_drag());
    let fill = if on { t.accent } else if resp.hovered() { t.raised } else { egui::Color32::TRANSPARENT };
    let ink = if on { t.on_accent } else if visible { t.text } else { t.weak };
    let p = ui.painter();
    p.rect_filled(rect, 6.0, fill);
    p.text(rect.left_center() + vec2(18.0, 0.0), Align2::CENTER_CENTER, icon, theme::icon(17.0), ink);
    let mut job = egui::text::LayoutJob::simple_singleline(label.into(), FontId::proportional(15.0), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 72.0);
    let g = ui.fonts_mut(|f| f.layout_job(job));
    p.galley(egui::pos2(rect.min.x + 36.0, rect.center().y - g.size().y / 2.0), g, ink);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
    resp
}

/// Where in the nesting of coats we are; click to go back out.
fn breadcrumb(app: &mut App, ui: &mut Ui) {
    if app.studio.path.is_empty() {
        crate::widgets::heading(ui, "Layers");
        return;
    }
    let mut to = None;
    ui.horizontal_wrapped(|ui| {
        if ui.link("Main arms").clicked() {
            to = Some(0);
        }
        for (i, s) in app.studio.path.iter().enumerate() {
            ui.weak(icons::CARET_RIGHT);
            let name = match s {
                CoatStep::Part(p) => format!("Part {}", p + 1),
                CoatStep::Inset(id) => app.studio.doc.find_layer(*id).map_or("Inset".into(), |(_, l)| layer_label(l)),
            };
            if ui.link(name).clicked() {
                to = Some(i + 1);
            }
        }
    });
    if let Some(n) = to {
        app.studio.path.truncate(n);
        app.studio.selection = Selection::None;
    }
}
