//! Lettering: ready styles, the user's words in every font, paths, and signs to insert.

use super::charges::{on_field, paint_picture, small_tile};
use super::field::hold_still;
use super::inspector::stroke;
use crate::app::App;
use crate::controls::{amount, choice, small_icon, Unit};
use crate::library::{flip, trimmed, with_site, Livery};
use crate::several::coat_geom;
use crate::studio::{name_in, Selection};
use crate::theme::{self, tones};
use crate::widgets::{heading, icon_button, ink_button, row, section};
use crate::icons;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, RichText, Sense, StrokeKind, Ui};
use std::collections::HashMap;
use tabard_core::{lint, text, Ink, Layer, LayerKind, Rgb, Stroke, TextItem, Transform};

#[derive(Default)]
pub struct State {
    /// Choosing a font instead of editing.
    fonts_open: bool,
    group: Option<&'static str>,
    script: Option<&'static str>,
    favourites_only: bool,
    /// The field for words that last had the cursor, and where in it, to insert signs there.
    cursor: Option<(egui::Id, usize)>,
    /// A text was just added: what one types next replaces its words. The number of frames left to
    /// move the cursor there, as a window that is closing may hold on to it.
    fresh: u8,
    /// Texts that were made smaller to fit, by id and the bits of the size they got: the size they
    /// would have with fewer words.
    shrunk: HashMap<(u64, u64), f64>,
    /// The text that is being written, its place and wanted size, and the bands it stands on. While
    /// its words change this stays, as a single letter may lie on a band that the words merely cross.
    stands: Option<(u64, Transform, Vec<u64>)>,
    /// What there is to say about the size of a text, and the state of the design it is about.
    fit: Option<((u64, u64, bool), Fit)>,
}

