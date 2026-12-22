//! The chart at the top of the panel: a plate from a book of heraldry, with every piece of a full
//! achievement in its place. What the design has is coloured in; click the rest to add it.

use super::{edit, face_of, parts};
use crate::app::App;
use crate::preview::fingerprint;
use crate::theme;
use crate::widgets::Kit;
use eframe::egui::{self, pos2, vec2, Align2, Color32, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui};
use tabard_core::externals::{self, Livery, Piece, PieceBox};
use tabard_core::*;

/// Back to front. The arms go between the last piece of the first list and the second.
const BACK: &[Piece] = &[Piece::Pavilion, Piece::Behind, Piece::Mantling, Piece::Hardware, Piece::Wreath, Piece::Collar, Piece::Compartment];
const FRONT: &[Piece] = &[Piece::Supporters, Piece::Helm, Piece::Crown, Piece::Crest, Piece::Motto, Piece::Slogan];

/// A full achievement on the design's own outline and in its colours, but nothing else of it, so
/// that the pictures stay valid while the design changes.
fn full(shape: &Shape, livery: Livery, style: &str) -> Document {
    let figure = |id: &str, ink: &str| Figurine { scale: 0.86, ..Figurine::new(id, ink) };
    Document {
        style: Style { kind: style.into(), ..Default::default() },
        shape: shape.clone(),
        achievement: Achievement {
            helm: Some(Helm { scale: 0.9, ..Default::default() }),
            mantling: Some(livery.mantling("acanthus")),
            crown: Some(Crown::default()),
            crest: Some(Crest { figure: Figurine::new("lion_passant_guardant", "or"), ..Default::default() }),
            supporters: Some(Supporters { dexter: Some(figure("lion_rampant", "or")), sinister: Some(figure("unicorn_rampant", "argent")) }),
            compartment: Some(Compartment::default()),
            motto: Some(Motto { text: "FORTITER".into(), ..Default::default() }),
            slogan: Some(Motto { text: "SEMPER".into(), ..Default::default() }),
            pavilion: Some(Pavilion { crown: false, ..Default::default() }),
            behind: Some(Behind { figure: Figurine { scale: 1.3, ..figure("sword", "argent") }, ..Default::default() }),
            wreath: Some(Wreath::default()),
            collar: None,
            hardware: None,
        },
        ..Default::default()
    }
}

