//! Controls shared by the panels.

use crate::preview::Thumbs;
use crate::theme::{self, tones};
use crate::{icons, studio::name_in};
use eframe::egui::{
    self, pos2, vec2, Color32, Popup, PopupCloseBehavior, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    TextureHandle, Ui, Vec2,
};
use tabard_core::{palettes, patterns, Coat, Document, Fill, Info, Ink, Palette, Rgb, Tincture};

/// What pickers need besides the value they edit.
pub struct Kit<'a> {
    pub thumbs: &'a mut Thumbs,
    pub palette: Palette,
}

pub fn color(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

/// A row in a menu; closes the menu when chosen.
pub fn menu_item(ui: &mut Ui, icon: &str, text: &str, enabled: bool) -> bool {
    let b = egui::Button::new(format!("{icon}  {text}")).frame_when_inactive(false).min_size(vec2(ui.available_width(), 28.0));
    let hit = ui.add_enabled(enabled, b).clicked();
    if hit {
        ui.close();
    }
    hit
}

pub fn icon_button(ui: &mut Ui, icon: &str, tip: &str) -> Response {
    icon_button_if(ui, icon, tip, true)
}

pub fn icon_button_if(ui: &mut Ui, icon: &str, tip: &str, enabled: bool) -> Response {
    let b = egui::Button::new(RichText::new(icon).font(theme::icon(18.0))).frame_when_inactive(false).min_size(vec2(30.0, 30.0));
    let r = ui.add_enabled(enabled, b);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tip));
    r.on_hover_text(tip).on_disabled_hover_text(tip)
}

/// Icon button that stays lit while `on`.
pub fn toggle(ui: &mut Ui, on: &mut bool, icon: &str, tip: &str) -> Response {
    let b = egui::Button::new(RichText::new(icon).font(theme::icon(18.0))).selected(*on).frame_when_inactive(*on).min_size(vec2(30.0, 30.0));
    let r = ui.add(b).on_hover_text(tip);
    if r.clicked() {
        *on = !*on;
    }
    r
}

/// The one filled button of a panel.
pub fn primary(ui: &mut Ui, text: impl Into<String>) -> Response {
    let t = tones(ui);
    ui.add(egui::Button::new(RichText::new(text).color(t.on_accent).font(theme::bold(15.0))).fill(t.accent).min_size(vec2(0.0, 32.0)))
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).font(theme::heading(18.0)));
}

/// Collapsible group of controls that remembers its state.
pub fn section<R>(ui: &mut Ui, title: &str, open: bool, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let r = egui::CollapsingHeader::new(RichText::new(title).font(theme::heading(17.0)))
        .default_open(open)
        .show_unindented(ui, |ui| {
            ui.add_space(2.0);
            let r = add(ui);
            ui.add_space(8.0);
            r
        });
    r.body_returned
}

/// Label on the left, control filling the rest of the row.
pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(92.0, 26.0), Sense::hover());
        let c = tones(ui).weak;
        ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(14.5), c);
        add(ui)
    })
    .inner
}

/// Labelled slider; double-click resets to `home`.
pub fn slider(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, home: f64) -> bool {
    row(ui, label, |ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 62.0).max(60.0);
        let r = ui.add(egui::Slider::new(v, range).max_decimals(2));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, label));
        if r.double_clicked() {
            *v = home;
            return true;
        }
        r.changed()
    })
}

pub fn count(ui: &mut Ui, label: &str, v: &mut u32, range: std::ops::RangeInclusive<u32>) -> bool {
    row(ui, label, |ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 62.0).max(60.0);
        ui.add(egui::Slider::new(v, range)).changed()
    })
}

// ---- Colour ----

/// Swatch that opens a colour popup. True when the ink changed.
pub fn ink_button(ui: &mut Ui, palette: &Palette, ink: &mut Ink) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(46.0, 26.0), Sense::click());
    swatch(ui, rect, palette.resolve(*ink), resp.hovered());
    crate::help::focus_ring(ui, &resp, 5.0);
    let name = ink.name();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColorWell, true, &name));
    let resp = resp.on_hover_text(name);
    Popup::menu(&resp)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| ink_grid(ui, palette, ink))
        .is_some_and(|r| r.inner)
}

/// Optional ink: a tick box, then the swatch.
pub fn optional_ink(ui: &mut Ui, palette: &Palette, ink: &mut Option<Ink>, start: Ink) -> bool {
    let mut on = ink.is_some();
    let mut changed = ui.checkbox(&mut on, "").on_hover_text("Choose this colour yourself").changed();
    if changed {
        *ink = on.then_some(start);
    }
    match ink {
        Some(i) => changed |= ink_button(ui, palette, i),
        None => {
            ui.weak("Automatic");
        }
    }
    changed
}

