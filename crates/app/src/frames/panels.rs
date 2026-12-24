//! Somebody who uses the panels: what is pressed, dragged or typed in stays where it is and works to
//! the end.

use super::*;
use egui::accesskit::Role;
use tabard_core::{shapes, Division, Fill, Ink, Shape};

const TALL: Screen = Screen(vec2(1440.0, 2600.0), 1.0);
/// What is left of this is the panel, what is right of the other the inspector.
const PANEL: f32 = 400.0;
const SIDE: f32 = 1000.0;

struct Found {
    role: Role,
    name: String,
    on: bool,
    at: Rect,
}

/// Everything a screen reader can tell about, from top to bottom.
fn all(u: &mut User) -> Vec<Found> {
    u.ctx.enable_accesskit();
    u.frame();
    let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
    u.ctx.disable_accesskit();
    let mut out: Vec<Found> = nodes.iter().filter_map(|(_, n)| {
        let b = n.bounds()?;
        let at = Rect::from_min_max(pos2(b.x0 as f32, b.y0 as f32), pos2(b.x1 as f32, b.y1 as f32));
        let name = n.label().or(n.value()).unwrap_or_default().to_string();
        Some(Found { role: n.role(), name, on: n.is_selected() == Some(true) || n.toggled() == Some(egui::accesskit::Toggled::True), at })
    }).collect();
    out.sort_by(|a, b| (a.at.min.y, a.at.min.x).partial_cmp(&(b.at.min.y, b.at.min.x)).unwrap());
    out
}

fn in_panel(u: &mut User, name: &str) -> Pos2 {
    let all = all(u);
    let hit = all.iter().find(|f| f.name.contains(name) && f.at.max.x < PANEL && !matches!(f.role, Role::Label));
    hit.unwrap_or_else(|| panic!("no {name:?} among {:?}", all.iter().map(|f| &f.name).collect::<Vec<_>>())).at.center()
}

fn with(tool: Tool, screen: Screen, doc: Document) -> User {
    let mut u = User::at(screen, doc);
    u.app.show_tool(tool);
    u.settle();
    u
}

fn numbers(u: &mut User) -> Vec<Pos2> {
    all(u).iter().filter(|f| f.role == Role::SpinButton && f.at.max.x < PANEL).map(|f| f.at.center()).collect()
}

fn type_over(u: &mut User, at: Pos2, text: &str) {
    u.click(at);
    u.key(Key::A, Modifiers::COMMAND);
    u.write(text);
}

#[test]
fn proportions_are_dragged_and_typed() {
    let mut u = with(Tool::Shape, TALL, Document { shape: Shape::of("flag"), ..Default::default() });
    u.app.studio.doc.shape.ratio = 1.5;
    u.settle();
    let at = numbers(&mut u);
    assert_eq!(at.len(), 2);
    u.go(at[0]);
    u.frame();
    u.button(true);
    u.frame();
    let mut last = 1.5;
    for i in 1..=20 {
        u.go(at[0] + vec2(i as f32 * 3.0, 0.0));
        u.frame();
        let now = u.app.studio.doc.shape.ratio;
        assert!(now >= last && now < last + 0.4, "{last} to {now} at {i}");
        last = now;
    }
    u.button(false);
    u.wait(2);
    assert!((last - 3.0).abs() < 0.2, "{last}");
    for (first, second) in [(0, 1), (1, 0)] {
        type_over(&mut u, at[first], if first == 0 { "16" } else { "9" });
        u.key(Key::Tab, if first == 0 { Modifiers::NONE } else { Modifiers::SHIFT });
        u.wait(2);
        u.write(if second == 0 { "16" } else { "9" });
        u.key(Key::Enter, Modifiers::NONE);
        u.wait(2);
        assert!((u.app.studio.doc.shape.ratio - 16.0 / 9.0).abs() < 1e-9, "{}", u.app.studio.doc.shape.ratio);
        u.app.studio.doc.shape.ratio = 1.5;
        u.settle();
    }
}

