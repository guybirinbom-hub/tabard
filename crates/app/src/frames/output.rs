//! What covers the canvas: "See it in use", the export dialog, the designs and the contact sheet.

use super::*;
use crate::styles;

const NONE: Modifiers = Modifiers::NONE;

fn run(u: &mut User, action: Action) {
    let ctx = u.ctx.clone();
    commands::run(&mut u.app, &ctx, action);
    u.wait(3);
}

fn find_and_choose(u: &mut User, words: &str) {
    u.key(Key::K, Modifiers::COMMAND);
    u.wait(3);
    u.write(words);
    u.key(Key::Enter, NONE);
    u.wait(3);
}

fn open_sheet(u: &mut User) {
    u.app.styles.open();
    u.settle();
    let at = u.find(&format!("{}  Contact sheet", icons::GRID_NINE));
    u.click(at);
    u.wait(3);
    assert!(u.app.styles.sheet_open());
}

/// Whatever is chosen in the finder is seen at once, also from the places that hide the canvas.
#[test]
fn the_finder_brings_the_canvas_into_view() {
    for cover in ["designs", "in use", "export", "sheet"] {
        for words in ["lion rampant", "arms of england", "engraving", "knight", "swiss shield"] {
            let mut u = User::new(Document::default());
            match cover {
                "designs" => u.app.show_tool(Tool::Start),
                "in use" => u.app.in_use.open = true,
                "export" => u.app.panels.export_open = true,
                _ => open_sheet(&mut u),
            }
            u.wait(3);
            let before = u.app.studio.doc.clone();
            find_and_choose(&mut u, words);
            assert_ne!(u.app.studio.doc, before, "{words:?} from {cover}");
            assert!(!u.app.is_covered() && !u.app.styles.sheet_open(), "{words:?} from {cover} is not seen");
        }
    }
}

/// "New" shows the designs from anywhere, and keys for tools do nothing where no tool is to be seen.
#[test]
fn new_and_the_tool_keys_do_not_work_unseen() {
    let mut u = User::new(Document::default());
    u.app.in_use.open = true;
    u.wait(3);
    u.key(Key::Num3, Modifiers::ALT);
    u.wait(3);
    assert!(u.app.in_use.open && u.app.tool == Tool::Look);
    run(&mut u, Action::New);
    assert!(!u.app.in_use.open && u.app.tool == Tool::Start);
    u.key(Key::Num3, Modifiers::ALT);
    u.wait(3);
    assert!(u.app.tool != Tool::Start, "this leaves the designs");
    let tool = u.app.tool;
    u.app.panels.export_open = true;
    u.wait(3);
    run(&mut u, Action::New);
    assert!(!u.app.panels.export_open && u.app.tool == Tool::Start && tool != Tool::Look);
}

/// A command that is not possible leaves the finder open instead of closing it without effect.
#[test]
fn the_finder_does_not_pretend() {
    let mut u = User::new(Document::default());
    u.app.show_tool(Tool::Start);
    u.wait(3);
    let grid = u.app.canvas.grid;
    find_and_choose(&mut u, "grid");
    assert!(u.app.dialog.is_some() && u.app.canvas.grid == grid && u.app.tool == Tool::Start);
    u.key(Key::Escape, NONE);
    u.wait(3);
    u.app.show_tool(Tool::Look);
    u.wait(3);
    find_and_choose(&mut u, "grid");
    assert!(u.app.dialog.is_none() && u.app.canvas.grid != grid);
}

const SQUARE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M1 1H9V9H1Z" fill="#c01020"/></svg>"##;

#[test]
fn windows_open_over_the_scenes() {
    let mut u = User::new(Document::default());
    u.app.in_use.open = true;
    u.wait(3);
    run(&mut u, Action::Artwork);
    let at = u.find("Close");
    u.click(at);
    u.wait(3);
    assert!(!u.app.panels.charges.credits_open && u.app.in_use.open);

    let ctx = u.ctx.clone();
    panels::import::open(&mut u.app, &ctx, "square.svg", SQUARE.as_bytes());
    u.settle();
    u.key(Key::Escape, NONE);
    u.wait(3);
    assert!(u.app.panels.import.is_none() && u.app.in_use.open, "only the dialog closes");

    panels::import::open(&mut u.app, &ctx, "square.svg", SQUARE.as_bytes());
    u.settle();
    let at = u.find("Add to the design");
    u.click(at);
    u.wait(3);
    assert_eq!(u.app.studio.doc.coat.layers.len(), 1);
    assert!(!u.app.in_use.open, "the artwork is on the canvas, so that is what to show");
}

