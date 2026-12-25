//! The gallery: ready-made designs, blank fields, recent work and random ideas. It takes the
//! place of the canvas while the "Designs" tool is chosen.

use super::Tool;
use crate::app::{App, Dialog};
use crate::preview::clock;
use crate::theme::{self, tones};
use crate::widgets::{self, icon_button, matches};
use crate::{icons, recent::Recent};
use eframe::egui::{
    self, pos2, vec2, Align, Color32, CornerRadius, FontId, Key, Layout, Popup, PopupCloseBehavior, Rect, Response, RichText,
    Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
};
use tabard_core::random::{self, Recipe};
use tabard_core::templates::{self, Template};
use tabard_core::util::find;
use tabard_core::{style, Document, Rng};

#[derive(Default)]
pub struct State {
    /// Tool to return to when the gallery closes.
    pub back: Option<Tool>,
    open: bool,
    query: String,
    shown: Shown,
    /// Style to show the ready-made designs in; empty = as designed.
    style: String,
    seed: u64,
    ideas: Vec<Document>,
    /// Start at the top after a change of group.
    rewind: bool,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Shown {
    #[default]
    All,
    Recent,
    Group(&'static str),
}

/// What a click in the gallery asks for.
enum Act {
    /// With its number, if it is one of the user's own.
    Open(Box<Document>, Option<u64>),
    Forget(usize),
    Show(Shown),
    Search(&'static str),
    Shuffle,
    Versions,
}

#[derive(Clone, Copy)]
enum Item<'a> {
    Ready(&'static Template),
    Recent(usize, &'a Recent),
    /// With its number, since two may be called the same.
    Idea(&'a Document, u64),
}

/// Width a tile would like to have, and the height of its picture relative to its width.
#[derive(Clone, Copy)]
struct Tile {
    wide: f32,
    ratio: f32,
}

const SMALL: Tile = Tile { wide: 88.0, ratio: 0.86 };
const TALL: Tile = Tile { wide: 200.0, ratio: 1.0 };
const FLAG: Tile = Tile { wide: 200.0, ratio: 0.7 };
const MIXED: Tile = Tile { wide: 200.0, ratio: 0.84 };

const GAP: f32 = 10.0;
const CAPTION: f32 = 24.0;
const IDEAS: u64 = 18;

const EXAMPLES: &[&str] = &["lion", "eagle", "Norway", "coffee", "football", "dragon", "university", "pirate"];

/// Styles that make a surprise of a design that was made for another one.
const DRESSES: &[&str] = &[
    "illuminated", "stained_glass", "enamel", "tapestry", "mosaic", "engraving", "wood", "woodcut", "patch", "watercolour",
    "stone", "travel_poster", "bronze", "oil", "paper_cut", "delft",
];

fn blank() -> &'static str {
    templates::GROUPS[0]
}

fn tile_for(group: &str) -> Tile {
    match group {
        g if g == blank() => MIXED,
        g if g.contains("flags") || g == "Regions" => FLAG,
        _ => TALL,
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    if ui.input(|i| i.key_pressed(Key::Escape)) && !Popup::is_any_open(ui.ctx()) && !app.has_dialog() {
        if app.panels.start.query.is_empty() { leave(app) } else { app.panels.start.query.clear() }
    }
    if !std::mem::replace(&mut app.panels.start.open, true) && app.studio.is_dirty() {
        app.keep_entry();
    }
    if app.panels.start.ideas.is_empty() {
        app.panels.start.seed = ui.input(|i| i.time).to_bits();
    }
    if app.panels.start.think() {
        ui.ctx().request_repaint();
    }
    let mut act = None;
    let frame = egui::Frame::new().inner_margin(egui::Margin { left: 26, right: 12, top: 16, bottom: 0 });
    frame.show(ui, |ui| {
        header(app, ui);
        ui.add_space(4.0);
        chips(app, ui, &mut act);
        ui.add_space(6.0);
        let rewind = std::mem::take(&mut app.panels.start.rewind);
        let mut area = egui::ScrollArea::vertical().id_salt("gallery").auto_shrink([false, false]);
        if rewind {
            area = area.vertical_scroll_offset(0.0);
        }
        area.show(ui, |ui| {
            ui.set_width(ui.available_width() - 14.0);
            contents(app, ui, &mut act);
            ui.add_space(24.0);
        });
    });
    match act {
        // The one on the canvas already. If it has a file, a ready-made design is another one.
        Some(Act::Open(doc, design)) if *doc == app.studio.doc && design.map_or(app.studio.file.is_none(), |d| d == app.studio.design()) => {
            app.styles.close_views();
            leave(app);
        }
        Some(Act::Open(doc, design)) => app.open(*doc, design),
        Some(Act::Forget(i)) => {
            app.recents.forget(i);
            if app.recents.list.is_empty() && app.panels.start.shown == Shown::Recent {
                turn_to(&mut app.panels.start, Shown::All);
            }
        }
        Some(Act::Show(s)) => turn_to(&mut app.panels.start, s),
        Some(Act::Search(q)) => app.panels.start.query = q.into(),
        Some(Act::Shuffle) => {
            let s = &mut app.panels.start;
            s.seed = s.seed.wrapping_add(IDEAS);
            s.ideas.clear();
            s.think();
        }
        Some(Act::Versions) => app.dialog = Some(Dialog::Versions),
        None => {}
    }
}

/// Closes the gallery.
pub fn leave(app: &mut App) {
    if app.tool == Tool::Start {
        let empty = app.studio.doc.coat.layers.is_empty();
        app.tool = app.panels.start.back.unwrap_or(if empty { Tool::Shape } else { Tool::Look });
    }
}

/// Call while another tool is in use.
pub fn closed(app: &mut App) {
    let s = &mut app.panels.start;
    s.back = Some(app.tool);
    s.open = false;
}

fn turn_to(s: &mut State, shown: Shown) {
    s.shown = shown;
    s.rewind = true;
}

fn header(app: &mut App, ui: &mut Ui) {
    // The tools get a row of their own where the title leaves them no room.
    let apart = ui.available_width() < 740.0;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Choose a design").font(theme::heading(28.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, icons::X, "Back to the workshop (Esc)").clicked() {
                leave(app);
            }
            if !apart {
                tools(app, ui, true);
            }
        });
    });
    if apart {
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let named = ui.available_width() > 460.0;
            tools(app, ui, named);
        });
    }
}

