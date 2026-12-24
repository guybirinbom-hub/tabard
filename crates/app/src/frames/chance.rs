//! Somebody clicking and dragging anywhere, in windows of any size. Whatever comes of it must survive
//! being saved, and all of it must be undone and done again.

use super::*;

/// Ten steps from each starting number, so many of them as `SEEDS` says, after the first `FROM`.
#[test]
fn anything_done_at_random_can_be_undone_and_saved() {
    let number = |name: &str, or: u64| std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(or);
    let from = number("FROM", 0);
    let mut bad = vec![];
    for seed in from..from + number("SEEDS", 24) {
        if let Err(e) = session(seed) {
            bad.push(format!("{seed}: {e}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn session(seed: u64) -> Result<(), String> {
    let mut rng = Rng::new(seed);
    let all = templates::all();
    let window = [vec2(1440.0, 900.0), vec2(1920.0, 1080.0), vec2(1024.0, 700.0), vec2(800.0, 600.0), vec2(400.0, 800.0)][rng.below(5)];
    let mut u = User::at(Screen(window, 1.0), (all[rng.below(all.len())].build)());
    let start = u.app.studio.doc.clone();
    let mut did = vec![format!("{window:?} {}", start.name)];
    // Pressing these leads to another design or a window of the system.
    let tools = [Tool::Shape, Tool::Field, Tool::Ordinaries, Tool::Marks, Tool::Around, Tool::Look, Tool::Draw];
    u.app.show_tool(tools[rng.below(tools.len())]);
    u.settle();
    for _ in 0..10 {
        let desk = u.app.places.canvas;
        let mut spot = |r: Rect| pos2(rng.range(r.min.x.into(), r.max.x.max(r.min.x + 1.0).into()) as f32, rng.range(r.min.y.into(), r.max.y.max(r.min.y + 1.0).into()) as f32);
        let (a, b) = (spot(desk), spot(desk));
        let middle = Rect::from_center_size(desk.center(), desk.size() * 0.4);
        let c = spot(middle);
        match rng.below(14) {
            0 => {
                let t = tools[rng.below(tools.len())];
                did.push(format!("{t:?}"));
                u.app.show_tool(t);
            }
            1 | 2 => {
                did.push(format!("drag {c:?} {b:?}"));
                u.drag(c, b, 12);
            }
            3 => {
                did.push(format!("click {a:?}"));
                u.click(a);
            }
            4 => {
                did.push("select all".into());
                u.key(Key::A, Modifiers::COMMAND);
            }
            5 => {
                let ids: Vec<u64> = u.app.studio.coat().layers.iter().map(|l| l.id).collect();
                if !ids.is_empty() {
                    let id = ids[rng.below(ids.len())];
                    did.push(format!("select {id}"));
                    u.app.studio.select_layer(id);
                }
            }
            6 | 7 => {
                let (k, m) = [(Key::ArrowLeft, Modifiers::NONE), (Key::ArrowUp, Modifiers::SHIFT), (Key::D, Modifiers::COMMAND), (Key::Delete, Modifiers::NONE), (Key::H, Modifiers::SHIFT), (Key::Escape, Modifiers::NONE), (Key::Z, Modifiers::COMMAND), (Key::CloseBracket, Modifiers::NONE), (Key::Enter, Modifiers::NONE)][rng.below(9)];
                did.push(format!("{m:?} {k:?}"));
                u.key(k, m);
            }
            8 => {
                did.push(format!("twice {c:?}"));
                u.click(c);
                u.click(c);
            }
            // A control of the panels, whatever it is.
            _ => {
                let seen = things(&mut u);
                if !seen.is_empty() {
                    let (name, role, at) = seen[rng.below(seen.len())].clone();
                    if rng.chance(0.3) {
                        did.push(format!("drag {role} {name:?}"));
                        u.drag(at, at + vec2(rng.range(-60.0, 60.0) as f32, 0.0), 10);
                    } else {
                        did.push(format!("press {role} {name:?}"));
                        u.click(at);
                    }
                }
            }
        }
        u.wait(12);
    }
    // Lets go of anything still open, which may itself be a change.
    for _ in 0..4 {
        u.key(Key::Escape, Modifiers::NONE);
        u.wait(2);
    }
    u.app.dialog = None;
    u.app.show_tool(Tool::Shape);
    u.settle();
    let end = u.app.studio.doc.clone();
    let back = Document::from_json(&end.to_json()).map_err(|e| format!("cannot be read again: {e}; {did:?}"))?;
    if back != end {
        return Err(format!("is not the same once saved: {did:?}"));
    }
    let mut steps = 0;
    while u.app.studio.can_undo() && steps < 300 {
        u.app.studio.undo();
        steps += 1;
    }
    if u.app.studio.doc != start {
        return Err(format!("is not undone in {steps} steps: {did:?}"));
    }
    for _ in 0..steps {
        u.app.studio.redo();
    }
    if u.app.studio.doc != end {
        return Err(format!("is not done again: {did:?}"));
    }
    Ok(())
}

fn things(u: &mut User) -> Vec<(String, String, Pos2)> {
    const AWAY: [&str; 12] = ["open", "import", "from a file", "picture", "save", "load", "quit", "add a file", "undo", "redo", "new", "http"];
    u.ctx.enable_accesskit();
    u.frame();
    let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
    u.ctx.disable_accesskit();
    let screen = u.ctx.content_rect();
    nodes.iter()
        .filter(|(_, n)| n.supports_action(egui::accesskit::Action::Click) && !n.is_disabled())
        .filter(|(_, n)| !matches!(n.role(), egui::accesskit::Role::Label | egui::accesskit::Role::Link))
        .filter_map(|(_, n)| {
            let b = n.bounds()?;
            let name = n.label().or(n.value()).unwrap_or("?").to_string();
            Some((name, format!("{:?}", n.role()), pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0)))
        })
        .filter(|(n, _, p)| screen.contains(*p) && p.y > 50.0 && !AWAY.iter().any(|o| n.to_lowercase().contains(o)) && !n.starts_with("Designs"))
        .collect()
}
