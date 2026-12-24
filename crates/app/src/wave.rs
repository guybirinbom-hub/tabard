//! The design in the wind: a live view, its settings, and films of it.

use crate::errand::{Errand, Facts, Freight};
use crate::platform::file_name;
use crate::task::{Latest, Progress, Task};
use crate::theme::tones;
use crate::widgets::{self, row, slider};
use crate::{app::App, icons};
use eframe::egui::{
    self, epaint::Vertex, pos2, vec2, Color32, ColorImage, Mesh, Pos2, Rect, Sense, Stroke, TextureHandle,
    TextureOptions, Ui, Vec2,
};
use serde::{Deserialize, Serialize};
use tabard_core::{Document, Ink, Palette};
use tabard_raster::wind::{self, Cloth, Film, Mount, Scene, Sky, Stage};
use tabard_raster::{to_gif, Image, Look, WaveOptions};

/// Everything that decides how the film looks, apart from the design.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Weather {
    pub mount: Mount,
    pub sky: Sky,
    /// 0..1.
    pub wind: f64,
    pub waves: f64,
    /// Loops per second.
    pub speed: f64,
    /// Behind the flag when the sky is plain; `None` = transparent.
    pub paper: Option<Ink>,
}

impl Default for Weather {
    fn default() -> Self {
        Weather { mount: Mount::Pole, sky: Sky::Day, wind: 0.85, waves: 1.0, speed: 0.5, paper: Some("celeste".into()) }
    }
}

impl Weather {
    pub fn scene(&self, palette: &Palette) -> Scene {
        let c = self.paper.map(|i| palette.resolve(i));
        let wave = WaveOptions {
            wind: self.wind as f32,
            amplitude: self.waves as f32,
            transparent: self.paper.is_none(),
            background: c.map_or([255; 3], |c| [c.0, c.1, c.2]),
            ..Default::default()
        };
        Scene { mount: self.mount, sky: self.sky, wave }
    }
}

/// Picture of the design that is laid on the cloth, which has folds of its own.
fn for_cloth(doc: &Document, long_side: u32) -> Result<Image, String> {
    Look { flat: true, ..Look::cut_out() }.draw(doc, long_side)
}

/// Turns a design into cloth for the live view.
#[derive(Serialize, Deserialize)]
pub struct Weave {
    doc: Document,
    mount: Mount,
}

impl Errand for Weave {
    const NAME: &'static str = "wind: weave";
    type Result = (Facts<Mount>, Cloth);

    fn run(self, _: &Progress) -> Result<Self::Result, String> {
        Ok((Facts(self.mount), wind::cloth_picture(&for_cloth(&self.doc, 1300)?, self.mount, 900)?))
    }
}

/// Paints the scenery of the live view.
#[derive(Serialize, Deserialize)]
pub struct SetStage {
    scene: Scene,
    /// Proportions of the cloth.
    aspect: f32,
    size: (u32, u32),
}

impl Errand for SetStage {
    const NAME: &'static str = "wind: stage";
    type Result = (Facts<Backdrop>, Stage);

    fn run(self, _: &Progress) -> Result<Self::Result, String> {
        let (w, h) = self.size;
        Ok((Facts((self.scene.mount, self.scene.sky, self.aspect)), wind::stage(&self.scene, self.aspect, w, h)))
    }
}

/// Paints a tile for every sky.
#[derive(Serialize, Deserialize)]
pub struct PaintSkies;

impl Errand for PaintSkies {
    const NAME: &'static str = "wind: skies";
    type Result = Vec<Image>;

    fn run(self, _: &Progress) -> Result<Vec<Image>, String> {
        let plain = WaveOptions { transparent: false, ..Default::default() };
        let one = |sky| wind::stage(&Scene { sky, wave: plain.clone(), ..Default::default() }, 1.4, 150, 120).back;
        Ok(Sky::ALL.iter().map(|s| one(s.0)).collect())
    }
}

/// Makes a film.
#[derive(Serialize, Deserialize)]
pub struct Record {
    doc: Document,
    weather: Weather,
    options: FilmOptions,
}

impl Errand for Record {
    const NAME: &'static str = "wind: record";
    type Result = Vec<u8>;

