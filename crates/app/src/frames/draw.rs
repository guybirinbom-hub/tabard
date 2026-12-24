//! Drawing with the pen and the brush, combining drawings and importing artwork, as a user does it.

use super::*;
use tabard_core::{Drawing, Figure, Fill};

/// The Draw panel with everything in it open.
fn drawing_on(doc: Document) -> User {
    let mut u = User::at(Screen(vec2(1440.0, 1800.0), 1.0), doc);
    u.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("open all"), true));
    u.app.show_tool(Tool::Draw);
    u.settle();
    u
}

fn drawn(figure: Figure, x: f64, size: f64, ink: &str) -> Layer {
    Layer::new(LayerKind::Drawing(Drawing { figure, fill: Some(ink.into()), ..Default::default() })).at(x, 0.45, size)
}

/// A box, a circle partly over it and a star over both.
fn three() -> (Document, [u64; 3]) {
    let mut doc = Document::default();
    doc.coat.layers = vec![
        drawn(Figure::Rect { aspect: 1.0, round: 0.0 }, 0.4, 0.4, "or"),
        drawn(Figure::Ellipse { aspect: 1.0 }, 0.6, 0.3, "gules"),
        Layer::charge("mullet", "argent").at(0.5, 0.45, 0.2),
    ];
    doc.assign_ids();
    let ids = [0, 1, 2].map(|i| doc.coat.layers[i].id);
    (doc, ids)
}

/// A place on the design, in fractions of it.
fn at(u: &User, x: f32, y: f32) -> Pos2 {
    let r = u.app.places.design;
    r.min + r.size() * vec2(x, y)
}

/// A click that is not taken for the second one of a double click.
fn click_once(u: &mut User, to: Pos2) {
    u.wait(22);
    u.click(to);
}

fn draw_line(u: &mut User, points: &[(f32, f32)]) {
    for (x, y) in points {
        let to = at(u, *x, *y);
        click_once(u, to);
    }
}

fn layers(u: &User) -> usize {
    u.app.studio.coat().layers.len()
}

fn last(u: &User) -> Drawing {
    match u.app.studio.coat().layers.last().map(|l| l.kind.clone()) {
        Some(LayerKind::Drawing(d)) => d,
        k => panic!("{k:?}"),
    }
}

fn nodes(d: &Drawing) -> (usize, bool) {
    match &d.figure {
        Figure::Shape { contours } if contours.len() == 1 => (contours[0].nodes.len(), contours[0].closed),
        f => panic!("{f:?}"),
    }
}

/// Like [`User::find`], but the leftmost.
fn find_left(u: &mut User, label: &str) -> Pos2 {
    u.ctx.enable_accesskit();
    u.frame();
    let out = u.frame().map(|t| t.nodes).unwrap_or_default();
    u.ctx.disable_accesskit();
    let hits = out.iter().filter(|(_, n)| n.label() == Some(label)).filter_map(|(_, n)| n.bounds());
    let b = hits.min_by(|a, b| a.x0.total_cmp(&b.x0)).unwrap_or_else(|| panic!("no {label:?}"));
    pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0)
}

/// Opens the colour picker of the Draw panel.
fn open_colour(u: &mut User) {
    let name = crate::inks::describe(crate::pen::ink(&u.app));
    let to = find_left(u, &name);
    assert!(to.x < u.app.places.canvas.min.x, "{name} is not in the panel");
    click_once(u, to);
    u.settle();
    assert!(egui::Popup::is_any_open(&u.ctx));
}

#[test]
fn small_shields_are_undone_in_one_step() {
    let mut u = drawing_on(template("grand_ashcombe"));
    let before = u.app.studio.doc.clone();
    for name in ["Shield", "Oval"] {
        // With the pen still on from before.
        u.app.pen.start_lines();
        let to = u.find(name);
        u.click(to);
        u.wait(14);
        assert_eq!(layers(&u), before.coat.layers.len() + 1, "{name}");
        u.key(Key::Z, Modifiers::COMMAND);
        u.wait(2);
        assert!(u.app.studio.doc == before, "{name}");
    }
}

#[test]
fn small_shields_can_be_carried_while_drawing() {
    let mut u = drawing_on(Document::default());
    u.app.pen.start_freehand();
    u.wait(2);
    let (from, to) = (u.find("Oval"), at(&u, 0.5, 0.5));
    u.drag(from, to, 12);
    u.wait(3);
    assert!(matches!(u.app.studio.selected_layer().map(|l| &l.kind), Some(LayerKind::Inset(_))));
    assert_eq!(layers(&u), 1);
}

