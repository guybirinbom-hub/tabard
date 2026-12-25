//! Where a layer sits: position, size and turning, lining up several, and charges on a band.

use crate::app::App;
use crate::controls::{self, amount, number, small_icon, Unit};
use crate::several::{coat_geom, Align, Extent};
use crate::studio::layer_label;
use crate::widgets::{self, heading, plain_sample, search_box, section, tile};
use crate::{canvas, icons};
use eframe::egui::{self, vec2, Popup, PopupCloseBehavior, Rect, Ui};
use tabard_core::kurbo::{Point, Shape as _, Vec2};
use tabard_core::*;

pub fn show(app: &mut App, ui: &mut Ui) {
    let geom = coat_geom(&app.studio.doc, &app.studio.path);
    let flag = is_flag(app);
    let Some(layer) = app.studio.selected_layer_mut() else { return };
    if let LayerKind::Ordinary(o) = &mut layer.kind {
        shift(ui, o, &geom);
    } else {
        // That of letters stands beside their font, and what fills the field has only that of its copies.
        let sized = match &layer.kind {
            LayerKind::Text(_) => None,
            LayerKind::Charges(g) if arrange::fills_field(&g.arrangement.kind) => None,
            LayerKind::Charges(g) => Some(arrange::most_size(&g.arrangement.kind).min(2.0)),
            _ => Some(2.0),
        };
        let placed = !matches!(&layer.kind, LayerKind::Charges(g) if !arrange::moves(&g.arrangement.kind));
        let Some(t) = layer.transform_mut() else { return };
        section(ui, "Position", true, |ui| transform(ui, t, &geom, flag, placed, sized));
    }
}

/// Flags have hoist and fly instead of dexter and sinister.
fn is_flag(app: &App) -> bool {
    let kind = &app.studio.doc.shape.kind;
    util::find(shapes::ALL, kind).is_some_and(|i| matches!(i.group, "Flags" | "Banners"))
}

fn whereabouts(ui: &mut Ui, t: &mut Transform, geom: &Geom, flag: bool) {
    ui.horizontal_top(|ui| {
        controls::position_pad(ui, geom, flag, &mut t.x, &mut t.y);
        ui.vertical(|ui| {
            let field = |ui: &mut Ui, label: &str, v: &mut f64| {
                ui.horizontal(|ui| {
                    let (at, _) = ui.allocate_exact_size(vec2(48.0, 24.0), egui::Sense::hover());
                    ui.painter().text(at.left_center(), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(15.0), crate::theme::tones(ui).weak);
                    number(ui, v, -1.0..=2.0, Unit::Percent, 66.0);
                });
            };
            field(ui, "Across", &mut t.x);
            field(ui, "Down", &mut t.y);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if small_icon(ui, icons::ALIGN_CENTER_HORIZONTAL, "Centre from side to side", true).clicked() {
                    t.x = (geom.center.x - geom.rect.x0) / geom.rect.width();
                }
                if small_icon(ui, icons::ALIGN_CENTER_VERTICAL, "Centre from top to bottom", true).clicked() {
                    t.y = (geom.center.y - geom.rect.y0) / geom.rect.height();
                }
                flips(ui, t);
            });
        });
    });
}

/// `placed`: it goes where it is put. `sized`: the largest size that makes a difference, if any does.
fn transform(ui: &mut Ui, t: &mut Transform, geom: &Geom, flag: bool, placed: bool, sized: Option<f64>) {
    if placed {
        whereabouts(ui, t, geom, flag);
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            flips(ui, t);
            ui.weak("This layout has its place on the field.");
        });
    }
    if let Some(most) = sized {
        amount(ui, "Size", &mut t.size, 0.02..=most, 0.7, Unit::Percent);
    }
    controls::angle(ui, "Turned", &mut t.rotate);
    amount(ui, "Stretch", &mut t.stretch, 0.3..=3.0, 1.0, Unit::Percent);
}