impl State {
    /// The size that a text of this size would have if there were room for it.
    fn wanted(&self, id: u64, size: f64) -> f64 {
        self.shrunk.get(&(id, size.to_bits())).copied().unwrap_or(size)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Fit {
    Good,
    /// It fits because it was made much smaller.
    Small,
    CutOff,
}

/// One line of a ready style: words, font, x, y, size, path, bend.
type Line = (&'static str, &'static str, f64, f64, f64, &'static str, f64);

const STYLES: &[(&str, &[Line])] = &[
    ("Plain line", &[("Your words", "cinzel", 0.5, 0.5, 0.11, "straight", 0.4)]),
    ("Motto below", &[("SEMPER FIDELIS", "cinzel", 0.5, 0.84, 0.085, "arc_down", 0.42)]),
    ("Motto above", &[("SEMPER FIDELIS", "cinzel", 0.5, 0.2, 0.085, "arc_up", 0.42)]),
    ("Seal legend", &[
        ("✠ SIGILLVM ✠", "cinzel", 0.5, 0.5, 0.09, "circle_top", 0.38),
        ("CIVITATIS", "cinzel", 0.5, 0.5, 0.09, "circle_bottom", 0.38),
    ]),
    ("Legend all round", &[("✠ SIGILLVM COMMVNE CIVITATIS", "uncial_antiqua", 0.5, 0.5, 0.085, "circle_full", 0.38)]),
    ("Club and year", &[
        ("RIVERSIDE", "graduate", 0.5, 0.43, 0.13, "arch", 0.45),
        ("ROWING CLUB", "graduate", 0.5, 0.59, 0.065, "straight", 0.4),
        ("1893", "graduate", 0.5, 0.74, 0.11, "straight", 0.4),
    ]),
    ("Runes", &[("Your words", "futhark", 0.5, 0.5, 0.13, "straight", 0.4)]),
    ("Viking letters", &[("VALHALLA", "carved", 0.5, 0.5, 0.16, "arch", 0.35)]),
    ("Banner lettering", &[("FREEDOM\nAND BREAD", "alfa_slab", 0.5, 0.5, 0.15, "straight", 0.4)]),
    ("Divided year", &[
        ("18", "playfair", 0.17, 0.5, 0.13, "straight", 0.4),
        ("93", "playfair", 0.83, 0.5, 0.13, "straight", 0.4),
    ]),
    ("Monogram", &[("M", "unifraktur_cook", 0.5, 0.5, 0.55, "straight", 0.4)]),
    ("Interlaced letters", &[
        ("A", "cinzel_decorative", 0.4, 0.44, 0.46, "straight", 0.4),
        ("B", "cinzel_decorative", 0.6, 0.58, 0.46, "straight", 0.4),
    ]),
    ("Handwritten", &[("Anno Domini", "pinyon_script", 0.5, 0.5, 0.16, "straight", 0.4)]),
    ("Ring of runes", &[("Raised in memory of Harald", "futhark", 0.5, 0.5, 0.1, "circle_full", 0.36)]),
    ("Ogham", &[("Ireland", "ogham_carved", 0.5, 0.5, 0.13, "straight", 0.4)]),
];

/// Signs that seals, mottoes and dates need and keyboards lack.
const SIGNS: &str = "✠✚†‡•·★☆✦❦❧⚜♔♕☀☾✿❀♥♦&№°–—“”«»ÆŒæœßøåñ";

pub fn show(app: &mut App, ui: &mut Ui) {
    let id = match (&app.studio.selection, app.studio.selected_layer().map(|l| &l.kind)) {
        (Selection::Layer(id), Some(LayerKind::Text(_))) => Some(*id),
        _ => None,
    };
    let Some(id) = id else {
        app.panels.marks.fonts_open = false;
        heading(ui, "Text");
        ui.label(RichText::new("Pick a style and put your own words in it.").color(tones(ui).weak));
        styles(app, ui);
        return;
    };
    // Work on a copy, so that the rest of the app stays within reach.
    let Some(LayerKind::Text(t)) = app.studio.selected_layer().map(|l| l.kind.clone()) else { return };
    let mut new = t.clone();
    ui.push_id(id, |ui| {
        if app.panels.marks.fonts_open {
            fonts(app, ui, &mut new);
        } else {
            editor(app, ui, &mut new);
        }
    });
    if new != t {
        if let Some(LayerKind::Text(old)) = app.studio.selected_layer_mut().map(|l| &mut l.kind) {
            *old = new;
        }
        keep_inside(app, id, &t);
    }
    if !app.panels.marks.fonts_open {
        section(ui, "Add more text", false, |ui| styles(app, ui));
    }
}

// ---- Ready styles ----

fn lettering(l: &Line, ink: Ink) -> Layer {
    let (words, font, x, y, size, path, bend) = *l;
    // Runes round a ring are easier to tell apart with dots between the words, as on old stones.
    let between = if text::writes_runes(font) && path.starts_with("circle") { "᛫" } else { "" };
    Layer::text(words, ink).at(x, y, size).txt(|t| (t.font, t.path, t.bend, t.between) = (font.into(), path.into(), bend, between.into()))
}

fn styles(app: &mut App, ui: &mut Ui) {
    let livery = Livery::of(app);
    let gap = 8.0;
    let size = (ui.available_width() - gap) / 2.0;
    for (r, row) in STYLES.chunks(2).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (c, (name, lines)) in row.iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(vec2(size, size * 0.72 + 22.0), Sense::click());
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let pic = Rect::from_min_size(rect.min, vec2(size, size * 0.72));
                let key = format!("style{}", r * 2 + c);
                let tex = {
                    let l = livery.clone();
                    app.thumbs.get(&format!("{key}:{}", l.key), 300, || {
                        let mut d = l.picture(lines.iter().map(|line| lettering(line, l.ink)).collect());
                        d.shape.ratio = 1.0 / 0.72;
                        d
                    })
                };
                paint_picture(ui, pic, tex.as_ref(), false, resp.hovered());
                let ink = if resp.hovered() { tones(ui).text } else { tones(ui).weak };
                ui.painter().text(pos2(pic.center().x, pic.max.y + 11.0), Align2::CENTER_CENTER, name, FontId::proportional(13.5), ink);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *name));
                if resp.clicked() {
                    add_style(app, lines);
                }
            }
        });
    }
}

