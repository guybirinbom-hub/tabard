//! Little pictures of what the export dialog can make, painted around the user's own design.

use super::plan::Goal;
use crate::theme::{self, tones, Tones};
use crate::wave::cloth_mesh;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind,
    TextureHandle, Ui, Vec2,
};
use tabard_raster::wind::{Mount, Sky};
use tabard_raster::WaveOptions;

const PAPER: Color32 = Color32::from_rgb(0xfb, 0xf7, 0xee);
const INK: Color32 = Color32::from_rgb(0x4b, 0x40, 0x38);
const FULL: Rect = Rect { min: Pos2::ZERO, max: pos2(1.0, 1.0) };

/// Pictures of the design that the tiles are made from.
#[derive(Clone, Default)]
pub struct Art {
    pub design: Option<TextureHandle>,
    pub pixels: Option<TextureHandle>,
    pub styles: Vec<TextureHandle>,
}

pub fn goal_tile(ui: &mut Ui, goal: Goal, name: &str, help: &str, size: Vec2, selected: bool, art: &Art) -> Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(size + vec2(0.0, 18.0), Sense::click());
    let pic = Rect::from_min_size(rect.min, size);
    let p = ui.painter().with_clip_rect(pic.intersect(ui.clip_rect()));
    p.rect_filled(pic, 7.0, if resp.hovered() { t.line } else { t.raised });
    let time = if resp.hovered() { ui.input(|i| i.time) as f32 * 0.5 } else { 0.12 };
    if goal == Goal::Film && resp.hovered() {
        ui.ctx().request_repaint();
    }
    paint(&p, goal, pic.shrink(6.0), art, &t, time);
    let line = if selected { Stroke::new(2.5, t.accent) } else if resp.hovered() { Stroke::new(1.0, t.weak) } else { Stroke::NONE };
    ui.painter().rect_stroke(pic, 7.0, line, StrokeKind::Inside);
    let ink = if selected { t.text } else { t.weak };
    ui.painter().text(pos2(pic.center().x, pic.max.y + 10.0), Align2::CENTER_CENTER, name, FontId::proportional(13.0), ink);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    resp.on_hover_text(help)
}

/// Fits the picture into `r`.
fn draw(p: &Painter, tex: &TextureHandle, r: Rect) {
    let s = tex.resolution_vec2();
    let s = s * (r.width() / s.x).min(r.height() / s.y);
    p.image(tex.id(), Rect::from_center_size(r.center(), s), FULL, Color32::WHITE);
}

fn sheet(p: &Painter, r: Rect) {
    p.rect_filled(r.translate(vec2(1.5, 2.0)), 1.5, Color32::from_black_alpha(70));
    p.rect(r, 1.5, PAPER, Stroke::new(0.75, INK.gamma_multiply(0.35)), StrokeKind::Inside);
}

/// A rectangle of proportion `w`:`h` in the middle of `r`.
fn upright(r: Rect, w: f32, h: f32) -> Rect {
    let k = (r.width() / w).min(r.height() / h);
    Rect::from_center_size(r.center(), vec2(w, h) * k)
}

