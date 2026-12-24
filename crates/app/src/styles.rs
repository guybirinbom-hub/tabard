//! Switching between styles: the gallery that opens from the Style panel, trying a style on by
//! pointing at it, comparing two of them, the contact sheet, and saved looks.

mod compare;
pub mod library;
pub mod palettes;
mod switcher;

pub use compare::{over_canvas, sheet};
#[cfg(test)]
pub use compare::start as compare_now;
pub use switcher::{family, lies_below, paint_picture, small};

use crate::app::App;
use crate::theme::{self, tones};
use eframe::egui::{self, vec2, Align2, Context, Frame, Key, Margin, Modifiers, Rect, RichText};
use library::{neighbour, style_name, surprise, Library, Look};
use std::sync::mpsc::Receiver;
use tabard_core::{style, util, Document};

/// What a click in the popover chooses a style for.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Target {
    #[default]
    Design,
    /// The right side of the comparison.
    Other,
    /// Any number of styles for the contact sheet.
    Sheet,
}

#[derive(Default)]
pub struct State {
    pub library: Library,
    open: Option<Target>,
    /// Where the popover was in the last frame.
    popover: Option<Rect>,
    /// Zoom and place of the view to go back to when the popover closes.
    view: Option<(f32, egui::Vec2)>,
    /// The part of the window that shows the design.
    canvas: Option<Rect>,
    /// Being tried on in this frame; the document knows nothing of it.
    trial: Option<Look>,
    /// What the popover, which is drawn after the canvas, wants to try on in the next frame.
    next: Option<Look>,
    pub palettes: palettes::State,
    group: String,
    /// Name being typed, for a new look or the one with this number.
    naming: Option<(Option<usize>, String)>,
    toast: Option<Toast>,
    compare: Option<compare::Compare>,
    sheet: compare::Sheet,
    /// Group and number of the first style that the panel shows.
    near: (&'static str, usize),
    looks_file: Option<Receiver<(String, Vec<u8>)>>,
}

struct Toast {
    title: String,
    detail: String,
    until: f64,
}

pub const STORAGE_KEY: &str = "library";
const OWN: &str = "own:";

impl State {
    pub fn load(storage: Option<&dyn eframe::Storage>) -> State {
        let library = storage.and_then(|s| s.get_string(STORAGE_KEY)).map(|s| Library::from_json(&s)).unwrap_or_default();
        State { library, ..State::default() }
    }

    /// Takes in what another window has stored since `base` was.
    pub fn take_in(&mut self, base: &Library, theirs: &Library) {
        let named = self.naming.as_ref().and_then(|n| n.0).and_then(|i| self.library.looks.get(i)).map(|l| l.name.clone());
        self.library.take_in(base, theirs);
        let place = |name: &str| self.library.looks.iter().position(|l| l.name == name);
        // The look being renamed may have moved, or be gone.
        if let (Some(name), Some((which, _))) = (named, &mut self.naming) {
            *which = place(&name);
            if which.is_none() {
                self.naming = None;
            }
        }
        self.sheet.ids.retain(|id| id.strip_prefix(OWN).is_none_or(|name| place(name).is_some()));
    }

    #[cfg(test)]
    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string(STORAGE_KEY, self.library.to_json());
    }

