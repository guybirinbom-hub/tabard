//! How the design is drawn: style, lines, light, surface, frame, background and palette.

use crate::app::App;
use crate::styles::library::style_name;
use crate::styles::{self, palettes};
use crate::theme::{self, tones};
use crate::widgets::{ink_button, kind_grid, optional_ink, row, section, slider, Kit};
use crate::{icons, studio::name_in};
use eframe::egui::{self, pos2, vec2, Align2, Popup, PopupCloseBehavior, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use tabard_core::{style, Background, Document, Fill, Info, Rgb, Style};

#[derive(Default)]
pub struct State {}

pub fn show(app: &mut App, ui: &mut Ui) {
    current(app, ui);
    let base = styles::small(&app.studio.doc);
    let App { studio, thumbs, .. } = &mut *app;
    let kit = &mut Kit { thumbs, palette: studio.doc.palette.clone() };
    let home = Style::default();
    let s = &mut studio.doc.style;

    let changed = s.outline != home.outline || s.outline_ink != home.outline_ink;
    if group(ui, "Lines", true, changed, |ui| lines(ui, kit, s)) {
        (s.outline, s.outline_ink) = (home.outline, home.outline_ink);
    }
    let changed = s.shading != home.shading;
    if group(ui, "Light", true, changed, |ui| light(ui, kit, &base, s)) {
        (s.shading, s.shading_amount) = (home.shading.clone(), home.shading_amount);
    }
    let changed = s.texture != home.texture || s.seed != home.seed;
    if group(ui, "Surface", true, changed, |ui| surface(ui, kit, &base, s)) {
        (s.texture, s.texture_amount, s.seed) = (home.texture.clone(), home.texture_amount, home.seed);
    }
    let changed = (&s.frame, s.frame_ink, s.shadow) != (&home.frame, home.frame_ink, home.shadow);
    if group(ui, "Frame", true, changed, |ui| frame(ui, kit, &base, s)) {
        (s.frame, s.frame_ink, s.shadow) = (home.frame.clone(), home.frame_ink, home.shadow);
    }
    let b = &mut studio.doc.background;
    let changed = *b != Background::default();
    if group(ui, "Background", true, changed, |ui| background(ui, kit, b)) {
        *b = Background::default();
    }
    let changed = !studio.doc.palette.colors.is_empty();
    if group(ui, "Palette", true, changed, |ui| palettes::show(app, ui)) {
        app.studio.doc.palette = Default::default();
    }
}

/// The style in use, its strength, and its relatives.
fn current(app: &mut App, ui: &mut Ui) {
    let kind = app.studio.doc.style.kind.clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new(style_name(&kind)).font(theme::heading(21.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let fav = app.styles.library.is_favourite(&kind);
            let ink = if fav { tones(ui).accent } else { tones(ui).weak };
            let star = egui::Button::new(RichText::new(icons::STAR).font(theme::icon(18.0)).color(ink)).frame_when_inactive(fav);
            if ui.add(star).on_hover_text(if fav { "No longer a favourite" } else { "Keep as a favourite" }).clicked() {
                app.styles.library.toggle_favourite(&kind);
            }
            if ui.button(format!("{}  Surprise me", icons::DICE_FIVE)).on_hover_text("Another style, sometimes with other light and colours").clicked() {
                styles::surprise_me(app, ui.ctx());
            }
        });
    });
    ui.add(egui::Label::new(RichText::new(style::describe(&kind)).color(tones(ui).weak)).wrap());
    slider(ui, "Strength", &mut app.studio.doc.style.amount, 0.0..=1.0, 0.5);
    ui.add_space(4.0);
    styles::family(app, ui);
    let all = egui::Button::new(format!("{}  All {} styles", icons::SQUARES_FOUR, style::ALL.len())).min_size(vec2(ui.available_width(), 30.0));
    if ui.add(all).clicked() {
        app.styles.open();
    }
    ui.add_space(6.0);
}

/// Section with a button on its heading that undoes everything in it. True if that was clicked.
fn group(ui: &mut Ui, title: &str, open: bool, changed: bool, add: impl FnOnce(&mut Ui)) -> bool {
    let top = ui.cursor().min;
    let right = top.x + ui.available_width();
    section(ui, title, open, add);
    if !changed {
        return false;
    }
    let t = tones(ui);
    let r = Rect::from_min_size(pos2(right - 28.0, top.y), vec2(28.0, 26.0));
    let resp = ui.interact(r, ui.scope_id().with(("reset", title)), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, t.raised);
    }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, icons::ARROW_COUNTER_CLOCKWISE, theme::icon(16.0), if resp.hovered() { t.text } else { t.weak });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Reset {title}")));
    resp.on_hover_text(format!("Back to how the style does it: {}", title.to_lowercase())).clicked()
}

fn lines(ui: &mut Ui, kit: &mut Kit, s: &mut Style) {
    slider(ui, "Weight", &mut s.outline, 0.0..=3.0, 1.0);
    let home = Style::default().outline_ink;
    row(ui, "Colour", |ui| {
        let mut ink = (s.outline_ink != home).then_some(s.outline_ink);
        if optional_ink(ui, &kit.palette, &mut ink, "sable".into()) {
            s.outline_ink = ink.unwrap_or(home);
        }
    });
}