fn paint(p: &Painter, goal: Goal, r: Rect, art: &Art, t: &Tones, time: f32) {
    let Some(design) = &art.design else { return };
    match goal {
        Goal::Online => {
            let w = upright(r, 1.4, 1.0);
            p.rect_filled(w, 4.0, PAPER);
            p.rect_filled(Rect::from_min_size(w.min, vec2(w.width(), 8.0)), 4.0, INK);
            for i in 0..3 {
                p.circle_filled(w.min + vec2(5.0 + 5.0 * i as f32, 4.0), 1.5, PAPER);
            }
            draw(p, design, Rect::from_min_max(w.min + vec2(3.0, 10.0), w.max - vec2(3.0, 2.0)));
        }
        Goal::Print => {
            let w = upright(r, 210.0, 297.0);
            sheet(p, w);
            draw(p, design, w.shrink(4.0));
        }
        Goal::Vector => {
            draw(p, design, r.shrink(5.0));
            let b = r.shrink2(vec2(9.0, 2.0));
            p.add(Shape::dashed_line(&[b.left_top(), b.right_top(), b.right_bottom(), b.left_bottom(), b.left_top()], Stroke::new(1.0, t.accent), 3.0, 2.5));
            for c in [b.left_top(), b.right_top(), b.right_bottom(), b.left_bottom()] {
                p.rect(Rect::from_center_size(c, Vec2::splat(5.0)), 0.0, PAPER, Stroke::new(1.0, t.accent), StrokeKind::Middle);
            }
        }
        Goal::Social => {
            let d = r.height();
            p.circle(r.center(), d / 2.0, PAPER, Stroke::new(1.5, t.accent));
            draw(p, design, Rect::from_center_size(r.center(), Vec2::splat(d * 0.78)));
        }
        Goal::Icon => {
            let mut x = r.center().x - 39.0;
            for s in [38.0, 21.0, 11.0] {
                let b = Rect::from_min_size(pos2(x, r.center().y + 19.0 - s), Vec2::splat(s));
                p.rect_filled(b, s * 0.22, PAPER);
                draw(p, design, b.shrink(s * 0.1));
                x += s + 4.0;
            }
        }
        Goal::Game => draw(p, art.pixels.as_ref().unwrap_or(design), r),
        Goal::Film => {
            let s = design.resolution_vec2();
            let k = (r.height() * 0.8).min(r.width() * 0.8 * s.y / s.x);
            let o = WaveOptions { aspect: s.x / s.y, ..Default::default() };
            let corner = r.center() - vec2(s.x / s.y, 1.0) * k / 2.0;
            p.line_segment([corner - vec2(2.0, 5.0), pos2(corner.x - 2.0, r.max.y + 6.0)], Stroke::new(2.0, t.weak));
            for mesh in cloth_mesh(design, Vec2::ZERO, Mount::Pole, &o, time.fract(), Sky::Plain, corner, Vec2::splat(k)) {
                p.add(mesh);
            }
        }
        Goal::Stickers => {
            let w = upright(r, 1.35, 1.0);
            sheet(p, w);
            let cell = vec2(w.width() / 3.0, w.height() / 2.0);
            for i in 0..6 {
                let c = w.min + cell * vec2((i % 3) as f32 + 0.5, (i / 3) as f32 + 0.5);
                let s = cell.min_elem() * 0.8;
                let ring: Vec<Pos2> = (0..=24).map(|a| c + Vec2::angled(a as f32 / 24.0 * std::f32::consts::TAU) * s * 0.58).collect();
                p.add(Shape::dashed_line(&ring, Stroke::new(0.8, INK), 2.0, 1.5));
                draw(p, design, Rect::from_center_size(c, Vec2::splat(s * 0.86)));
            }
        }
        Goal::Styles => {
            let n = art.styles.len().max(1) as f32;
            let s = r.height() * 0.86;
            let step = ((r.width() - s) / (n - 1.0).max(1.0)).max(4.0);
            for (i, tex) in art.styles.iter().enumerate() {
                let c = pos2(r.min.x + s / 2.0 + step * i as f32, r.center().y);
                draw(p, tex, Rect::from_center_size(c, Vec2::splat(s)));
            }
        }
        Goal::Blazon => {
            let w = upright(r, 1.25, 1.0);
            sheet(p, w);
            p.text(w.min + vec2(5.0, 2.0), Align2::LEFT_TOP, "A", theme::heading(21.0), t.accent);
            for i in 0..5 {
                let y = w.min.y + 10.0 + i as f32 * 7.5;
                let x0 = w.min.x + if i < 2 { 24.0 } else { 6.0 };
                let x1 = w.max.x - if i == 4 { 24.0 } else { 6.0 };
                p.line_segment([pos2(x0, y), pos2(x1, y)], Stroke::new(1.4, INK.gamma_multiply(0.7)));
            }
        }
        Goal::Design => {
            let w = upright(r, 0.8, 1.0);
            let fold = 11.0;
            let outline = vec![w.min, w.right_top() - vec2(fold, 0.0), w.right_top() + vec2(0.0, fold), w.max, w.left_bottom()];
            p.add(Shape::convex_polygon(outline, PAPER, Stroke::NONE));
            let corner = w.right_top() + vec2(-fold, fold);
            p.add(Shape::convex_polygon(vec![w.right_top() - vec2(fold, 0.0), w.right_top() + vec2(0.0, fold), corner], Color32::from_rgb(0xd8, 0xcd, 0xb8), Stroke::NONE));
            draw(p, design, Rect::from_min_max(w.min + vec2(4.0, 7.0), w.max - vec2(4.0, 13.0)));
            p.text(w.center_bottom() - vec2(0.0, 6.5), Align2::CENTER_CENTER, "Tabard", theme::heading(9.5), t.accent);
        }
    }
}

/// Sheets of paper in their true proportions to each other.
pub fn paper_tile(ui: &mut Ui, name: &str, mm: Option<(f32, f32)>, width: f32, selected: bool) -> Response {
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 70.0), Sense::click());
    let p = ui.painter();
    if selected || resp.hovered() {
        p.rect(rect, 6.0, t.raised, if selected { Stroke::new(2.0, t.accent) } else { Stroke::NONE }, StrokeKind::Inside);
    }
    let floor = rect.max.y - 21.0;
    match mm {
        Some((w, h)) => {
            let k = 44.0 / 420.0;
            sheet(p, Rect::from_min_max(pos2(rect.center().x - w * k / 2.0, floor - h * k), pos2(rect.center().x + w * k / 2.0, floor)));
        }
        None => {
            let (a, b) = (pos2(rect.min.x + 10.0, floor - 12.0), pos2(rect.max.x - 10.0, floor - 12.0));
            let line = Stroke::new(1.5, t.text);
            p.line_segment([a, b], line);
            for x in [a, b] {
                p.line_segment([x - vec2(0.0, 6.0), x + vec2(0.0, 6.0)], line);
            }
            p.text(pos2(rect.center().x, floor - 24.0), Align2::CENTER_CENTER, "cm", FontId::proportional(12.0), t.text);
        }
    }
    p.text(pos2(rect.center().x, rect.max.y - 10.0), Align2::CENTER_CENTER, name, FontId::proportional(12.5), if selected { t.text } else { t.weak });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    resp
}
