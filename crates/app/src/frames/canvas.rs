//! What the pointer, the fingers and the keyboard do on the canvas, with the whole app around it.

use super::*;
use crate::studio::Selection;
use tabard_core::kurbo::Point;
use tabard_core::{CoatStep, Drawing, Figure, Ordinary, Part, Stroke, Transform};

fn with(shape: &str, layers: Vec<Layer>) -> (User, Vec<u64>) {
    let mut coat = Coat::plain("azure");
    coat.layers = layers;
    let mut doc = Document::new("t", shape, coat);
    doc.assign_ids();
    let ids = doc.coat.layers.iter().map(|l| l.id).collect();
    (User::new(doc), ids)
}

impl User {
    /// Where a point of the design is on the screen.
    fn at_doc(&self, x: f64, y: f64) -> Pos2 {
        canvas::map_of(&self.app).screen(Point::new(x, y))
    }

    fn select(&mut self, id: u64) {
        self.app.studio.select_layer(id);
        self.settle();
    }

    fn place(&self, id: u64) -> Transform {
        self.app.studio.doc.find_layer(id).expect("it is there").1.transform().expect("a place").clone()
    }

    fn band(&self, id: u64) -> Ordinary {
        match &self.app.studio.doc.find_layer(id).expect("it is there").1.kind {
            LayerKind::Ordinary(o) => o.clone(),
            k => panic!("{k:?}"),
        }
    }

    fn escape(&mut self) {
        self.key(Key::Escape, Modifiers::NONE);
        self.wait(2);
    }

    /// Fingers on the screen. The system makes a pointer of the first one.
    fn fingers(&mut self, phase: egui::TouchPhase, at: &[Pos2]) {
        for (i, pos) in at.iter().enumerate() {
            let id = egui::TouchId(i as u64);
            self.events.push(Event::Touch { device_id: egui::TouchDeviceId(1), id, phase, pos: *pos, force: None });
        }
        let first = at[0];
        match phase {
            egui::TouchPhase::Move => self.go(first),
            _ => {
                self.go(first);
                self.button(phase == egui::TouchPhase::Start);
            }
        }
        self.frame();
    }
}

fn drawing(figure: Figure) -> Layer {
    let stroke = Stroke { ink: "or".into(), width: 0.03 };
    Layer::new(LayerKind::Drawing(Drawing { figure, fill: None, stroke, ..Default::default() }))
}

#[test]
fn lines_are_dragged_and_leave_the_rest_alone() {
    let line = drawing(Figure::Path { points: vec![(-0.5, 0.0), (0.5, 0.0)], closed: false, smooth: false }).at(0.4, 0.3, 0.3);
    let curve = drawing(Figure::Path { points: vec![(-0.5, 0.5), (0.5, -0.5)], closed: false, smooth: false }).at(0.3, 0.7, 0.3);
    let (mut u, ids) = with("square", vec![line, curve]);
    let at = u.at_doc(420.0, 300.0);
    for _ in 0..2 {
        let before = u.place(ids[0]).y;
        let from = at + vec2(0.0, (before as f32 - 0.3) * 1000.0 * canvas::map_of(&u.app).scale);
        u.drag(from, from + vec2(0.0, 40.0), 10);
        assert!(u.app.studio.is_selected(ids[0]) && u.place(ids[0]).y > before + 0.02, "the line does not move");
        u.settle();
    }
    let at = u.at_doc(800.0, 700.0);
    u.click(at);
    assert!(!u.app.studio.is_selected(ids[1]), "hit from far away");
}