/// From right to left: opening a file, the style of the pictures, the search.
fn tools(app: &mut App, ui: &mut Ui, named: bool) {
    let label = if named { format!("{}  Open a file…", icons::FOLDER_OPEN) } else { icons::FOLDER_OPEN.into() };
    if ui.add(tall_button(label)).on_hover_text("Open a design, an SVG file or a picture").clicked() {
        app.files.open();
    }
    dress_picker(app, ui, named);
    let s = &mut app.panels.start;
    let mut width = (ui.available_width() - 24.0).min(230.0);
    if !s.query.is_empty() {
        width -= 30.0 + ui.spacing().item_spacing.x;
        if icon_button(ui, icons::X, "Clear the search (Esc)").clicked() {
            s.query.clear();
        }
    }
    let field = widgets::search_field(&mut s.query, "Lion, Norway, coffee…")
        .id(egui::Id::unique("gallery search"))
        .desired_width(width)
        .margin(vec2(10.0, 6.0));
    let r = ui.add(field);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Search designs"));
    s.rewind |= r.changed();
}

fn tall_button(text: String) -> egui::Button<'static> {
    egui::Button::new(text).min_size(vec2(0.0, 32.0))
}

/// Shows all ready-made designs in one style.
fn dress_picker(app: &mut App, ui: &mut Ui, named: bool) {
    let now = find(style::ALL, &app.panels.start.style).map_or("As designed", |i| i.name);
    let now = if named { format!("  {now}") } else { String::new() };
    let b = ui.add_enabled(app.panels.start.shown != Shown::Recent, tall_button(format!("{}{now}  {}", icons::PAINT_BRUSH, icons::CARET_DOWN)));
    let b = b.on_hover_text("Show the ready-made designs in another style").on_disabled_hover_text("Your own designs are shown as you left them");
    Popup::menu(&b).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(350.0);
        ui.spacing_mut().button_padding.x = 10.0;
        let mut chosen = None;
        if ui.add(egui::Button::selectable(app.panels.start.style.is_empty(), "As designed")).clicked() {
            chosen = Some(String::new());
        }
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            let current = app.panels.start.style.clone();
            let (_, mut kit) = app.split();
            let sample = |id: &str| dressed(templates::get("arms_england").map(|t| (t.build)()).unwrap_or_default(), id);
            if let Some(id) = widgets::kind_grid(ui, &mut kit, "dress", style::ALL, &current, &sample) {
                chosen = Some(id);
            }
        });
        if let Some(id) = chosen {
            app.panels.start.style = id;
            ui.close();
        }
    });
}

