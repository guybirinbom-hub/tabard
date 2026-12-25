//! Controls shared by the panels.

use crate::carry::{self, What};
use crate::controls::{self, Unit};
use crate::fingerprint::fingerprint;
use crate::preview::Thumbs;
use crate::theme::{self, tones};
use crate::{icons, inks, studio::name_in};
use eframe::egui::{
    self, pos2, vec2, Color32, Popup, PopupCloseBehavior, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    TextureHandle, Ui, Vec2,
};
use std::sync::Arc;
use tabard_core::{palettes, patterns, Coat, Document, Fill, Info, Ink, Palette, Rgb};

/// Width of the label column in rows of controls.
pub const LABEL: f32 = 92.0;

/// What pickers need besides the value they edit.
pub struct Kit<'a> {
    pub thumbs: &'a mut Thumbs,
    pub palette: Palette,
}

pub fn color(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

/// Whether fingers are used, or nothing points at anything. Fingers do not point, so buttons that
/// otherwise wait for the pointer have to be shown then.
pub fn no_pointer(ui: &Ui) -> bool {
    ui.input(|i| i.any_touches() || !i.pointer.has_pointer())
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

/// Sets the width of a dialog, less where a phone has no room for it.
pub fn dialog_width(ui: &mut Ui, width: f32) {
    ui.set_width(width.min(ui.ctx().content_rect().width() - 56.0));
}

/// For menus and small windows, which scroll where the screen is too low for them.
pub fn scrolled<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = ui.ctx().content_rect().height() - 40.0;
    egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, add).inner
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).font(theme::heading(18.0)));
}

/// Collapsible group of controls that remembers its state.
pub fn section<R>(ui: &mut Ui, title: &str, open: bool, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let r = egui::CollapsingHeader::new(RichText::new(title).font(theme::heading(17.0)))
        .default_open(open || (cfg!(test) && ui.data(|d| d.get_temp(egui::Id::unique("open all")).unwrap_or(false))))
        .show_unindented(ui, |ui| {
            ui.add_space(2.0);
            let r = add(ui);
            ui.add_space(8.0);
            r
        });
    r.body_returned
}

/// Text laid out on one line, with an ellipsis if it would be wider than `width`.
pub fn one_line(ui: &Ui, text: &str, size: f32, color: Color32, width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), egui::FontId::proportional(size), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Label on the left, control filling the rest of the row.
pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        controls::row_label(ui, label, false);
        add(ui)
    })
    .inner
}

/// [`row`] for a control as tall as [`picture_button`], with the label beside its middle.
pub fn picture_row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 38.0;
        row(ui, label, add)
    })
    .inner
}

/// Labelled slider; a click on the label resets to `home`.
pub fn slider(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, home: f64) -> bool {
    controls::amount(ui, label, v, range, home, Unit::Plain)
}

pub fn count(ui: &mut Ui, label: &str, v: &mut u32, range: std::ops::RangeInclusive<u32>) -> bool {
    controls::stepper(ui, label, v, range)
}

// ---- Colour ----

/// Swatch that opens the colour picker. True when the ink changed.
pub fn ink_button(ui: &mut Ui, palette: &Palette, ink: &mut Ink) -> bool {
    inks::button(ui, palette, ink)
}

/// Ink that may be left to the design: "Automatic" until it is clicked.
pub fn optional_ink(ui: &mut Ui, palette: &Palette, ink: &mut Option<Ink>, start: Ink) -> bool {
    match ink {
        Some(i) => {
            let changed = ink_button(ui, palette, i);
            let free = inks::locked(ui.ctx()).is_none();
            if free && controls::small_icon(ui, icons::X, "Back to automatic", true).clicked() {
                *ink = None;
                return true;
            }
            changed
        }
        None if inks::locked(ui.ctx()).is_some() => ink_button(ui, palette, &mut start.clone()),
        None => {
            let hit = ui.button("Automatic").on_hover_text("Click to choose this colour yourself").clicked();
            if hit {
                *ink = Some(start);
            }
            hit
        }
    }
}

/// Solid colour, pattern or gradient with their options.
pub fn fill_editor(ui: &mut Ui, kit: &mut Kit, label: &str, fill: &mut Fill) -> bool {
    let before = fill.clone();
    row(ui, label, |ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let inks = fill.inks_mut();
        let width = if inks.len() > 1 { 32.0 } else { 46.0 };
        for ink in inks {
            inks::button_of(ui, &kit.palette, ink, width);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut kind = fill_kind(fill);
            if controls::choice(ui, &mut kind, FILL_KINDS) {
                *fill = with_kind(fill, kind);
            }
        });
    });
    fill_options(ui, kit, fill);
    *fill != before
}

