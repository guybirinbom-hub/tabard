//! Bringing in the user's own artwork: SVG files as they are, pictures by tracing them.

use super::charges::{art_key, paint_picture};
use crate::app::App;
use crate::errand::{Errand, Facts};
use crate::library::{self, Livery};
use crate::task::{Progress, Task};
use crate::theme::{self, tones};
use crate::wave::texture;
use crate::widgets::{color, dialog_width, heading, ink_button, primary, slider};
use crate::icons;
use eframe::egui::{self, vec2, Rect, RichText, Sense, TextureHandle, TextureOptions, Ui};
use serde::{Deserialize, Serialize};
use tabard_core::trace::{Options, Scan, Subject, MAX_COLORS};
use tabard_core::{import, trace, Arrangement, CustomArt, Ink, Rgb, Tint};
use tabard_raster::Image;

pub struct Dialog {
    source: Source,
    name: String,
    credit: String,
    /// The result so far; its tints are edited in place.
    art: Option<CustomArt>,
    /// The one before settings that left nothing, for the choices made for it.
    last: Option<CustomArt>,
    colors: Vec<(Rgb, f64)>,
    error: Option<String>,
    /// Something in the file that cannot be brought in.
    skipped: bool,
    /// Also store it for other designs.
    keep: bool,
}

enum Source {
    Svg,
    Opening(Task<<Read as Errand>::Result>),
    Picture(Box<Tracing>),
}

struct Tracing {
    scan: Scan,
    /// How many colours it has, up to the most that can be told apart.
    found: u32,
    options: Options,
    original: TextureHandle,
    /// Settings of the last request, and the request while it runs.
    asked: Options,
    work: Option<Task<Facts<CustomArt>>>,
}

/// Reads a picture, which travels as text, wrapped in an SVG.
#[derive(Serialize, Deserialize)]
pub struct Read {
    svg: String,
}

impl Errand for Read {
    const NAME: &'static str = "import: read";
    type Result = (Facts<Scan>, Image);

    fn run(self, _: &Progress) -> Result<Self::Result, String> {
        let img = tabard_raster::rasterize(&self.svg, 1440).map_err(|_| "This picture is damaged and cannot be read.".to_string())?;
        // A picture that could not be decoded comes out empty.
        if img.rgba.iter().skip(3).step_by(4).all(|a| *a == 0) {
            return Err("This picture is empty, or in a format that cannot be read.".into());
        }
        Ok((Facts(Scan::new(img.width as usize, img.height as usize, &img.rgba)?), img))
    }
}

/// Traces a picture.
#[derive(Serialize, Deserialize)]
pub struct Trace {
    scan: Scan,
    name: String,
    options: Options,
}

impl Errand for Trace {
    const NAME: &'static str = "import: trace";
    type Result = Facts<CustomArt>;

    fn run(self, _: &Progress) -> Result<Self::Result, String> {
        self.scan.trace(&self.name, &self.options).map(Facts)
    }
}

fn is_svg(name: &str, data: &[u8]) -> bool {
    let start = String::from_utf8_lossy(&data[..data.len().min(1000)]).to_ascii_lowercase();
    name.to_lowercase().ends_with(".svg") || start.contains("<svg")
}

/// Whether a file is artwork rather than a design.
pub fn wants(name: &str, data: &[u8]) -> bool {
    let picture = [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".tif", ".tiff"].iter().any(|e| name.to_lowercase().ends_with(e));
    picture || trace::picture_size(data).is_some() || (is_svg(name, data) && !data.starts_with(b"{"))
}

pub fn open(app: &mut App, ctx: &egui::Context, file: &str, data: &[u8]) {
    let name = file.rsplit_once('.').map_or(file, |f| f.0).replace(['_', '-'], " ").trim().to_string();
    let mut d = Dialog { source: Source::Svg, name, credit: String::new(), art: None, last: None, colors: vec![], error: None, skipped: false, keep: true };
    if is_svg(file, data) {
        let art = std::str::from_utf8(data).map_err(|_| "The file is damaged: it is not valid text.".to_string());
        let read = |t| {
            let art = import::parse(t)?;
            Ok((art.skipped, import::store(&d.name, art)?))
        };
        match art.and_then(read) {
            Ok((skipped, art)) => {
                d.skipped = skipped;
                d.take(art);
            }
            Err(e) => return app.complain(ctx, format!("Could not import {file}. {e}")),
        }
    } else {
        match trace::picture_svg(data) {
            Ok(svg) => d.source = Source::Opening(Task::send(ctx, Read { svg })),
            Err(e) => return app.complain(ctx, format!("Could not open {file}. {e}")),
        }
    }
    app.panels.imports.push_back(d);
    next(app, ctx);
}

