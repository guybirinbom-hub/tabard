//! Dragging things from the panels onto the canvas.

use crate::panels::charges::Pick;
use crate::theme::tones;
use crate::widgets;
use eframe::egui::{self, vec2, Color32, DragAndDrop, Id, LayerId, Order, Rect, Response, Stroke, StrokeKind, TextureHandle, Ui};
use std::sync::Arc;
use tabard_core::{Arrangement, Fill, Ink, Layer, Palette};

/// What is being carried.
pub enum What {
    /// A band, drawing or inset to put on the field.
    Layer(Box<Layer>),
    /// A charge from the browser, and how many of it.
    Charge(Pick, Arrangement),
    /// Paint for the area it is dropped on.
    Fill(Fill),
}

pub struct Cargo {
    pub what: What,
    picture: Option<TextureHandle>,
}

/// Lets a widget that senses drags be dropped on the canvas:
/// `carry::offer(&resp, tex, || What::Layer(Box::new(Layer::ordinary(id, "or"))))`.
pub fn offer(resp: &Response, picture: Option<TextureHandle>, what: impl FnOnce() -> What) {
    if resp.drag_started() {
        DragAndDrop::set_payload(&resp.ctx, Cargo { what: what(), picture });
    }
}

/// What hangs on the pointer while it is over `resp`.
pub fn over(resp: &Response) -> Option<Arc<Cargo>> {
    resp.dnd_hover_payload::<Cargo>()
}

/// What was just let go over `resp`.
pub fn dropped(resp: &Response) -> Option<Arc<Cargo>> {
    resp.dnd_release_payload::<Cargo>()
}

/// Draws the carried thing at the pointer. Call once per frame, last.
pub fn show(ui: &Ui, palette: &Palette) {
    let ctx = ui.ctx();
    let Some(cargo): Option<Arc<Cargo>> = DragAndDrop::payload(ctx) else { return };
    let Some(at) = ctx.pointer_latest_pos() else { return };
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("carried")));
    let t = tones(ui);
    match (&cargo.what, &cargo.picture) {
        (What::Fill(Fill::Solid { ink }), _) => pot(&p, at, *ink, palette, 13.0, t.on_accent),
        (_, Some(tex)) => {
            let r = Rect::from_center_size(at + vec2(14.0, 14.0), vec2(64.0, 64.0));
            p.rect_filled(r, 8.0, t.panel.gamma_multiply(0.85));
            widgets::picture(&p, tex, r.shrink(4.0));
            p.rect_stroke(r, 8.0, Stroke::new(1.0, t.accent), StrokeKind::Outside);
        }
        _ => pot(&p, at, "or".into(), palette, 13.0, t.on_accent),
    }
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
}

/// A round pot of paint.
pub fn pot(p: &egui::Painter, at: egui::Pos2, ink: Ink, palette: &Palette, r: f32, rim: Color32) {
    p.circle(at, r, widgets::color(palette.resolve(ink)), Stroke::new(1.5, rim));
}
