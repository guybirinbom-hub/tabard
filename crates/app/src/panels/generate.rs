//! "Invent": endless designs from a theme and a few wishes, and variations of any design.

mod deals;
mod wishes;

use crate::app::App;
use crate::theme::{self, tones};
use crate::widgets::{icon_button, icon_button_if, no_pointer, primary, slider};
use crate::{icons, inks};
use deals::{remember, Deal, Deals, Made, Saved, Source};
use eframe::egui::{self, pos2, vec2, Color32, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use tabard_core::random::Recipe;
use crate::studio::layer_label;
use tabard_core::{Document, Ink, LayerKind};

#[derive(Clone, Copy, PartialEq, Default)]
enum Tab {
    #[default]
    Results,
    Kept,
    History,
}

pub struct State {
    recipe: Recipe,
    deals: Deals,
    made: Made,
    tab: Tab,
    choosing_theme: bool,
    /// Rows of results so far; grows as one scrolls.
    rows: usize,
    kept: Vec<Saved>,
    /// Designs that were on the canvas, newest first.
    history: Vec<Saved>,
    /// What this panel last put on the canvas.
    used: Option<Saved>,
}

const FIRST_ROWS: usize = 6;
const MOST_KEPT: usize = 300;
/// Pushes the next deal past anything one is likely to scroll to.
const NEXT_DEAL: u64 = 100_003;

impl Default for State {
    fn default() -> Self {
        let recipe = Recipe { complexity: 0.5, strict: true, ..Default::default() };
        State {
            deals: Deals::new(Deal { source: Source::Recipe(recipe.clone()), seed: 1 }),
            recipe,
            made: Made::default(),
            tab: Tab::Results,
            choosing_theme: false,
            rows: FIRST_ROWS,
            kept: vec![],
            history: vec![],
            used: None,
        }
    }
}

impl State {
    fn deal_again(&mut self) {
        let now = self.deals.now().clone();
        self.deals.push(Deal { seed: now.seed.wrapping_add(NEXT_DEAL), ..now });
        self.rows = FIRST_ROWS;
    }

    fn vary(&mut self, of: Saved) {
        let (amount, colours_only) = match &self.deals.now().source {
            Source::Like { amount, colours_only, .. } => (*amount, *colours_only),
            Source::Recipe(_) => (0.4, false),
        };
        self.deals.push(Deal { source: Source::Like { of, amount, colours_only }, seed: 1 });
        self.rows = FIRST_ROWS;
        self.tab = Tab::Results;
        self.choosing_theme = false;
    }

    fn keep(&mut self, d: &Saved) {
        if self.kept.contains(d) {
            self.kept.retain(|k| k != d);
        } else {
            remember(&mut self.kept, d.clone(), MOST_KEPT);
        }
    }
}

enum Act {
    Use(Saved),
    Vary(Saved),
    Keep(Saved),
}

/// Whether a wish for a shape means this group of shapes.
fn is_shape_group(group: &str, wish: &str) -> bool {
    !wish.is_empty() && group.to_lowercase() == wish
}

pub fn show(app: &mut App, ui: &mut Ui) {
    app.panels.generate.made.start_frame(4.0);
    let varying = matches!(app.panels.generate.deals.now().source, Source::Like { .. });
    if varying {
        variations_head(app, ui);
    } else {
        recipe_head(app, ui);
        if app.panels.generate.choosing_theme {
            return;
        }
    }
    ui.add_space(4.0);
    tabs(app, ui);
    let act = match app.panels.generate.tab {
        Tab::Results => results(app, ui),
        Tab::Kept => {
            let list = app.panels.generate.kept.clone();
            shelf(app, ui, &list, "Nothing kept yet. Point at a design you like and click its heart; it stays here until you close Tabard.")
        }
        Tab::History => {
            let list = app.panels.generate.history.clone();
            shelf(app, ui, &list, "Empty so far. Every design you put on the canvas from here is listed, and so is the one it replaced.")
        }
    };
    if let Some(a) = act {
        perform(app, ui, a);
    }
}

fn recipe_head(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Invent").font(theme::heading(18.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = ui.link(format!("{}  Vary my design", icons::SHUFFLE));
            if r.on_hover_text("The design on the canvas in other colours, divisions and arrangements").clicked() {
                app.panels.generate.vary(Saved::of(&app.studio));
            }
        });
    });
    let mut recipe = app.panels.generate.recipe.clone();
    let mut open = app.panels.generate.choosing_theme;
    {
        let (_, mut kit) = app.split();
        wishes::theme_card(ui, &mut kit, &recipe, &mut open);
        if open {
            if wishes::theme_grid(ui, &mut kit, &mut recipe) {
                open = false;
            }
        } else {
            ui.add_space(2.0);
            wishes::row(ui, &mut kit, &mut recipe);
            wishes::settings(ui, &mut recipe);
        }
    }
    let s = &mut app.panels.generate;
    if s.choosing_theme != open {
        // The list is long; start it, and what follows it, at the top.
        ui.scroll_to_rect(Rect::from_min_size(ui.min_rect().min, Vec2::ZERO), Some(egui::Align::TOP));
    }
    s.choosing_theme = open;
    s.recipe = recipe;
    if matches!(s.deals.now().source, Source::Like { .. }) {
        return;
    }
    let settled = !ui.input(|i| i.pointer.any_down());
    let source = Source::Recipe(s.recipe.clone());
    if settled && s.deals.now().source != source {
        s.deals.adjust(source);
        s.tab = Tab::Results;
        s.rows = FIRST_ROWS;
    }
}