#[test]
fn escape_ends_the_eyedropper_and_keeps_the_selection() {
    let (mut u, ids) = with("square", vec![Layer::charge("mullet", "or")]);
    u.select(ids[0]);
    let probe = |u: &mut User| {
        let at = u.find("Colour");
        u.click(at);
        u.settle();
        let at = u.find("Take a colour from the design");
        u.click(at);
        u.wait(3);
        assert!(crate::inks::is_probing(&u.ctx));
    };
    probe(&mut u);
    u.key(Key::Backspace, Modifiers::NONE);
    u.key(Key::Delete, Modifiers::NONE);
    u.key(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(u.place(ids[0]).y, 0.5);
    u.escape();
    assert!(!crate::inks::is_probing(&u.ctx) && u.app.studio.is_selected(ids[0]));
    // Without Escape, the colour arrives.
    probe(&mut u);
    let field = u.at_doc(60.0, 60.0);
    u.click(field);
    u.wait(3);
    match &u.app.studio.doc.coat.layers[0].kind {
        LayerKind::Charges(g) => assert_eq!(g.fill.main_ink(), "azure".into()),
        k => panic!("{k:?}"),
    }
}

#[test]
fn escape_leaves_only_the_text_field() {
    let (mut u, ids) = with("square", vec![Layer::charge("mullet", "or"), Layer::text("Valour", "or")]);
    u.select(ids[0]);
    u.app.panels.layers.renaming = Some((ids[0], "Old".into()));
    u.wait(3);
    u.write("New");
    u.escape();
    assert!(u.app.panels.layers.renaming.is_none());
    assert_eq!(u.app.studio.doc.coat.layers[0].name, "", "the new name was kept");
    assert!(u.app.studio.is_selected(ids[0]), "deselected");

    u.select(ids[1]);
    u.key(Key::Enter, Modifiers::NONE);
    u.wait(3);
    assert!(u.app.canvas.typing.is_some());
    u.escape();
    assert!(u.app.canvas.typing.is_none() && u.app.studio.is_selected(ids[1]));
    // The next one deselects.
    u.escape();
    assert_eq!(u.app.studio.selection, Selection::None);
}

#[test]
fn a_group_is_moved_by_the_edge_of_a_band() {
    let (mut u, ids) = with("square", vec![Layer::ordinary("fess", "or"), Layer::charge("mullet", "gules").at(0.5, 0.8, 0.2), Layer::ordinary("chief", "gules")]);
    u.select(ids[2]);
    let edge = u.app.preview.picture.as_ref().unwrap().output.layers.iter().find(|b| b.id == ids[2]).unwrap().quad[2].y;
    u.key(Key::A, Modifiers::COMMAND);
    u.settle();
    assert_eq!(u.app.studio.selected_ids().len(), 3);
    let at = u.at_doc(500.0, edge - 1.0);
    u.drag(at, at + vec2(0.0, 40.0), 10);
    assert_eq!((u.band(ids[0]).size, u.band(ids[2]).size), (1.0, 1.0));
    assert!(u.place(ids[1]).y > 0.82, "the group stays");
}

#[test]
fn small_shields_are_mirrored_and_bands_are_not() {
    let (mut u, ids) = with("square", vec![Layer::ordinary("fess", "or"), Layer::inset("heater", Coat::plain("or").with(Layer::charge("mullet", "gules").at(0.25, 0.3, 0.2)))]);
    u.select(ids[0]);
    assert!(!commands::enabled(&u.app, Action::FlipAcross));
    u.select(ids[1]);
    let star = |u: &User| u.app.preview.picture.as_ref().unwrap().output.layers.iter().find(|b| !b.coat.is_empty()).unwrap().quad.iter().map(|p| p.x).sum::<f64>() / 4.0;
    let before = star(&u);
    u.key(Key::H, Modifiers::SHIFT);
    u.settle();
    assert!((star(&u) + before - 1000.0).abs() < 1.0, "{before} becomes {}", star(&u));
    // What is in it can still be taken hold of where it is seen.
    let at = u.at_doc(star(&u), 0.0);
    u.app.studio.enter(CoatStep::Inset(ids[1]));
    let id = u.app.studio.coat().layers[0].id;
    let y = u.app.preview.picture.as_ref().unwrap().output.layers.iter().find(|b| b.id == id).unwrap().quad.iter().map(|p| p.y).sum::<f64>() / 4.0;
    let at = pos2(at.x, u.at_doc(0.0, y).y);
    u.drag(at, at + vec2(30.0, 0.0), 10);
    u.settle();
    assert!(u.app.studio.is_selected(id));
    assert!((u.at_doc(star(&u), 0.0).x - at.x - 30.0).abs() < 9.0, "it does not follow the pointer");
}

#[test]
fn two_fingers_leave_the_selection_alone() {
    let (mut u, ids) = with("square", vec![Layer::charge("mullet", "or").at(0.3, 0.3, 0.3), Layer::charge("mullet", "or").at(0.7, 0.7, 0.3)]);
    u.select(ids[0]);
    let doc = u.app.studio.doc.clone();
    let field = u.at_doc(60.0, 600.0);
    for from in [u.at_doc(700.0, 700.0), field] {
        // The first finger alone at first, already dragging, or both at once.
        for alone in [true, false] {
            let second = from + vec2(120.0, 0.0);
            u.fingers(egui::TouchPhase::Start, &[from, second][..if alone { 1 } else { 2 }]);
            if alone {
                for i in 1..5 {
                    u.fingers(egui::TouchPhase::Move, &[from + vec2(0.0, 6.0) * i as f32]);
                }
                assert!(u.app.canvas.is_dragging() || u.app.canvas.is_selecting(), "nothing begins at {from:?} on {:?}, design {:?}", u.app.places.canvas, u.app.places.design);
                u.events.push(Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase: egui::TouchPhase::Start, pos: second, force: None });
                u.frame();
            }
            for i in 0..12 {
                let by = vec2(0.0, 24.0 + 5.0 * i as f32);
                u.fingers(egui::TouchPhase::Move, &[from + by, second + by]);
                assert!(i == 0 || !u.app.canvas.is_selecting() && !u.app.canvas.is_dragging());
            }
            u.fingers(egui::TouchPhase::End, &[from + vec2(0.0, 79.0), second + vec2(0.0, 79.0)]);
            u.wait(3);
            assert!(u.app.studio.selected_ids() == [ids[0]] && u.app.studio.doc == doc, "{from:?}, alone first: {alone}: {:?}", u.app.studio.selection);
            assert!(u.app.canvas.pan.length() > 20.0, "the view does not move");
            u.app.canvas.fit();
            u.settle();
        }
    }
    // One finger still selects.
    let at = u.at_doc(700.0, 700.0);
    u.fingers(egui::TouchPhase::Start, &[at]);
    u.fingers(egui::TouchPhase::End, &[at]);
    assert!(u.app.studio.is_selected(ids[1]));
}

