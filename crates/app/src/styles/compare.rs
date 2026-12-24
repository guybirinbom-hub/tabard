//! Two styles side by side on the canvas, and the contact sheet with many.

use super::library::{neighbour, style_name, Look};
use super::switcher::{paint_picture, small};
use super::{State, Target};
use crate::app::App;
use crate::fingerprint;
use crate::canvas::{checkerboard, Map};
use crate::icons;
use crate::preview::{Ask, Preview};
use crate::theme::{self, tones};
use crate::widgets::{icon_button, no_pointer};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, Context, CursorIcon, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
};
use tabard_core::style;

pub struct Compare {
    pub look: Look,
    /// Where the divider stands across the design, 0..1.
    split: f32,
    preview: Preview,
}

pub fn start(app: &mut App, ctx: &Context) {
    let kind = &app.studio.doc.style.kind;
    let other = app.styles.library.favourites.iter().find(|f| *f != kind).and_then(|f| app.styles.look(&app.studio.doc, f));
    let look = other.unwrap_or_else(|| Look::with_kind(&app.studio.doc, if kind == "engraving" { neighbour(kind, 1) } else { "engraving" }));
    app.styles.compare = Some(Compare { look, split: 0.5, preview: app.preview.sibling(ctx) });
    app.styles.sheet.open = false;
    app.styles.open = None;
}

pub fn set_other(s: &mut State, look: Look) {
    if let Some(c) = &mut s.compare {
        c.look = look;
    }
}

/// Paints the other style over the right part of the canvas, with the divider and the names.
pub fn over_canvas(app: &mut App, ui: &mut Ui, area: Rect, map: &Map, ask: Ask) {
    let Some(c) = &mut app.styles.compare else { return };
    let trial = app.styles.trial.as_ref().filter(|_| app.styles.open == Some(Target::Other));
    // Everything but the style follows the design, so that edits show on both sides.
    let doc = trial.unwrap_or(&c.look).applied(&app.studio.doc);
    c.preview.follow(ui.ctx(), Ask { doc: &doc, ..ask });

    let t = tones(ui);
    let design = map.rect();
    let x = (design.min.x + c.split * design.width()).clamp(area.min.x + 12.0, area.max.x - 12.0);
    let right = Rect::from_min_max(pos2(x, area.min.y), area.max);
    let p = ui.painter_at(right);
    p.rect_filled(right, 0.0, t.desk);
    if let Some(pic) = &c.preview.picture {
        let v = pic.output.view;
        let r = Rect::from_min_max(map.screen(v.origin()), map.screen(tabard_core::kurbo::Point::new(v.x1, v.y1)));
        if doc.background.fill.is_none() && app.show_transparency {
            checkerboard(&p, r.intersect(right), t.sunken, t.panel);
        }
        c.preview.paint(&p, |at| map.screen(at), map.scale, 1.0 / ui.ctx().pixels_per_point());
    }

    let handle = ui.interact(Rect::from_x_y_ranges(x - 9.0..=x + 9.0, area.y_range()), ui.scope_id().with("divider"), Sense::drag());
    if handle.hovered() || handle.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    if let Some(at) = handle.interact_pointer_pos().filter(|_| handle.dragged()) {
        c.split = ((at.x - design.min.x) / design.width()).clamp(0.0, 1.0);
    }
    divider(ui, x, area);
    // The popover leaves no room for them.
    if !app.styles.is_open() {
        names(app, ui, x, area);
    }
}

fn divider(ui: &Ui, x: f32, area: Rect) {
    let t = tones(ui);
    let p = ui.painter_at(area);
    p.vline(x, area.y_range(), Stroke::new(4.0, Color32::from_black_alpha(110)));
    p.vline(x, area.y_range(), Stroke::new(2.0, t.on_accent));
    let c = pos2(x, area.center().y);
    p.circle(c, 15.0, t.accent, Stroke::new(1.5, t.on_accent));
    for (dx, icon) in [(-6.0, icons::CARET_LEFT), (6.0, icons::CARET_RIGHT)] {
        p.text(c + vec2(dx, 0.0), Align2::CENTER_CENTER, icon, theme::icon(13.0), t.on_accent);
    }
}

