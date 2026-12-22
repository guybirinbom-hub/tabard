//! Controls of the Around panel.

use crate::theme::{self, tones};
use crate::widgets::{self, color, Kit};
use crate::{icons, preview::Laid};
use eframe::egui::{self, vec2, Rect, Response, Sense, Stroke, StrokeKind, TextureHandle, Ui};
use std::hash::{Hash, Hasher};
use tabard_core::externals::Piece;
use tabard_core::{Achievement, Document, Info, Ink, Palette, RenderOptions};

/// Fingerprint of a design, for picture keys.
pub fn digest(doc: &Document) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    serde_json::to_string(doc).unwrap_or_default().hash(&mut h);
    h.finish()
}

/// Holds a key still while the pointer is down, so that dragging a colour does not ask for a
/// new set of pictures in every frame.
pub fn settled(ui: &Ui, salt: &str, key: u64) -> u64 {
    let id = egui::Id::unique(("settled", salt));
    let old = ui.data(|d| d.get_temp::<u64>(id));
    match old {
        Some(old) if ui.input(|i| i.pointer.any_down()) => old,
        _ => {
            ui.data_mut(|d| d.insert_temp(id, key));
            key
        }
    }
}

/// Something to draw a single piece of an achievement from.
pub fn stage(palette: &Palette, build: impl FnOnce(&mut Achievement)) -> Document {
    let mut d = Document { palette: palette.clone(), ..Default::default() };
    build(&mut d.achievement);
    d
}

/// Picture of one piece by itself.
pub fn alone(kit: &mut Kit, salt: &str, key: u64, px: u32, piece: Piece, make: impl FnOnce() -> Document) -> Option<TextureHandle> {
    let opts = RenderOptions { only: Some(piece), ..Default::default() };
    kit.thumbs.get_with(&format!("piece:{salt}:{key:x}"), px, opts, make)
}

pub fn laid(kit: &Kit, salt: &str, key: u64) -> Option<Laid> {
    kit.thumbs.laid(&format!("piece:{salt}:{key:x}")).cloned()
}

/// A grid of choices, `cols` wide. Long lists show `first` entries and the current one until
/// asked for all. Returns the id that was clicked.
#[allow(clippy::too_many_arguments)]
pub fn tiles(
    ui: &mut Ui,
    kit: &mut Kit,
    salt: &str,
    list: &[Info],
    current: &str,
    cols: usize,
    first: usize,
    picture: &dyn Fn(&mut Kit, &Info) -> Option<TextureHandle>,
) -> Option<String> {
    let id = egui::Id::unique(("all", salt));
    let long = list.len() > first + cols;
    let all = !long || ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let mut shown: Vec<&Info> = list.iter().take(if all { list.len() } else { first }).collect();
    if let Some(i) = list.iter().find(|i| i.id == current && !shown.iter().any(|s| s.id == i.id)) {
        // The one in use takes the last place.
        shown.pop();
        shown.push(i);
    }
    let chosen = grid(ui, kit, &shown, current, cols, all && list.len() > 12, picture);
    if long {
        let text = if all { format!("{}  Show fewer", icons::CARET_UP) } else { format!("{}  Show all {}", icons::CARET_DOWN, list.len()) };
        if ui.add(egui::Button::new(text).frame_when_inactive(false).min_size(vec2(ui.available_width(), 26.0))).clicked() {
            ui.data_mut(|d| d.insert_temp(id, !all));
        }
    }
    chosen
}

fn grid(
    ui: &mut Ui,
    kit: &mut Kit,
    list: &[&Info],
    current: &str,
    cols: usize,
    headings: bool,
    picture: &dyn Fn(&mut Kit, &Info) -> Option<TextureHandle>,
) -> Option<String> {
    const GAP: f32 = 6.0;
    let size = (ui.available_width() + GAP) / cols as f32 - GAP;
    let mut chosen = None;
    let mut group = "";
    let mut i = 0;
    while i < list.len() {
        if headings && list[i].group != group {
            group = list[i].group;
            ui.weak(group);
        }
        // One line of names where that is enough.
        let row = list[i..].iter().take(cols).take_while(|k| !headings || k.group == group);
        let deep = row.clone().any(|k| two_lines(ui, k.name, size));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for _ in 0..cols {
                let Some(k) = list.get(i).filter(|k| !headings || k.group == group) else { break };
                let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                let tex = if seen { picture(kit, k) } else { None };
                if pick(ui, tex.as_ref(), k.name, vec2(size, if deep { CAPTION } else { 18.0 }), k.id == current).clicked() {
                    chosen = Some(k.id.to_string());
                }
                i += 1;
            }
        });
    }
    chosen
}

