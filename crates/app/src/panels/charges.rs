//! The charge browser: find, look closely, add, drag, replace.

use crate::app::App;
use crate::carry::{self, What};
use crate::library::{self, flip, Livery};
use crate::studio::layer_label;
use crate::theme::{self, tones};
use crate::widgets::{dialog_width, heading, icon_button, primary};
use crate::icons;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, DragAndDrop, FontId, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui,
};
use tabard_core::{charges, Arrangement, CustomArt, Document, Ink, Layer, LayerKind};
use tabard_core::kurbo::{self, BezPath, Shape as _};

#[derive(Default)]
pub struct State {
    query: String,
    view: View,
    /// Index into [`LAYOUTS`] for the next charge.
    layout: usize,
    /// Clicking swaps the selected charge instead of adding one.
    replace: bool,
    /// Tile under the pointer and since when.
    hover: Option<(String, f64)>,
    pub credits_open: bool,
}

#[derive(Default, Clone, PartialEq)]
enum View {
    #[default]
    Home,
    Group(&'static str),
    All,
    Recent,
    Favourites,
    Mine,
}

/// Quick arrangements: name, kind, count.
const LAYOUTS: &[(&str, &str, u32)] = &[
    ("One", "single", 1),
    ("Three, two and one", "rows", 3),
    ("Three in fess (side by side)", "in_fess", 3),
    ("Three in pale (one above another)", "in_pale", 3),
    ("Three in bend (slantwise)", "in_bend", 3),
    ("Six in rows", "rows", 6),
    ("Semy (strewn all over)", "semy", 5),
];

/// Room for two lines under a tile.
const CAPTION: f32 = 32.0;

/// Picture for each group in the list.
const FACES: &[(&str, &str)] = &[
    ("Lions", "lion_rampant"),
    ("Beasts", "stag_passant"),
    ("Birds", "falcon"),
    ("Mythical", "griffin_rampant"),
    ("Sea life", "dolphin"),
    ("Insects and reptiles", "bee"),
    ("Heads and limbs", "hand"),
    ("People", "angel"),
    ("Crosses", "cross_maltese"),
    ("Faith", "chalice"),
    ("Stars and sky", "sun_in_glory"),
    ("Flowers", "fleur_de_lis"),
    ("Trees and plants", "oak"),
    ("Land and weather", "flame"),
    ("Crowns and regalia", "crown_royal"),
    ("Weapons", "crossed_swords"),
    ("Armour", "helmet"),
    ("Buildings", "castle"),
    ("Ships", "caravel"),
    ("Vehicles", "steam_locomotive"),
    ("Tools", "plough"),
    ("Household", "key"),
    ("Music", "harp"),
    ("Science", "armillary_sphere"),
    ("Sport and games", "chess_knight"),
    ("Ribbons and flags", "ribbon_1"),
];

/// A charge in the browser.
#[derive(Clone)]
pub enum Pick {
    Library(String),
    Own(CustomArt),
}

impl Pick {
    fn key(&self) -> String {
        match self {
            Pick::Library(id) => id.clone(),
            Pick::Own(a) => format!("own{}", art_key(a)),
        }
    }

    fn name(&self) -> &str {
        match self {
            Pick::Library(id) => charges::get(id).map_or(id, |c| &c.name),
            Pick::Own(a) => &a.name,
        }
    }

    fn picture(&self, app: &mut App, livery: &Livery, px: u32) -> Option<egui::TextureHandle> {
        let key = format!("pick:{}:{}:{px}", self.key(), livery.key);
        app.thumbs.get(&key, px, || match self {
            Pick::Library(id) => livery.charge(id, None),
            Pick::Own(a) => livery.charge("", Some(a)),
        })
    }

