//! Pulls every handle of every kind of thing about, without a window, and watches that nothing
//! leaps, runs ahead of the pointer or fails to come back.

use super::drag::{self, Mode};
use super::{thick, Map};
use crate::app::App;
use crate::preview::Picture;
use eframe::egui::{self, pos2, vec2, Modifiers, Pos2, Vec2};
use tabard_core::kurbo::Shape as _;
use tabard_core::{arrange, motion, ordinaries, render, shapes, text};
use tabard_core::{Arrangement, Coat, Document, Drawing, Figure, Layer, LayerKind, Part, RenderOptions};

const STEPS: usize = 32;

/// One thing on a field, selected, as if it had just been drawn.
fn scene(shape: &str, layer: Layer) -> (App, Map, u64) {
    let mut doc = Document::new("sweep", shape, Coat::plain("azure").with(layer));
    doc.assign_ids();
    let id = doc.coat.layers[0].id;
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    app.studio.open(doc);
    app.studio.select_layer(id);
    app.canvas.snap = false;
    app.canvas.scale = 0.7;
    let output = render(&app.studio.doc, &RenderOptions { draft: true, ..Default::default() });
    let map = Map { origin: pos2(200.0, 100.0), scale: 0.7, view: output.view };
    app.preview.picture = Some(Picture::of(&ctx, output));
    (app, map, id)
}

/// Corners of the frame and points of what is in it, on the screen.
fn points(app: &App, map: Map, id: u64) -> (Vec<Pos2>, Vec<Pos2>) {
    let d = &app.studio.doc;
    let layer = d.coat.layers.iter().find(|l| l.id == id).expect("the layer");
    let (quad, hit) = motion::outline(d, layer, &d.coat, &shapes::geom(&d.shape));
    (drag::unmirrored(layer, quad).iter().map(|p| map.screen(*p)).collect(), hit.elements().iter().filter_map(|e| e.end_point()).map(|p| map.screen(p)).collect())
}

fn area(app: &App, id: u64) -> f64 {
    let d = &app.studio.doc;
    let layer = d.coat.layers.iter().find(|l| l.id == id).expect("the layer");
    motion::outline(d, layer, &d.coat, &shapes::geom(&d.shape)).1.area().abs()
}

fn furthest(a: &[Pos2], b: &[Pos2]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}

