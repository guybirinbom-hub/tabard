//! Drives the whole app without a window and measures its frames.
//!
//!   cargo test --release -p tabard-app -- --ignored --nocapture frames::
//!
//! Times are processor time of the interface's own thread, so that they say the same on a busy
//! machine.

mod draw;

use crate::app::App;
use crate::{canvas, icons};
use crate::commands::{self, Action};
use crate::panels::{self, Tool};
use eframe::egui::{self, pos2, vec2, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect};
use eframe::App as _;
use std::time::{Duration, Instant};
use tabard_core::{templates, util::Rng, Coat, CustomArt, Document, Layer, LayerKind};

// Its own name would hide the module it tests.
#[path = "frames/canvas.rs"]
mod on_canvas;
mod canvas_again;
mod files;
mod files_again;

/// A window: its size in pixels, and how many of them there are to a point.
#[derive(Clone, Copy)]
struct Screen(egui::Vec2, f32);

const USUAL: Screen = Screen(vec2(1440.0, 900.0), 1.0);
const WIDE: Screen = Screen(vec2(2800.0, 1050.0), 1.0);
const HUGE: Screen = Screen(vec2(3840.0, 2160.0), 1.0);
/// The same with everything twice as large.
const FINE: Screen = Screen(vec2(3840.0, 2160.0), 2.0);

/// Milliseconds the calling thread has worked.
fn worked() -> f64 {
    #[cfg(target_os = "linux")]
    {
        #[repr(C)]
        struct Time(i64, i64);
        extern "C" {
            fn clock_gettime(clock: i32, time: *mut Time) -> i32;
        }
        const THREAD: i32 = 3;
        let mut t = Time(0, 0);
        // SAFETY: the C library is linked anyway, and writes only the two numbers.
        if unsafe { clock_gettime(THREAD, &mut t) } == 0 {
            return t.0 as f64 * 1e3 + t.1 as f64 / 1e6;
        }
    }
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1e3
}

/// Somebody at the screen.
struct User {
    app: App,
    screen: Screen,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    events: Vec<Event>,
    pointer: Pos2,
    spent: Vec<f64>,
    /// Nothing asked for another frame soon.
    sleepy: bool,
    /// It never came to rest.
    restless: bool,
    /// Digest of what the last frame painted.
    look: u64,
}

fn digest(drawn: &[egui::ClippedPrimitive]) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    for d in drawn {
        if let egui::epaint::Primitive::Mesh(m) = &d.primitive {
            m.texture_id.hash(&mut h);
            m.vertices.iter().for_each(|v| (v.pos.x.to_bits(), v.pos.y.to_bits(), v.uv.x.to_bits(), v.uv.y.to_bits(), v.color).hash(&mut h));
        }
    }
    h.finish()
}

impl User {
    fn new(doc: Document) -> User {
        User::at(USUAL, doc)
    }

    fn at(screen: Screen, doc: Document) -> User {
        let ctx = egui::Context::default();
        let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.settings.tour_done = true;
        app.studio.open(doc);
        app.tool = Tool::Look;
        let mut u = User { app, screen, ctx, frame: eframe::Frame::_new_kittest(), time: 0.0, events: vec![], pointer: pos2(700.0, 5.0), spent: vec![], sleepy: false, restless: false, look: 0 };
        u.settle();
        u
    }

    fn frame(&mut self) -> Option<egui::accesskit::TreeUpdate> {
        self.time += 1.0 / 60.0;
        let Screen(size, scale) = self.screen;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size / scale)),
            time: Some(self.time),
            events: std::mem::take(&mut self.events),
            focused: true,
            max_texture_side: Some(8192),
            ..Default::default()
        };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);
        let start = worked();
        self.app.raw_input_hook(&self.ctx, &mut input);
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| app.ui(ui, frame));
        let shapes = std::mem::take(&mut out.shapes);
        let drawn = self.ctx.tessellate(shapes, scale);
        self.spent.push(worked() - start);
        self.look = digest(&drawn);
        drop(drawn);
        // A text cursor blinks twice a second.
        self.sleepy = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay > Duration::from_millis(50);
        let tree = out.platform_output.accesskit_update.take();
        out.drop_without_applying_deltas();
        tree
    }

    /// Goes on until every picture is there.
    fn settle(&mut self) {
        let start = Instant::now();
        let mut calm = 0;
        self.restless = false;
        while calm < 20 && start.elapsed() < Duration::from_secs(10) {
            self.frame();
            std::thread::sleep(Duration::from_millis(10));
            calm = if self.sleepy { calm + 1 } else { 0 };
        }
        if calm < 20 {
            println!("still restless after {:?}: {:?}", start.elapsed(), self.ctx.repaint_causes());
            self.restless = true;
        }
        self.spent.clear();
    }

    /// Lets some frames pass.
    fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame();
            std::thread::sleep(Duration::from_millis(8));
        }
    }

    fn name_field(&mut self) -> Pos2 {
        self.ctx.read_response(crate::app::name_id()).expect("the name is in the top bar").rect.center()
    }

    /// Middle of a layer on the screen, with the design fitted to the window.
    fn on_canvas(&self, layer: u64) -> Pos2 {
        let out = &self.app.preview.picture.as_ref().expect("a picture").output;
        let layer = out.layers.iter().find(|l| l.id == layer).expect("a layer in the picture");
        let m = self.app.studio.doc.background.margin;
        let whole = 1.0 - 2.0 * m / (1.0 + 2.0 * m);
        let mut room = self.app.places.canvas;
        room.max.y -= canvas::BAR;
        let room = room.shrink(18.0);
        let long = out.view.width().max(out.view.height());
        let edge = long * (1.0 - whole) / 2.0;
        let scale = (f64::from(room.width()) / (out.view.width() - 2.0 * edge)).min(f64::from(room.height()) / (out.view.height() - 2.0 * edge));
        let off = (layer.quad[0].to_vec2() + layer.quad[2].to_vec2()) / 2.0 - out.view.center().to_vec2();
        room.center() + vec2((off.x * scale) as f32, (off.y * scale) as f32)
    }

    fn go(&mut self, to: Pos2) {
        self.pointer = to;
        self.events.push(Event::PointerMoved(to));
    }

    fn button(&mut self, pressed: bool) {
        self.events.push(Event::PointerButton { pos: self.pointer, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }

    fn click(&mut self, at: Pos2) {
        self.go(at);
        self.frame();
        self.button(true);
        self.frame();
        self.button(false);
        self.frame();
    }

    /// Moves the pointer in `steps` frames, at about the pace of a real screen.
    fn sweep(&mut self, to: Pos2, steps: usize) {
        let from = self.pointer;
        for i in 1..=steps {
            self.go(from.lerp(to, i as f32 / steps as f32));
            self.frame();
            std::thread::sleep(Duration::from_millis(8));
        }
    }

    fn drag(&mut self, from: Pos2, to: Pos2, steps: usize) {
        self.go(from);
        self.frame();
        self.button(true);
        self.frame();
        self.sweep(to, steps);
        self.button(false);
        self.frame();
    }

    fn scroll(&mut self, by: f32) {
        self.events.push(Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, by), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Modifiers::NONE });
        self.frame();
        std::thread::sleep(Duration::from_millis(8));
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
        }
        self.frame();
    }

    fn write(&mut self, text: &str) {
        for c in text.chars() {
            self.events.push(Event::Text(c.into()));
            for _ in 0..4 {
                self.frame();
                std::thread::sleep(Duration::from_millis(8));
            }
        }
    }

    /// Where the rightmost thing is that a screen reader would call `label`.
    fn find(&mut self, label: &str) -> Pos2 {
        self.ctx.enable_accesskit();
        self.frame();
        let out = self.frame();
        self.ctx.disable_accesskit();
        self.spent.clear();
        let nodes = out.map(|t| t.nodes).unwrap_or_default();
        let hits = nodes.iter().filter(|(_, n)| n.label() == Some(label)).filter_map(|(_, n)| n.bounds());
        let all = || nodes.iter().filter_map(|(_, n)| n.label()).collect::<Vec<_>>();
        let b = hits.max_by(|a, b| a.x0.total_cmp(&b.x0)).unwrap_or_else(|| panic!("no {label:?} among {:?}", all()));
        pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0)
    }

    /// Times since the last report, in milliseconds.
    fn report(&mut self, what: &str) -> (f64, f64) {
        let mut t = std::mem::take(&mut self.spent);
        if t.is_empty() {
            return (0.0, 0.0);
        }
        t.sort_by(f64::total_cmp);
        let at = |f: f64| t[((t.len() - 1) as f64 * f) as usize];
        let mean = t.iter().sum::<f64>() / t.len() as f64;
        println!("{what:<34}{:>5} frames  mean {mean:>6.2}  median {:>6.2}  95% {:>6.2}  worst {:>7.2}", t.len(), at(0.5), at(0.95), at(1.0));
        (at(0.5), at(1.0))
    }
}

