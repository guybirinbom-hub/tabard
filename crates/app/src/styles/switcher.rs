//! The popover of all styles: the user's own design in every style.

use super::library::{style_name, Look};
use super::{compare, State, Target, OWN};
use crate::app::App;
use crate::fingerprint;
use crate::preview::Thumbs;
use crate::theme::{self, tones};
use crate::widgets::{icon_button, icon_button_if, matches, menu_item, no_pointer, primary, search_field};
use crate::{icons, platform};
use eframe::egui::{
    self, pos2, text::{CCursor, CCursorRange}, vec2, Align2, Color32, Context, FontId, Frame, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui,
};
use tabard_core::{style, Document};

const GAP: f32 = 8.0;

/// The design as small pictures show it.
pub fn small(doc: &Document) -> Document {
    let mut d = doc.clone();
    d.background.margin = d.background.margin.min(0.03);
    d
}

/// The user's design in a look, drawn at exactly the size it is shown.
fn picture(ui: &Ui, thumbs: &mut Thumbs, doc: &Document, id: &str, look: &Look, size: f32) -> Option<TextureHandle> {
    let px = (size * ui.ctx().pixels_per_point()).round().max(16.0) as u32;
    // A saved look can be replaced by another with the same name.
    let version = fingerprint::of(&(thumbs.design(), &look.style, &look.palette));
    thumbs.live(&format!("look:{id}"), version, px, || look.applied(&small(doc)))
}

pub fn paint_picture(p: &egui::Painter, tex: Option<&TextureHandle>, area: Rect) {
    let Some(tex) = tex else { return };
    let s = tex.resolution_vec2();
    let s = s * (area.size() / s).min_elem();
    let r = Rect::from_center_size(area.center(), s);
    p.image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// Text under a picture, on two lines if one is too short.
pub fn name_below(ui: &Ui, text: &str, width: f32, ink: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.into(), FontId::proportional(13.0), ink, width);
    job.wrap.max_rows = 2;
    job.halign = egui::Align::Center;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Height that the names of a row of tiles need.
pub fn names_height<'a>(ui: &Ui, names: impl Iterator<Item = &'a str>, width: f32) -> f32 {
    names.map(|n| name_below(ui, n, width, Color32::WHITE).size().y).fold(0.0, f32::max) + 6.0
}

/// Something that can be chosen: a style or a saved look.
struct Entry {
    id: String,
    group: &'static str,
    look: Look,
    /// Number in the library, for saved looks.
    own: Option<usize>,
}

const YOURS: &str = "Yours";
const FAVOURITES: &str = "Favourites";

fn entries(s: &State, doc: &Document) -> Vec<Entry> {
    let own = s.library.looks.iter().enumerate().map(|(i, l)| Entry { id: format!("{OWN}{}", l.name), group: YOURS, look: l.clone(), own: Some(i) });
    own.chain(style::ALL.iter().map(|i| Entry { id: i.id.into(), group: i.group, look: Look::with_kind(doc, i.id), own: None })).collect()
}

fn found(e: &Entry, s: &State, query: &str) -> bool {
    let grouped = s.group.is_empty() || e.group == s.group || (s.group == FAVOURITES && s.library.is_favourite(&e.id));
    let about = if e.own.is_some() { "" } else { style::describe(&e.look.style.kind) };
    grouped && matches(query, &[&e.look.name, e.group, about, style_name(&e.look.style.kind)])
}

/// What was done to a tile.
#[derive(Default)]
struct Touched {
    clicked: bool,
    pointed: bool,
    starred: bool,
}

struct Face<'a> {
    name: &'a str,
    selected: bool,
    favourite: bool,
    /// For choosing several: whether this one is among them.
    ticked: Option<bool>,
}