/// What is wrong when `layer` is pulled about by every handle it has.
fn trouble(name: &str, shape: &str, layer: &Layer) -> Vec<String> {
    let mut out = vec![];
    let (mut app, map, id) = scene(shape, layer.clone());
    let start = app.studio.doc.clone();
    let Some(outfit) = drag::outfit(&app) else { return vec![format!("{name}: has no frame")] };
    let h = drag::handles(&outfit, map);
    let mut grips: Vec<Pos2> = vec![];
    if outfit.corners {
        grips.extend(h.corners);
        grips.push(h.rotate);
        if outfit.sides && drag::roomy(&h) {
            grips.extend(h.sides);
        }
    }
    if let Some(f) = super::frame::active(&app) {
        grips.extend(thick::grips(&mut app, &f).iter().map(|g| map.screen(f.to_doc * g.at)));
    }
    // Any place where the thing itself can be taken hold of.
    let (_, inside) = points(&app, map, id);
    grips.extend(inside.first().map(|p| *p + vec2(0.5, 0.5)));
    let middle = h.corners[0].lerp(h.corners[2], 0.5);
    let ways = [vec2(1.0, 0.0), vec2(0.0, 1.0)];
    let sites = motion::sites(&start, &[]);
    let group = matches!(&layer.kind, LayerKind::Charges(g) if g.arrangement.kind != "single");
    for at in grips {
        for way in ways {
            if !drag::start(&mut app, at, map, Modifiers::NONE) {
                continue;
            }
            let Some(mode) = app.canvas.drag.as_ref().map(|d| d.mode) else { continue };
            // Out by 60 points, back, and 30 to the other side.
            let path = |i: usize| -> Vec2 {
                let t = i as f32 / STEPS as f32;
                way * (if t < 0.5 { 120.0 * t } else { 60.0 - 180.0 * (t - 0.5) }) * if mode == Mode::Move { 7.0 } else { 1.0 }
            };
            let what = format!("{name}, {mode:?} {way:?}");
            let (mut quad, mut parts) = points(&app, map, id);
            let first = quad.clone();
            let (mut leap, mut inner) = (0.0_f32, 0.0_f32);
            let mut spread = area(&app, id);
            let mut before = app.studio.doc.clone();
            for i in 1..=STEPS {
                let now = at + path(i);
                drag::apply(&mut app, map.doc(now), Modifiers::NONE);
                let (q, p) = points(&app, map, id);
                // Turning and pulling something from near its middle moves the far ends faster.
                let step = (path(i) - path(i - 1)).length();
                let reach = q.iter().chain(&quad).map(|c| c.distance(middle)).fold(1.0, f32::max) / now.distance(middle).min(at.distance(middle)).max(12.0);
                let fair = step * if mode == Mode::Move { 1.0 } else { reach.max(1.0) };
                // Bands are cut off by the edge, so their corners need not go evenly, but their area does.
                // Copies that come in or go out there change the frame of all.
                if matches!(layer.kind, LayerKind::Ordinary(_)) {
                    let area = area(&app, id);
                    let edge = 4.0 * f64::from(map.scale) * 1000.0;
                    inner = inner.max((((area - spread).abs() * f64::from(map.scale).powi(2)) / (edge * f64::from(step))) as f32);
                    spread = area;
                } else if p.len() == parts.len() {
                    leap = leap.max(furthest(&q, &quad) / fair);
                }
                // The outline of a band may begin anywhere, so its points cannot be told apart.
                if p.len() == parts.len() && !matches!(layer.kind, LayerKind::Ordinary(_)) {
                    inner = inner.max(furthest(&p, &parts) / fair);
                }
                (quad, parts) = (q, p);
                // What is shown while a new picture is drawn has to agree with that picture.
                if let (Mode::Corner(_) | Mode::Rotate | Mode::Move, false) = (mode, matches!(layer.kind, LayerKind::Ordinary(_))) {
                    match motion::between(&before, &app.studio.doc, &[], &[id], &sites) {
                        Some(m) if m.rough && i == STEPS / 4 && !group => out.push(format!("{what}: is shown wrong while it moves")),
                        None => out.push(format!("{what}: changes more than itself")),
                        _ => {}
                    }
                }
                before = app.studio.doc.clone();
            }
            if leap > 2.0 {
                out.push(format!("{what}: its frame leaps {leap:.1} times as far as the pointer"));
            }
            if inner > 3.0 {
                out.push(format!("{what}: something in it leaps {inner:.1} times as far as the pointer"));
            }
            drag::apply(&mut app, map.doc(at), Modifiers::NONE);
            let home = furthest(&points(&app, map, id).0, &first);
            if home > 0.5 {
                out.push(format!("{what}: does not come back, off by {home:.1}"));
            }
            // A corner stays under the pointer. Groups keep inside the field, so theirs may lag.
            if let (Mode::Corner(_), true) = (mode, group) {
                let q = |app: &App| points(app, map, id).1;
                let same = q(&app);
                drag::apply(&mut app, map.doc(at + (middle - at) * 0.4), Modifiers::NONE);
                let small = q(&app);
                if small.len() == same.len() && furthest(&small, &same) < 2.0 {
                    out.push(format!("{what}: does nothing"));
                }
            } else if let Mode::Corner(c) = mode {
                let along = (first[c] - middle).normalized() * 40.0;
                let out_there = at + along;
                drag::apply(&mut app, map.doc(out_there), Modifiers::NONE);
                let q = points(&app, map, id).0;
                let off = q[c].distance(first[c] + along);
                if off > 6.0 {
                    out.push(format!("{what}: its corner is {off:.0} away from the pointer"));
                }
            }
            drag::take_back(&mut app);
            if app.studio.doc.coat != start.coat {
                out.push(format!("{what}: is not taken back"));
            }
        }
    }
    out
}

