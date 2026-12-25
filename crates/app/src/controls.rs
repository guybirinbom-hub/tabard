//! Controls for numbers, places and proportions, in units that mean something to a designer.

use crate::theme::{self, tones};
use crate::{icons, widgets};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};
use std::ops::RangeInclusive;
use tabard_core::kurbo::Point;
use tabard_core::{geom, Geom};

/// How a number is shown and typed.
#[derive(Clone, Copy, PartialEq)]
pub enum Unit {
    /// 0.5 is shown as 50 %.
    Percent,
    Degrees,
    Plain,
}

impl Unit {
    fn factor(self) -> f64 {
        if self == Unit::Percent { 100.0 } else { 1.0 }
    }

    fn suffix(self) -> &'static str {
        match self {
            Unit::Percent => " %",
            Unit::Degrees => "°",
            Unit::Plain => "",
        }
    }
}

/// Number field: drag sideways, or click and type. A value out of range, from a file or the canvas,
/// stays until it is edited: showing a design must not change it.
pub fn number(ui: &mut Ui, v: &mut f64, range: RangeInclusive<f64>, unit: Unit, width: f32) -> Response {
    let k = unit.factor();
    let mut shown = *v * k;
    let speed = if unit == Unit::Plain { 0.01 } else { 0.5 };
    let r = ui.add_sized(
        vec2(width, 24.0),
        egui::DragValue::new(&mut shown)
            .range(range.start() * k..=range.end() * k)
            .clamp_existing_to_range(false)
            .speed(speed)
            .custom_formatter(move |v, _| {
                let text = if unit == Unit::Plain { format!("{v:.2}") } else { format!("{v:.1}") };
                text.trim_end_matches('0').trim_end_matches('.').to_string()
            })
            .suffix(unit.suffix()),
    );
    if r.changed() && shown.is_finite() {
        *v = shown / k;
    }
    r.on_hover_text("Drag sideways, or click to type")
}

/// Labelled slider with a number beside it. The label turns into a reset button when the value is
/// not the usual one.
pub fn amount(ui: &mut Ui, label: &str, v: &mut f64, range: RangeInclusive<f64>, home: f64, unit: Unit) -> bool {
    let before = *v;
    ui.horizontal(|ui| {
        if row_label(ui, label, (*v - home).abs() > 1e-6) {
            *v = home;
        }
        ui.spacing_mut().slider_width = (ui.available_width() - 72.0).max(50.0);
        let k = unit.factor();
        let mut shown = *v * k;
        let r = ui.add(egui::Slider::new(&mut shown, range.start() * k..=range.end() * k).clamping(egui::SliderClamping::Edits).show_value(false));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, label));
        if r.changed() {
            *v = shown / k;
        }
        number(ui, v, range, unit, 60.0);
    });
    *v != before
}

/// Label column of a row. True when it was clicked to go back to the usual value.
pub fn row_label(ui: &mut Ui, label: &str, resettable: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(widgets::LABEL, 26.0), if resettable { Sense::click() } else { Sense::hover() });
    let t = tones(ui);
    let lit = resettable && resp.hovered();
    let galley = widgets::one_line(ui, label, 14.5, if lit { t.text } else { t.weak }, rect.width() - if resettable { 16.0 } else { 0.0 });
    let w = galley.size().x;
    ui.painter().galley(pos2(rect.min.x, rect.center().y - galley.size().y / 2.0), galley, t.weak);
    if lit {
        ui.painter().text(rect.left_center() + vec2(w + 9.0, 0.0), Align2::CENTER_CENTER, icons::ARROW_COUNTER_CLOCKWISE, theme::icon(12.0), t.weak);
    }
    resettable && resp.on_hover_text("Back to the usual value").clicked()
}

/// − 5 + for small whole numbers.
pub fn stepper(ui: &mut Ui, label: &str, v: &mut u32, range: RangeInclusive<u32>) -> bool {
    stepper_by(ui, label, v, range, 1)
}

/// [`stepper`] over every `step`th number.
pub fn stepper_by(ui: &mut Ui, label: &str, v: &mut u32, range: RangeInclusive<u32>, step: u32) -> bool {
    let before = *v;
    let (lo, hi) = (*range.start(), *range.end());
    widgets::row(ui, label, |ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        if small_icon(ui, icons::MINUS, "One fewer", *v > lo).clicked() {
            // It may have been out of range, and the first press has to show.
            *v = v.saturating_sub(step).clamp(lo, hi);
        }
        ui.add_sized(vec2(48.0, 26.0), egui::DragValue::new(v).range(range).clamp_existing_to_range(false).speed(0.08)).on_hover_text("Drag sideways, or click to type");
        if *v != before && (*v).clamp(lo, hi) == *v && (*v - lo) % step != 0 {
            // On to the next that differs, whichever way it goes.
            *v = if *v > before { (*v).next_multiple_of(step).min(hi) } else { *v / step * step };
        }
        if small_icon(ui, icons::PLUS, "One more", *v < hi).clicked() {
            *v = v.saturating_add(step).clamp(lo, hi);
        }
    });
    *v != before
}