#[test]
fn buttons_over_the_canvas_do_not_draw() {
    let mut u = drawing_on(Document::default());
    u.app.pen.start_lines();
    draw_line(&mut u, &[(0.4, 0.3), (0.6, 0.3)]);
    let ctx = u.ctx.clone();
    let plus = u.find(&commands::tip(&ctx, Action::ZoomIn));
    let zoom = u.app.canvas.zoom;
    click_once(&mut u, plus);
    assert!(u.app.canvas.zoom > zoom && u.app.pen.points_so_far() == 2);

    u.app.pen.start_freehand();
    let pot = u.app.places.canvas.left_bottom() + vec2(24.0, -canvas::BAR / 2.0);
    let outside = at(&u, 0.5, 0.4);
    u.drag(pot, pot + vec2(30.0, -3.0), 8);
    assert_eq!(layers(&u), 0, "a stroke came from under the pots");
    let before = u.app.studio.doc.coat.parts[0].fill.clone();
    u.drag(pot, outside, 12);
    u.wait(2);
    assert_eq!(layers(&u), 0);
    assert!(u.app.studio.doc.coat.parts[0].fill != before && u.app.pen.is_freehand(), "the paint is not taken");
}

#[test]
fn the_eyedropper_works_while_drawing() {
    for lines in [true, false] {
        let mut u = drawing_on(Document::new("t", "heater", Coat::plain("vert")));
        if lines {
            u.app.pen.start_lines();
            draw_line(&mut u, &[(0.4, 0.3), (0.6, 0.3)]);
        } else {
            u.app.pen.start_freehand();
        }
        for take in [false, true] {
            open_colour(&mut u);
            let to = u.find("Take a colour from the design");
            click_once(&mut u, to);
            assert!(crate::inks::is_probing(&u.ctx));
            if take {
                let to = at(&u, 0.5, 0.6);
                click_once(&mut u, to);
            } else {
                u.key(Key::Escape, Modifiers::NONE);
            }
            u.wait(3);
            assert!(!crate::inks::is_probing(&u.ctx));
            assert_eq!(u.app.pen.ink, take.then(|| "vert".into()));
            assert!(u.app.pen.is_on() && layers(&u) == 0 && u.app.pen.points_so_far() == if lines { 2 } else { 0 });
        }
    }
}

#[test]
fn escape_puts_the_eyedropper_away_and_not_the_selection() {
    let (doc, ids) = three();
    let mut u = User::new(doc);
    u.app.studio.select_layer(ids[0]);
    u.settle();
    let name = crate::inks::describe("or".into());
    let to = u.find(&name);
    u.click(to);
    u.settle();
    let to = u.find("Take a colour from the design");
    u.click(to);
    assert!(crate::inks::is_probing(&u.ctx));
    u.key(Key::Escape, Modifiers::NONE);
    u.wait(2);
    assert!(!crate::inks::is_probing(&u.ctx) && u.app.studio.is_selected(ids[0]));
}

#[test]
fn a_begun_line_is_kept_when_drawings_are_combined() {
    let (doc, ids) = three();
    let mut u = drawing_on(doc);
    u.app.studio.select_layer(ids[1]);
    u.app.pen.start_lines();
    draw_line(&mut u, &[(0.4, 0.2), (0.6, 0.2)]);
    let to = u.find("Join");
    click_once(&mut u, to);
    u.wait(2);
    assert_eq!((layers(&u), u.app.studio.is_selected(ids[0])), (3, true));
    let two = |l: &Layer| matches!(&l.kind, LayerKind::Drawing(d) if d.fill.is_none());
    assert_eq!(u.app.studio.coat().layers.iter().filter(|l| two(l)).count(), 1);
}

#[test]
fn enter_in_the_colours_does_not_go_into_arms() {
    let mut doc = Document::default();
    doc.coat.layers.push(Layer::inset("heater", Coat::plain("or")).at(0.5, 0.7, 0.3));
    doc.assign_ids();
    let id = doc.coat.layers[0].id;
    let mut u = drawing_on(doc);
    u.app.studio.select_layer(id);
    u.app.pen.start_lines();
    draw_line(&mut u, &[(0.4, 0.2), (0.6, 0.2)]);
    open_colour(&mut u);
    u.key(Key::Enter, Modifiers::NONE);
    u.wait(2);
    assert!(u.app.studio.path.is_empty() && u.app.pen.points_so_far() == 2);
}

