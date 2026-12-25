//! How the design is drawn: style, lines, light, surface, frame, background and palette.

use crate::app::App;
use crate::canvas::checkerboard;
use crate::styles::library::style_name;
use crate::styles::{self, palettes};
use crate::theme::{self, tones};
use crate::widgets::{color, dialog_width, icon_button, ink_button, kind_grid, optional_ink, row, section, slider, Kit};
use crate::{icons, inks, studio::name_in};
use eframe::egui::{
    self, pos2, vec2, Align2, FontId, Mesh, Popup, PopupCloseBehavior, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui,
};
use tabard_core::{style, Background, Document, Fill, Info, Palette, Rgb, Style};


pub fn show(app: &mut App, ui: &mut Ui) {
    current(app, ui);
    // Light, surface and frame belong to the field: left alone it shows them larger.
    let base = Document { achievement: Default::default(), ..styles::small(&app.studio.doc) };
    let App { studio, thumbs, .. } = &mut *app;
    let (drawn, detailed) = (style::has_lines(&studio.doc), style::has_inked_detail(&studio.doc));
    let (coloured, paper) = (style::frame_takes_colour(&studio.doc), style::has_page(&studio.doc.style.kind));
    let kit = &mut Kit { thumbs, palette: studio.doc.palette.clone() };
    let home = Style::default();
    let s = &mut studio.doc.style;

    let changed = s.outline != home.outline || s.outline_ink != home.outline_ink;
    if group(ui, "Lines", true, changed, |ui| lines(ui, kit, s, drawn, detailed)) {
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
    if group(ui, "Frame", true, changed, |ui| frame(ui, kit, &base, s, coloured)) {
        (s.frame, s.frame_ink, s.shadow) = (home.frame.clone(), home.frame_ink, home.shadow);
    }
    let b = &mut studio.doc.background;
    let changed = *b != Background::default();
    if group(ui, "Background", true, changed, |ui| background(ui, kit, b, paper)) {
        *b = Background::default();
    }
    let changed = !studio.doc.palette.colors.is_empty();
    // What is of the field shows in more styles than the rest.
    let free = inks::shows(&app.studio.doc.style.kind, true);
    if group(ui, "Palette", true, changed && free, |ui| {
        inks::note_fate(ui, &app.studio.doc.style.kind, false);
        if free {
            palettes::show(app, ui);
        }
    }) {
        app.studio.doc.palette = Default::default();
    }
}

/// The style in use, its strength, and its relatives.
fn current(app: &mut App, ui: &mut Ui) {
    let kind = app.studio.doc.style.kind.clone();
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let fav = app.styles.library.is_favourite(&kind);
            let ink = if fav { tones(ui).accent } else { tones(ui).weak };
            let star = egui::Button::new(RichText::new(icons::STAR).font(theme::icon(18.0)).color(ink)).frame_when_inactive(fav);
            if ui.add(star).on_hover_text(if fav { "No longer a favourite" } else { "Keep as a favourite" }).clicked() {
                app.styles.library.toggle_favourite(&kind);
            }
            ui.spacing_mut().item_spacing.x = 2.0;
            for (icon, tip, step) in [(icons::CARET_RIGHT, "Next style (Alt+Right)", 1), (icons::CARET_LEFT, "Previous style (Alt+Left)", -1)] {
                if icon_button(ui, icon, tip).clicked() {
                    styles::cycle(app, ui.ctx(), step);
                }
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(style_name(&kind)).font(theme::heading(21.0))).truncate());
            });
        });
    });
    ui.add(egui::Label::new(RichText::new(style::describe(&kind)).color(tones(ui).weak)).wrap());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let size = vec2((ui.available_width() - ui.spacing().item_spacing.x) / 2.0, 32.0);
        let t = tones(ui);
        let all = RichText::new(format!("{}  All {} styles", icons::SQUARES_FOUR, style::ALL.len())).color(t.on_accent).font(theme::bold(15.0));
        if ui.add(egui::Button::new(all).fill(t.accent).min_size(size)).clicked() {
            app.styles.open();
            // Where the panel takes all the room there would be no design to see.
            app.tool_open &= !styles::lies_below(ui.ctx());
        }
        let r = ui.add(egui::Button::new(format!("{}  Surprise me", icons::DICE_FIVE)).min_size(size));
        if r.on_hover_text("Another style, sometimes with other light and colours").clicked() {
            styles::surprise_me(app, ui.ctx());
        }
    });
    ui.add_space(4.0);
    styles::family(app, ui);
    // All that this one does with it is to draw thicker lines.
    let shows = kind != "bold_outline" || style::has_lines(&app.studio.doc) && app.studio.doc.style.outline > 0.0;
    ui.add_enabled_ui(shows, |ui| slider(ui, "Strength", &mut app.studio.doc.style.amount, 0.0..=1.0, 0.5))
        .response
        .on_disabled_hover_text("In this style it makes the lines stronger, and there are none.");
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