fn flips(ui: &mut Ui, t: &mut Transform) {
    widgets::toggle(ui, &mut t.flip_x, icons::FLIP_HORIZONTAL, "Mirror sideways");
    widgets::toggle(ui, &mut t.flip_y, icons::FLIP_VERTICAL, "Upside down");
}

/// The size from which on a band changes no more, so that no slider goes further. Remembered, as
/// it takes a few dozen outlines.
pub fn most_size(ui: &Ui, o: &Ordinary, geom: &Geom) -> f64 {
    let id = egui::Id::unique(("most size", &o.kind, o.count, geom.rect.width() as i64, geom.rect.height() as i64));
    if let Some(known) = ui.data(|d| d.get_temp(id)) {
        return known;
    }
    let area = |size: f64| {
        let o = Ordinary { size, kind: o.kind.clone(), count: o.count, ..Default::default() };
        tabard_core::geom::boolean(&ordinaries::outline(&o, geom), &geom.path, tabard_core::geom::BoolOp::Intersect).area().abs()
    };
    let last = area(3.0);
    let same = |size: &f64| (area(*size) - last).abs() < 1e-4 * geom.rect.area();
    let most = (4..12).rev().map(|i| f64::from(i) / 4.0).take_while(same).last().unwrap_or(3.0);
    ui.data_mut(|d| d.insert_temp(id, most));
    most
}

/// Whether a line can be seen on a band. The one ornament of some lies past the edge of the field or
/// has no place on a ring. Remembered like [`most_size`].
pub fn takes_line(ui: &Ui, o: &Ordinary, geom: &Geom, line: &str) -> bool {
    if !tabard_core::lines::is_in_the_middle(line) {
        return true;
    }
    let id = egui::Id::unique(("takes line", &o.kind, line, geom.rect.width() as i64, geom.rect.height() as i64));
    if let Some(known) = ui.data(|d| d.get_temp(id)) {
        return known;
    }
    let with = |line: &str| ordinaries::outline(&Ordinary { kind: o.kind.clone(), line: tabard_core::Line { kind: line.into(), ..Default::default() }, ..Default::default() }, geom);
    let differs = with(line).elements() != with("plain").elements();
    ui.data_mut(|d| d.insert_temp(id, differs));
    differs
}

/// Whether shifting a band across and down makes a difference.
pub fn moves(o: &Ordinary, geom: &Geom) -> (bool, bool) {
    if !ordinaries::supports(&o.kind).offset {
        return (false, false);
    }
    // Outlines run past the field, so compare what shows inside it.
    let (r, n) = (geom.rect, 24);
    let shown = |x: f64, y: f64| -> Vec<bool> {
        let o = Ordinary { offset: (x, y), kind: o.kind.clone(), ..Default::default() };
        let body = ordinaries::outline(&o, geom);
        let spots = (0..n * n).map(|i| Point::new(r.x0 + r.width() * (f64::from(i % n) + 0.5) / f64::from(n), r.y0 + r.height() * (f64::from(i / n) + 0.5) / f64::from(n)));
        spots.filter(|p| geom.path.winding(*p) != 0).map(|p| body.winding(p) != 0).collect()
    };
    let home = shown(0.0, 0.0);
    (home != shown(0.1, 0.0), home != shown(0.0, 0.1))
}

fn shift(ui: &mut Ui, o: &mut Ordinary, geom: &Geom) {
    let id = egui::Id::unique(("moves", &o.kind, geom.rect.width() as i64, geom.rect.height() as i64));
    let (across, down) = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| moves(o, geom));
    ui.data_mut(|d| d.insert_temp(id, (across, down)));
    if !across && !down {
        return;
    }
    section(ui, "Position", true, |ui| {
        if across {
            amount(ui, "Across", &mut o.offset.0, -0.5..=0.5, 0.0, Unit::Percent);
        }
        if down {
            amount(ui, "Down", &mut o.offset.1, -0.5..=0.5, 0.0, Unit::Percent);
        }
    });
}