fn dressed(mut doc: Document, style: &str) -> Document {
    if !style.is_empty() {
        doc.style.kind = style.into();
    }
    doc
}

fn chips(app: &App, ui: &mut Ui, act: &mut Option<Act>) {
    let s = &app.panels.start;
    let recent = (!app.recents.list.is_empty()).then_some((Shown::Recent, "Your designs"));
    let groups = templates::GROUPS.iter().map(|g| (Shown::Group(g), *g));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (shown, name) in std::iter::once((Shown::All, "Everything")).chain(recent).chain(groups) {
            let chip = egui::Button::selectable(s.shown == shown, name).corner_radius(14).min_size(vec2(0.0, 28.0));
            if ui.add(chip.frame_when_inactive(true)).clicked() {
                *act = Some(Act::Show(shown));
            }
        }
    });
}

fn contents(app: &mut App, ui: &mut Ui, act: &mut Option<Act>) {
    let App { thumbs, recents, panels, .. } = app;
    let State { query, shown, style, ideas, seed, .. } = &panels.start;
    let mut wall = Wall { thumbs, style, act };

    let recent: Vec<_> = recents.list.iter().enumerate().map(|(i, r)| Item::Recent(i, r)).collect();
    let query = query.trim();
    if !query.is_empty() {
        return results(&mut wall, ui, query, *shown, &recent);
    }
    match *shown {
        Shown::Recent => {
            ui.horizontal(|ui| {
                section_title(ui, "Your designs", "Each as you left it, even if you never saved it to a file.");
                ui.add_space(4.0);
                if ui.button("Earlier versions…").on_hover_text("How your designs looked before").clicked() {
                    *wall.act = Some(Act::Versions);
                }
            });
            wall.grid(ui, &recent, MIXED, None);
        }
        Shown::Group(g) => {
            let items = of_group(g);
            section_title(ui, g, about(g));
            wall.grid(ui, &items, tile_for(g), None);
        }
        Shown::All => {
            if !recent.is_empty() {
                wall.section(ui, "Your designs", "Each as you left it.", &recent, MIXED, Shown::Recent);
            }
            ui.add_space(6.0);
            section_title(ui, "Start blank", "");
            let blanks = of_group(blank());
            // All in one row if they fit.
            let wide = ((ui.available_width() + GAP) / blanks.len() as f32 - GAP).clamp(SMALL.wide, SMALL.wide * 1.25);
            wall.grid(ui, &blanks, Tile { wide: wide.floor(), ..SMALL }, None);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                section_title(ui, "Inspire me", "");
                ui.add_space(4.0);
                if ui.button(format!("{}  Other ideas", icons::DICE_FIVE)).clicked() {
                    *wall.act = Some(Act::Shuffle);
                }
            });
            let ideas: Vec<_> = ideas.iter().zip(*seed..).map(|(d, n)| Item::Idea(d, n)).collect();
            wall.grid(ui, &ideas, MIXED, Some(1));
            for g in &templates::GROUPS[1..] {
                wall.section(ui, g, about(g), &of_group(g), tile_for(g), Shown::Group(g));
            }
        }
    }
}

fn of_group(group: &str) -> Vec<Item<'static>> {
    templates::all().iter().filter(|t| t.group == group).map(Item::Ready).collect()
}