fn tile(ui: &mut Ui, (size, below): (f32, f32), face: &Face, tex: Option<&TextureHandle>) -> (Touched, Response) {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size + below), Sense::click());
    let pic = Rect::from_min_size(rect.min, vec2(size, size));
    let corner = Rect::from_min_size(pic.right_top() + vec2(-27.0, 3.0), vec2(24.0, 24.0));
    let star = ui.interact(corner, resp.id.with("star"), Sense::click());
    let pointed = resp.hovered() || star.hovered();
    let p = ui.painter();
    let line = if face.selected { Stroke::new(2.0, t.accent) } else if pointed { Stroke::new(1.0, t.weak) } else { Stroke::NONE };
    p.rect(pic, 7.0, if pointed { t.raised } else { t.sunken }, line, StrokeKind::Inside);
    paint_picture(p, tex, pic.shrink(5.0));
    if tex.is_none() {
        p.text(pic.center(), Align2::CENTER_CENTER, icons::PAINT_BRUSH, theme::icon(20.0), t.line);
    }
    let badge = |at: egui::Pos2, icon: &str, lit: bool| {
        p.circle(at, 11.0, if lit { t.accent } else { t.panel }, Stroke::new(1.0, t.line));
        p.text(at, Align2::CENTER_CENTER, icon, theme::icon(14.0), if lit { t.on_accent } else { t.weak });
    };
    if face.favourite || pointed || no_pointer(ui) {
        badge(corner.center(), icons::STAR, face.favourite);
    }
    if let Some(on) = face.ticked {
        badge(pic.left_top() + vec2(15.0, 15.0), if on { icons::CHECK } else { icons::PLUS }, on);
    }
    let ink = if face.selected || pointed { t.text } else { t.weak };
    ui.painter().galley(pos2(pic.center().x, pic.max.y + 3.0), name_below(ui, face.name, size, ink), ink);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, face.selected, face.name));
    star.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, face.favourite, format!("Favourite: {}", face.name)));
    let starred = star.on_hover_text(if face.favourite { "No longer a favourite" } else { "Keep as a favourite" }).clicked();
    (Touched { clicked: resp.clicked(), pointed, starred }, resp)
}

/// How many relatives the panel shows.
const FAMILY: usize = 9;

/// The current style between its closest relatives, for the panel. Pointing at one tries it on.
pub fn family(app: &mut App, ui: &mut Ui) {
    let App { studio, thumbs, styles, .. } = app;
    let kind = &studio.doc.style.kind;
    let at = style::ALL.iter().position(|i| i.id == kind).unwrap_or(0);
    let group = style::ALL[at].group;
    let near: Vec<_> = style::ALL.iter().filter(|i| i.group == group).collect();
    let here = near.iter().position(|i| i.id == kind).unwrap_or(0);
    // The tiles stay where they are as long as the current style is among them: another one under a
    // pointer at rest would be tried on at once.
    if styles.near.0 != group || !(styles.near.1..styles.near.1 + FAMILY).contains(&here) {
        styles.near = (group, here.saturating_sub(FAMILY / 2).min(near.len().saturating_sub(FAMILY)));
    }
    let first = styles.near.1;
    let near = &near[first..near.len().min(first + FAMILY)];
    let columns = 3;
    let size = ((ui.available_width() + GAP) / columns as f32 - GAP).floor();
    let mut chosen = None;
    for row in near.chunks(columns) {
        let below = names_height(ui, row.iter().map(|i| i.name), size);
        ui.horizontal(|ui| for i in row {
            ui.spacing_mut().item_spacing.x = GAP;
            let look = Look::with_kind(&studio.doc, i.id);
            let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
            let tex = seen.then(|| picture(ui, thumbs, &studio.doc, i.id, &look, size - 10.0)).flatten();
            let face = Face { name: i.name, selected: i.id == kind, favourite: styles.library.is_favourite(i.id), ticked: None };
            let (touched, _) = tile(ui, (size, below), &face, tex.as_ref());
            if touched.starred {
                styles.library.toggle_favourite(i.id);
            }
            if touched.clicked {
                chosen = Some(look);
            } else if touched.pointed {
                styles.try_on(look);
            }
        });
    }
    if let Some(look) = chosen {
        look.apply(&mut studio.doc);
    }
}

/// On a phone the popover goes below the design instead of beside it.
pub fn lies_below(ctx: &Context) -> bool {
    ctx.content_rect().width() < 640.0
}

