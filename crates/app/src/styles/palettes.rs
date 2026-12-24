//! Choosing, editing and collecting palettes.

use super::library::{clashes, palette_from, palette_text, parse_colors, used_tinctures, Clash, LEAST_CONTRAST, MAIN};
use super::switcher::{name_below, names_height, paint_picture, small};
use crate::app::App;
use crate::errand::{Errand, Facts};
use crate::icons;
use crate::task::{Progress, Task};
use crate::theme::{self, tones};
use crate::widgets::{all_palettes, color, dialog_width, matches, primary, search_box};
use eframe::egui::{
    self, color_picker, pos2, vec2, Align2, Context, FontId, Popup, PopupCloseBehavior, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::Receiver;
use tabard_core::{Palette, Rgb, Tincture};

#[derive(Default)]
pub struct State {
    /// Show every tincture, not only those of the design.
    all: bool,
    /// Text of a colour list being pasted.
    list: Option<String>,
    file: Option<Receiver<(String, Vec<u8>)>>,
    /// Name of the picture whose colours are being taken.
    picture: Option<(String, Task<Facts<Palette>>)>,
    /// Name of the palette that another click deletes.
    deleting: Option<String>,
}

/// Main colours found in a picture.
const FROM_PICTURE: usize = 9;

pub fn receive(app: &mut App, ctx: &Context) {
    if let Some((name, data)) = app.styles.palettes.file.as_ref().and_then(|f| f.try_recv().ok()) {
        app.styles.palettes.file = None;
        match as_svg(&data) {
            Ok(svg) => {
                let title = name.rsplit_once('.').map_or(name.as_str(), |n| n.0).to_string();
                let task = Task::send(ctx, TakeColors { title, svg, base: app.studio.doc.palette.clone() });
                app.styles.palettes.picture = Some((name, task));
            }
            Err(e) => app.complain(ctx, format!("Could not read colours from {name}: {e}")),
        }
    }
    let Some((name, result)) = app.styles.palettes.picture.as_ref().and_then(|(n, t)| Some((n.clone(), t.poll()?))) else { return };
    app.styles.palettes.picture = None;
    match result {
        Ok(Facts(p)) => {
            app.say(ctx, format!("Colours taken from {}", p.name));
            app.studio.doc.palette = p;
        }
        Err(e) => app.complain(ctx, format!("Could not read colours from {name}: {e}")),
    }
}

/// Makes a palette of the main colours of a picture.
#[derive(Serialize, Deserialize)]
pub struct TakeColors {
    title: String,
    /// The picture as text, wrapped in an SVG.
    svg: String,
    base: Palette,
}

impl Errand for TakeColors {
    const NAME: &'static str = "palettes: take colours";
    type Result = Facts<Palette>;

    fn run(self, _: &Progress) -> Result<Facts<Palette>, String> {
        Ok(Facts(palette_from(&self.title, &colors_of(&self.svg)?, &self.base)))
    }
}

fn colors_of(svg: &str) -> Result<Vec<(Option<Tincture>, Rgb)>, String> {
    let image = tabard_raster::rasterize(svg, 320)?;
    let found: Vec<_> = tabard_raster::dominant_colors(&image, FROM_PICTURE)
        .iter()
        .filter(|s| s.share > 0.004)
        .map(|s| (None, Rgb(s.rgb[0], s.rgb[1], s.rgb[2])))
        .collect();
    if found.is_empty() { Err("the picture is empty".into()) } else { Ok(found) }
}

/// A drawing as it is, a photo wrapped in one.
fn as_svg(data: &[u8]) -> Result<String, String> {
    match std::str::from_utf8(data) {
        Ok(t) if t.contains("<svg") => Ok(t.into()),
        _ => tabard_core::trace::picture_svg(data),
    }
}

/// The palette part of the style panel.
pub fn show(app: &mut App, ui: &mut Ui) {
    chooser(app, ui);
    ui.add_space(4.0);
    let used = used_tinctures(&app.studio.doc);
    let all = app.styles.palettes.all;
    let shown = if all { Tincture::ALL.to_vec() } else { used.clone() };
    tinctures(ui, &mut app.studio.doc.palette, &shown);
    ui.checkbox(&mut app.styles.palettes.all, "Show colours the design does not use");
    contrast(ui, &mut app.studio.doc.palette, &used);
    ui.add_space(4.0);
    actions(app, ui);
}

/// The palette's name, marked if its colours are no longer the ones known under it.
fn title(app: &App) -> String {
    let p = &app.studio.doc.palette;
    // One of the user's own may have the same name as one of Tabard's.
    let known: Vec<_> = app.styles.library.palettes.iter().chain(all_palettes()).filter(|q| q.name == p.name).collect();
    match known {
        _ if p.name.is_empty() => if p.colors.is_empty() { "Workshop pigments".into() } else { "Your own colours".into() },
        k if !k.is_empty() && k.iter().all(|q| q.colors != p.colors) => format!("{} (edited)", p.name),
        _ => p.name.clone(),
    }
}

/// Main colours next to each other.
fn strip(p: &egui::Painter, palette: &Palette, r: Rect) {
    let w = r.width() / MAIN.len() as f32;
    for (i, t) in MAIN.iter().enumerate() {
        let c = Rect::from_min_size(pos2(r.min.x + i as f32 * w, r.min.y), vec2(w + 0.5, r.height())).intersect(r);
        p.rect_filled(c, 0.0, color(palette.get(*t)));
    }
}

fn chooser(app: &mut App, ui: &mut Ui) {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    let p = ui.painter();
    p.rect(rect, 7.0, t.raised, Stroke::new(1.0, if resp.hovered() { t.weak } else { t.line }), StrokeKind::Inside);
    let name = title(app);
    strip(p, &app.studio.doc.palette, Rect::from_min_max(rect.min + vec2(10.0, 27.0), pos2(rect.max.x - 30.0, rect.max.y - 7.0)));
    p.text(rect.min + vec2(10.0, 14.0), Align2::LEFT_CENTER, &name, theme::bold(14.5), t.text);
    p.text(rect.right_center() - vec2(15.0, 0.0), Align2::CENTER_CENTER, icons::CARET_DOWN, theme::icon(14.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Palette: {name}")));
    let resp = resp.on_hover_text("Choose a palette");
    let open = Popup::menu(&resp).close_behavior(PopupCloseBehavior::CloseOnClickOutside).width(440.0).show(|ui| {
        dialog_width(ui, 440.0);
        if grid(app, ui) {
            ui.close();
        }
    });
    if open.is_none() {
        app.styles.palettes.deleting = None;
    }
}

/// The design in every palette. True once one was chosen.
fn grid(app: &mut App, ui: &mut Ui) -> bool {
    let query = search_box(ui, "palettes");
    let own = app.styles.library.palettes.clone();
    let list: Vec<(&Palette, bool)> = own.iter().map(|p| (p, true)).chain(all_palettes().iter().map(|p| (p, false))).filter(|(p, _)| matches(&query, &[&p.name])).collect();
    if list.is_empty() {
        ui.weak(format!("No palette is called “{query}”."));
    }
    let (mut chosen, mut delete) = (None, None);
    egui::ScrollArea::vertical().id_salt("palettes").max_height(470.0).show(ui, |ui| {
        let size = ((ui.available_width() + 8.0) / 4.0 - 8.0).floor();
        for row in list.chunks(4) {
            let below = 13.0 + names_height(ui, row.iter().map(|(p, _)| p.name.as_str()), size);
            ui.horizontal(|ui| {
                for (p, own) in row {
                    let (rect, resp) = ui.allocate_exact_size(vec2(size, size + below), Sense::click());
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let px = ((size - 10.0) * ui.ctx().pixels_per_point()).round() as u32;
                    let tex = app.thumbs.live(&format!("palette:{own}:{}", p.name), app.thumbs.design(), px, || {
                        let mut d = small(&app.studio.doc);
                        d.palette = (*p).clone();
                        d
                    });
                    tile(ui, rect, &resp, p, tex.as_ref(), p.colors == app.studio.doc.palette.colors);
                    if resp.hovered() {
                        app.styles.try_on(super::Look { name: String::new(), style: app.studio.doc.style.clone(), palette: Some((*p).clone()) });
                    }
                    if *own && delete_button(ui, rect, &resp, &p.name, &mut app.styles.palettes.deleting) {
                        delete = Some(p.name.clone());
                    }
                    if resp.clicked() {
                        chosen = Some((*p).clone());
                    }
                }
            });
        }
    });
    if let Some(name) = delete {
        app.styles.library.palettes.retain(|p| p.name != name);
    }
    chosen.map(|p| app.studio.doc.palette = p).is_some()
}

/// The button in the corner of an own palette. True on the second click: a deleted palette is gone
/// for good. A menu would not do, since opening one closes the window that the tile is in.
fn delete_button(ui: &Ui, rect: Rect, tile: &egui::Response, name: &str, deleting: &mut Option<String>) -> bool {
    let t = tones(ui);
    let corner = Rect::from_min_size(rect.right_top() + vec2(-27.0, 3.0), vec2(24.0, 24.0));
    let resp = ui.interact(corner, tile.id.with("delete"), Sense::click());
    let asked = deleting.as_deref() == Some(name);
    // Fingers do not point, so there the button is always shown.
    let touch = !ui.input(|i| i.pointer.has_pointer());
    // Pointing elsewhere takes the first click back.
    if asked && !resp.hovered() && !touch {
        *deleting = None;
    }
    if asked || touch || tile.hovered() || resp.hovered() {
        let p = ui.painter();
        p.circle(corner.center(), 11.0, if asked { t.accent } else { t.panel }, Stroke::new(1.0, t.line));
        p.text(corner.center(), Align2::CENTER_CENTER, icons::TRASH, theme::icon(14.0), if asked { t.on_accent } else { t.weak });
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Delete: {name}")));
    let hit = resp.on_hover_text(if asked { "Click again to delete it for good" } else { "Delete this palette" }).clicked();
    if hit && !asked {
        *deleting = Some(name.into());
    }
    hit && asked
}

fn tile(ui: &Ui, rect: Rect, resp: &egui::Response, palette: &Palette, tex: Option<&egui::TextureHandle>, selected: bool) {
    let t = tones(ui);
    let pic = Rect::from_min_size(rect.min, vec2(rect.width(), rect.width()));
    let line = if selected { Stroke::new(2.0, t.accent) } else if resp.hovered() { Stroke::new(1.0, t.weak) } else { Stroke::NONE };
    let p = ui.painter();
    p.rect(pic, 7.0, if resp.hovered() { t.raised } else { t.sunken }, line, StrokeKind::Inside);
    paint_picture(p, tex, pic.shrink(5.0));
    strip(p, palette, Rect::from_min_size(pos2(rect.min.x + 4.0, pic.max.y + 3.0), vec2(rect.width() - 8.0, 7.0)));
    let ink = if selected || resp.hovered() { t.text } else { t.weak };
    p.galley(pos2(rect.center().x, pic.max.y + 13.0), name_below(ui, &palette.name, rect.width(), ink), ink);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, &palette.name));
}

fn tinctures(ui: &mut Ui, palette: &mut Palette, shown: &[Tincture]) {
    let columns = 4;
    let w = ((ui.available_width() + 6.0) / columns as f32 - 6.0).floor();
    for row in shown.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for t in row {
                tincture(ui, palette, *t, w);
            }
        });
    }
}

