//! Words that are drawn again, and pictures that are finished late.

use super::*;
use crate::platform::file_name;
use tabard_core::{Figurine, Motto, Supporters, TextItem};

/// Draws the design anew from its own words, with another colour for its field.
fn draw_again(u: &mut User) {
    u.app.show_tool(Tool::Blazon);
    u.wait(3);
    for label in ["Change these words below", "Draw it"] {
        if label == "Draw it" {
            u.app.panels.blazon.editor.set_field("Vert");
        }
        // The words are read after a moment.
        u.wait(60);
        let at = u.find(label);
        u.click(at);
        u.wait(3);
    }
}

#[test]
fn drawing_the_same_words_again_loses_nothing() {
    let verse = "one line after another ".repeat(8) + "\nand the last";
    let mut doc = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("custom:art1", "or").at(0.5, 0.4, 0.4)));
    doc.coat.layers.push(Layer::new(LayerKind::Text(TextItem { text: verse.clone(), ..Default::default() })));
    let art = CustomArt { name: "Dragon".into(), body: "<path d=\"M0 0H9V9H0Z\"/>".into(), bbox: (0.0, 0.0, 9.0, 9.0), tintable: true, ..Default::default() };
    doc.assets.insert("art1".into(), art);
    doc.achievement.motto = Some(Motto { text: verse.clone(), ..Default::default() });
    doc.achievement.supporters = Some(Supporters { dexter: Some(Figurine::default()), sinister: None });
    let mut u = User::new(doc.clone());
    draw_again(&mut u);
    let d = &u.app.studio.doc;
    assert_eq!(d.coat.parts[0].fill, "vert".into());
    let kinds: Vec<&LayerKind> = d.coat.layers.iter().map(|l| &l.kind).collect();
    assert!(kinds.iter().any(|k| matches!(k, LayerKind::Charges(g) if g.charge == "custom:art1")), "{kinds:?}");
    assert!(kinds.iter().any(|k| matches!(k, LayerKind::Text(t) if t.text == verse)), "{kinds:?}");
    assert_eq!(kinds.len(), 2);
    assert_eq!(d.achievement.motto, doc.achievement.motto);
    let s = d.achievement.supporters.as_ref().unwrap();
    assert!(s.dexter.is_some() && s.sinister.is_none());
}

/// Words that were read for one design do not put its artwork into the next.
#[test]
fn artwork_is_looked_up_in_the_design_that_is_open() {
    let mut doc = Document::new("t", "heater", Coat::plain("azure"));
    doc.assets.insert("art1".into(), CustomArt { name: "Dragon".into(), body: "<path d=\"M0 0H9V9H0Z\"/>".into(), bbox: (0.0, 0.0, 9.0, 9.0), ..Default::default() });
    let mut u = User::new(doc);
    u.app.show_tool(Tool::Blazon);
    u.app.panels.blazon.editor.set("Or, a charge “Dragon”".into());
    u.wait(60);
    u.app.swap(Document::new("other", "heater", Coat::plain("azure")), None);
    u.app.show_tool(Tool::Blazon);
    u.wait(60);
    let at = u.find("Draw it");
    u.click(at);
    u.wait(3);
    assert!(u.app.studio.doc.coat.layers.is_empty(), "{:?}", u.app.studio.doc.coat);
    assert_eq!(u.app.studio.doc.coat.parts[0].fill, "or".into());
}

#[test]
fn the_colour_of_the_cloth_can_be_chosen_where_there_is_one() {
    // Each colour starts as "Automatic"; the other one is that of the sky or wall.
    for (shape, scene, colours) in [("pennant", "Hanging banner", 2), ("streamer", "Flag on a pole", 2), ("flag", "Hanging banner", 1), ("flag", "Flag on a pole", 1)] {
        let mut u = User::new(Document::new("t", shape, Coat::plain("azure")));
        u.app.in_use.open = true;
        u.settle();
        let at = u.find(scene);
        u.click(at);
        u.settle();
        assert_eq!(u.count("Automatic"), colours, "{shape}, {scene}");
    }
}

#[test]
fn a_film_keeps_the_name_of_its_design() {
    let mut u = User::new(Document::flag("First", 1.5, Coat::plain("azure")));
    u.app.in_use.open = true;
    u.wait(3);
    let at = u.find("In the wind");
    u.click(at);
    u.wait(3);
    let at = u.find(&format!("{}  Record GIF…", icons::FILM_STRIP));
    u.click(at);
    u.app.studio.doc.name = "Second".into();
    let (name, _) = u.app.in_use.wind.recording.take().expect("is being made");
    assert_eq!(name, file_name("First", "gif"));
}

impl User {
    /// How many things a screen reader would call `label`.
    fn count(&mut self, label: &str) -> usize {
        self.ctx.enable_accesskit();
        self.frame();
        let nodes = self.frame().map(|t| t.nodes).unwrap_or_default();
        self.ctx.disable_accesskit();
        nodes.iter().filter(|(_, n)| n.label() == Some(label)).count()
    }
}
