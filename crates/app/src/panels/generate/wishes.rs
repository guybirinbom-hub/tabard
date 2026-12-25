//! Choosing what an invented design should be like: theme, colours, charge, shape, style, mood.

use super::is_shape_group;
use crate::theme::{self, tones};
use crate::widgets::{self, color, kind_grid, matches, no_pointer, search_box, tile, Kit};
use crate::{icons, inks};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use tabard_core::random::{self, Recipe, MOODS, THEMES};
use tabard_core::{charges, style, shapes, Coat, Document, Ink, Layer, Tincture};

/// Seed of the pictures that stand for themes and moods.
const SAMPLE: u64 = 21;
/// Themes that another seed shows better.
const SAMPLES: &[(&str, u64)] = &[
    ("royal_house", 24), ("scottish_clan", 27), ("polish_herb", 29), ("spanish_realm", 30), ("japanese_mon", 26), ("english_county", 30),
    ("german_city", 24), ("nordic", 26), ("national", 28), ("tricolour", 27), ("african_union", 24), ("island", 22), ("orthodox", 26),
    ("space_agency", 27), ("starfleet", 27), ("cyberpunk", 26), ("football_club", 28), ("sports_team", 28), ("scout_badge", 28),
    ("university", 26), ("guild", 22), ("naval", 29), ("tavern", 23), ("wine_label", 27), ("dwarven", 22), ("orc_warband", 23),
    ("necromancer", 29), ("wizard_school", 28), ("pirate", 22), ("druid", 24),
];
const POPUP: f32 = 336.0;

fn theme_picture(id: &str) -> Document {
    let seed = SAMPLES.iter().find(|s| s.0 == id).map_or(SAMPLE, |s| s.1);
    random::generate(&Recipe { theme: id.into(), complexity: 0.45, strict: true, ..Default::default() }, seed)
}

/// The chosen theme with its picture; opens the theme grid when clicked.
pub fn theme_card(ui: &mut Ui, kit: &mut Kit, recipe: &Recipe, open: &mut bool) {
    let t = tones(ui);
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::click());
    let (name, about) = match THEMES.iter().find(|i| i.id == recipe.theme) {
        Some(i) => (i.name, random::about(i.id)),
        None => ("Any theme", "Every design comes from another world. Choose one to stay in it."),
    };
    let p = ui.painter();
    p.rect(rect, 8.0, if r.hovered() || *open { t.raised } else { t.sunken }, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let pic = Rect::from_min_size(rect.min + vec2(6.0, 6.0), Vec2::splat(64.0));
    if recipe.theme.is_empty() {
        p.text(pic.center(), Align2::CENTER_CENTER, icons::DICE_FIVE, theme::icon(38.0), t.weak);
    } else if let Some(tex) = kit.thumbs.get(&format!("theme:{}", recipe.theme), 150, || theme_picture(&recipe.theme)) {
        paint(ui, &tex, pic);
    }
    let left = pic.max.x + 10.0;
    let width = rect.max.x - left - 26.0;
    let p = ui.painter();
    p.text(pos2(left, rect.min.y + 9.0), Align2::LEFT_TOP, name, theme::heading(17.0), t.text);
    let mut job = egui::text::LayoutJob::simple(about.into(), FontId::proportional(13.5), t.weak, width);
    job.wrap.max_rows = 2;
    p.galley(pos2(left, rect.min.y + 32.0), p.layout_job(job), t.weak);
    let caret = if *open { icons::CARET_UP } else { icons::CARET_DOWN };
    p.text(pos2(rect.max.x - 14.0, rect.center().y), Align2::CENTER_CENTER, caret, theme::icon(15.0), t.weak);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Theme: {name}")));
    if r.on_hover_text(if *open { "Close the list" } else { "Choose a theme" }).clicked() {
        *open = !*open;
    }
}

/// All themes as pictures. True when one was chosen.
pub fn theme_grid(ui: &mut Ui, kit: &mut Kit, recipe: &mut Recipe) -> bool {
    if any_button(ui, "Any theme", recipe.theme.is_empty()) {
        recipe.theme.clear();
        return true;
    }
    match kind_grid(ui, kit, "theme", THEMES, &recipe.theme, &theme_picture) {
        Some(id) => {
            recipe.theme = id;
            true
        }
        None => false,
    }
}

