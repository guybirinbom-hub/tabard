//! Export dialog: a large preview, pictures of what can be made, and the options that matter for it.

pub mod errands;
mod plan;
mod tiles;

use crate::app::App;
use crate::errand::Facts;
use crate::task::{Latest, Task};
use crate::theme::{self, tones};
use crate::wave::{self, texture};
use crate::widgets::{heading, ink_button, matches, primary, row, search_field, slider, tile};
use crate::{canvas, icons};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, ColorImage, FontId, Frame, Margin, Rect, RichText, ScrollArea, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Ui, UiBuilder,
};
use errands::Order;
use plan::{Backdrop, Choices, Game, Goal, Icons, Preview, Size, Source, Study, POSTS};
use std::sync::Arc;
use tabard_core::{style, Document, Ink, Palette};
use tabard_raster::sheet::Cut;
use tabard_raster::{Format, Image, Look, Page, PageSize};
use tiles::{goal_tile, paper_tile, Art};

struct Picture {
    texture: TextureHandle,
    caption: String,
    see_through: bool,
}

#[derive(Default)]
struct Shown {
    goal: Option<Goal>,
    pictures: Vec<Picture>,
    true_size: bool,
}

/// The file or picture being made.
enum Work {
    File(String, Task<Vec<u8>>),
    Picture(Task<Option<Image>>),
}

impl Work {
    fn progress(&self) -> f32 {
        match self {
            Work::File(_, t) => t.progress(),
            Work::Picture(t) => t.progress(),
        }
    }
}

/// Counts designs, so that pictures of an earlier one are not taken for the current one.
type Key = (u32, Choices);

#[derive(Default)]
pub struct State {
    choices: Choices,
    source: Option<Arc<Source>>,
    generation: u32,
    study: Latest<u32, (Facts<Study>, Image)>,
    facts: Study,
    /// Measures the design with the chosen parts and margin.
    shape: Latest<(u32, Look), Facts<f32>>,
    pixels: Option<TextureHandle>,
    preview: Latest<Key, (Facts<Goal>, Preview)>,
    shown: Shown,
    size: Latest<Key, Facts<Size>>,
    estimate: Option<Size>,
    live: wave::Live,
    skies: wave::SkyTiles,
    search: String,
    work: Option<Work>,
    error: Option<String>,
}

impl State {
    /// Takes up a design and keeps everything shown about it up to date.
    fn update(&mut self, ctx: &egui::Context, doc: &Document) -> Arc<Source> {
        if self.source.as_ref().is_none_or(|s| s.doc != *doc) {
            self.source = Some(Arc::new(Source::new(doc.clone())));
            self.generation += 1;
            self.shown = Shown::default();
            self.error = None;
        }
        let src = self.source.clone().expect("was just set");
        self.look_at(ctx, &src);
        self.draw(ctx, &src);
        self.weigh(ctx, &src);
        src
    }

    fn look_at(&mut self, ctx: &egui::Context, src: &Arc<Source>) {
        let done = self.study.update(ctx, self.generation, || errands::Examine { src: src.clone() });
        if let Some(Ok((Facts(study), pixels))) = done {
            self.facts = study;
            self.pixels = Some(texture(ctx, "pixel tile", &pixels, TextureOptions::NEAREST));
        }
        // The facts tell the shape with everything on; only these goals say how large the result is.
        if !self.study.is_ready(&self.generation) || !matches!(self.choices.goal, Goal::Online | Goal::Print) {
            return;
        }
        // What is behind the design does not change its shape.
        let look = Look { page: Page::Clear, ..self.choices.look(&src.doc.palette) };
        let order = || Order { src: src.clone(), choices: self.choices.clone(), study: self.facts.clone() };
        if let Some(Ok(Facts(ratio))) = self.shape.update(ctx, (self.generation, look), || errands::Measure(order())) {
            self.facts.ratio = ratio;
        }
    }

    fn draw(&mut self, ctx: &egui::Context, src: &Arc<Source>) {
        let wanted = self.choices.for_preview();
        let order = || Order { src: src.clone(), choices: wanted.clone(), study: self.facts.clone() };
        let done = self.preview.update(ctx, (self.generation, wanted.clone()), || errands::Show(order()));
        match done {
            Some(Ok((Facts(goal), p))) => {
                let filter = if p.crisp { TextureOptions::NEAREST } else { TextureOptions::LINEAR };
                let load = |s: plan::Shown| Picture { see_through: !s.image.is_opaque(), texture: texture(ctx, "export", &s.image, filter), caption: s.caption };
                self.shown = Shown { goal: Some(goal), pictures: p.pictures.into_iter().map(load).collect(), true_size: p.true_size };
                self.error = None;
            }
            Some(Err(e)) => self.error = Some(e),
            None => {}
        }
    }

