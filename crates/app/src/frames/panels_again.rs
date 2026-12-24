//! More of what somebody does in the panels and in the windows over them.

use super::*;
use egui::accesskit::Role;
use tabard_core::{Division, Shape};

const NONE: Modifiers = Modifiers::NONE;
const EYEDROPPER: &str = "Take a colour from the design";
const PANEL: f32 = 400.0;
/// Nothing in a panel has to be scrolled to.
const TALL: Screen = Screen(vec2(1440.0, 3000.0), 1.0);

/// Role, name, number and place of everything a screen reader can tell about, from top to bottom.
fn all(u: &mut User) -> Vec<(Role, String, Option<f64>, Rect)> {
    u.ctx.enable_accesskit();
    u.frame();
    let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
    u.ctx.disable_accesskit();
    let mut out: Vec<_> = nodes.iter().filter_map(|(_, n)| {
        let b = n.bounds()?;
        let at = Rect::from_min_max(pos2(b.x0 as f32, b.y0 as f32), pos2(b.x1 as f32, b.y1 as f32));
        Some((n.role(), n.label().or(n.value()).unwrap_or_default().to_string(), n.numeric_value(), at))
    }).collect();
    out.sort_by(|a, b| (a.3.min.y, a.3.min.x).partial_cmp(&(b.3.min.y, b.3.min.x)).unwrap());
    out
}

fn is_shown(u: &mut User, name: &str) -> bool {
    all(u).iter().any(|f| f.1 == name)
}

fn plain() -> Document {
    Document::new("t", "heater", Coat::plain("azure"))
}

fn find_and_choose(u: &mut User, words: &str) {
    u.key(Key::K, Modifiers::COMMAND);
    u.wait(3);
    u.write(words);
    u.key(Key::Enter, NONE);
    u.settle();
}

/// A finger, which points at nothing before and after.
fn tap(u: &mut User, at: Pos2) {
    let touch = |phase| Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos: at, force: None };
    let press = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: NONE };
    u.events.extend([Event::PointerMoved(at), press(true), touch(egui::TouchPhase::Start)]);
    u.frame();
    u.events.extend([press(false), Event::PointerGone, touch(egui::TouchPhase::End)]);
    u.frame();
    u.settle();
}

fn open_star(u: &mut User) {
    let ctx = u.ctx.clone();
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><path d="M0 0H100V50H0Z" fill="#aa3322"/><path d="M0 50H100V100H0Z" fill="#224488"/></svg>"##;
    panels::import::open(&mut u.app, &ctx, "two.svg", svg);
    u.settle();
}

#[test]
fn colours_of_imported_artwork_are_chosen_in_its_window() {
    let mut u = User::new(plain());
    open_star(&mut u);
    let at = all(&mut u).into_iter().find(|f| f.1 == "Own").expect("a choice").3.center();
    u.click(at);
    u.settle();
    let at = all(&mut u).into_iter().find(|f| f.0 == Role::ColorWell && f.3.min.x > at.x && (f.3.center().y - at.y).abs() < 6.0).expect("its colour").3.center();
    u.click(at);
    u.settle();
    assert!(egui::Popup::is_any_open(&u.ctx) && is_shown(&mut u, icons::SLIDERS_HORIZONTAL));
    assert!(!is_shown(&mut u, EYEDROPPER), "the design cannot be clicked");
    u.key(Key::Escape, NONE);
    u.wait(3);
    assert!(!egui::Popup::is_any_open(&u.ctx) && u.app.panels.import.is_some(), "Escape closes only the picker");
    u.key(Key::Escape, NONE);
    u.wait(3);
    assert!(u.app.panels.import.is_none());
}