/// Whatever else is begun, a line that is not finished yet becomes a drawing.
#[test]
fn a_begun_line_is_never_lost() {
    type Other = fn(&mut User);
    let others: [(&str, Other, usize); 7] = [
        ("another tool", |u| u.app.click_tool(Tool::Look), 1),
        ("the gallery", |u| u.app.click_tool(Tool::Start), 1),
        ("the pen again", |u| { let to = u.find("Pen"); u.click(to) }, 1),
        ("the brush", |u| { let to = u.find("Brush"); u.click(to) }, 1),
        ("a ready figure", |u| { let to = u.find("Ready figures"); u.click(to + vec2(0.0, 60.0)) }, 2),
        ("a small shield", |u| { let to = u.find("Shield"); u.click(to) }, 2),
        ("another design", |u| u.app.swap(Document::default(), None), 0),
    ];
    for (what, other, after) in others {
        let mut u = drawing_on(Document::default());
        u.app.pen.start_lines();
        draw_line(&mut u, &[(0.4, 0.3), (0.6, 0.3), (0.5, 0.6)]);
        assert_eq!((layers(&u), u.app.pen.points_so_far()), (0, 3));
        other(&mut u);
        u.wait(4);
        assert!(layers(&u) == after && !u.app.pen.is_drawing_lines(), "{what}: {} layers", layers(&u));
        if after != 1 {
            // What was done instead is a step of its own.
            u.app.studio.undo();
            assert_eq!(layers(&u), 1, "{what}");
        }
        assert_eq!(nodes(&last(&u)), (3, false), "{what}");
    }
}

#[test]
fn escape_closes_the_colours_and_not_the_line() {
    let mut u = drawing_on(Document::default());
    u.app.pen.start_lines();
    draw_line(&mut u, &[(0.4, 0.3), (0.6, 0.3)]);
    open_colour(&mut u);
    u.key(Key::Escape, Modifiers::NONE);
    u.wait(2);
    assert!(!egui::Popup::is_any_open(&u.ctx) && u.app.pen.points_so_far() == 2);
    // And one that was meant for the line can be taken back.
    u.key(Key::Escape, Modifiers::NONE);
    assert!(u.app.pen.is_drawing_lines() && u.app.pen.points_so_far() == 0);
    u.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    u.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    u.key(Key::Enter, Modifiers::NONE);
    assert_eq!(nodes(&last(&u)), (2, false));
}

#[test]
fn points_are_undone_and_done_again() {
    let (doc, _) = three();
    let mut u = drawing_on(doc);
    u.app.studio.add(Layer::charge("mullet", "or"));
    u.wait(2);
    let four = u.app.studio.doc.clone();
    u.app.pen.start_lines();
    // Without points the keys are for the design.
    u.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(layers(&u), 3);
    u.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert!(u.app.studio.doc == four && u.app.pen.is_drawing_lines());
    draw_line(&mut u, &[(0.3, 0.3), (0.6, 0.3), (0.6, 0.5), (0.4, 0.6)]);
    let so_far = |u: &mut User, modifiers: Modifiers| {
        u.key(Key::Z, modifiers);
        u.app.pen.points_so_far()
    };
    assert_eq!(so_far(&mut u, Modifiers::COMMAND), 3);
    assert_eq!(so_far(&mut u, Modifiers::COMMAND), 2);
    assert_eq!(so_far(&mut u, Modifiers::COMMAND | Modifiers::SHIFT), 3);
    assert_eq!(so_far(&mut u, Modifiers::COMMAND | Modifiers::SHIFT), 4);
    assert_eq!(so_far(&mut u, Modifiers::COMMAND | Modifiers::SHIFT), 4);
    u.key(Key::Backspace, Modifiers::NONE);
    assert!(u.app.pen.points_so_far() == 3 && u.app.studio.doc == four);
}

#[test]
fn a_double_click_ends_a_line_and_nothing_more() {
    // On a last point of its own, and on the first point, which closes the shape.
    for (to, closed) in [((0.5, 0.6), false), ((0.35, 0.3), true)] {
        let mut u = drawing_on(Document::default());
        u.app.pen.start_lines();
        draw_line(&mut u, &[(0.35, 0.3), (0.65, 0.3), (0.65, 0.5)]);
        draw_line(&mut u, &[to]);
        let to = at(&u, to.0, to.1);
        u.click(to);
        u.wait(3);
        assert_eq!(layers(&u), 1);
        assert_eq!(nodes(&last(&u)), (if closed { 3 } else { 4 }, closed));
        assert!(!u.app.pen.is_on() && u.app.studio.selected_layer().is_some(), "closed: {closed}");
        u.settle();
        // Later a double click opens the points as ever.
        let to = u.on_canvas(u.app.studio.selected_ids()[0]);
        click_once(&mut u, to);
        u.app.studio.select_many(vec![u.app.studio.coat().layers[0].id]);
        u.click(to);
        assert!(u.app.pen.is_editing());
    }
}

