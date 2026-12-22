use super::*;
use crate::render::{render, RenderOptions};
use crate::util::{self, Info};
use crate::shapes;

const LIMITS: [f64; 5] = [0.0, -3.0, 1e9, f64::NAN, f64::INFINITY];
const REGISTRIES: [(&str, &[Info]); 12] = [
    ("helm", HELMS),
    ("mantling", MANTLINGS),
    ("crown", CROWNS),
    ("surround", CREST_SURROUNDS),
    ("compartment", COMPARTMENTS),
    ("scroll", SCROLLS),
    ("pavilion", PAVILIONS),
    ("behind", BEHINDS),
    ("wreath", WREATHS),
    ("collar", COLLARS),
    ("pole", POLES),
    ("finial", FINIALS),
];

fn doc(shape: &str, achievement: Achievement) -> Document {
    Document { shape: Shape { kind: shape.into(), ..Default::default() }, achievement, ..Default::default() }
}

fn svg(d: &Document) -> String {
    render(d, &RenderOptions::default()).svg
}

fn externals(d: &Document) -> Externals {
    let geom = shapes::geom(&d.shape);
    draw(&mut Ctx::new(d, RenderOptions::default()), &geom)
}

fn check(d: &Document, what: &str) {
    let e = externals(d);
    for s in [e.behind, e.front] {
        assert!(!s.contains("NaN") && !s.contains("inf"), "{what}: bad number in output");
    }
}

fn figure_of(id: &str, scale: f64) -> Figurine {
    Figurine { charge: id.into(), scale, ..Default::default() }
}

/// An achievement with one kind of thing in it.
fn only(registry: &str, id: &str, scale: f64) -> Achievement {
    let kind = id.to_string();
    let mut a = Achievement::default();
    match registry {
        "helm" => a.helm = Some(Helm { kind, scale, ..Default::default() }),
        "mantling" => {
            a.helm = Some(Helm::default());
            a.mantling = Some(Mantling { kind, scale, ..Default::default() });
        }
        "crown" => a.crown = Some(Crown { kind, scale, ..Default::default() }),
        "surround" => a.crest = Some(Crest { figure: figure_of("lion_rampant", scale), between: kind, between_fill: None }),
        "compartment" => {
            a.supporters = Some(Supporters { dexter: Some(figure_of("lion_rampant", scale)), sinister: None });
            a.compartment = Some(Compartment { kind, ..Default::default() });
        }
        "scroll" => a.motto = Some(Motto { kind, scale, ..Default::default() }),
        "pavilion" => a.pavilion = Some(Pavilion { kind, ..Default::default() }),
        "behind" => a.behind = Some(Behind { kind, figure: figure_of("sword", scale) }),
        "wreath" => a.wreath = Some(Wreath { kind, scale, ..Default::default() }),
        "collar" => a.collar = Some(Collar { kind, text: "Honi soit".into(), ..Default::default() }),
        "pole" => a.hardware = Some(Hardware { pole: kind, fringe: true, cords: true, ..Default::default() }),
        _ => a.hardware = Some(Hardware { finial: kind, ..Default::default() }),
    }
    a
}

/// Everything at once.
fn grand(scale: f64) -> Achievement {
    let mut a = only("mantling", "acanthus", scale);
    a.crown = Some(Crown { kind: "crest_coronet".into(), scale, ..Default::default() });
    a.crest = only("surround", "wings", scale).crest;
    a.supporters = Some(Supporters { dexter: Some(figure_of("lion_rampant", scale)), sinister: Some(figure_of("unicorn_rampant", scale)) });
    a.compartment = Some(Compartment::default());
    a.motto = Some(Motto { scale, ..Default::default() });
    a.slogan = Some(Motto { scale, ..Default::default() });
    a.pavilion = Some(Pavilion::default());
    a.behind = Some(Behind::default());
    a.wreath = Some(Wreath { scale, ..Default::default() });
    a.collar = Some(Collar { kind: "garter".into(), text: "Honi soit qui mal y pense".into(), ..Default::default() });
    a.hardware = Some(Hardware { fringe: true, cords: true, ..Default::default() });
    a
}