#[test]
fn colours_are_mixed_and_typed_in_one_go() {
    let field = |u: &User| u.app.studio.doc.coat.parts[0].fill.main_ink();
    for selected in [false, true] {
        let mut u = with(Tool::Field, USUAL, Document::new("t", "heater", Coat::plain("azure")));
        if selected {
            u.app.studio.selection = crate::studio::Selection::Part(0);
            u.settle();
        }
        let at = u.find("Azure (blue)");
        u.click(at);
        u.settle();
        // From now on red is a recent colour, and not to be offered twice as long as it is in use.
        let at = u.find("Gules");
        u.click(at);
        let at = u.find(icons::SLIDERS_HORIZONTAL);
        u.click(at);
        u.settle();
        let mixer = u.find(icons::SLIDERS_HORIZONTAL);
        u.go(mixer + vec2(-60.0, 60.0));
        u.frame();
        u.button(true);
        u.frame();
        let mut last = field(&u);
        for i in 1..=12 {
            u.go(mixer + vec2(-60.0 + i as f32 * 8.0, 60.0 + i as f32 * 4.0));
            u.frame();
            assert!(i < 3 || field(&u) != last, "stuck at {i}");
            last = field(&u);
        }
        u.button(false);
        u.settle();
        assert_eq!(u.find(icons::SLIDERS_HORIZONTAL), mixer, "the mixer moved");
        type_over(&mut u, mixer + vec2(-70.0, 0.0), "#962d1f");
        assert_eq!(field(&u).id(), "#962d1f");
        assert_eq!(u.find(icons::SLIDERS_HORIZONTAL), mixer, "the mixer moved");
    }
}

#[test]
fn a_ring_of_runes_grows_over_the_edge_and_back() {
    for screen in [TALL, USUAL] {
        let ring = Layer::text("Raised in memory of Harald", "or").at(0.5, 0.5, 0.08).txt(|t| (t.path, t.font, t.bend) = ("circle_full".into(), "futhark".into(), 0.3));
        let mut u = with(Tool::Marks, screen, Document::new("t", "heater", Coat::plain("azure").with(ring)));
        let id = u.app.studio.doc.coat.layers[0].id;
        u.app.studio.select_layer(id);
        u.settle();
        let radius = |u: &User| match &u.app.studio.doc.coat.layers[0].kind {
            LayerKind::Text(t) => t.bend,
            k => panic!("{k:?}"),
        };
        let slider = |u: &mut User| all(u).into_iter().find(|f| f.role == Role::Slider && f.name == "Radius").expect("a slider").at;
        let noted = |u: &mut User| all(u).iter().any(|f| f.name == "Make it fit");
        assert!(!noted(&mut u));
        for out in [true, false] {
            let r = slider(&mut u);
            let spot = |f: f32| pos2(r.min.x + r.width() * if out { f } else { 1.0 - f }, r.center().y);
            u.go(spot(0.3));
            u.frame();
            u.button(true);
            u.frame();
            for i in 1..=24 {
                let last = radius(&u);
                u.go(spot(0.3 + 0.65 * i as f32 / 24.0));
                u.frame();
                assert!(if out { radius(&u) > last } else { radius(&u) < last }, "out: {out}, lets go at {i}, {last}");
                std::thread::sleep(Duration::from_millis(4));
            }
            u.button(false);
            u.settle();
            assert_eq!(noted(&mut u), out);
        }
    }
}