fn variations_head(app: &mut App, ui: &mut Ui) {
    let Source::Like { of, mut amount, mut colours_only } = app.panels.generate.deals.now().source.clone() else { return };
    let t = tones(ui);
    let mut leave = false;
    ui.horizontal(|ui| {
        leave = icon_button(ui, icons::ARROW_LEFT, "Back to inventing").clicked();
        ui.label(RichText::new("Variations").font(theme::heading(18.0)));
    });
    egui::Frame::new().fill(t.sunken).corner_radius(8.0).inner_margin(6.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (room, r) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::click());
            if let Some(tex) = app.thumbs.get(&of.thumb(), 300, || of.copy()) {
                picture(ui, &tex, room);
            }
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Use the original"));
            if r.on_hover_text("Use the original").clicked() {
                perform(app, ui, Act::Use(of.clone()));
            }
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.add(egui::Label::new(RichText::new(&of.doc.name).font(theme::bold(15.0))).truncate());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.selectable_value(&mut colours_only, false, "Everything");
                    let kind = &of.doc.style.kind;
                    let free = inks::shows(kind, true);
                    colours_only &= free;
                    ui.add_enabled_ui(free, |ui| ui.selectable_value(&mut colours_only, true, "Only colours").on_disabled_hover_text(inks::why_locked(kind).unwrap_or_default()));
                });
            });
        });
    });
    if !colours_only {
        slider(ui, "How far", &mut amount, 0.0..=1.0, 0.4);
    }
    let s = &mut app.panels.generate;
    if leave {
        s.deals.leave_variations();
        if s.deals.now().source != Source::Recipe(s.recipe.clone()) {
            if let Source::Recipe(r) = &s.deals.now().source {
                s.recipe = r.clone();
            }
        }
        s.rows = FIRST_ROWS;
        return;
    }
    let source = Source::Like { of, amount, colours_only };
    if s.deals.now().source != source {
        s.deals.adjust(source);
        s.tab = Tab::Results;
        s.rows = FIRST_ROWS;
    }
}

fn tabs(app: &mut App, ui: &mut Ui) {
    let t = tones(ui);
    let s = &mut app.panels.generate;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if primary(ui, format!("{}  Deal again", icons::DICE_FIVE)).on_hover_text("Other designs to the same wishes").clicked() {
            s.deal_again();
            s.tab = Tab::Results;
        }
        for (back, icon, tip) in [(true, icons::CARET_LEFT, "Previous deal"), (false, icons::CARET_RIGHT, "Next deal")] {
            if icon_button_if(ui, icon, tip, s.deals.can_go(back)).clicked() {
                s.deals.go(back);
                if let Source::Recipe(r) = &s.deals.now().source {
                    s.recipe = r.clone();
                }
                s.rows = FIRST_ROWS;
                s.tab = Tab::Results;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            ui.spacing_mut().button_padding.x = 5.0;
            for (tab, icon, n, tip) in [
                (Tab::History, icons::CLOCK_COUNTER_CLOCKWISE, 0, "History"),
                (Tab::Kept, icons::HEART, s.kept.len(), "Kept designs"),
                (Tab::Results, icons::SQUARES_FOUR, 0, "Results"),
            ] {
                let text = if n > 0 { format!("{icon} {n}") } else { icon.to_string() };
                let on = s.tab == tab;
                let ink = if on { t.text } else { t.weak };
                let r = ui.add(egui::Button::new(RichText::new(text).size(17.0).color(ink)).fill(if on { t.raised } else { Color32::TRANSPARENT }).min_size(vec2(28.0, 30.0)));
                r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, tip));
                if r.on_hover_text(tip).clicked() {
                    s.tab = tab;
                }
            }
        });
    });
}

