//! The panels around the canvas. Each tool on the rail has its own file.

pub mod advice;
pub mod around;
pub mod blazon;
pub mod charges;
pub mod draw;
pub mod export;
pub mod field;
pub mod generate;
pub mod import;
pub mod inspector;
pub mod layers;
pub mod look;
pub mod marks;
pub mod place;
pub mod shape;
pub mod start;

use crate::app::App;
use crate::theme::{self, tones};
use crate::{icons, studio::Selection};
use eframe::egui::{self, vec2, Align2, FontId, Sense, Ui};
use tabard_core::Layer;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Tool {
    #[default]
    Start,
    Shape,
    Field,
    Ordinaries,
    Charges,
    Marks,
    Draw,
    Around,
    Look,
    Generate,
    Blazon,
}

pub const TOOLS: &[(Tool, &str, &str)] = &[
    (Tool::Start, icons::SQUARES_FOUR, "Designs"),
    (Tool::Shape, icons::SHIELD, "Shape"),
    (Tool::Field, icons::DROP_HALF, "Field"),
    (Tool::Ordinaries, icons::FLAG_BANNER, "Bands"),
    (Tool::Charges, icons::BIRD, "Charges"),
    (Tool::Marks, icons::TEXT_AA, "Text"),
    (Tool::Draw, icons::PEN_NIB, "Draw"),
    (Tool::Around, icons::CROWN, "Around"),
    (Tool::Look, icons::PAINT_BRUSH, "Style"),
    (Tool::Generate, icons::DICE_FIVE, "Invent"),
    (Tool::Blazon, icons::SCROLL, "Blazon"),
];

/// What panels remember between frames.
#[derive(Default)]
pub struct State {
    pub around: around::State,
    pub export_open: bool,
    pub export: export::State,
    pub charges: charges::State,
    pub generate: generate::State,
    pub blazon: blazon::State,
    pub marks: marks::State,
    pub draw: draw::State,
    pub import: Option<import::Dialog>,
    /// Further pictures that came at the same time, for later.
    pub imports: std::collections::VecDeque<import::Dialog>,
    pub start: start::State,
    pub advice: advice::State,
    pub layers: layers::State,
}

pub fn rail(app: &mut App, ui: &mut Ui) {
    ui.spacing_mut().item_spacing = vec2(2.0, 3.0);
    // In a low window the names give way, and in a very low one the tools stand in pairs.
    let share = |n: usize| ui.available_height() / n as f32 - 3.0;
    let columns = if share(TOOLS.len()) < 30.0 { 2 } else { 1 };
    let height = share(TOOLS.len().div_ceil(columns)).clamp(30.0, 56.0);
    let named = height >= 46.0 && columns == 1;
    app.places.rail = ui.max_rect();
    let width = (ui.available_width() + 2.0) / columns as f32 - 2.0;
    for line in TOOLS.chunks(columns) {
        ui.horizontal(|ui| line.iter().for_each(|tool| rail_button(app, ui, tool, vec2(width, height), named)));
    }
}

fn rail_button(app: &mut App, ui: &mut Ui, (tool, icon, name): &(Tool, &str, &str), size: egui::Vec2, named: bool) {
    let t = tones(ui);
    let on = app.tool == *tool && app.tool_open;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if *tool == Tool::Look {
        app.places.style = rect;
    }
    let fill = if on { t.accent } else if resp.hovered() { t.raised } else { egui::Color32::TRANSPARENT };
    let ink = if on { t.on_accent } else if resp.hovered() { t.text } else { t.weak };
    let p = ui.painter();
    p.rect_filled(rect, 8.0, fill);
    p.text(rect.center() - vec2(0.0, if named { 9.0 } else { 0.0 }), Align2::CENTER_CENTER, icon, theme::icon(23.0), ink);
    if named {
        p.text(rect.center() + vec2(0.0, 16.0), Align2::CENTER_CENTER, name, FontId::proportional(13.0), ink);
    }
    crate::help::focus_ring(ui, &resp, 8.0);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, *name));
    let resp = if named { resp } else { resp.on_hover_text(*name) };
    if resp.clicked() {
        app.click_tool(*tool);
    }
}

/// Fills the panel without letting wide content push the panel's edge outwards.
pub fn pinned(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let rect = ui.available_rect_before_wrap();
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    inner.set_clip_rect(rect.expand(4.0).intersect(ui.clip_rect()));
    add(&mut inner);
    ui.allocate_rect(rect, Sense::hover());
}

pub fn tool(app: &mut App, ui: &mut Ui) {
    pinned(ui, |ui| tool_content(app, ui));
}

fn tool_content(app: &mut App, ui: &mut Ui) {
    // The charge browser scrolls only its pictures.
    if app.tool == Tool::Charges {
        return charges::show(app, ui);
    }
    egui::ScrollArea::vertical().id_salt(("tool", app.tool as u8)).auto_shrink([false, false]).show(ui, |ui| match app.tool {
        Tool::Start => start::show(app, ui),
        Tool::Shape => shape::show(app, ui),
        Tool::Field => field::show(app, ui),
        Tool::Ordinaries => field::ordinaries(app, ui),
        Tool::Charges => charges::show(app, ui),
        Tool::Marks => marks::show(app, ui),
        Tool::Draw => draw::show(app, ui),
        Tool::Around => around::show(app, ui),
        Tool::Look => look::show(app, ui),
        Tool::Generate => generate::show(app, ui),
        Tool::Blazon => blazon::show(app, ui),
    });
}

/// Right side: layers above, settings of the selection below.
pub fn side(app: &mut App, ui: &mut Ui) {
    pinned(ui, |ui| {
        layers::show(app, ui);
        ui.separator();
        egui::ScrollArea::vertical().id_salt("inspector").auto_shrink([false, false]).show(ui, |ui| inspector::show(app, ui));
    });
}

pub fn status(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            advice::badge(app, ui);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| blazon::status(app, ui));
        });
    });
}

/// Adds a layer to the active coat; if a layer is selected, above it.
pub fn add(app: &mut App, layer: Layer) {
    app.studio.add(layer);
}


pub fn is_part_selected(app: &App) -> Option<usize> {
    match app.studio.selection {
        Selection::Part(i) => Some(i),
        _ => None,
    }
}