/// Escape closes the export dialog and nothing behind it.
#[test]
fn escape_closes_one_thing_at_a_time() {
    let mut u = User::new(Document::default());
    let there_and_back = |u: &mut User, what: &str, behind: &dyn Fn(&User) -> bool| {
        assert!(behind(u), "{what} is open");
        u.key(Key::E, Modifiers::COMMAND);
        u.wait(5);
        assert!(u.app.panels.export_open, "over {what}");
        u.key(Key::Escape, NONE);
        u.wait(5);
        assert!(!u.app.panels.export_open && behind(u), "{what} closed, or export did not");
        u.key(Key::Escape, NONE);
        u.wait(5);
        assert!(!behind(u), "{what} does not close");
    };
    u.app.in_use.open = true;
    u.wait(3);
    there_and_back(&mut u, "the view in use", &|u| u.app.in_use.open);
    u.app.show_tool(Tool::Start);
    u.wait(3);
    there_and_back(&mut u, "the designs", &|u| u.app.tool == Tool::Start);
    u.app.styles.open();
    u.settle();
    there_and_back(&mut u, "the gallery", &|u| u.app.styles.is_open());
    open_sheet(&mut u);
    there_and_back(&mut u, "the sheet", &|u| u.app.styles.sheet_open());

    // Nor does it close a sheet that is behind something else.
    open_sheet(&mut u);
    u.app.in_use.open = true;
    u.wait(3);
    u.key(Key::Escape, NONE);
    u.wait(3);
    assert!(!u.app.in_use.open && u.app.styles.sheet_open());
}

#[test]
fn the_style_does_not_change_behind_a_cover() {
    let mut u = User::new(Document::default());
    let before = u.app.studio.doc.clone();
    u.app.panels.export_open = true;
    u.wait(3);
    u.key(Key::ArrowRight, Modifiers::ALT);
    u.app.panels.export_open = false;
    u.app.show_tool(Tool::Start);
    u.wait(3);
    u.key(Key::ArrowRight, Modifiers::ALT);
    assert_eq!(u.app.studio.doc, before);
    u.app.show_tool(Tool::Look);
    u.wait(3);
    u.key(Key::ArrowRight, Modifiers::ALT);
    assert_ne!(u.app.studio.doc, before);
}

#[test]
fn the_contact_sheet_guards_the_design() {
    let doc = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("lion_rampant", "or").at(0.5, 0.5, 0.5)));
    let mut u = User::new(doc);
    let id = u.app.studio.doc.coat.layers[0].id;
    u.app.studio.select_layer(id);
    u.key(Key::ArrowRight, NONE);
    u.wait(3);
    let moved = u.app.studio.doc.clone();
    open_sheet(&mut u);
    u.ctx.memory_mut(|m| m.stop_text_input());
    let zoom = u.app.canvas.zoom;
    for key in [Key::ArrowRight, Key::Delete, Key::Backspace, Key::Plus, Key::CloseBracket] {
        u.key(key, NONE);
    }
    u.wait(3);
    assert!(u.app.studio.doc == moved && u.app.canvas.zoom == zoom, "changed unseen");
    u.key(Key::Z, Modifiers::COMMAND);
    u.wait(3);
    assert_ne!(u.app.studio.doc, moved, "undo still works");
    let other = template("arms_england");
    u.app.studio.open(Document::default());
    u.app.open(other.clone(), None);
    u.wait(3);
    assert!(u.app.studio.doc.name == other.name && !u.app.styles.sheet_open());
}

/// The tiles do not move away under the pointer, which would try on another style than was clicked.
#[test]
fn a_clicked_style_is_the_one_shown() {
    let group: Vec<_> = tabard_core::style::ALL.iter().filter(|i| i.group == "Materials").collect();
    assert!(group.len() > 9);
    let mut doc = Document::default();
    doc.style.kind = group[8].id.into();
    let mut u = User::new(doc);
    u.app.show_tool(Tool::Look);
    u.settle();
    for i in [4, 12, 5] {
        let at = u.find(group[i].name);
        u.click(at);
        u.settle();
        assert_eq!(u.app.studio.doc.style.kind, group[i].id);
        assert_eq!(styles::shown(&u.app).style.kind, group[i].id);
    }
}

#[test]
fn own_palettes_can_be_deleted() {
    let mut u = User::new(Document::default());
    let mut mine = tabard_core::Palette { name: "Mine".into(), ..Default::default() };
    mine.set(tabard_core::Tincture::Gules, tabard_core::Rgb(200, 10, 90));
    u.app.styles.library.add_palette(mine);
    u.app.show_tool(Tool::Look);
    u.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("open all"), true));
    u.settle();
    let at = u.find("Palette: Workshop pigments");
    // Far down in the panel.
    let below = at.y - 600.0;
    if below > 0.0 {
        u.go(pos2(at.x, 500.0));
        u.frame();
        (0..(below / 50.0).ceil() as usize).for_each(|_| u.scroll(-50.0));
        u.settle();
    }
    let at = u.find("Palette: Workshop pigments");
    u.click(at);
    u.settle();
    let at = u.find("Delete: Mine");
    u.click(at);
    u.wait(3);
    assert_eq!(u.app.styles.library.palettes.len(), 1, "one click only asks");
    // Pointing elsewhere takes it back.
    u.go(at + vec2(-30.0, 40.0));
    u.wait(3);
    u.click(at);
    u.wait(3);
    assert_eq!(u.app.styles.library.palettes.len(), 1);
    u.click(at);
    u.wait(3);
    assert!(u.app.styles.library.palettes.is_empty());
}