#[test]
fn two_points_make_a_line_that_shows() {
    let mut u = drawing_on(Document::default());
    u.app.pen.start_lines();
    draw_line(&mut u, &[(0.3, 0.3), (0.6, 0.5), (0.3, 0.3)]);
    u.wait(2);
    let d = last(&u);
    assert!(nodes(&d) == (2, false) && d.fill.is_none() && d.stroke.width > 0.0, "{d:?}");
}

#[test]
fn delete_is_for_the_selection_unless_a_point_is_chosen() {
    let (doc, ids) = three();
    let mut u = drawing_on(doc);
    for (id, key) in [(ids[0], Key::Delete), (ids[1], Key::Backspace)] {
        u.app.studio.select_layer(id);
        if key == Key::Delete { u.app.pen.start_freehand() } else { u.app.pen.edit(id) }
        u.wait(2);
        let before = layers(&u);
        u.key(key, Modifiers::NONE);
        assert_eq!(layers(&u), before - 1, "{key:?}");
    }
}

#[test]
fn a_drawing_keeps_its_place_as_a_charge() {
    let (doc, ids) = three();
    let mut u = drawing_on(doc);
    u.app.studio.select_layer(ids[1]);
    u.settle();
    let to = u.find("Also turn it into a charge here");
    u.click(to);
    let keep = format!("{}  Keep this drawing", icons::FLOPPY_DISK);
    // One that is locked is only kept for other designs.
    for locked in [true, false] {
        if let Some(l) = u.app.studio.selected_layer_mut() {
            l.locked = locked;
        }
        u.wait(2);
        let to = u.find(&keep);
        click_once(&mut u, to);
        u.wait(2);
        let l = &u.app.studio.coat().layers;
        assert_eq!(l.iter().map(|l| l.id).collect::<Vec<_>>(), ids);
        assert_eq!(matches!(l[1].kind, LayerKind::Drawing(_)), locked);
        assert!(!u.app.library.mine.is_empty());
    }
    assert!(u.app.studio.is_selected(ids[1]));
}

#[test]
fn locked_drawings_are_not_combined() {
    let (mut doc, ids) = three();
    doc.coat.layers[0].locked = true;
    let mut u = drawing_on(doc.clone());
    u.app.studio.select_layer(ids[1]);
    u.settle();
    let to = u.find("Join");
    u.click(to);
    u.wait(2);
    assert!(u.app.studio.doc == doc);
    u.app.studio.doc.coat.layers[0].locked = false;
    u.wait(2);
    click_once(&mut u, to);
    u.wait(2);
    assert_eq!(layers(&u), 2);
}

#[test]
fn unfilled_drawings_show_and_get_their_colour_back() {
    let (doc, ids) = three();
    let mut u = drawing_on(doc);
    u.app.studio.select_layer(ids[1]);
    u.settle();
    let of = |u: &User| match &u.app.studio.selected_layer().expect("the drawing").kind {
        LayerKind::Drawing(d) => d.clone(),
        k => panic!("{k:?}"),
    };
    let before = of(&u);
    let to = u.find("Filled");
    click_once(&mut u, to);
    let bare = of(&u);
    assert!(bare.fill.is_none() && bare.stroke.width > 0.0 && bare.stroke.ink == "gules".into(), "{bare:?}");
    click_once(&mut u, to);
    assert_eq!(of(&u).fill, before.fill);
    assert_eq!(of(&u).stroke.width, 0.0);
    // Without a memory of one, the fill is in the colour of the line.
    if let Some(LayerKind::Drawing(d)) = u.app.studio.selected_layer_mut().map(|l| &mut l.kind) {
        (d.fill, d.stroke) = (None, tabard_core::Stroke { ink: "azure".into(), width: 0.05 });
    }
    u.wait(2);
    click_once(&mut u, to);
    assert_eq!(of(&u).fill, Some(Fill::from("azure")));
}

#[test]
fn pictures_are_imported_one_after_another() {
    let mut u = User::new(Document::default());
    let ctx = u.ctx.clone();
    for name in ["one.svg", "two.svg", "three.svg"] {
        let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\"><path d=\"M0 0H9V{}H0z\"/></svg>", name.len());
        panels::import::open(&mut u.app, &ctx, name, svg.as_bytes());
    }
    for (left, add) in [(2, true), (1, false), (0, true)] {
        u.wait(4);
        assert!(u.app.panels.import.is_some() && u.app.panels.imports.len() == left);
        if add {
            let to = u.find("Add to the design");
            click_once(&mut u, to);
        } else {
            u.key(Key::Escape, Modifiers::NONE);
        }
    }
    u.wait(2);
    assert!(u.app.panels.import.is_none());
    let names: Vec<_> = u.app.studio.coat().layers.iter().map(|l| l.name.clone()).collect();
    assert_eq!(names, ["one", "three"]);
}