fn tincture(ui: &mut Ui, palette: &mut Palette, tin: Tincture, w: f32) {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 50.0), Sense::click());
    let swatch = Rect::from_min_size(rect.min, vec2(w, 30.0));
    let line = Stroke::new(1.0, if resp.hovered() { t.text } else { t.line });
    ui.painter().rect(swatch, 5.0, color(palette.get(tin)), line, StrokeKind::Inside);
    ui.painter().text(pos2(rect.center().x, rect.max.y - 9.0), Align2::CENTER_CENTER, tin.name(), FontId::proportional(13.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColorWell, true, tin.name()));
    let resp = resp.on_hover_text(format!("{}: {}", tin.name(), tin.plain()));
    Popup::menu(&resp).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(230.0);
        ui.label(RichText::new(format!("{} ({})", tin.name(), tin.plain())).font(theme::bold(14.5)));
        let mut c = color(palette.get(tin));
        ui.spacing_mut().slider_width = 220.0;
        if color_picker::color_picker_color32(ui, &mut c, color_picker::Alpha::Opaque) {
            palette.set(tin, Rgb(c.r(), c.g(), c.b()));
        }
        ui.horizontal(|ui| {
            hex_field(ui, palette, tin);
            if ui.add_enabled(palette.get(tin) != tin.default_rgb(), egui::Button::new("Reset")).clicked() {
                palette.colors.remove(tin.id());
            }
        });
    });
}

