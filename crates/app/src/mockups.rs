//! "See it in use": the design as a coin, a mug, a banner on a castle gate, a flag in the wind, or
//! through other eyes.
//!
//! The view takes the place of the workshop until it is closed.

use crate::app::App;
use crate::platform::file_name;
use crate::errand::{shared, Errand, Facts};
use crate::task::{Latest, Progress, Task};
use crate::theme::{self, tones};
use crate::wave::{self, texture};
use crate::widgets::{self, heading, optional_ink, row};
use crate::icons;
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, ColorImage, FontId, Frame, Key, Layout, Margin, Modifiers, Panel, Rect,
    ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use tabard_core::{Document, Ink, Palette};
use tabard_raster::mockup::{aspect, controls, is_own_cloth, mockup, Metal};
use tabard_raster::{zip, Image, JpegOptions, Look, MockupOptions, PngOptions, MOCKUPS};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Scenes,
    Wind,
    /// Through other eyes.
    Eyes,
}

/// A document with the pictures of it that scenes need, drawn when first asked for.
pub struct Subject {
    doc: Document,
    flat: OnceLock<Result<Image, String>>,
    rich: OnceLock<Result<Image, String>>,
}

impl Subject {
    fn new(doc: &Document) -> Subject {
        Subject { doc: doc.clone(), flat: OnceLock::new(), rich: OnceLock::new() }
    }

    fn art(&self, kind: &str) -> Result<&Image, String> {
        let look = Look::for_mockup(kind, &self.doc);
        let slot = if look.flat { &self.flat } else { &self.rich };
        slot.get_or_init(|| look.draw(&self.doc, 1500)).as_ref().map_err(|e| e.clone())
    }

    fn scene(&self, kind: &str, o: &MockupOptions) -> Result<Image, String> {
        let o = MockupOptions { name: self.doc.name.clone(), ..o.clone() };
        mockup(kind, self.art(kind)?, &o)
    }
}

impl shared::OfDesign for Subject {
    fn of(doc: Document) -> Subject {
        Subject::new(&doc)
    }

    fn doc(&self) -> &Document {
        &self.doc
    }
}

/// One scene for the screen, and whether the design is the cloth in it.
#[derive(Serialize, Deserialize)]
pub struct DrawScene {
    #[serde(with = "shared")]
    subject: Arc<Subject>,
    scene: String,
    options: MockupOptions,
}

impl Errand for DrawScene {
    const NAME: &'static str = "scene: draw";
    type Result = (Image, Facts<bool>);

    fn run(self, _: &Progress) -> Result<Self::Result, String> {
        let own_cloth = is_own_cloth(&self.scene, self.subject.art(&self.scene)?)?;
        Ok((self.subject.scene(&self.scene, &self.options)?, Facts(own_cloth)))
    }
}

/// One scene as a file.
#[derive(Serialize, Deserialize)]
pub struct SaveScene(DrawScene);

impl Errand for SaveScene {
    const NAME: &'static str = "scene: save";
    type Result = Vec<u8>;

    fn run(self, p: &Progress) -> Result<Vec<u8>, String> {
        Ok(self.0.run(p)?.0.to_png_with(&PngOptions::default()))
    }
}

/// Many scenes in a ZIP.
#[derive(Serialize, Deserialize)]
pub struct SaveScenes {
    #[serde(with = "shared")]
    subject: Arc<Subject>,
    /// Id, name and options.
    scenes: Vec<(String, String, MockupOptions)>,
}

impl Errand for SaveScenes {
    const NAME: &'static str = "scene: save all";
    type Result = Vec<u8>;

    fn run(self, p: &Progress) -> Result<Vec<u8>, String> {
        let mut files = vec![];
        for (i, (scene, name, o)) in self.scenes.iter().enumerate() {
            p.set(i as f32 / self.scenes.len() as f32)?;
            let jpeg = self.subject.scene(scene, o)?.to_jpeg(&JpegOptions::default())?;
            files.push((format!("{name}.jpg"), jpeg));
        }
        zip::write(&files)
    }
}