/// Clicking a tile, or adding a charge, leaves what is under the pointer there.
#[test]
fn tiles_stay_under_the_pointer() {
    let mut u = with(Tool::Shape, USUAL, Document::default());
    let name = shapes::ALL.iter().find(|i| i.id == "flag").unwrap().name;
    let tile = |u: &mut User| all(u).into_iter().find(|f| f.name == name && f.role == Role::Button && f.at.max.x < PANEL).map(|f| f.at.center());
    u.go(pos2(250.0, 600.0));
    for _ in 0..60 {
        if tile(&mut u).is_some_and(|p| p.y < 600.0) {
            break;
        }
        u.scroll(-60.0);
    }
    u.settle();
    let at = tile(&mut u).expect("a flag");
    u.click(at);
    u.settle();
    assert_eq!(u.app.studio.doc.shape.kind, "flag");
    let now = tile(&mut u).expect("a flag");
    assert!(now.distance(at) < 2.0, "{at} to {now}");
}

#[test]
fn a_second_click_adds_the_same_charge() {
    let mut u = User::new(Document::new("t", "heater", Coat::plain("azure")));
    u.app.library.recent = ["lion_rampant", "mullet", "crescent", "rose"].map(String::from).to_vec();
    u.app.show_tool(Tool::Charges);
    u.settle();
    let added = |u: &User| u.app.studio.doc.coat.layers.iter().map(|l| if let LayerKind::Charges(g) = &l.kind { g.charge.clone() } else { String::new() }).collect::<Vec<_>>();
    let name = &tabard_core::charges::get("crescent").unwrap().name;
    let at = in_panel(&mut u, name);
    for _ in 0..2 {
        u.click(at);
        u.settle();
    }
    assert_eq!(added(&u), ["crescent", "crescent"]);
    // The order is up to date once one comes back.
    u.app.show_tool(Tool::Field);
    u.wait(3);
    u.app.show_tool(Tool::Charges);
    u.settle();
    assert!(in_panel(&mut u, name).x < at.x - 20.0);

    u.app.studio.open(Document::new("t", "heater", Coat::plain("azure")));
    u.settle();
    let at = in_panel(&mut u, "Birds");
    u.click(at);
    u.settle();
    let at = pos2(140.0, 600.0);
    for _ in 0..2 {
        u.click(at);
        u.settle();
    }
    let added = added(&u);
    assert!(added.len() == 2 && added[0] == added[1], "{added:?}");
}

#[test]
fn stripes_keep_their_widths_while_a_number_is_typed() {
    let mut doc = Document::new("t", "heater", Coat::divided("barry", vec!["or".into(), "gules".into()]));
    let wide = vec![1.0, 2.0, 3.0, 1.0, 1.0, 2.0, 1.0, 1.0];
    doc.coat.division = Division { count: 8, weights: wide.clone(), ..doc.coat.division };
    let mut u = with(Tool::Field, TALL, doc);
    let at = numbers(&mut u)[0];
    type_over(&mut u, at, "12");
    let d = u.app.studio.doc.coat.division.clone();
    assert_eq!((d.count, &d.weights[..8]), (12, &wide[..]));
    assert_eq!(d.weights[8..], [1.5; 4]);
    u.key(Key::Enter, Modifiers::NONE);
    u.settle();
    // Nothing below the number leaves its place for a frame.
    let fewer = in_panel(&mut u, "One fewer");
    let tile = in_panel(&mut u, "Per fess");
    u.click(fewer);
    assert_eq!(u.app.studio.doc.coat.division.count, 11);
    u.ctx.enable_accesskit();
    let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
    u.ctx.disable_accesskit();
    let there = nodes.iter().any(|(_, n)| n.label().is_some_and(|l| l.contains("Per fess")) && n.bounds().is_some_and(|b| ((b.y0 + b.y1) as f32 / 2.0 - tile.y).abs() < 1.0));
    assert!(there);
}