fn add_style(app: &mut App, lines: &[Line]) {
    let words = |l: &Line| match lettering(l, "sable".into()).kind {
        LayerKind::Text(t) => t,
        _ => TextItem::default(),
    };
    let mut items: Vec<TextItem> = lines.iter().map(words).collect();
    with_site(app, |s| {
        s.fit_text(&mut items);
        if let [one] = &mut items[..] {
            if !one.path.starts_with("circle") {
                // Mottoes stay at the top or the foot.
                s.settle(one, lines[0].3 == 0.5);
            }
        }
        for t in &mut items {
            t.ink = s.ink_on(&s.under(t.transform.x, t.transform.y, t.transform.size * 1.5));
            if !t.path.starts_with("circle") && s.is_crossed(t) {
                // A large charge leaves no room beside it. Letters with an edge show on anything.
                (t.ink, t.outline) = ("argent".into(), Stroke { ink: "sable".into(), width: 0.012 });
            }
        }
    });
    let mut first = None;
    for item in items {
        app.studio.add(Layer::new(LayerKind::Text(item)));
        if let (None, Selection::Layer(id)) = (first, &app.studio.selection) {
            first = Some(*id);
        }
    }
    if let Some(id) = first {
        app.studio.select_layer(id);
        app.panels.marks.fresh = 2;
    }
}

/// Puts the selected text in a font, or adds one in it.
pub fn use_font(app: &mut App, font: &'static str) {
    let selected = app.studio.selected_layer_mut().map(|l| (l.id, &mut l.kind));
    if let Some((id, LayerKind::Text(t))) = selected {
        let before = t.clone();
        t.font = font.into();
        keep_inside(app, id, &before);
    } else {
        add_style(app, &[("Your words", font, 0.5, 0.5, 0.13, "straight", 0.4)]);
    }
    app.show_tool(crate::panels::Tool::Marks);
}

// ---- Staying on the field ----

/// Call after a text was edited. As long as it lay well on the field, it goes on doing so: longer
/// words make it smaller, and shorter ones large again. Whoever has let it run over the edge meant to.
pub fn keep_inside(app: &mut App, id: u64, before: &TextItem) {
    let Some(LayerKind::Text(now)) = app.studio.doc.find_layer(id).map(|l| &l.1.kind) else { return };
    let same_words = (&now.text, &now.font, &now.between, &now.path, now.tracking) == (&before.text, &before.font, &before.between, &before.path, before.tracking);
    if same_words || now.transform != before.transform || now.path.starts_with("circle") {
        return;
    }
    let wanted = app.panels.marks.wanted(id, before.transform.size);
    let place = Transform { size: wanted, ..before.transform.clone() };
    let known = app.panels.marks.stands.as_ref().filter(|s| (s.0, &s.1) == (id, &place)).map(|s| s.2.clone());
    let fitted = with_site(app, |s| {
        let on = known.unwrap_or_else(|| s.grounds(before));
        (s.is_inside(before).then(|| s.shrunk(now, wanted, &on)).flatten(), on)
    });
    let Some((fitted, on)) = fitted else { return };
    app.panels.marks.stands = Some((id, place, on));
    let Some(TextItem { transform, .. }) = fitted else { return };
    if transform.size < wanted {
        app.panels.marks.shrunk.insert((id, transform.size.to_bits()), wanted);
    }
    if let Some(LayerKind::Text(t)) = app.studio.doc.find_layer_mut(id).map(|l| &mut l.kind) {
        t.transform.size = transform.size;
    }
}

/// Says when some of the letters are cut off, or have become small, and offers what helps. Whether
/// there was anything to say.
fn fitting(app: &mut App, ui: &mut Ui, id: u64, t: &mut TextItem) -> bool {
    let wanted = app.panels.marks.wanted(id, t.transform.size);
    let key = (id, app.studio.version(), app.preview.is_working());
    let fit = match app.panels.marks.fit {
        // Coming or going during a drag, the note would push the slider away from under the pointer.
        Some((k, f)) if k == key || (k.0 == id && ui.input(|i| i.pointer.any_down())) => f,
        _ => {
            let cut = with_site(app, |s| s.cuts(t)).unwrap_or(false);
            let fit = if cut { Fit::CutOff } else if t.transform.size < wanted * 0.72 { Fit::Small } else { Fit::Good };
            app.panels.marks.fit = Some((key, fit));
            fit
        }
    };
    let lines = t.path == "straight" && t.text.split_whitespace().nth(1).is_some();
    if fit == Fit::Good || (fit == Fit::Small && !lines) {
        return false;
    }
    let mut new = None;
    note(ui, |ui| {
        ui.label(if fit == Fit::CutOff { "Some of this lies over the edge." } else { "Long lines get small letters." });
        ui.horizontal_wrapped(|ui| {
            let button = |ui: &mut Ui, name| ui.add(egui::Button::new(name).fill(tones(ui).sunken)).clicked();
            if fit == Fit::CutOff && button(ui, "Make it fit") {
                new = with_site(app, |s| s.make_fit(t));
            }
            if lines && button(ui, "Put it on more lines") {
                new = with_site(app, |s| s.on_lines(t, wanted));
            }
        });
    });
    if let Some(new) = new {
        *t = new;
    }
    true
}