/// Shows the next picture once there is no other to decide on.
fn next(app: &mut App, ctx: &egui::Context) {
    if app.panels.import.is_none() {
        app.panels.import = app.panels.imports.pop_front();
        ctx.request_repaint();
    }
}

impl Dialog {
    /// Shows new artwork. Choices of colours stay when it is the same artwork traced differently.
    fn take(&mut self, mut art: CustomArt) {
        self.colors = import::main_colors(&art, 6);
        let guess = import::guess_tints(&self.colors);
        let traced = !matches!(self.source, Source::Svg);
        match self.art.take().or(self.last.take()) {
            Some(old) => {
                art.tintable = old.tintable;
                let same = art.tints.len() == old.tints.len();
                art.tints = if same { art.tints.iter().zip(&old.tints).map(|(n, o)| (n.0, o.1)).collect() } else { art.tints };
            }
            None => {
                // Colourful files usually want to stay as they are, simple ones to be tinctured.
                art.tintable = self.colors.len() <= if traced { 2 } else { 3 };
                if !traced {
                    art.tints = guess;
                }
            }
        }
        self.art = Some(art);
        self.error = None;
    }

    fn update(&mut self, ctx: &egui::Context) {
        match &mut self.source {
            Source::Svg => {}
            Source::Opening(work) => match work.poll() {
                None => {}
                Some(Ok((Facts(scan), image))) => {
                    let options = scan.suggest();
                    self.source = Source::Picture(Box::new(Tracing {
                        found: scan.distinct_colors(MAX_COLORS + 1),
                        scan,
                        asked: Options { colors: 0, ..options.clone() },
                        options,
                        original: texture(ctx, "import", &image, TextureOptions::LINEAR),
                        work: None,
                    }));
                    ctx.request_repaint();
                }
                Some(Err(e)) => self.error = Some(e),
            },
            Source::Picture(t) => {
                if let Some(done) = t.work.as_ref().and_then(Task::poll) {
                    t.work = None;
                    match done {
                        Ok(Facts(art)) => self.take(art),
                        Err(e) => {
                            self.error = Some(e);
                            self.last = self.art.take().or(self.last.take());
                        }
                    }
                } else if t.work.is_none() && t.asked != t.options {
                    t.asked = t.options.clone();
                    t.work = Some(Task::send(ctx, Trace { scan: t.scan.clone(), name: self.name.clone(), options: t.options.clone() }));
                }
            }
        }
    }

    /// Whether the result is there and belongs to the settings as they are now.
    fn is_ready(&self) -> bool {
        let traced = match &self.source {
            Source::Picture(t) => t.work.is_none() && t.asked == t.options,
            _ => true,
        };
        traced && self.art.is_some()
    }
}

const KEEP: &str = "Keep it under “My own” for other designs";

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut d) = app.panels.import.take() else { return };
    d.update(ctx);
    if let (Source::Opening(_), Some(e)) = (&d.source, &d.error) {
        app.complain(ctx, format!("Could not open “{}”. {e}", d.name));
        return next(app, ctx);
    }
    let livery = Livery::of(app);
    let mut done = None;
    let r = egui::Modal::new(egui::Id::unique("import")).show(ctx, |ui| {
        dialog_width(ui, 640.0);
        let phone = ui.available_width() < 600.0;
        heading(ui, if matches!(d.source, Source::Svg) { "Import artwork" } else { "Trace a picture" });
        let more = app.panels.imports.len();
        if more > 0 {
            ui.weak(format!("Still to come after this one: {more}"));
        }
        ui.add_space(4.0);
        let contents = |ui: &mut Ui| {
            ui.vertical(|ui| {
                ui.set_width(300.0);
                preview(app, ui, &d, &livery);
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                if let Source::Picture(t) = &mut d.source {
                    tracing(ui, t);
                }
                if d.skipped {
                    ui.weak("Text and pictures in the file were left out. Convert text to outlines first if you need it.");
                    ui.add_space(6.0);
                }
                if d.art.is_some() {
                    recolouring(ui, &mut d, &livery);
                }
            });
        };
        if phone {
            let room = ui.ctx().content_rect().height() - 190.0;
            egui::ScrollArea::vertical().max_height(room).show(ui, contents);
        } else {
            ui.horizontal_top(contents);
        }
        ui.separator();
        if phone {
            ui.checkbox(&mut d.keep, KEEP);
        }
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ready = d.is_ready();
                if ui.add_enabled_ui(ready, |ui| primary(ui, "Add to the design")).inner.clicked() {
                    done = Some(true);
                }
                if ui.add(egui::Button::new("Cancel").min_size(vec2(0.0, 32.0))).clicked() {
                    done = Some(false);
                }
                if !phone {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.checkbox(&mut d.keep, KEEP));
                }
            });
        });
    });
    // Not with a click beside the dialog, which would lose the settings. Escape closes an open menu or
    // colour picker first.
    let leave = r.response.ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !r.any_popup_open && !app.was_typing && !ctx.text_edit_focused();
    match done.or(leave.then_some(false)) {
        Some(true) => finish(app, ctx, d),
        Some(false) => {}
        None => app.panels.import = Some(d),
    }
    next(app, ctx);
}