    pub fn open(&mut self) {
        self.open = Some(Target::Design);
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The view was fitted to another design: that is the one to go back to.
    pub fn forget_view(&mut self) {
        self.view = self.view.map(|_| (1.0, egui::Vec2::ZERO));
    }

    #[cfg(test)]
    pub fn is_comparing(&self) -> bool {
        self.compare.is_some()
    }

    pub fn sheet_open(&self) -> bool {
        self.sheet.open
    }

    pub fn close_sheet(&mut self) {
        self.sheet.open = false;
        if self.open == Some(Target::Sheet) {
            self.open = None;
        }
    }

    /// Ends the contact sheet and the comparison, so that the canvas shows the design alone.
    pub fn close_views(&mut self) {
        self.close_sheet();
        self.compare = None;
        if self.open == Some(Target::Other) {
            self.open = None;
        }
    }

    #[cfg(test)]
    pub fn popover_rect(&self) -> Option<Rect> {
        self.popover
    }

    /// Lets the canvas show `look` for as long as this is called every frame, from a panel.
    pub fn try_on(&mut self, look: Look) {
        self.trial = Some(look);
    }

    pub fn toast(&mut self, ctx: &Context, title: &str, detail: impl Into<String>) {
        let until = ctx.input(|i| i.time) + 1.6;
        self.toast = Some(Toast { title: title.into(), detail: detail.into(), until });
    }

    /// The look behind an id: a style, or `own:` and the name of a saved look.
    fn look(&self, doc: &Document, id: &str) -> Option<Look> {
        match id.strip_prefix(OWN) {
            Some(name) => self.library.looks.iter().find(|l| l.name == name).cloned(),
            None => util::find(style::ALL, id).map(|i| Look::with_kind(doc, i.id)),
        }
    }
}

/// The design as the canvas should show it: with the look that is being tried on.
pub fn shown(app: &App) -> Document {
    match (&app.styles.trial, app.styles.open) {
        (Some(look), Some(Target::Design) | None) => look.applied(&app.studio.doc),
        _ => app.studio.doc.clone(),
    }
}

/// The part of the canvas that the popover leaves free. The whole design is to be seen there while
/// a style is chosen, however far the view was zoomed in; closing the popover brings that view back.
pub fn free_area(app: &mut App, ctx: &Context, area: Rect) -> Rect {
    if app.styles.is_open() {
        if app.styles.view.is_none() {
            app.styles.view = Some((app.canvas.zoom, app.canvas.pan));
            app.canvas.fit();
        }
    } else if let Some((zoom, pan)) = app.styles.view.take() {
        (app.canvas.zoom, app.canvas.pan) = (zoom, pan);
    }
    let covered = app.styles.popover.filter(|_| app.styles.is_open());
    let below = switcher::lies_below(ctx);
    let x = covered.filter(|_| !below).map_or(area.min.x, |p| p.max.x);
    // The canvas keeps room for its own bar, which is under the popover then.
    let y = covered.filter(|_| below).map_or(area.max.y, |p| p.min.y + crate::canvas::BAR);
    let time = ctx.global_style().animation_time;
    let x = ctx.animate_value_with_time(egui::Id::unique("free canvas"), x, time);
    let y = ctx.animate_value_with_time(egui::Id::unique("free canvas, height"), y, time);
    let corner = egui::pos2(x.min(area.max.x - 160.0).max(area.min.x), area.min.y);
    let free = Rect::from_min_max(corner, egui::pos2(area.max.x, y.max(area.min.y + 160.0).min(area.max.y)));
    app.styles.canvas = Some(free);
    free
}

/// Call before anything is drawn.
pub fn begin(app: &mut App, ctx: &Context) {
    app.styles.trial = app.styles.next.clone();
    global_keys(app, ctx);
}

/// Keys that work everywhere, even while typing in the popover's search field.
fn global_keys(app: &mut App, ctx: &Context) {
    if app.has_dialog() {
        return;
    }
    // Behind the gallery of designs nobody would see the style change.
    let hidden = app.tool == crate::panels::Tool::Start;
    for (key, step) in [(Key::ArrowLeft, -1), (Key::ArrowRight, 1)].into_iter().filter(|_| !hidden) {
        for _ in 0..ctx.input_mut(|i| i.count_and_consume_key(Modifiers::ALT, key)) {
            cycle(app, ctx, step);
        }
    }
    if app.in_use.open {
        // Escape leaves that view, not what is behind it.
        return;
    }
    if app.canvas.is_dragging() || app.canvas.is_selecting() || crate::inks::is_probing(ctx) {
        // Escape first ends what the pointer is doing.
        return;
    }
    let escape = || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let s = &mut app.styles;
    if s.naming.is_some() {
        if escape() {
            s.naming = None;
        }
    } else if s.is_open() {
        if escape() {
            s.open = None;
        }
    } else if egui::Popup::is_any_open(ctx) {
        // Escape closes that first.
    } else if (s.sheet.open || s.compare.is_some()) && !hidden && !app.was_typing && !ctx.text_edit_focused() && escape() {
        s.sheet.open = false;
        s.compare = None;
    }
}

/// Keys for when no text is being typed.
pub fn plain_keys(app: &mut App, ctx: &Context) {
    for (key, step) in [(Key::Comma, -1), (Key::Period, 1)] {
        for _ in 0..ctx.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key)) {
            cycle(app, ctx, step);
        }
    }
}