#[test]
fn typing_in_a_hidden_text_shows_it() {
    let mut hidden = Layer::text("Valour", "or");
    hidden.visible = false;
    let (mut u, ids) = with("square", vec![hidden]);
    u.select(ids[0]);
    u.key(Key::Enter, Modifiers::NONE);
    u.settle();
    assert!(u.app.studio.doc.coat.layers[0].visible && u.ctx.text_edit_focused());
    u.escape();
    // A field that cannot be shown does not keep the keyboard.
    u.app.studio.doc.coat.layers[0].visible = false;
    u.app.canvas.typing = Some((ids[0], false));
    u.settle();
    assert!(u.app.canvas.typing.is_none());
}

#[test]
fn handles_of_large_things_can_be_reached() {
    const PHONE: Screen = Screen(vec2(390.0, 780.0), 1.0);
    const LOW: Screen = Screen(vec2(1000.0, 480.0), 1.0);
    for (screen, shape, size) in [(USUAL, "round", 0.98), (USUAL, "square", 0.98), (USUAL, "square", 0.5), (PHONE, "square", 0.98), (LOW, "round", 0.98)] {
        let mut doc = Document::new("t", shape, Coat::plain("azure").with(Layer::charge("roundel", "or").at(0.5, 0.5, size)));
        doc.assign_ids();
        let ids = [doc.coat.layers[0].id];
        let mut u = User::at(screen, doc);
        u.select(ids[0]);
        u.wait(5);
        let (handles, covered) = canvas::handles_of(&u.app);
        assert_eq!(handles.len(), 9);
        for (i, h) in handles.iter().enumerate() {
            assert!(u.app.places.canvas.contains(*h), "{shape} {size}: handle {i} is out of view");
            assert!(!covered.iter().any(|c| c.expand(3.0).contains(*h)), "{shape} {size}: handle {i} at {h:?} lies under {covered:?}");
        }
        let knob = handles[8];
        u.drag(knob, knob + vec2(80.0, 0.0), 10);
        assert!(u.place(ids[0]).rotate.abs() > 3.0, "{shape} {size}: does not turn");
        assert_eq!(u.place(ids[0]).size, size);
    }
}

#[test]
fn colours_let_go_over_the_bar_paint_nothing() {
    let (mut u, _) = with("square", vec![]);
    u.app.canvas.zoom_by(3.0, vec2(0.0, 0.0));
    u.settle();
    let before = u.app.studio.doc.clone();
    let pot = u.find("Gules (red)");
    assert!(pot.y > u.app.places.canvas.max.y - canvas::BAR, "not the pot in the bar");
    u.drag(pot, pot + vec2(40.0, 0.0), 10);
    u.wait(2);
    assert!(u.app.studio.doc == before);
    let middle = u.app.places.canvas.center();
    u.drag(pot, middle, 10);
    u.wait(2);
    assert_eq!(u.app.studio.doc.coat.parts[0].fill, "gules".into());
}