/// Whatever opens over the design ends the picking from it, and afterwards it is offered again.
#[test]
fn the_eyedropper_is_put_away_when_the_design_is_covered() {
    let cover: [(&str, fn(&mut User), fn(&mut User)); 3] = [
        ("import", open_star, |u| u.app.panels.import = None),
        ("export", |u| u.app.panels.export_open = true, |u| u.app.panels.export_open = false),
        ("credits", |u| u.app.panels.charges.credits_open = true, |u| u.app.panels.charges.credits_open = false),
    ];
    for (name, open, close) in cover {
        let mut u = User::new(plain());
        u.app.show_tool(Tool::Field);
        u.settle();
        for _ in 0..2 {
            let at = u.find("Azure (blue)");
            u.click(at);
            u.settle();
            let at = u.find(EYEDROPPER);
            u.click(at);
            u.wait(3);
            assert!(crate::inks::is_probing(&u.ctx));
            open(&mut u);
            u.wait(3);
            assert!(!crate::inks::is_probing(&u.ctx), "{name}");
            close(&mut u);
            u.settle();
        }
    }
}

#[test]
fn a_division_from_the_finder_has_its_colours() {
    let mut u = User::new(plain());
    find_and_choose(&mut u, "per pale");
    let coat = &u.app.studio.doc.coat;
    assert_eq!((coat.division.kind.as_str(), coat.parts.len()), ("per_pale", 2));
    assert!(coat.parts[0].fill != coat.parts[1].fill && u.app.tool == Tool::Field && u.app.tool_open);
    assert!(matches!(u.app.studio.selection, crate::studio::Selection::Part(0)));

    // Widths belong to the division they were made for.
    let striped = |kind: &str| {
        let mut d = Document::new("t", "heater", Coat::divided(kind, vec!["or".into(), "gules".into()]));
        d.coat.division = Division { weights: vec![1.0, 2.0], ..d.coat.division };
        d
    };
    for (kind, kept) in [("per_pale", vec![1.0, 2.0]), ("per_fess", vec![])] {
        let mut u = User::new(striped(kind));
        find_and_choose(&mut u, "per pale");
        assert_eq!(u.app.studio.doc.coat.division.kind, "per_pale");
        assert_eq!(u.app.studio.doc.coat.division.weights, kept, "{kind}");
    }
}

#[test]
fn the_same_invented_design_twice_is_one_step() {
    let mut u = User::at(USUAL, plain());
    u.app.show_tool(Tool::Generate);
    u.settle();
    let before = u.app.studio.doc.clone();
    let card = |u: &mut User, n: usize| {
        let cards: Vec<_> = all(u).into_iter().filter(|f| f.0 == Role::Button && f.3.max.x < PANEL && f.3.height() > 90.0).collect();
        cards[n].3.center()
    };
    for n in 0..2 {
        let at = card(&mut u, n);
        for _ in 0..3 {
            u.click(at);
            u.settle();
        }
        assert_ne!(u.app.studio.doc, before);
    }
    for _ in 0..2 {
        assert_ne!(u.app.studio.doc, before);
        u.key(Key::Z, Modifiers::COMMAND);
        u.wait(3);
    }
    assert_eq!(u.app.studio.doc, before);
}

#[test]
fn the_field_in_the_list_opens_its_panel() {
    let mut u = User::new(plain());
    u.app.show_tool(Tool::Field);
    u.app.click_tool(Tool::Field);
    u.settle();
    assert!(!u.app.tool_open);
    let at = all(&mut u).into_iter().find(|f| f.1.starts_with("Field: ")).expect("the field in the list").3.center();
    u.click(at);
    u.wait(3);
    assert!(u.app.tool_open && u.app.tool == Tool::Field);
}