    fn run(self, p: &Progress) -> Result<Vec<u8>, String> {
        film(&self.doc, &self.weather, &self.options, p)
    }
}

impl Freight for Cloth {
    fn load(self, out: &mut Vec<u8>) {
        (Facts(self.aspect), self.image).load(out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        let (Facts(aspect), image) = Freight::unload(from)?;
        Some(Cloth { image, aspect })
    }
}

impl Freight for Stage {
    fn load(self, out: &mut Vec<u8>) {
        (Facts((self.origin, self.height)), (self.back, self.front)).load(out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        let (Facts((origin, height)), (back, front)) = Freight::unload(from)?;
        Some(Stage { back, front, origin, height })
    }
}

pub fn texture(ctx: &egui::Context, name: &str, img: &Image, options: TextureOptions) -> TextureHandle {
    let size = [img.width as usize, img.height as usize];
    ctx.load_texture(name, ColorImage::from_rgba_unmultiplied(size, &img.rgba), options)
}

struct Scenery {
    sky: Sky,
    back: TextureHandle,
    front: Option<TextureHandle>,
    origin: (f32, f32),
    height: f32,
    size: (f32, f32),
}

/// The cloth as a texture with a clear rim, which gives it smooth edges.
struct Sheet {
    texture: TextureHandle,
    mount: Mount,
    aspect: f32,
    /// Width of the rim as a fraction of the cloth.
    rim: Vec2,
}

impl Sheet {
    fn new(ctx: &egui::Context, mount: Mount, c: &Cloth) -> Sheet {
        const RIM: u32 = 8;
        let mut img = Image::new(c.image.width + 2 * RIM, c.image.height + 2 * RIM, [0; 4]);
        img.draw(&c.image, RIM as i64, RIM as i64);
        let options = TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
        let rim = vec2(RIM as f32 / c.image.width as f32, RIM as f32 / c.image.height as f32);
        Sheet { texture: texture(ctx, "cloth", &img, options), mount, aspect: c.aspect, rim }
    }

    /// Hangs in the same place.
    fn fits(&self, mount: Mount, aspect: f32) -> bool {
        self.mount == mount && self.aspect == aspect
    }
}

/// What scenery was made for: mount, sky and proportions of the cloth.
type Backdrop = (Mount, Sky, f32);

/// Live view of a flag. Several can be on screen, each with its own size.
#[derive(Default)]
pub struct Live {
    cloth: Latest<(Document, Mount), (Facts<Mount>, Cloth)>,
    sheet: Option<Sheet>,
    /// Waits for scenery that has room for it.
    next: Option<Sheet>,
    stage: Latest<(Scene, f32, (u32, u32)), (Facts<Backdrop>, Stage)>,
    scenery: Option<Scenery>,
    /// Position in the loop.
    clock: f64,
    pub paused: bool,
    begun: bool,
    pub error: Option<String>,
}

const COLUMNS: usize = 72;
const ROWS: usize = 36;

impl Live {
    /// Fills `rect` with the waving design.
    pub fn show(&mut self, ui: &Ui, rect: Rect, doc: &Document, w: &Weather) {
        let ctx = ui.ctx();
        // Whoever wants the interface still sets the flag in motion on purpose.
        if !std::mem::replace(&mut self.begun, true) && ui.style().animation_time == 0.0 {
            self.paused = true;
        }
        let scene = w.scene(&doc.palette);
        self.prepare(ctx, rect, doc, &scene);
        let p = ui.painter_at(rect);
        if !self.paused {
            let dt = ctx.input(|i| i.stable_dt).min(0.1) as f64;
            self.clock = (self.clock + dt * w.speed).fract();
            ctx.request_repaint();
        }
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        if scene.sky == Sky::Plain && scene.wave.transparent {
            let t = tones(ui);
            crate::canvas::checkerboard(&p, rect, t.sunken, t.panel);
        }
        let Some(s) = &self.scenery else {
            p.text(rect.center(), egui::Align2::CENTER_CENTER, "Raising the flag…", egui::FontId::proportional(16.0), tones(ui).weak);
            return;
        };
        p.image(s.back.id(), rect, whole, Color32::WHITE);
        // Gusts, for the live view only: a film has to close its loop.
        let time = ctx.input(|i| i.time) as f32;
        let gust = if self.paused { 0.0 } else { (time * 0.53).sin() * 0.6 + (time * 0.91 + 1.0).sin() * 0.4 };
        let mut wave = scene.wave.clone();
        wave.amplitude *= 1.0 + 0.16 * gust;
        wave.wind = (wave.wind + 0.04 * gust).clamp(0.0, 1.0);
        if let Some(sheet) = &self.sheet {
            wave.aspect = sheet.aspect;
            let k = vec2(rect.width() / s.size.0, rect.height() / s.size.1);
            let corner = rect.min + vec2(s.origin.0, s.origin.1) * k;
            for mesh in cloth_mesh(&sheet.texture, sheet.rim, sheet.mount, &wave, self.clock as f32, s.sky, corner, k * s.height) {
                p.add(mesh);
            }
        }
        if let Some(f) = &s.front {
            p.image(f.id(), rect, whole, Color32::WHITE);
        }
        if s.sky == Sky::Storm {
            for (x0, y0, x1, y1, a) in wind::rain(self.clock as f32, rect.width() / rect.height(), scene.wave.wind) {
                let at = |x: f32, y: f32| rect.min + vec2(x, y) * rect.height();
                p.line_segment([at(x0, y0), at(x1, y1)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(207, 216, 220, (a * 255.0) as u8)));
            }
        }
    }