    /// Its shape, and the box that is its size. Just the box for artwork.
    pub fn outline(&self) -> (kurbo::Rect, BezPath) {
        let drawn = match self {
            Pick::Library(id) => charges::outlines(id, &Default::default()),
            Pick::Own(_) => None,
        };
        let (area, shapes) = drawn.unwrap_or_else(|| {
            let (w, h) = if let Pick::Own(a) = self { (a.bbox.2, a.bbox.3) } else { (1.0, 1.0) };
            let r = kurbo::Rect::new(0.0, 0.0, w, h);
            (r, vec![r.to_path(0.1)])
        });
        // The larger pieces that lie beside each other; what lies on them would only clutter it.
        let size = |p: &BezPath| p.bounding_box().area();
        let mut pieces: Vec<BezPath> = shapes.into_iter().filter(|p| size(p) > 0.0).collect();
        pieces.sort_by(|a, b| size(b).total_cmp(&size(a)));
        let least = pieces.first().map_or(0.0, size) * 0.03;
        let mut kept: Vec<BezPath> = vec![];
        for p in pieces.into_iter().take_while(|p| size(p) >= least) {
            let points: Vec<kurbo::Point> = p.elements().iter().filter_map(|e| e.end_point()).collect();
            let some = points.iter().step_by(points.len().div_ceil(12).max(1));
            let (on, all) = some.fold((0, 0), |n, q| (n.0 + usize::from(kept.iter().any(|k| k.winding(*q) != 0)), n.1 + 1));
            if on * 2 < all {
                kept.push(p);
            }
        }
        (area, kept.into_iter().flatten().collect())
    }

    /// Charge id for use in the open design.
    pub fn into_id(self, app: &mut App) -> String {
        match self {
            Pick::Library(id) => id,
            Pick::Own(a) => library::asset(&mut app.studio.doc, &a),
        }
    }
}

/// Differs for artwork that looks different.
pub fn art_key(a: &CustomArt) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    (&a.body, a.tintable, format!("{:?}", a.tints)).hash(&mut h);
    h.finish()
}

fn layout(i: usize) -> Arrangement {
    let (_, kind, count) = LAYOUTS.get(i).unwrap_or(&LAYOUTS[0]);
    Arrangement::of(kind, *count)
}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Charges");
    search_row(app, ui);
    let livery = Livery::of(app);
    mode_row(app, ui, &livery);
    let mut list = listed(app);
    let state = &app.panels.charges;
    let searching = !state.query.trim().is_empty();
    if !searching && state.view == View::Home {
        home(app, ui, &livery);
        return;
    }
    let hidden = free_filter(app, &mut list);
    let title = match &app.panels.charges.view {
        _ if searching => match list.len() {
            0 => "Nothing found".into(),
            1 => "1 found".into(),
            n => format!("{n} found"),
        },
        View::Group(g) => format!("{g} ({})", list.len()),
        View::Recent => "Used recently".into(),
        View::Favourites => "Favourites".into(),
        View::Mine => "My own artwork".into(),
        _ => format!("All charges ({})", list.len()),
    };
    ui.horizontal(|ui| {
        if icon_button(ui, icons::ARROW_LEFT, "Back to the groups").clicked() {
            app.panels.charges.query.clear();
            app.panels.charges.view = View::Home;
        }
        ui.label(RichText::new(title).font(theme::heading(16.0)));
    });
    if app.panels.charges.view == View::Mine && !searching {
        import_button(app, ui);
    }
    if list.is_empty() {
        empty_note(app, ui, searching, hidden);
        return;
    }
    if hidden > 0 {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{hidden} not free for any use")).color(tones(ui).weak).size(13.5));
            if ui.link("Show").clicked() {
                app.library.free_only = false;
            }
        });
    }
    grid(app, ui, &livery, &list);
}

fn search_row(app: &mut App, ui: &mut Ui) {
    let q = &mut app.panels.charges.query;
    let hint = format!("{}  Try “king of beasts” or “music”", icons::MAGNIFYING_GLASS);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !q.is_empty() && icon_button(ui, icons::X, "Clear the search").clicked() {
                q.clear();
            }
            ui.add(egui::TextEdit::singleline(q).id_salt("charge search").hint_text(hint).desired_width(ui.available_width()));
        });
    });
}