fn paint(ui: &Ui, tex: &egui::TextureHandle, room: Rect) {
    let s = tex.resolution_vec2();
    let s = s * (room.size() / s).min_elem();
    ui.painter().image(tex.id(), Rect::from_center_size(room.center(), s), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

fn any_button(ui: &mut Ui, text: &str, on: bool) -> bool {
    let t = tones(ui);
    let icon = if on { icons::CHECK } else { icons::DICE_FIVE };
    let b = egui::Button::new(format!("{icon}  {text}")).fill(if on { t.raised } else { t.sunken }).min_size(vec2(ui.available_width(), 30.0));
    ui.add(b).clicked()
}

/// The row of small tiles, one for each thing that can be settled beforehand.
pub fn row(ui: &mut Ui, kit: &mut Kit, recipe: &mut Recipe) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let size = ((ui.available_width() - 4.0 * 5.0) / 5.0).min(76.0);
        colours(ui, kit, recipe, size);
        charge(ui, kit, recipe, size);
        shape(ui, kit, recipe, size);
        look(ui, kit, recipe, size);
        mood(ui, kit, recipe, size);
    });
}

struct Wish<'a> {
    label: &'a str,
    icon: &'a str,
    /// Name of what was chosen.
    chosen: Option<String>,
    size: f32,
}

/// Draws one tile of the row. The second value is true when its cross was clicked.
fn wish(ui: &mut Ui, w: Wish, draw: impl FnOnce(&mut Ui, Rect)) -> (Response, bool) {
    let t = tones(ui);
    let (rect, r) = ui.allocate_exact_size(vec2(w.size, w.size + 20.0), Sense::click());
    let pic = Rect::from_min_size(rect.min, Vec2::splat(w.size));
    let on = w.chosen.is_some();
    let line = if on { Stroke::new(1.5, t.accent) } else { Stroke::new(1.0, if r.hovered() { t.weak } else { t.line }) };
    ui.painter().rect(pic, 7.0, if r.hovered() { t.raised } else { t.sunken }, line, StrokeKind::Inside);
    if on {
        draw(ui, pic.shrink(7.0));
    } else {
        ui.painter().text(pic.center(), Align2::CENTER_CENTER, w.icon, theme::icon(24.0), t.weak);
    }
    let ink = if on { t.text } else { t.weak };
    ui.painter().text(pos2(pic.center().x, pic.max.y + 3.0), Align2::CENTER_TOP, w.label, FontId::proportional(13.0), ink);
    let name = w.chosen.unwrap_or_else(|| "any".into());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), format!("{}: {name}", w.label)));
    let mut cleared = false;
    if on {
        let cross = Rect::from_center_size(pic.right_top() + vec2(-9.0, 9.0), Vec2::splat(20.0));
        let c = ui.interact(cross, r.id.with("clear"), Sense::click());
        c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Any {}", w.label.to_lowercase())));
        if ui.rect_contains_pointer(rect) || no_pointer(ui) {
            ui.painter().circle_filled(cross.center(), 9.0, if c.hovered() { t.accent } else { t.panel });
            ui.painter().text(cross.center(), Align2::CENTER_CENTER, icons::X, theme::icon(12.0), if c.hovered() { t.on_accent } else { t.text });
        }
        cleared = c.clicked();
    }
    (r.on_hover_text(format!("{}: {name}", w.label)), cleared)
}

/// Shows `add` in a popup below the tile until it returns true.
fn popup(r: &Response, add: impl FnOnce(&mut Ui) -> bool) {
    Popup::menu(r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(POPUP);
        if add(ui) {
            ui.close();
        }
    });
}

fn scroll<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let high = (ui.ctx().content_rect().height() - 330.0).clamp(200.0, 460.0);
    egui::ScrollArea::vertical().max_height(high).auto_shrink([false, true]).show(ui, add).inner
}

// ---- Colours ----