fn hex_field(ui: &mut Ui, palette: &mut Palette, tin: Tincture) {
    let id = ui.scope_id().with("hex");
    let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| palette.get(tin).css());
    let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(90.0));
    if let Some(c) = Rgb::parse(text.trim()).filter(|_| r.changed()) {
        palette.set(tin, c);
    }
    // Asked beforehand: the closure holds the lock that `has_focus` needs.
    let editing = r.has_focus();
    ui.data_mut(|d| {
        if editing {
            d.insert_temp(id, text);
        } else {
            d.remove::<String>(id);
        }
    });
}

/// Warns where a metal and a colour of the design are too much alike, and offers a way out.
fn contrast(ui: &mut Ui, palette: &mut Palette, used: &[Tincture]) {
    let found = clashes(palette, used);
    if found.is_empty() {
        let c = tones(ui).weak;
        ui.label(RichText::new(format!("{}  Metals and colours stand well apart.", icons::CHECK)).color(c));
        return;
    }
    for c in found.iter().take(3) {
        ui.horizontal(|ui| {
            sample(ui, palette, c);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(format!("{} and {} run together", c.metal.name(), c.colour.name()));
                if ui.small_button("Set them apart").on_hover_text("Lighten the metal and darken the colour a little").clicked() {
                    separate(palette, c);
                }
            });
        });
    }
}