/// Why lines cannot be changed, where nothing is drawn with them.
const NO_LINES: &str = "Lines go round marks and the pieces of a divided field. This design has none yet.";

/// `drawn`: whether there are any. `detailed`: whether something else has their colour.
fn lines(ui: &mut Ui, kit: &mut Kit, s: &mut Style, drawn: bool, detailed: bool) {
    ui.add_enabled_ui(drawn, |ui| slider(ui, "Weight", &mut s.outline, 0.0..=3.0, 1.0)).response.on_disabled_hover_text(NO_LINES);
    let home = Style::default().outline_ink;
    if style::has_own_lines(&s.kind) {
        ui.weak(format!("{} has its own line colour.", style_name(&s.kind)));
        return;
    }
    let seen = detailed || drawn && s.outline > 0.0;
    let why = if drawn { "Lines without weight cannot be seen. Give them some first." } else { NO_LINES };
    // Lines keep the colour one gives them.
    ui.add_enabled_ui(seen, |ui| row(ui, "Colour", |ui| inks::in_style(ui, None, |ui| {
        let mut ink = (s.outline_ink != home).then_some(s.outline_ink);
        if optional_ink(ui, &kit.palette, &mut ink, "sable".into()) {
            s.outline_ink = ink.unwrap_or(home);
        }
    }))).response.on_disabled_hover_text(why);
}

fn light(ui: &mut Ui, kit: &mut Kit, base: &Document, s: &mut Style) {
    let amount = s.shading_amount.max(0.5);
    if picker(ui, kit, "light", style::SHADINGS, &mut s.shading, base, &|d, id| (d.style.shading, d.style.shading_amount) = (id.into(), amount)) && s.shading_amount < 0.05 {
        // As bright as the pictures showed it.
        s.shading_amount = amount;
    }
    if s.shading != "none" {
        slider(ui, "Amount", &mut s.shading_amount, 0.0..=1.0, 0.5);
    }
}

fn surface(ui: &mut Ui, kit: &mut Kit, base: &Document, s: &mut Style) {
    let amount = s.texture_amount.max(0.5);
    if picker(ui, kit, "surface", style::TEXTURES, &mut s.texture, base, &|d, id| (d.style.texture, d.style.texture_amount) = (id.into(), amount)) && s.texture_amount < 0.05 {
        s.texture_amount = amount;
    }
    if s.texture != "none" {
        slider(ui, "Amount", &mut s.texture_amount, 0.0..=1.0, 0.4);
    }
    if !style::has_grain(s) {
        return;
    }
    row(ui, "Grain", |ui| {
        let roll = ui.button(format!("{}  Roll again", icons::DICE_FIVE));
        if roll.on_hover_text("Lay grain, cracks, stitches and brush strokes differently").clicked() {
            s.seed = s.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) % 100_000;
        }
        ui.weak(format!("No. {}", s.seed));
    });
}

fn frame(ui: &mut Ui, kit: &mut Kit, base: &Document, s: &mut Style, coloured: bool) {
    picker(ui, kit, "frame", style::FRAMES, &mut s.frame, base, &|d, id| d.style.frame = id.into());
    if coloured {
        row(ui, "Colour", |ui| ink_button(ui, &kit.palette, &mut s.frame_ink));
    }
    slider(ui, "Shadow", &mut s.shadow, 0.0..=1.0, 0.0);
}

const PAGE: Rgb = Rgb::hex(0xf1e8d4);