fn finish(app: &mut App, ctx: &egui::Context, d: Dialog) {
    let Some(mut art) = d.art else { return };
    if !d.name.trim().is_empty() {
        art.name = d.name.trim().chars().take(80).collect();
    }
    art.credit = d.credit.trim().chars().take(300).collect();
    let kept = !d.keep || app.library.keep(&art);
    let name = art.name.clone();
    let id = library::asset(&mut app.studio.doc, &art);
    library::place_charge(app, &id, &Arrangement::default(), None);
    app.uncover();
    if kept {
        app.say(ctx, format!("Added “{name}”"));
    } else {
        app.complain(ctx, format!("Added “{name}” to this design only: there is no room for it under “My own”."));
    }
}

fn preview(app: &mut App, ui: &mut Ui, d: &Dialog, livery: &Livery) {
    let (rect, _) = ui.allocate_exact_size(vec2(300.0, 300.0), Sense::hover());
    let tex = d.art.as_ref().and_then(|a| app.thumbs.live(&format!("import:{}", art_key(a)), livery.version(), 600, || livery.charge("", Some(a))));
    paint_picture(ui, rect, tex.as_ref(), false, false);
    let t = tones(ui);
    if let Some(e) = &d.error {
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(24.0)).layout(egui::Layout::top_down(egui::Align::Center)));
        inner.add_space(80.0);
        inner.label(RichText::new(icons::WARNING).font(theme::icon(30.0)).color(t.weak));
        inner.label(e);
    } else if tex.is_none() || !d.is_ready() {
        ui.put(rect.shrink(130.0), egui::Spinner::new());
    }
    if let Source::Picture(p) = &d.source {
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
            let size = p.original.resolution_vec2();
            let draw = |ui: &Ui, r: Rect| {
                let s = size * (r.width() / size.max_elem());
                let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                ui.painter().rect_filled(r, 6.0, egui::Color32::WHITE);
                ui.painter().image(p.original.id(), Rect::from_center_size(r.center(), s), uv, egui::Color32::WHITE);
            };
            draw(ui, r);
            // The original comes back while the pointer is on its small picture, to compare.
            if resp.hovered() {
                draw(ui, rect);
            }
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.weak("Your picture. Point at it to compare.");
                if d.art.as_ref().is_some_and(|a| a.body.len() > 300_000) {
                    ui.weak("The result has very many details. More smoothness, or ignoring more specks, keeps the design quick.");
                }
            });
        });
    }
}

/// A row of choices that exclude each other, sharing the width.
pub fn choice<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str, &str)]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().button_padding.x = 4.0;
        let w = (ui.available_width() - 4.0 * (options.len() as f32 - 1.0)) / options.len() as f32;
        for (v, text, tip) in options {
            let b = egui::Button::new(*text).selected(value == v).min_size(vec2(w, 28.0));
            let r = ui.add(b);
            let r = if tip.is_empty() { r } else { r.on_hover_text(*tip) };
            if r.clicked() && value != v {
                *value = *v;
                changed = true;
            }
        }
    });
    changed
}