// ---- The editor ----

fn editor(app: &mut App, ui: &mut Ui, t: &mut TextItem) {
    heading(ui, "Text");
    words(app, ui, t);
    written(ui, &t.text, &t.font, &t.between);
    lacking(app, ui, t);
    if let Selection::Layer(id) = app.studio.selection {
        let noted = fitting(app, ui, id, t);
        // While words are typed it is they that have to stay.
        if !ui.memory(|m| m.has_focus(ui.scope_id().with("words"))) {
            hold_still(ui, ("text note", id), if noted { "noted" } else { "" });
        }
    }
    // Whether there is a note or not, these remain the same controls, also while one is in use.
    let id = ui.scope_id().with("settings");
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| settings(app, ui, t));
}

fn settings(app: &mut App, ui: &mut Ui, t: &mut TextItem) {
    font_button(app, ui, t);
    runes(ui, t);
    let (_, kit) = app.split();
    row(ui, "Colour", |ui| ink_button(ui, &kit.palette, &mut t.ink));
    stroke(ui, &kit.palette, "Outline", &mut t.outline, 0.008, 0.15);
    let geom = coat_geom(&app.studio.doc, &app.studio.path);
    // On a circle the letters are one thing, and the size of the whole another.
    let round = t.path.starts_with("circle");
    let most = text::most_size(t, &geom).clamp(0.04, 1.0);
    amount(ui, if round { "Letters" } else { "Size" }, &mut t.transform.size, 0.02..=most, 0.12_f64.min(most), Unit::Percent);
    amount(ui, "Letter gap", &mut t.tracking, -0.1..=0.8, 0.02, Unit::Percent);
    section(ui, "Line it follows", true, |ui| paths(app, ui, t));
}

/// Puts the cursor into a field with everything selected. A window that is just closing holds
/// the keyboard for one more frame, so it is asked for again while `frames` last.
pub fn take_keyboard(ui: &Ui, id: egui::Id, words: &str, frames: &mut u8) {
    let ask = *frames > 0;
    *frames = frames.saturating_sub(1);
    if !ask || ui.memory(|m| m.has_focus(id)) {
        return;
    }
    ui.ctx().request_repaint();
    let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(words.chars().count()));
    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    state.cursor.set_char_range(Some(all));
    state.store(ui.ctx(), id);
    ui.memory_mut(|m| m.request_focus(id));
}

fn words(app: &mut App, ui: &mut Ui, t: &mut TextItem) {
    let id = ui.scope_id().with("words");
    let rows = t.text.lines().count().clamp(2, 6);
    take_keyboard(ui, id, &t.text, &mut app.panels.marks.fresh);
    let out = egui::TextEdit::multiline(&mut t.text).id(id).desired_rows(rows).desired_width(f32::INFINITY).hint_text(hint(&t.font)).show(ui);
    if let Some(c) = out.cursor_range {
        app.panels.marks.cursor = Some((id, c.primary.index.0));
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().button_padding.x = 7.0;
        type Case = fn(&str) -> String;
        // Runes and many other scripts have no small letters.
        let cased = text::written("Ab", &t.font) != text::written("ab", &t.font) || text::writes(&t.font).is_none();
        let cases: [(&str, &str, Case); 4] = [
            ("AB", "All capitals", |s| s.to_uppercase()),
            ("ab", "Small letters", |s| s.to_lowercase()),
            ("Ab", "Capital at the start of each word", capitalised),
            ("U V", "Carved the Roman way: capitals, with V for U and I for J", roman),
        ];
        for (name, tip, f) in cases.into_iter().filter(|_| cased) {
            if ui.add(egui::Button::new(name).min_size(vec2(36.0, 28.0))).on_hover_text(tip).clicked() {
                t.text = f(&t.text);
            }
        }
        let b = ui.add(egui::Button::new(format!("✠  Signs  {}", icons::CARET_DOWN)).min_size(vec2(0.0, 28.0)));
        egui::Popup::menu(&b).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| signs(app, ui, t, id));
    });
}