// ---- Several layers ----

/// Extents of layers in fractions of the field they lie on. Worked out anew, because the picture on
/// the canvas may lag behind: a second click on a button would move everything once more.
pub fn extents(doc: &Document, ids: &[u64]) -> Vec<Extent> {
    let out = render(doc, &RenderOptions { draft: true, externals: false, ..Default::default() });
    out.layers.iter().filter(|b| ids.contains(&b.id)).map(|b| (b.id, canvas::share_of_field(b))).collect()
}

const ALIGNMENTS: &[(Align, &str, &str)] = &[
    (Align::Left, icons::ALIGN_LEFT, "Line up on the left"),
    (Align::Center, icons::ALIGN_CENTER_HORIZONTAL, "Centre side to side"),
    (Align::Right, icons::ALIGN_RIGHT, "Line up on the right"),
    (Align::Top, icons::ALIGN_TOP, "Line up at the top"),
    (Align::Middle, icons::ALIGN_CENTER_VERTICAL, "Centre top to bottom"),
    (Align::Bottom, icons::ALIGN_BOTTOM, "Line up at the bottom"),
];

/// Buttons that line up the selection; shared with the canvas toolbar.
pub fn align_buttons(app: &mut App, ui: &mut Ui) {
    let ids = app.studio.selected_ids();
    for (to, icon, tip) in ALIGNMENTS {
        if widgets::icon_button(ui, icon, tip).clicked() {
            let e = extents(&app.studio.doc, &ids);
            app.studio.align(*to, &e);
        }
    }
}

pub fn group(app: &mut App, ui: &mut Ui) {
    let ids = app.studio.selected_ids();
    heading(ui, &format!("{} layers", ids.len()));
    let names: Vec<String> = app.studio.selected_layers().into_iter().map(layer_label).collect();
    ui.add(egui::Label::new(egui::RichText::new(names.join(", ")).color(crate::theme::tones(ui).weak)).wrap());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        align_buttons(app, ui);
    });
    ui.horizontal(|ui| {
        for (across, icon, text) in [(true, icons::ARROWS_HORIZONTAL, "Space across"), (false, icons::ARROWS_VERTICAL, "Space down")] {
            let b = ui.add_enabled(ids.len() > 2, egui::Button::new(format!("{icon}  {text}")));
            if b.on_hover_text("Make the gaps equal").on_disabled_hover_text("Needs three or more layers").clicked() {
                let e = extents(&app.studio.doc, &ids);
                app.studio.distribute(across, &e);
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button(format!("{}  Duplicate", icons::COPY)).clicked() {
            app.studio.duplicate_selected();
        }
        if ui.button(format!("{}  Delete", icons::TRASH)).clicked() {
            app.studio.delete_selected();
        }
    });
}

// ---- Choosing a charge ----

/// A charge on its own, as large as it goes, on a plain ground.
pub fn charge_picture(id: &str, ink: Ink, ground: Ink, palette: &Palette, assets: &std::collections::BTreeMap<String, CustomArt>) -> Document {
    let mut d = plain_sample(Coat::plain(ground).with(Layer::charge(id, ink).at(0.5, 0.5, 0.84)));
    d.palette = palette.clone();
    d.assets = assets.clone();
    d
}

/// Button showing the charge; opens a searchable grid of all of them. Returns the one chosen.
pub fn charge_button(app: &mut App, ui: &mut Ui, current: &str, name: &str) -> Option<String> {
    let doc = &app.studio.doc;
    let make = || charge_picture(current, "or".into(), "azure".into(), &doc.palette, &doc.assets);
    let tex = app.thumbs.live("charge now", app.thumbs.design(), 96, make);
    let b = widgets::picture_button(ui, tex.as_ref(), name);
    charge_popup(app, &b)
}

fn charge_popup(app: &mut App, button: &egui::Response) -> Option<String> {
    Popup::menu(button)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(372.0);
            let query = search_box(ui, "swap charge");
            let list = charges::search(&query);
            if list.is_empty() {
                ui.weak("No charge by that name. Try a simpler word, such as “bird”.");
            }
            let (cols, size) = (4, 84.0);
            let mut chosen = None;
            egui::ScrollArea::vertical().max_height(400.0).show_rows(ui, size + 20.0, list.len().div_ceil(cols), |ui, rows| {
                for r in rows {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for c in list.iter().skip(r * cols).take(cols) {
                            if charge_tile(app, ui, &c.id, &c.name, size).clicked() {
                                chosen = Some(c.id.clone());
                                ui.close();
                            }
                        }
                    });
                }
            });
            chosen
        })
        .and_then(|r| r.inner)
}