    /// Takes up a new cloth: at once where the last one hung, or as soon as there is scenery for it.
    fn hang(&mut self, new: Sheet) {
        if self.sheet.as_ref().is_some_and(|s| s.fits(new.mount, new.aspect)) {
            // One that still waits belongs to an earlier choice.
            (self.sheet, self.next) = (Some(new), None);
        } else {
            self.next = Some(new);
        }
    }

    /// Cloth and scenery are drawn on a thread whenever something they depend on changes.
    fn prepare(&mut self, ctx: &egui::Context, rect: Rect, doc: &Document, scene: &Scene) {
        let mount = scene.mount;
        let made = self.cloth.update(ctx, (doc.clone(), mount), || Weave { doc: doc.clone(), mount });
        match made {
            Some(Ok((Facts(mount), c))) => {
                self.hang(Sheet::new(ctx, mount, &c));
                self.error = None;
            }
            Some(Err(e)) => self.error = Some(e),
            None => {}
        }
        let Some(sheet) = self.next.as_ref().or(self.sheet.as_ref()) else { return };
        let (mount, aspect) = (sheet.mount, sheet.aspect);
        if rect.width() < 20.0 || rect.height() < 20.0 {
            return;
        }
        let px = rect.size() * ctx.pixels_per_point();
        let k = (1700.0 / px.max_elem()).min(1.0);
        let size = ((px.x * k) as u32, (px.y * k) as u32);
        let mut still = Scene { mount, ..scene.clone() };
        // The scenery does not feel the wind.
        (still.wave.wind, still.wave.amplitude) = (0.5, 1.0);
        let stage = self.stage.update(ctx, (still.clone(), aspect, size), || SetStage { scene: still, aspect, size });
        let Some(Ok((Facts((mount, sky, aspect)), s))) = stage else { return };
        if self.next.as_ref().is_some_and(|n| n.fits(mount, aspect)) {
            self.sheet = self.next.take();
        }
        if self.sheet.as_ref().is_some_and(|n| n.fits(mount, aspect)) {
            self.scenery = Some(Scenery {
                sky,
                size: (s.back.width as f32, s.back.height as f32),
                back: texture(ctx, "sky", &s.back, TextureOptions::LINEAR),
                front: s.front.map(|f| texture(ctx, "crossbar", &f, TextureOptions::LINEAR)),
                origin: s.origin,
                height: s.height,
            });
        }
    }
}

/// The cloth as two meshes: colours darkened by shadow, then light added where it is brighter
/// than the design's own colours.
///
/// `rim`: clear border of the texture as a fraction of the cloth.
#[allow(clippy::too_many_arguments)]
pub fn cloth_mesh(tex: &TextureHandle, rim: Vec2, mount: Mount, o: &WaveOptions, t: f32, sky: Sky, corner: Pos2, scale: Vec2) -> [Mesh; 2] {
    let mut meshes = [Mesh::with_texture(tex.id()), Mesh::with_texture(tex.id())];
    let sun = sky.light();
    for y in 0..=ROWS {
        for x in 0..=COLUMNS {
            let uv = pos2(x as f32 / COLUMNS as f32, y as f32 / ROWS as f32);
            // On the cloth, slightly outside at the rim.
            let (u, v) = (uv.x * (1.0 + 2.0 * rim.x) - rim.x, uv.y * (1.0 + 2.0 * rim.y) - rim.y);
            let (dx, dy, light) = wind::ripple(mount, u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), t, o);
            let pos = corner + vec2(u * o.aspect + dx, v + dy) * scale;
            // Colours are blended as stored, that is after gamma.
            let tint = sun.map(|c| (c * light).max(0.0).powf(1.0 / 2.2));
            let shade = tint.map(|c| (c.min(1.0) * 255.0) as u8);
            let shine = tint.map(|c| ((c - 1.0).clamp(0.0, 1.0) * 255.0) as u8);
            meshes[0].vertices.push(Vertex { pos, uv, color: Color32::from_rgb(shade[0], shade[1], shade[2]) });
            // No opacity of its own: it only adds.
            meshes[1].vertices.push(Vertex { pos, uv, color: Color32::from_rgba_premultiplied(shine[0], shine[1], shine[2], 0) });
        }
    }
    let at = |x: usize, y: usize| (y * (COLUMNS + 1) + x) as u32;
    for m in &mut meshes {
        for y in 0..ROWS {
            for x in 0..COLUMNS {
                m.add_triangle(at(x, y), at(x + 1, y), at(x, y + 1));
                m.add_triangle(at(x + 1, y), at(x + 1, y + 1), at(x, y + 1));
            }
        }
    }
    meshes
}

// ---- Settings ----

/// Small pictures of the skies, the same for every design.
#[derive(Default)]
pub struct SkyTiles {
    work: Latest<(), Vec<Image>>,
    ready: Vec<TextureHandle>,
}

impl SkyTiles {
    fn get(&mut self, ctx: &egui::Context) -> &[TextureHandle] {
        if let Some(Ok(list)) = self.work.update(ctx, (), || PaintSkies) {
            self.ready = list.iter().map(|i| texture(ctx, "sky tile", i, TextureOptions::LINEAR)).collect();
        }
        &self.ready
    }
}

/// Controls for mount, sky and wind.
pub fn controls(ui: &mut Ui, w: &mut Weather, tiles: &mut SkyTiles, palette: &Palette) {
    let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
    ui.horizontal(|ui| {
        for (mount, name) in Mount::ALL {
            let b = egui::Button::new(name).selected(w.mount == mount).min_size(vec2(half, 30.0));
            if ui.add(b).clicked() {
                w.mount = mount;
            }
        }
    });
    ui.add_space(4.0);
    let pictures = tiles.get(ui.ctx()).to_vec();
    let size = (ui.available_width() - 4.0 * 5.0) / 5.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (i, (sky, name)) in Sky::ALL.into_iter().enumerate() {
            if wide_tile(ui, pictures.get(i), name, size, w.sky == sky).clicked() {
                w.sky = sky;
            }
        }
    });
    ui.add_space(4.0);
    if w.sky == Sky::Plain {
        row(ui, "Behind it", |ui| {
            let mut on = w.paper.is_some();
            if ui.checkbox(&mut on, "").on_hover_text("Untick for a transparent picture").changed() {
                w.paper = on.then(|| "celeste".into());
            }
            match &mut w.paper {
                Some(i) => { widgets::ink_button(ui, palette, i); }
                None => { ui.weak("Transparent"); }
            }
        });
    }
    slider(ui, "Wind", &mut w.wind, 0.2..=1.0, 0.85);
    slider(ui, "Waves", &mut w.waves, 0.1..=1.8, 1.0);
    slider(ui, "Speed", &mut w.speed, 0.1..=1.2, 0.5);
}