/// Choices for one scene.
#[derive(Clone, PartialEq, Default)]
struct Settings {
    color: Option<Ink>,
    background: Option<Ink>,
    metal: Option<Metal>,
    text: String,
    variation: u32,
}

impl Settings {
    fn options(&self, size: u32, palette: &Palette) -> MockupOptions {
        let rgb = |i: Option<Ink>| i.map(|i| palette.resolve(i)).map(|c| [c.0, c.1, c.2]);
        MockupOptions {
            size,
            color: rgb(self.color),
            background: rgb(self.background),
            metal: self.metal,
            text: self.text.clone(),
            seed: 1 + self.variation,
            ..Default::default()
        }
    }
}

struct Tile {
    picture: TextureHandle,
    /// Shows the current design.
    fresh: bool,
    /// The design is the cloth in it, which then has no other colour.
    own_cloth: bool,
}

struct Shown {
    scene: &'static str,
    picture: TextureHandle,
    /// For the clipboard.
    image: ColorImage,
    settings: Settings,
}

#[derive(Default)]
pub struct State {
    pub open: bool,
    tab: Tab,
    pub wind: wave::State,
    subject: Option<Arc<Subject>>,
    tiles: HashMap<&'static str, Tile>,
    drawing: Option<(&'static str, Task<(Image, Facts<bool>)>)>,
    chosen: Option<&'static str>,
    settings: HashMap<&'static str, Settings>,
    large: Latest<(Document, &'static str, Settings, u32), (Image, Facts<bool>)>,
    shown: Option<Shown>,
    size: usize,
    /// A text field or popup had the keyboard in the last frame.
    typing: bool,
    saving: Option<(String, Task<Vec<u8>>)>,
    error: Option<String>,
}

/// Longer side of saved pictures.
const SIZES: [(u32, &str); 3] = [(1600, "Screen"), (2800, "Large"), (4096, "Poster")];

impl State {
    pub fn open_eyes(&mut self) {
        (self.open, self.tab) = (true, Tab::Eyes);
    }

    /// Follows the design and draws the next picture that is missing.
    fn update(&mut self, ctx: &egui::Context, doc: &Document) -> Arc<Subject> {
        if self.subject.as_ref().is_none_or(|s| s.doc != *doc) {
            self.subject = Some(Arc::new(Subject::new(doc)));
            self.tiles.values_mut().for_each(|t| t.fresh = false);
            self.drawing = None;
            self.error = None;
        }
        let subject = self.subject.clone().expect("was just set");
        if let Some((scene, result)) = self.drawing.as_ref().and_then(|(s, t)| Some((*s, t.poll()?))) {
            self.drawing = None;
            match result {
                Ok((img, Facts(own_cloth))) => {
                    let picture = texture(ctx, scene, &img, TextureOptions::LINEAR);
                    self.tiles.insert(scene, Tile { picture, fresh: true, own_cloth });
                }
                // The same for every scene, so there is no point in going on.
                Err(e) => self.error = Some(e),
            }
        }
        let missing = MOCKUPS.iter().find(|m| self.tiles.get(m.id).is_none_or(|t| !t.fresh));
        if let (None, None, Some(m)) = (&self.drawing, &self.error, missing) {
            let options = Settings::default().options((440.0 * ctx.pixels_per_point().clamp(1.0, 1.5)) as u32, &doc.palette);
            self.drawing = Some((m.id, Task::send(ctx, DrawScene { subject: subject.clone(), scene: m.id.into(), options })));
        }
        subject
    }
}

/// Covers everything below the top bar.
pub fn show(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let t = tones(ui);
    // Escape first leaves a text field or colour popup; egui has already done so by now.
    let busy = app.has_dialog() || app.panels.import.is_some() || app.panels.charges.credits_open || ctx.text_edit_focused() || egui::Popup::is_any_open(&ctx);
    let was_busy = std::mem::replace(&mut app.in_use.typing, busy);
    if !busy && !was_busy && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        match app.in_use.chosen.take() {
            Some(_) if app.in_use.tab == Tab::Scenes => {}
            _ => app.in_use.open = false,
        }
    }
    let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(14, 6)).stroke(Stroke::new(1.0, t.line));
    Panel::top("use_bar").exact_size(46.0).frame(bar).show(ui, |ui| tabs(app, ui));
    let subject = app.in_use.update(&ctx, &app.studio.doc);
    let side = Frame::new().fill(t.panel).inner_margin(Margin::same(14));
    let middle = egui::CentralPanel::default().frame(Frame::new().fill(t.desk));
    let room = ui.available_size();
    // The settings go below the picture on a phone.
    let beside = |width: f32| {
        if room.x < 640.0 { Panel::bottom("use_below").exact_size(room.y * 0.45) } else { Panel::right("use_side").exact_size(width) }
    };
    match (app.in_use.tab, app.in_use.chosen) {
        (Tab::Wind, _) => {
            beside(310.0).resizable(false).frame(side).show(ui, |ui| {
                crate::panels::pinned(ui, |ui| {
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| wave::side(app, ui));
                });
            });
            middle.show(ui, |ui| wave::show(app, ui));
        }
        (Tab::Eyes, _) => {
            beside(360.0).resizable(false).frame(side).show(ui, |ui| {
                crate::panels::pinned(ui, |ui| {
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| crate::vision::side(app, ui));
                });
            });
            middle.show(ui, |ui| crate::vision::show(app, ui));
        }
        (Tab::Scenes, None) => {
            middle.show(ui, |ui| gallery(app, ui, 210.0, 28));
        }
        (Tab::Scenes, Some(scene)) => {
            if room.x >= 900.0 {
                Panel::left("use_strip").exact_size(236.0).resizable(false).frame(Frame::new().fill(t.panel)).show(ui, |ui| gallery(app, ui, 84.0, 10));
            }
            beside(290.0).resizable(false).frame(side).show(ui, |ui| {
                crate::panels::pinned(ui, |ui| {
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| scene_side(app, ui, scene, &subject));
                });
            });
            middle.show(ui, |ui| scene_large(app, ui, scene, &subject));
        }
    }
}