fn tracing(ui: &mut Ui, t: &mut Tracing) {
    let o = &mut t.options;
    ui.weak("Colours");
    // More than the picture has would change nothing.
    let ground = u32::from(o.drop_background && !t.scan.is_transparent());
    let most = t.found.saturating_sub(ground).max(2).max(o.colors).min(MAX_COLORS);
    let names = ["1", "2", "3", "4", "5", "6", "7", "8"];
    let counts: Vec<(u32, &str, &str)> = (1..=most).zip(names).map(|(n, name)| (n, name, "")).collect();
    choice(ui, &mut o.colors, &counts);
    if o.colors <= 1 {
        ui.weak("Trace");
        let subjects = [
            (Subject::Dark, "Dark parts", "Ink on paper"),
            (Subject::Light, "Light parts", "Light lines on a dark ground"),
            (Subject::Whole, "Silhouette", "Everything that is not background"),
        ];
        if choice(ui, &mut o.subject, &subjects) {
            o.threshold = t.scan.auto_threshold(o.subject);
        }
        let mut more = 1.0 - o.threshold;
        let home = 1.0 - t.scan.auto_threshold(o.subject);
        slider(ui, "How much", &mut more, 0.02..=0.98, home);
        o.threshold = 1.0 - more;
    } else {
        // A transparent picture has none.
        if !t.scan.is_transparent() {
            ui.checkbox(&mut o.drop_background, "Leave out the background");
        }
    }
    slider(ui, "Smoothness", &mut o.smooth, 0.0..=1.0, 0.35);
    slider(ui, "Ignore specks", &mut o.specks, 0.0..=1.0, 0.2);
    ui.add_space(6.0);
}

fn recolouring(ui: &mut Ui, d: &mut Dialog, livery: &Livery) {
    let Some(art) = &mut d.art else { return };
    ui.weak("Colouring");
    choice(ui, &mut art.tintable, &[
        (true, "Tinctures", "The artwork takes the colours you choose for it, like any charge"),
        (false, "As it is", "The artwork keeps its own colours"),
    ]);
    if art.tintable && art.tints.len() > 1 {
        ui.label(RichText::new("What each colour becomes:").size(13.5).color(tones(ui).weak));
        for (i, (c, tint)) in art.tints.iter_mut().enumerate() {
            ui.push_id(i, |ui| tint_row(ui, *c, tint, livery));
        }
    }
    ui.add_space(6.0);
    ui.add(egui::TextEdit::singleline(&mut d.name).hint_text("Name").desired_width(f32::INFINITY));
    ui.add(egui::TextEdit::singleline(&mut d.credit).hint_text("Artist and licence, if it is not yours").desired_width(f32::INFINITY));
}