pub fn cycle(app: &mut App, ctx: &Context, step: i32) {
    let id = neighbour(&app.studio.doc.style.kind, step);
    app.studio.doc.style.kind = id.into();
    (app.styles.trial, app.styles.next) = (None, None);
    let at = style::ALL.iter().position(|i| i.id == id).unwrap_or(0);
    app.styles.toast(ctx, style_name(id), format!("{} · {} of {}", style::ALL[at].group, at + 1, style::ALL.len()));
}

pub fn surprise_me(app: &mut App, ctx: &Context) {
    let seed = ctx.input(|i| i.time).to_bits() ^ app.studio.doc.style.seed as u64;
    let look = surprise(&app.studio.doc, seed);
    look.apply(&mut app.studio.doc);
    let colours = look.palette.as_ref().map_or("your colours".to_string(), |p| p.name.clone());
    app.styles.toast(ctx, &look.name, colours);
}

/// Popover, toast and file dialogs. Call after everything else has been drawn.
pub fn show(app: &mut App, ctx: &Context) {
    let before = app.styles.next.take();
    receive(app, ctx);
    palettes::receive(app, ctx);
    switcher::popover(app, ctx);
    if app.styles.next != before {
        ctx.request_repaint();
    }
    toast(app, ctx);
}

fn receive(app: &mut App, ctx: &Context) {
    let Some((name, data)) = app.styles.looks_file.as_ref().and_then(|f| f.try_recv().ok()) else { return };
    app.styles.looks_file = None;
    open_file(app, ctx, &name, &data);
}

/// Adds the looks and palettes in a file to the user's own.
pub fn open_file(app: &mut App, ctx: &Context, name: &str, data: &[u8]) {
    match std::str::from_utf8(data).map_err(|_| "it holds no looks.".to_string()).and_then(|t| app.styles.library.import(t)) {
        Ok((0, 0)) => app.say(ctx, format!("You already have everything in {name}")),
        Ok((looks, palettes)) => app.say(ctx, format!("Added {}", counted(looks, palettes))),
        Err(e) => app.complain(ctx, format!("Could not open {name}: {}", e.lines().next().unwrap_or_default())),
    }
}

fn counted(looks: usize, palettes: usize) -> String {
    let some = |n: usize, one: &str| (n > 0).then(|| format!("{n} {one}{}", if n == 1 { "" } else { "s" }));
    [some(looks, "look"), some(palettes, "palette")].into_iter().flatten().collect::<Vec<_>>().join(" and ")
}

fn toast(app: &mut App, ctx: &Context) {
    let now = ctx.input(|i| i.time);
    let (Some(t), Some(area)) = (&app.styles.toast, app.styles.canvas) else { return };
    if t.until < now {
        app.styles.toast = None;
        return;
    }
    let fade = ((t.until - now) / 0.3).min(1.0) as f32;
    egui::Area::new(egui::Id::unique("style name"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(area.center_top() + vec2(0.0, 18.0))
        .pivot(Align2::CENTER_TOP)
        .show(ctx, |ui| {
            ui.set_opacity(fade);
            let c = tones(ui);
            Frame::new().fill(c.panel).stroke(egui::Stroke::new(1.0, c.line)).corner_radius(8.0).inner_margin(Margin::symmetric(18, 8)).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(RichText::new(&t.title).font(theme::heading(21.0))).extend());
                    ui.add(egui::Label::new(RichText::new(&t.detail).color(c.weak)).extend());
                });
            });
        });
    ctx.request_repaint_after(std::time::Duration::from_millis(if fade < 1.0 { 16 } else { 100 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_read_well() {
        assert_eq!(counted(1, 0), "1 look");
        assert_eq!(counted(2, 1), "2 looks and 1 palette");
    }

    #[test]
    fn ids_lead_to_looks() {
        let mut s = State::default();
        let doc = Document::default();
        assert!(s.look(&doc, "own:Mine").is_none());
        s.library.add_look(Look { name: "Mine".into(), ..Look::with_kind(&doc, "chalk") });
        assert_eq!(s.look(&doc, "own:Mine").unwrap().style.kind, "chalk");
        assert_eq!(s.look(&doc, "etching").unwrap().style.kind, "etching");
        assert!(s.look(&doc, "nonsense").is_none());
    }
}