fn tabs(app: &mut App, ui: &mut Ui) {
    let s = &mut app.in_use;
    let narrow = ui.available_width() < 520.0;
    let cramped = ui.available_width() < 420.0;
    ui.horizontal_centered(|ui| {
        let back = if narrow { icons::ARROW_LEFT.into() } else { format!("{}  Back to the workshop", icons::ARROW_LEFT) };
        if ui.add(egui::Button::new(back).min_size(vec2(0.0, 30.0))).on_hover_text("Back to the workshop (Esc)").clicked() {
            s.open = false;
        }
        ui.add_space(if narrow { 0.0 } else { 12.0 });
        for (tab, icon, name) in [(Tab::Scenes, icons::IMAGE, "Scenes"), (Tab::Wind, icons::WIND, "In the wind"), (Tab::Eyes, icons::EYE, "Through other eyes")] {
            // On a phone only the open one has room for its name.
            let text = if cramped && s.tab != tab { icon.into() } else { format!("{icon}  {name}") };
            let r = ui.add(egui::Button::new(text).selected(s.tab == tab).min_size(vec2(0.0, 30.0)));
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, s.tab == tab, name));
            if r.on_hover_text(name).clicked() {
                s.tab = tab;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if s.tab == Tab::Scenes && s.chosen.is_some() {
                if ui.add(egui::Button::new(format!("{}  All scenes", icons::SQUARES_FOUR)).min_size(vec2(0.0, 30.0))).clicked() {
                    s.chosen = None;
                }
            } else if s.tab == Tab::Scenes && ui.available_width() > 270.0 {
                let ready = s.tiles.values().filter(|t| t.fresh).count();
                if ready < MOCKUPS.len() && s.error.is_none() {
                    ui.weak(format!("Setting up scene {} of {}…", ready + 1, MOCKUPS.len()));
                } else if s.error.is_none() {
                    ui.weak("Choose a scene to see it large and change it");
                }
            }
        });
    });
}