fn sample(ui: &mut Ui, palette: &Palette, c: &Clash) {
    let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 5.0, color(palette.get(c.colour)));
    p.text(r.center(), Align2::CENTER_CENTER, icons::STAR, theme::icon(28.0), color(palette.get(c.metal)));
    p.rect_stroke(r, 5.0, Stroke::new(1.0, tones(ui).line), StrokeKind::Inside);
}

fn separate(palette: &mut Palette, c: &Clash) {
    for _ in 0..40 {
        let (metal, colour) = (palette.get(c.metal), palette.get(c.colour));
        if metal.contrast(colour) >= LEAST_CONTRAST + 0.3 {
            break;
        }
        palette.set(c.metal, metal.mix(Rgb::WHITE, 0.05));
        palette.set(c.colour, colour.mix(Rgb::BLACK, 0.06));
    }
}

fn actions(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 76.0).max(80.0);
        ui.add(egui::TextEdit::singleline(&mut app.studio.doc.palette.name).hint_text("Name of this palette").desired_width(w - 16.0));
        if ui.button("Save").on_hover_text("Keep this palette for other designs").clicked() {
            let kept = app.styles.library.add_palette(app.studio.doc.palette.clone());
            if let (true, Some(p)) = (kept, app.styles.library.palettes.last()) {
                app.studio.doc.palette.name = p.name.clone();
            }
            app.say(ui.ctx(), if kept { "Saved with your palettes" } else { "You have saved these colours already" });
        }
    });
    ui.horizontal_wrapped(|ui| {
        if ui.button(format!("{}  Copy as text", icons::COPY)).clicked() {
            ui.ctx().copy_text(palette_text(&app.studio.doc.palette));
            app.say(ui.ctx(), "Colour list copied");
        }
        if ui.button(format!("{}  Paste a list", icons::CLIPBOARD_TEXT)).clicked() {
            let s = &mut app.styles.palettes;
            s.list = if s.list.is_some() { None } else { Some(String::new()) };
        }
        let busy = app.styles.palettes.picture.is_some();
        let b = egui::Button::new(format!("{}  From a picture…", icons::IMAGE));
        if ui.add_enabled(!busy, b).on_hover_text("Take the main colours of a photo or drawing").clicked() {
            app.styles.palettes.file = Some(app.files.pick("Pictures", &["png", "jpg", "jpeg", "gif", "webp", "svg"]));
        }
        if busy {
            ui.spinner();
        }
    });
    paste_list(app, ui);
}