/// Colour schemes that have proved themselves.
const LIVERIES: &[(&str, &[Tincture])] = &[
    ("Blue and gold", &[Tincture::Azure, Tincture::Or]),
    ("Red and gold", &[Tincture::Gules, Tincture::Or]),
    ("Red and white", &[Tincture::Gules, Tincture::Argent]),
    ("Blue and white", &[Tincture::Azure, Tincture::Argent]),
    ("Green and gold", &[Tincture::Vert, Tincture::Or]),
    ("Green and white", &[Tincture::Vert, Tincture::Argent]),
    ("Black and gold", &[Tincture::Sable, Tincture::Or]),
    ("Black and white", &[Tincture::Sable, Tincture::Argent]),
    ("Purple and gold", &[Tincture::Purpure, Tincture::Or]),
    ("Navy, white and orange", &[Tincture::Navy, Tincture::Argent, Tincture::Orange]),
    ("Red, white and blue", &[Tincture::Gules, Tincture::Argent, Tincture::Azure]),
    ("Black, red and gold", &[Tincture::Sable, Tincture::Gules, Tincture::Or]),
];

/// More would be a paint box, not a livery.
const MOST_COLOURS: usize = 4;

fn colours(ui: &mut Ui, kit: &Kit, recipe: &mut Recipe, size: f32) {
    let names: Vec<String> = recipe.colours.iter().map(|i| i.name()).collect();
    // A style that shows no colours leaves nothing to wish for.
    if let Some(why) = inks::why_locked(&recipe.style).filter(|_| !inks::shows(&recipe.style, true)) {
        recipe.colours.clear();
        ui.add_enabled_ui(false, |ui| wish(ui, Wish { label: "Colours", icon: icons::LOCK_SIMPLE, chosen: None, size }, |_, _| {}).0.on_disabled_hover_text(why));
        return;
    }
    let chosen = (!names.is_empty()).then(|| names.join(", "));
    let (r, clear) = wish(ui, Wish { label: "Colours", icon: icons::PALETTE, chosen, size }, |ui, room| stripes(ui, kit, &recipe.colours, room));
    if clear {
        recipe.colours.clear();
        return;
    }
    popup(&r, |ui| {
        ui.weak("Up to four. The design keeps to them.");
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        egui::Grid::new("wished inks").num_columns(7).show(ui, |ui| {
            for (i, t) in Tincture::ALL.iter().enumerate() {
                tincture(ui, kit, *t, &mut recipe.colours);
                if i % 7 == 6 {
                    ui.end_row();
                }
            }
        });
        ui.weak("Well-tried liveries");
        egui::Grid::new("liveries").num_columns(6).show(ui, |ui| {
            for (i, (name, list)) in LIVERIES.iter().enumerate() {
                let inks: Vec<Ink> = list.iter().map(|t| Ink::T(*t)).collect();
                let (rect, r) = ui.allocate_exact_size(vec2(50.0, 32.0), Sense::click());
                stripes(ui, kit, &inks, rect);
                outline(ui, rect, recipe.colours == inks, r.hovered());
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *name));
                if r.on_hover_text(*name).clicked() {
                    recipe.colours = inks;
                }
                if i % 6 == 5 {
                    ui.end_row();
                }
            }
        });
        any_button(ui, "Any colours", recipe.colours.is_empty()) && {
            recipe.colours.clear();
            true
        }
    });
}

fn tincture(ui: &mut Ui, kit: &Kit, t: Tincture, list: &mut Vec<Ink>) {
    let ink = Ink::T(t);
    let (rect, r) = ui.allocate_exact_size(vec2(42.0, 32.0), Sense::click());
    let on = list.contains(&ink);
    stripes(ui, kit, &[ink], rect);
    outline(ui, rect, on, r.hovered());
    if on {
        let mark = if kit.palette.get(t).luminance() > 0.35 { Color32::BLACK } else { Color32::WHITE };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icons::CHECK, theme::icon(17.0), mark);
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, t.plain()));
    if r.on_hover_text(format!("{} ({})", t.plain(), t.name())).clicked() {
        if on {
            list.retain(|i| *i != ink);
        } else {
            if list.len() == MOST_COLOURS {
                list.remove(0);
            }
            list.push(ink);
        }
    }
}

