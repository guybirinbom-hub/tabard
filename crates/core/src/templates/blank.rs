//! Empty fields in the common formats.

use super::Row;
use crate::model::*;

pub const LIST: &[Row] = &[
    ("blank_shield", "Blank shield", "empty new arms heater", || plain("Blank shield", "heater")),
    ("blank_flag", "Blank flag 2:3", "empty new rectangle", || flag("Blank flag 2:3", 1.5)),
    ("blank_flag_3_5", "Blank flag 3:5", "empty new rectangle", || flag("Blank flag 3:5", 5.0 / 3.0)),
    ("blank_flag_1_2", "Blank flag 1:2", "empty new long", || flag("Blank flag 1:2", 2.0)),
    ("blank_banner", "Blank banner", "empty new hanging gonfalon crossbar", banner),
    ("blank_seal", "Blank seal", "empty new round circle ring stamp", seal),
    ("blank_badge", "Blank badge", "empty new roundel emblem logo", badge),
    ("blank_patch", "Blank patch", "empty new embroidered mission scout", patch),
    ("blank_pennant", "Blank pennant", "empty new triangle sport boat", || plain("Blank pennant", "pennant")),
    ("blank_achievement", "Blank full arms", "empty new helm mantling crest motto", achievement),
];

fn plain(name: &str, shape: &str) -> Document {
    Document::new(name, shape, Coat::plain("argent"))
}

fn flag(name: &str, ratio: f64) -> Document {
    Document::flag(name, ratio, Coat::plain("argent"))
}

fn banner() -> Document {
    let mut d = plain("Blank banner", "banner_pointed");
    d.achievement.hardware =
        Some(Hardware { pole: "crossbar".into(), finial: "ball".into(), cords: true, ..Default::default() });
    d
}

fn seal() -> Document {
    let ring = |r: f64, ink: &str| Layer::ordinary("sun_disc", ink).ord(|o| o.size = r / 0.3);
    let coat = Coat::plain("azure")
        .with(ring(0.345, "or"))
        .with(ring(0.333, "argent"))
        .with(ring_text("YOUR INSTITUTION", "circle_top", 0.38, "or"))
        .with(ring_text("FOUNDED 2026", "circle_bottom", 0.38, "or"));
    Document::new("Blank seal", "circle", coat)
}

fn ring_text(text: &str, path: &str, radius: f64, ink: &str) -> Layer {
    Layer::text(text, ink).at(0.5, 0.5, 0.066).txt(|t| {
        t.path = path.into();
        t.bend = radius;
        t.tracking = 0.1;
    })
}

fn badge() -> Document {
    plain("Blank badge", "hexagon")
}

fn patch() -> Document {
    let mut d = plain("Blank patch", "circle");
    d.style.kind = "patch".into();
    d
}

fn achievement() -> Document {
    let mut d = plain("Blank full arms", "heater");
    d.achievement = Achievement {
        helm: Some(Helm::default()),
        mantling: Some(Mantling::default()),
        motto: Some(Motto { text: "YOUR MOTTO".into(), ..Default::default() }),
        ..Default::default()
    };
    d
}