/// How many are added at once, or that the selected one is replaced.
fn mode_row(app: &mut App, ui: &mut Ui, livery: &Livery) {
    let selected = app.studio.selected_layer().filter(|l| matches!(l.kind, LayerKind::Charges(_))).map(layer_label);
    if let Some(name) = &selected {
        ui.horizontal(|ui| {
            let replace = &mut app.panels.charges.replace;
            let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            let button = |on: bool, text: &str| egui::Button::new(text.to_string()).selected(on).truncate().min_size(vec2(width, 28.0));
            if ui.add(button(!*replace, "Add another")).clicked() {
                *replace = false;
            }
            if ui.add(button(*replace, "Replace selected")).on_hover_text(format!("Clicking a picture changes “{name}” into it and keeps its place, size and colours")).clicked() {
                *replace = true;
            }
        });
    } else {
        app.panels.charges.replace = false;
    }
    if app.panels.charges.replace {
        return;
    }
    ui.horizontal(|ui| {
        let n = LAYOUTS.len() as f32;
        ui.spacing_mut().item_spacing.x = 4.0;
        let size = ((ui.available_width() - 4.0 * (n - 1.0)) / n).min(48.0);
        for (i, (name, kind, count)) in LAYOUTS.iter().enumerate() {
            let key = format!("layout:{i}:{}", livery.key);
            let tex = app.thumbs.get(&key, 96, || {
                let l = livery.clone();
                let mut g = Layer::charge("roundel", l.ink).at(0.5, 0.5, if i == 0 { 0.6 } else { 0.72 });
                if let LayerKind::Charges(g) = &mut g.kind {
                    g.arrangement = Arrangement::of(kind, *count);
                }
                l.picture(vec![g])
            });
            let on = app.panels.charges.layout == i;
            if small_tile(ui, tex.as_ref(), size, on).on_hover_text(format!("Add {}", name.to_lowercase())).clicked() {
                app.panels.charges.layout = i;
            }
        }
    });
}

/// Picture without a caption. Also senses drags, for [`carry::offer`].
pub fn small_tile(ui: &mut Ui, tex: Option<&egui::TextureHandle>, size: f32, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click_and_drag());
    paint_picture(ui, rect, tex, on, resp.hovered());
    resp
}

/// A picture that fills its frame, with rounded corners.
pub fn paint_picture(ui: &Ui, rect: Rect, tex: Option<&egui::TextureHandle>, on: bool, lit: bool) {
    let t = tones(ui);
    let p = ui.painter();
    p.rect_filled(rect, 7.0, t.sunken);
    if let Some(tex) = tex {
        p.add(egui::epaint::RectShape::filled(rect.shrink(1.0), 6.0, Color32::WHITE).with_texture(tex.id(), library::trimmed()));
    }
    let line = if on { Stroke::new(2.5, t.accent) } else if lit { Stroke::new(1.5, t.text) } else { Stroke::new(1.0, t.line) };
    p.rect_stroke(rect, 7.0, line, StrokeKind::Inside);
}

/// What the current search or view shows, before the licence filter.
fn listed(app: &App) -> Vec<Pick> {
    let s = &app.panels.charges;
    let ids = |v: &[String]| v.iter().filter(|id| charges::get(id).is_some()).cloned().map(Pick::Library).collect();
    if !s.query.trim().is_empty() {
        let own = own_art(app).into_iter().filter(|a| crate::widgets::matches(&s.query, &[&a.name])).map(Pick::Own);
        return own.chain(charges::search(&s.query).into_iter().map(|c| Pick::Library(c.id.clone()))).collect();
    }
    match &s.view {
        View::Home => vec![],
        View::Group(g) => charges::all().iter().filter(|c| c.group == *g).map(|c| Pick::Library(c.id.clone())).collect(),
        View::All => charges::all().iter().map(|c| Pick::Library(c.id.clone())).collect(),
        View::Recent => ids(&app.library.recent),
        View::Favourites => ids(&app.library.favourites),
        View::Mine => own_art(app).into_iter().map(Pick::Own).collect(),
    }
}

/// The user's artwork, and what came with the open design.
fn own_art(app: &App) -> Vec<CustomArt> {
    let mine = &app.library.mine;
    let more = app.studio.doc.assets.values().filter(|a| !mine.iter().any(|m| m.body == a.body));
    mine.iter().chain(more).cloned().collect()
}

/// Drops what the licence filter hides and tells how many that were.
fn free_filter(app: &App, list: &mut Vec<Pick>) -> usize {
    let before = list.len();
    if app.library.free_only {
        list.retain(|p| if let Pick::Library(id) = p { charges::get(id).is_some_and(|c| c.commercial) } else { true });
    }
    before - list.len()
}

fn free_toggle(app: &mut App, ui: &mut Ui) {
    let limited = charges::all().iter().filter(|c| !c.commercial).count();
    ui.checkbox(&mut app.library.free_only, "Free for any use")
        .on_hover_text("Some artists allow their drawings only for private and non-commercial designs");
    let note = if app.library.free_only {
        format!("{limited} drawings that may not be sold or used in a business are hidden.")
    } else {
        "Includes drawings for private, non-commercial use.".to_string()
    };
    ui.label(RichText::new(note).size(13.0).color(tones(ui).weak));
}