#[test]
fn tiles_follow_every_colour() {
    let mut u = with(Tool::Field, TALL, Document::new("t", "heater", Coat::divided("per_pale", vec!["azure".into(), "or".into()])));
    let shown = |u: &User, place: &str| u.app.thumbs.shown(place).cloned().unwrap_or_else(|| panic!("no picture of {place}"));
    let before = shown(&u, "division:per_fess");
    u.app.studio.doc.coat.parts[1].fill = "vert".into();
    u.settle();
    assert_ne!(shown(&u, "division:per_fess"), before);

    u.app.studio.open(Document::new("t", "heater", Coat::plain(Fill::pattern("ermine", "azure", "or"))));
    u.settle();
    let at = all(&mut u).into_iter().find(|f| f.role == Role::ComboBox && f.at.max.x < PANEL).expect("the pattern").at.center();
    u.click(at);
    u.settle();
    let ermine = shown(&u, "Pattern:ermine");
    let some = tabard_core::patterns::ALL.iter().find(|i| !matches!(i.group, "Ermines" | "Vairs")).expect("a pattern of any colours");
    u.write(some.name);
    u.settle();
    let kind = format!("Pattern:{}", some.id);
    let before = shown(&u, &kind);
    u.app.studio.doc.coat.parts[0].fill = Fill::pattern("ermine", "azure", "gules");
    u.settle();
    assert_ne!(shown(&u, &kind), before, "{kind}");
    assert_eq!(shown(&u, "Pattern:ermine"), ermine);
}

/// A swatch for the colour of a charge is there whenever it has one to choose.
#[test]
fn charges_can_be_coloured() {
    let swatches = |u: &mut User| all(u).iter().filter(|f| f.role == Role::ColorWell && f.at.min.x > SIDE && f.at.min.y < 2400.0).count();
    let mut u = with(Tool::Shape, TALL, Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("oak", "or").grp(|g| g.proper = true))));
    let id = u.app.studio.doc.coat.layers[0].id;
    u.app.studio.select_layer(id);
    u.settle();
    let none = swatches(&mut u);
    let bare = tabard_core::charges::all().iter().find(|c| !c.proper).expect("one without natural colours");
    crate::library::replace_charge(&mut u.app, &bare.id);
    u.settle();
    assert!(swatches(&mut u) > none);
    // From a file made before that.
    if let LayerKind::Charges(g) = &mut u.app.studio.doc.coat.layers[0].kind {
        assert!(!g.proper);
        g.proper = true;
    }
    u.settle();
    assert!(swatches(&mut u) > none);

    // Artwork with colours of its own says so, and can be made to take others.
    let art = CustomArt { name: "Logo".into(), body: "<path fill=\"#aa3322\" d=\"M0 0L100 0L100 100Z\"/>".into(), bbox: (0.0, 0.0, 100.0, 100.0), tintable: false, ..Default::default() };
    let mut doc = Document::new("t", "heater", Coat::plain("azure").with(Layer { name: "Logo".into(), ..Layer::charge("custom:art1", "or") }));
    doc.assets.insert("art1".into(), art);
    u.app.studio.open(doc);
    let id = u.app.studio.doc.coat.layers[0].id;
    u.app.studio.select_layer(id);
    u.settle();
    assert_eq!(swatches(&mut u), none);
    let at = u.find("Keep its own colours");
    u.click(at);
    u.settle();
    assert!(u.app.studio.doc.assets["art1"].tintable && swatches(&mut u) > none);
    // Replaced from the inspector, it is not called after the artwork any more.
    let at = all(&mut u).into_iter().find(|f| f.role == Role::ComboBox && f.at.min.x > SIDE && f.name == "Logo").expect("its picture").at.center();
    u.click(at);
    u.settle();
    let at = all(&mut u).into_iter().find(|f| f.role == Role::Button && f.at.width() > 80.0 && (84.0..110.0).contains(&f.at.height())).expect("a charge").at.center();
    u.click(at);
    u.settle();
    let l = &u.app.studio.doc.coat.layers[0];
    assert!(l.name.is_empty() && matches!(&l.kind, LayerKind::Charges(g) if !g.charge.starts_with("custom:")), "{l:?}");
}