fn names(app: &mut App, ui: &mut Ui, x: f32, area: Rect) {
    let left = style_name(&app.studio.doc.style.kind);
    let right = app.styles.compare.as_ref().map_or(String::new(), |c| c.look.name.clone());
    let y = area.min.y + 10.0;
    // One below the other where they would cover each other.
    let below = if area.width() < 540.0 { 44.0 } else { 0.0 };
    let (from, to) = (area.min.x + 210.0, area.max.x - 310.0);
    let mut open = None;
    chip(ui, "left style", pos2(x.max(from).min(if below > 0.0 { area.max.x } else { to }) - 12.0, y), Align2::RIGHT_TOP, |ui| {
        if ui.button(format!("{left}  {}", icons::CARET_DOWN)).on_hover_text("Style of the design").clicked() {
            open = Some(Target::Design);
        }
    });
    let (mut keep, mut stop) = (false, false);
    chip(ui, "right style", pos2(x.min(to).max(area.min.x) + 12.0, y + below), Align2::LEFT_TOP, |ui| {
        if ui.button(format!("{right}  {}", icons::CARET_DOWN)).on_hover_text("Style to compare with").clicked() {
            open = Some(Target::Other);
        }
        keep = ui.button(format!("{}  Use", icons::CHECK)).on_hover_text("Give the design this style").clicked();
        stop = icon_button(ui, icons::X, "End the comparison (Esc)").clicked();
    });
    if open.is_some() {
        app.styles.open = open;
    }
    if keep {
        if let Some(c) = &app.styles.compare {
            c.look.apply(&mut app.studio.doc);
        }
    }
    if keep || stop {
        app.styles.compare = None;
    }
}

fn chip(ui: &Ui, id: &str, at: egui::Pos2, align: Align2, add: impl FnOnce(&mut Ui)) {
    let t = tones(ui);
    egui::Area::new(egui::Id::unique(("compare", id))).order(egui::Order::Middle).fixed_pos(at).pivot(align).show(ui.ctx(), |ui| {
        Frame::new().fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(8.0).inner_margin(Margin::same(4)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                add(ui);
            });
        });
    });
}

#[derive(Default)]
pub struct Sheet {
    pub open: bool,
    pub ids: Vec<String>,
}

impl Sheet {
    pub fn toggle(&mut self, id: &str) {
        if self.ids.iter().any(|i| i == id) {
            self.ids.retain(|i| i != id);
        } else {
            self.ids.push(id.into());
        }
    }
}

/// One of each craft, to start with when there are no favourites.
const MIXED: &[&str] = &["armorial", "engraving", "black_hours", "stained_glass", "watercolour", "linocut", "embossed", "team_crest", "neon"];

pub fn open_sheet(s: &mut State) {
    if s.sheet.ids.is_empty() {
        s.sheet.ids = s.library.favourites.clone();
    }
    if s.sheet.ids.is_empty() {
        s.sheet.ids = MIXED.iter().map(|i| i.to_string()).collect();
    }
    s.sheet.open = true;
    s.compare = None;
    s.open = None;
}

/// Columns and side of the square cells that show `n` pictures as large as possible.
fn arrange(n: usize, area: egui::Vec2) -> (usize, f32) {
    let side = |cols: usize| {
        let rows = n.div_ceil(cols).max(1);
        ((area.x - GAP) / cols as f32 - GAP).min((area.y - GAP) / rows as f32 - GAP - NAME)
    };
    let cols = (1..=8).max_by(|a, b| side(*a).total_cmp(&side(*b))).unwrap_or(1);
    // Too many to fit: scroll instead of shrinking further.
    if side(cols) >= LEAST { (cols, side(cols).floor()) } else {
        let cols = (((area.x - GAP) / (LEAST + GAP)).floor() as usize).max(1);
        (cols, ((area.x - GAP) / cols as f32 - GAP).floor())
    }
}

const GAP: f32 = 14.0;
const NAME: f32 = 26.0;
const LEAST: f32 = 170.0;

/// The contact sheet in place of the canvas. False if it is closed.
pub fn sheet(app: &mut App, ui: &mut Ui) -> bool {
    if !app.styles.sheet.open {
        return false;
    }
    let area = ui.available_rect_before_wrap();
    app.styles.canvas = Some(area);
    Frame::new().inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Contact sheet").font(theme::heading(21.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::X, "Back to the design (Esc)").clicked() {
                    app.styles.sheet.open = false;
                }
                if ui.button(format!("{}  Choose styles", icons::PLUS)).clicked() {
                    app.styles.open = Some(Target::Sheet);
                }
                if ui.available_width() > 330.0 {
                    ui.weak("Click a picture to use its style.");
                }
            });
        });
        ui.add_space(4.0);
        cards(app, ui);
    });
    true
}