    /// Estimates the size of the file.
    fn weigh(&mut self, ctx: &egui::Context, src: &Arc<Source>) {
        let ready = self.facts.ratio > 0.0 && self.choices.objection(&self.facts).is_none() && !self.preview.is_busy();
        if !ready || ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        let c = self.choices.clone();
        let order = || Order { src: src.clone(), choices: c.clone(), study: self.facts.clone() };
        if let Some(r) = self.size.update(ctx, (self.generation, c.clone()), || errands::Weigh(order())) {
            self.estimate = r.ok().map(|f| f.0);
        }
    }
}

const SIDE: f32 = 392.0;
const FOOT: f32 = 62.0;

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.panels.export_open {
        // Something else may have closed it.
        app.panels.export.work = None;
        return;
    }
    let src = app.panels.export.update(ctx, &app.studio.doc);
    receive(app, ctx);
    let window = ctx.content_rect().size();
    let phone = window.x < SIDE + 300.0;
    let size = (window - if phone { vec2(12.0, 12.0) } else { vec2(48.0, 44.0) }).min(vec2(1240.0, 800.0));
    let size = if phone { vec2(size.x.min(SIDE), size.y) } else { size };
    let frame = Frame::popup(&ctx.global_style()).inner_margin(Margin::ZERO).corner_radius(12.0);
    let r = egui::Modal::new(egui::Id::unique("export")).frame(frame).show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        // On a phone the preview goes above the choices.
        let (show, right) = if size.x < SIDE + 200.0 {
            rect.split_top_bottom_at_y(rect.min.y + size.y * 0.27)
        } else {
            rect.split_left_right_at_x(rect.max.x - SIDE)
        };
        preview_side(app, ui, show);
        let foot = Rect::from_min_max(pos2(right.min.x, right.max.y - FOOT), right.max);
        let head = right.min.y + 10.0 + 38.0;
        let below = head + 3.0 * (GOAL.y + 18.0 + 6.0) + 6.0;
        // In a low window the goals scroll away with the options.
        let low = foot.min.y - below < 130.0;
        let top = if low { head } else { below };
        let mut close = false;
        ui.scope_builder(UiBuilder::new().max_rect(right.shrink2(vec2(16.0, 10.0))), |ui| {
            ui.horizontal(|ui| {
                heading(ui, "Export");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = crate::widgets::icon_button_if(ui, icons::X, "Close (Esc)", true).clicked();
                });
            });
            if !low {
                goals(app, ui);
            }
        });
        let body = Rect::from_min_max(pos2(right.min.x + 16.0, top), pos2(right.max.x - 6.0, foot.min.y));
        ui.painter().hline(body.min.x..=right.max.x - 16.0, top - 3.0, Stroke::new(1.0, tones(ui).line));
        ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            ui.set_clip_rect(body.intersect(ui.clip_rect()));
            // Each goal has its own place to scroll to, unless they are in there themselves.
            let goal = (!low).then_some(app.panels.export.choices.goal as u8);
            ScrollArea::vertical().id_salt(("options", goal)).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(body.width() - 12.0);
                if low {
                    ui.scope(|ui| goals(app, ui));
                }
                options(app, ui, &src);
                ui.add_space(8.0);
            });
        });
        ui.painter().hline(right.min.x + 16.0..=right.max.x - 16.0, foot.min.y, Stroke::new(1.0, tones(ui).line));
        ui.scope_builder(UiBuilder::new().max_rect(foot.shrink2(vec2(16.0, 12.0))), |ui| footer(app, ui, &src));
        close
    });
    if r.inner || r.should_close() {
        app.panels.export_open = false;
        app.panels.export.work = None;
    }
}

// ---- Left: the preview ----