fn about(group: &str) -> &'static str {
    match group {
        "Blank" => "An empty field in the right proportions.",
        "Grand arms" => "Full achievements with helm, crest, supporters and motto.",
        "Medieval arms" => "Shields borne by kings, knights and cities.",
        "Clubs and cities" => "Crests, seals, patches and marks with room for a name.",
        "Fantasy" => "Banners of realms that never were.",
        "National flags" => "Drawn to their official proportions and colours.",
        "Regions" => "Flags of states and provinces.",
        "Historic flags" => "Ensigns and standards of the past.",
        "Signal flags" => "The international maritime code, A to Z.",
        _ => "",
    }
}

fn section_title(ui: &mut Ui, title: &str, about: &str) {
    let t = tones(ui);
    let mut job = egui::text::LayoutJob::default();
    for (text, font, color) in [(title, theme::heading(19.0), t.text), (about, FontId::proportional(14.5), t.weak)] {
        let format = egui::TextFormat { font_id: font, color, valign: Align::BOTTOM, ..Default::default() };
        job.append(text, if text == title { 0.0 } else { 12.0 }, format);
    }
    ui.label(job);
}

fn results<'a>(wall: &mut Wall, ui: &mut Ui, query: &str, shown: Shown, recent: &[Item<'a>]) {
    let recent = recent.iter().copied().filter(|_| shown == Shown::All || shown == Shown::Recent);
    let ready = templates::all().iter().map(Item::Ready).filter(|i| match (i, shown) {
        (Item::Ready(t), Shown::Group(g)) => t.group == g,
        (_, shown) => shown == Shown::All,
    });
    let mut hits: Vec<_> = recent.chain(ready).filter(|i| i.answers(query)).collect();
    // Names count more than tags.
    hits.sort_by_key(|i| !matches(query, &[i.name()]));
    match hits.len() {
        0 => nothing_found(wall.act, ui, query, shown),
        n => {
            let place = match shown {
                Shown::Group(g) => format!(" in {g}"),
                _ => String::new(),
            };
            section_title(ui, &format!("{n} design{} for “{query}”{place}", if n == 1 { "" } else { "s" }), "");
            wall.grid(ui, &hits, MIXED, None);
        }
    }
}

fn nothing_found(act: &mut Option<Act>, ui: &mut Ui, query: &str, shown: Shown) {
    ui.add_space(40.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(icons::MAGNIFYING_GLASS).font(theme::icon(40.0)).weak());
        ui.label(RichText::new(format!("No designs for “{query}”")).font(theme::heading(22.0)));
        if shown != Shown::All {
            if ui.button("Search everything").clicked() {
                *act = Some(Act::Show(Shown::All));
            }
            return;
        }
        ui.weak("Search for a country, an animal, a name or a purpose, such as");
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            // Centred by hand: a wrapped row would start at the left.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let around = 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x;
            let width = |e: &&str| ui.painter().layout_no_wrap(e.to_string(), font.clone(), Color32::WHITE).size().x + around;
            let row: f32 = EXAMPLES.iter().map(width).sum();
            ui.add_space((ui.available_width() - row).max(0.0) / 2.0);
            for e in EXAMPLES {
                if ui.add(egui::Button::new(*e).corner_radius(14)).clicked() {
                    *act = Some(Act::Search(e));
                }
            }
        });
    });
}

impl Item<'_> {
    fn name(&self) -> &str {
        match self {
            Item::Ready(t) => t.name,
            Item::Recent(_, r) => match r.doc.name.trim() {
                "" => "Unnamed",
                name => name,
            },
            Item::Idea(d, _) => &d.name,
        }
    }

    /// What stands under the picture.
    fn caption(&self) -> std::borrow::Cow<'_, str> {
        match self {
            Item::Recent(_, r) if r.outdated => format!("Older state of {}", self.name()).into(),
            _ => self.name().into(),
        }
    }

    fn answers(&self, query: &str) -> bool {
        match self {
            Item::Ready(t) => matches(query, &[t.name, t.group, t.tags]),
            Item::Recent(_, r) => matches(query, &[&r.doc.name, r.file.as_deref().unwrap_or("")]),
            Item::Idea(..) => false,
        }
    }

    /// Changes whenever the picture does.
    fn key(&self, style: &str) -> String {
        match self {
            Item::Ready(t) => format!("template:{}:{style}", t.id),
            Item::Recent(_, r) => r.key(),
            Item::Idea(_, seed) => format!("idea:{seed}"),
        }
    }

    fn document(&self, style: &str) -> Document {
        match self {
            Item::Ready(t) => dressed((t.build)(), style),
            Item::Recent(_, r) => r.doc.clone(),
            Item::Idea(d, _) => (*d).clone(),
        }
    }

    fn tip(&self) -> String {
        match self {
            Item::Ready(t) => format!("{}\n{}", t.name, t.group),
            Item::Recent(_, r) if r.outdated => {
                format!("{}\nAn older state. The design has grown too large for this list since.\nA newer one may be under Earlier versions, or in its file.", self.name())
            }
            Item::Recent(_, r) => match r.path.as_ref().or(r.file.as_ref()) {
                Some(f) => format!("{}\n{f}", self.name()),
                None => format!("{}\nNot saved to a file", self.name()),
            },
            Item::Idea(d, _) => format!("{}\nMade up just now", d.name),
        }
    }
}