pub fn small_icon(ui: &mut Ui, icon: &str, tip: &str, enabled: bool) -> Response {
    let r = ui.add_enabled(enabled, egui::Button::new(RichText::new(icon).font(theme::icon(15.0))).min_size(vec2(26.0, 26.0)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tip));
    r.on_hover_text(tip)
}

/// A few choices side by side, each an icon or a short word. True when the choice changed.
pub fn choice<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str, &str)]) -> bool {
    let t = tones(ui);
    let before = *value;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (v, text, tip) in options {
            let on = *value == *v;
            let font = if text.chars().count() == 1 { theme::icon(16.0) } else { FontId::proportional(14.0) };
            let text = RichText::new(*text).font(font).color(if on { t.on_accent } else { t.text });
            let b = egui::Button::new(text).fill(if on { t.accent } else { t.raised }).min_size(vec2(28.0, 26.0));
            let r = ui.add(b).on_hover_text(*tip);
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, *tip));
            if r.clicked() {
                *value = *v;
            }
        }
    });
    *value != before
}

/// Turning dial with a number beside it, for angles in degrees.
pub fn angle(ui: &mut Ui, label: &str, deg: &mut f64) -> bool {
    let before = *deg;
    if !deg.is_finite() {
        *deg = 0.0;
    }
    ui.horizontal(|ui| {
        if row_label(ui, label, deg.abs() > 1e-6) {
            *deg = 0.0;
        }
        let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click_and_drag());
        let resp = resp.on_hover_text("Turn. Holds at every 15°; keep Shift down for any angle.").on_hover_cursor(CursorIcon::Grab);
        if let Some(p) = resp.interact_pointer_pos() {
            let v = p - rect.center();
            if v.length() > 3.0 {
                let raw = f64::from(v.x.atan2(-v.y).to_degrees());
                let free = ui.input(|i| i.modifiers.shift);
                *deg = if free { raw.round() } else { (raw / 15.0).round() * 15.0 };
            }
        }
        let t = tones(ui);
        let p = ui.painter();
        let c = rect.center();
        p.circle(c, 15.5, t.sunken, Stroke::new(1.0, if resp.hovered() { t.weak } else { t.line }));
        for i in 0..8 {
            let d = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
            p.line_segment([c + d * 13.0, c + d * 15.0], Stroke::new(1.0, t.weak));
        }
        let d = Vec2::angled(deg.to_radians() as f32 - std::f32::consts::FRAC_PI_2);
        p.line_segment([c, c + d * 10.0], Stroke::new(2.0, t.accent));
        p.circle_filled(c + d * 11.0, 3.0, t.accent);
        number(ui, deg, -360.0..=360.0, Unit::Degrees, 60.0);
        ui.spacing_mut().item_spacing.x = 3.0;
        if small_icon(ui, icons::ARROW_COUNTER_CLOCKWISE, "45° to the left", true).clicked() {
            *deg -= 45.0;
        }
        if small_icon(ui, icons::ARROW_CLOCKWISE, "45° to the right", true).clicked() {
            *deg += 45.0;
        }
    });
    if *deg != before {
        *deg = turn(*deg);
    }
    *deg != before
}

/// The same direction as -180..180.
pub fn turn(deg: f64) -> f64 {
    if deg.is_finite() { 180.0 - (180.0 - deg).rem_euclid(360.0) } else { 0.0 }
}

// ---- Places on a field ----

/// A named place, in fractions of the field's box.
pub struct Spot {
    pub name: &'static str,
    /// Heraldic word, or what it means on a flag.
    pub term: &'static str,
    pub x: f64,
    pub y: f64,
}

const SHIELD_SPOTS: [[(&str, &str); 3]; 5] = [
    [("Top left", "dexter chief"), ("Top", "chief point"), ("Top right", "sinister chief")],
    [("", ""), ("Upper middle", "honour point"), ("", "")],
    [("Left", "dexter flank"), ("Centre", "fess point"), ("Right", "sinister flank")],
    [("", ""), ("Lower middle", "nombril point"), ("", "")],
    [("Bottom left", "dexter base"), ("Bottom", "base point"), ("Bottom right", "sinister base")],
];