fn charge_tile(app: &mut App, ui: &mut Ui, id: &str, name: &str, size: f32) -> egui::Response {
    let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
    let make = || charge_picture(id, "or".into(), "azure".into(), &Palette::default(), &Default::default());
    let tex = seen.then(|| app.thumbs.get(&format!("pick:{id}"), 130, make)).flatten();
    tile(ui, tex.as_ref(), name, size, false)
}

// ---- Charges on a band ----

const POPULAR: &[&str] = &["mullet", "fleur_de_lis", "rose", "escallop", "crescent", "roundel"];

/// Charges to lay on the selected band, sized and spaced to suit it.
pub fn on_band(app: &mut App, ui: &mut Ui, id: u64) {
    let mut chosen = None;
    let size = ((ui.available_width() + 5.0) / POPULAR.len() as f32 - 5.0).min(48.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for charge in POPULAR {
            let (rect, resp) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::click());
            let t = crate::theme::tones(ui);
            let make = || charge_picture(charge, "or".into(), "azure".into(), &Palette::default(), &Default::default());
            ui.painter().rect_filled(rect, 5.0, if resp.hovered() { t.raised } else { t.sunken });
            if let Some(tex) = app.thumbs.get(&format!("pick:{charge}"), 130, make) {
                widgets::picture(ui.painter(), &tex, rect.shrink(3.0));
            }
            let name = charges::get(charge).map_or(*charge, |c| c.name.as_str());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
            if resp.on_hover_text(format!("{name} on this band")).clicked() {
                chosen = Some(charge.to_string());
            }
        }
    });
    let more = ui.button(format!("Another charge…  {}", icons::CARET_DOWN));
    chosen = chosen.or_else(|| charge_popup(app, &more));
    if let Some(c) = chosen {
        let geom = coat_geom(&app.studio.doc, &app.studio.path);
        let layer = app.studio.coat().layers.iter().find(|l| l.id == id);
        if let Some(LayerKind::Ordinary(o)) = layer.map(|l| &l.kind) {
            let mut g = charges_on(o, &geom, &c, charges::aspect(&app.studio.doc, &c, &Default::default()));
            g.fill = suggest::ink_on(&app.studio.doc, std::slice::from_ref(&o.fill)).into();
            app.studio.add(Layer::new(LayerKind::Charges(g)));
        }
    }
}

/// Layout, number and direction across which the band is thinnest, by the start of its id.
const ON_BANDS: &[(&str, &str, u32, (f64, f64))] = &[
    ("fess_couped", "in_fess", 3, (0.0, 1.0)),
    ("fess", "in_fess", 3, (0.0, 1.0)),
    ("bar", "in_fess", 3, (0.0, 1.0)),
    ("wave_band", "in_fess", 3, (0.0, 1.0)),
    ("chief", "in_fess", 3, (0.0, 1.0)),
    ("base", "in_fess", 3, (0.0, 1.0)),
    ("pale", "in_pale", 3, (1.0, 0.0)),
    ("pallet", "in_pale", 3, (1.0, 0.0)),
    ("canadian_pale", "single", 1, (1.0, 0.0)),
    ("hoist_band", "in_pale", 3, (1.0, 0.0)),
    ("fly_band", "in_pale", 3, (1.0, 0.0)),
    ("bend_sinister", "in_bend_sinister", 3, (1.0, 1.0)),
    ("bendlet_sinister", "in_bend_sinister", 3, (1.0, 1.0)),
    ("bend", "in_bend", 3, (1.0, -1.0)),
    ("chevron_inverted", "in_chevron_inverted", 3, (0.0, 1.0)),
    ("chevron", "in_chevron", 3, (0.0, 1.0)),
    ("cross", "in_cross", 5, (1.0, 1.0)),
    ("st_george_cross", "in_cross", 5, (1.0, 1.0)),
    ("saltire", "in_saltire", 5, (0.0, 1.0)),
    ("st_patrick", "in_saltire", 5, (0.0, 1.0)),
    ("bordure", "in_orle", 8, (0.0, 1.0)),
    ("orle", "in_orle", 8, (0.0, 1.0)),
];

