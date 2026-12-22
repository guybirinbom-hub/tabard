//! Text, drawn figures and small shields.

use super::add;
use crate::app::App;
use crate::widgets::heading;
use crate::icons;
use eframe::egui::Ui;
use tabard_core::{Coat, Drawing, Figure, Layer, LayerKind};

#[derive(Default)]
pub struct State {}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Text");
    if ui.button(format!("{}  Add text", icons::TEXT_T)).clicked() {
        add(app, Layer::text("ANNO 1066", "sable"));
    }
    heading(ui, "Figures");
    let figures = [
        (icons::SQUARE, "Rectangle", Figure::Rect { aspect: 1.5, round: 0.0 }),
        (icons::CIRCLE, "Ellipse", Figure::Ellipse { aspect: 1.0 }),
        (icons::POLYGON, "Polygon", Figure::Polygon { sides: 6 }),
        (icons::STAR, "Star", Figure::Star { points: 8, inner: 0.6 }),
    ];
    for (icon, name, figure) in figures {
        if ui.button(format!("{icon}  {name}")).clicked() {
            add(app, Layer::new(LayerKind::Drawing(Drawing { figure, ..Default::default() })));
        }
    }
    heading(ui, "Arms within arms");
    if ui.button(format!("{}  Small shield", icons::SHIELD)).clicked() {
        add(app, Layer::inset("heater", Coat::plain("azure")));
    }
}