fn capitalised(s: &str) -> String {
    let mut start = true;
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if start { out.extend(c.to_uppercase()) } else { out.extend(c.to_lowercase()) }
        start = !(c.is_alphanumeric() || c == '\'' || c == '’');
    }
    out
}

fn roman(s: &str) -> String {
    s.to_uppercase().replace('U', "V").replace('J', "I")
}

/// `field`: the one for the words of this text.
fn signs(app: &mut App, ui: &mut Ui, t: &mut TextItem, field: egui::Id) {
    let paper = paper(ui, app);
    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
    let all: Vec<char> = SIGNS.chars().collect();
    for row in all.chunks(8) {
        ui.horizontal(|ui| {
            for c in row {
                let font = t.font.clone();
                let tex = on_field(app, &format!("sign:{c}:{font}"), 80, &paper, |ink| vec![Layer::text(&c.to_string(), ink).at(0.5, 0.5, 0.45).txt(|t| t.font = font)]);
                if small_tile(ui, tex.as_ref(), 36.0, false).clicked() {
                    // Where the cursor was in another text says nothing about this one.
                    let mut at = app.panels.marks.cursor.filter(|c| c.0 == field).map(|c| c.1);
                    insert(&mut t.text, &mut at, *c);
                    app.panels.marks.cursor = at.map(|at| (field, at));
                }
            }
        });
    }
}

fn insert(text: &mut String, cursor: &mut Option<usize>, c: char) {
    let n = text.chars().count();
    let at = cursor.unwrap_or(n).min(n);
    let byte = text.char_indices().nth(at).map_or(text.len(), |c| c.0);
    text.insert(byte, c);
    *cursor = Some(at + 1);
}

/// What an empty field for words of a font says.
pub fn hint(font: &str) -> String {
    text::writes(font).map_or("Your words".into(), |name| format!("Type as usual, it becomes {name}"))
}

/// Shows what a font makes of the letters that were typed: "Written in runes: ᚺᛖᛚᛚᛟ".
pub fn written(ui: &mut Ui, words: &str, font: &str, between: &str) {
    let Some(name) = text::writes(font) else { return };
    let result = text::written_with(words, font, between);
    if result == words && !text::counts_in_strokes(font) || words.trim().is_empty() {
        return;
    }
    let one_line = result.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("  /  ");
    let short: String = if one_line.chars().count() > 160 { one_line.chars().take(160).chain(['…']).collect() } else { one_line };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(format!("Written in {name}:")).color(tones(ui).weak));
        ui.label(RichText::new(short).size(16.0));
        if small_icon(ui, icons::COPY, "Copy it like this, to paste elsewhere", true).clicked() {
            ui.ctx().copy_text(result.to_string());
        }
    });
    if text::counts_in_strokes(font) && words.contains(|c: char| c.is_ascii_digit()) {
        let how = if text::writes_runes(font) { "Numbers are carved as strokes, as on old calendars. A bow stands for five." } else { "Numbers are carved as strokes to count." };
        ui.label(RichText::new(how).size(13.5).color(tones(ui).weak));
    }
}

/// Which runes, and what stands between the words.
fn runes(ui: &mut Ui, t: &mut TextItem) {
    if !text::writes_runes(&t.font) {
        return;
    }
    const ROWS: &[(&str, &str, &str)] = &[
        ("futhark", "Oldest", "The 24 runes of the first carvers, up to about the year 700. The best known ones."),
        ("futhark_younger", "Viking", "The 16 runes of the Viking age. Some stand for two or three letters."),
        ("futhorc", "English", "The runes of Anglo-Saxon England."),
        ("runes_medieval", "Medieval", "Runes of the Middle Ages, with one for every letter from A to Z."),
    ];
    // Four words are too wide for a label beside them.
    ui.horizontal(|ui| {
        let now = ROWS.iter().find(|r| r.0 == t.font).map_or("futhark", |r| r.0);
        let mut chosen = now;
        if choice(ui, &mut chosen, ROWS) {
            t.font = chosen.into();
        }
    });
    if t.text.trim().contains(char::is_whitespace) {
        row(ui, "Between words", |ui| {
            const LOOKS: [&str; 4] = ["ᚨ ᛒ", "ᚨ᛫ᛒ", "ᚨ᛬ᛒ", "ᚨ᛭ᛒ"];
            let options: Vec<_> = text::DIVIDERS.iter().zip(LOOKS).map(|(d, look)| (d.0, look, d.1)).collect();
            let mut chosen = options.iter().find(|o| o.0 == t.between).map_or("", |o| o.0);
            if choice(ui, &mut chosen, &options) {
                t.between = chosen.into();
            }
        });
    }
}