/// Where the popover goes: beside the rail, so that it is plain which tool it belongs to, and never
/// so wide that the design next to it becomes small.
fn place(app: &App, screen: Rect) -> Rect {
    let (top, bottom) = (screen.min.y + 54.0, screen.max.y - 42.0);
    if screen.width() < 640.0 {
        let top = top + (bottom - top) * 0.42;
        return Rect::from_min_max(pos2(screen.min.x + 4.0, top), pos2(screen.max.x - 4.0, bottom));
    }
    let left = app.places.rail.max.x + 8.0;
    let canvas = app.places.canvas;
    // At least as wide as the panel it covers.
    let width = ((canvas.max.x - left) * 0.55).clamp(310.0, 760.0).max(canvas.min.x - left);
    Rect::from_min_size(pos2(left, top), vec2(width, bottom - top))
}

pub fn popover(app: &mut App, ctx: &Context) {
    let Some(target) = app.styles.open else {
        app.styles.popover = None;
        // An unfinished name goes with it, in whatever way it was closed.
        app.styles.naming = None;
        return;
    };
    let screen = ctx.content_rect();
    let place = place(app, screen);
    let fresh = app.styles.popover.is_none();
    if fresh {
        // The current style might not be in the group looked at last time.
        app.styles.group.clear();
    }
    let area = egui::Area::new(egui::Id::unique("styles")).order(egui::Order::Foreground).fixed_pos(place.min).show(ctx, |ui| {
        Frame::popup(ui.style()).inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.set_min_size(place.size() - vec2(28.0, 28.0));
            ui.set_max_size(place.size() - vec2(28.0, 28.0));
            contents(app, ui, target, fresh);
        });
    });
    let rect = area.response.rect;
    app.styles.popover = Some(rect);
    if !fresh && clicked_outside(ctx, rect) {
        app.styles.open = None;
        app.styles.naming = None;
    }
}

/// A press on the canvas or a panel; menus and buttons of the top bar look after themselves.
fn clicked_outside(ctx: &Context, rect: Rect) -> bool {
    let at = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None });
    at.is_some_and(|p| !rect.contains(p) && p.y > 50.0 && ctx.layer_id_at(p).is_none_or(|l| l.order == egui::Order::Background))
}

fn contents(app: &mut App, ui: &mut Ui, target: Target, fresh: bool) {
    let short = ui.available_width() < 430.0;
    let query = header(app, ui, target, (fresh, short));
    groups(app, ui);
    ui.add_space(4.0);
    let footer = if app.styles.naming.is_some() { 140.0 } else { 98.0 };
    let list: Vec<Entry> = entries(&app.styles, &app.studio.doc).into_iter().filter(|e| found(e, &app.styles, &query)).collect();
    let height = (ui.available_height() - footer).max(120.0);
    let enter = !query.is_empty() && app.styles.naming.is_none() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let mut pointed = None;
    egui::ScrollArea::vertical().id_salt("styles").auto_shrink([false, false]).max_height(height).show(ui, |ui| {
        if list.is_empty() {
            empty(app, ui, &query);
        }
        let columns = ((ui.available_width() + GAP) / (112.0 + GAP)).floor().max(2.0);
        let size = ((ui.available_width() + GAP) / columns - GAP).floor();
        let mut rest = &list[..];
        while let Some(first) = rest.first() {
            let n = rest.iter().take_while(|e| e.group == first.group).count();
            ui.label(RichText::new(first.group).font(theme::heading(15.0)).color(tones(ui).weak));
            for row in rest[..n].chunks(columns as usize) {
                let below = names_height(ui, row.iter().map(|e| e.look.name.as_str()), size);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for e in row {
                        if fresh && e.own.is_none() && e.look.style.kind == app.studio.doc.style.kind {
                            let here = Rect::from_min_size(ui.cursor().min, vec2(size, size));
                            ui.scroll_to_rect_animation(here, Some(egui::Align::Center), egui::style::ScrollAnimation::none());
                        }
                        if entry(app, ui, target, e, (size, below)) {
                            pointed = Some(e);
                        }
                    }
                });
            }
            rest = &rest[n..];
        }
    });
    if let (true, Some(e)) = (enter, list.first()) {
        choose(app, target, e);
    }
    foot(app, ui, target, pointed, short);
}

