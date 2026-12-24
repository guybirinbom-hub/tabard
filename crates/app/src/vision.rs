//! Looking at the design through other eyes: colour-blind, in grey, tiny or from far away.

use crate::app::App;
use crate::errand::Errand;
use crate::task::{Latest, Progress};
use crate::theme::tones;
use crate::wave::texture;
use crate::widgets::{heading, tile};
use eframe::egui::{self, vec2, Color32, Rect, TextureHandle, TextureOptions, Ui};
use serde::{Deserialize, Serialize};
use tabard_core::{render, Document, RenderOptions};
use tabard_raster::{rasterize, simulate, Image};

/// How somebody sees the design.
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

    fn about(self) -> (&'static str, &'static str) {
        SIGHTS.iter().find(|s| s.0 == self).map_or(("", ""), |s| (s.1, s.2))
    }
}

/// A sight travels to a web worker as its place in the list.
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
    /// Whose eyes the large picture shows the design through.
    sight: Sight,
    large: Latest<(Document, Sight, u32), Image>,
    shown: Option<TextureHandle>,
    error: Option<String>,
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

impl State {
    #[cfg(test)]
    pub fn sight(&self) -> Sight {
        self.sight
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

/// The design large, through the chosen eyes.
#[derive(Serialize, Deserialize)]
pub struct Large {
    doc: Document,
    sight: Sight,
    long_side: u32,
}

impl Errand for Large {
    const NAME: &'static str = "vision: large";
    type Result = Image;

    fn run(self, _: &Progress) -> Result<Image, String> {
        let svg = render(&self.doc, &RenderOptions::default()).svg;
        Ok(self.sight.see(rasterize(&svg, self.sight.pixels(self.long_side))?))
    }
}

/// The middle of the view: the design as the chosen eyes see it.
pub fn show(app: &mut App, ui: &mut Ui) {
    let area = ui.available_rect_before_wrap();
    let desk = app.settings.desk(tones(ui));
    ui.painter().rect_filled(area, 0.0, desk);
    let (doc, s, ctx) = (&app.studio.doc, &mut app.vision, ui.ctx());
    let room = area.shrink(28.0);
    // A few sizes, so that it is not drawn again all the time while the window changes.
    let pixels = room.size().max_elem() * ctx.pixels_per_point();
    let long_side = if pixels > 1900.0 { 2400 } else if pixels > 1300.0 { 1800 } else { 1200 };
    let sight = s.sight;
    match s.large.update(ctx, (doc.clone(), sight, long_side), || Large { doc: doc.clone(), sight, long_side }) {
        Some(Ok(img)) => (s.shown, s.error) = (Some(texture(ctx, "sight, large", &img, TextureOptions::LINEAR)), None),
        Some(Err(e)) => s.error = Some(e),
        None => {}
    }
    if let Some(e) = &s.error {
        return crate::mockups::sorry(ui, area, e);
    }
    if let Some(tex) = &s.shown {
        // From far away it has few pixels, but takes as much room: that is what the eye makes of it.
        let size = tex.resolution_vec2();
        let size = size * (room.size() / size).min_elem();
        egui::Image::new(tex).paint_at(ui, Rect::from_center_size(room.center(), size));
    }
    if s.large.is_busy() {
        egui::Spinner::new().size(26.0).paint_at(ui, Rect::from_center_size(area.right_top() + vec2(-32.0, 32.0), vec2(26.0, 26.0)));
        ctx.request_repaint();
    }
}

/// The choice beside it.
pub fn side(app: &mut App, ui: &mut Ui) {
    let doc = &app.studio.doc;
    let s = &mut app.vision;
    if let Some(Ok(list)) = s.work.update(ui.ctx(), doc.clone(), || Look { doc: doc.clone() }) {
        s.pictures = list.iter().map(|i| texture(ui.ctx(), "sight", i, TextureOptions::LINEAR)).collect();
    }
    let (name, about) = s.sight.about();
    heading(ui, name);
    // Room for the longest, so that the pictures stay where they are.
    ui.allocate_ui(vec2(ui.available_width(), 0.0), |ui| {
        ui.set_min_height(56.0);
        ui.weak(about);
    });
    const COLUMNS: usize = 3;
    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
    let size = ((ui.available_width() - 8.0 * (COLUMNS - 1) as f32) / COLUMNS as f32).floor().min(120.0);
    for (r, line) in SIGHTS.chunks(COLUMNS).enumerate() {
        ui.horizontal(|ui| {
            for (i, (sight, name, help)) in line.iter().enumerate() {
                if tile(ui, s.pictures.get(r * COLUMNS + i), name, size, s.sight == *sight).on_hover_text(*help).clicked() {
                    s.sight = *sight;
                }
            }
        });
    }
    heading(ui, "Tiny");
    ui.weak("As an icon in a list or a browser tab. Can you still tell what it is?");
    ui.horizontal_wrapped(|ui| {
        for paper in [Color32::from_gray(0xf6), Color32::from_gray(0x24)] {
            tiny_strip(ui, s.pictures.get(SIGHTS.len()..).unwrap_or(&[]), paper);
        }
    });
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
    fn large_pictures_work_by_post() {
        let doc = Document::flag("x", 1.5, tabard_core::Coat::plain("gules"));
        let draw = |sight| Large { doc: doc.clone(), sight, long_side: 300 };
        for (sight, ..) in SIGHTS {
            assert_eq!(crate::errand::by_post(draw(sight)), draw(sight).run(&Progress::ignored()));
        }
        assert_ne!(draw(Sight::Colors("protan")).run(&Progress::ignored()), draw(Sight::Plain).run(&Progress::ignored()));
        assert!(draw(Sight::Far(400)).run(&Progress::ignored()).unwrap().width < 20);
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