/// Roughly how much of the chart's width a piece takes. Pictures drawn at the size they are
/// shown at keep their fine lines.
fn share(p: Piece) -> f32 {
    match p {
        Piece::Pavilion | Piece::Compartment | Piece::Supporters => 0.95,
        Piece::Behind | Piece::Mantling | Piece::Wreath | Piece::Motto => 0.45,
        _ => 0.27,
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, (width * 0.96).min(380.0)), Sense::click());
    paper(ui, rect);
    let livery = externals::livery(&app.studio.doc);
    let coloured = full(&app.studio.doc.shape, livery, "armorial");
    let printed = full(&app.studio.doc.shape, livery, "line_drawing");
    let key = parts::settled(ui, "chart", fingerprint(&coloured));
    let on = |p: Piece| p.is_on(&app.studio.doc.achievement);
    let mut kit = Kit { thumbs: &mut app.thumbs, palette: Default::default() };

    let mut art: Vec<(Piece, TextureHandle, kurbo::Rect)> = vec![];
    let mut boxes: Vec<PieceBox> = vec![];
    for piece in BACK.iter().chain(FRONT) {
        let plate = if on(*piece) { &coloured } else { &printed };
        if !piece.is_on(&plate.achievement) {
            continue;
        }
        let salt = format!("chart{piece:?}{}", plate.style.kind);
        let px = (share(*piece) * width * ui.pixels_per_point()) as u32;
        let tex = parts::alone(&mut kit, &salt, key, px, *piece, || plate.clone());
        if let (Some(tex), Some(laid)) = (tex, parts::laid(&kit, &salt, key)) {
            art.push((*piece, tex, laid.view));
            boxes = laid.pieces;
        }
    }
    let Some(whole) = boxes.iter().map(|b| b.rect).reduce(|a, b| a.union(b)) else {
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Unrolling the plate…", egui::FontId::proportional(14.0), INK);
        return;
    };
    let map = Map::fit(whole, Rect::from_min_max(rect.min + vec2(12.0, 12.0), rect.max - vec2(12.0, 30.0)));

    let hover = resp.hover_pos().and_then(|p| pointed(&boxes, map.doc(p)));
    let draw = |piece: Piece| {
        if let Some((_, tex, view)) = art.iter().find(|a| a.0 == piece) {
            let k = match (on(piece), hover == Some(piece)) {
                (true, _) | (_, true) => 1.0,
                _ if piece == Piece::Pavilion => 0.3,
                _ => 0.75,
            };
            ui.painter().image(tex.id(), map.rect(*view), UV, Color32::WHITE.gamma_multiply(k));
        }
    };
    BACK.iter().for_each(|p| draw(*p));
    let arms = arms(&app.studio.doc);
    let arms_key = format!("chart arms:{:x}", parts::settled(ui, "chart arms", fingerprint(&arms)));
    let field = app.thumbs.get(&arms_key, 300, || arms);
    if let (Some(tex), Some(laid)) = (field, app.thumbs.laid(&arms_key)) {
        ui.painter().image(tex.id(), map.rect(laid.view), UV, Color32::WHITE);
    }
    FRONT.iter().for_each(|p| draw(*p));

    let text = match hover {
        Some(p) => format!("{}: {}", face_of(p).name, if on(p) { "click to change it" } else { "click to add it" }),
        None => "Point at a part to see what it is".into(),
    };
    ui.painter().text(pos2(rect.center().x, rect.max.y - 9.0), Align2::CENTER_BOTTOM, text, theme::bold(13.5), INK);
    if hover.is_some() {
        ui.set_cursor_icon(CursorIcon::PointingHand);
    }
    if let Some(p) = hover.filter(|_| resp.clicked()) {
        edit(app, p);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Chart of a full achievement; the cards below do the same"));
}

/// Sepia on ivory in either theme, like a printed page.
const INK: Color32 = Color32::from_rgb(0x4a, 0x38, 0x28);

fn paper(ui: &Ui, rect: Rect) {
    let p = ui.painter();
    p.rect_filled(rect, 5.0, Color32::from_rgb(0xec, 0xe2, 0xcd));
    for (inset, width) in [(4.0, 1.2), (6.5, 0.5)] {
        p.rect_stroke(rect.shrink(inset), 2.0, Stroke::new(width, INK.gamma_multiply(0.55)), StrokeKind::Middle);
    }
}

const UV: Rect = Rect { min: Pos2::ZERO, max: Pos2::new(1.0, 1.0) };

/// The arms alone, placed as they are in the full achievement.
fn arms(doc: &Document) -> Document {
    Document { achievement: Default::default(), background: Default::default(), name: String::new(), ..doc.clone() }
}

/// The smallest piece under a point: large ones surround the small ones.
pub fn pointed(boxes: &[PieceBox], p: kurbo::Point) -> Option<Piece> {
    boxes.iter().filter(|b| b.rect.contains(p)).min_by(|a, b| a.rect.area().total_cmp(&b.rect.area())).map(|b| b.piece)
}

struct Map {
    from: kurbo::Rect,
    origin: Pos2,
    scale: f32,
}

impl Map {
    fn fit(from: kurbo::Rect, to: Rect) -> Map {
        let scale = (to.width() / from.width() as f32).min(to.height() / from.height() as f32);
        let size = vec2(from.width() as f32, from.height() as f32) * scale;
        Map { from, origin: to.center() - size / 2.0, scale }
    }

    fn screen(&self, x: f64, y: f64) -> Pos2 {
        self.origin + vec2((x - self.from.x0) as f32, (y - self.from.y0) as f32) * self.scale
    }

    fn rect(&self, r: kurbo::Rect) -> Rect {
        Rect::from_min_max(self.screen(r.x0, r.y0), self.screen(r.x1, r.y1))
    }

    fn doc(&self, p: Pos2) -> kurbo::Point {
        let v = (p - self.origin) / self.scale;
        kurbo::Point::new(v.x as f64 + self.from.x0, v.y as f64 + self.from.y0)
    }
}