fn swatch(ui: &Ui, rect: Rect, c: Rgb, lit: bool) {
    let t = tones(ui);
    let line = if lit { t.text } else { t.line };
    ui.painter().rect(rect, 5.0, color(c), Stroke::new(1.0, line), StrokeKind::Inside);
}

/// All tinctures plus a free colour picker.
pub fn ink_grid(ui: &mut Ui, palette: &Palette, ink: &mut Ink) -> bool {
    let mut changed = false;
    ui.set_width(268.0);
    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
    egui::Grid::new("inks").num_columns(5).show(ui, |ui| {
        for (i, tin) in Tincture::ALL.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(vec2(48.0, 34.0), Sense::click());
            swatch(ui, rect, palette.get(*tin), resp.hovered());
            if *ink == Ink::T(*tin) {
                let c = palette.get(*tin);
                let mark = if c.luminance() > 0.35 { Color32::BLACK } else { Color32::WHITE };
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, icons::CHECK, theme::icon(18.0), mark);
            }
            if resp.on_hover_text(format!("{} ({})", tin.name(), tin.plain())).clicked() {
                *ink = Ink::T(*tin);
                changed = true;
            }
            if i % 5 == 4 {
                ui.end_row();
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.weak("Any colour");
        let c = palette.resolve(*ink);
        let mut rgb = [c.0, c.1, c.2];
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *ink = Ink::Custom(Rgb(rgb[0], rgb[1], rgb[2]));
            changed = true;
        }
        let id = ui.scope_id().with("hex");
        let mut hex = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| c.css());
        let r = ui.add(egui::TextEdit::singleline(&mut hex).desired_width(78.0));
        if r.changed() {
            if let Some(c) = Rgb::parse(&hex) {
                *ink = Ink::Custom(c);
                changed = true;
            }
        }
        ui.data_mut(|d| {
            if r.has_focus() {
                d.insert_temp(id, hex);
            } else {
                d.remove::<String>(id);
            }
        });
    });
    changed
}

/// Solid colour, pattern or gradient with their options.
pub fn fill_editor(ui: &mut Ui, kit: &mut Kit, label: &str, fill: &mut Fill) -> bool {
    let mut changed = false;
    row(ui, label, |ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (a, b) = match *fill {
            Fill::Solid { ink } => (ink, if ink == Ink::from("argent") { "azure".into() } else { "argent".into() }),
            Fill::Pattern { a, b, .. } | Fill::Gradient { a, b, .. } => (a, b),
        };
        for ink in fill.inks_mut() {
            changed |= ink_button(ui, &kit.palette, ink);
        }
        let kind = match fill {
            Fill::Solid { .. } => "Solid",
            Fill::Pattern { .. } => "Pattern",
            Fill::Gradient { .. } => "Gradient",
        };
        egui::ComboBox::from_id_salt((label, "fill")).selected_text(kind).width(ui.available_width().min(110.0)).show_ui(ui, |ui| {
            let mut choose = |ui: &mut Ui, name: &str, make: &dyn Fn() -> Fill| {
                if ui.selectable_label(kind == name, name).clicked() && kind != name {
                    *fill = make();
                    changed = true;
                }
            };
            choose(ui, "Solid", &|| Fill::from(a));
            choose(ui, "Pattern", &|| Fill::pattern("ermine", a, b));
            choose(ui, "Gradient", &|| Fill::Gradient { a, b, angle: 0.0, radial: false });
        });
    });
    match fill {
        Fill::Solid { .. } => {}
        Fill::Pattern { kind, a, b, scale, angle } => {
            let (a, b) = (*a, *b);
            changed |= kind_picker(ui, kit, "Pattern", patterns::ALL, kind, &|id| {
                Document::new(id, "square", Coat::plain(Fill::pattern(id, a, b)))
            });
            changed |= slider(ui, "Scale", scale, 0.2..=4.0, 1.0);
            changed |= slider(ui, "Angle", angle, -90.0..=90.0, 0.0);
        }
        Fill::Gradient { angle, radial, .. } => {
            changed |= ui.checkbox(radial, "From the centre outwards").changed();
            if !*radial {
                changed |= slider(ui, "Angle", angle, -180.0..=180.0, 0.0);
            }
        }
    }
    changed
}

// ---- Choosing kinds by picture ----

