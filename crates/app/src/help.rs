//! Keys and mouse, the short tour for newcomers, and where everything comes from.

use crate::app::App;
use crate::commands::{self, Menu};
use crate::theme::{self, tones};
use crate::widgets::{dialog_width, heading, primary};
use eframe::egui::{self, pos2, vec2, Align2, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui};

/// What the mouse and the remaining keys do.
const MORE: &[(&str, &[(&str, &str)])] = &[
    ("Mouse", &[
        ("Click", "Select a part of the design"),
        ("Drag", "Move, resize, turn"),
        ("Double-click", "Go inside a small shield"),
        ("Right-click", "Menu for what is there"),
        ("Wheel", "Zoom at the pointer"),
        ("Space + drag", "Move the view"),
        ("Shift + drag", "Keep to one direction"),
        ("Ctrl + drag", "Ignore the centre lines"),
    ]),
    ("Selected layer", &[
        ("Arrows", "Nudge; with Shift, further"),
        ("Esc", "Let go, then leave the small shield"),
    ]),
    ("Tools and styles", &[
        ("Alt+1 to Alt+0", "Tools, from the top"),
        ("Alt+Left, Alt+Right", "Previous or next style"),
    ]),
];

pub fn shortcuts(ui: &mut Ui) -> bool {
    dialog_width(ui, 760.0);
    heading(ui, "Keyboard and mouse");
    let room = ui.ctx().content_rect().height() - 190.0;
    egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
        let ctx = ui.ctx().clone();
        let n = if ui.available_width() < 560.0 { 1 } else { 3 };
        ui.columns(n, |cols| {
            group(&mut cols[0], "File", &keys(&ctx, Menu::File));
            group(&mut cols[0], "Help", &keys(&ctx, Menu::Help));
            group(&mut cols[0], MORE[2].0, &owned(MORE[2].1));
            group(&mut cols[1 % n], "Edit", &keys(&ctx, Menu::Edit));
            group(&mut cols[1 % n], MORE[1].0, &owned(MORE[1].1));
            group(&mut cols[2 % n], MORE[0].0, &owned(MORE[0].1));
            group(&mut cols[2 % n], "View", &keys(&ctx, Menu::View));
        });
    });
    ui.add_space(8.0);
    ui.add(egui::Button::new("Close").min_size(vec2(0.0, 32.0))).clicked()
}