fn check(things: Vec<(String, Layer)>) {
    assert!(!things.is_empty());
    // Letters take no notice of the shape of the field.
    let shapes = |l: &Layer| if matches!(l.kind, LayerKind::Text(_)) { &["heater"][..] } else { &["heater", "flag"] };
    let bad: Vec<String> = things.iter().flat_map(|(n, l)| shapes(l).iter().flat_map(move |s| trouble(&format!("{n} on {s}"), s, l))).collect();
    assert!(bad.is_empty(), "{} of {} things:\n{}", bad.len(), things.len(), bad.join("\n"));
}

fn letters(paths: &[&str]) -> Vec<(String, Layer)> {
    let words = [("Raised in memory of Harald", "futhark"), ("SEMPER\nFIDELIS", "cinzel"), ("A", "cinzel"), ("HAIL ODIN HAIL THOR", "ogham_carved")];
    paths.iter().flat_map(|p| words.iter().flat_map(move |(w, f)| [0.05, 0.12].map(|size| {
        let bend = if p.starts_with("circle") { 0.36 } else { 0.4 };
        (format!("{w:?} {p} {size}"), Layer::text(w, "or").at(0.5, 0.5, size).txt(|t| (t.path, t.font, t.bend) = ((*p).into(), (*f).into(), bend)))
    }))).collect()
}

#[test]
fn letters_on_circles_follow_the_pointer() {
    check(letters(&["circle_full", "circle_top", "circle_bottom"]));
}

#[test]
fn other_letters_follow_the_pointer() {
    let paths: Vec<&str> = text::PATHS.iter().map(|p| p.id).filter(|p| !p.starts_with("circle")).collect();
    check(letters(&paths));
}

#[test]
fn charges_follow_the_pointer() {
    let kinds = arrange::ALL.iter().flat_map(|a| [3, 6].map(|n| {
        let l = Layer::charge("mullet", "or").at(0.5, 0.5, 0.6).grp(|g| g.arrangement = Arrangement::of(a.id, n));
        (format!("{} {n}", a.id), l)
    }));
    let long = ["lion_rampant", "sword"].map(|c| (c.to_string(), Layer::charge(c, "or").at(0.45, 0.55, 0.5)));
    check(kinds.chain(long).collect());
}

#[test]
fn ordinaries_follow_the_pointer() {
    check(ordinaries::ALL.iter().map(|o| (o.id.to_string(), Layer::ordinary(o.id, "or"))).collect());
}

#[test]
fn shields_and_drawings_follow_the_pointer() {
    let mut things: Vec<(String, Layer)> = ["heater", "round", "lozenge"]
        .map(|s| (format!("inset {s}"), Layer::inset(s, Coat::plain("gules").with(Layer::charge("mullet", "or"))).at(0.5, 0.45, 0.4)))
        .into();
    things.extend(figures().into_iter().map(|(n, d)| (n, Layer::new(LayerKind::Drawing(d)))));
    check(things);
}

fn figures() -> Vec<(String, Drawing)> {
    let list = [
        ("rectangle", Figure::Rect { aspect: 1.6, round: 0.2 }),
        ("ellipse", Figure::Ellipse { aspect: 0.7 }),
        ("polygon", Figure::Polygon { sides: 5 }),
        ("star", Figure::Star { points: 7, inner: 0.5 }),
        ("curve", Figure::Path { points: vec![(-0.5, 0.2), (0.0, -0.4), (0.5, 0.3)], closed: false, smooth: true }),
        ("arc", Figure::Arc { sweep: 200.0, width: 0.3 }),
        ("ribbon", Figure::Ribbon { bend: 0.4, tail: 0.3 }),
    ];
    list.map(|(n, figure)| (n.to_string(), Drawing { figure, ..Default::default() })).into()
}

