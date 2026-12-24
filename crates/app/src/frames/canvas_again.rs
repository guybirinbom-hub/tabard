//! More of what the pointer, the fingers and the keyboard do on the canvas.

use super::*;
use tabard_core::kurbo::{Point, Shape as _};
use tabard_core::{Arrangement, CoatStep, Figure};

fn open(layers: Vec<Layer>) -> (User, Vec<u64>) {
    let mut coat = Coat::plain("azure");
    coat.layers = layers;
    let mut doc = Document::new("t", "square", coat);
    doc.assign_ids();
    let ids = doc.coat.layers.iter().map(|l| l.id).collect();
    (User::new(doc), ids)
}

fn at_doc(u: &User, x: f64, y: f64) -> Pos2 {
    canvas::map_of(&u.app).screen(Point::new(x, y))
}

fn layers(u: &User) -> usize {
    u.app.studio.coat().layers.len()
}

/// Clicks that are not taken for double clicks.
fn place_points(u: &mut User, points: &[Pos2]) {
    for p in points {
        u.wait(22);
        u.click(*p);
    }
}

fn click_action(u: &mut User, action: Action) {
    let ctx = u.ctx.clone();
    let at = u.find(&commands::tip(&ctx, action));
    u.wait(22);
    u.click(at);
    u.wait(2);
}

/// One finger or two. The system makes a pointer of the first one.
fn touch(u: &mut User, phase: egui::TouchPhase, at: &[Pos2]) {
    for (i, pos) in at.iter().enumerate() {
        u.events.push(Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(i as u64), phase, pos: *pos, force: None });
    }
    u.go(at[0]);
    if phase != egui::TouchPhase::Move {
        u.button(phase == egui::TouchPhase::Start);
    }
    u.frame();
}

/// A press that moves a little before the second finger comes down, and then a pinch.
fn pinch(u: &mut User, from: Pos2) {
    let second = from + vec2(130.0, 0.0);
    touch(u, egui::TouchPhase::Start, &[from]);
    for i in 1..6 {
        touch(u, egui::TouchPhase::Move, &[from + vec2(0.0, 6.0) * i as f32]);
    }
    u.events.push(Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase: egui::TouchPhase::Start, pos: second, force: None });
    u.frame();
    for i in 0..10 {
        let by = vec2(-3.0 * i as f32, 30.0);
        touch(u, egui::TouchPhase::Move, &[from + by, second + vec2(3.0 * i as f32, 0.0)]);
    }
    touch(u, egui::TouchPhase::End, &[from + vec2(-27.0, 30.0), second + vec2(27.0, 0.0)]);
    u.wait(3);
    assert!(u.app.canvas.zoom > 1.05, "the view does not zoom");
    u.app.canvas.fit();
    u.settle();
}

#[test]
fn the_first_line_in_a_turned_shield_stays_where_it_was_drawn() {
    for (flip, turn) in [(true, 0.0), (false, 45.0), (true, 70.0)] {
        for brush in [false, true] {
            let mut inset = Layer::inset("heater", Coat::plain("or")).at(0.5, 0.5, 0.8);
            let t = inset.transform_mut().unwrap();
            (t.flip_x, t.rotate) = (flip, turn);
            let (mut u, ids) = open(vec![inset]);
            u.app.show_tool(Tool::Draw);
            u.app.studio.enter(CoatStep::Inset(ids[0]));
            u.settle();
            let (a, b) = (at_doc(&u, 400.0, 420.0), at_doc(&u, 430.0, 560.0));
            if brush {
                u.app.pen.start_freehand();
                u.drag(a, b, 10);
            } else {
                u.app.pen.start_lines();
                place_points(&mut u, &[a, b]);
                u.key(Key::Enter, Modifiers::NONE);
            }
            u.settle();
            let path = u.app.studio.path.clone();
            let out = &u.app.preview.picture.as_ref().unwrap().output;
            let seen = out.layers.iter().find(|l| l.coat == path).expect("a line").hit.bounding_box();
            let near = |a: f64, b: f64| (a - b).abs() < 25.0;
            assert!(near(seen.x0, 400.0) && near(seen.x1, 430.0) && near(seen.y0, 420.0) && near(seen.y1, 560.0), "{flip} {turn} {brush}: {seen:?}");
        }
    }
}

#[test]
fn redo_keeps_a_name_that_was_just_typed() {
    let (mut u, _) = open(vec![]);
    u.app.studio.add(Layer::charge("mullet", "or"));
    u.wait(2);
    u.key(Key::Z, Modifiers::COMMAND);
    u.wait(2);
    let ctx = u.ctx.clone();
    let redo = u.find(&commands::tip(&ctx, Action::Redo));
    assert!(u.app.studio.can_redo() && layers(&u) == 0);
    let field = u.name_field();
    u.click(field);
    u.write("Smith");
    let name = u.app.studio.doc.name.clone();
    assert!(name.contains("Smith"));
    u.click(redo);
    u.wait(3);
    assert_eq!((u.app.studio.doc.name.as_str(), layers(&u)), (name.as_str(), 0));
    u.app.studio.undo();
    assert_eq!(u.app.studio.doc.name, "t");
}