/// Listed from right to left, the way the row is laid out.
const FILL_KINDS: &[(u8, &str, &str)] = &[
    (2, icons::GRADIENT, "Gradient from one colour to another"),
    (1, icons::CHECKERBOARD, "Fur or pattern in two colours"),
    (0, icons::DROP, "One colour"),
];

fn fill_kind(fill: &Fill) -> u8 {
    match fill {
        Fill::Solid { .. } => 0,
        Fill::Pattern { .. } => 1,
        Fill::Gradient { .. } => 2,
    }
}

fn with_kind(fill: &Fill, kind: u8) -> Fill {
    let a = fill.main_ink();
    // Black on white is ermine as everybody knows it.
    let dark = if kind == 1 { "sable" } else { "azure" };
    let partner = if crate::several::is_metal(a) { dark } else { "argent" };
    let b = fill.inks().get(1).copied().unwrap_or_else(|| partner.into());
    match kind {
        0 => Fill::from(a),
        1 => Fill::pattern("ermine", a, b),
        _ => Fill::Gradient { a, b, angle: 0.0, radial: false },
    }
}

fn fill_options(ui: &mut Ui, kit: &mut Kit, fill: &mut Fill) {
    match fill {
        Fill::Solid { .. } => {}
        Fill::Pattern { kind, a, b, scale, angle } => {
            let inks = (*a, *b);
            if pattern_picker(ui, kit, kind, inks) {
                // Named furs have colours of their own: ermine is black on white.
                if let Some((x, y)) = fur_inks(kind) {
                    (*a, *b) = (x, y);
                }
            }
            controls::amount(ui, "Scale", scale, 0.2..=4.0, 1.0, Unit::Percent);
            controls::angle(ui, "Turned", angle);
        }
        Fill::Gradient { angle, radial, .. } => {
            row(ui, "Runs", |ui| {
                controls::choice(ui, radial, &[(false, "Across", "In a straight line"), (true, "Outwards", "From the centre to the edge")]);
            });
            if !*radial {
                controls::angle(ui, "Turned", angle);
            }
        }
    }
}

/// The fixed tinctures of a named fur; `None` for patterns that go with any colours.
fn fur_inks(kind: &str) -> Option<(Ink, Ink)> {
    let fur = tabard_core::util::find(patterns::ALL, kind).is_some_and(|i| matches!(i.group, "Ermines" | "Vairs"));
    patterns::default_inks(kind).filter(|_| fur)
}

fn pattern_picker(ui: &mut Ui, kit: &mut Kit, kind: &mut String, (a, b): (Ink, Ink)) -> bool {
    let palette = kit.palette.clone();
    kind_picker(ui, kit, "Pattern", patterns::ALL, kind, &|id| {
        let (a, b) = fur_inks(id).unwrap_or((a, b));
        Document { palette: palette.clone(), ..plain_sample(Coat::plain(Fill::pattern(id, a, b))) }
    })
}

/// A coat on a plain square, for showing patterns and lines without a frame in the way.
pub fn plain_sample(coat: Coat) -> Document {
    let mut d = Document::new("sample", "square", coat);
    d.style.frame = "none".into();
    d.background.margin = 0.0;
    d
}

// ---- Choosing kinds by picture ----

/// Clickable picture with a caption.
pub fn tile(ui: &mut Ui, tex: Option<&TextureHandle>, name: &str, size: f32, selected: bool) -> Response {
    captioned(ui, tex, name, size, selected, 1)
}

const CAPTION: f32 = 12.5;

fn caption(ui: &Ui, name: &str, size: f32, ink: Color32, lines: usize) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(name.to_owned(), theme::bold(CAPTION), ink, size - 2.0);
    job.wrap.max_rows = lines;
    job.halign = egui::Align::Center;
    ui.painter().layout_job(job)
}

/// [`tile`] with room for a caption of several lines.
fn captioned(ui: &mut Ui, tex: Option<&TextureHandle>, name: &str, size: f32, selected: bool, lines: usize) -> Response {
    let t = tones(ui);
    // Also senses drags, so that callers can let it be dropped on the canvas; see `carry::offer`.
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size + 4.0 + 16.0 * lines as f32), Sense::click_and_drag());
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
        p.galley(pos2(pic.center().x, pic.max.y + 2.0), caption(ui, name, size, ink, lines), ink);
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
    carried_grid(ui, kit, salt, list, current, make, None, None)
}