#[test]
fn the_numbers_of_a_proportion_tell_what_is_drawn() {
    let mut u = User::at(USUAL, Document { shape: Shape::of("flag"), ..Default::default() });
    u.app.show_tool(Tool::Shape);
    u.settle();
    let fields = |u: &mut User| all(u).into_iter().filter(|f| f.0 == Role::SpinButton && f.3.max.x < PANEL).map(|f| (f.2.unwrap_or(0.0), f.3.center())).collect::<Vec<_>>();
    for (n, text) in [(1, "1"), (0, "10")] {
        let at = fields(&mut u)[n].1;
        u.click(at);
        u.key(Key::A, Modifiers::COMMAND);
        u.write(text);
    }
    u.key(Key::Enter, NONE);
    u.wait(3);
    assert_eq!(u.app.studio.doc.shape.ratio, 5.0);
    assert_eq!(fields(&mut u).iter().map(|f| f.0).collect::<Vec<_>>(), [5.0, 1.0]);

    // On the way from one number to the other the first one is not taken back.
    for (n, text) in [(0, "10"), (1, "4")] {
        let at = fields(&mut u)[n].1;
        u.click(at);
        u.key(Key::A, Modifiers::COMMAND);
        u.write(text);
    }
    u.key(Key::Enter, NONE);
    u.wait(3);
    assert_eq!(u.app.studio.doc.shape.ratio, 2.5);
    assert_eq!(fields(&mut u).iter().map(|f| f.0).collect::<Vec<_>>(), [10.0, 4.0]);
}

/// A design is gone for good, so a finger that only strays there does not remove it.
#[test]
fn designs_are_forgotten_with_two_taps() {
    let mut u = User::new(plain());
    u.app.recents.keep(&Document::new("One of mine", "heater", Coat::plain("gules")), None);
    u.app.show_tool(Tool::Start);
    u.settle();
    let at = all(&mut u).into_iter().find(|f| f.1.starts_with("Your designs") && f.0 != Role::Label).expect("a chip").3.center();
    tap(&mut u, at);
    let count = u.app.recents.list.len();
    let tile = all(&mut u).into_iter().find(|f| f.0 == Role::Button && f.3.height() > 90.0).expect("a design").3;
    let corner = tile.right_top() + vec2(-18.0, 18.0);
    tap(&mut u, corner);
    assert_eq!((u.app.recents.list.len(), u.app.tool), (count, Tool::Start));
    tap(&mut u, corner);
    assert_eq!((u.app.recents.list.len(), u.app.tool), (count - 1, Tool::Start));
}

/// Which picture is in a place, without the name of the place.
fn picture(u: &User, place: &str) -> String {
    let id = u.app.thumbs.shown(place).unwrap_or_else(|| panic!("nothing in {place:?}"));
    id.rsplit_once('#').unwrap().1.into()
}

#[test]
fn parts_inside_a_part_have_their_own_pictures() {
    let mut doc = Document::new("t", "heater", Coat::divided("quarterly", vec!["or".into(), "gules".into()]));
    let mut inner = Coat::divided("per_pale", vec!["azure".into(), "or".into()]);
    inner.parts[0].fill = tabard_core::Fill::pattern("ermine", "argent", "sable");
    doc.coat.parts[0].coat = Some(Box::new(inner));
    let mut u = User::new(doc);
    u.app.show_tool(Tool::Field);
    u.settle();
    u.app.studio.enter(tabard_core::CoatStep::Part(0));
    u.settle();
    assert_eq!(u.app.studio.path.len(), 1);
    assert_ne!(picture(&u, "part 0 []"), picture(&u, "part 0 [Part(0)]"));
}

#[test]
fn motto_and_slogan_show_their_own_scrolls() {
    use tabard_core::externals::Piece;
    let mut doc = plain();
    Piece::Motto.add(&mut doc);
    Piece::Slogan.add(&mut doc);
    doc.achievement.slogan.as_mut().unwrap().scroll = "gules".into();
    let kind = doc.achievement.motto.as_ref().unwrap().kind.clone();
    let mut u = User::at(TALL, doc);
    u.app.show_tool(Tool::Around);
    for piece in [Piece::Motto, Piece::Slogan] {
        u.app.panels.around.open = Some(piece);
        u.settle();
    }
    assert_ne!(picture(&u, &format!("piece:wideMotto:{kind}")), picture(&u, &format!("piece:wideSlogan:{kind}")));
}