/// Clickable landscape picture with a caption.
pub fn wide_tile(ui: &mut Ui, tex: Option<&TextureHandle>, name: &str, width: f32, selected: bool) -> egui::Response {
    let t = tones(ui);
    let height = width * 0.8;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height + 18.0), Sense::click());
    let pic = Rect::from_min_size(rect.min, vec2(width, height));
    let p = ui.painter();
    p.rect_filled(pic, 6.0, t.sunken);
    if let Some(tex) = tex {
        egui::Image::new(tex).corner_radius(6.0).paint_at(ui, pic);
    }
    let line = if selected { Stroke::new(2.5, t.accent) } else if resp.hovered() { Stroke::new(1.0, t.text) } else { Stroke::NONE };
    p.rect_stroke(pic, 6.0, line, egui::StrokeKind::Inside);
    p.text(pic.center_bottom() + vec2(0.0, 9.0), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(12.5), if selected { t.text } else { t.weak });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    resp
}

// ---- Films ----

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct FilmOptions {
    pub width: u32,
    pub fps: u32,
}

impl Default for FilmOptions {
    fn default() -> Self {
        FilmOptions { width: 480, fps: 20 }
    }
}

/// More would take very long and make huge files.
const MOST_FRAMES: u32 = 200;

impl FilmOptions {
    pub const WIDTHS: [u32; 4] = [320, 480, 720, 1080];

