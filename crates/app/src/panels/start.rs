//! Ready-made designs.

use crate::app::App;
use crate::widgets::{self, heading, matches, tile};
use eframe::egui::{self, vec2, Rect, Ui};
use tabard_core::templates;

#[derive(Default)]
pub struct State {}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Start from a design");
    let query = widgets::search_box(ui, "templates");
    let list: Vec<_> = templates::all().iter().filter(|t| matches(&query, &[t.name, t.group, t.id])).collect();
    let size = (ui.available_width() - 8.0) / 2.0;
    let mut group = "";
    let mut i = 0;
    while i < list.len() {
        if list[i].group != group {
            group = list[i].group;
            heading(ui, group);
        }
        ui.horizontal(|ui| {
            for _ in 0..2 {
                let Some(t) = list.get(i).filter(|t| t.group == group) else { break };
                let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                let tex = seen.then(|| app.thumbs.get(&format!("template:{}", t.id), 280, t.build)).flatten();
                if tile(ui, tex.as_ref(), t.name, size, false).clicked() {
                    app.studio.replace((t.build)());
                    app.canvas.fit();
                }
                i += 1;
            }
        });
    }
    egui::Frame::new().show(ui, |_| {});
}