/// Clickable picture with a caption.
pub fn tile(ui: &mut Ui, tex: Option<&TextureHandle>, name: &str, size: f32, selected: bool) -> Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size + 20.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let pic = Rect::from_min_size(rect.min, Vec2::splat(size));
        let line = if selected { Stroke::new(2.0, t.accent) } else if resp.hovered() { Stroke::new(1.0, t.weak) } else { Stroke::NONE };
        p.rect(pic, 6.0, if resp.hovered() { t.raised } else { t.sunken }, line, StrokeKind::Inside);
        if let Some(tex) = tex {
            let s = tex.resolution_vec2();
            let s = s * ((size - 10.0) / s.max_elem());
            p.image(tex.id(), Rect::from_center_size(pic.center(), s), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        let ink = if selected { t.text } else { t.weak };
        let mut job = egui::text::LayoutJob::simple_singleline(name.into(), egui::FontId::proportional(12.5), ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(size - 2.0);
        let g = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(pos2(pic.center().x - g.size().x / 2.0, pic.max.y + 2.0), g, ink);
    }
    crate::help::focus_ring(ui, &resp, 6.0);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    resp.on_hover_text(name)
}

/// Searchable grid of a registry with group headings. Returns the id that was clicked.
pub fn kind_grid(
    ui: &mut Ui,
    kit: &mut Kit,
    salt: &str,
    list: &[Info],
    current: &str,
    make: &dyn Fn(&str) -> Document,
) -> Option<String> {
    let mut chosen = None;
    let query = if list.len() > 12 { search_box(ui, salt) } else { String::new() };
    let mut group = "";
    let cols = ((ui.available_width() + 6.0) / 82.0).floor().max(2.0);
    let size = (ui.available_width() + 6.0) / cols - 6.0;
    let hits: Vec<&Info> = list.iter().filter(|i| matches(&query, &[i.name, i.id, i.group])).collect();
    if hits.is_empty() {
        ui.weak("Nothing found.");
    }
    let mut i = 0;
    while i < hits.len() {
        if hits[i].group != group {
            group = hits[i].group;
            ui.weak(group);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let mut n = 0;
            while i < hits.len() && hits[i].group == group && n < cols as usize {
                let k = hits[i];
                // Only ask for pictures that can be seen.
                let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                let tex = seen.then(|| kit.thumbs.get(&format!("{salt}:{}", k.id), 150, || make(k.id))).flatten();
                if tile(ui, tex.as_ref(), k.name, size, k.id == current).clicked() {
                    chosen = Some(k.id.to_string());
                }
                n += 1;
                i += 1;
            }
        });
    }
    chosen
}

/// Row with the current kind's name that opens a [`kind_grid`] popup.
pub fn kind_picker(
    ui: &mut Ui,
    kit: &mut Kit,
    label: &str,
    list: &[Info],
    current: &mut String,
    make: &dyn Fn(&str) -> Document,
) -> bool {
    row(ui, label, |ui| {
        let text = format!("{}  {}", name_in(list, current), icons::CARET_DOWN);
        let b = ui.add(egui::Button::new(text).truncate().min_size(vec2(ui.available_width(), 28.0)));
        Popup::menu(&b)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(350.0);
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    let hit = kind_grid(ui, kit, label, list, current, make);
                    if let Some(id) = hit {
                        *current = id;
                        ui.close();
                        return true;
                    }
                    false
                }).inner
            })
            .is_some_and(|r| r.inner)
    })
}

/// Search field that keeps its text under `salt`.
pub fn search_box(ui: &mut Ui, salt: &str) -> String {
    let id = egui::Id::unique(("search", salt));
    let mut q = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let field = ui.add(egui::TextEdit::singleline(&mut q).hint_text(format!("{}  Search", icons::MAGNIFYING_GLASS)).desired_width(f32::INFINITY));
    // In a popup, typing searches at once.
    if ui.layer_id().order == egui::Order::Foreground && ui.memory(|m| m.focused().is_none()) {
        field.request_focus();
    }
    ui.data_mut(|d| d.insert_temp(id, q.clone()));
    q
}

/// Every word of the query occurs in one of the texts.
pub fn matches(query: &str, texts: &[&str]) -> bool {
    query.split_whitespace().all(|w| {
        let w = w.to_lowercase();
        texts.iter().any(|t| t.to_lowercase().contains(&w))
    })
}

/// Picks one of the built-in palettes.
pub fn palette_strip(ui: &mut Ui, p: &Palette, selected: bool) -> Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    let inks = [Tincture::Or, Tincture::Argent, Tincture::Gules, Tincture::Azure, Tincture::Vert, Tincture::Purpure, Tincture::Sable];
    let w = 18.0;
    let painter = ui.painter();
    if selected || resp.hovered() {
        painter.rect_filled(rect, 5.0, t.raised);
    }
    for (i, c) in inks.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + vec2(6.0 + i as f32 * w, 6.0), vec2(w, 18.0));
        painter.rect_filled(r, 0.0, color(p.get(*c)));
    }
    let x = rect.min.x + 16.0 + inks.len() as f32 * w;
    painter.text(pos2(x, rect.center().y), egui::Align2::LEFT_CENTER, &p.name, egui::FontId::proportional(14.5), if selected { t.text } else { t.weak });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, &p.name));
    resp
}

pub fn all_palettes() -> &'static [Palette] {
    static P: std::sync::OnceLock<Vec<Palette>> = std::sync::OnceLock::new();
    P.get_or_init(palettes::all)
}