/// All scenes as pictures of one height per row, grouped.
fn gallery(app: &mut App, ui: &mut Ui, height: f32, margin: i8) {
    let s = &mut app.in_use;
    if let (Some(e), true) = (&s.error, s.chosen.is_none()) {
        return sorry(ui, ui.available_rect_before_wrap(), e);
    }
    let mut hit = None;
    ScrollArea::vertical().id_salt(("scenes", margin)).auto_shrink([false, false]).show(ui, |ui| {
        Frame::new().inner_margin(Margin::same(margin)).show(ui, |ui| {
            let gap = if height > 150.0 { 14.0 } else { 6.0 };
            ui.spacing_mut().item_spacing = vec2(gap, gap);
            let width = ui.available_width();
            let mut group = |ui: &mut Ui, group: &[tabard_core::Info], width: f32| {
                heading(ui, group[0].group);
                for line in rows(group.iter().map(|m| aspect(m.id)), width, height, gap) {
                    ui.horizontal(|ui| {
                        for (i, w) in line.widths.iter().enumerate() {
                            let m = &group[line.from + i];
                            let size = vec2(*w, w / aspect(m.id));
                            if tile(ui, s.tiles.get(m.id), m.name, size, s.chosen == Some(m.id)).clicked() {
                                hit = Some(m.id);
                            }
                        }
                    });
                }
            };
            // No group fills a very wide window by itself.
            let beside = if width > height * 8.0 { 2 } else { 1 };
            let column = (width - 36.0 * (beside - 1) as f32) / beside as f32;
            for pair in MOCKUPS.chunk_by(|a, b| a.group == b.group).collect::<Vec<_>>().chunks(beside) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 36.0;
                    for g in pair {
                        ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                            ui.set_width(column);
                            ui.spacing_mut().item_spacing.x = gap;
                            group(ui, g, column);
                        });
                    }
                });
            }
            ui.allocate_space(vec2(width, 1.0));
        });
    });
    s.chosen = hit.or(s.chosen);
}

struct Line {
    from: usize,
    widths: Vec<f32>,
}

/// Breaks pictures into rows that fill the width where they can.
fn rows(aspects: impl Iterator<Item = f32>, width: f32, height: f32, gap: f32) -> Vec<Line> {
    let all: Vec<f32> = aspects.collect();
    let mut out = vec![];
    let mut from = 0;
    while from < all.len() {
        let mut n = 1;
        let room = |n: usize| width - gap * (n as f32 - 1.0);
        while from + n < all.len() && all[from..=from + n].iter().sum::<f32>() * height <= room(n + 1) * 1.12 {
            n += 1;
        }
        let part = &all[from..from + n];
        let h = (room(n) / part.iter().sum::<f32>()).min(height * 1.25);
        out.push(Line { from, widths: part.iter().map(|a| a * h).collect() });
        from += n;
    }
    out
}