fn results(app: &mut App, ui: &mut Ui) -> Option<Act> {
    let deal = app.panels.generate.deals.now().clone();
    let mut act = None;
    let rows = app.panels.generate.rows;
    let cards = Cards::new(ui);
    for r in 0..rows {
        let seen = cards.row(ui, |ui, c| {
            let n = (r * cards.columns + c) as u64;
            match app.panels.generate.made.get(&deal, n) {
                Some(d) => {
                    let name = match &deal.source {
                        Source::Like { colours_only, .. } => contents(&d.doc, *colours_only),
                        Source::Recipe(_) => d.doc.name.clone(),
                    };
                    if let Some(a) = card(app, ui, &d, &name, cards.size) {
                        act = Some(a);
                    }
                }
                None => {
                    waiting(ui, cards.size);
                    ui.ctx().request_repaint();
                }
            }
        });
        if seen && r + 2 >= rows {
            app.panels.generate.rows += 4;
            ui.ctx().request_repaint();
        }
    }
    act
}

fn shelf(app: &mut App, ui: &mut Ui, list: &[Saved], empty: &str) -> Option<Act> {
    if list.is_empty() {
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(empty).weak()).wrap());
    }
    let mut act = None;
    let cards = Cards::new(ui);
    for r in 0..list.len().div_ceil(cards.columns) {
        cards.row(ui, |ui, c| {
            if let Some(d) = list.get(r * cards.columns + c) {
                if let Some(a) = card(app, ui, d, &d.doc.name, cards.size) {
                    act = Some(a);
                }
            }
        });
    }
    act
}

/// Layout of the grid of results.
struct Cards {
    columns: usize,
    size: f32,
}

const GAP: f32 = 8.0;
const CAPTION: f32 = 21.0;

impl Cards {
    fn new(ui: &Ui) -> Cards {
        let w = ui.available_width();
        let columns = ((w + GAP) / 160.0).floor().max(2.0) as usize;
        Cards { columns, size: (w + GAP) / columns as f32 - GAP }
    }

    /// Lays out one row; only calls `add` when it is on screen, and tells whether it was.
    fn row(&self, ui: &mut Ui, mut add: impl FnMut(&mut Ui, usize)) -> bool {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), self.size + CAPTION), Sense::hover());
        let seen = ui.is_rect_visible(rect);
        if seen {
            let mut line = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Min)));
            line.spacing_mut().item_spacing.x = GAP;
            for c in 0..self.columns {
                add(&mut line, c);
            }
        }
        seen
    }
}

/// Variations all bear the name of their model; what they show tells them apart.
fn contents(doc: &Document, colours_only: bool) -> String {
    let coat = &doc.coat;
    let mut words: Vec<String> = if colours_only {
        let parts = coat.parts.iter().flat_map(|p| p.fill.inks());
        let layers = coat.layers.iter().filter_map(|l| match &l.kind {
            LayerKind::Ordinary(o) => o.fill.inks().first().copied(),
            LayerKind::Charges(g) => g.fill.inks().first().copied(),
            _ => None,
        });
        parts.chain(layers).map(|i| match i {
            Ink::T(t) => t.plain().to_string(),
            Ink::Custom(c) => c.css(),
        }).collect()
    } else {
        coat.layers.iter().rev().map(layer_label).collect()
    };
    let mut seen = std::collections::HashSet::new();
    words.retain(|w| seen.insert(w.clone()));
    words.truncate(3);
    let text = words.join(if colours_only { ", " } else { " · " });
    let mut letters = text.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn waiting(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size + CAPTION), Sense::hover());
    ui.painter().rect_filled(Rect::from_min_size(rect.min, Vec2::splat(size)), 7.0, tones(ui).sunken);
}