fn preview_side(app: &mut App, ui: &mut Ui, area: Rect) {
    let t = tones(ui);
    let s = &mut app.panels.export;
    ui.painter().rect_filled(area, egui::CornerRadius { nw: 12, sw: 12, ne: 0, se: 0 }, t.desk);
    let note = Rect::from_min_max(pos2(area.min.x, area.max.y - 40.0), area.max);
    let room = Rect::from_min_max(area.min + vec2(24.0, 24.0), pos2(area.max.x - 24.0, note.min.y - 4.0));
    ui.painter().text(note.center() - vec2(0.0, 4.0), Align2::CENTER_CENTER, summary(s), FontId::proportional(15.0), t.weak);
    match s.choices.goal {
        Goal::Film => {
            let a = s.choices.film.width as f32 / s.choices.film.height(s.choices.weather.mount) as f32;
            let rect = Rect::from_center_size(room.center(), fit(vec2(a, 1.0), room.size()));
            let weather = s.choices.weather.clone();
            s.live.show(ui, rect, &app.studio.doc, &weather);
        }
        Goal::Blazon => blazon_card(ui, room, &s.facts.blazon),
        _ if s.error.is_some() => crate::mockups::sorry(ui, room, s.error.as_deref().unwrap_or_default()),
        _ if s.shown.pictures.is_empty() || s.shown.goal != Some(s.choices.goal) => {
            let text = s.choices.objection(&s.facts).unwrap_or("Drawing…".into());
            ui.painter().text(room.center(), Align2::CENTER_CENTER, text, FontId::proportional(17.0), t.weak);
        }
        _ => pictures(ui, room, &s.shown),
    }
    if s.preview.is_busy() && s.choices.goal != Goal::Film {
        egui::Spinner::new().size(22.0).color(t.weak).paint_at(ui, Rect::from_center_size(area.right_top() + vec2(-24.0, 24.0), vec2(22.0, 22.0)));
        ui.ctx().request_repaint();
    }
}

fn fit(size: egui::Vec2, room: egui::Vec2) -> egui::Vec2 {
    size * (room.x / size.x).min(room.y / size.y)
}

/// "2048 × 1536 pixels, about 3.1 MB"
fn summary(s: &State) -> String {
    if s.facts.ratio == 0.0 || s.choices.objection(&s.facts).is_some() {
        return String::new();
    }
    let size = match s.estimate {
        Some(e) if s.size.is_ready(&(s.generation, s.choices.clone())) => plan::bytes(e),
        _ if cfg!(target_arch = "wasm32") => String::new(),
        _ => "weighing…".into(),
    };
    let parts = [s.choices.measure(&s.facts), kind(&s.choices), size];
    parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("  ·  ")
}

const CAPTION: f32 = 22.0;

/// Finds places for pictures of the given sizes: as large as the room allows, or at their true
/// size.
fn arrange(sizes: &[egui::Vec2], room: Rect, true_size: bool, caption: f32) -> Vec<Rect> {
    let gap = 16.0;
    // Rows for a target height; gives the total height with them.
    let lay = |height: f32| {
        let mut rows: Vec<(f32, f32, Vec<egui::Vec2>)> = vec![];
        for s in sizes {
            let s = if true_size { *s * height } else { *s * (height / s.y).min(room.width() / s.x) };
            match rows.last_mut().filter(|r| r.0 + gap + s.x <= room.width()) {
                Some(r) => {
                    r.0 += gap + s.x;
                    r.1 = r.1.max(s.y);
                    r.2.push(s);
                }
                None => rows.push((s.x, s.y, vec![s])),
            }
        }
        let total = rows.iter().map(|r| r.1 + caption).sum::<f32>() + gap * (rows.len() as f32 - 1.0);
        (rows, total)
    };
    let fits = |h: f32| {
        let (rows, total) = lay(h);
        total <= room.height() && rows.iter().all(|r| r.0 <= room.width() + 0.5)
    };
    // A smaller height may need fewer rows, so there can be several that fit: take the largest.
    let most = if true_size { 1.0 } else { room.height() };
    let best = (1..=200).rev().map(|i| most * i as f32 / 200.0).find(|h| fits(*h));
    let (rows, total) = lay(best.unwrap_or(most / 200.0));
    let mut out = vec![];
    let mut y = room.center().y - total / 2.0;
    for (w, h, list) in rows {
        let mut x = room.center().x - w / 2.0;
        for s in list {
            out.push(Rect::from_min_size(pos2(x, y + h - s.y), s));
            x += s.x + gap;
        }
        y += h + caption + gap;
    }
    out
}