fn header(app: &mut App, ui: &mut Ui, target: Target, (fresh, short): (bool, bool)) -> String {
    let id = egui::Id::unique("style search");
    let mut query = ui.data(|d| d.get_temp::<String>(id)).filter(|_| !fresh).unwrap_or_default();
    ui.horizontal(|ui| {
        let title = match target {
            Target::Design => "Styles",
            Target::Other => "Style on the right",
            Target::Sheet => "Contact sheet",
        };
        ui.label(RichText::new(title).font(theme::heading(21.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_button(ui, icons::X, "Close (Esc)").clicked() {
                app.styles.open = None;
            }
            if target == Target::Design && short_button(ui, short, icons::DICE_FIVE, "Surprise me", "Another style, sometimes with other light and colours") {
                super::surprise_me(app, ui.ctx());
            }
            let r = ui.add(search_field(&mut query, "Search").desired_width(ui.available_width().min(220.0) - 16.0));
            if fresh {
                r.request_focus();
            }
        });
    });
    ui.data_mut(|d| d.insert_temp(id, query.clone()));
    query
}

fn groups(app: &mut App, ui: &mut Ui) {
    let s = &mut app.styles;
    let mut names = vec!["", FAVOURITES];
    if !s.library.looks.is_empty() {
        names.push(YOURS);
    }
    for i in style::ALL {
        if !names.contains(&i.group) {
            names.push(i.group);
        }
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for name in names {
            let label = match name {
                "" => "All".to_string(),
                FAVOURITES => format!("{} Favourites", icons::STAR),
                n => n.to_string(),
            };
            if ui.selectable_label(s.group == name, label).clicked() {
                s.group = name.into();
            }
        }
    });
}

fn empty(app: &mut App, ui: &mut Ui, query: &str) {
    ui.add_space(30.0);
    ui.vertical_centered(|ui| {
        if app.styles.group == FAVOURITES && query.is_empty() {
            ui.label("No favourites yet.");
            ui.weak("Point at a style and click its star.");
        } else {
            ui.label(format!("No style matches “{query}”."));
        }
        ui.add_space(6.0);
        if ui.button("Show all styles").clicked() {
            app.styles.group.clear();
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("style search"), String::new()));
        }
    });
}

/// True while the pointer rests on it.
fn entry(app: &mut App, ui: &mut Ui, target: Target, e: &Entry, (size, below): (f32, f32)) -> bool {
    // Only ask for pictures that can be seen.
    let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
    let tex = seen.then(|| picture(ui, &mut app.thumbs, &app.studio.doc, &e.id, &e.look, size - 10.0)).flatten();
    let s = &mut app.styles;
    let selected = match target {
        Target::Design if e.own.is_some() => e.look.is_of(&app.studio.doc),
        Target::Design => e.look.style.kind == app.studio.doc.style.kind,
        Target::Other => s.compare.as_ref().is_some_and(|c| c.look.name == e.look.name),
        Target::Sheet => false,
    };
    let ticked = (target == Target::Sheet).then(|| s.sheet.ids.contains(&e.id));
    let face = Face { name: &e.look.name, selected, favourite: s.library.is_favourite(&e.id), ticked };
    let (touched, resp) = tile(ui, (size, below), &face, tex.as_ref());
    if touched.starred {
        s.library.toggle_favourite(&e.id);
    }
    if let Some(i) = e.own {
        resp.context_menu(|ui| own_menu(app, ui, i));
    }
    if touched.clicked {
        choose(app, target, e);
    } else if touched.pointed && target != Target::Sheet {
        app.styles.next = Some(e.look.clone());
    }
    touched.pointed
}

fn choose(app: &mut App, target: Target, e: &Entry) {
    let s = &mut app.styles;
    match target {
        Target::Design => e.look.apply(&mut app.studio.doc),
        Target::Other => compare::set_other(s, e.look.clone()),
        Target::Sheet => return s.sheet.toggle(&e.id),
    }
    s.open = None;
}