fn owned(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

fn keys(ctx: &egui::Context, menu: Menu) -> Vec<(String, String)> {
    let list = commands::ALL.iter().filter(|c| c.menu == menu && commands::exists(c.action));
    list.filter_map(|c| Some((commands::keys_text(ctx, &c.keys?), c.name.trim_end_matches('…').to_string()))).collect()
}

fn group(ui: &mut Ui, title: &str, rows: &[(String, String)]) {
    let t = tones(ui);
    ui.add_space(4.0);
    ui.label(RichText::new(title).font(theme::heading(15.0)).color(t.weak));
    ui.spacing_mut().item_spacing.y = 4.0;
    for (key, what) in rows {
        ui.horizontal_wrapped(|ui| {
            Frame::new().fill(t.raised).corner_radius(4.0).inner_margin(Margin::symmetric(6, 1)).show(ui, |ui| {
                ui.label(RichText::new(key).font(theme::bold(13.0)));
            });
            ui.label(RichText::new(what).size(14.0));
        });
    }
    ui.add_space(6.0);
}

pub fn about(app: &mut App, ui: &mut Ui) -> bool {
    dialog_width(ui, 400.0);
    ui.vertical_centered(|ui| {
        ui.add_space(6.0);
        app_icon(app, ui, 112.0);
        ui.label(RichText::new("Tabard").font(theme::heading(34.0)));
        ui.weak(format!("Version {}", env!("CARGO_PKG_VERSION")));
        ui.label("A workshop for flags, coats of arms, seals and badges.");
    });
    ui.add_space(8.0);
    ui.weak(
        "Charges come from Armoria and WappenWiki, Game-icons.net and Wikimedia Commons, each under the licence of its author. \
         Icons are by Phosphor, the interface is set in Alegreya. Before publishing or selling a design, check the credits of its charges when exporting.",
    );
    ui.add_space(10.0);
    ui.vertical_centered(|ui| ui.add(egui::Button::new("Close").min_size(vec2(90.0, 32.0))).clicked()).inner
}

/// The app's own shield, drawn like any other design.
pub fn app_icon(app: &mut App, ui: &mut Ui, size: f32) {
    let px = (size * ui.pixels_per_point()).ceil() as u32;
    let icon = || tabard_core::Document::from_json(include_str!("../../../packaging/icon.tabard")).unwrap_or_default();
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if let Some(tex) = app.thumbs.get(&format!("app icon {px}"), px, icon) {
        let s = tex.resolution_vec2();
        let place = Rect::from_center_size(rect.center(), s * (size / s.max_elem()));
        ui.painter().image(tex.id(), place, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
    }
}

// ---- Tour ----

/// A walk around the window for newcomers.
pub struct Tour {
    at: usize,
    /// The design when it began: whoever changes it needs no guide any more.
    doc: tabard_core::Document,
}

impl Tour {
    pub fn new(doc: &tabard_core::Document) -> Tour {
        Tour { at: 0, doc: doc.clone() }
    }
}

/// What a tip is about.
#[derive(Clone, Copy)]
enum Spot {
    Rail,
    Design,
    Style,
    Finder,
}

const TIPS: [(Spot, &str, &str); 4] = [
    (Spot::Rail, "Work from the top down", "Pick a shape, colour its field, lay bands and charges on it, then dress it with helm, crest and motto."),
    (Spot::Design, "Touch the design itself", "Click any part to change it. Drag to move it, use its corners to resize, and the wheel to look closer."),
    (Spot::Style, "One design, many styles", "This button turns the same arms into gilded metal, stained glass, embroidery, an engraving and more."),
    (Spot::Finder, "Know what you want?", "Press Ctrl+K and type it: “lion”, “wreath”, “swiss shield”, “undo”. Everything is one step away."),
];

/// Shows the current tip in a corner of the canvas and a ring around what it is about. Everything
/// stays usable meanwhile.
pub fn tour(app: &mut App, ctx: &egui::Context) {
    let Some(tour) = &app.tour else { return };
    let at = tour.at;
    let Some((spot, title, text)) = TIPS.get(at).filter(|_| tour.doc == app.studio.doc) else {
        return end_tour(app);
    };
    let ring = match spot {
        Spot::Rail => Some(app.places.rail),
        Spot::Style => Some(app.places.style.expand(2.0)),
        Spot::Finder => Some(app.places.finder.expand(2.0)),
        Spot::Design => None,
    };
    let place = app.places.canvas.left_bottom() + vec2(14.0, -14.0 - crate::canvas::BAR);
    let mut next = false;
    let mut stop = false;
    let t = egui::Area::new(egui::Id::unique("tour")).order(egui::Order::Middle).pivot(Align2::LEFT_BOTTOM).fixed_pos(place).show(ctx, |ui| {
        let t = tones(ui);
        Frame::new().fill(t.raised).stroke(Stroke::new(1.0, t.gilt)).corner_radius(10.0).inner_margin(Margin::same(16)).shadow(ui.visuals().popup_shadow).show(ui, |ui| {
            ui.set_width((app.places.canvas.width() - 62.0).clamp(200.0, 270.0));
            ui.label(RichText::new(*title).font(theme::heading(18.0)));
            ui.label(*text);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                next = primary(ui, if at + 1 == TIPS.len() { "Start" } else { "Next" }).clicked();
                stop = at + 1 < TIPS.len() && ui.add(egui::Button::new("Skip").frame_when_inactive(false).min_size(vec2(0.0, 32.0))).clicked();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{} of {}", at + 1, TIPS.len())).font(FontId::proportional(13.0)).color(t.weak));
                });
            });
        });
        t
    });
    if let Some(r) = ring {
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::unique("tour ring")));
        p.rect_stroke(r, 8.0, Stroke::new(2.0, t.inner.gilt), StrokeKind::Inside);
    }
    if stop {
        end_tour(app);
    } else if let (true, Some(tour)) = (next, &mut app.tour) {
        tour.at += 1;
    }
}

pub fn end_tour(app: &mut App) {
    app.tour = None;
    app.settings.tour_done = true;
}

/// Ring around something that has the keyboard's attention.
pub fn focus_ring(ui: &Ui, r: &egui::Response, radius: f32) {
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect, radius, Stroke::new(2.0, tones(ui).gilt), StrokeKind::Inside);
    }
}