/// Room for the two lines of text under a [`pick`].
pub const CAPTION: f32 = 32.0;

fn two_lines(ui: &Ui, name: &str, width: f32) -> bool {
    ui.fonts_mut(|f| f.layout_no_wrap(name.into(), egui::FontId::proportional(12.5), egui::Color32::WHITE)).size().x > width
}

/// Clickable picture whose name may take two lines, since names of charges are long. `room` is
/// the side of the picture and the height left for the name.
pub fn pick(ui: &mut Ui, tex: Option<&TextureHandle>, name: &str, room: egui::Vec2, selected: bool) -> Response {
    let t = tones(ui);
    let size = room.x;
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size + room.y), Sense::click());
    if ui.is_rect_visible(rect) {
        let pic = Rect::from_min_size(rect.min, vec2(size, size));
        let line = match selected {
            true => Stroke::new(2.0, t.accent),
            false if resp.hovered() || resp.has_focus() => Stroke::new(1.0, t.weak),
            false => Stroke::NONE,
        };
        let p = ui.painter();
        p.rect(pic, 6.0, if resp.hovered() { t.raised } else { t.sunken }, line, StrokeKind::Inside);
        if let Some(tex) = tex {
            let s = tex.resolution_vec2();
            let s = s * ((size - 10.0) / s.max_elem());
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            p.image(tex.id(), Rect::from_center_size(pic.center(), s), uv, egui::Color32::WHITE);
        }
        let ink = if selected { t.text } else { t.weak };
        let mut job = egui::text::LayoutJob::simple(name.into(), egui::FontId::proportional(12.5), ink, size);
        job.wrap.max_rows = 2;
        job.halign = egui::Align::Center;
        let g = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(egui::pos2(pic.center().x, pic.max.y + 2.0), g, ink);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    resp.on_hover_text(name)
}

/// On/off switch, painted by hand so that it reads as part of a card.
pub fn switch(ui: &mut Ui, on: bool, label: &str) -> Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 20.0), Sense::click());
    let k = ui.ctx().animate_bool(resp.id, on);
    let p = ui.painter();
    let groove = t.sunken.lerp_to_gamma(t.accent, k);
    let line = if resp.has_focus() { Stroke::new(2.0, t.text) } else { Stroke::new(1.0, t.weak.lerp_to_gamma(t.accent, k)) };
    p.rect(rect, 10.0, groove, line, StrokeKind::Inside);
    let x = egui::lerp(rect.min.x + 10.0..=rect.max.x - 10.0, k);
    p.circle_filled(egui::pos2(x, rect.center().y), 6.5, t.weak.lerp_to_gamma(t.on_accent, k));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, label));
    resp.on_hover_text(if on { "Take it off" } else { "Put it on" })
}

/// Line with a label, a tick box and nothing else.
pub fn check(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
    ui.checkbox(on, label).changed()
}

/// Colour well with a few likely colours beside it.
pub fn inks(ui: &mut Ui, palette: &Palette, label: &str, ink: &mut Ink, likely: &[Ink]) -> bool {
    widgets::row(ui, label, |ui| {
        let mut changed = ui.push_id(label, |ui| widgets::ink_button(ui, palette, ink)).inner;
        ui.spacing_mut().item_spacing.x = 4.0;
        let t = tones(ui);
        let mut seen: Vec<Ink> = vec![];
        for i in likely {
            if seen.contains(i) || ui.available_width() < 22.0 {
                continue;
            }
            seen.push(*i);
            let (rect, resp) = ui.allocate_exact_size(vec2(20.0, 26.0), Sense::click());
            let on = i == ink;
            let line = if on { Stroke::new(2.0, t.accent) } else if resp.hovered() || resp.has_focus() { Stroke::new(1.5, t.text) } else { Stroke::new(1.0, t.line) };
            ui.painter().circle(rect.center(), 9.0, color(palette.resolve(*i)), line);
            let name = i.name();
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &name));
            if resp.on_hover_text(name).clicked() {
                *ink = *i;
                changed = true;
            }
        }
        changed
    })
}

/// A row of buttons of which one is down.
pub fn choice<T: PartialEq + Copy>(ui: &mut Ui, options: &[(T, &str)], now: &mut T) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (v, name) in options {
            if ui.add(egui::Button::new(*name).selected(*now == *v).min_size(vec2(0.0, 28.0))).clicked() && *now != *v {
                *now = *v;
                changed = true;
            }
        }
    });
    changed
}

/// Small caption over a group of controls in a card.
pub fn caption(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).font(theme::bold(13.5)).color(tones(ui).weak));
}