fn home(app: &mut App, ui: &mut Ui, livery: &Livery) {
    let free = app.library.free_only;
    let count = |g: &str| charges::all().iter().filter(|c| c.group == g && (c.commercial || !free)).count();
    egui::ScrollArea::vertical().id_salt("charge home").auto_shrink([false, false]).show(ui, |ui| {
        let recent: Vec<Pick> = app.library.recent.iter().filter(|id| charges::get(id).is_some()).take(5).cloned().map(Pick::Library).collect();
        if !recent.is_empty() {
            recent_strip(app, ui, livery, &recent);
        }
        let own = own_art(app).len();
        let hearts = app.library.favourites.len();
        let total = charges::all().iter().filter(|c| c.commercial || !free).count();
        let mut go = None;
        two_columns(ui, 3, |ui, i, w| {
            let (icon, name, n, view) = match i {
                0 => (icons::SQUARES_FOUR, "All charges", total, View::All),
                1 => (icons::HEART, "Favourites", hearts, View::Favourites),
                _ => (icons::FOLDER_USER, "My own", own, View::Mine),
            };
            if entry(ui, w, Face::Icon(icon), name, Some(n)).clicked() {
                go = Some(view);
            }
        }, Some(&mut |ui: &mut Ui, w: f32| {
            if entry(ui, w, Face::Icon(icons::UPLOAD_SIMPLE), "Import…", None).on_hover_text("An SVG file, or a picture to be traced").clicked() {
                app.files.open();
            }
        }));
        ui.separator();
        let groups = charges::groups();
        two_columns(ui, groups.len(), |ui, i, w| {
            let g = groups[i];
            let face = FACES.iter().find(|f| f.0 == g).map(|f| f.1).filter(|id| charges::get(id).is_some());
            let face = face.or_else(|| charges::all().iter().find(|c| c.group == g).map(|c| c.id.as_str())).unwrap_or("mullet");
            let tex = Pick::Library(face.into()).picture(app, livery, 160);
            if entry(ui, w, Face::Picture(tex), g, Some(count(g))).clicked() {
                go = Some(View::Group(g));
            }
        }, None);
        ui.separator();
        free_toggle(app, ui);
        if ui.link(format!("{}  About the artwork in this design", icons::COPYRIGHT)).clicked() {
            app.panels.charges.credits_open = true;
        }
        if let Some(v) = go {
            app.panels.charges.view = v;
        }
    });
}

fn recent_strip(app: &mut App, ui: &mut Ui, livery: &Livery, recent: &[Pick]) {
    ui.horizontal(|ui| {
        ui.weak("Used recently");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if app.library.recent.len() > recent.len() && ui.link("All").clicked() {
                app.panels.charges.view = View::Recent;
            }
        });
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let size = (ui.available_width() - 24.0) / 5.0;
        for p in recent {
            charge_tile(app, ui, livery, p, size, false);
        }
    });
    ui.add_space(4.0);
}

/// Lays out `n` entries in two columns, with an optional last one.
fn two_columns(ui: &mut Ui, n: usize, mut each: impl FnMut(&mut Ui, usize, f32), mut last: Option<&mut dyn FnMut(&mut Ui, f32)>) {
    let w = (ui.available_width() - 6.0) / 2.0;
    let all = n + usize::from(last.is_some());
    ui.spacing_mut().item_spacing.y = 4.0;
    for row in 0..all.div_ceil(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for i in (row * 2..all).take(2) {
                match &mut last {
                    Some(f) if i == n => f(ui, w),
                    _ => each(ui, i, w),
                }
            }
        });
    }
}