fn pictures(ui: &Ui, room: Rect, shown: &Shown) {
    let t = tones(ui);
    let ppp = if shown.true_size { ui.ctx().pixels_per_point() } else { 1.0 };
    let sizes: Vec<_> = shown.pictures.iter().map(|p| p.texture.resolution_vec2() / ppp).collect();
    let captions = shown.pictures.iter().any(|p| !p.caption.is_empty());
    let places = arrange(&sizes, room, shown.true_size, if captions { CAPTION } else { 0.0 });
    let crowd = shown.pictures.len() > 12;
    for (pic, r) in shown.pictures.iter().zip(places) {
        if pic.see_through {
            canvas::checkerboard(&ui.painter_at(r), r, t.sunken, t.panel);
        } else {
            let shadow = egui::epaint::Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(70) };
            ui.painter().add(shadow.as_shape(r, 0.0));
        }
        ui.painter().image(pic.texture.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        if captions {
            let mut job = egui::text::LayoutJob::simple_singleline(pic.caption.clone(), FontId::proportional(if crowd { 11.5 } else { 13.5 }), t.weak);
            job.wrap = egui::text::TextWrapping::truncate_at_width(r.width().max(26.0) + 8.0);
            let g = ui.fonts_mut(|f| f.layout_job(job));
            ui.painter().galley(pos2(r.center().x - g.size().x / 2.0, r.max.y + 3.0), g, t.weak);
        }
    }
}

fn blazon_card(ui: &Ui, room: Rect, text: &str) {
    let t = tones(ui);
    let (paper, ink) = (Color32::from_rgb(0xf6, 0xee, 0xda), Color32::from_rgb(0x2d, 0x22, 0x1a));
    if text.is_empty() {
        let text = "This design has no blazon yet. Give the field a colour and add a band or a charge.";
        let g = ui.painter().layout(text.into(), FontId::proportional(17.0), t.weak, 340.0);
        ui.painter().galley(room.center() - g.size() / 2.0, g, t.weak);
        return;
    }
    let size = if text.len() > 400 { 17.0 } else { 23.0 };
    let g = ui.painter().layout(text.into(), FontId::proportional(size), ink, (room.width() - 80.0).min(520.0));
    let card = Rect::from_center_size(room.center(), g.size() + vec2(72.0, 64.0));
    ui.painter().rect(card, 3.0, paper, Stroke::new(1.0, Color32::from_rgb(0xc9, 0xb3, 0x86)), StrokeKind::Inside);
    ui.painter().rect_stroke(card.shrink(9.0), 1.0, Stroke::new(1.0, Color32::from_rgb(0xb4, 0x8a, 0x3c)), StrokeKind::Inside);
    ui.painter().with_clip_rect(room).galley(card.min + vec2(36.0, 32.0), g, ink);
}

// ---- Right: what to make ----

const GOAL: egui::Vec2 = vec2(85.0, 60.0);

/// The design in a style, small.
fn small(app: &mut App, style: Option<&str>) -> Option<TextureHandle> {
    let s = &app.panels.export;
    let (key, src) = (format!("export:{}:{}", s.generation, style.unwrap_or("")), s.source.clone()?);
    app.thumbs.get(&key, 170, || {
        let mut d = src.doc.clone();
        d.background = Default::default();
        d.background.margin = 0.0;
        if let Some(s) = style {
            d.style.kind = s.into();
        }
        d
    })
}

fn goals(app: &mut App, ui: &mut Ui) {
    let art = Art {
        design: small(app, None),
        pixels: app.panels.export.pixels.clone(),
        styles: ["engraving", "stained_glass", "bold_outline"].iter().filter_map(|s| small(app, Some(s))).collect(),
    };
    let c = &mut app.panels.export.choices;
    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
    let size = vec2(GOAL.x.min((ui.available_width() + 6.0) / 4.0 - 6.0), GOAL.y);
    for line in Goal::ALL.chunks(4) {
        ui.horizontal(|ui| {
            for (goal, name, help) in line {
                if goal_tile(ui, *goal, name, help, size, c.goal == *goal, &art).clicked() {
                    c.goal = *goal;
                }
            }
        });
    }
}

// ---- Right: options ----

fn chips<T: PartialEq + Copy>(ui: &mut Ui, v: &mut T, list: &[(T, &str)]) {
    ui.spacing_mut().item_spacing.x = 4.0;
    for (x, name) in list {
        if ui.add(egui::Button::new(*name).selected(v == x)).clicked() {
            *v = *x;
        }
    }
}