    pub fn frames(&self, w: &Weather) -> u32 {
        ((self.fps as f64 / w.speed.clamp(0.1, 3.0)).round() as u32).clamp(4, MOST_FRAMES)
    }

    /// Frames per second. Fewer than asked for where a slow loop would need too many.
    fn pace(&self, w: &Weather) -> f64 {
        (self.fps as f64).min(MOST_FRAMES as f64 * w.speed.clamp(0.1, 3.0))
    }

    pub fn height(&self, mount: Mount) -> u32 {
        match mount {
            Mount::Pole => self.width * 3 / 4,
            Mount::Crossbar => self.width * 6 / 5,
        }
    }
}

/// One loop as a GIF.
pub fn film(doc: &Document, w: &Weather, o: &FilmOptions, progress: &Progress) -> Result<Vec<u8>, String> {
    let art = for_cloth(doc, (o.width * 2).clamp(400, 1600))?;
    let film = Film::new(&art, &w.scene(&doc.palette), o.width, o.height(w.mount))?;
    let n = o.frames(w);
    let mut frames = Vec::with_capacity(n as usize);
    for i in 0..n {
        progress.set(0.85 * i as f32 / n as f32)?;
        frames.push(film.frame(i as f32 / n as f32));
    }
    progress.set(0.88)?;
    to_gif(&frames, o.pace(w) as f32)
}

pub fn film_controls(ui: &mut Ui, o: &mut FilmOptions) {
    row(ui, "Width", |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for w in FilmOptions::WIDTHS {
            if ui.add(egui::Button::new(w.to_string()).selected(o.width == w)).clicked() {
                o.width = w;
            }
        }
    });
    row(ui, "Motion", |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (fps, name) in [(12, "Light"), (20, "Good"), (33, "Smooth")] {
            if ui.add(egui::Button::new(name).selected(o.fps == fps)).clicked() {
                o.fps = fps;
            }
        }
    });
}

// ---- The view ----

#[derive(Default)]
pub struct State {
    pub weather: Weather,
    pub live: Live,
    pub tiles: SkyTiles,
    film: FilmOptions,
    /// With the name of its file: another design may be open when it is done.
    pub recording: Option<(String, Task<Vec<u8>>)>,
}

/// Hands a finished film over to be saved.
pub fn receive(app: &mut App, ctx: &egui::Context) {
    let s = &mut app.in_use.wind;
    let Some(result) = s.recording.as_ref().and_then(|(_, t)| t.poll()) else { return };
    let Some((name, _)) = s.recording.take() else { return };
    match result {
        Ok(gif) => app.files.save(name, gif, false),
        Err(e) => app.complain(ctx, format!("The film could not be made: {e}")),
    }
}