#[test]
fn two_fingers_draw_nothing() {
    let (mut u, _) = open(vec![]);
    u.app.show_tool(Tool::Draw);
    u.app.pen.start_lines();
    u.settle();
    let points = [at_doc(&u, 300.0, 300.0), at_doc(&u, 600.0, 300.0), at_doc(&u, 600.0, 600.0)];
    place_points(&mut u, &points);
    // In a free place, on the last point, which ends the line, and on the first, which closes it.
    for from in [at_doc(&u, 400.0, 450.0), points[2], points[0]] {
        u.wait(22);
        pinch(&mut u, from);
        assert!(u.app.pen.is_drawing_lines() && u.app.pen.points_so_far() == 3 && layers(&u) == 0, "{from:?}");
    }
    // One finger still draws.
    let at = at_doc(&u, 350.0, 700.0);
    touch(&mut u, egui::TouchPhase::Start, &[at]);
    touch(&mut u, egui::TouchPhase::End, &[at]);
    u.wait(2);
    assert_eq!(u.app.pen.points_so_far(), 4);
    u.key(Key::Enter, Modifiers::NONE);
    u.settle();
    let (doc, id) = (u.app.studio.doc.clone(), u.app.studio.selected_ids()[0]);
    match &doc.coat.layers[0].kind {
        LayerKind::Drawing(tabard_core::Drawing { figure: Figure::Shape { contours }, .. }) => assert!(contours[0].nodes.iter().all(|n| !n.smooth), "a side was bent"),
        k => panic!("{k:?}"),
    }

    u.app.pen.start_freehand();
    let from = at_doc(&u, 400.0, 450.0);
    pinch(&mut u, from);
    assert!(u.app.pen.is_freehand() && u.app.studio.doc == doc, "the brush has drawn");

    // On a point, and on a side, where a press adds a point.
    u.app.pen.edit(id);
    u.settle();
    for from in [at_doc(&u, 600.0, 300.0), at_doc(&u, 450.0, 300.0)] {
        pinch(&mut u, from);
        assert!(u.app.pen.is_editing() && u.app.studio.doc == doc, "a point was moved");
    }
}

#[test]
fn the_undo_button_takes_back_points() {
    let (mut u, _) = open(vec![]);
    u.app.show_tool(Tool::Draw);
    u.app.pen.start_lines();
    u.settle();
    assert!(!commands::enabled(&u.app, Action::Undo));
    let points = [at_doc(&u, 300.0, 300.0), at_doc(&u, 600.0, 300.0), at_doc(&u, 600.0, 600.0)];
    place_points(&mut u, &points);
    assert!(!commands::enabled(&u.app, Action::Redo));
    click_action(&mut u, Action::Undo);
    assert_eq!(u.app.pen.points_so_far(), 2);
    click_action(&mut u, Action::Redo);
    assert_eq!(u.app.pen.points_so_far(), 3);
    u.key(Key::Enter, Modifiers::NONE);
    u.wait(2);
    // Without points they are for the design.
    u.app.pen.start_lines();
    click_action(&mut u, Action::Undo);
    assert_eq!(layers(&u), 0);
}

#[test]
fn nothing_is_dropped_into_locked_arms() {
    let mut inset = Layer::inset("square", Coat::plain("or")).at(0.5, 0.5, 0.5);
    inset.locked = true;
    let (mut u, ids) = open(vec![inset]);
    let before = u.app.studio.doc.clone();
    let middle = at_doc(&u, 500.0, 500.0);
    let pot = u.find("Gules (red)");
    u.drag(pot, middle, 10);
    u.wait(2);
    assert!(u.app.studio.doc == before);
    u.app.show_tool(Tool::Ordinaries);
    u.settle();
    let band = u.find("Fess");
    u.drag(band, middle, 10);
    u.wait(2);
    assert!(u.app.studio.doc == before);
    // Beside it, and in arms that are being worked on.
    u.drag(band, at_doc(&u, 100.0, 100.0), 10);
    u.wait(2);
    assert_eq!(u.app.studio.doc.coat.layers.len(), 2, "nothing was carried");
    u.app.studio.doc = before;
    u.app.studio.enter(CoatStep::Inset(ids[0]));
    u.settle();
    u.drag(pot, middle, 10);
    u.wait(2);
    assert_eq!(u.app.studio.coat().parts[0].fill, "gules".into());
}