fn picture(ui: &Ui, tex: &egui::TextureHandle, room: Rect) {
    let s = tex.resolution_vec2();
    let s = s * (room.size() / s).min_elem();
    ui.painter().image(tex.id(), Rect::from_center_size(room.center(), s), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// A design to use, vary or keep.
fn card(app: &mut App, ui: &mut Ui, d: &Saved, name: &str, size: f32) -> Option<Act> {
    let t = tones(ui);
    let (rect, r) = ui.allocate_exact_size(vec2(size, size + CAPTION), Sense::click());
    let pic = Rect::from_min_size(rect.min, Vec2::splat(size));
    let used = app.panels.generate.used.as_ref() == Some(d);
    let kept = app.panels.generate.kept.contains(d);
    let near = ui.rect_contains_pointer(rect);
    let line = if used { Stroke::new(2.0, t.accent) } else if near { Stroke::new(1.0, t.weak) } else { Stroke::NONE };
    ui.painter().rect(pic, 7.0, if near { t.raised } else { t.sunken }, line, StrokeKind::Inside);
    if let Some(tex) = app.thumbs.get(&d.thumb(), 300, || d.copy()) {
        picture(ui, &tex, pic.shrink(7.0));
    }
    let ink = if used { t.text } else { t.weak };
    let mut job = egui::text::LayoutJob::simple_singleline(name.into(), egui::FontId::proportional(13.0), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(size - 2.0);
    let g = ui.painter().layout_job(job);
    ui.painter().galley(pos2(pic.center().x - g.size().x / 2.0, pic.max.y + 2.0), g, ink);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, used, name));
    let mut act = None;
    let fingers = no_pointer(ui);
    // Two small buttons in the upper corners; the heart stays visible once it is on.
    let corner = |ui: &Ui, right: bool, icon: &str, tip: &str, on: bool| {
        let shown = near || on || fingers;
        let c = if right { pic.right_top() + vec2(-17.0, 17.0) } else { pic.left_top() + vec2(17.0, 17.0) };
        let b = ui.interact(Rect::from_center_size(c, Vec2::splat(28.0)), r.id.with(("corner", right)), Sense::click());
        b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
        if !shown {
            return b.clicked();
        }
        ui.painter().circle(c, 13.0, if b.hovered() { t.accent } else { t.panel }, Stroke::new(1.0, t.line));
        let ink = if b.hovered() { t.on_accent } else if on { t.accent } else { t.text };
        ui.painter().text(c, egui::Align2::CENTER_CENTER, icon, theme::icon(17.0), ink);
        b.on_hover_text(tip).clicked()
    };
    if corner(ui, false, icons::SHUFFLE, "More like this", false) {
        act = Some(Act::Vary(d.clone()));
    }
    if corner(ui, true, icons::HEART, if kept { "Do not keep" } else { "Keep" }, kept) {
        act = Some(Act::Keep(d.clone()));
    }
    if r.clicked() {
        act = act.or_else(|| Some(Act::Use(d.clone())));
    }
    act
}

fn perform(app: &mut App, ui: &Ui, act: Act) {
    match act {
        Act::Vary(d) => {
            app.panels.generate.vary(d);
            ui.scroll_to_rect(Rect::from_min_size(ui.min_rect().min, Vec2::ZERO), Some(egui::Align::TOP));
        }
        Act::Keep(d) => app.panels.generate.keep(&d),
        Act::Use(d) => {
            // What is on the canvas now may be edited work: it goes into the history first.
            let before = Saved::of(&app.studio);
            let s = &mut app.panels.generate;
            if before == d {
                // It is on the canvas already, and a step that changes nothing would be in the way of undoing.
                s.used = Some(d);
                return;
            }
            remember(&mut s.history, before, MOST_KEPT);
            remember(&mut s.history, d.clone(), MOST_KEPT);
            s.used = Some(d.clone());
            let same_shape = app.studio.doc.shape == d.doc.shape;
            app.swap(Document::clone(&d.doc), d.design);
            if !same_shape {
                app.canvas.fit();
            }
        }
    }
}