/// [`kind_grid`] whose tiles can also be dragged onto the canvas as whatever `cargo` makes of them.
/// `version`: a number that changes whenever some of the pictures do.
#[allow(clippy::too_many_arguments)]
pub fn carried_grid(
    ui: &mut Ui,
    kit: &mut Kit,
    salt: &str,
    list: &[Info],
    current: &str,
    make: &dyn Fn(&str) -> Document,
    version: Option<u64>,
    cargo: Option<&dyn Fn(&str) -> What>,
) -> Option<String> {
    let mut chosen = None;
    // All pictures of a grid show the same design in different kinds, so two stand for all: the first
    // may be one with colours of its own, such as ermine.
    let version = version.unwrap_or_else(|| {
        let one = |i: Option<&Info>| i.map_or(0, |i| fingerprint(&make(i.id)));
        crate::fingerprint::of(&(one(list.first()), one(list.last())))
    });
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
        let mates = hits[i..].iter().take(cols as usize).take_while(|k| k.group == group);
        let lines = mates.map(|k| caption(ui, k.name, size, Color32::WHITE, 3).rows.len()).max().unwrap_or(1);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let mut n = 0;
            while i < hits.len() && hits[i].group == group && n < cols as usize {
                let k = hits[i];
                // Only ask for pictures that can be seen.
                let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                let tex = seen.then(|| kit.thumbs.live(&format!("{salt}:{}", k.id), version, 150, || make(k.id))).flatten();
                let resp = captioned(ui, tex.as_ref(), k.name, size, k.id == current, lines);
                if resp.clicked() {
                    chosen = Some(k.id.to_string());
                }
                if let Some(cargo) = cargo {
                    carry::offer(&resp, tex, || cargo(k.id));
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
    picture_row(ui, label, |ui| {
        let slot = format!("{label}:now:{:?}", ui.scope_id());
        let doc = make(current);
        let tex = kit.thumbs.live(&slot, fingerprint(&doc), 96, || doc);
        let b = picture_button(ui, tex.as_ref(), &name_in(list, current));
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

/// Wide button showing the current choice: picture, name, arrow.
pub fn picture_button(ui: &mut Ui, tex: Option<&TextureHandle>, name: &str) -> Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let p = ui.painter();
    p.rect(rect, 6.0, t.raised, Stroke::new(1.0, if resp.hovered() { t.weak } else { Color32::TRANSPARENT }), StrokeKind::Inside);
    let pic = Rect::from_min_size(rect.min + vec2(3.0, 3.0), Vec2::splat(32.0));
    p.rect_filled(pic, 4.0, t.sunken);
    if let Some(tex) = tex {
        picture(p, tex, pic.shrink(2.0));
    }
    let g = one_line(ui, name, 14.5, t.text, rect.width() - 62.0);
    p.galley(pos2(pic.max.x + 8.0, rect.center().y - g.size().y / 2.0), g, t.text);
    p.text(rect.right_center() - vec2(13.0, 0.0), egui::Align2::CENTER_CENTER, icons::CARET_DOWN, theme::icon(13.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, name));
    resp
}

/// Draws a picture as large as fits into `area`.
pub fn picture(p: &egui::Painter, tex: &TextureHandle, area: Rect) {
    let s = tex.resolution_vec2();
    let k = (area.width() / s.x).min(area.height() / s.y);
    p.image(tex.id(), Rect::from_center_size(area.center(), s * k), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// A line for typing what to look for, behind a magnifying glass.
pub fn search_field<'a>(query: &'a mut String, hint: &str) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(query).prefix(RichText::new(icons::MAGNIFYING_GLASS).weak()).hint_text(hint)
}

/// Search field that keeps its text under `salt`.
pub fn search_box(ui: &mut Ui, salt: &str) -> String {
    let id = egui::Id::unique(("search", salt));
    let mut q = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let field = ui.add(search_field(&mut q, "Search").desired_width(f32::INFINITY));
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

pub fn all_palettes() -> &'static [Palette] {
    static P: std::sync::OnceLock<Vec<Palette>> = std::sync::OnceLock::new();
    P.get_or_init(palettes::all)
}