fn template(id: &str) -> Document {
    (templates::get(id).expect("a template").build)()
}

/// With an imported drawing of four megabytes.
fn heavy() -> Document {
    let mut doc = template("grand_valdoria");
    let mut rng = Rng::new(7);
    let mut body = String::from("<path fill=\"#aa3322\" d=\"");
    while body.len() < 4 << 20 {
        let mut n = || rng.range(0.0, 1000.0);
        body += &format!("M{:.3} {:.3}L{:.3} {:.3}L{:.3} {:.3}Z", n(), n(), n(), n(), n(), n());
    }
    body += "\"/>";
    let art = CustomArt { name: "Heavy".into(), body: body.into(), bbox: (0.0, 0.0, 1000.0, 1000.0), ..Default::default() };
    doc.assets.insert("art1".into(), art);
    doc.coat.layers.push(Layer::charge("custom:art1", "or").at(0.5, 0.5, 0.1));
    doc
}

/// Everything a user does all the time. Gives the worst median and the worst single frame.
fn tour(screen: Screen, doc: Document) -> (f64, f64) {
    let mut u = User::at(screen, doc);
    let mut worst = (0.0f64, 0.0f64);
    let mut note = |u: &mut User, what: &str| {
        let (median, longest) = u.report(what);
        worst = (worst.0.max(median), worst.1.max(longest));
        u.settle();
        assert!(!u.restless, "goes on painting after {what:?}");
    };
    let middle = u.app.places.canvas.center();
    u.wait(30);
    note(&mut u, "resting");
    u.sweep(middle, 40);
    u.sweep(middle + vec2(560.0, 280.0), 40);
    note(&mut u, "moving the pointer");

    u.drag(middle, middle + vec2(60.0, 40.0), 60);
    note(&mut u, "dragging on the canvas");
    u.drag(middle + vec2(60.0, 40.0), middle, 10);
    u.spent.clear();
    u.wait(60);
    note(&mut u, "after a drag");

    let at = u.find("Strength");
    u.drag(at, at + vec2(50.0, 0.0), 60);
    note(&mut u, "slider in Style");

    let mut charge = None;
    u.app.studio.doc.coat.visit(&mut |c| charge = charge.or(c.layers.iter().rev().find(|l| matches!(l.kind, LayerKind::Charges(_))).map(|l| l.id)));
    u.app.studio.select_layer(charge.expect("a charge"));
    u.settle();
    u.wait(30);
    note(&mut u, "resting, a charge selected");
    let at = u.find("Size");
    u.drag(at, at + vec2(30.0, 0.0), 60);
    note(&mut u, "slider in the inspector");
    let at = u.on_canvas(charge.unwrap());
    let before = u.app.studio.doc.clone();
    u.drag(at, at + vec2(60.0, 40.0), 60);
    assert_ne!(u.app.studio.doc, before, "nothing was dragged");
    note(&mut u, "dragging a charge");

    let at = u.name_field();
    u.click(at);
    u.write(" of the North");
    note(&mut u, "typing the name");
    u.key(Key::Escape, Modifiers::NONE);

    u.app.studio.selection = Default::default();
    u.settle();
    let at = u.find("Azure (blue)");
    u.click(at);
    note(&mut u, "opening the colour picker");
    let at = u.find(icons::SLIDERS_HORIZONTAL);
    u.click(at);
    u.settle();
    let at = u.find(icons::SLIDERS_HORIZONTAL);
    let before = u.app.studio.doc.clone();
    u.drag(at + vec2(-60.0, 60.0), at + vec2(20.0, 90.0), 60);
    assert_ne!(u.app.studio.doc, before, "no colour was mixed");
    note(&mut u, "dragging in the colour picker");
    u.key(Key::Escape, Modifiers::NONE);

    for (tool, _, name) in panels::TOOLS {
        u.app.show_tool(*tool);
        u.wait(3);
        note(&mut u, &format!("opening {name}"));
        u.go(pos2(200.0, 500.0));
        for i in 0..60 {
            u.scroll(if i < 40 { -60.0 } else { 120.0 });
        }
        note(&mut u, &format!("scrolling {name}"));
    }
    u.app.show_tool(Tool::Charges);
    u.settle();
    u.app.styles.open();
    u.wait(3);
    note(&mut u, "opening the styles");
    u.go(pos2(400.0, 500.0));
    for i in 0..60 {
        u.scroll(if i < 40 { -60.0 } else { 120.0 });
    }
    note(&mut u, "scrolling the styles");
    u.key(Key::Escape, Modifiers::NONE);

    u.app.show_tool(Tool::Marks);
    u.app.studio.add(Layer::text("Valour", "or"));
    u.settle();
    if let Some(LayerKind::Text(t)) = u.app.studio.selected_layer().map(|l| l.kind.clone()) {
        u.app.canvas.typing = Some((u.app.studio.selected_ids()[0], false));
        u.wait(3);
        u.write(" and honour");
        assert_ne!(u.app.studio.selected_layer().map(|l| l.kind.clone()), Some(LayerKind::Text(t)), "nothing was typed");
    }
    note(&mut u, "typing on the canvas");
    u.click(pos2(middle.x, 60.0));
    for _ in 0..5 {
        u.key(Key::Z, Modifiers::COMMAND);
        u.wait(3);
    }
    for _ in 0..5 {
        u.key(Key::Y, Modifiers::COMMAND);
        u.wait(3);
    }
    note(&mut u, "undo and redo");
    for (action, name) in [(Action::Export, "Export"), (Action::Find, "Find"), (Action::Shortcuts, "Shortcuts")] {
        let ctx = u.ctx.clone();
        commands::run(&mut u.app, &ctx, action);
        u.wait(4);
        note(&mut u, &format!("opening {name}"));
        u.key(Key::Escape, Modifiers::NONE);
        u.app.panels.export_open = false;
        u.app.dialog = None;
        u.settle();
    }
    let mut store = Store::default();
    for (i, what) in ["safety copy, first", "safety copy, nothing new", "safety copy, one change"].into_iter().enumerate() {
        if i == 2 {
            u.app.studio.doc.style.amount *= 0.9;
        }
        let start = worked();
        eframe::App::save(&mut u.app, &mut store);
        u.spent.push(worked() - start);
        note(&mut u, what);
    }
    worst
}