#[test]
fn a_quarter_with_arms_takes_a_colour() {
    let mut coat = Coat::divided("quarterly", vec!["azure".into(), "or".into()]);
    coat.parts[0] = Part { coat: Some(Box::new(Coat::plain("vert"))), ..Default::default() };
    let mut u = User::new(Document::new("t", "square", coat));
    let at = u.at_doc(200.0, 200.0);
    u.click(at);
    assert_eq!(u.app.studio.selection, Selection::Part(0));
    let pot = u.find("Gules (red)");
    u.click(pot);
    u.wait(2);
    assert_eq!(u.app.studio.doc.coat.parts[0].coat.as_ref().unwrap().parts[0].fill, "gules".into());
}

#[test]
fn escape_drops_a_selection_rectangle() {
    let (mut u, ids) = with("square", vec![Layer::charge("mullet", "or").at(0.3, 0.3, 0.3), Layer::charge("mullet", "or").at(0.7, 0.7, 0.3)]);
    u.select(ids[0]);
    let (from, to) = (u.at_doc(40.0, 40.0), u.at_doc(900.0, 900.0));
    u.go(from);
    u.frame();
    u.button(true);
    u.frame();
    u.sweep(to, 10);
    assert!(u.app.canvas.is_selecting());
    u.key(Key::Escape, Modifiers::NONE);
    assert!(!u.app.canvas.is_selecting());
    u.sweep(to + vec2(5.0, 5.0), 3);
    u.button(false);
    u.wait(2);
    assert_eq!(u.app.studio.selected_ids(), [ids[0]]);
}

#[test]
fn keys_do_nothing_behind_the_export_window() {
    let (mut u, ids) = with("square", vec![Layer::inset("heater", Coat::plain("or"))]);
    u.select(ids[0]);
    u.app.panels.export_open = true;
    u.wait(5);
    let zoom = u.app.canvas.zoom;
    u.key(Key::Enter, Modifiers::NONE);
    u.key(Key::Equals, Modifiers::NONE);
    u.wait(2);
    assert!(u.app.studio.path.is_empty() && u.app.canvas.zoom == zoom);
    u.app.panels.export_open = false;
    u.wait(5);
    u.key(Key::Enter, Modifiers::NONE);
    assert_eq!(u.app.studio.path, [CoatStep::Inset(ids[0])]);
}

#[test]
fn the_eyedropper_works_while_drawing() {
    let (mut u, _) = with("square", vec![]);
    u.app.tool = Tool::Draw;
    u.app.pen.start_lines();
    // One that no paint pot has.
    let own = tabard_core::Ink::Custom(tabard_core::Rgb(1, 90, 60));
    u.app.pen.ink = Some(own);
    u.settle();
    let at = u.find(&crate::inks::describe(own));
    u.click(at);
    u.settle();
    let at = u.find("Take a colour from the design");
    u.click(at);
    u.wait(3);
    assert!(crate::inks::is_probing(&u.ctx));
    let field = u.at_doc(500.0, 500.0);
    u.click(field);
    u.wait(3);
    assert!(!crate::inks::is_probing(&u.ctx) && u.app.pen.is_drawing_lines());
    assert_eq!(u.app.pen.ink, Some("azure".into()));
}

#[test]
fn escape_in_the_import_window_first_leaves_the_field() {
    let (mut u, _) = with("square", vec![]);
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M1 1H9V9H1Z"/></svg>"#;
    let ctx = u.ctx.clone();
    crate::panels::import::open(&mut u.app, &ctx, "box.svg", svg.as_bytes());
    u.settle();
    assert!(u.app.panels.import.is_some());
    for _ in 0..40 {
        if !u.ctx.text_edit_focused() {
            u.key(Key::Tab, Modifiers::NONE);
            u.wait(1);
        }
    }
    assert!(u.ctx.text_edit_focused());
    u.escape();
    assert!(u.app.panels.import.is_some() && !u.ctx.text_edit_focused());
    u.escape();
    assert!(u.app.panels.import.is_none());
}