/// A group of charges that lies on a band.
pub fn charges_on(o: &Ordinary, geom: &Geom, charge: &str, aspect: f64) -> ChargeGroup {
    let bare = Ordinary { cotises: 0, voided: false, edge: Stroke::default(), line: Line::default(), count: 1, ..o.clone() };
    let body = geom::boolean(&ordinaries::outline(&bare, geom), &geom.path, geom::BoolOp::Intersect);
    let area = if body.elements().is_empty() { geom.rect } else { body.bounding_box() };
    let known = ON_BANDS.iter().filter(|b| o.kind.starts_with(b.0)).max_by_key(|b| b.0.len());
    let (layout, n, across) = known.map_or(("single", 1, (0.0, 1.0)), |b| (b.1, b.2, b.3));
    let mut at = area.center();
    let mut thick = area.width().min(area.height());
    if layout != "single" {
        if matches!(layout, "in_cross" | "in_saltire" | "in_bend" | "in_bend_sinister") {
            at = geom.center + Vec2::new(o.offset.0 * geom.rect.width(), o.offset.1 * geom.rect.height());
        }
        let dir = Vec2::new(across.0, across.1).normalize();
        let start = if layout == "in_orle" || layout.starts_with("in_chevron") { Point::new(geom.center.x, edge_of(&body, geom)) } else { at };
        thick = thickness(&body, start, dir, geom.unit);
    }
    // Upright size that fits the band with some air around it.
    let room = thick * 0.74 / if layout == "in_pale" { aspect.min(1.0) } else { (1.0 / aspect).min(1.0) }.max(0.3);
    let place = Transform { x: (at.x - geom.rect.x0) / geom.rect.width(), y: (at.y - geom.rect.y0) / geom.rect.height(), ..Default::default() };
    let ground = o.fill.main_ink();
    let ink: Ink = if crate::several::is_metal(ground) { "gules" } else { "or" }.into();
    let mut g = ChargeGroup { charge: charge.into(), fill: ink.into(), transform: place, ..Default::default() };
    if layout == "single" {
        g.transform.size = room.min(area.width().min(area.height()) * 0.8) / geom.unit;
        return g;
    }
    g.transform.size = 0.74;
    g.arrangement = Arrangement { follow: layout.starts_with("in_chevron") || layout.starts_with("in_bend"), ..Arrangement::of(layout, n) };
    let natural = arrange::places(&g.arrangement, &g.transform, geom, aspect).first().map_or(1.0, |p| p.size);
    g.arrangement.item = (room / natural).clamp(0.05, 1.1);
    settle(g, &body, geom, aspect)
}