enum Face {
    Icon(&'static str),
    Picture(Option<egui::TextureHandle>),
}

/// Picture, name and count of a group.
fn entry(ui: &mut Ui, width: f32, face: Face, name: &str, count: Option<usize>) -> Response {
    let t = tones(ui);
    let height = if matches!(face, Face::Icon(_)) { 34.0 } else { 44.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let ink = if resp.hovered() { t.text } else { t.text.gamma_multiply(0.9) };
        if resp.hovered() {
            ui.painter().rect_filled(rect, 7.0, t.raised);
        }
        let pic = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(height - 4.0, height - 4.0));
        match &face {
            Face::Icon(i) => {
                ui.painter().text(pic.center(), Align2::CENTER_CENTER, i, theme::icon(19.0), t.weak);
            }
            Face::Picture(tex) => paint_picture(ui, pic, tex.as_ref(), false, false),
        }
        let font = FontId::proportional(14.0);
        let n = count.map(|n| n.to_string()).unwrap_or_default();
        let number = ui.painter().layout_no_wrap(n, FontId::proportional(12.5), t.weak);
        let x = pic.max.x + 7.0;
        let room = rect.max.x - x - number.size().x - 8.0;
        let text = ui.painter().layout(name.into(), font, ink, room);
        let y = rect.center().y;
        ui.painter().galley(pos2(rect.max.x - number.size().x - 4.0, y - number.size().y / 2.0), number, t.weak);
        ui.painter().galley(pos2(x, y - text.size().y / 2.0), text, ink);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    resp
}

fn import_button(app: &mut App, ui: &mut Ui) {
    if primary(ui, format!("{}  Import artwork…", icons::UPLOAD_SIMPLE)).on_hover_text("SVG files, or PNG and JPEG pictures to be traced. You can also drop a file on the window.").clicked() {
        app.files.open();
    }
}

fn empty_note(app: &mut App, ui: &mut Ui, searching: bool, hidden: usize) {
    ui.add_space(8.0);
    if hidden > 0 {
        ui.label(format!("{hidden} found, but none is free for any use."));
        if ui.button("Show them anyway").clicked() {
            app.library.free_only = false;
        }
        return;
    }
    if searching {
        ui.label("Try a plainer word: “bird”, “ship”, “star”, “crown”. Or bring your own drawing:");
        import_button(app, ui);
        return;
    }
    let text = match app.panels.charges.view {
        View::Favourites => "Point at a charge and click the heart in its corner to keep it here.",
        View::Mine => "Artwork you import or draw stays here for all your designs. SVG files keep their exact shapes; photographs and scans are traced.",
        _ => "Charges you use will appear here.",
    };
    ui.label(RichText::new(text).color(tones(ui).weak));
}

fn grid(app: &mut App, ui: &mut Ui, livery: &Livery, list: &[Pick]) {
    let gap = 6.0;
    let width = ui.available_width() - ui.spacing().scroll.allocated_width();
    let cols = ((width + gap) / 96.0).floor().max(2.0) as usize;
    let size = (width + gap) / cols as f32 - gap;
    let salt = format!("{}{:?}", app.panels.charges.query, list.first().map(Pick::key));
    egui::ScrollArea::vertical().id_salt(("charge grid", salt)).auto_shrink([false, false]).show_rows(ui, size + CAPTION, list.len().div_ceil(cols), |ui, rows| {
        for r in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for p in list.iter().skip(r * cols).take(cols) {
                    charge_tile(app, ui, livery, p, size, true);
                }
            });
        }
    });
}

/// A charge to click or drag, with a heart (or a bin for one's own) in the corner.
fn charge_tile(app: &mut App, ui: &mut Ui, livery: &Livery, pick: &Pick, size: f32, caption: bool) {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size + if caption { CAPTION } else { 0.0 }), Sense::click_and_drag());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let pic = Rect::from_min_size(rect.min, vec2(size, size));
    let tex = pick.picture(app, livery, 240);
    let current = app.panels.charges.replace
        && matches!(app.studio.selected_layer().map(|l| &l.kind), Some(LayerKind::Charges(g)) if matches!(pick, Pick::Library(id) if *id == g.charge));
    paint_picture(ui, pic, tex.as_ref(), current, resp.hovered());
    if caption {
        let ink = if resp.hovered() { t.text } else { t.weak };
        let mut job = egui::text::LayoutJob::simple(pick.name().into(), FontId::proportional(12.5), ink, size + 2.0);
        job.wrap.max_rows = 2;
        job.halign = egui::Align::Center;
        let g = ui.fonts_mut(|f| f.layout_job(job));
        ui.painter().galley(pos2(pic.center().x, pic.max.y + 2.0), g, ink);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, pick.name()));
    if caption && corner(app, ui, pick, pic, &resp) {
        return;
    }
    if resp.clicked() {
        choose(app, pick.clone());
        // The card would now hide what was just added.
        app.panels.charges.hover = Some((pick.key(), f64::INFINITY));
    }
    if resp.drag_started() {
        app.panels.charges.hover = None;
    }
    carry::offer(&resp, tex, || What::Charge(pick.clone(), layout(app.panels.charges.layout)));
    if resp.hovered() && !DragAndDrop::has_any_payload(ui.ctx()) {
        closer_look(app, ui, livery, pick, pic);
    }
}

