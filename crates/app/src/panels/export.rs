//! Export dialog.

use crate::app::App;
use crate::platform::file_name;
use crate::widgets::{heading, primary};
use eframe::egui::{self, vec2};
use tabard_core::{render, RenderOptions};

#[derive(Default)]
pub struct State {}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.panels.export_open {
        return;
    }
    let r = egui::Modal::new(egui::Id::unique("export")).show(ctx, |ui| {
        ui.set_width(320.0);
        heading(ui, "Export");
        let mut close = false;
        for (label, ext) in [("SVG, scales to any size", "svg"), ("PNG, 2048 pixels", "png")] {
            if primary(ui, label).clicked() {
                let svg = render(&app.studio.doc, &RenderOptions::default()).svg;
                let data = if ext == "svg" { Ok(svg.into_bytes()) } else { tabard_raster::rasterize(&svg, 2048).map(|i| i.to_png()) };
                match data {
                    Ok(d) => app.files.save(file_name(&app.studio.doc.name, ext), d, false),
                    Err(e) => app.complain(ctx, e),
                }
                close = true;
            }
        }
        ui.add_space(6.0);
        close | ui.add(egui::Button::new("Cancel").min_size(vec2(0.0, 32.0))).clicked()
    });
    if r.inner || r.should_close() {
        app.panels.export_open = false;
    }
}