fn tile(ui: &mut Ui, tile: Option<&Tile>, name: &str, size: egui::Vec2, selected: bool) -> egui::Response {
    let t = tones(ui);
    let small = size.y < 150.0;
    let caption = if small { 17.0 } else { 22.0 };
    let (rect, resp) = ui.allocate_exact_size(size + vec2(0.0, caption), Sense::click());
    if ui.is_rect_visible(rect) {
        let pic = Rect::from_min_size(rect.min, size);
        let p = ui.painter();
        match tile {
            Some(x) => {
                let tint = if x.fresh { Color32::WHITE } else { Color32::from_white_alpha(120) };
                egui::Image::new(&x.picture).corner_radius(6.0).tint(tint).paint_at(ui, pic);
            }
            None => {
                p.rect_filled(pic, 6.0, t.panel);
                p.text(pic.center(), Align2::CENTER_CENTER, icons::IMAGE, theme::icon(size.y * 0.2), t.line);
            }
        }
        let line = if selected { Stroke::new(3.0, t.accent) } else if resp.hovered() { Stroke::new(2.0, t.text) } else { Stroke::NONE };
        p.rect_stroke(pic, 6.0, line, StrokeKind::Outside);
        let ink = if selected || resp.hovered() { t.text } else { t.weak };
        let mut job = egui::text::LayoutJob::simple_singleline(name.into(), FontId::proportional(if small { 12.5 } else { 15.0 }), ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(size.x);
        let g = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(pos2(pic.center().x - g.size().x / 2.0, pic.max.y + 3.0), g, ink);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    if small { resp.on_hover_text(name) } else { resp }
}

/// A message in the middle of an empty area.
pub fn sorry(ui: &Ui, rect: Rect, error: &str) {
    let t = tones(ui);
    let text = if error.contains("empty") {
        "There is nothing to show yet. Go back to the workshop, choose a shape and give it a colour.".to_string()
    } else {
        format!("This could not be drawn: {error}")
    };
    let g = ui.painter().layout(text, FontId::proportional(17.0), t.text, 380.0);
    let card = Rect::from_center_size(rect.center(), g.size() + vec2(48.0, 36.0));
    ui.painter().rect(card, 10.0, t.panel, Stroke::new(1.0, t.line), StrokeKind::Inside);
    ui.painter().galley(card.min + vec2(24.0, 18.0), g, t.text);
}

fn scene_large(app: &mut App, ui: &mut Ui, scene: &'static str, subject: &Arc<Subject>) {
    let s = &mut app.in_use;
    let ctx = ui.ctx();
    let area = ui.available_rect_before_wrap();
    let settings = s.settings.entry(scene).or_default().clone();
    let room = area.shrink(28.0);
    let a = aspect(scene);
    let size = if room.width() / room.height() > a { vec2(room.height() * a, room.height()) } else { vec2(room.width(), room.width() / a) };
    // A few sizes, so that it is not drawn again all the time while the window changes.
    let pixels = size.max_elem() * ctx.pixels_per_point();
    let long = if pixels > 1900.0 { 2400 } else if pixels > 1300.0 { 1800 } else { 1200 };
    let made = s.large.update(ctx, (subject.doc.clone(), scene, settings.clone(), long), || {
        DrawScene { subject: subject.clone(), scene: scene.into(), options: settings.options(long, &subject.doc.palette) }
    });
    match made {
        Some(Ok((img, _))) => {
            let image = ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.rgba);
            s.shown = Some(Shown { scene, picture: ctx.load_texture("scene", image.clone(), TextureOptions::LINEAR), image, settings });
            s.error = None;
        }
        Some(Err(e)) => s.error = Some(e),
        None => {}
    }
    if let Some(e) = &s.error {
        return sorry(ui, area, e);
    }
    let rect = Rect::from_center_size(room.center(), size);
    let p = ui.painter();
    p.add(egui::epaint::Shadow { offset: [0, 8], blur: 30, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 6.0));
    // Until the large picture is ready, the small one stands in.
    let ready = s.shown.as_ref().filter(|x| x.scene == scene).map(|x| &x.picture);
    match ready.or(s.tiles.get(scene).map(|t| &t.picture)) {
        Some(tex) => egui::Image::new(tex).corner_radius(6.0).paint_at(ui, rect),
        None => { p.rect_filled(rect, 6.0, tones(ui).panel); }
    }
    if s.large.is_busy() {
        egui::Spinner::new().size(26.0).color(Color32::WHITE).paint_at(ui, Rect::from_center_size(rect.right_top() + vec2(-28.0, 28.0), vec2(26.0, 26.0)));
        ctx.request_repaint();
    }
}

fn scene_side(app: &mut App, ui: &mut Ui, scene: &'static str, subject: &Arc<Subject>) {
    let palette = subject.doc.palette.clone();
    let s = &mut app.in_use;
    let name = MOCKUPS.iter().find(|m| m.id == scene).map_or("", |m| m.name);
    heading(ui, name);
    ui.add_space(4.0);
    let c = controls(scene);
    let o = s.settings.entry(scene).or_default();
    // Most flags are their own cloth. Only the scene itself knows, so its small picture tells.
    let own_cloth = s.tiles.get(scene).is_some_and(|t| t.own_cloth);
    if let Some(label) = c.color.filter(|_| !own_cloth) {
        row(ui, label, |ui| ui.push_id("color", |ui| optional_ink(ui, &palette, &mut o.color, "azure".into())));
    }
    if let Some(label) = c.background {
        row(ui, label, |ui| ui.push_id("background", |ui| optional_ink(ui, &palette, &mut o.background, "celeste".into())));
    }
    if c.metal {
        row(ui, "Metal", |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for (metal, name) in Metal::ALL {
                if metal_swatch(ui, metal, name, o.metal == Some(metal)).clicked() {
                    o.metal = if o.metal == Some(metal) { None } else { Some(metal) };
                }
            }
        });
    }
    if let Some(label) = c.text {
        row(ui, label, |ui| ui.add(egui::TextEdit::singleline(&mut o.text).hint_text("As usual").char_limit(60).desired_width(f32::INFINITY)));
    }
    ui.horizontal(|ui| {
        if c.varies && ui.button(format!("{}  Vary", icons::SHUFFLE)).on_hover_text("Other folds, grain and clouds").clicked() {
            o.variation = (o.variation + 1) % 1000;
        }
        if *o != Settings::default() && ui.button("Reset").clicked() {
            *o = Settings::default();
        }
    });

    ui.add_space(10.0);
    heading(ui, "Keep the picture");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, (px, name)) in SIZES.iter().enumerate() {
            if ui.add(egui::Button::new(*name).selected(s.size == i)).on_hover_text(format!("{px} pixels")).clicked() {
                s.size = i;
            }
        }
    });
    if let Some((what, task)) = &s.saving {
        ui.add(egui::ProgressBar::new(task.progress().max(0.02)).text(format!("Drawing {what}…")));
        if ui.button("Cancel").clicked() {
            s.saving = None;
        }
        return;
    }
    if widgets::primary(ui, format!("{}  Save picture…", icons::DOWNLOAD_SIMPLE)).clicked() {
        let options = s.settings.entry(scene).or_default().options(SIZES[s.size].0, &palette);
        let file = file_name(&format!("{} - {name}", subject.doc.name), "png");
        let draw = DrawScene { subject: subject.clone(), scene: scene.into(), options };
        s.saving = Some((file, Task::send(ui.ctx(), SaveScene(draw))));
    }
    // Only what is on the screen as it was asked for, not a picture with earlier settings.
    let ready = s.shown.as_ref().filter(|x| x.scene == scene && s.settings.get(scene) == Some(&x.settings) && !s.large.is_busy());
    let copy = ui.add_enabled(ready.is_some(), egui::Button::new(format!("{}  Copy", icons::COPY)));
    let copy = copy.on_hover_text("Copy the picture, to paste it elsewhere").on_disabled_hover_text("The picture is still being drawn");
    if let Some(x) = ready.filter(|_| copy.clicked()) {
        ui.ctx().copy_image(x.image.clone());
        app.say(ui.ctx(), "Picture copied");
    }
    ui.add_space(6.0);
    if ui.button("Save all scenes as ZIP…").on_hover_text("Every scene with the settings you gave it").clicked() {
        let s = &mut app.in_use;
        let size = SIZES[s.size].0;
        let scenes = MOCKUPS.iter().map(|m| (m.id.into(), m.name.into(), s.settings.get(m.id).cloned().unwrap_or_default().options(size, &palette))).collect();
        let file = file_name(&format!("{} - scenes", subject.doc.name), "zip");
        s.saving = Some((file, Task::send(ui.ctx(), SaveScenes { subject: subject.clone(), scenes })));
    }
}