fn cards(app: &mut App, ui: &mut Ui) {
    let looks: Vec<(String, Look)> =
        app.styles.sheet.ids.iter().filter_map(|id| Some((id.clone(), app.styles.look(&app.studio.doc, id)?))).collect();
    if looks.is_empty() {
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label("The sheet is empty.");
            ui.add_space(4.0);
            if ui.button("Choose styles").clicked() {
                app.styles.open = Some(Target::Sheet);
            }
        });
        return;
    }
    let (cols, side) = arrange(looks.len(), ui.available_size());
    let px = ((side * ui.ctx().pixels_per_point() / 64.0).ceil() * 64.0).clamp(64.0, 1024.0) as u32;
    let (mut remove, mut take) = (None, None);
    egui::ScrollArea::vertical().id_salt("sheet").auto_shrink([false, false]).show(ui, |ui| {
        for row in looks.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for (id, look) in row {
                    let (rect, resp) = ui.allocate_exact_size(vec2(side, side + NAME), Sense::click());
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let version = fingerprint::of(&(app.thumbs.design(), &look.style, &look.palette));
                    let tex = app.thumbs.live(&format!("sheet:{id}"), version, px, || look.applied(&small(&app.studio.doc)));
                    if card(ui, rect, &resp, tex.as_ref(), &look.name, look.style.kind == app.studio.doc.style.kind) {
                        remove = Some(id.clone());
                    } else if resp.clicked() {
                        take = Some(look.clone());
                    }
                }
            });
        }
    });
    if let Some(id) = remove {
        app.styles.sheet.ids.retain(|i| *i != id);
    }
    if let Some(look) = take {
        look.apply(&mut app.studio.doc);
        app.styles.sheet.open = false;
        let group = style::ALL.iter().find(|i| i.id == look.style.kind).map_or("", |i| i.group);
        app.styles.toast(ui.ctx(), &look.name, group);
    }
}

/// True if it was taken off the sheet.
fn card(ui: &Ui, rect: Rect, resp: &egui::Response, tex: Option<&egui::TextureHandle>, name: &str, current: bool) -> bool {
    let t = tones(ui);
    let pic = Rect::from_min_size(rect.min, vec2(rect.width(), rect.width()));
    let corner = Rect::from_min_size(pic.right_top() + vec2(-32.0, 6.0), vec2(26.0, 26.0));
    let off = ui.interact(corner, resp.id.with("off"), Sense::click());
    let pointed = resp.hovered() || off.hovered();
    let line = if current { Stroke::new(2.0, t.accent) } else if pointed { Stroke::new(1.0, t.weak) } else { Stroke::new(1.0, t.line) };
    let p = ui.painter();
    p.rect(pic, 8.0, if pointed { t.raised } else { t.panel }, line, StrokeKind::Inside);
    paint_picture(p, tex, pic.shrink(10.0));
    p.text(pos2(pic.center().x, pic.max.y + 12.0), Align2::CENTER_CENTER, name, FontId::proportional(15.0), if current { t.text } else { t.weak });
    if pointed || no_pointer(ui) {
        p.circle(corner.center(), 12.0, t.panel, Stroke::new(1.0, t.line));
        p.text(corner.center(), Align2::CENTER_CENTER, icons::X, theme::icon(14.0), if off.hovered() { t.text } else { t.weak });
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, current, name));
    off.on_hover_text("Take off the sheet").clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheets_fill_their_space() {
        for n in 1..=60 {
            for area in [vec2(300.0, 600.0), vec2(1000.0, 700.0), vec2(500.0, 300.0)] {
                let (cols, side) = arrange(n, area);
                assert!(cols >= 1 && side >= 100.0, "{n} in {area}: {cols} of {side}");
                assert!(cols as f32 * (side + GAP) <= area.x, "{n} in {area}");
            }
        }
        assert_eq!(arrange(1, vec2(800.0, 600.0)).0, 1);
    }

    #[test]
    fn the_first_sheet_is_made_of_real_styles() {
        assert!(MIXED.iter().all(|id| tabard_core::util::find(style::ALL, id).is_some()));
    }

    #[test]
    fn a_single_style_stays_on_the_sheet() {
        let mut s = State::default();
        s.sheet.ids = vec!["chalk".into()];
        open_sheet(&mut s);
        assert_eq!(s.sheet.ids, ["chalk"]);
        s.sheet.ids.clear();
        open_sheet(&mut s);
        assert_eq!(s.sheet.ids, MIXED);
    }
}
