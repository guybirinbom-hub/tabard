//! Drives the whole app without a window and measures its frames.
//!
//!   cargo test --release -p tabard-app -- --ignored --nocapture frames::
//!
//! Times are processor time of the interface's own thread, so that they say the same on a busy
//! machine.

use crate::app::App;
use crate::{canvas, icons};
use crate::commands::{self, Action};
use crate::panels::{self, Tool};
use eframe::egui::{self, pos2, vec2, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect};
use eframe::App as _;
use std::time::{Duration, Instant};
use tabard_core::{templates, util::Rng, CustomArt, Document, Layer, LayerKind};

const SIZE: egui::Vec2 = vec2(1440.0, 900.0);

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
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    events: Vec<Event>,
    pointer: Pos2,
    spent: Vec<f64>,
    /// Nothing asked for another frame soon.
    sleepy: bool,
}

impl User {
    fn new(doc: Document) -> User {
        let ctx = egui::Context::default();
        let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        app.settings.tour_done = true;
        app.studio.open(doc);
        app.tool = Tool::Look;
        let mut u = User { app, ctx, frame: eframe::Frame::_new_kittest(), time: 0.0, events: vec![], pointer: pos2(700.0, 5.0), spent: vec![], sleepy: false };
        u.settle();
        u
    }

    fn frame(&mut self) -> Option<egui::accesskit::TreeUpdate> {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            time: Some(self.time),
            events: std::mem::take(&mut self.events),
            focused: true,
            max_texture_side: Some(8192),
            ..Default::default()
        };
        let start = worked();
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| app.ui(ui, frame));
        let shapes = std::mem::take(&mut out.shapes);
        let drawn = self.ctx.tessellate(shapes, 1.0);
        self.spent.push(worked() - start);
        drop(drawn);
        self.sleepy = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay > Duration::from_millis(5);
        let tree = out.platform_output.accesskit_update.take();
        out.drop_without_applying_deltas();
        tree
    }

    /// Goes on until every picture is there.
    fn settle(&mut self) {
        let start = Instant::now();
        let mut calm = 0;
        while calm < 20 && start.elapsed() < Duration::from_secs(10) {
            self.frame();
            std::thread::sleep(Duration::from_millis(10));
            calm = if self.sleepy { calm + 1 } else { 0 };
        }
        if calm < 20 {
            println!("still restless after {:?}: {:?}", start.elapsed(), self.ctx.repaint_causes());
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
        // In the top bar, right of the styles.
        self.app.places.style.right_center() + vec2(80.0, 0.0)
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
fn tour(doc: Document) -> (f64, f64) {
    let mut u = User::new(doc);
    let mut worst = (0.0f64, 0.0f64);
    let mut note = |u: &mut User, what: &str| {
        let (median, longest) = u.report(what);
        worst = (worst.0.max(median), worst.1.max(longest));
        u.settle();
    };
    let middle = pos2(740.0, 420.0);
    u.wait(30);
    note(&mut u, "resting");
    u.sweep(middle, 40);
    u.sweep(pos2(1300.0, 700.0), 40);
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
    u.click(pos2(740.0, 60.0));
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
#[ignore = "a measurement, not a check"]
fn time_frames() {
    println!("--- grand_valdoria");
    tour(template("grand_valdoria"));
    println!("--- with a drawing of 4 MB");
    tour(heavy());
}