fn own_menu(app: &mut App, ui: &mut Ui, i: usize) {
    ui.set_max_width(190.0);
    let s = &mut app.styles;
    let Some(look) = s.library.looks.get(i).cloned() else { return };
    if menu_item(ui, icons::PENCIL_SIMPLE, "Rename", true) {
        s.naming = Some((Some(i), look.name.clone()));
    }
    if menu_item(ui, icons::EXPORT, "Save to a file…", true) {
        let lib = super::Library { looks: vec![look.clone()], ..Default::default() };
        app.files.save(platform::file_name(&look.name, "looks.json"), lib.to_json().into_bytes(), false);
    }
    if menu_item(ui, icons::TRASH, "Delete", true) {
        forget(s, i);
    }
}

/// Deletes a saved look, also from the favourites and the contact sheet.
fn forget(s: &mut State, i: usize) {
    let old = s.library.looks.remove(i);
    for list in [&mut s.library.favourites, &mut s.sheet.ids] {
        list.retain(|f| f.strip_prefix(OWN) != Some(&old.name));
    }
    // Without looks there is no such group.
    if s.library.looks.is_empty() && s.group == YOURS {
        s.group.clear();
    }
}

fn foot(app: &mut App, ui: &mut Ui, target: Target, pointed: Option<&Entry>, short: bool) {
    ui.separator();
    let kind = app.studio.doc.style.kind.as_str();
    let other = app.styles.compare.as_ref().filter(|_| target == Target::Other).map(|c| &c.look);
    let (name, kind) = match pointed.map(|e| &e.look).or(other) {
        Some(look) => (look.name.as_str(), look.style.kind.as_str()),
        None => (style_name(kind), kind),
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let mut text = egui::text::LayoutJob::default();
    text.append(name, 0.0, egui::TextFormat::simple(theme::bold(15.0), tones(ui).text));
    text.append(style::describe(kind), 10.0, egui::TextFormat::simple(FontId::proportional(14.5), tones(ui).weak));
    if pointed.is_some_and(|e| e.own.is_some()) {
        text.append(" Right-click to rename or delete it.", 0.0, egui::TextFormat::simple(FontId::proportional(14.5), tones(ui).weak));
    }
    text.wrap = egui::text::TextWrapping { max_width: rect.width(), max_rows: 2, ..Default::default() };
    let galley = ui.fonts_mut(|f| f.layout_job(text));
    ui.painter().galley(rect.min, galley, tones(ui).text);
    if app.styles.naming.is_some() {
        name_field(app, ui);
    }
    ui.horizontal(|ui| match target {
        Target::Sheet => {
            let n = app.styles.sheet.ids.len();
            if primary(ui, format!("Show {n} on the sheet")).clicked() {
                app.styles.open = None;
            }
            if icon_button_if(ui, icons::TRASH, "Take all off the sheet", n > 0).clicked() {
                app.styles.sheet.ids.clear();
            }
        }
        _ => tools(app, ui, target, short),
    });
}

/// Loses its words where there is no room for them.
fn short_button(ui: &mut Ui, short: bool, icon: &str, name: &str, tip: &str) -> bool {
    if short {
        return icon_button(ui, icon, name).clicked();
    }
    ui.button(format!("{icon}  {name}")).on_hover_text(tip).clicked()
}

fn tools(app: &mut App, ui: &mut Ui, target: Target, short: bool) {
    if ui.button(format!("{}  Save this look", icons::FLOPPY_DISK)).on_hover_text("Keep the style, its settings and the palette under a name").clicked() {
        app.styles.naming = Some((None, style_name(&app.studio.doc.style.kind).into()));
    }
    ui.menu_button(icons::DOTS_THREE, |ui| {
        ui.set_max_width(240.0);
        if menu_item(ui, icons::FOLDER_OPEN, "Import looks…", true) {
            app.styles.looks_file = Some(app.files.pick("Looks and designs", &["json", "tabard"]));
        }
        let any = !app.styles.library.looks.is_empty() || !app.styles.library.palettes.is_empty();
        if menu_item(ui, icons::EXPORT, "Export my looks and palettes…", any) {
            app.files.save("My looks.looks.json".into(), app.styles.library.to_json().into_bytes(), false);
        }
    });
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if short_button(ui, short, icons::GRID_NINE, "Contact sheet", "See several styles large, side by side") {
            compare::open_sheet(&mut app.styles);
        }
        if target == Target::Design && short_button(ui, short, icons::SPLIT_HORIZONTAL, "Compare", "Two styles on the canvas, with a divider to drag") {
            compare::start(app, ui.ctx());
        }
    });
}