#[derive(Default)]
struct Store(std::collections::HashMap<String, String>);

impl eframe::Storage for Store {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.into(), value);
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

#[test]
#[ignore = "a measurement, for an optimised build on its own"]
fn time_frames() {
    let mut all = vec![];
    for (screen, name) in [(USUAL, "usual"), (WIDE, "wide"), (HUGE, "huge"), (FINE, "fine")] {
        println!("--- grand_valdoria, {name} window");
        all.push(tour(screen, template("grand_valdoria")));
    }
    println!("--- with a drawing of 4 MB");
    all.push(tour(WIDE, heavy()));
    for (median, longest) in all {
        assert!(median < 16.0 && longest < 50.0, "a frame took {median} ms, one even {longest} ms");
    }
}

/// Milliseconds from an edit to the first picture that has it, and to the sharp one.
fn respond(u: &mut User, edit: impl FnOnce(&mut User)) -> [f64; 2] {
    u.wait(25);
    edit(u);
    let start = Instant::now();
    let mut first = None;
    loop {
        u.frame();
        let (current, sharp) = u.app.preview.state();
        let now = start.elapsed().as_secs_f64() * 1e3;
        if current {
            first.get_or_insert(now);
        }
        if sharp {
            return [first.unwrap_or(now), now];
        }
        assert!(now < 20e3, "never sharp");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// How soon edits of every kind are to be seen, with the whole app around.
#[test]
#[ignore = "a measurement, for an optimised build on its own"]
fn time_edits() {
    let only = std::env::var("ONLY").unwrap_or_default();
    for (screen, name) in [(USUAL, "usual"), (WIDE, "wide"), (HUGE, "huge"), (FINE, "fine")] {
        for id in ["arms_england", "grand_ashcombe", "grand_valdoria", "club_harbour", "blank_seal"] {
            if !format!("{name} {id}").contains(&only) {
                continue;
            }
            let mut u = User::at(screen, template(id));
            let picture = u.app.preview.picture.as_ref().map_or([0, 0], |p| p.image.resolution());
            println!("--- {id}, {name} window, {} x {}", picture[0], picture[1]);
            let say = |what: &str, mut all: Vec<[f64; 2]>| {
                let mut line = format!("{what:<10}");
                for (i, part) in ["first", "sharp"].iter().enumerate() {
                    all.sort_by(|a, b| a[i].total_cmp(&b[i]));
                    line += &format!("  {part} {:>5.0} {:>5.0} {:>5.0}", all[0][i], all[all.len() / 2][i], all[all.len() - 1][i]);
                }
                println!("{line}   ms: best, median, worst");
            };
            let inks = ["vert", "azure", "gules", "sable", "purpure", "or", "argent"];
            say("paint", inks.iter().map(|ink| respond(&mut u, |u| u.app.studio.doc.coat.parts[0].fill = (*ink).into())).collect());
            say("strength", (1..8).map(|i| respond(&mut u, |u| u.app.studio.doc.style.amount = 0.1 * f64::from(i))).collect());
            say("lines", (1..6).map(|i| respond(&mut u, |u| u.app.studio.doc.style.outline = 1.0 + 0.2 * f64::from(i))).collect());
            say("motto", ["A", "AB", "ABC", "ABCD"].iter().map(|t| respond(&mut u, |u| u.app.studio.doc.achievement.motto.get_or_insert_default().text = (*t).into())).collect());
            let shapes = ["round", "kite", "oval", "lozenge", "heater"];
            say("shape", shapes.iter().map(|s| respond(&mut u, |u| u.app.studio.doc.shape.kind = (*s).into())).collect());
            u.app.studio.open(template(id));
            let mut styles: Vec<(&str, [f64; 2])> = tabard_core::style::ALL.iter().map(|k| (k.id, respond(&mut u, |u| u.app.studio.doc.style.kind = k.id.into()))).collect();
            say("styles", styles.iter().map(|s| s.1).collect());
            for i in 0..2 {
                styles.sort_by(|a, b| b.1[i].total_cmp(&a.1[i]));
                println!("            slowest: {:?}", styles.iter().take(6).map(|s| (s.0, s.1[i] as u32)).collect::<Vec<_>>());
            }
            u.app.studio.open(template(id));
            u.settle();
            // A slider: how often there is something new to see, and the longest time without.
            let (mut pictures, mut last, mut gap, mut version) = (0, Instant::now(), 0.0f64, u.app.preview.seen());
            let start = last;
            while start.elapsed() < Duration::from_secs(2) {
                u.app.studio.doc.style.amount = 0.5 + 0.4 * (start.elapsed().as_secs_f64() * 3.0).sin();
                u.frame();
                if u.app.preview.seen() != version {
                    (pictures, version) = (pictures + 1, u.app.preview.seen());
                    gap = gap.max(last.elapsed().as_secs_f64() * 1e3);
                    last = Instant::now();
                }
                std::thread::sleep(Duration::from_millis(12));
            }
            println!("sliding: {pictures} pictures in 2 s, at most {gap:.0} ms apart; {} MB", memory());
            say("opening", ["grand_valdoria", id, "arms_england", id].iter().map(|t| respond(&mut u, |u| {
                u.app.studio.open(template(t));
                u.app.preview.clear();
            })).collect());
        }
    }
}

/// Memory of this program in megabytes, where the system tells.
fn memory() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find_map(|l| l.strip_prefix("VmRSS:"));
    line.and_then(|l| l.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) / 1024
}

/// Somebody playing about in a wide window: no frame may be long, and the memory may not grow and
/// grow. Five minutes, or as many as `MINUTES` says. What is remembered to draw fast has filled up
/// in the first half.
#[test]
#[ignore = "takes minutes, and an unoptimised build is too slow"]
fn a_long_random_session_stays_quick() {
    let frames = std::env::var("MINUTES").ok().and_then(|m| m.parse().ok()).unwrap_or(5) * 60 * 60;
    const LONGEST: f64 = 50.0;
    // Not where a click may open a window of the system, to choose a file.
    const CLICKED: [Tool; 4] = [Tool::Shape, Tool::Field, Tool::Ordinaries, Tool::Look];
    let mut rng = Rng::new(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(5));
    let mut u = User::at(WIDE, template("grand_valdoria"));
    let mut store = Store::default();
    let mut done = 0;
    let mut long = vec![];
    let mut early = 0;
    let mut said = 0;
    while done < frames {
        let tool = panels::TOOLS[rng.below(panels::TOOLS.len())].0;
        let desk = u.app.places.canvas;
        let mut spot = |r: Rect| pos2(rng.range(r.min.x.into(), r.max.x.into()) as f32, rng.range(r.min.y.into(), r.max.y.into()) as f32);
        let panel = Rect::from_min_max(pos2(90.0, 90.0), pos2(370.0, 840.0));
        let (a, b, c) = (spot(desk), spot(desk), spot(panel));
        let act = rng.below(19);
        match act {
            0 | 1 => u.app.show_tool(tool),
            2 => (0..30).for_each(|i| u.scroll(if i < 20 { -90.0 } else { 90.0 })),
            3 => u.sweep(a, 30),
            4 | 5 if u.app.tool != Tool::Start => u.drag(a, b, 40),
            6 | 7 if CLICKED.contains(&u.app.tool) => u.click(c),
            8 if CLICKED.contains(&u.app.tool) => u.drag(c, c + vec2(40.0, 0.0), 30),
            9 => u.key(if rng.chance(0.7) { Key::Z } else { Key::Y }, Modifiers::COMMAND),
            10 => {
                let all = templates::all();
                u.app.studio.open((all[rng.below(all.len())].build)());
            }
            11 => {
                let mut ids = vec![];
                u.app.studio.doc.coat.visit(&mut |c| ids.extend(c.layers.iter().map(|l| l.id)));
                if !ids.is_empty() {
                    u.app.studio.select_layer(ids[rng.below(ids.len())]);
                }
            }
            12 => {
                u.app.panels.export_open = true;
                u.wait(60);
                u.app.panels.export_open = false;
            }
            13 => {
                u.app.in_use.open = true;
                u.wait(60);
                // On a scene, or into the wind.
                u.click(if rng.chance(0.5) { pos2(rng.range(30.0, 1300.0) as f32, rng.range(170.0, 700.0) as f32) } else { pos2(340.0, 72.0) });
                u.wait(120);
                u.app.in_use.open = false;
            }
            14 => {
                u.app.styles.open();
                u.wait(20);
                (0..30).for_each(|i| u.scroll(if i < 20 { -90.0 } else { 90.0 }));
            }
            15 if u.app.tool != Tool::Start => {
                u.app.studio.add(Layer::text("Valour", "or"));
                u.app.canvas.typing = Some((u.app.studio.selected_ids()[0], false));
                u.wait(3);
                u.write(" and honour");
            }
            16 => {
                let ctx = u.ctx.clone();
                let window = [Action::Find, Action::Shortcuts, Action::Settings, Action::Versions][rng.below(4)];
                commands::run(&mut u.app, &ctx, window);
                u.wait(20);
                u.app.dialog = None;
            }
            17 if u.app.tool != Tool::Start => {
                u.go(a);
                for i in 0..20 {
                    let by = vec2(0.0, if i < 12 { 40.0 } else { -60.0 });
                    u.events.push(Event::MouseWheel { unit: MouseWheelUnit::Point, delta: by, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Modifiers::COMMAND });
                    u.wait(1);
                }
            }
            18 => eframe::App::save(&mut u.app, &mut store),
            _ => u.key(Key::Escape, Modifiers::NONE),
        }
        u.wait(20);
        done += u.spent.len();
        long.extend(u.spent.drain(..).filter(|t| *t > LONGEST).map(|t| (act, u.app.tool, t)));
        if done / 3000 > said {
            said = done / 3000;
            println!("{done} frames, {} MB", memory());
            early = if done < frames / 2 { early.max(memory()) } else { early };
        }
    }
    u.settle();
    assert!(!u.restless, "goes on painting with nothing to do");
    assert!(long.is_empty(), "too long: {long:?}");
    assert!(memory() < early + 200 && memory() < 2000, "{early} MB became {} MB", memory());
}

/// Sliders, dragging, mixing colours and typing change the design at once, and one step back undoes
/// a whole gesture.
/// Everything here comes in between two frames, as on a slow computer.
#[test]
fn quick_hands_lose_nothing() {
    let mut doc = Document::default();
    doc.coat.layers.push(Layer::charge("lion_rampant", "or"));
    doc.assign_ids();
    let id = doc.coat.layers[0].id;
    let mut u = User::new(doc);
    let place = |u: &User| u.app.studio.coat().layers[0].transform().map(|t| (t.x, t.y)).unwrap();
    let press = |u: &mut User, key: Key, modifiers: Modifiers| {
        for pressed in [true, false] {
            u.events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
        }
    };
    let start = place(&u);
    let at = u.on_canvas(id);
    u.go(at);
    u.button(true);
    u.go(at + vec2(90.0, 0.0));
    u.button(false);
    u.go(at + vec2(300.0, 200.0));
    u.wait(5);
    let flicked = place(&u);
    assert!(u.app.studio.is_selected(id) && flicked.0 > start.0 + 0.05 && flicked.0 < start.0 + 0.3 && (flicked.1 - start.1).abs() < 0.02, "{start:?} to {flicked:?}");
    for _ in 0..4 {
        press(&mut u, Key::ArrowUp, Modifiers::NONE);
        press(&mut u, Key::ArrowUp, Modifiers::SHIFT);
    }
    u.wait(2);
    assert!((place(&u).1 - flicked.1 + 0.22).abs() < 1e-9, "{:?}", place(&u));
    press(&mut u, Key::Z, Modifiers::COMMAND);
    press(&mut u, Key::Z, Modifiers::COMMAND);
    u.wait(2);
    assert_eq!(place(&u), start);

    u.go(at);
    u.button(true);
    u.frame();
    u.go(at + vec2(90.0, 0.0));
    u.frame();
    u.button(false);
    press(&mut u, Key::Z, Modifiers::COMMAND);
    u.wait(3);
    assert_eq!(place(&u), start);
}

#[test]
fn gestures_act_at_once_and_are_one_step() {
    let mut doc = Document::default();
    doc.coat.layers.push(Layer::charge("lion_rampant", "or"));
    doc.assign_ids();
    let id = doc.coat.layers[0].id;
    let mut u = User::new(doc);
    let gesture = |u: &mut User, what: &str, from: Pos2, by: egui::Vec2| {
        let before = u.app.studio.doc.clone();
        u.go(from);
        u.frame();
        u.button(true);
        u.frame();
        let mut last = u.app.studio.doc.clone();
        for i in 1..=8 {
            u.go(from + by * (i as f32 / 8.0));
            u.frame();
            // The first bit of a drag may still become a click.
            assert!(i < 4 || u.app.studio.doc != last, "{what} waits at {i}");
            last = u.app.studio.doc.clone();
        }
        u.button(false);
        u.wait(2);
        u.key(Key::Z, Modifiers::COMMAND);
        assert!(u.app.studio.doc == before, "{what} is not one step");
        u.settle();
    };
    let at = u.find("Strength");
    gesture(&mut u, "a slider in Style", at, vec2(40.0, 0.0));
    u.app.studio.select_layer(id);
    u.settle();
    let at = u.find("Size");
    gesture(&mut u, "a slider in the inspector", at, vec2(40.0, 0.0));
    let at = u.on_canvas(id);
    gesture(&mut u, "dragging a charge", at, vec2(80.0, 60.0));

    u.app.studio.selection = Default::default();
    u.settle();
    for selected in [false, true] {
        if selected {
            u.app.studio.select_layer(id);
            u.settle();
        }
        let at = u.find("Or (gold)");
        u.click(at);
        let at = u.find(icons::SLIDERS_HORIZONTAL);
        u.click(at);
        u.settle();
        let at = u.find(icons::SLIDERS_HORIZONTAL);
        gesture(&mut u, "mixing a colour", at + vec2(-60.0, 60.0), vec2(80.0, 40.0));
        u.key(Key::Escape, Modifiers::NONE);
        u.settle();
    }

    let before = u.app.studio.doc.clone();
    let at = u.name_field();
    u.click(at);
    for c in ["N", "o"] {
        let last = u.app.studio.doc.name.clone();
        u.events.push(Event::Text(c.into()));
        u.frame();
        assert_ne!(u.app.studio.doc.name, last, "typing waits");
    }
    u.key(Key::Enter, Modifiers::NONE);
    u.wait(2);
    u.app.studio.undo();
    assert!(u.app.studio.doc.name == before.name, "typing is not one step");
}

/// Whoever looks for runes with the keyboard alone can type at once, and what they type stays on
/// the shield and undoes step by step.
#[test]
fn runes_are_found_typed_and_fitted_by_keyboard() {
    let mut u = User::new(Document::default());
    u.key(Key::K, Modifiers::COMMAND);
    u.wait(3);
    u.write("runic");
    u.key(Key::Enter, Modifiers::NONE);
    u.settle();
    let text = |u: &User| match &u.app.studio.selected_layer().expect("the text is selected").kind {
        LayerKind::Text(t) => t.clone(),
        k => panic!("{k:?}"),
    };
    let fresh = text(&u);
    assert_eq!(fresh.font, "futhark");
    let long = "Harald son of Olaf from the far north";
    u.write(long);
    u.settle();
    let now = text(&u);
    assert_eq!(now.text, long, "the first letter replaces the sample");
    assert!(now.transform.size < fresh.transform.size * 0.7, "{now:?}");
    u.key(Key::A, Modifiers::COMMAND);
    u.write("Bo");
    u.settle();
    assert_eq!((text(&u).text.as_str(), text(&u).transform.size), ("Bo", fresh.transform.size));
    u.key(Key::A, Modifiers::COMMAND);
    u.key(Key::Backspace, Modifiers::NONE);
    u.settle();
    assert_eq!(text(&u).text, "", "only the words go, not the text");
}

/// Words that merely cross a band are not squeezed into it, although their first letter fits there.
#[test]
fn words_across_a_band_keep_their_size() {
    let size = |u: &User, id: u64| match &u.app.studio.doc.find_layer(id).expect("it is there").1.kind {
        LayerKind::Text(t) => t.transform.size,
        k => panic!("{k:?}"),
    };
    let mut sizes = vec![];
    for bands in [&[][..], &["pale"], &["bend"]] {
        let mut coat = Coat::plain("argent");
        coat.layers = bands.iter().map(|b| Layer::ordinary(b, "gules")).collect();
        let mut u = User::new(Document::new("t", "flag", coat));
        crate::panels::marks::use_font(&mut u.app, "futhark");
        u.wait(4);
        let first = u.app.studio.selected_layer().expect("a text").id;
        u.write("Harald");
        u.settle();
        sizes.push(size(&u, first));
        u.write(" Sigurdsson and all the men from far away who came with him");
        u.settle();
        let small = size(&u, first);
        assert!(small < sizes[0] * 0.8, "{bands:?}");
        // Another text that shrinks does not make the first one forget how large it was.
        u.app.studio.selection = Default::default();
        crate::panels::marks::use_font(&mut u.app, "futhark");
        u.wait(4);
        u.write("Olaf and all the men from far away who came with him in the end");
        u.settle();
        u.app.studio.select_layer(first);
        u.wait(4);
        let mut shorter = match &u.app.studio.selected_layer().expect("it is there").kind {
            LayerKind::Text(t) => t.clone(),
            k => panic!("{k:?}"),
        };
        let before = shorter.clone();
        shorter.text = "Bo".into();
        if let Some(l) = u.app.studio.selected_layer_mut() {
            l.kind = LayerKind::Text(shorter);
        }
        crate::panels::marks::keep_inside(&mut u.app, first, &before);
        assert_eq!(size(&u, first), sizes[0], "{bands:?}");
    }
    assert!(sizes.iter().all(|s| *s == sizes[0]), "{sizes:?}");
}

/// While a style is chosen the whole design is next to the gallery, also if the view was zoomed in,
/// and afterwards the view is as it was.
#[test]
fn the_gallery_leaves_the_design_in_view() {
    for (width, height) in [(1920.0, 1080.0), (1440.0, 900.0), (1280.0, 720.0), (1010.0, 700.0), (800.0, 600.0), (390.0, 800.0)] {
        let mut doc = Document::default();
        doc.coat.layers.push(Layer::ordinary("chief", "or"));
        let mut u = User::at(Screen(vec2(width, height), 1.0), doc);
        u.app.show_tool(Tool::Look);
        u.app.canvas.zoom_by(5.0, vec2(30.0, 10.0));
        let view = (u.app.canvas.zoom, u.app.canvas.pan);
        u.settle();
        let at = u.find(&format!("{}  All {} styles", icons::SQUARES_FOUR, tabard_core::style::ALL.len()));
        u.click(at);
        u.settle();
        assert!(u.app.styles.is_open());
        let gallery = u.app.styles.popover_rect().expect("the gallery is open");
        let design = u.app.places.design;
        let canvas = u.app.places.canvas;
        println!("{width}: gallery {gallery}, design {design}");
        assert!(!gallery.shrink(1.0).intersects(design) && canvas.expand(1.0).contains_rect(design), "{width}: {design} under {gallery} in {canvas}");
        assert!(design.size().max_elem() > 150.0, "{width}: only {design}");
        assert!(gallery.max.x <= width && gallery.max.y <= height, "{width}: {gallery}");
        if width >= 640.0 {
            assert!(gallery.min.x >= u.app.places.style.max.x, "the rail is covered");
        }
        u.key(Key::Escape, Modifiers::NONE);
        u.settle();
        assert_eq!((u.app.canvas.zoom, u.app.canvas.pan), view, "{width}");
    }
}

/// Other eyes are part of "See it in use", and nothing of them is left in the workshop.
#[test]
fn other_eyes_are_in_use() {
    let mut u = User::new(template("arms_england"));
    let ctx = u.ctx.clone();
    commands::run(&mut u.app, &ctx, Action::Eyes);
    u.settle();
    assert!(u.app.in_use.open);
    let at = u.find("Red-blind");
    u.click(at);
    u.settle();
    assert!(!u.restless, "goes on painting");
    assert_eq!(u.app.vision.sight(), crate::vision::Sight::Colors("protan"));
    let at = u.find("Scenes");
    u.click(at);
    let at = u.find("Through other eyes");
    u.click(at);
    u.key(Key::Escape, Modifiers::NONE);
    u.wait(2);
    assert!(!u.app.in_use.open);
}

/// Clicking the open section on the rail closes it, in windows of every width.
#[test]
fn sections_close_with_a_second_click() {
    for width in [1920.0, 1440.0, 800.0] {
        let mut u = User::at(Screen(vec2(width, 900.0), 1.0), template("arms_england"));
        u.app.show_tool(Tool::Look);
        u.settle();
        let (at, before) = (u.app.places.style.center(), u.app.places.canvas.width());
        u.click(at);
        u.settle();
        assert!(!u.app.tool_open && u.app.places.canvas.width() > before + 200.0, "{width}: still open");
        u.click(at);
        u.settle();
        assert!(u.app.tool_open && u.app.tool == Tool::Look, "{width}: does not open again");
        u.app.click_tool(Tool::Start);
        u.settle();
        u.app.click_tool(Tool::Start);
        u.settle();
        assert!(u.app.tool != Tool::Start, "{width}: the designs stay");
    }
}

/// Every slider for a selected thing does something, and what it does goes evenly.
fn sliders(things: Vec<(String, Layer)>) {
    use tabard_core::{motion, render, shapes, RenderOptions};
    let mut bad = vec![];
    let tall = Screen(vec2(1440.0, 2600.0), 1.0);
    let mut u = User::at(tall, Document::default());
    u.app.tool_open = false;
    for (name, layer) in things {
        let mut doc = Document::new("sliders", "heater", Coat::divided("per_pale", vec!["azure".into(), "gules".into()]).with(layer));
        doc.assign_ids();
        let id = doc.coat.layers[0].id;
        u.app.studio.open(doc.clone());
        u.app.studio.select_layer(id);
        u.wait(2);
        u.ctx.enable_accesskit();
        u.frame();
        let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
        u.ctx.disable_accesskit();
        let found: Vec<(String, egui::accesskit::Rect)> = nodes.iter()
            .filter(|(_, n)| n.role() == egui::accesskit::Role::Slider)
            .filter_map(|(_, n)| Some((n.label()?.to_string(), n.bounds()?)))
            .collect();
        if found.is_empty() && !name.starts_with("no sliders") {
            bad.push(format!("{name}: no sliders"));
        }
        for (label, b) in found {
            u.app.studio.doc = doc.clone();
            u.app.studio.select_layer(id);
            u.frame();
            let at = |f: f64| pos2((b.x0 + (b.x1 - b.x0) * f) as f32, (b.y0 + b.y1) as f32 / 2.0);
            u.go(at(0.08));
            u.frame();
            u.button(true);
            u.frame();
            let geom = shapes::geom(&doc.shape);
            let corners = |u: &User| {
                let c = &u.app.studio.doc.coat;
                let (quad, hit) = motion::outline(&u.app.studio.doc, &c.layers[0], c, &geom);
                // Bands are cut off by the edge, and vanish once they are over it.
                let copies = if matches!(c.layers[0].kind, LayerKind::Ordinary(_)) { 0 } else { hit.elements().len() };
                (quad, copies)
            };
            let picture = |u: &User| render(&u.app.studio.doc, &RenderOptions { draft: true, ..Default::default() }).svg;
            let mut last = corners(&u);
            let mut pictures = vec![picture(&u)];
            let mut steps = vec![];
            const N: usize = 28;
            for i in 1..=N {
                u.go(at(0.08 + 0.84 * i as f64 / N as f64));
                u.frame();
                let now = corners(&u);
                if now.1 > 0 && now.1 == last.1 {
                    steps.push(now.0.iter().zip(&last.0).map(|(a, b)| a.distance(*b)).fold(0.0, f64::max));
                }
                last = now;
                if i % 7 == 0 {
                    pictures.push(picture(&u));
                }
            }
            u.button(false);
            u.frame();
            let still = pictures.windows(2).filter(|w| w[0] == w[1]).count();
            if still == pictures.len() - 1 {
                bad.push(format!("{name}: {label} does nothing"));
            } else if still > 1 {
                bad.push(format!("{name}: {label} does nothing over {still} quarters of its way"));
            }
            let (most, sum) = (steps.iter().copied().fold(0.0, f64::max), steps.iter().sum::<f64>());
            // What is strewn over everything loses copies at the edge as others come in.
            if most > 45.0 && most > sum * 0.3 && name != "semy" {
                bad.push(format!("{name}: {label} leaps by {most:.0} of {sum:.0}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn sliders_of_letters_do_something() {
    let paths = tabard_core::text::PATHS.iter().map(|p| p.id);
    sliders(paths.map(|p| (format!("letters {p}"), Layer::text("Raised in memory", "or").at(0.5, 0.5, 0.08).txt(|t| {
        (t.path, t.font) = (p.into(), "futhark".into());
        t.bend = 0.36;
    }))).collect());
}

#[test]
fn sliders_of_charges_do_something() {
    let kinds = tabard_core::arrange::ALL.iter().map(|a| (a.id.to_string(), Layer::charge("mullet", "or").at(0.5, 0.5, 0.6).grp(|g| g.arrangement = tabard_core::Arrangement::of(a.id, 6))));
    sliders(kinds.collect());
}

#[test]
fn sliders_of_bands_do_something() {
    sliders(tabard_core::ordinaries::ALL.iter().map(|o| (o.id.to_string(), Layer::ordinary(o.id, "or"))).collect());
}

#[test]
fn sliders_of_shields_and_drawings_do_something() {
    let inset = Layer::inset("heater", Coat::plain("gules").with(Layer::charge("mullet", "or"))).at(0.5, 0.45, 0.4);
    use tabard_core::{Drawing, Figure};
    let figures = [Figure::Rect { aspect: 1.6, round: 0.2 }, Figure::Star { points: 7, inner: 0.5 }, Figure::Arc { sweep: 200.0, width: 0.3 }, Figure::Ribbon { bend: 0.4, tail: 0.3 }];
    let drawn = figures.map(|figure| (format!("{figure:?}"), Layer::new(LayerKind::Drawing(Drawing { figure, ..Default::default() }))));
    sliders([("an inset".to_string(), inset)].into_iter().chain(drawn).collect());
}

/// A selection of every kind, by name.
fn selections() -> Vec<(&'static str, Document, Option<usize>)> {
    let ring = Layer::text("Raised in memory", "or").at(0.5, 0.5, 0.08).txt(|t| (t.path, t.font, t.bend) = ("circle_full".into(), "futhark".into(), 0.36));
    let one = |l: Layer| {
        let mut d = Document::new("t", "heater", Coat::divided("per_pale", vec!["azure".into(), "gules".into()]).with(Layer::charge("mullet", "argent").at(0.3, 0.3, 0.2)).with(l));
        d.assign_ids();
        d
    };
    vec![
        ("nothing", template("grand_ashcombe"), None),
        ("a charge", one(Layer::charge("lion_rampant", "or")), Some(1)),
        ("a group", one(Layer::charge("mullet", "or").grp(|g| g.arrangement = tabard_core::Arrangement::of("circle", 6))), Some(1)),
        ("a band", one(Layer::ordinary("fess", "or")), Some(1)),
        ("letters", one(ring), Some(1)),
        ("a shield", one(Layer::inset("heater", Coat::plain("gules").with(Layer::charge("mullet", "or"))).at(0.5, 0.45, 0.4)), Some(1)),
        ("a drawing", one(Layer::new(LayerKind::Drawing(Default::default()))), Some(1)),
    ]
}

/// Presses everything there is with a tool open and something selected. Nothing may crash or stay
/// without effect, one step back must undo it, and the design must survive being saved.
fn press_everything(tools: &[Tool], only: impl Fn(&str) -> bool) {
    // These open a window of the system, or end the program.
    const OUTSIDE: [&str; 9] = ["open a file", "import", "from a file", "from a picture", "save", "load", "quit", "picture…", "add a file"];
    let mut bad: Vec<String> = vec![];
    let mut pressed = 0;
    for (what, doc, layer) in selections().into_iter().filter(|s| only(s.0)) {
        for tool in tools {
            let mut u = User::at(Screen(vec2(1440.0, 3600.0), 1.0), doc.clone());
            u.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("open all"), true));
            let place = |u: &mut User| {
                u.go(pos2(700.0, 5.0));
                egui::Popup::close_all(&u.ctx);
                u.ctx.memory_mut(|m| m.stop_text_input());
                u.app.dialog = None;
                u.app.studio.open(doc.clone());
                if let Some(i) = layer {
                    let id = u.app.studio.doc.coat.layers[i].id;
                    u.app.studio.select_layer(id);
                }
                u.app.show_tool(*tool);
                u.app.tool_open = true;
            };
            let controls = |u: &mut User| {
                u.ctx.enable_accesskit();
                u.frame();
                let nodes = u.frame().map(|t| t.nodes).unwrap_or_default();
                u.ctx.disable_accesskit();
                let list: Vec<(String, String, Pos2)> = nodes.iter()
                    .filter(|(_, n)| n.supports_action(egui::accesskit::Action::Click) && !n.is_disabled())
                    // What is chosen already may do nothing.
                    .filter(|(_, n)| n.is_selected() != Some(true) && n.toggled() != Some(egui::accesskit::Toggled::True) || n.role() == egui::accesskit::Role::CheckBox)
                    .filter(|(_, n)| !matches!(n.role(), egui::accesskit::Role::Label | egui::accesskit::Role::ScrollBar | egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput))
                    .filter_map(|(_, n)| {
                        let b = n.bounds()?;
                        let name = n.label().or(n.value()).unwrap_or("?").to_string();
                        Some((name, format!("{:?}", n.role()), pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0)))
                    })
                    .filter(|(n, _, p)| !OUTSIDE.iter().any(|o| n.to_lowercase().contains(o)) && u.ctx.content_rect().contains(*p) && !u.app.places.canvas.contains(*p) && p.y > 50.0
                        // Below that is the status line, and what has yet to be scrolled up from behind it.
                        && p.y < u.app.places.canvas.max.y && if layer.is_some() == (p.x > 900.0) { p.x > 80.0 } else { *tool == Tool::Marks && layer.is_some() && p.x > 80.0 })
                    .collect();
                list
            };
            place(&mut u);
            u.settle();
            let mut list = controls(&mut u);
            // Of long rows of pictures some will do.
            let mut seen = std::collections::HashMap::new();
            list.retain(|(_, role, p)| {
                let n = seen.entry((role.clone(), (p.y / 90.0) as i32, p.x > 900.0)).or_insert(0);
                *n += 1;
                *n <= 4
            });
            // What folds or filters the rest comes last.
            list.sort_by_key(|(_, role, _)| role == "DisclosureTriangle");
            for (name, role, was) in list {
                place(&mut u);
                u.wait(3);
                let now = |u: &mut User| {
                    let mut c = controls(u);
                    c.retain(|c| c.0 == name && c.1 == role);
                    c.into_iter().map(|c| c.2).min_by(|a, b| a.distance(was).total_cmp(&b.distance(was)))
                };
                let mut at = now(&mut u);
                if at.is_none_or(|p| p.distance(was) > 40.0) {
                    // An earlier press left the panel in another state.
                    u = User::at(Screen(vec2(1440.0, 3600.0), 1.0), doc.clone());
                    u.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("open all"), true));
                    place(&mut u);
                    u.settle();
                    at = now(&mut u);
                }
                let Some(at) = at else { continue };
                u.go(at);
                (0..14).for_each(|_| { u.frame(); });
                let (before, look) = (u.app.studio.doc.clone(), u.look);
                let tag = format!("{tool:?} with {what}: {role} {name:?} at {:.0},{:.0}", at.x, at.y);
                std::fs::write(std::env::temp_dir().join(format!("tabard-press-{:?}", std::thread::current().id())), &tag).ok();
                u.click(at);
                u.wait(2);
                (0..12).for_each(|_| { u.frame(); });
                pressed += 1;
                let after = u.app.studio.doc.clone();
                // Those that are in their place already, or show only in a tip or the clipboard.
                const AT_HOME: [&str; 8] = ["Bring forward (])", "Centre from", "Turn. Holds", "Copy it like this", "One colour", "No strips", "Spaces", "All round a circle"];
                let known = AT_HOME.iter().any(|a| name.starts_with(a)) || ["Heater", "Circle", "Ellipse", "Squircle", "All", "Armorial", "Background: Own", "Results", "Famous arms", "Blazon", "Open the blazon"].contains(&name.as_str()) || at.x > 900.0 && at.y < 200.0;
                if after == before && u.look == look && role != "Slider" && !known {
                    bad.push(format!("{tag} does nothing"));
                }
                let text = serde_json::to_string(&after).expect("saves");
                let back: Document = serde_json::from_str(&text).expect("loads");
                if back != after {
                    bad.push(format!("{tag} makes a design that is not the same once saved"));
                }
                if after != before && u.app.dialog.is_none() {
                    egui::Popup::close_all(&u.ctx);
                    u.ctx.memory_mut(|m| m.stop_text_input());
                    u.wait(2);
                    u.key(Key::Z, Modifiers::COMMAND);
                    u.wait(2);
                    if u.app.studio.doc != before {
                        bad.push(format!("{tag} is not undone in one step"));
                    }
                }
            }
        }
    }
    println!("{pressed} controls pressed");
    assert!(bad.is_empty() && pressed > 0, "{} of {pressed}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn everything_for_a_selection_can_be_pressed() {
    press_everything(&[Tool::Shape], |s| s != "nothing");
}

#[test]
fn everything_in_shape_field_and_bands_can_be_pressed() {
    press_everything(&[Tool::Shape, Tool::Field, Tool::Ordinaries, Tool::Charges], |s| s == "nothing");
}

#[test]
fn everything_in_text_draw_and_blazon_can_be_pressed() {
    press_everything(&[Tool::Marks], |s| s == "letters");
    press_everything(&[Tool::Marks, Tool::Draw, Tool::Blazon], |s| s == "nothing");
}

#[test]
fn everything_in_around_style_and_invent_can_be_pressed() {
    press_everything(&[Tool::Around, Tool::Look, Tool::Generate], |s| s == "nothing");
}

#[path = "frames/panels.rs"]
mod in_panels;
mod panels_again;
mod chance;
mod still;
mod output;
mod output_again;
mod locks;