/// `paper`: whether the style has some of its own.
fn background(ui: &mut Ui, kit: &mut Kit, b: &mut Background, paper: bool) {
    let ink = match &b.fill {
        Some(f) => f.inks()[0],
        None => "azure".into(),
    };
    let page = Fill::from(tabard_core::Ink::Custom(PAGE));
    let colour = match ink {
        tabard_core::Ink::Custom(PAGE) => "azure".into(),
        other => other,
    };
    let choices = [
        ("Own", "The paper that belongs to the style, if it has one", None),
        ("None", "Transparent: nothing behind the design", None),
        ("Page", "A sheet of warm paper", Some(page)),
        ("Colour", "One colour", Some(Fill::from(colour))),
        ("Gradient", "From one colour to another", Some(Fill::Gradient { a: colour, b: "sable".into(), angle: 90.0, radial: true })),
    ];
    let now = match &b.fill {
        _ if b.transparent => 1,
        None if paper => 0,
        // Without paper there is nothing behind the design either way.
        None => 1,
        Some(f) if *f == choices[2].2.clone().expect("set above") => 2,
        Some(Fill::Gradient { .. }) => 4,
        Some(_) => 3,
    };
    let locked = inks::locked(ui.ctx());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let w = ((ui.available_width() + 6.0) / choices.len() as f32 - 6.0).floor();
        for (i, (name, tip, fill)) in choices.into_iter().enumerate() {
            // The first two are no colours.
            let why = if i == 0 { (!paper).then_some("This style has no paper of its own") } else { locked.as_deref().filter(|_| i > 1) };
            ui.add_enabled_ui(why.is_none(), |ui| {
                let resp = swatch(ui, &kit.palette, w, name, i, fill.as_ref(), now == i).on_hover_text(tip);
                if resp.on_disabled_hover_text(why.unwrap_or_default()).clicked() && now != i {
                    (b.fill, b.transparent) = (fill, i == 1);
                }
            });
        }
    });
    if let Some(fill) = &mut b.fill {
        match fill {
            Fill::Solid { ink } if now == 3 => {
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

/// One kind of background, painted as what it is.
fn swatch(ui: &mut Ui, palette: &Palette, w: f32, name: &str, i: usize, fill: Option<&Fill>, on: bool) -> Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 52.0), Sense::click());
    let r = Rect::from_min_size(rect.min, vec2(w, 32.0));
    let p = ui.painter();
    match fill {
        Some(Fill::Gradient { a, b, .. }) => {
            let mut m = Mesh::default();
            for (at, ink) in [(r.left_top(), a), (r.right_top(), b), (r.left_bottom(), a), (r.right_bottom(), b)] {
                m.colored_vertex(at, color(palette.resolve(*ink)));
            }
            m.add_triangle(0, 1, 2);
            m.add_triangle(1, 2, 3);
            p.add(Shape::mesh(m));
        }
        Some(f) => {
            p.rect_filled(r, 0.0, color(palette.resolve(f.main_ink())));
        }
        None if i == 0 => {
            p.rect_filled(r, 0.0, t.sunken);
            p.text(r.center(), Align2::CENTER_CENTER, icons::PAINT_BRUSH, theme::icon(18.0), t.weak);
        }
        None => checkerboard(p, r, t.sunken, t.raised),
    }
    let line = if on { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, if resp.hovered() { t.text } else { t.line }) };
    p.rect_stroke(r, 3.0, line, StrokeKind::Outside);
    p.text(pos2(r.center().x, rect.max.y - 9.0), Align2::CENTER_CENTER, name, FontId::proportional(13.0), if on { t.text } else { t.weak });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, format!("Background: {name}")));
    resp
}

/// The current choice as a picture with its name; opens a grid of pictures of the design. True when
/// another was chosen.
fn picker(ui: &mut Ui, kit: &mut Kit, salt: &str, list: &[Info], current: &mut String, base: &Document, set: &dyn Fn(&mut Document, &str)) -> bool {
    let make = |id: &str| {
        let mut d = base.clone();
        set(&mut d, id);
        d
    };
    let mut picked = false;
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
    let p = ui.painter();
    p.rect(rect, 7.0, t.raised, Stroke::new(1.0, if resp.hovered() { t.weak } else { t.line }), StrokeKind::Inside);
    let pic = Rect::from_min_size(rect.min + vec2(5.0, 4.0), vec2(50.0, 50.0));
    let px = (50.0 * ui.ctx().pixels_per_point()).round() as u32;
    let tex = kit.thumbs.live(&format!("{salt}:now"), kit.thumbs.design(), px, || make(current));
    styles::paint_picture(p, tex.as_ref(), pic);
    let name = name_in(list, current);
    p.text(pos2(pic.max.x + 10.0, rect.center().y), Align2::LEFT_CENTER, &name, theme::bold(15.0), t.text);
    p.text(rect.right_center() - vec2(15.0, 0.0), Align2::CENTER_CENTER, icons::CARET_DOWN, theme::icon(14.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{salt}: {name}")));
    Popup::menu(&resp).close_behavior(PopupCloseBehavior::CloseOnClickOutside).width(420.0).show(|ui| {
        dialog_width(ui, 420.0);
        egui::ScrollArea::vertical().max_height(470.0).show(ui, |ui| {
            if let Some(id) = kind_grid(ui, kit, salt, list, current, &make) {
                *current = id;
                picked = true;
                ui.close();
            }
        });
    });
    picked
}