const FLAG_SPOTS: [[(&str, &str); 3]; 3] = [
    [("Top left", "canton, upper hoist"), ("Top", "centre top"), ("Top right", "upper fly")],
    [("Left", "hoist"), ("Centre", "centre"), ("Right", "fly")],
    [("Bottom left", "lower hoist"), ("Bottom", "centre bottom"), ("Bottom right", "lower fly")],
];

/// The named places of a field, moved in where its outline is narrow.
pub fn spots(g: &Geom, flag: bool) -> Vec<Spot> {
    let middle = (g.center.y - g.rect.y0) / g.rect.height();
    let (rows, names): (Vec<f64>, Vec<[(&'static str, &'static str); 3]>) = if flag {
        (vec![0.25, middle, 0.75], FLAG_SPOTS.to_vec())
    } else {
        (vec![0.18, (0.18 + middle) / 2.0, middle, (middle + 0.8) / 2.0, 0.8], SHIELD_SPOTS.to_vec())
    };
    let mut out = vec![];
    for (y, names) in rows.into_iter().zip(names) {
        let (x0, x1) = g.span_at_y(g.rect.y0 + g.rect.height() * y).unwrap_or((g.rect.x0, g.rect.x1));
        let axis = (g.center.x - g.rect.x0) / g.rect.width();
        let at = |f: f64| (x0 + (x1 - x0) * f - g.rect.x0) / g.rect.width();
        for ((name, term), x) in names.into_iter().zip([at(0.2), axis, at(0.8)]) {
            if !name.is_empty() {
                out.push(Spot { name, term, x, y });
            }
        }
    }
    out
}

/// Small map of the field: click a named place, or drag anywhere.
pub fn position_pad(ui: &mut Ui, g: &Geom, flag: bool, x: &mut f64, y: &mut f64) -> bool {
    let before = (*x, *y);
    let ratio = (g.rect.width() / g.rect.height()).clamp(0.4, 2.5) as f32;
    let size = if ratio > 1.0 { vec2(118.0, 118.0 / ratio) } else { vec2(118.0 * ratio, 118.0) };
    let (rect, resp) = ui.allocate_exact_size(size + vec2(8.0, 8.0), Sense::click_and_drag());
    let area = rect.shrink(4.0);
    let t = tones(ui);
    let place = |x: f64, y: f64| area.min + vec2(x as f32 * area.width(), y as f32 * area.height());
    let to_screen = |q: &Point| place((q.x - g.rect.x0) / g.rect.width(), (q.y - g.rect.y0) / g.rect.height());
    let p = ui.painter();
    for poly in geom::flatten(&g.path, g.unit / 200.0) {
        fill_polygon(p, &poly.iter().map(to_screen).collect::<Vec<_>>(), t.sunken, Stroke::new(1.2, t.weak));
    }
    let spots = spots(g, flag);
    let pointer = resp.hover_pos().or(resp.interact_pointer_pos());
    let near = pointer.and_then(|q| spots.iter().map(|s| (s, place(s.x, s.y).distance(q))).filter(|s| s.1 < 9.0).min_by(|a, b| a.1.total_cmp(&b.1)));
    for s in &spots {
        let lit = near.as_ref().is_some_and(|n| std::ptr::eq(n.0, s));
        p.circle_filled(place(s.x, s.y), if lit { 4.0 } else { 2.2 }, if lit { t.text } else { t.weak });
    }
    if let (Some(q), true) = (resp.interact_pointer_pos(), resp.dragged() || resp.clicked()) {
        (*x, *y) = match &near {
            Some((s, _)) => (s.x, s.y),
            None => {
                let f = (q - area.min) / area.size();
                (f64::from(f.x).clamp(-0.2, 1.2), f64::from(f.y).clamp(-0.2, 1.2))
            }
        };
    }
    let at = area.expand(4.0).clamp(place(*x, *y));
    p.circle(at, 5.5, t.accent, Stroke::new(1.5, t.on_accent));
    if let Some((s, _)) = near {
        resp.on_hover_text(format!("{} ({})", s.name, s.term));
    } else {
        resp.on_hover_text("Click a point, or drag");
    }
    (*x, *y) != before
}