fn paste_list(app: &mut App, ui: &mut Ui) {
    let Some(mut text) = app.styles.palettes.list.take() else { return };
    ui.add(egui::TextEdit::multiline(&mut text).hint_text("Gules #a3211d\nblue 24407c\nor any list of hex colours").desired_rows(4).desired_width(f32::INFINITY));
    let colors = parse_colors(&text);
    let mut close = false;
    ui.horizontal(|ui| {
        for (_, c) in colors.iter().take(9) {
            let (r, _) = ui.allocate_exact_size(vec2(16.0, 22.0), Sense::hover());
            ui.painter().rect(r, 3.0, color(*c), Stroke::new(1.0, tones(ui).line), StrokeKind::Inside);
            ui.add_space(-6.0);
        }
        if colors.is_empty() {
            ui.weak(if text.trim().is_empty() { "Unnamed colours find their closest tincture." } else { "No colours in this text yet." });
        }
    });
    ui.horizontal(|ui| {
        if !colors.is_empty() && primary(ui, if colors.len() == 1 { "Use this colour".into() } else { format!("Use {} colours", colors.len()) }).clicked() {
            app.studio.doc.palette = palette_from("Pasted colours", &colors, &app.studio.doc.palette);
            close = true;
        }
        close |= ui.button("Cancel").clicked();
    });
    if !close {
        app.styles.palettes.list = Some(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_come_out_of_pictures() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 1"><path d="M0 0H1V1H0Z" fill="#c01020"/><path d="M1 0H2V1H1Z" fill="#1030a0"/></svg>"##;
        let img = tabard_raster::rasterize(svg, 64).unwrap();
        let png = img.to_png();
        for data in [svg.as_bytes(), &png[..]] {
            let errand = TakeColors { title: "p".into(), svg: as_svg(data).unwrap(), base: Palette::default() };
            let Facts(p) = crate::errand::by_post(errand).unwrap();
            assert!(p.get(Tincture::Gules).contrast(Rgb::hex(0xc01020)) < 1.1);
            assert!(p.get(Tincture::Azure).contrast(Rgb::hex(0x1030a0)) < 1.1);
        }
        for bad in [&b"plain text"[..], &[0x89, b'P', b'N', b'G', 0], &[0xff, 0xfe, 0x00]] {
            assert!(as_svg(bad).and_then(|svg| colors_of(&svg)).is_err());
        }
    }

    #[test]
    fn only_changed_palettes_are_called_edited() {
        let mut app = App::new(&eframe::CreationContext::_new_kittest(Context::default()));
        let known = all_palettes().iter().find(|p| !p.colors.is_empty()).unwrap().clone();
        let mut mine = known.clone();
        mine.set(Tincture::Gules, Rgb(1, 2, 3));
        app.studio.doc.palette = mine.clone();
        assert!(title(&app).ends_with("(edited)"));
        app.styles.library.add_palette(mine.clone());
        for p in [mine, known.clone()] {
            app.studio.doc.palette = p;
            assert_eq!(title(&app), known.name);
        }
    }

    #[test]
    fn clashing_colours_can_be_set_apart() {
        let mut p = Palette::default();
        p.set(Tincture::Gules, Rgb::hex(0xe0a040));
        let c = clashes(&p, &MAIN)[0];
        separate(&mut p, &c);
        assert!(clashes(&p, &[c.metal, c.colour]).is_empty());
    }
}
