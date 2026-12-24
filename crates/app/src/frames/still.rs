//! Nothing may tremble: with nobody touching anything, every frame looks like the one before.

use super::*;

/// The tools whose pictures are as wide as there is room.
#[test]
fn style_does_not_tremble() {
    look_for_trembling(&[Tool::Look], &[1.0, 1.25, 1.5], 2);
}

#[test]
fn shape_field_and_bands_do_not_tremble() {
    look_for_trembling(&[Tool::Shape, Tool::Field, Tool::Ordinaries, Tool::Charges], &[1.0], 4);
}

#[test]
fn other_tools_do_not_tremble() {
    look_for_trembling(&[Tool::Marks, Tool::Draw, Tool::Around, Tool::Generate, Tool::Blazon, Tool::Start], &[1.0], 4);
}

/// In windows of many heights, `step` apart, with sections open and closed.
fn look_for_trembling(tools: &[Tool], scales: &[f32], step: usize) {
    let mut bad = vec![];
    for (scale, tool) in scales.iter().flat_map(|s| tools.iter().map(move |t| (*s, *t))) {
        let mut u = User::at(Screen(vec2(1440.0, 900.0) * scale, scale), template("grand_ashcombe"));
        u.app.show_tool(tool);
        u.settle();
        // First as it is, then with one section after the other folded away.
        for folded in 0..8 {
            if folded > 0 && !fold_last(&mut u) {
                break;
            }
            let mut heights = vec![];
            for h in (300..1300).step_by(step) {
                u.screen = Screen(vec2(1440.0, h as f32) * scale, scale);
                let looks: Vec<u64> = (0..6).map(|_| { u.frame(); u.look }).skip(2).collect();
                if looks[0] != looks[1] && looks[0] == looks[2] && looks[1] == looks[3] {
                    heights.push(h);
                }
            }
            if !heights.is_empty() {
                bad.push(format!("{tool:?} at {scale} with {folded} folded: {heights:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Closes the lowest open section of the panel on the left. False if there is none in sight.
fn fold_last(u: &mut User) -> bool {
    u.screen.0.y = 6000.0;
    u.wait(20);
    u.ctx.enable_accesskit();
    u.frame();
    let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
    u.ctx.disable_accesskit();
    let open = nodes.iter()
        .filter(|(_, n)| n.role() == egui::accesskit::Role::DisclosureTriangle && n.is_expanded() == Some(true))
        .filter_map(|(_, n)| n.bounds())
        .filter(|b| b.x0 < 400.0 * f64::from(u.screen.1))
        .max_by(|a, b| a.y0.total_cmp(&b.y0));
    let Some(b) = open else { return false };
    u.click(pos2(b.x0 as f32 + 20.0, (b.y0 + b.y1) as f32 / 2.0));
    u.go(pos2(700.0, 5.0));
    u.wait(20);
    true
}

/// The last things in a long panel can be brought into view and pressed.
#[test]
fn the_end_of_a_long_panel_can_be_reached() {
    let mut u = User::new(template("grand_ashcombe"));
    u.app.show_tool(Tool::Blazon);
    u.settle();
    let before = u.app.studio.doc.clone();
    u.go(pos2(230.0, 600.0));
    let mut at = u.find("Hastings");
    for _ in 0..200 {
        if at.y < u.app.places.canvas.max.y - 60.0 {
            break;
        }
        u.scroll(-60.0);
        u.wait(2);
        at = u.find("Hastings");
    }
    let look = u.look;
    u.click(at);
    u.wait(20);
    assert!(at.y < u.app.places.canvas.max.y && (u.look != look || u.app.studio.doc != before), "{at:?}");
}