/// What drawing pictures in rows needs.
struct Wall<'a> {
    thumbs: &'a mut crate::preview::Thumbs,
    style: &'a str,
    act: &'a mut Option<Act>,
}

impl Wall<'_> {
    /// One row of a group, and the way to the rest of it.
    fn section(&mut self, ui: &mut Ui, title: &str, about: &str, items: &[Item], tile: Tile, all: Shown) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            section_title(ui, title, about);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let more = egui::Button::new(format!("All {}  {}", items.len(), icons::CARET_RIGHT)).frame_when_inactive(false);
                if items.len() > columns(ui.max_rect().width(), tile) && ui.add(more).clicked() {
                    *self.act = Some(Act::Show(all));
                }
            });
        });
        self.grid(ui, items, tile, Some(1));
    }

    fn grid(&mut self, ui: &mut Ui, items: &[Item], tile: Tile, rows: Option<usize>) {
        ui.add_space(2.0);
        let width = ui.available_width();
        let cols = columns(width, tile);
        let w = ((width + GAP) / cols as f32 - GAP).min(tile.wide * 1.3).floor();
        let size = vec2(w, (w * tile.ratio).round() + CAPTION);
        for row in items.chunks(cols).take(rows.unwrap_or(usize::MAX)) {
            let (rect, _) = ui.allocate_exact_size(vec2(width, size.y), Sense::hover());
            // Look a little ahead, so that scrolling meets finished pictures.
            let near = Rect::from_min_max(ui.clip_rect().min, ui.clip_rect().max + vec2(0.0, 400.0));
            if !near.intersects(rect) {
                continue;
            }
            for (i, item) in row.iter().enumerate() {
                let place = Rect::from_min_size(rect.min + vec2(i as f32 * (w + GAP), 0.0), size);
                self.tile(ui, item, place);
            }
        }
    }

    fn tile(&mut self, ui: &mut Ui, item: &Item, rect: Rect) {
        let key = item.key(self.style);
        let tex = self.picture(ui, &key, rect.width(), item);
        let resp = ui.interact(rect, egui::Id::unique(("gallery", &key)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, item.caption()));
        if ui.is_rect_visible(rect) {
            paint_tile(ui, &resp, tex.as_ref(), &item.caption());
        }
        if resp.has_focus() {
            resp.scroll_to_me(None);
        }
        if let Item::Recent(i, r) = item {
            self.forget_button(ui, *i, r.id, rect);
        }
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        // A tip that is already up would stay on top of a window that opens over the gallery.
        let resp = if ui.memory(|m| m.allows_interaction(ui.layer_id())) { resp.on_hover_text(item.tip()) } else { resp };
        if resp.clicked() {
            let design = if let Item::Recent(_, r) = item { Some(r.id) } else { None };
            *self.act = Some(Act::Open(Box::new(item.document(self.style)), design));
        }
    }

    fn forget_button(&mut self, ui: &mut Ui, index: usize, design: u64, tile: Rect) {
        let touch = widgets::no_pointer(ui);
        if !touch && !ui.rect_contains_pointer(tile) {
            return;
        }
        let place = Rect::from_min_size(tile.right_top() + vec2(-32.0, 4.0), Vec2::splat(28.0));
        // A finger easily hits it by mistake, and the design is gone for good: there it takes a second tap.
        let id = egui::Id::unique("forget this design");
        let asked = touch && ui.data(|d| d.get_temp::<u64>(id)) == Some(design);
        let button = egui::Button::new(RichText::new(icons::X).font(theme::icon(14.0))).selected(asked);
        let mut corner = ui.new_child(egui::UiBuilder::new().max_rect(place));
        if corner.put(place, button).on_hover_text(if asked { "Click again to forget it for good" } else { "Forget this design" }).clicked() {
            if asked || !touch {
                *self.act = Some(Act::Forget(index));
            } else {
                ui.data_mut(|d| d.insert_temp(id, design));
            }
        }
    }

    fn picture(&mut self, ui: &Ui, key: &str, width: f32, item: &Item) -> Option<TextureHandle> {
        // In coarse steps, so that resizing the window does not draw everything again.
        let px = ((width * ui.ctx().pixels_per_point() / 160.0).ceil() * 160.0) as u32;
        self.thumbs.live(key, px.into(), px, || item.document(self.style))
    }
}