/// Settings beside the live view.
pub fn side(app: &mut App, ui: &mut Ui) {
    widgets::heading(ui, "Weather");
    let doc = app.studio.doc.clone();
    let s = &mut app.in_use.wind;
    controls(ui, &mut s.weather, &mut s.tiles, &doc.palette);
    ui.add_space(6.0);
    widgets::heading(ui, "Record a film");
    ui.weak("An endless GIF of one loop, for forums, chats and web pages.");
    film_controls(ui, &mut s.film);
    ui.weak(format!("{} × {} pixels, {:.1} seconds", s.film.width, s.film.height(s.weather.mount), 1.0 / s.weather.speed));
    ui.add_space(4.0);
    if let Some((_, task)) = &s.recording {
        let progress = task.progress();
        ui.add(egui::ProgressBar::new(progress).text(if progress < 0.86 { "Filming…" } else { "Mixing colours…" }));
        if ui.button("Cancel").clicked() {
            s.recording = None;
        }
    } else if widgets::primary(ui, format!("{}  Record GIF…", icons::FILM_STRIP)).clicked() {
        let (weather, options) = (s.weather.clone(), s.film.clone());
        s.recording = Some((file_name(&doc.name, "gif"), Task::send(ui.ctx(), Record { doc, weather, options })));
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let resp = ui.allocate_rect(rect, Sense::click());
    let s = &mut app.in_use.wind;
    s.live.show(ui, rect, &app.studio.doc, &s.weather);
    if resp.clicked() {
        s.live.paused = !s.live.paused;
    }
    if let Some(e) = &s.live.error {
        crate::mockups::sorry(ui, rect, e);
    }
    if s.live.paused {
        let c = rect.center_bottom() - vec2(0.0, 34.0);
        ui.painter().rect_filled(Rect::from_center_size(c, vec2(210.0, 32.0)), 16.0, Color32::from_black_alpha(150));
        ui.painter().text(c, egui::Align2::CENTER_CENTER, format!("{}  Click to let it fly", icons::PLAY), egui::FontId::proportional(15.0), Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errand::by_post;

    #[test]
    fn wind_works_by_post() {
        let doc = Document::flag("x", 1.5, tabard_core::Coat::plain("gules"));
        let (mount, cloth) = by_post(Weave { doc: doc.clone(), mount: Mount::Crossbar }).unwrap();
        assert!(mount.0 == Mount::Crossbar && cloth.image.width > 0);
        let stage = SetStage { scene: Weather::default().scene(&doc.palette), aspect: cloth.aspect, size: (90, 60) };
        let (_, stage) = by_post(stage).unwrap();
        assert_eq!((stage.back.width, stage.back.height), (90, 60));
        assert_eq!(by_post(PaintSkies).unwrap().len(), Sky::ALL.len());
        let options = FilmOptions { width: 64, fps: 4 };
        assert!(by_post(Record { doc, weather: Weather::default(), options }).unwrap().starts_with(b"GIF89a"));
    }

    #[test]
    fn films_last_as_long_as_one_loop() {
        for (fps, speed) in [(33, 0.1), (33, 0.15), (20, 0.1), (33, 0.5), (12, 1.2)] {
            let (o, w) = (FilmOptions { width: 64, fps }, Weather { speed, ..Default::default() });
            let seconds = o.frames(&w) as f64 / o.pace(&w);
            assert!((seconds - 1.0 / speed).abs() < 0.03, "{fps} a second at speed {speed}: {seconds}");
        }
    }

    #[test]
    fn a_cloth_that_waits_gives_way_to_a_later_choice() {
        let ctx = egui::Context::default();
        let sheet = |mount| Sheet::new(&ctx, mount, &Cloth { image: Image::new(8, 8, [255; 4]), aspect: 1.5 });
        let mut live = Live { sheet: Some(sheet(Mount::Pole)), ..Default::default() };
        live.hang(sheet(Mount::Crossbar));
        assert!(live.next.is_some());
        live.hang(sheet(Mount::Pole));
        assert!(live.next.is_none() && live.sheet.is_some_and(|s| s.mount == Mount::Pole));
    }
}
