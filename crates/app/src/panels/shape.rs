//! Outline of the field.

use crate::app::App;
use crate::controls::{amount, small_icon, Unit};
use crate::theme::{self, tones};
use crate::widgets::{self, heading, kind_grid};
use crate::icons;
use eframe::egui::{self, vec2, Align2, Color32, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use tabard_core::{shapes, Background, CoatStep, Document, Info, LayerKind, Shape};

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Shape");
    if let Some(CoatStep::Inset(_)) = app.studio.path.last() {
        ui.weak("Of the inset you are working in.");
    }
    let doc = &app.studio.doc;
    let coat = app.studio.coat().clone();
    let base = Document {
        coat,
        style: doc.style.clone(),
        palette: doc.palette.clone(),
        assets: doc.assets.clone(),
        background: Background { margin: 0.02, ..Default::default() },
        ..Default::default()
    };
    let make = |id: &str| Document { shape: Shape::of(id), ..base.clone() };
    let (studio, mut kit) = app.split();
    let shape = active_shape(studio);
    options(ui, shape);
    ui.add_space(4.0);
    super::field::hold_still(ui, "shape tiles", &shape.kind);
    let group = group_tabs(ui, "shape", shapes::ALL);
    let list: Vec<Info> = shapes::ALL.iter().filter(|i| group.is_empty() || i.group == group).copied().collect();
    if let Some(id) = kind_grid(ui, &mut kit, "shape", &list, &shape.kind, &make) {
        *shape = Shape::of(&id);
        app.canvas.fit();
    }
}

/// The outline being worked on: that of the inset one is inside of, otherwise the whole design's.
fn active_shape(studio: &mut crate::studio::Studio) -> &mut Shape {
    let inset = match studio.path.last() {
        Some(CoatStep::Inset(id)) => Some(*id),
        _ => None,
    };
    let own = inset.filter(|id| studio.doc.find_layer(*id).is_some_and(|(_, l)| matches!(l.kind, LayerKind::Inset(_))));
    match own {
        Some(id) => match studio.doc.find_layer_mut(id).map(|l| &mut l.kind) {
            Some(LayerKind::Inset(i)) => &mut i.shape,
            _ => unreachable!("just checked"),
        },
        None => &mut studio.doc.shape,
    }
}

/// Proportion and the shape's own setting, as far as the shape has them.
pub fn options(ui: &mut Ui, shape: &mut Shape) {
    if shapes::resizable(&shape.kind) {
        proportion(ui, shape);
    }
    if let Some(label) = shapes::has_param(&shape.kind) {
        amount(ui, label, &mut shape.param, shapes::params(&shape.kind), 0.5, Unit::Percent);
    }
}

/// Usual proportions of flags: width, height, where they are used.
const RATIOS: &[(u32, u32, &str)] = &[
    (1, 1, "Square: Switzerland, the Vatican, many arms"),
    (5, 4, "Monaco, naval jacks"),
    (4, 3, "Old naval flags, regimental colours"),
    (3, 2, "The most common flag: France, Italy, Japan"),
    (8, 5, "Poland, Sweden"),
    (5, 3, "Germany, Bulgaria, Costa Rica"),
    (19, 10, "The United States"),
    (2, 1, "The United Kingdom, Canada, Australia"),
    (28, 11, "Qatar"),
];