fn name_field(app: &mut App, ui: &mut Ui) {
    let Some((which, mut name)) = app.styles.naming.take() else { return };
    let mut done = false;
    let mut cancel = false;
    ui.horizontal(|ui| {
        let id = egui::Id::unique("look name");
        if ui.ctx().read_response(id).is_none() {
            // It has just appeared: ready for another name.
            let mut state = egui::text_edit::TextEditState::default();
            state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(name.chars().count()))));
            state.store(ui.ctx(), id);
            ui.memory_mut(|m| m.request_focus(id));
        }
        let r = ui.add(egui::TextEdit::singleline(&mut name).id(id).hint_text("Name of this look").desired_width((ui.available_width() - 150.0).clamp(80.0, 240.0)));
        done = primary(ui, if which.is_some() { "Rename" } else { "Save" }).clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        cancel = ui.button("Cancel").clicked();
    });
    if done {
        finish_naming(app, ui.ctx(), which, &name);
    } else if !cancel {
        app.styles.naming = Some((which, name));
    }
}

fn finish_naming(app: &mut App, ctx: &Context, which: Option<usize>, name: &str) {
    let lib = &mut app.styles.library;
    match which.filter(|i| *i < lib.looks.len()) {
        Some(i) => {
            let old = lib.looks.remove(i);
            let was = format!("{OWN}{}", old.name);
            lib.add_look(Look { name: name.into(), ..old });
            let look = lib.looks.pop().expect("just added");
            for f in lib.favourites.iter_mut().chain(&mut app.styles.sheet.ids).filter(|f| **f == was) {
                *f = format!("{OWN}{}", look.name);
            }
            lib.looks.insert(i, look);
        }
        None if lib.add_look(Look::of(&app.studio.doc, name)) => {
            app.styles.group = YOURS.into();
            let name = app.styles.library.looks.last().map_or(String::new(), |l| l.name.clone());
            app.styles.toast(ctx, &name, "Saved with your looks");
        }
        None => app.styles.toast(ctx, "Nothing new", "You have saved this look already"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_follows_renamed_and_deleted_looks() {
        let ctx = Context::default();
        let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        let look = Look { name: "Mine".into(), ..Look::with_kind(&app.studio.doc, "chalk") };
        app.styles.library.add_look(look);
        app.styles.sheet.ids = vec!["own:Mine".into(), "etching".into()];
        finish_naming(&mut app, &ctx, Some(0), "Ours");
        assert_eq!(app.styles.sheet.ids, ["own:Ours", "etching"]);
        forget(&mut app.styles, 0);
        assert_eq!(app.styles.sheet.ids, ["etching"]);
        assert!(app.styles.library.looks.is_empty());
    }

    #[test]
    fn the_gallery_does_not_stay_with_the_saved_looks() {
        let ctx = Context::default();
        let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        finish_naming(&mut app, &ctx, None, "Mine");
        assert_eq!(app.styles.group, YOURS);
        forget(&mut app.styles, 0);
        assert!(app.styles.group.is_empty());
        // Nor when it is opened again.
        finish_naming(&mut app, &ctx, None, "Mine");
        app.styles.open();
        ctx.run_ui(Default::default(), |ui| popover(&mut app, ui.ctx())).drop_without_applying_deltas();
        assert!(app.styles.group.is_empty() && !app.styles.library.looks.is_empty());
    }

    #[test]
    fn closing_the_gallery_drops_an_unfinished_name() {
        let ctx = Context::default();
        let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.styles.naming = Some((None, "Half a na".into()));
        popover(&mut app, &ctx);
        assert!(app.styles.naming.is_none());
    }
}