/// Fills any simple polygon (egui itself only fills convex ones).
pub fn fill_polygon(p: &egui::Painter, points: &[Pos2], fill: Color32, stroke: Stroke) {
    let mut m = egui::Mesh::default();
    // Fan of thin slices from a horizontal sweep: good enough for small pictures of shields.
    let (y0, y1) = points.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q.y), b.max(q.y)));
    let mut y = y0;
    while y < y1 {
        let mut xs: Vec<f32> = vec![];
        for i in 0..points.len() {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            if (a.y <= y + 0.5) != (b.y <= y + 0.5) {
                xs.push(a.x + (b.x - a.x) * (y + 0.5 - a.y) / (b.y - a.y));
            }
        }
        xs.sort_by(f32::total_cmp);
        for pair in xs.as_chunks::<2>().0 {
            m.add_colored_rect(Rect::from_min_max(pos2(pair[0], y), pos2(pair[1], (y + 1.0).min(y1))), fill);
        }
        y += 1.0;
    }
    p.add(Shape::mesh(m));
    p.add(Shape::closed_line(points.to_vec(), stroke));
}

// ---- Widths of stripes ----

/// Bar divided like the field: drag the joints to make stripes wider or narrower. `weights` may be
/// empty, meaning equal widths. `color` gives the colour of stripe `i`.
pub fn weight_bar(ui: &mut Ui, n: usize, weights: &mut Vec<f64>, color: &dyn Fn(usize) -> Color32) -> bool {
    let n = n.clamp(1, 60);
    let mut w: Vec<f64> = (0..n).map(|i| weights.get(i % weights.len().max(1)).copied().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(1.0)).collect();
    let total: f64 = w.iter().sum();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let t = tones(ui);
    let width = f64::from(rect.width());
    let mut x = 0.0;
    let mut change = None;
    for (i, v) in w.iter().enumerate() {
        let next = x + v / total * width;
        let r = Rect::from_min_max(pos2(rect.min.x + x as f32, rect.min.y), pos2(rect.min.x + next as f32, rect.max.y));
        ui.painter().rect_filled(r, 0.0, color(i));
        x = next;
        if i + 1 < n {
            let joint = Rect::from_center_size(pos2(r.max.x, r.center().y), vec2(9.0, r.height()));
            let resp = ui.interact(joint, ui.scope_id().with(("joint", i)), Sense::drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
            let lit = resp.hovered() || resp.dragged();
            ui.painter().line_segment([r.right_top(), r.right_bottom()], Stroke::new(if lit { 3.0 } else { 1.0 }, if lit { t.accent } else { t.panel }));
            if resp.dragged() && resp.drag_delta().x != 0.0 {
                change = Some((i, f64::from(resp.drag_delta().x) / width * total));
            }
        }
    }
    ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.0, t.line), StrokeKind::Outside);
    let Some((i, by)) = change else { return false };
    // Two thin neighbours share what little they have.
    let least = (total * 0.02).min((w[i] + w[i + 1]) / 4.0);
    let by = by.clamp(least - w[i], w[i + 1] - least);
    w[i] += by;
    w[i + 1] -= by;
    *weights = w;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::shapes;

    #[test]
    fn turns_stay_in_range() {
        assert_eq!(turn(190.0), -170.0);
        assert_eq!(turn(180.0), 180.0);
        assert_eq!(turn(-180.0), 180.0);
        assert_eq!(turn(f64::NAN), 0.0);
        assert_eq!(turn(720.0), 0.0);
    }

    /// A value that the canvas or a file set out of range would otherwise be a step of its own that
    /// comes back after every undo.
    #[test]
    fn showing_a_value_does_not_change_it() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let (mut a, mut b, mut c, mut n) = (-1.06, 0.7, 270.0, 500);
        for _ in 0..2 {
            let out = ctx.run_ui(Default::default(), |ui| {
                number(ui, &mut a, -1.0..=2.0, Unit::Percent, 60.0);
                amount(ui, "Across", &mut b, -0.5..=0.5, 0.0, Unit::Percent);
                angle(ui, "Turned", &mut c);
                stepper(ui, "How many", &mut n, 1..=100);
            });
            out.drop_without_applying_deltas();
        }
        assert_eq!((a, b, c, n), (-1.06, 0.7, 270.0, 500));
    }

    #[test]
    fn named_places_lie_on_the_field() {
        for i in shapes::ALL {
            let g = shapes::geom(&tabard_core::Shape::of(i.id));
            for flag in [false, true] {
                let spots = spots(&g, flag);
                assert_eq!(spots.len(), if flag { 9 } else { 11 });
                assert!(spots.iter().all(|s| (0.0..=1.0).contains(&s.x) && (0.0..=1.0).contains(&s.y)), "{}", i.id);
            }
        }
    }
}