/// With Shift things grow in steps that are small beside the thing itself, from the first one on.
#[test]
fn small_things_do_not_leap_with_shift() {
    for size in [0.03, 0.06, 0.07, 0.7] {
        let ring = Layer::text("Harald", "or").at(0.5, 0.5, size).txt(|t| (t.path, t.bend) = ("circle_full".into(), 0.36));
        for layer in [ring, Layer::charge("mullet", "or").at(0.5, 0.5, size)] {
            let (mut app, map, id) = scene("square", layer);
            let h = drag::handles(&drag::outfit(&app).unwrap(), map);
            let at = h.corners[2];
            assert!(drag::start(&mut app, at, map, Modifiers::SHIFT));
            let now = |app: &App| app.studio.doc.find_layer(id).unwrap().1.transform().unwrap().size;
            drag::apply(&mut app, map.doc(at + vec2(0.1, 0.1)), Modifiers::SHIFT);
            assert!((now(&app) / size - 1.0).abs() < 1e-9, "{size} becomes {}", now(&app));
            let mut last = size;
            for i in 1..=20 {
                drag::apply(&mut app, map.doc(at.lerp(h.corners[0], -0.01 * i as f32)), Modifiers::SHIFT);
                assert!(now(&app) - last < size * 0.11, "{last} becomes {}", now(&app));
                last = now(&app);
            }
            assert!(last > size * 1.2);
        }
    }
}

#[test]
fn mirrored_shields_follow_the_pointer() {
    let arms = || Coat::plain("gules").with(Layer::charge("mullet", "or").at(0.3, 0.3, 0.3));
    let things = [(true, false), (false, true), (true, true)].map(|(x, y)| {
        let mut l = Layer::inset("heater", arms()).at(0.45, 0.45, 0.4);
        let t = l.transform_mut().unwrap();
        (t.flip_x, t.flip_y, t.rotate) = (x, y, 20.0);
        (format!("mirrored {x} {y}"), l)
    });
    check(things.into());
}

/// The handle for turning stays under the pointer inside mirrored arms as well.
#[test]
fn things_in_mirrored_arms_turn_with_the_pointer() {
    let mut l = Layer::inset("square", Coat::plain("gules").with(Layer::charge("sword", "or").at(0.4, 0.5, 0.5))).at(0.5, 0.5, 0.8);
    l.transform_mut().unwrap().flip_x = true;
    let (mut app, map, id) = scene("square", l);
    app.studio.enter(tabard_core::CoatStep::Inset(id));
    let sword = app.studio.coat().layers[0].id;
    app.studio.select_layer(sword);
    let h = drag::handles(&drag::outfit(&app).unwrap(), map);
    let middle = h.corners[0].lerp(h.corners[2], 0.5);
    assert!(middle.x > map.screen(tabard_core::kurbo::Point::new(500.0, 500.0)).x, "it is drawn mirrored");
    assert!(drag::start(&mut app, h.rotate, map, Modifiers::NONE));
    // A quarter turn, from below to the left.
    drag::apply(&mut app, map.doc(middle - vec2(h.rotate.distance(middle), 0.0)), Modifiers::NONE);
    let ctx = egui::Context::default();
    app.preview.picture = Some(Picture::of(&ctx, render(&app.studio.doc, &RenderOptions { draft: true, ..Default::default() })));
    let now = drag::handles(&drag::outfit(&app).unwrap(), map);
    assert!(now.rotate.x < middle.x - 20.0 && (now.rotate.y - middle.y).abs() < 2.0, "{:?} around {middle:?}", now.rotate);
}

/// The handles of a band lie on its edges, also after what is around it was changed.
#[test]
fn grips_follow_the_field_around_them() {
    let mut inner = Coat::plain("gules").with(Layer::ordinary("fess", "or"));
    inner.layers[0].id = 77;
    let (mut app, _, _) = scene("square", Layer::charge("mullet", "or"));
    app.studio.doc.coat.division.kind = "quarterly".into();
    app.studio.doc.coat.parts = vec![Part { coat: Some(Box::new(inner)), ..Default::default() }, Part::default()];
    let grips = |app: &mut App| {
        let f = super::frame::active(app).unwrap();
        thick::grips(app, &f)
    };
    app.studio.select_layer(77);
    let small = grips(&mut app);
    app.studio.doc.coat.division.kind = "per_pale".into();
    let tall = grips(&mut app);
    assert!(small.len() == 2 && tall.len() == 2);
    assert!(small[0].at.distance(tall[0].at) > 50.0, "{small:?} {tall:?}");
}