fn options(app: &mut App, ui: &mut Ui, src: &Source) {
    let palette = src.doc.palette.clone();
    let own_margin = Some(src.doc.background.margin * 100.0);
    let s = &mut app.panels.export;
    let (c, facts) = (&mut s.choices, &s.facts);
    let goal = c.goal;
    let help = Goal::ALL.iter().find(|g| g.0 == goal).map_or("", |g| g.2);
    ui.add_space(4.0);
    ui.weak(help);
    ui.add_space(2.0);
    match goal {
        Goal::Online => {
            row(ui, "File", |ui| chips(ui, &mut c.picture, &[(Format::Png, "PNG"), (Format::Jpeg, "JPEG"), (Format::Webp, "WebP")]));
            pixels(ui, "Longer side", &mut c.pixels);
            backdrop(ui, c, facts, &palette);
            common(ui, c, facts, own_margin);
        }
        Goal::Print => print(ui, c, facts, &palette),
        Goal::Vector => {
            if facts.has_light && (c.light || c.simple) {
                ui.checkbox(&mut c.simple, "Simple shapes and plain colours").on_hover_text("Without light and texture. Best for cutting plotters, embroidery and further drawing.");
            }
            backdrop(ui, c, facts, &palette);
            let simple = c.simple;
            common(ui, c, &Study { has_light: facts.has_light && !simple, has_frame: if simple { facts.has_flat_frame } else { facts.has_frame }, ..facts.clone() }, own_margin);
        }
        Goal::Social => {
            for (i, (name, w, h, ..)) in POSTS.iter().enumerate() {
                ui.checkbox(&mut c.posts[i], format!("{name}, {w} × {h}"));
            }
            ground(ui, c, &palette);
            common(ui, c, facts, None);
        }
        Goal::Icon => {
            row(ui, "Files", |ui| chips(ui, &mut c.icons, &[(Icons::Everything, "All in a ZIP"), (Icons::Windows, "ICO"), (Icons::Mac, "ICNS")]));
            ground(ui, c, &palette);
            common(ui, c, facts, None);
        }
        Goal::Game => game(ui, c, facts, &palette),
        Goal::Film => {
            wave::controls(ui, &mut c.weather, &mut s.skies, &palette);
            wave::film_controls(ui, &mut c.film);
        }
        Goal::Stickers => {
            row(ui, "Paper", |ui| chips(ui, &mut c.sticker_paper, &[(PageSize::A4, "A4"), (PageSize::A5, "A5"), (PageSize::Letter, "US Letter")]));
            slider(ui, "Size, cm", &mut c.sticker_cm, 1.5..=18.0, 5.0);
            row(ui, "Cut", |ui| chips(ui, &mut c.cut, &[(Cut::Shape, "Shape"), (Cut::Round, "Round"), (Cut::Square, "Square")]));
            row(ui, "Edge", |ui| ink_button(ui, &palette, &mut c.edge));
            ui.checkbox(&mut c.cut_line, "Lines to cut along");
            common(ui, c, facts, None);
        }
        Goal::Styles => {
            styles(app, ui);
            let s = &mut app.panels.export;
            common(ui, &mut s.choices, &Study { has_light: false, ..s.facts.clone() }, None);
        }
        Goal::Blazon | Goal::Design => {}
    }
    let s = &app.panels.export;
    if !matches!(s.choices.goal, Goal::Blazon | Goal::Design) {
        artists(app, ui);
    }
}

fn pixels(ui: &mut Ui, label: &str, v: &mut u32) {
    row(ui, label, |ui| {
        chips(ui, v, &[(1024, "1024"), (2048, "2048"), (4096, "4096")]);
        ui.add(egui::DragValue::new(v).range(16..=8192).speed(8.0).suffix(" px")).on_hover_text("Drag, or click to type");
    });
}

/// What is behind the design.
fn backdrop(ui: &mut Ui, c: &mut Choices, facts: &Study, palette: &Palette) {
    // Without a background of its own, "as designed" is the same as see-through. The choice stays as
    // it is: the facts may not be known yet, and the design may get a background later.
    let clear = c.backdrop == Backdrop::Clear || (!facts.has_background && c.backdrop == Backdrop::AsDesigned);
    row(ui, "Background", |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if facts.has_background {
            chips(ui, &mut c.backdrop, &[(Backdrop::AsDesigned, "As it is")]);
        }
        let (name, tip) = if c.is_solid() { ("White", "The colour of the paper") } else { ("See-through", "Transparent") };
        if ui.add(egui::Button::new(name).selected(clear)).on_hover_text(tip).clicked() && !clear {
            c.backdrop = Backdrop::Clear;
        }
        let mut on = matches!(c.backdrop, Backdrop::Color(_));
        if ui.add(egui::Button::new("Colour").selected(on)).clicked() && !on {
            c.backdrop = Backdrop::Color(Ink::from("azure"));
            on = true;
        }
        if let (true, Backdrop::Color(i)) = (on, &mut c.backdrop) {
            ink_button(ui, palette, i);
        }
    });
}