/// Offers to take out what cannot be drawn: emoji, mostly.
pub fn undrawn(ui: &mut Ui, words: &mut String, font: &str) {
    let gone = text::missing(words, font);
    if gone.is_empty() {
        return;
    }
    // What the interface cannot show either is not worth naming.
    let shown = |c: &&char| ui.fonts_mut(|f| f.has_glyph(&FontId::proportional(15.0), **c));
    let list: Vec<String> = gone.iter().filter(shown).take(8).map(char::to_string).collect();
    note(ui, |ui| {
        ui.label(match (list.is_empty(), gone.len()) {
            (false, _) => format!("There is no drawing of {} here, so it leaves a gap.", list.join(" ")),
            (_, 1) => "There is no drawing of one of these signs, so it leaves a gap.".into(),
            _ => "There is no drawing of some of these signs, so they leave a gap.".into(),
        });
        if ui.add(egui::Button::new(if gone.len() == 1 { "Take it out" } else { "Take them out" }).fill(tones(ui).sunken)).clicked() {
            *words = lint::without(words, &gone);
        }
    });
}

fn note(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(tones(ui).raised).corner_radius(7.0).inner_margin(9.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// Says when some letters come from another font, and offers one that has them all.
fn lacking(app: &mut App, ui: &mut Ui, t: &mut TextItem) {
    undrawn(ui, &mut t.text, &t.font);
    // Crosses, stars and numbers fit in anywhere, so only letters are worth a word.
    let gone = text::missing(&t.text, &t.font);
    let lent: Vec<char> = text::borrowed(&t.text, &t.font).into_iter().filter(|c| c.is_alphabetic() && !gone.contains(c)).collect();
    if lent.is_empty() {
        return;
    }
    let list: Vec<String> = lent.iter().take(8).map(char::to_string).collect();
    note(ui, |ui| {
        ui.label(format!("{} is set in a similar font, as this one is made for other letters.", list.join(" ")));
        let fits = text::fonts_with(&t.text, &t.font);
        if !fits.is_empty() {
            ui.label(RichText::new("Fonts that have every letter:").size(13.5).color(tones(ui).weak));
            let line = t.text.lines().find(|l| l.contains(|c| lent.contains(&c))).unwrap_or_default().to_string();
            for f in fits.iter().take(3) {
                let paper = paper(ui, app);
                if font_row(app, ui, &paper, f.id, &line, false, false).on_hover_text(f.name).clicked() {
                    t.font = f.id.into();
                }
            }
        }
    });
}

fn font_button(app: &mut App, ui: &mut Ui, t: &TextItem) {
    ui.horizontal(|ui| {
        ui.weak("Font");
        ui.label(name_in(text::FONTS, &t.font));
    });
    let paper = paper(ui, app);
    let r = font_row(app, ui, &paper, &t.font, &t.text, false, false);
    let at = r.rect.right_center() - vec2(14.0, 0.0);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::CARET_RIGHT, theme::icon(15.0), tones(ui).weak);
    if r.on_hover_text("Choose another font").clicked() {
        app.panels.marks.fonts_open = true;
    }
}

fn paths(app: &mut App, ui: &mut Ui, t: &mut TextItem) {
    if let Some(label) = text::bend_label(&t.path) {
        let range = if label == "Radius" { 0.05..=0.8 } else { -1.0..=1.0 };
        amount(ui, label, &mut t.bend, range, 0.4, Unit::Percent);
    }
    let paper = paper(ui, app);
    let gap = 6.0;
    let size = (ui.available_width() - gap * 3.0) / 4.0;
    for row in text::PATHS.chunks(4) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for p in row {
                let tex = on_field(app, &format!("path:{}", p.id), 140, &paper, |ink| {
                    let round = p.id.starts_with("circle");
                    let words = if round { "ARMORIAL" } else { "ARMS" };
                    let (cap, bend) = if round { (0.16, 0.26) } else { (0.17, 0.55) };
                    vec![Layer::text(words, ink).at(0.5, 0.5, cap).txt(|t| (t.path, t.font, t.bend) = (p.id.into(), "cinzel_black".into(), bend))]
                });
                if small_tile(ui, tex.as_ref(), size, t.path == p.id).on_hover_text(p.name).clicked() && t.path != p.id {
                    let radius = |path: &str| text::bend_label(path) == Some("Radius");
                    if radius(p.id) != radius(&t.path) {
                        t.bend = if radius(p.id) { 0.38 } else { 0.4 };
                    }
                    t.path = p.id.into();
                }
            }
        });
    }
}