#[test]
fn a_dragged_group_leaves_fixed_charges_alone() {
    let chief = Layer::charge("mullet", "or").grp(|g| g.arrangement = Arrangement::of("in_chief", 3));
    let (mut u, ids) = open(vec![chief, Layer::ordinary("bordure", "gules"), Layer::charge("roundel", "or").at(0.5, 0.6, 0.2)]);
    let before = u.app.studio.doc.coat.layers.clone();
    u.app.studio.select_many(ids);
    u.settle();
    let at = at_doc(&u, 500.0, 600.0);
    u.drag(at, at + vec2(0.0, 60.0), 10);
    let after = &u.app.studio.doc.coat.layers;
    assert!(after[..2] == before[..2]);
    assert!(after[2].transform().unwrap().y > 0.63, "the group stays");
}

#[test]
fn escape_ends_a_drag_and_not_the_comparison() {
    let (mut u, ids) = open(vec![Layer::charge("roundel", "or").at(0.25, 0.5, 0.2)]);
    let ctx = u.ctx.clone();
    crate::styles::compare_now(&mut u.app, &ctx);
    u.settle();
    let before = u.app.studio.doc.clone();
    let at = at_doc(&u, 250.0, 500.0);
    for (from, selects) in [(at, false), (at_doc(&u, 60.0, 60.0), true)] {
        u.go(from);
        u.frame();
        u.button(true);
        u.frame();
        u.sweep(from + vec2(40.0, 30.0), 6);
        assert!(if selects { u.app.canvas.is_selecting() } else { u.app.canvas.is_dragging() });
        u.key(Key::Escape, Modifiers::NONE);
        assert!(!u.app.canvas.is_selecting() && !u.app.canvas.is_dragging() && u.app.styles.is_comparing());
        u.button(false);
        u.wait(2);
    }
    assert!(u.app.studio.doc == before);
    // The eyedropper goes first as well.
    u.app.studio.select_layer(ids[0]);
    u.settle();
    for name in [crate::inks::describe("or".into()), "Take a colour from the design".into()] {
        let to = u.find(&name);
        u.wait(22);
        u.click(to);
        u.settle();
    }
    assert!(crate::inks::is_probing(&u.ctx));
    u.key(Key::Escape, Modifiers::NONE);
    u.wait(2);
    assert!(!crate::inks::is_probing(&u.ctx) && u.app.styles.is_comparing());
    // With the colours closed, Escape ends the comparison.
    u.wait(22);
    u.key(Key::Escape, Modifiers::NONE);
    assert!(!u.app.styles.is_comparing());
}

#[test]
fn the_bar_of_the_pen_leaves_the_way_back_free() {
    let mut doc = Document::new("t", "square", Coat::plain("azure").with(Layer::inset("square", Coat::plain("or")).at(0.5, 0.5, 0.8)));
    doc.assign_ids();
    let id = doc.coat.layers[0].id;
    let mut u = User::at(Screen(vec2(1280.0, 800.0), 1.0), doc);
    u.app.show_tool(Tool::Draw);
    u.app.studio.enter(CoatStep::Inset(id));
    u.app.pen.start_lines();
    for rulers in [false, true] {
        u.app.canvas.rulers = rulers;
        u.settle();
        let points = [at_doc(&u, 300.0, 500.0), at_doc(&u, 600.0, 500.0)];
        place_points(&mut u, &points[..if rulers { 0 } else { 2 }]);
        u.wait(3);
        let back = u.find("Whole design");
        let bar = u.ctx.memory(|m| m.area_rect(egui::Id::unique("pen bar"))).expect("the bar");
        assert!(bar.min.y > back.y + 12.0, "{bar:?} covers {back:?}");
    }
    let back = u.find("Whole design");
    u.wait(22);
    u.click(back);
    u.wait(2);
    assert!(u.app.studio.path.is_empty());
}

#[test]
fn artwork_with_colours_of_its_own_gets_no_colour_button() {
    let (mut u, _) = open(vec![]);
    let art = CustomArt { name: "Logo".into(), body: "<path fill=\"#aa3322\" d=\"M0 0H10V10H0Z\"/>".into(), bbox: (0.0, 0.0, 10.0, 10.0), ..Default::default() };
    for own in [true, false] {
        let mut doc = Document::new("t", "square", Coat::plain("azure").with(Layer::charge("custom:art1", "or")));
        doc.assets.insert("art1".into(), CustomArt { tintable: !own, ..art.clone() });
        doc.assign_ids();
        let id = doc.coat.layers[0].id;
        u.app.studio.open(doc);
        u.app.studio.select_layer(id);
        // Only the bar over the canvas is to be asked.
        u.app.show_side_panel(false);
        u.app.show_tool_panel(false);
        u.settle();
        u.ctx.enable_accesskit();
        u.frame();
        let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
        u.ctx.disable_accesskit();
        assert_eq!(nodes.iter().any(|(_, n)| n.label() == Some("Colour")), !own);
    }
}
