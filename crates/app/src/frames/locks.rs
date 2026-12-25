//! What cannot be seen cannot be changed: colours in styles that do not show them.

use super::*;
use egui::accesskit::{Action as Act, Role};

fn styled(kind: &str, mut doc: Document) -> Document {
    doc.style.kind = kind.into();
    doc
}

/// Names of what can be pressed and has to do with choosing colours.
fn ways_to_colour(u: &mut User) -> Vec<String> {
    const OTHERS: [&str; 8] = ["Rotate", "Swap", "Each piece by itself", "Natural colours", "Background: Colour", "Background: Gradient", "Automatic", "Use the colours of the arms"];
    u.ctx.enable_accesskit();
    u.frame();
    let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
    u.ctx.disable_accesskit();
    let open = nodes.iter().filter(|(_, n)| n.supports_action(Act::Click) && !n.is_disabled());
    open.filter(|(_, n)| {
        let name = n.label().unwrap_or_default();
        n.role() == Role::ColorWell || OTHERS.iter().any(|o| name.contains(o))
    })
    .map(|(_, n)| format!("{:?} {:?}", n.role(), n.label()))
    .collect()
}

#[test]
fn styles_without_colours_offer_none() {
    for kind in ["flat", "line_drawing", "engraving", "gold"] {
        let mut found = vec![];
        for (what, doc, layer) in selections() {
            let mut u = User::at(Screen(vec2(1440.0, 3600.0), 1.0), styled(kind, doc));
            u.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("open all"), true));
            if let Some(i) = layer {
                let id = u.app.studio.doc.coat.layers[i].id;
                u.app.studio.select_layer(id);
            }
            for tool in [Tool::Look, Tool::Field, Tool::Marks, Tool::Draw, Tool::Around] {
                u.app.show_tool(tool);
                u.app.tool_open = true;
                u.wait(4);
                found.extend(ways_to_colour(&mut u).into_iter().map(|w| format!("{tool:?} with {what}: {w}")));
            }
        }
        if kind == "flat" {
            assert!(found.len() > 100, "they are not found: {found:?}");
        } else {
            // The colour of the lines shows wherever it can be chosen at all.
            found.retain(|w| !(w.starts_with("Look") && !tabard_core::style::has_own_lines(kind) && w.contains("Automatic")));
            assert!(found.is_empty(), "{kind}:\n{}", found.join("\n"));
        }
    }
}

#[test]
fn a_style_that_colours_only_the_field_lets_only_that_be_coloured() {
    let doc = Document::new("t", "square", Coat::plain("azure").with(Layer::charge("roundel", "or").at(0.5, 0.5, 0.4)));
    let mut u = User::new(styled("banknote", doc));
    let id = u.app.studio.doc.coat.layers[0].id;
    let pot = u.find("Gules (red)");
    let on = u.on_canvas(id);
    u.app.studio.select_layer(id);
    u.wait(3);
    u.click(pot);
    u.wait(2);
    let fills = |u: &User| {
        let LayerKind::Charges(g) = &u.app.studio.doc.coat.layers[0].kind else { panic!() };
        (u.app.studio.doc.coat.parts[0].fill.main_ink(), g.fill.main_ink())
    };
    assert_eq!(fills(&u), ("azure".into(), "or".into()));
    // Paint let go over the charge goes to the field behind it.
    u.drag(pot, on, 10);
    u.wait(2);
    assert_eq!(fills(&u), ("gules".into(), "or".into()));
}

#[test]
fn colours_come_back_with_another_style() {
    let mut u = User::new(styled("gold", template("grand_ashcombe")));
    // That of the lines shows even here.
    let mut found = ways_to_colour(&mut u);
    found.retain(|w| !w.contains("Automatic"));
    assert!(found.is_empty(), "{found:?}");
    u.app.studio.doc.style.kind = "flat".into();
    u.settle();
    assert!(ways_to_colour(&mut u).len() > 1);
}

#[test]
fn what_is_hidden_is_not_changed() {
    let doc = Document::new("t", "square", Coat::plain("azure").with(Layer::charge("lion_rampant", "or").at(0.5, 0.5, 0.4)));
    let mut u = User::new(doc);
    u.app.studio.select_layer(u.app.studio.doc.coat.layers[0].id);
    u.settle();
    assert!(!ways_to_colour(&mut u).is_empty());
    u.app.studio.doc.coat.layers[0].visible = false;
    u.settle();
    let left = ways_to_colour(&mut u);
    // The pots of paint can still be dragged elsewhere.
    assert!(!left.iter().any(|w| w.contains("Natural")), "{left:?}");
    let before = u.app.studio.doc.clone();
    let pot = u.find("Gules (red)");
    u.click(pot);
    u.app.studio.nudge(0.1, 0.0);
    u.wait(2);
    assert!(u.app.studio.doc == before);
    assert!(!commands::enabled(&u.app, Action::Forward), "there is nothing in front of it");
}