fn light(ui: &mut Ui, kit: &mut Kit, base: &Document, s: &mut Style) {
    let amount = s.shading_amount.max(0.5);
    picker(ui, kit, "light", style::SHADINGS, &mut s.shading, base, &|d, id| (d.style.shading, d.style.shading_amount) = (id.into(), amount));
    if s.shading != "none" {
        slider(ui, "Amount", &mut s.shading_amount, 0.0..=1.0, 0.5);
    }
}

fn surface(ui: &mut Ui, kit: &mut Kit, base: &Document, s: &mut Style) {
    let amount = s.texture_amount.max(0.5);
    picker(ui, kit, "surface", style::TEXTURES, &mut s.texture, base, &|d, id| (d.style.texture, d.style.texture_amount) = (id.into(), amount));
    if s.texture != "none" {
        slider(ui, "Amount", &mut s.texture_amount, 0.0..=1.0, 0.4);
    }
    row(ui, "Grain", |ui| {
        let roll = ui.button(format!("{}  Roll again", icons::DICE_FIVE));
        if roll.on_hover_text("Lay grain, cracks, stitches and brush strokes differently").clicked() {
            s.seed = s.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) % 100_000;
        }
        ui.weak(format!("No. {}", s.seed));
    });
}

fn frame(ui: &mut Ui, kit: &mut Kit, base: &Document, s: &mut Style) {
    picker(ui, kit, "frame", style::FRAMES, &mut s.frame, base, &|d, id| d.style.frame = id.into());
    if s.frame != "none" {
        row(ui, "Colour", |ui| ink_button(ui, &kit.palette, &mut s.frame_ink));
    }
    slider(ui, "Shadow", &mut s.shadow, 0.0..=1.0, 0.0);
}

const PAGE: Rgb = Rgb::hex(0xf1e8d4);

fn background(ui: &mut Ui, kit: &mut Kit, b: &mut Background) {
    let ink = match &b.fill {
        Some(f) => f.inks()[0],
        None => "argent".into(),
    };
    let page = Fill::from(tabard_core::Ink::Custom(PAGE));
    let colour = match ink {
        tabard_core::Ink::Custom(PAGE) => "azure".into(),
        other => other,
    };
    let choices = [
        ("Style's own", "Transparent, or the paper that belongs to the style", None),
        ("Page", "A sheet of warm paper", Some(page)),
        ("Colour", "One colour", Some(Fill::from(colour))),
        ("Gradient", "From one colour to another", Some(Fill::Gradient { a: colour, b: "sable".into(), angle: 90.0, radial: true })),
    ];
    let now = match &b.fill {
        None => 0,
        Some(f) if *f == choices[1].2.clone().expect("set above") => 1,
        Some(Fill::Gradient { .. }) => 3,
        Some(_) => 2,
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, (name, tip, fill)) in choices.into_iter().enumerate() {
            if ui.selectable_label(now == i, name).on_hover_text(tip).clicked() && now != i {
                b.fill = fill;
            }
        }
    });
    if let Some(fill) = &mut b.fill {
        match fill {
            Fill::Solid { ink } if now == 2 => {
                row(ui, "Colour", |ui| ink_button(ui, &kit.palette, ink));
            }
            Fill::Gradient { a, b, angle, radial } => {
                row(ui, "Colours", |ui| {
                    ink_button(ui, &kit.palette, a);
                    ink_button(ui, &kit.palette, b);
                    ui.checkbox(radial, "Round");
                });
                if !*radial {
                    slider(ui, "Angle", angle, -180.0..=180.0, 0.0);
                }
            }
            _ => {}
        }
    }
    slider(ui, "Margin", &mut b.margin, 0.0..=0.5, Background::default().margin);
}

/// The current choice as a picture with its name; opens a grid of pictures of the design.
fn picker(ui: &mut Ui, kit: &mut Kit, salt: &str, list: &[Info], current: &mut String, base: &Document, set: &dyn Fn(&mut Document, &str)) {
    let make = |id: &str| {
        let mut d = base.clone();
        set(&mut d, id);
        d
    };
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
    let p = ui.painter();
    p.rect(rect, 7.0, t.raised, Stroke::new(1.0, if resp.hovered() { t.weak } else { t.line }), StrokeKind::Inside);
    let pic = Rect::from_min_size(rect.min + vec2(5.0, 4.0), vec2(50.0, 50.0));
    let px = (50.0 * ui.ctx().pixels_per_point()).round() as u32;
    let tex = kit.thumbs.get(&format!("{salt}:now"), px, || make(current));
    styles::paint_picture(p, tex.as_ref(), pic);
    let name = name_in(list, current);
    p.text(pos2(pic.max.x + 10.0, rect.center().y), Align2::LEFT_CENTER, &name, theme::bold(15.0), t.text);
    p.text(rect.right_center() - vec2(15.0, 0.0), Align2::CENTER_CENTER, icons::CARET_DOWN, theme::icon(14.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{salt}: {name}")));
    Popup::menu(&resp).close_behavior(PopupCloseBehavior::CloseOnClickOutside).width(420.0).show(|ui| {
        ui.set_width(420.0);
        egui::ScrollArea::vertical().max_height(470.0).show(ui, |ui| {
            if let Some(id) = kind_grid(ui, kit, salt, list, current, &make) {
                *current = id;
                ui.close();
            }
        });
    });
}