fn columns(width: f32, tile: Tile) -> usize {
    (((width + GAP) / (tile.wide + GAP)) as usize).max(2)
}

fn paint_tile(ui: &Ui, resp: &Response, tex: Option<&TextureHandle>, name: &str) {
    let t = tones(ui);
    let lit = ui.ctx().animate_bool(resp.id.with("lit"), resp.hovered() || resp.has_focus());
    let there = ui.ctx().animate_bool_with_time(resp.id.with("there"), tex.is_some(), 2.0 * ui.style().animation_time);
    let p = ui.painter();
    let line = if resp.has_focus() { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.line.gamma_multiply(lit)) };
    p.rect(resp.rect, 8.0, t.raised.gamma_multiply(lit), line, StrokeKind::Inside);
    let mut pic = resp.rect;
    pic.max.y -= CAPTION;
    if there < 1.0 {
        let well = pic.shrink(pic.width() * 0.12);
        p.rect_filled(well, CornerRadius::same(8), t.panel.gamma_multiply(0.6 * (1.0 - there)));
    }
    if let Some(tex) = tex {
        let room = pic.size() - Vec2::splat(pic.width() * 0.08);
        let s = tex.resolution_vec2();
        let s = s * (room / s).min_elem() * (1.0 + 0.03 * lit);
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        p.image(tex.id(), Rect::from_center_size(pic.center(), s), whole, Color32::WHITE.gamma_multiply(there));
    }
    let ink = t.weak.lerp_to_gamma(t.text, lit);
    let mut job = egui::text::LayoutJob::simple_singleline(name.into(), FontId::proportional(13.5), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(resp.rect.width() - 8.0);
    let g = ui.fonts_mut(|f| f.layout_job(job));
    p.galley(pos2(pic.center().x - g.size().x / 2.0, pic.max.y), g, ink);
}

impl State {
    /// Has some of the ideas that are missing, as many as a frame has time for. True if there is
    /// more to come.
    fn think(&mut self) -> bool {
        let start = clock();
        while (self.ideas.len() as u64) < IDEAS && clock() < start + 4.0 {
            self.ideas.push(idea(self.seed.wrapping_add(self.ideas.len() as u64)));
        }
        (self.ideas.len() as u64) < IDEAS
    }
}

/// Something new from the generator, or a ready design in clothes nobody expected.
fn idea(seed: u64) -> Document {
    let mut rng = Rng::new(seed);
    if rng.chance(0.6) {
        let recipe = Recipe { complexity: rng.range(0.2, 0.8), strict: true, achievement: rng.chance(0.25), ..Default::default() };
        let doc = random::generate(&recipe, rng.next_u64());
        if !doc.coat.layers.is_empty() {
            return doc;
        }
    }
    let arms: Vec<_> = templates::all().iter().filter(|t| t.group != blank() && tile_for(t.group).ratio == TALL.ratio).collect();
    let doc = (rng.pick(&arms).build)();
    let dress = *rng.pick(DRESSES);
    let name = find(style::ALL, dress).map_or(dress, |i| i.name).to_lowercase();
    Document { name: format!("{}, {name}", doc.name), ..dressed(doc, dress) }
}