/// The little button in a tile's corner; true while the pointer is on it.
fn corner(app: &mut App, ui: &mut Ui, pick: &Pick, pic: Rect, resp: &Response) -> bool {
    let (icon, tip, on) = match pick {
        Pick::Library(id) => {
            let on = app.library.favourites.contains(id);
            (icons::HEART, if on { "Remove from favourites" } else { "Add to favourites" }, on)
        }
        Pick::Own(a) if app.library.mine.iter().any(|m| m.body == a.body) => (icons::TRASH, "Remove from my artwork. Designs that use it keep it.", false),
        Pick::Own(_) => return false,
    };
    let spot = Rect::from_min_size(pic.right_top() + vec2(-27.0, 3.0), vec2(24.0, 24.0));
    let r = ui.interact(spot, resp.id.with("corner"), Sense::click());
    if on || resp.hovered() || r.hovered() {
        let t = tones(ui);
        let (fill, ink) = if on { (t.accent, t.on_accent) } else { (t.panel.gamma_multiply(0.85), t.text) };
        ui.painter().circle_filled(spot.center(), 11.0, if r.hovered() { t.accent } else { fill });
        ui.painter().text(spot.center(), Align2::CENTER_CENTER, icon, theme::icon(14.0), if r.hovered() { t.on_accent } else { ink });
    }
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    let r = r.on_hover_text(tip);
    if r.clicked() {
        match pick {
            Pick::Library(id) => flip(&mut app.library.favourites, id),
            Pick::Own(a) => {
                app.library.mine.retain(|m| m.body != a.body);
                let used = app.studio.doc.assets.values().any(|x| x.body == a.body);
                app.say(ui.ctx(), if used { "Removed. It is shown here as long as this design uses it." } else { "Removed from your artwork." });
            }
        }
    }
    r.hovered()
}

fn choose(app: &mut App, pick: Pick) {
    let id = pick.into_id(app);
    if app.panels.charges.replace {
        library::replace_charge(app, &id);
    } else {
        library::place_charge(app, &id, &layout(app.panels.charges.layout), None);
    }
}

/// Large picture beside the panel, with what there is to know about the charge.
fn closer_look(app: &mut App, ui: &Ui, livery: &Livery, pick: &Pick, near: Rect) {
    let now = ui.input(|i| i.time);
    let key = pick.key();
    let since = match &app.panels.charges.hover {
        Some((k, since)) if *k == key => *since,
        _ => {
            app.panels.charges.hover = Some((key.clone(), now));
            now
        }
    };
    let wait = 0.35 - (now - since);
    if wait > 0.0 {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait.min(1.0)));
        return;
    }
    let tex = pick.picture(app, livery, 640);
    let small = pick.picture(app, livery, 240);
    let width = 260.0;
    let screen = ui.ctx().content_rect();
    let y = (near.center().y - 190.0).clamp(56.0, (screen.max.y - 420.0).max(56.0));
    let x = ui.clip_rect().max.x + 18.0;
    egui::Area::new(egui::Id::unique("closer look")).order(egui::Order::Tooltip).fixed_pos(pos2(x, y)).interactable(false).show(ui.ctx(), |ui| {
        let t = tones(ui);
        egui::Frame::window(ui.style()).fill(t.panel).inner_margin(12.0).show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 3.0;
            let (rect, _) = ui.allocate_exact_size(vec2(width, width), Sense::hover());
            paint_picture(ui, rect, tex.or(small).as_ref(), false, false);
            ui.add_space(6.0);
            describe(ui, pick);
        });
    });
}

fn describe(ui: &mut Ui, pick: &Pick) {
    let t = tones(ui);
    let weak = |s: String| RichText::new(s).color(t.weak).size(14.0);
    match pick {
        Pick::Library(id) => {
            let Some(c) = charges::get(id) else { return };
            ui.label(RichText::new(&c.name).font(theme::heading(19.0)));
            ui.label(RichText::new(format!("In a blazon: “{}”", with_article(&c.blazon))).size(14.5));
            if !c.parametric {
                ui.label(weak(format!("Drawn by {}, {}", c.author, c.license)));
            }
            let (icon, text) = match (c.commercial, c.license.starts_with("CC BY")) {
                (false, _) => (icons::PROHIBIT, "Private, non-commercial use only"),
                (true, true) => (icons::CHECK_CIRCLE, "Free for any use if the artist is named"),
                (true, false) => (icons::CHECK_CIRCLE, "Free for any use"),
            };
            ui.label(weak(format!("{icon}  {text}")));
        }
        Pick::Own(a) => {
            ui.label(RichText::new(&a.name).font(theme::heading(19.0)));
            ui.label(weak(if a.credit.is_empty() { "Your own artwork".into() } else { a.credit.clone() }));
        }
    }
    ui.label(weak("Click to add, or drag it onto the design".into()));
}