fn tint_row(ui: &mut Ui, c: Rgb, tint: &mut Tint, livery: &Livery) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.spacing_mut().button_padding.x = 5.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
        ui.painter().rect_filled(rect, 4.0, color(c));
        ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(1.0, tones(ui).line), egui::StrokeKind::Inside);
        resp.on_hover_text(c.css());
        ui.weak(icons::CARET_RIGHT);
        let own = matches!(tint, Tint::Own(_));
        for (to, name, tip) in [
            (Tint::First, "1st", "The main colour of the charge"),
            (Tint::Second, "2nd", "The colour of details, such as claws and beaks"),
            (Tint::Third, "3rd", "The colour of further details, such as tongues"),
            (Tint::Line, "Lines", "Drawn lines: a dark shade of the main colour"),
            (Tint::Own(c), "Own", "Always the same colour"),
        ] {
            let on = if matches!(to, Tint::Own(_)) { own } else { *tint == to };
            if ui.add(egui::Button::new(name).selected(on).min_size(vec2(32.0, 24.0))).on_hover_text(tip).clicked() && !on {
                *tint = to;
            }
        }
        if let Tint::Own(rgb) = tint {
            let mut ink = Ink::Custom(*rgb);
            if ink_button(ui, &livery.palette, &mut ink) {
                *rgb = livery.palette.resolve(ink);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errand::by_post;

    fn ring() -> Vec<u8> {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200"><path d="M0 0H200V200H0Z" fill="#fff"/><path d="M20 100a80 80 0 1 0 160 0a80 80 0 1 0 -160 0Z" fill="#102040"/></svg>"##;
        tabard_raster::rasterize(svg, 200).unwrap().to_png()
    }

    #[test]
    fn a_picture_is_read_and_traced() {
        let svg = trace::picture_svg(&ring()).unwrap();
        let (Facts(scan), _) = by_post(Read { svg }).unwrap();
        let options = scan.suggest();
        assert_eq!(options.subject, Subject::Dark);
        let here = scan.trace("ring", &options).unwrap();
        let Facts(art) = by_post(Trace { scan, name: "ring".into(), options }).unwrap();
        assert_eq!(art.tints, here.tints);
        assert!(!art.body.is_empty());
        let broken = trace::picture_svg(&ring()[..60]).unwrap();
        assert!(by_post(Read { svg: broken }).is_err());
    }

    fn settle(d: &mut Dialog, ctx: &egui::Context) {
        for _ in 0..2000 {
            d.update(ctx);
            if matches!(&d.source, Source::Picture(t) if t.work.is_none() && t.asked == t.options) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("the tracing never ends");
    }

    fn change(d: &mut Dialog, f: impl FnOnce(&mut Options)) {
        let Source::Picture(t) = &mut d.source else { panic!("not a picture") };
        f(&mut t.options);
    }

    #[test]
    fn only_the_result_of_the_chosen_settings_is_ready_and_choices_outlast_an_empty_one() {
        let ctx = egui::Context::default();
        let work = Task::send(&ctx, Read { svg: trace::picture_svg(&ring()).unwrap() });
        let mut d = Dialog { source: Source::Opening(work), name: "ring".into(), credit: String::new(), art: None, last: None, colors: vec![], error: None, skipped: false, keep: true };
        settle(&mut d, &ctx);
        assert!(d.is_ready());
        let art = d.art.as_mut().unwrap();
        assert!(art.tintable);
        art.tintable = false;
        art.tints[0].1 = Tint::Third;

        change(&mut d, |o| o.smooth = 0.9);
        assert!(d.art.is_some() && !d.is_ready(), "the old result passes for the new one");
        d.update(&ctx);
        assert!(!d.is_ready());
        settle(&mut d, &ctx);
        assert!(d.is_ready());

        let mut home = 0.0;
        change(&mut d, |o| home = std::mem::replace(&mut o.threshold, 0.98));
        settle(&mut d, &ctx);
        assert!(d.error.is_some() && !d.is_ready());
        // Still nothing: what was chosen is not forgotten with the second failure.
        change(&mut d, |o| o.specks = 0.3);
        settle(&mut d, &ctx);
        assert!(d.error.is_some());
        change(&mut d, |o| o.threshold = home);
        settle(&mut d, &ctx);
        let art = d.art.as_ref().unwrap();
        assert!(d.error.is_none() && !art.tintable && art.tints[0].1 == Tint::Third);
    }

    /// The same picture as cameras store it when they are held in each of the eight ways.
    #[test]
    fn photographs_stand_upright() {
        let (w, h) = (48usize, 32usize);
        let upright = |x: usize, y: usize| -> [u8; 3] { if y < h / 2 { if x < w / 2 { [230, 20, 20] } else { [20, 200, 20] } } else if x < w / 2 { [20, 20, 230] } else { [240; 3] } };
        for (way, little) in (1..=8u8).flat_map(|w| [(w, true), (w, false)]) {
            let (sw, sh) = if way > 4 { (h, w) } else { (w, h) };
            let mut rgba = vec![];
            for (r, c) in (0..sh).flat_map(|r| (0..sw).map(move |c| (r, c))) {
                // Where the standard says that the stored rows and columns belong.
                let (x, y) = match way {
                    1 => (c, r),
                    2 => (w - 1 - c, r),
                    3 => (w - 1 - c, h - 1 - r),
                    4 => (c, h - 1 - r),
                    5 => (r, c),
                    6 => (w - 1 - r, c),
                    7 => (w - 1 - r, h - 1 - c),
                    _ => (r, h - 1 - c),
                };
                rgba.extend(upright(x, y).into_iter().chain([255]));
            }
            let stored = Image { width: sw as u32, height: sh as u32, rgba }.to_jpeg(&Default::default()).unwrap();
            let mut exif = b"Exif\0\0".to_vec();
            exif.extend(if little { *b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0" } else { *b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01" });
            exif.extend(if little { [way, 0, 0, 0] } else { [0, way, 0, 0] });
            exif.extend([0; 4]);
            let mut file = stored[..2].to_vec();
            file.extend([0xff, 0xe1, 0, exif.len() as u8 + 2]);
            file.extend(exif);
            file.extend(&stored[2..]);
            let seen = tabard_raster::rasterize(&trace::picture_svg(&file).unwrap(), w as u32).unwrap();
            assert_eq!((seen.width as usize, seen.height as usize), (w, h), "{way}");
            for (x, y) in [(10, 8), (38, 8), (10, 24), (38, 24)] {
                let p = &seen.rgba[(y * w + x) * 4..][..3];
                assert!(p.iter().zip(upright(x, y)).all(|(a, b)| a.abs_diff(b) < 30), "held {way}: {p:?} at {x}, {y}");
            }
            for n in 0..60 {
                let _ = trace::picture_svg(&file[..n]);
            }
        }
    }
}
