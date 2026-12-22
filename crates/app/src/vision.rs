//! Looking at the design through other eyes: colour-blind, in grey, tiny or from far away.

use crate::app::App;
use crate::errand::Errand;
use crate::task::{Latest, Progress};
use crate::theme::{self, tones};
use crate::wave::texture;
use crate::widgets::{dialog_width, heading, scrolled, tile};
use crate::icons;
use eframe::egui::{self, vec2, Color32, Popup, PopupCloseBehavior, Rect, RichText, TextureHandle, TextureOptions, Ui};
use serde::{Deserialize, Serialize};
use tabard_core::{render, Document, RenderOptions};
use tabard_raster::{rasterize, simulate, Image};

/// How the canvas shows the design.
#[derive(Clone, Copy, PartialEq, Default, Debug, Hash)]
pub enum Sight {
    #[default]
    Plain,
    /// Id of a kind of colour vision.
    Colors(&'static str),
    /// Metres between the eye and the design.
    Far(u32),
}

const SIGHTS: [(Sight, &str, &str); 8] = [
    (Sight::Plain, "Everyone", "As designed"),
    (Sight::Colors("deutan"), "Green-blind", "Deuteranopia, the most common kind: about 1 man in 20 sees greens weakly or not at all"),
    (Sight::Colors("protan"), "Red-blind", "Protanopia: reds look dark and close to green"),
    (Sight::Colors("tritan"), "Blue-blind", "Tritanopia, very rare: blue looks green, yellow looks pink"),
    (Sight::Colors("grey"), "In grey", "A photocopy, a stamp or an engraving"),
    (Sight::Far(50), "From 50 m", "What the eye makes out if the design is 1.5 metres long"),
    (Sight::Far(150), "From 150 m", "What the eye makes out if the design is 1.5 metres long"),
    (Sight::Far(400), "From 400 m", "What the eye makes out if the design is 1.5 metres long"),
];

/// Sizes of tab, menu and list icons.
const TINY: [u32; 4] = [48, 32, 24, 16];

impl Sight {
    /// Pixels that are worth drawing.
    pub fn pixels(self, wanted: u32) -> u32 {
        match self {
            // The eye resolves about one minute of arc, 0.29 mm at one metre.
            Sight::Far(m) => ((1500.0 / (0.291 * m.max(1) as f64)).round() as u32).clamp(8, wanted.max(8)),
            _ => wanted,
        }
    }

    pub fn see(self, img: Image) -> Image {
        match self {
            Sight::Colors(kind) => simulate(&img, kind),
            _ => img,
        }
    }

    fn name(self) -> &'static str {
        SIGHTS.iter().find(|s| s.0 == self).map_or("", |s| s.1)
    }
}

/// A sight travels to a web worker as its place in the list.
#[cfg(any(test, target_arch = "wasm32"))]
mod travel {
    use super::{Sight, SIGHTS};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    impl Serialize for Sight {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            SIGHTS.iter().position(|x| x.0 == *self).unwrap_or(0).serialize(s)
        }
    }

    impl<'de> Deserialize<'de> for Sight {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Sight, D::Error> {
            Ok(SIGHTS.get(usize::deserialize(d)?).map_or(Sight::Plain, |s| s.0))
        }
    }
}

#[derive(Default)]
pub struct State {
    work: Latest<Document, Vec<Image>>,
    /// One per sight, then one per tiny size.
    pictures: Vec<TextureHandle>,
}

/// Draws the design as everyone sees it.
#[derive(Serialize, Deserialize)]
pub struct Look {
    doc: Document,
}

impl Errand for Look {
    const NAME: &'static str = "vision: look";
    type Result = Vec<Image>;

    fn run(self, _: &Progress) -> Result<Vec<Image>, String> {
        draw_all(&self.doc)
    }
}

fn draw_all(doc: &Document) -> Result<Vec<Image>, String> {
    let svg = render(doc, &RenderOptions::default()).svg;
    let plain = rasterize(&svg, 260)?;
    let sights = SIGHTS.iter().map(|s| match s.0 {
        Sight::Far(_) => rasterize(&svg, s.0.pixels(260)),
        sight => Ok(sight.see(plain.clone())),
    });
    sights.chain(TINY.iter().map(|px| rasterize(&svg, *px))).collect()
}