// ---- The font browser ----

/// Ink on paper in the colours of the interface, for reading rather than for show.
fn paper(ui: &Ui, app: &App) -> Livery {
    let t = tones(ui);
    let ink = |c: Color32| Ink::Custom(Rgb(c.r(), c.g(), c.b()));
    Livery { field: ink(t.sunken), ink: ink(t.text), palette: app.studio.doc.palette.clone(), key: format!("paper{:?}", t.text), plain: true }
}

fn fonts(app: &mut App, ui: &mut Ui, t: &mut TextItem) {
    ui.horizontal(|ui| {
        if icon_button(ui, icons::ARROW_LEFT, "Back to the text").clicked() {
            app.panels.marks.fonts_open = false;
        }
        ui.label(RichText::new("Fonts").font(theme::heading(18.0)));
    });
    let query = crate::widgets::search_box(ui, "fonts");
    font_filters(app, ui);
    let s = &app.panels.marks;
    let show = |f: &&tabard_core::Info| {
        (!s.favourites_only || app.library.fonts.iter().any(|x| x == f.id))
            && text::font_matches(f, &query)
            && s.group.is_none_or(|g| f.group == g)
            && s.script.is_none_or(|x| text::covers(f.id, x))
    };
    let list: Vec<_> = text::FONTS.iter().filter(show).collect();
    if list.is_empty() {
        let say = match (query.trim().is_empty(), s.favourites_only) {
            (false, _) => "No font by that name. Try “rune”, “gothic” or “script”.",
            (_, true) => "Click the heart beside a font to keep it here.",
            _ => "No font of this kind has these letters.",
        };
        ui.weak(say);
    }
    let paper = paper(ui, app);
    egui::ScrollArea::vertical().id_salt("fonts").auto_shrink([false, false]).show(ui, |ui| {
        let mut group = "";
        for f in list {
            if f.group != group {
                group = f.group;
                ui.add_space(4.0);
                ui.weak(group);
            }
            if font_row(app, ui, &paper, f.id, &t.text, f.id == t.font, true).clicked() {
                t.font = f.id.into();
            }
        }
    });
}

fn font_filters(app: &mut App, ui: &mut Ui) {
    let mut groups: Vec<&'static str> = vec![];
    for f in text::FONTS {
        if !groups.contains(&f.group) {
            groups.push(f.group);
        }
    }
    let s = &mut app.panels.marks;
    ui.horizontal(|ui| {
        crate::widgets::toggle(ui, &mut s.favourites_only, icons::HEART, "Only favourites");
        let w = (ui.available_width() - 8.0) / 2.0;
        filter(ui, "font group", w, "Every kind", &mut s.group, &groups);
        let scripts: Vec<_> = text::SCRIPTS.iter().map(|s| s.0).collect();
        filter(ui, "font script", w, "Every script", &mut s.script, &scripts);
    });
}

fn filter(ui: &mut Ui, salt: &str, width: f32, all: &str, value: &mut Option<&'static str>, options: &[&'static str]) {
    egui::ComboBox::from_id_salt(salt).width(width).truncate().selected_text(value.unwrap_or(all)).show_ui(ui, |ui| {
        ui.selectable_value(value, None, all);
        for o in options {
            ui.selectable_value(value, Some(*o), *o);
        }
    });
}