fn proportion(ui: &mut Ui, shape: &mut Shape) {
    let upright = shapes::default_ratio(&shape.kind) < 1.0;
    let limits = shapes::ratios(&shape.kind);
    let within = |ratio: f64| ratio.clamp(*limits.start(), *limits.end());
    let t = tones(ui);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        let wide = ((ui.available_width() - 17.0) / 5.0).floor();
        for (w, h, use_) in RATIOS {
            let (w, h) = if upright { (*h, *w) } else { (*w, *h) };
            let ratio = f64::from(w) / f64::from(h);
            let on = (shape.ratio - ratio).abs() < 0.004;
            let (rect, resp) = ui.allocate_exact_size(vec2(wide, 46.0), Sense::click());
            let p = ui.painter();
            p.rect_filled(rect, 5.0, if on { t.accent } else if resp.hovered() { t.raised } else { t.sunken });
            let long = 26.0;
            let k = long / w.max(h) as f32;
            let flag = Rect::from_center_size(rect.center_top() + vec2(0.0, 17.0), vec2(w as f32 * k, h as f32 * k));
            p.rect(flag, 1.0, Color32::TRANSPARENT, Stroke::new(1.5, if on { t.on_accent } else { t.weak }), StrokeKind::Inside);
            p.text(rect.center_bottom() - vec2(0.0, 8.0), Align2::CENTER_CENTER, format!("{w}:{h}"), egui::FontId::proportional(13.0), if on { t.on_accent } else { t.text });
            let tip = if upright { format!("{w} wide, {h} high") } else { use_.to_string() };
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, format!("{w}:{h}")));
            if resp.on_hover_text(tip).clicked() {
                shape.ratio = ratio;
            }
        }
    });
    widgets::row(ui, "Width : height", |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        // The numbers stay as they were entered for as long as they stand for this proportion. Worked
        // out anew, one would change while the other is being dragged or typed.
        let id = ui.scope_id().with("entered");
        let entered = ui.data(|d| d.get_temp::<(f64, f64)>(id)).filter(|(w, h)| (within(w / h) - shape.ratio).abs() < 1e-9);
        let (mut w, mut h) = entered.unwrap_or_else(|| fraction(shape.ratio));
        let field = |ui: &mut Ui, v: &mut f64, tip: &str| {
            ui.add_sized(vec2(50.0, 26.0), egui::DragValue::new(v).range(0.1..=999.0).speed(0.05).custom_formatter(|v, _| format!("{v:.2}").trim_end_matches('0').trim_end_matches('.').to_string())).on_hover_text(tip)
        };
        let wide = field(ui, &mut w, "Width");
        ui.label(RichText::new(":").font(theme::bold(16.0)));
        let high = field(ui, &mut h, "Height");
        let changed = wide.changed() || high.changed();
        if changed {
            shape.ratio = within(w / h);
            ui.data_mut(|d| d.insert_temp(id, (w, h)));
        }
        // A proportion that no shape can have only stands there while it is being entered.
        let busy = [&wide, &high].iter().any(|r| r.has_focus() || r.dragged() || r.is_pointer_button_down_on());
        if (changed || entered.is_some()) && !busy && within(w / h) != w / h {
            ui.data_mut(|d| d.remove::<(f64, f64)>(id));
            ui.ctx().request_repaint();
        }
        if small_icon(ui, icons::ARROW_CLOCKWISE, "Turn it upright, or back on its side", !upright).clicked() {
            shape.ratio = within(1.0 / shape.ratio);
        }
    });
}

/// The simplest whole numbers for a proportion, or the proportion to one.
fn fraction(ratio: f64) -> (f64, f64) {
    if !ratio.is_finite() || ratio <= 0.0 {
        return (3.0, 2.0);
    }
    (1..=40)
        .map(f64::from)
        .find(|h| (ratio * h - (ratio * h).round()).abs() < 1e-4 * h)
        .map_or(((ratio * 100.0).round() / 100.0, 1.0), |h| ((ratio * h).round(), h))
}

/// Row of words that narrow a registry down to one group; empty = everything. Remembers itself.
pub fn group_tabs(ui: &mut Ui, salt: &str, list: &[Info]) -> &'static str {
    let id = egui::Id::unique(("group", salt));
    let mut now = ui.data(|d| d.get_temp::<&'static str>(id)).unwrap_or("");
    let mut groups: Vec<&'static str> = list.iter().map(|i| i.group).collect();
    groups.dedup();
    let t = tones(ui);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for g in std::iter::once("").chain(groups) {
            let on = now == g;
            let text = RichText::new(if g.is_empty() { "All" } else { g }).size(13.5).color(if on { t.on_accent } else { t.text });
            if ui.add(egui::Button::new(text).fill(if on { t.accent } else { t.raised }).min_size(vec2(0.0, 24.0))).clicked() {
                now = g;
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, now));
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proportions_read_as_whole_numbers() {
        assert_eq!(fraction(1.5), (3.0, 2.0));
        assert_eq!(fraction(28.0 / 11.0), (28.0, 11.0));
        assert_eq!(fraction(0.4), (2.0, 5.0));
        assert_eq!(fraction(1.618034), (1.62, 1.0));
        assert_eq!(fraction(f64::NAN), (3.0, 2.0));
    }
}