fn metal_swatch(ui: &mut Ui, metal: Metal, name: &str, selected: bool) -> egui::Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 26.0), Sense::click());
    let c = metal.color();
    let tone = |k: f32| Color32::from_rgb((c[0] as f32 * k).min(255.0) as u8, (c[1] as f32 * k).min(255.0) as u8, (c[2] as f32 * k).min(255.0) as u8);
    let p = ui.painter();
    p.rect_filled(rect, 5.0, tone(0.75));
    p.rect_filled(Rect::from_min_max(rect.min + vec2(2.0, 2.0), pos2(rect.max.x - 2.0, rect.center().y)), 4.0, tone(1.2));
    let line = if selected { Stroke::new(2.0, t.text) } else if resp.hovered() { Stroke::new(1.0, t.text) } else { Stroke::NONE };
    p.rect_stroke(rect, 5.0, line, StrokeKind::Inside);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    resp.on_hover_text(name)
}

/// Hands finished files over to be saved, also when the view has been closed meanwhile.
pub fn receive(app: &mut App, ctx: &egui::Context) {
    wave::receive(app, ctx);
    let Some(result) = app.in_use.saving.as_ref().and_then(|(_, t)| t.poll()) else { return };
    let Some((name, _)) = app.in_use.saving.take() else { return };
    match result {
        Ok(data) => app.files.save(name, data, false),
        Err(e) => app.complain(ctx, format!("The picture could not be made: {e}")),
    }
}