#[test]
fn every_kind_draws_something_and_survives_any_scale() {
    for (registry, list) in REGISTRIES {
        for info in list {
            let what = format!("{registry} {}", info.id);
            if info.id != "none" {
                let e = externals(&doc("heater", only(registry, info.id, 1.0)));
                assert!(!(e.behind + &e.front).is_empty(), "{what} draws nothing");
                assert!(e.bounds.is_some_and(|b| b.is_finite() && b.area() > 0.0), "{what} has no bounds");
            }
            for v in [0.0, 1e9, f64::NAN] {
                check(&doc("heater", only(registry, info.id, v)), &what);
            }
        }
    }
}

#[test]
fn everything_together_fits_any_shape() {
    for shape in shapes::ALL.iter().step_by(5) {
        check(&doc(shape.id, grand(1.0)), shape.id);
    }
    for v in LIMITS {
        let mut d = doc("flag", grand(v));
        d.shape.ratio = v;
        let s = svg(&d);
        assert!(!s.contains("NaN") && !s.contains("inf"), "{v}: bad number in output");
    }
}

#[test]
fn unknown_ids_and_wild_text_are_harmless() {
    for (registry, _) in REGISTRIES {
        check(&doc("heater", only(registry, "no such thing", 1.0)), registry);
    }
    for text in ["", " ", "\n\t\u{0}", "x", &"MOTTO ".repeat(400), "日本 \u{202e}<&>\""] {
        for kind in SCROLLS {
            let mut a = only("scroll", kind.id, 1.0);
            a.motto.as_mut().unwrap().text = text.into();
            a.collar = Some(Collar { kind: "garter".into(), text: text.into(), badge: "nothing".into(), ..Default::default() });
            check(&doc("heater", a), kind.id);
        }
    }
}

#[test]
fn registries_are_well_formed() {
    for (registry, list) in REGISTRIES {
        for (i, info) in list.iter().enumerate() {
            assert!(info.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{}", info.id);
            assert!(info.name.starts_with(|c: char| c.is_uppercase()), "{registry}: {}", info.name);
            assert!(!info.group.is_empty());
            assert!(list[..i].iter().all(|o| o.id != info.id), "{registry}: {} twice", info.id);
        }
    }
    let d = Achievement { helm: Some(Helm::default()), ..grand(1.0) };
    for (list, id) in [
        (HELMS, d.helm.unwrap().kind),
        (MANTLINGS, Mantling::default().kind),
        (CROWNS, Crown::default().kind),
        (COMPARTMENTS, Compartment::default().kind),
        (SCROLLS, Motto::default().kind),
        (PAVILIONS, Pavilion::default().kind),
        (BEHINDS, Behind::default().kind),
        (WREATHS, Wreath::default().kind),
        (COLLARS, Collar::default().kind),
        (POLES, Hardware::default().pole),
        (FINIALS, Hardware::default().finial),
    ] {
        assert!(util::find(list, &id).is_some(), "default {id} is not registered");
    }
}

#[test]
fn suggested_charges_exist() {
    for id in SUPPORTER_IDS.iter().chain(CREST_IDS).chain(behind_ids()) {
        assert!(charges::get(id).is_some(), "{id}");
    }
}

#[test]
fn nothing_outside_means_no_externals() {
    let e = externals(&doc("heater", Achievement::default()));
    assert!(e.behind.is_empty() && e.front.is_empty() && e.bounds.is_none());
}

#[test]
fn pieces_stack_without_colliding() {
    for shape in ["heater", "flag", "circle", "lozenge"] {
        let d = doc(shape, Achievement::default());
        let field = shapes::geom(&d.shape).rect;
        let bounds = |a: Achievement| externals(&doc(shape, a)).bounds.unwrap();
        let motto = bounds(only("scroll", "straight", 1.0));
        assert!(motto.y0 > field.y1, "{shape}: motto overlaps the field");
        let crown = bounds(only("crown", "royal", 1.0));
        assert!(crown.y1 < field.y0 + 0.1 * field.height() && (crown.center().x - field.center().x).abs() < 1.0, "{shape}: crown {crown:?}");
        let mut a = only("helm", "barred", 1.0);
        a.slogan = Some(Motto::default());
        assert!(bounds(a).y0 < bounds(only("helm", "barred", 1.0)).y0, "{shape}: slogan is not on top");
    }
}

#[test]
fn drawing_is_repeatable() {
    let d = doc("heater", grand(1.0));
    assert_eq!(svg(&d), svg(&d));
}