fn stripes(ui: &Ui, kit: &Kit, inks: &[Ink], room: Rect) {
    let w = room.width() / inks.len().max(1) as f32;
    for (i, ink) in inks.iter().enumerate() {
        let r = Rect::from_min_size(room.min + vec2(i as f32 * w, 0.0), vec2(w, room.height()));
        ui.painter().rect_filled(r, 0.0, color(kit.palette.resolve(*ink)));
    }
}

fn outline(ui: &Ui, rect: Rect, on: bool, hovered: bool) {
    let t = tones(ui);
    let line = if on { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, if hovered { t.text } else { t.line }) };
    ui.painter().rect_stroke(rect, 2.0, line, StrokeKind::Outside);
}

// ---- Charge ----

fn charge_picture(id: &str) -> Document {
    let mut d = Document::new(id, "square", Coat::plain("azure").with(Layer::charge(id, "or").at(0.5, 0.5, 0.86)));
    d.style.frame = "none".into();
    d.background.margin = 0.0;
    d
}

fn charge(ui: &mut Ui, kit: &mut Kit, recipe: &mut Recipe, size: f32) {
    let chosen = charges::get(&recipe.charge).map(|c| c.name.clone());
    let (r, clear) = wish(ui, Wish { label: "Charge", icon: icons::PAW_PRINT, chosen, size }, |ui, room| {
        if let Some(tex) = kit.thumbs.get(&format!("charge:{}", recipe.charge), 160, || charge_picture(&recipe.charge)) {
            paint(ui, &tex, room);
        }
    });
    if clear {
        recipe.charge.clear();
        return;
    }
    popup(&r, |ui| {
        if any_button(ui, "Any charge", recipe.charge.is_empty()) {
            recipe.charge.clear();
            return true;
        }
        let query = search_box(ui, "wished charge");
        let list: Vec<_> = charges::all().iter().filter(|c| matches(&query, &[&c.name, &c.tags, &c.group])).collect();
        if list.is_empty() {
            ui.weak("No charge of that name. Try a simpler word, such as “bird” or “tool”.");
        }
        let (cols, gap) = (4, 6.0);
        let side = (POPUP - 10.0 - gap * (cols - 1) as f32) / cols as f32;
        let mut done = false;
        egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, true]).show_rows(ui, side + 20.0, list.len().div_ceil(cols), |ui, rows| {
            for r in rows {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for c in list.iter().skip(r * cols).take(cols) {
                        let tex = kit.thumbs.get(&format!("charge:{}", c.id), 160, || charge_picture(&c.id));
                        if tile(ui, tex.as_ref(), &c.name, side, recipe.charge == c.id).clicked() {
                            recipe.charge = c.id.clone();
                            done = true;
                        }
                    }
                });
            }
        });
        done
    });
}

// ---- Shape, style and mood ----

fn shape_picture(id: &str) -> Document {
    Document::new(id, id, Coat::plain("azure"))
}

fn shape(ui: &mut Ui, kit: &mut Kit, recipe: &mut Recipe, size: f32) {
    let group = shapes::ALL.iter().find(|i| is_shape_group(i.group, &recipe.shape));
    let one = shapes::ALL.iter().find(|i| i.id == recipe.shape);
    let chosen = one.map(|i| i.name.to_string()).or(group.map(|i| format!("any of the {}", i.group.to_lowercase())));
    let drawn = one.or(group).map_or("heater", |i| i.id);
    let (r, clear) = wish(ui, Wish { label: "Shape", icon: icons::SHIELD, chosen, size }, |ui, room| {
        if let Some(tex) = kit.thumbs.get(&format!("wished shape:{drawn}"), 150, || shape_picture(drawn)) {
            paint(ui, &tex, room);
        }
    });
    if clear {
        recipe.shape.clear();
        return;
    }
    popup(&r, |ui| {
        if any_button(ui, "Any shape", recipe.shape.is_empty()) {
            recipe.shape.clear();
            return true;
        }
        let mut groups: Vec<&str> = shapes::ALL.iter().map(|i| i.group).collect();
        groups.dedup();
        let mut done = false;
        ui.horizontal_wrapped(|ui| {
            for g in groups {
                if ui.selectable_label(is_shape_group(g, &recipe.shape), g).on_hover_text(format!("Any of the {}", g.to_lowercase())).clicked() {
                    recipe.shape = g.to_lowercase();
                    done = true;
                }
            }
        });
        if let Some(id) = scroll(ui, |ui| kind_grid(ui, kit, "wished shape", shapes::ALL, &recipe.shape, &shape_picture)) {
            recipe.shape = id;
            done = true;
        }
        done
    });
}

