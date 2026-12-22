//! Random designs.

use crate::app::App;
use crate::widgets::{heading, primary, slider, tile};
use crate::icons;
use eframe::egui::Ui;
use tabard_core::random::{self, Recipe};

pub struct State {
    recipe: Recipe,
    seed: u64,
}

impl Default for State {
    fn default() -> Self {
        State { recipe: Recipe { complexity: 0.5, strict: true, ..Default::default() }, seed: 1 }
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Invent something");
    let s = &mut app.panels.generate;
    slider(ui, "Richness", &mut s.recipe.complexity, 0.0..=1.0, 0.5);
    ui.checkbox(&mut s.recipe.strict, "Follow the rule of tincture");
    ui.checkbox(&mut s.recipe.achievement, "With helm, crest and supporters");
    if primary(ui, format!("{}  Show twelve more", icons::DICE_FIVE)).clicked() {
        s.seed += 12;
    }
    let (recipe, seed) = (s.recipe.clone(), s.seed);
    let size = (ui.available_width() - 8.0) / 2.0;
    for r in 0..6 {
        ui.horizontal(|ui| {
            for c in 0..2 {
                let n = seed + r * 2 + c;
                let tex = app.thumbs.get(&format!("random:{recipe:?}:{n}"), 280, || random::generate(&recipe, n));
                if tile(ui, tex.as_ref(), &format!("No. {n}"), size, false).clicked() {
                    app.studio.replace(random::generate(&recipe, n));
                    app.canvas.fit();
                }
            }
        });
    }
}