#[test]
fn a_mantling_gets_its_colour_back_after_a_pattern() {
    use tabard_core::{externals::Piece, Fill};
    for ink in ["gules", "argent"] {
        let mut doc = plain();
        Piece::Mantling.add(&mut doc);
        doc.achievement.mantling.as_mut().unwrap().outer = ink.into();
        let mut u = User::at(TALL, doc);
        u.app.show_tool(Tool::Around);
        u.app.panels.around.open = Some(Piece::Mantling);
        u.settle();
        let outer = |u: &User| u.app.studio.doc.achievement.mantling.as_ref().unwrap().outer.clone();
        for (name, is_plain) in [("Use a fur or pattern", false), ("Back to a plain colour", true)] {
            // The lining has the same button further down.
            let at = all(&mut u).into_iter().find(|f| f.1 == name && f.3.max.x < PANEL).expect("its button").3.center();
            u.click(at);
            u.settle();
            assert_eq!(matches!(outer(&u), Fill::Solid { .. }), is_plain);
        }
        assert_eq!(outer(&u), ink.into());
    }
}

#[test]
fn a_sign_goes_into_the_text_that_is_selected() {
    let mut u = User::new(plain());
    for words in ["FIRST", "SECOND"] {
        u.app.studio.add(Layer::text(words, "or"));
    }
    let ids: Vec<_> = u.app.studio.doc.coat.layers.iter().map(|l| l.id).collect();
    u.app.studio.select_layer(ids[0]);
    u.app.show_tool(Tool::Marks);
    u.settle();
    let field = |u: &mut User| all(u).into_iter().find(|f| f.0 == Role::MultilineTextInput && f.3.max.x < PANEL).expect("a field for words").3;
    let at = field(&mut u).left_top() + vec2(6.0, 10.0);
    u.click(at);
    u.key(Key::Home, NONE);
    u.key(Key::ArrowRight, NONE);
    let add_sign = |u: &mut User| {
        let at = all(u).into_iter().find(|f| f.1.contains("Signs")).expect("a button").3;
        u.click(at.center());
        u.settle();
        // The first sign is right below the button.
        u.click(at.left_bottom() + vec2(30.0, 30.0));
        u.settle();
        u.key(Key::Escape, NONE);
        u.wait(3);
    };
    let words = |u: &User, n: usize| match &u.app.studio.doc.coat.layers[n].kind {
        LayerKind::Text(t) => t.text.clone(),
        _ => unreachable!(),
    };
    add_sign(&mut u);
    let first = words(&u, 0);
    assert!(first.starts_with('F') && first.ends_with("IRST") && first.chars().count() == 6, "{first}");
    u.app.studio.select_layer(ids[1]);
    u.settle();
    add_sign(&mut u);
    let second = words(&u, 1);
    assert!(second.starts_with("SECOND") && second.chars().count() == 7, "{second}");
}

#[test]
fn the_closer_look_says_what_a_click_does() {
    let mut u = User::new(Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("mullet", "or"))));
    let id = u.app.studio.doc.coat.layers[0].id;
    u.app.studio.select_layer(id);
    u.app.show_tool(Tool::Charges);
    u.settle();
    let at = u.find("Lions");
    u.click(at);
    u.settle();
    for (mode, starts) in [("Add another", "Click to add"), ("Replace selected", "Click to put it in place of the selected charge")] {
        let at = u.find(mode);
        u.click(at);
        u.settle();
        let tile = all(&mut u).into_iter().rfind(|f| f.0 == Role::Button && f.3.max.x < PANEL && f.3.max.y < 780.0 && f.3.height() > 60.0).expect("a charge").3.center();
        u.go(tile);
        u.wait(40);
        assert!(all(&mut u).iter().any(|f| f.1.starts_with(starts)), "{mode}");
        u.go(pos2(700.0, 5.0));
        u.wait(3);
    }
}
