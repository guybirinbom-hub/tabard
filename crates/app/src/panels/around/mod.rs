//! Everything outside the field: a chart of the whole achievement, ready-made sets, and a card
//! for every piece.

mod cards;
mod chart;
mod figure;
mod parts;

use crate::app::App;
use crate::theme::tones;
use crate::widgets::{heading, section, Kit};
use eframe::egui::{self, Ui};
use tabard_core::externals::{self, Livery, Piece};
use tabard_core::{Document, Info};

#[derive(Default)]
pub struct State {
    /// The card that shows its options.
    pub open: Option<Piece>,
    /// Bring the open card into view.
    reveal: bool,
    /// Frames in which the words of a scroll still ask for the keyboard.
    typing: u8,
    /// Which supporter is edited when they differ.
    side: usize,
    /// Supporters change together.
    apart: bool,
    /// Livery in the last frame, and the state of the design it belonged to.
    livery: Option<(u32, Livery)>,
}

/// How a piece is presented: plain name, heraldic remark.
struct Face {
    piece: Piece,
    name: &'static str,
    about: &'static str,
}

const fn face(piece: Piece, name: &'static str, about: &'static str) -> Face {
    Face { piece, name, about }
}

/// Cards in the order they are listed.
const GROUPS: &[(&str, &[Face])] = &[
    ("Above", &[
        face(Piece::Crest, "Crest", "The figure on top of it all"),
        face(Piece::Crown, "Crown or hat", "Shows rank, town or church office"),
        face(Piece::Helm, "Helm", "The helmet above the arms"),
        face(Piece::Mantling, "Mantling", "Cloth flowing from the helm"),
        face(Piece::Slogan, "Slogan", "A war cry on a scroll at the top"),
    ]),
    ("Beside", &[
        face(Piece::Supporters, "Supporters", "Figures that hold the arms"),
        face(Piece::Wreath, "Wreath", "Branches around the arms"),
        face(Piece::Collar, "Collar", "Chain or ribbon of an order"),
    ]),
    ("Below", &[
        face(Piece::Compartment, "Ground", "What the supporters stand on"),
        face(Piece::Motto, "Motto", "Words on a scroll below"),
    ]),
    ("Behind", &[
        face(Piece::Behind, "Crossed behind", "Swords, keys, anchors or flags"),
        face(Piece::Pavilion, "Pavilion", "A robe or tent behind everything"),
    ]),
    ("For flags", &[face(Piece::Hardware, "Flagpole", "Pole, finial, fringe and cords")]),
];

fn face_of(piece: Piece) -> &'static Face {
    GROUPS.iter().flat_map(|g| g.1).find(|f| f.piece == piece).expect("every piece has a card")
}

/// Plain name of a piece, for lists elsewhere.
pub fn piece_name(piece: Piece) -> &'static str {
    face_of(piece).name
}

/// Puts a piece on if need be and shows its card.
pub fn edit(app: &mut App, piece: Piece) {
    piece.add(&mut app.studio.doc);
    app.show_tool(super::Tool::Around);
    app.panels.around.open = Some(piece);
    app.panels.around.reveal = true;
    write_on(app);
}

/// Puts the cursor into the words of the open card, if it is a scroll.
pub fn write_on(app: &mut App) {
    if app.tool == super::Tool::Around && app.panels.around.open.is_some_and(is_scroll) {
        app.panels.around.typing = 2;
    }
}

fn is_scroll(piece: Piece) -> bool {
    matches!(piece, Piece::Motto | Piece::Slogan)
}

/// Keeps cloth in the colours of the arms while they change, as long as it wore them before.
pub fn follow_arms(app: &mut App) {
    let studio = &mut app.studio;
    let now = externals::livery(&studio.doc);
    if let Some((jumps, was)) = app.panels.around.livery {
        if jumps == studio.jumps && was != now {
            was.change(&now, &mut studio.doc.achievement);
        }
    }
    app.panels.around.livery = Some((studio.jumps, now));
}

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Around the arms");
    chart::show(app, ui);
    section(ui, "Ready-made sets", true, |ui| sets(app, ui));
    let mut state = std::mem::take(&mut app.panels.around);
    for (group, faces) in GROUPS {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(*group).font(crate::theme::heading(15.0)).color(tones(ui).weak));
        for f in *faces {
            cards::card(app, &mut state, ui, f);
        }
    }
    state.livery = app.panels.around.livery;
    app.panels.around = state;
    ui.add_space(20.0);
}

/// One click for a whole achievement, shown on the user's own arms.
fn sets(app: &mut App, ui: &mut Ui) {
    let doc = &app.studio.doc;
    let make = |id: &str| {
        let mut d = Document { achievement: Default::default(), background: Default::default(), ..doc.clone() };
        externals::apply_set(&mut d, id);
        d
    };
    let mut kit = Kit { thumbs: &mut app.thumbs, palette: doc.palette.clone() };
    let get = |kit: &mut Kit, i: &Info| kit.thumbs.live(&format!("set:{}", i.id), kit.thumbs.design(), 200, || make(i.id));
    if let Some(id) = parts::tiles(ui, &mut kit, "sets", externals::SETS, "", 3, 6, &get) {
        externals::apply_set(&mut app.studio.doc, &id);
        app.canvas.fit();
    }
    if Piece::ALL.iter().any(|p| p.is_on(&app.studio.doc.achievement)) && ui.button("Take everything off").clicked() {
        app.studio.doc.achievement = Default::default();
        app.canvas.fit();
    }
}

/// The piece under a point of the design.
pub fn piece_at(app: &App, p: tabard_core::kurbo::Point) -> Option<Piece> {
    app.preview.picture.as_ref().and_then(|pic| chart::pointed(&pic.output.pieces, p))
}

/// Opens the card of the piece under a point of the design. False when there is none.
pub fn point_at(app: &mut App, p: tabard_core::kurbo::Point) -> bool {
    let Some(piece) = piece_at(app, p) else { return false };
    app.studio.selection = Default::default();
    edit(app, piece);
    // One click looks, two clicks write.
    app.panels.around.typing = 0;
    true
}

/// Boxes of the piece whose card is open, to be marked on the canvas.
pub fn marked(app: &App) -> Vec<tabard_core::kurbo::Rect> {
    let Some(open) = app.panels.around.open.filter(|_| app.tool == super::Tool::Around && app.tool_open) else { return vec![] };
    let Some(pic) = &app.preview.picture else { return vec![] };
    pic.output.pieces.iter().filter(|b| b.piece == open).map(|b| b.rect).collect()
}