/// The user's own words in a font, with its name and a heart.
fn font_row(app: &mut App, ui: &mut Ui, paper: &Livery, font: &str, words: &str, on: bool, named: bool) -> egui::Response {
    let width = ui.available_width();
    let pic = 48.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, pic + if named { 18.0 } else { 0.0 }), Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let t = tones(ui);
    let line = words.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
    let sample: String = if line.is_empty() { text::specimen(font).into() } else { line.chars().take(36).collect() };
    let ratio = f64::from(width / pic).clamp(1.0, 5.0);
    let tex = {
        let (p, font, sample) = (paper.clone(), font.to_string(), sample.clone());
        app.thumbs.get(&format!("font:{font}:{sample}:{}", paper.key), 560, move || {
            let m = text::measure(&Default::default(), &sample, &font, 100.0, 0.0);
            let wide = m.advance.max(m.ink.width()).max(1.0) / m.cap.max(1.0);
            let cap = (0.42_f64).min(ratio * 0.92 / wide);
            let mut d = p.picture(vec![Layer::text(&sample, p.ink).at(0.5, 0.5, cap).txt(|t| (t.font, t.tracking) = (font, 0.0))]);
            d.shape.ratio = ratio;
            d
        })
    };
    let frame = Rect::from_min_size(rect.min, vec2(width, pic));
    let p = ui.painter();
    p.rect_filled(frame, 7.0, t.sunken);
    if let Some(tex) = &tex {
        let size = tex.resolution_vec2() * (width / tex.resolution_vec2().x).min(pic / tex.resolution_vec2().y);
        p.image(tex.id(), Rect::from_center_size(frame.center(), size).shrink(2.0), trimmed(), Color32::WHITE);
    }
    let edge = if on { egui::Stroke::new(2.5, t.accent) } else if resp.hovered() { egui::Stroke::new(1.5, t.weak) } else { egui::Stroke::new(1.0, t.line) };
    p.rect_stroke(frame, 7.0, edge, StrokeKind::Inside);
    if named {
        let name = name_in(text::FONTS, font);
        p.text(pos2(rect.min.x + 4.0, frame.max.y + 9.0), Align2::LEFT_CENTER, &name, FontId::proportional(13.0), t.weak);
        let liked = app.library.fonts.iter().any(|f| f == font);
        let heart = Rect::from_center_size(pos2(rect.max.x - 11.0, frame.max.y + 9.0), vec2(22.0, 18.0));
        let r = ui.interact(heart, resp.id.with("heart"), Sense::click());
        let ink = if liked || r.hovered() { t.accent } else { t.line };
        ui.painter().text(heart.center(), Align2::CENTER_CENTER, icons::HEART, theme::icon(15.0), ink);
        if r.on_hover_text(if liked { "Remove from favourites" } else { "Add to favourites" }).clicked() {
            flip(&mut app.library.fonts, font);
        }
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name_in(text::FONTS, font)));
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_use_known_fonts_and_paths() {
        for line in STYLES.iter().flat_map(|s| s.1) {
            assert!(text::FONTS.iter().any(|f| f.id == line.1), "{}", line.1);
            assert!(text::PATHS.iter().any(|p| p.id == line.5), "{}", line.5);
            assert!(text::missing(line.0, line.1).is_empty(), "{}", line.0);
            // The words can be read where they are typed, whatever becomes of them.
            assert!(line.0.contains(|c: char| c.is_ascii_alphanumeric()), "{}", line.0);
        }
        assert_eq!(text::missing(SIGNS, "cinzel"), Vec::<char>::new());
    }

    #[test]
    fn letter_case() {
        assert_eq!(capitalised("st. JOHN's ark"), "St. John's Ark");
        assert_eq!(roman("Iulius Juno"), "IVLIVS IVNO");
        let (mut s, mut at) = ("añb".to_string(), Some(2));
        insert(&mut s, &mut at, '✠');
        insert(&mut s, &mut at, '·');
        assert_eq!((s.as_str(), at), ("añ✠·b", Some(4)));
        at = Some(99);
        insert(&mut s, &mut at, '!');
        assert_eq!(s, "añ✠·b!");
    }
}