fn style_picture(id: &str) -> Document {
    let mut d = Document::new(id, "heater", Coat::divided("per_pale", vec!["azure".into(), "gules".into()]).with(Layer::charge("lion_rampant", "or").at(0.5, 0.47, 0.8)));
    d.style.kind = id.into();
    d
}

fn look(ui: &mut Ui, kit: &mut Kit, recipe: &mut Recipe, size: f32) {
    let w = Wish { label: "Style", icon: icons::PAINT_BRUSH, chosen: named(style::ALL, &recipe.style), size };
    one_of(ui, kit, w, style::ALL, &mut recipe.style, &style_picture);
}

fn mood_picture(id: &str) -> Document {
    random::generate(&Recipe { theme: "medieval_knight".into(), mood: id.into(), shape: "heater".into(), complexity: 0.3, strict: true, ..Default::default() }, SAMPLE)
}

fn mood(ui: &mut Ui, kit: &mut Kit, recipe: &mut Recipe, size: f32) {
    let w = Wish { label: "Mood", icon: icons::MOON, chosen: named(MOODS, &recipe.mood), size };
    one_of(ui, kit, w, MOODS, &mut recipe.mood, &mood_picture);
}

fn named(list: &[tabard_core::Info], id: &str) -> Option<String> {
    list.iter().find(|i| i.id == id).map(|i| i.name.into())
}

/// A wish that is one entry of a registry.
fn one_of(ui: &mut Ui, kit: &mut Kit, w: Wish, list: &'static [tabard_core::Info], value: &mut String, make: &dyn Fn(&str) -> Document) {
    let label = w.label.to_lowercase();
    let salt = format!("wished {label}");
    let (r, clear) = wish(ui, w, |ui, room| {
        if let Some(tex) = kit.thumbs.get(&format!("{salt}:{value}"), 150, || make(value)) {
            paint(ui, &tex, room);
        }
    });
    if clear {
        value.clear();
        return;
    }
    popup(&r, |ui| {
        if any_button(ui, &format!("Any {label}"), value.is_empty()) {
            value.clear();
            return true;
        }
        match scroll(ui, |ui| kind_grid(ui, kit, &salt, list, value, make)) {
            Some(id) => {
                *value = id;
                true
            }
            None => false,
        }
    });
}

/// How rich, how strict and how much around the shield.
pub fn settings(ui: &mut Ui, recipe: &mut Recipe) {
    let rich = tabard_core::random::takes_richness(recipe);
    ui.add_enabled_ui(rich, |ui| widgets::slider(ui, "Richness", &mut recipe.complexity, 0.0..=1.0, 0.5))
        .response
        .on_disabled_hover_text("Designs of this theme are all equally rich. Tick “Full achievement” to add more around them.");
    ui.horizontal(|ui| {
        ui.checkbox(&mut recipe.strict, "Rule of tincture")
            .on_hover_text("Gold and white only on colours, colours only on gold and white. Without it the colours get bolder.");
        let dressed = tabard_core::random::takes_achievement(recipe);
        ui.add_enabled(dressed || recipe.achievement, egui::Checkbox::new(&mut recipe.achievement, "Full achievement"))
            .on_disabled_hover_text("Designs of this theme stand alone, with nothing round them.")
            .on_hover_text("Adds helm, crest, supporters and motto, all in keeping with the design.");
    });
}