/// Button for the top bar.
pub fn button(app: &mut App, ui: &mut Ui, named: bool) {
    if app.in_use.open {
        return;
    }
    const TIP: &str = "See it in use: on a flagpole, a coin, a shirt, a castle gate, or through other eyes";
    let b = if named {
        ui.add(egui::Button::new(format!("{}  See it in use", icons::IMAGE)).min_size(vec2(0.0, 32.0))).on_hover_text(TIP)
    } else {
        widgets::icon_button(ui, icons::IMAGE, TIP)
    };
    if b.clicked() {
        app.in_use.open = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errand::by_post;

    #[test]
    fn scenes_work_by_post() {
        let doc = Document::new("x", "heater", tabard_core::Coat::plain("gules"));
        let options = Settings { metal: Some(Metal::default()), ..Default::default() }.options(128, &doc.palette);
        let draw = || DrawScene { subject: Arc::new(Subject::new(&doc)), scene: "coin".into(), options: options.clone() };
        assert_eq!(by_post(draw()), draw().run(&Progress::ignored()));
        assert!(by_post(SaveScene(draw())).unwrap().starts_with(b"\x89PNG"));
        let scenes = vec![("coin".to_string(), "Coin".to_string(), options.clone())];
        assert!(by_post(SaveScenes { subject: draw().subject, scenes }).unwrap().starts_with(b"PK"));
    }

    #[test]
    fn rows_hold_every_picture_and_fit() {
        for width in [210.0, 700.0, 1500.0] {
            let a = [1.3, 0.9, 0.8, 0.86, 1.0, 1.0, 1.1];
            let lines = rows(a.into_iter(), width, 200.0, 14.0);
            assert_eq!(lines.iter().map(|l| l.widths.len()).sum::<usize>(), a.len());
            let mut next = 0;
            for l in &lines {
                assert_eq!(l.from, next);
                next += l.widths.len();
                assert!(l.widths.iter().sum::<f32>() + 14.0 * (l.widths.len() as f32 - 1.0) <= width + 0.5);
            }
        }
    }

    #[test]
    fn empty_designs_say_so() {
        let mut d = Document::flag("x", 1.5, tabard_core::Coat::plain("or"));
        assert!(Subject::new(&d).scene("coin", &Settings::default().options(128, &d.palette)).is_ok());
        d.coat = Default::default();
        d.shape.kind = "heater".into();
        assert!(Subject::new(&d).scene("mug", &Settings::default().options(128, &d.palette)).is_ok());
    }
}