/// Colour behind pictures that have to be filled to the edge.
fn ground(ui: &mut Ui, c: &mut Choices, palette: &Palette) {
    row(ui, "Behind it", |ui| {
        let mut on = c.ground.is_some();
        ui.spacing_mut().item_spacing.x = 4.0;
        if ui.add(egui::Button::new("Colour").selected(on)).clicked() && !on {
            c.ground = Some("argent".into());
            on = true;
        }
        if let Some(i) = c.ground.as_mut().filter(|_| on) {
            ink_button(ui, palette, i);
        }
        if ui.add(egui::Button::new("See-through").selected(c.ground.is_none())).clicked() {
            c.ground = None;
        }
    });
}

/// Margin and parts that can be left out, as far as the design has them. `margin`: that of the
/// design, where it can be changed.
fn common(ui: &mut Ui, c: &mut Choices, facts: &Study, margin: Option<f64>) {
    if let Some(home) = margin {
        let mut m = c.margin.unwrap_or(home);
        if slider(ui, "Margin, %", &mut m, 0.0..=home.max(40.0), home) {
            // The usual one goes on following the design.
            c.margin = Some(m).filter(|m| (m - home).abs() > 1e-6);
        }
    }
    // Some frames belong to a style and go with its light.
    let framed = if c.light { facts.has_frame } else { facts.has_flat_frame };
    let parts = [
        (facts.has_externals, &mut c.externals, "Helm, supporters and motto", "Everything around the shield (the achievement)"),
        (framed, &mut c.frame, "Frame", "The border along the edge"),
        (facts.has_light, &mut c.light, "Light and texture", "Without them: plain, flat colours"),
    ];
    for (there, on, name, tip) in parts {
        if there {
            ui.checkbox(on, name).on_hover_text(tip);
        }
    }
}

fn print(ui: &mut Ui, c: &mut Choices, facts: &Study, palette: &Palette) {
    let papers = [
        (PageSize::A5, "A5", Some((148.0, 210.0))),
        (PageSize::A4, "A4", Some((210.0, 297.0))),
        (PageSize::A3, "A3", Some((297.0, 420.0))),
        (PageSize::Letter, "Letter", Some((215.9, 279.4))),
        (PageSize::Design, "Exact", None),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (page, name, mm) in papers {
            if paper_tile(ui, name, mm, 67.0, c.paper == page).clicked() {
                c.paper = page;
            }
        }
    });
    if c.exact_size() {
        row(ui, "File", |ui| chips(ui, &mut c.print_as, &[(Format::Pdf, "PDF"), (Format::Png, "PNG"), (Format::Jpeg, "JPEG")]));
        slider(ui, "Width, cm", &mut c.width_cm, 1.0..=60.0, 12.0);
    } else {
        slider(ui, "Edge, mm", &mut c.paper_margin, 0.0..=80.0, 15.0);
    }
    let pdf = !c.exact_size() || c.print_as == Format::Pdf;
    if pdf && !(c.light && facts.has_light) {
        ui.weak("Sharp at any size.");
    } else {
        row(ui, "Sharpness", |ui| chips(ui, &mut c.dpi, &[(150, "150"), (300, "300"), (600, "600 dpi")]));
    }
    backdrop(ui, c, facts, palette);
    common(ui, c, facts, None);
}