/// Eye in the top bar.
pub fn button(app: &mut App, ui: &mut Ui) {
    let on = app.preview.sight != Sight::Plain;
    let b = egui::Button::new(RichText::new(icons::EYE).font(theme::icon(18.0))).selected(on).frame_when_inactive(on).min_size(vec2(30.0, 30.0));
    let r = ui.add(b);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Through other eyes"));
    let r = r.on_hover_text("Through other eyes: colour-blind, grey, tiny, far away");
    Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| choices(app, ui));
}

/// True when one was chosen.
pub fn choices(app: &mut App, ui: &mut Ui) -> bool {
    dialog_width(ui, 4.0 * 92.0 + 3.0 * 8.0);
    scrolled(ui, |ui| pictures(app, ui))
}

fn pictures(app: &mut App, ui: &mut Ui) -> bool {
    let doc = &app.studio.doc;
    let s = &mut app.vision;
    if let Some(Ok(list)) = s.work.update(ui.ctx(), doc.clone(), || Look { doc: doc.clone() }) {
        s.pictures = list.iter().map(|i| texture(ui.ctx(), "sight", i, TextureOptions::LINEAR)).collect();
    }
    let size = (ui.available_width() - 3.0 * 8.0) / 4.0;
    let mut chosen = false;
    heading(ui, "Through other eyes");
    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
    for (r, line) in SIGHTS.chunks(4).enumerate() {
        ui.horizontal(|ui| {
            for (i, (sight, name, help)) in line.iter().enumerate() {
                let on = app.preview.sight == *sight;
                if tile(ui, s.pictures.get(r * 4 + i), name, size, on).on_hover_text(*help).clicked() {
                    app.preview.sight = *sight;
                    chosen = true;
                }
            }
        });
    }
    heading(ui, "Tiny");
    ui.weak("As an icon in a list or a browser tab. Can you still tell what it is?");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for paper in [Color32::from_gray(0xf6), Color32::from_gray(0x24)] {
            tiny_strip(ui, s.pictures.get(SIGHTS.len()..).unwrap_or(&[]), paper);
        }
    });
    ui.add_space(4.0);
    chosen
}

fn tiny_strip(ui: &mut Ui, pictures: &[TextureHandle], paper: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(192.0, 64.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 6.0, paper);
    let mut x = rect.min.x + 14.0;
    for (tex, px) in pictures.iter().zip(TINY) {
        let cell = px as f32;
        let size = tex.resolution_vec2();
        egui::Image::new(tex).paint_at(ui, Rect::from_center_size(egui::pos2((x + cell / 2.0).round(), rect.center().y), size));
        x += cell + 14.0;
    }
}

/// Reminder on the canvas that the colours are not the real ones; a click ends it.
pub fn reminder(app: &mut App, ui: &mut Ui, area: Rect) {
    if app.preview.sight == Sight::Plain {
        return;
    }
    let t = tones(ui);
    let text = RichText::new(format!("{}  {}   {}", icons::EYE, app.preview.sight.name(), icons::X)).color(t.on_accent);
    // Under the names of two styles side by side.
    let down = if app.styles.is_comparing() { 70.0 } else { 26.0 };
    let place = Rect::from_center_size(area.center_top() + vec2(0.0, down), vec2(170.0, 30.0));
    let b = egui::Button::new(text).fill(t.accent).corner_radius(15.0).min_size(place.size());
    if ui.put(place, b).on_hover_text("Back to the real colours").clicked() {
        app.preview.sight = Sight::Plain;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sights_survive_travel() {
        for (sight, ..) in SIGHTS {
            let text = serde_json::to_string(&sight).unwrap();
            assert_eq!(serde_json::from_str::<Sight>(&text).unwrap(), sight);
        }
        assert_eq!(serde_json::from_str::<Sight>("99").unwrap(), Sight::Plain);
    }

    #[test]
    fn distance_costs_detail() {
        assert_eq!(Sight::Plain.pixels(900), 900);
        let far: Vec<u32> = [50, 150, 400].map(|m| Sight::Far(m).pixels(900)).to_vec();
        assert_eq!(far, [103, 34, 13]);
        assert_eq!(Sight::Far(0).pixels(300), 300);
    }

    #[test]
    fn every_sight_has_a_picture() {
        let doc = Document::flag("x", 1.5, tabard_core::Coat::plain("gules"));
        let list = draw_all(&doc).unwrap();
        assert_eq!(list.len(), SIGHTS.len() + TINY.len());
        assert_ne!(list[0].rgba, list[1].rgba);
        for s in SIGHTS {
            if let Sight::Colors(id) = s.0 {
                assert!(tabard_raster::VISIONS.iter().any(|v| v.id == id));
            }
        }
    }
}