/// Shifts, tightens or shrinks a group until its copies lie on the band as well as they can.
fn settle(g: ChargeGroup, body: &kurbo::BezPath, geom: &Geom, aspect: f64) -> ChargeGroup {
    let off = |g: &ChargeGroup| -> usize {
        let places = arrange::places(&g.arrangement, &g.transform, geom, aspect);
        let rim = |p: &render::Place| {
            let (c, r) = (p.center, p.size * 0.5);
            (0..8).filter(|i| body.winding(c + Vec2::from_angle(f64::from(*i) * 0.785) * r) == 0).count()
        };
        places.iter().map(rim).sum()
    };
    let mut best = (off(&g), g.clone());
    for item in [1.0, 0.9, 0.8] {
        for step in 0..45 {
            // Small changes first.
            let (spread, down) = ([1.0, 0.9, 1.1, 0.8, 1.2][step % 5], [0.0, 0.03, -0.03, 0.06, -0.06, 0.09, -0.09, 0.12, -0.12][step / 5]);
            let mut t = g.clone();
            t.arrangement.item *= item;
            t.arrangement.spread *= spread;
            t.transform.y += down;
            let n = off(&t);
            if n < best.0 {
                best = (n, t);
            }
        }
        if best.0 == 0 {
            break;
        }
    }
    best.1
}

/// The first point of the body on the field's axis, from the top.
fn edge_of(body: &kurbo::BezPath, geom: &Geom) -> f64 {
    let step = geom.rect.height() / 200.0;
    let x = geom.center.x;
    (0..200).map(|i| geom.rect.y0 + (i as f64 + 0.5) * step).find(|y| body.winding(Point::new(x, *y)) != 0).unwrap_or(geom.center.y)
}

/// How thick a body is at a point, measured both ways along `dir`.
fn thickness(body: &kurbo::BezPath, at: Point, dir: Vec2, unit: f64) -> f64 {
    let step = unit / 200.0;
    let way = |d: Vec2| (0..200).take_while(|i| body.winding(at + d * (*i as f64 * step)) != 0).count() as f64 * step;
    (way(dir) + way(-dir)).max(unit * 0.03)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charges_fit_on_every_band() {
        for shape in ["heater", "flag"] {
            let geom = shapes::geom(&Shape::of(shape));
            for i in ordinaries::ALL {
                let o = Ordinary { kind: i.id.into(), ..Default::default() };
                let g = charges_on(&o, &geom, "mullet", 1.0);
                let places = arrange::places(&g.arrangement, &g.transform, &geom, 1.0);
                assert!(!places.is_empty() && places.iter().all(|p| p.size > 1.0 && p.size < geom.unit), "{}", i.id);
            }
        }
    }

    #[test]
    fn stars_stay_inside_a_fess() {
        let geom = shapes::geom(&Shape::of("heater"));
        let o = Ordinary::default();
        let g = charges_on(&o, &geom, "mullet", 1.0);
        let body = ordinaries::outline(&o, &geom).bounding_box();
        let places = arrange::places(&g.arrangement, &g.transform, &geom, 1.0);
        assert_eq!(places.len(), 3);
        assert!(places.iter().all(|p| p.size < body.height() && body.contains(p.center)));
    }

    #[test]
    fn bands_move_only_where_it_shows() {
        let geom = shapes::geom(&Shape::of("flag"));
        let of = |kind: &str| moves(&Ordinary { kind: kind.into(), ..Default::default() }, &geom);
        assert_eq!(of("fess"), (false, true));
        assert_eq!(of("pale"), (true, false));
        assert_eq!(of("cross"), (true, true));
    }

    #[test]
    fn stars_lie_on_the_legs_of_a_chevron() {
        let geom = shapes::geom(&Shape::of("heater"));
        let o = Ordinary { kind: "chevron".into(), offset: (0.0, 0.08), ..Default::default() };
        let g = charges_on(&o, &geom, "mullet", 1.0);
        let body = ordinaries::outline(&o, &geom);
        for p in arrange::places(&g.arrangement, &g.transform, &geom, 1.0) {
            let out = (0..8).filter(|i| body.winding(p.center + Vec2::from_angle(f64::from(*i) * 0.785) * p.size * 0.4) == 0).count();
            assert!(out <= 1, "{out} at {:?}", p.center);
        }
    }

    #[test]
    fn popular_charges_exist() {
        assert!(POPULAR.iter().all(|c| charges::get(c).is_some()));
    }
}