fn game(ui: &mut Ui, c: &mut Choices, facts: &Study, palette: &Palette) {
    row(ui, "Kind", |ui| chips(ui, &mut c.game, &[(Game::Smooth, "Smooth"), (Game::Pixels, "Pixel art"), (Game::Banner, "Block banner")]));
    let mut colors = c.colors as f64;
    match c.game {
        Game::Smooth => {
            row(ui, "Longer side", |ui| chips(ui, &mut c.game_pixels, &[(64, "64"), (128, "128"), (256, "256"), (512, "512"), (1024, "1024")]));
        }
        Game::Pixels => {
            row(ui, "Pixels", |ui| chips(ui, &mut c.columns, &[(16, "16"), (24, "24"), (32, "32"), (48, "48"), (64, "64"), (96, "96")]));
        }
        Game::Banner => {
            ui.weak("20 × 40 pixels, the size of a banner in games made of blocks.");
            ui.checkbox(&mut c.crop, "Crop to fill the banner").on_hover_text("Cuts off what is too wide instead of leaving empty ground");
            if !(c.crop && facts.is_rectangle) {
                row(ui, "Ground", |ui| {
                    let mut ink = c.ground.unwrap_or("argent".into());
                    if ink_button(ui, palette, &mut ink) {
                        c.ground = Some(ink);
                    }
                });
            }
        }
    }
    if c.game != Game::Smooth {
        slider(ui, "Colours", &mut colors, 2.0..=48.0, 16.0);
        c.colors = colors.round() as u32;
        ui.checkbox(&mut c.enlarge, "Enlarge the pixels").on_hover_text("Each pixel becomes a block, so that the picture stays crisp on a screen. Untick for the bare pixels.");
    }
    if c.game != Game::Banner {
        common(ui, c, facts, None);
    }
}

fn styles(app: &mut App, ui: &mut Ui) {
    let s = &mut app.panels.export;
    let c = &mut s.choices;
    row(ui, "As", |ui| chips(ui, &mut c.one_sheet, &[(false, "Single pictures (ZIP)"), (true, "One sheet")]));
    if !c.one_sheet {
        pixels(ui, "Longer side", &mut c.pixels);
    }
    ui.horizontal(|ui| {
        ui.add(search_field(&mut s.search, "Search").desired_width(190.0));
        if ui.button("All").clicked() {
            c.styles = style::ALL.iter().map(|i| i.id.to_string()).collect();
        }
        if ui.button("None").clicked() {
            c.styles.clear();
        }
    });
    let query = s.search.clone();
    let hits: Vec<_> = style::ALL.iter().filter(|i| matches(&query, &[i.name, i.group])).collect();
    if hits.is_empty() {
        ui.weak("No style has that name.");
    }
    let size = 66.0;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        for line in hits.chunks(5) {
            ui.horizontal(|ui| {
                for info in line {
                    let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                    let tex = seen.then(|| small(app, Some(info.id))).flatten();
                    let list = &mut app.panels.export.choices.styles;
                    let at = list.iter().position(|s| s == info.id);
                    let r = tile(ui, tex.as_ref(), info.name, size, at.is_some());
                    if at.is_some() {
                        let c = r.rect.left_top() + vec2(12.0, 12.0);
                        ui.painter().circle_filled(c, 8.0, tones(ui).accent);
                        ui.painter().text(c, Align2::CENTER_CENTER, icons::CHECK, theme::icon(11.0), tones(ui).on_accent);
                    }
                    if r.clicked() {
                        match at {
                            Some(i) => { list.remove(i); }
                            None => list.push(info.id.into()),
                        }
                    }
                }
            });
        }
    });
}

/// Asks to name the artists.
fn artists(app: &mut App, ui: &mut Ui) {
    let facts = &app.panels.export.facts;
    let Some(text) = facts.credits.clone() else { return };
    let t = tones(ui);
    ui.add_space(8.0);
    let mut save = false;
    Frame::new().fill(t.sunken).corner_radius(8.0).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label("Please name the artists when you publish this.");
        if !facts.share_alike.is_empty() {
            ui.weak(format!("Share it on the same terms as {}.", facts.share_alike.join(", ")));
        }
        let zipped = app.panels.export.choices.format() == "zip";
        if zipped {
            ui.weak("The ZIP contains a list of the artists.");
        } else {
            save = ui.button("Save the list of artists…").on_hover_text(&text).clicked();
        }
    });
    if save {
        let name = crate::platform::file_name(&format!("{} - credits", app.studio.doc.name), "txt");
        app.files.save(name, text.into_bytes(), false);
    }
}

// ---- Right: doing it ----