#[test]
fn layouts_offer_what_they_use() {
    let mut u = with(Tool::Shape, TALL, Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("mullet", "or").grp(|g| g.arrangement = tabard_core::Arrangement::of("corners", 20)))));
    let id = u.app.studio.doc.coat.layers[0].id;
    u.app.studio.select_layer(id);
    u.settle();
    let centring = |u: &mut User| all(u).iter().any(|f| f.name == "Centre from side to side");
    assert!(!centring(&mut u));
    // The last one: a star has a number of points as well.
    let at = all(&mut u).into_iter().rfind(|f| f.name == "One fewer").expect("a button").at.center();
    u.click(at);
    u.settle();
    let mut count = 0;
    if let LayerKind::Charges(g) = &mut u.app.studio.doc.coat.layers[0].kind {
        count = g.arrangement.count;
        g.arrangement.kind = "rows".into();
    }
    assert_eq!(count, 4);
    u.settle();
    assert!(centring(&mut u));
}

/// The picker judges a colour against what is right beneath it.
#[test]
fn a_star_on_a_band_is_judged_against_the_band() {
    let star = Layer::charge("mullet", "or").at(0.5, 0.45, 0.12);
    let mut u = with(Tool::Shape, TALL, Document::new("t", "heater", Coat::plain("or").with(Layer::ordinary("fess", "gules")).with(star)));
    let id = u.app.studio.doc.coat.layers[1].id;
    u.app.studio.select_layer(id);
    u.settle();
    let at = all(&mut u).into_iter().find(|f| f.role == Role::ColorWell && f.at.min.x > SIDE && f.name == "Or (gold)").expect("its colour").at.center();
    u.click(at);
    u.settle();
    assert!(all(&mut u).iter().any(|f| f.name == "Stands out well on Gules (red)."));
    if let LayerKind::Charges(g) = &mut u.app.studio.doc.coat.layers[1].kind {
        g.fill = Ink::from("gules").into();
    }
    u.settle();
    assert!(all(&mut u).iter().any(|f| f.name.starts_with("The same as the Gules (red) beneath it")));
}

#[test]
fn panels_come_up_when_asked_for() {
    let mut u = with(Tool::Blazon, USUAL, Document::new("t", "heater", Coat::plain("azure")));
    u.app.click_tool(Tool::Blazon);
    u.settle();
    assert!(!u.app.tool_open);
    let at = u.find("Open the blazon");
    u.click(at);
    u.settle();
    assert!(u.app.tool_open && u.app.tool == Tool::Blazon);

    u.app.show_tool(Tool::Generate);
    u.settle();
    for name in ["Vary my design", "Kept designs", "Only colours"] {
        let at = in_panel(&mut u, name);
        u.click(at);
        u.wait(4);
    }
    let seen: Vec<_> = all(&mut u).into_iter().filter(|f| f.on).map(|f| (f.role, f.name)).collect();
    assert!(seen.iter().any(|f| f.1 == "Results"), "{seen:?}");
    assert!(all(&mut u).iter().any(|f| f.role == Role::Tab && f.name == "Results" && f.on));
}

#[test]
fn the_gallery_is_never_an_empty_page() {
    let mut u = with(Tool::Start, USUAL, Document::new("t", "heater", Coat::plain("azure")));
    u.app.recents.add(&Document::new("One of mine", "heater", Coat::plain("gules")), "One of mine".into());
    u.settle();
    let at = all(&mut u).into_iter().find(|f| f.name.starts_with("Your designs") && f.role != Role::Label).expect("a chip").at.center();
    u.click(at);
    u.settle();
    for _ in 0..u.app.recents.list.len() {
        // The cross in the corner of the first one.
        let first = all(&mut u).into_iter().find(|f| f.role == Role::Button && f.at.height() > 90.0).expect("a design").at;
        u.click(first.right_top() + vec2(-18.0, 18.0));
        u.settle();
    }
    assert!(u.app.recents.list.is_empty());
    assert!(all(&mut u).iter().any(|f| f.name == "Everything" && f.on));
}
