//! Pulls every handle of every kind of thing about, without a window, and watches that nothing
//! leaps, runs ahead of the pointer or fails to come back.

use super::drag::{self, Mode};
use super::{thick, Map};
use crate::app::App;
use crate::preview::Picture;
use eframe::egui::{self, pos2, vec2, Modifiers, Pos2, Vec2};
use tabard_core::kurbo::Shape as _;
use tabard_core::{arrange, motion, ordinaries, render, shapes, text};
use tabard_core::{Arrangement, Coat, Document, Drawing, Figure, Layer, LayerKind, RenderOptions};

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
    (quad.iter().map(|p| map.screen(*p)).collect(), hit.elements().iter().filter_map(|e| e.end_point()).map(|p| map.screen(p)).collect())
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