fn footer(app: &mut App, ui: &mut Ui, src: &Arc<Source>) {
    let s = &mut app.panels.export;
    if let Some(p) = s.work.as_ref().map(|t| t.progress()) {
        ui.horizontal_centered(|ui| {
            ui.add(egui::ProgressBar::new(p.max(0.04)).desired_width(ui.available_width() - 90.0).animate(true).text(if p > 0.0 { format!("{:.0} %", p * 100.0) } else { "Drawing…".into() }));
            if ui.add(egui::Button::new("Cancel").min_size(vec2(0.0, 32.0))).clicked() {
                s.work = None;
            }
        });
        return;
    }
    let objection = s.choices.objection(&s.facts);
    let ready = s.facts.ratio > 0.0 && objection.is_none();
    let goal = s.choices.goal;
    let (mut save, mut copy) = (false, false);
    ui.horizontal_centered(|ui| {
        ui.add_enabled_ui(ready, |ui| {
            save = primary(ui, format!("{}  Save {}…", icons::DOWNLOAD_SIMPLE, kind(&s.choices))).clicked();
            if goal == Goal::Blazon || plan::can_copy(&s.choices) {
                let what = if goal == Goal::Blazon { "Copy text" } else { "Copy picture" };
                let b = egui::Button::new(format!("{}  {what}", icons::COPY)).min_size(vec2(0.0, 32.0));
                copy = ui.add(b).on_hover_text("To paste it elsewhere").clicked();
            }
        });
        // An empty blazon is explained where it would be.
        if let Some(o) = objection.filter(|_| goal != Goal::Blazon) {
            ui.add(egui::Label::new(RichText::new(o).color(ui.visuals().warn_fg_color)).wrap());
        }
    });
    let order = Order { src: src.clone(), choices: s.choices.clone(), study: s.facts.clone() };
    match (save, copy, goal) {
        // The same as File, Save, so that the design counts as saved.
        (true, _, Goal::Design) => app.save(),
        (true, ..) => {
            let name = order.choices.file_name(&src.doc);
            s.work = Some(Work::File(name, Task::send(ui.ctx(), errands::Make(order))));
        }
        (_, true, Goal::Blazon) => {
            ui.ctx().copy_text(order.study.blazon);
            app.say(ui.ctx(), "Blazon copied");
        }
        (_, true, _) => s.work = Some(Work::Picture(Task::send(ui.ctx(), errands::Copy(order)))),
        _ => {}
    }
}

/// Kind of file in words that people use.
fn kind(c: &Choices) -> String {
    match c.goal {
        Goal::Blazon => "text".into(),
        Goal::Design => "design".into(),
        _ => c.format().to_uppercase(),
    }
}

fn receive(app: &mut App, ctx: &egui::Context) {
    enum Product {
        File(String, Vec<u8>),
        Picture(Option<Image>),
    }
    let result = match &app.panels.export.work {
        Some(Work::File(name, t)) => t.poll().map(|r| r.map(|data| Product::File(name.clone(), data))),
        Some(Work::Picture(t)) => t.poll().map(|r| r.map(Product::Picture)),
        None => None,
    };
    let Some(result) = result else { return };
    app.panels.export.work = None;
    match result {
        Ok(Product::File(name, data)) => app.files.save(name, data, false),
        Ok(Product::Picture(Some(img))) => {
            ctx.copy_image(ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.rgba));
            app.say(ctx, "Picture copied");
        }
        Ok(Product::Picture(None)) => app.complain(ctx, "This cannot be copied as a picture; save it instead."),
        Err(e) => app.complain(ctx, format!("The file could not be made: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The facts about a design arrive after the first frame, and until then it seems to have no
    /// background.
    #[test]
    fn the_background_stays_chosen_until_the_facts_are_known() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut c = Choices::default();
        for has_background in [false, true, false] {
            let facts = Study { has_background, ..Default::default() };
            ctx.run_ui(Default::default(), |ui| backdrop(ui, &mut c, &facts, &Palette::default())).drop_without_applying_deltas();
            assert!(c.backdrop == Backdrop::AsDesigned);
        }
    }

    #[test]
    fn pictures_fit_without_overlap() {
        let room = Rect::from_min_size(pos2(10.0, 20.0), vec2(700.0, 500.0));
        let sizes = [vec2(1024.0, 1024.0), vec2(1080.0, 1080.0), vec2(1200.0, 630.0), vec2(1500.0, 500.0)];
        for n in 1..=4 {
            let list = arrange(&sizes[..n], room, false, CAPTION);
            assert_eq!(list.len(), n);
            for (i, a) in list.iter().enumerate() {
                assert!(room.expand(1.0).contains_rect(*a), "{n}: {a:?}");
                assert!((a.aspect_ratio() - sizes[i].x / sizes[i].y).abs() < 0.01);
                assert!(list[..i].iter().all(|b| !a.intersects(*b)));
            }
        }
        let icons: Vec<_> = [256.0, 64.0, 16.0].map(|s| vec2(s, s)).to_vec();
        let list = arrange(&icons, room, true, CAPTION);
        assert_eq!(list[0].width(), 256.0);
        assert_eq!(list[0].max.y, list[2].max.y);
    }
}