fn with_article(phrase: &str) -> String {
    let vowel = phrase.starts_with(['a', 'e', 'i', 'o', 'A', 'E', 'I', 'O']);
    format!("{} {phrase}", if vowel { "an" } else { "a" })
}

/// "About the artwork": who made what in this design, and what that allows.
pub fn windows(app: &mut App, ctx: &egui::Context) {
    if !app.panels.charges.credits_open {
        return;
    }
    let r = egui::Modal::new(egui::Id::unique("credits")).show(ctx, |ui| {
        dialog_width(ui, 460.0);
        heading(ui, "About the artwork");
        let (text, limited) = credits(&app.studio.doc);
        if text.is_empty() {
            ui.label("Everything in this design was drawn by Tabard itself or by you. There is nobody to credit.");
        } else {
            ui.label("Please name these artists wherever you publish the design:");
            let frame = egui::Frame::new().fill(tones(ui).sunken).corner_radius(6.0).inner_margin(10.0);
            frame.show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(&text).selectable(true).wrap());
                });
            });
            let note = if limited.is_empty() {
                "All of it may be used for anything, also commercially. Artwork marked “SA” must be shared on the same terms.".to_string()
            } else {
                format!("For private, non-commercial use only: {}. To sell the design or use it in a business, replace this with charges that are free for any use.", limited.join(", "))
            };
            ui.label(RichText::new(note).color(tones(ui).weak));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let copy = !text.is_empty() && primary(ui, format!("{}  Copy", icons::COPY)).clicked();
            if copy {
                ui.ctx().copy_text(text.clone());
            }
            (copy, ui.add(egui::Button::new("Close").min_size(vec2(0.0, 32.0))).clicked())
        })
        .inner
    });
    let (copied, close) = r.inner;
    if copied {
        app.say(ctx, "Credits copied");
    }
    if close || copied || r.should_close() {
        app.panels.charges.credits_open = false;
    }
}

/// The lines to publish, and the charges that may not be used commercially.
fn credits(doc: &Document) -> (String, Vec<String>) {
    let ids = charges::used(doc);
    let mut lines = charges::credits(ids.iter().copied());
    for (key, art) in &doc.assets {
        if charges::in_design(doc, key) && !art.credit.is_empty() {
            lines.push(format!("{}: {}", art.name, art.credit));
        }
    }
    let limited = ids.iter().filter_map(|id| charges::get(id)).filter(|c| !c.commercial).map(|c| c.name.clone()).collect();
    (lines.join("\n"), limited)
}

/// Picture of a layer on the design's field, for tiles in other panels.
pub fn on_field(app: &mut App, key: &str, px: u32, livery: &Livery, layers: impl FnOnce(Ink) -> Vec<Layer>) -> Option<egui::TextureHandle> {
    let l = livery.clone();
    app.thumbs.get(&format!("{key}:{}", livery.key), px, move || l.picture(layers(l.ink)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::{Coat, Fill};

    #[test]
    fn faces_and_layouts_exist() {
        for (group, id) in FACES {
            assert!(charges::groups().contains(group), "{group}");
            assert!(charges::get(id).is_some(), "{id}");
        }
        for (_, kind, _) in LAYOUTS {
            assert!(tabard_core::util::find(tabard_core::arrange::ALL, kind).is_some(), "{kind}");
        }
    }

    #[test]
    fn credits_name_limited_art() {
        let lion = charges::all().iter().find(|c| !c.commercial).unwrap();
        let doc = Document::new("t", "heater", Coat::plain(Fill::from("or")).with(Layer::charge(&lion.id, "gules")));
        let (text, limited) = credits(&doc);
        assert!(text.contains(&lion.author) && limited == vec![lion.name.clone()]);
        assert_eq!(credits(&Document::default()).0, "");
    }
}
