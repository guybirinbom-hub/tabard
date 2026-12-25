//! What the app offers has to be seen: every step of these settings changes the picture.

use tabard_core::render::{render, RenderOptions};
use tabard_core::*;

const SHAPES: [&str; 2] = ["heater", "flag"];

fn svg(doc: &Document) -> String {
    render(doc, &RenderOptions::default()).svg
}

fn on(shape: &str, coat: Coat) -> String {
    svg(&Document::new("t", shape, coat))
}

fn divided(kind: &str, change: impl Fn(&mut Division)) -> Coat {
    let mut c = Coat::divided(kind, vec!["azure".into(), "argent".into(), "gules".into()]);
    change(&mut c.division);
    c
}

#[test]
fn every_number_of_pieces_looks_different() {
    let mut same = vec![];
    for i in divisions::ALL.iter().filter(|i| divisions::uses(i.id).count) {
        let (range, step) = divisions::counts(i.id);
        for shape in SHAPES {
            let all: Vec<_> = range.clone().step_by(step as usize).map(|n| (n, on(shape, divided(i.id, |d| d.count = n)))).collect();
            same.extend(all.windows(2).filter(|w| w[0].1 == w[1].1).map(|w| format!("{} on {shape}: {}", i.id, w[1].0)));
        }
    }
    assert!(same.is_empty(), "{same:#?}");
}

#[test]
fn every_shift_of_a_division_looks_different() {
    for i in divisions::ALL.iter().filter(|i| divisions::uses(i.id).offset) {
        let r = divisions::offsets(i.id);
        let at = |f: f64| on("heater", divided(i.id, |d| d.offset = r.start() + f * (r.end() - r.start())));
        for f in [0.0, 0.25, 0.5, 0.75] {
            assert!(at(f) != at(f + 0.25), "{} from {f}", i.id);
        }
    }
}

#[test]
fn the_lines_of_a_division_can_be_seen() {
    let mut wrong = vec![];
    for i in divisions::ALL.iter().filter(|i| divisions::uses(i.id).line) {
        for shape in SHAPES {
            let with = |kind: &str| on(shape, divided(i.id, |d| d.line.kind = kind.into()));
            let plain = with("plain");
            let offered = lines::ALL.iter().filter(|l| l.id != "plain" && divisions::takes_line(&divided(i.id, |_| ()).division, l.id));
            wrong.extend(offered.filter(|l| with(l.id) == plain).map(|l| (i.id, shape, l.id)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn bands_repeat_no_further_than_it_shows() {
    let mut same = vec![];
    for i in ordinaries::ALL.iter().filter(|i| ordinaries::supports(i.id).count) {
        let at = |count: u32| {
            let mut l = Layer::ordinary(i.id, "or");
            if let LayerKind::Ordinary(o) = &mut l.kind {
                o.count = count;
            }
            on("heater", Coat::plain("azure").with(l))
        };
        same.extend((2..ordinaries::supports(i.id).most_count).filter(|n| at(*n) == at(n + 1)).map(|n| (i.id, n)));
    }
    assert!(same.is_empty(), "{same:?}");
}

#[test]
fn the_proportions_of_shapes_matter_to_the_end() {
    let of = |kind: &str, change: &dyn Fn(&mut Shape)| {
        let mut d = Document::new("t", kind, Coat::plain("azure"));
        change(&mut d.shape);
        svg(&d)
    };
    for i in shapes::ALL.iter().filter(|i| shapes::resizable(i.id)) {
        let r = shapes::ratios(i.id);
        assert!(of(i.id, &|s| s.ratio = *r.end()) != of(i.id, &|s| s.ratio = r.end() * 0.98), "{}", i.id);
        assert!(of(i.id, &|s| s.ratio = *r.start()) != of(i.id, &|s| s.ratio = r.start() * 1.02), "{}", i.id);
    }
    let mut same = vec![];
    for i in shapes::ALL.iter().filter(|i| shapes::has_param(i.id).is_some()) {
        let r = shapes::params(i.id);
        let at = |v: f64| of(i.id, &|s| s.param = v);
        // Some count teeth, of which there can be few.
        if at(*r.end()) == at(r.end() - 0.09) || at(*r.start()) == at(r.start() + 0.09) {
            same.push(i.id);
        }
    }
    assert!(same.is_empty(), "{same:?}");
}

#[test]
fn richness_is_offered_where_it_changes_designs() {
    for t in random::THEMES {
        let recipe = |complexity: f64| random::Recipe { theme: t.id.into(), complexity, ..Default::default() };
        let differs = (0..12).any(|seed| random::generate(&recipe(0.0), seed) != random::generate(&recipe(1.0), seed));
        assert_eq!(random::takes_richness(&recipe(0.5)), differs, "{}", t.id);
        for shape in ["heater", "circle"] {
            let recipe = |achievement: bool| random::Recipe { theme: t.id.into(), shape: shape.into(), achievement, complexity: 0.6, ..Default::default() };
            let differs = (0..12).any(|seed| random::generate(&recipe(false), seed) != random::generate(&recipe(true), seed));
            assert_eq!(random::takes_achievement(&recipe(false)), differs, "{} on {shape}", t.id);
        }
    }
}

#[test]
fn a_figure_behind_the_shield_can_be_resized() {
    for charge in ["rose", "lion_rampant", "feather", "sword"] {
        let at = |scale: f64| {
            let mut d = Document::new("t", "heater", Coat::plain("azure"));
            let figure = Figurine { scale, ..Figurine::new(charge, "or") };
            d.achievement.behind = Some(Behind { kind: "saltire".into(), figure });
            svg(&d)
        };
        assert!(at(0.6) != at(1.0) && at(1.0) != at(1.8), "{charge}");
    }
}

/// Every style on a shield and on a flag, plain and with a mark.
fn in_every_style() -> Vec<Document> {
    let coats = [Coat::plain("azure"), Coat::plain("azure").with(Layer::charge("lion_rampant", "or"))];
    let docs = coats.iter().flat_map(|c| SHAPES.map(|s| Document::new("t", s, c.clone())));
    let mut out = vec![];
    for d in docs {
        for kind in style::ALL {
            let mut d = d.clone();
            d.style.kind = kind.id.into();
            out.push(d);
        }
    }
    out
}

fn changes(d: &Document, change: impl Fn(&mut Style)) -> bool {
    let mut other = d.clone();
    change(&mut other.style);
    svg(d) != svg(&other)
}

fn told(d: &Document) -> String {
    format!("{} on {}, {} marks, frame {}, texture {}", d.style.kind, d.shape.kind, d.coat.layers.len(), d.style.frame, d.style.texture)
}

#[test]
fn grain_is_offered_where_it_shows() {
    let mut wrong = vec![];
    for mut d in in_every_style() {
        for texture in ["none", "halftone"] {
            d.style.texture = texture.into();
            // Engraving moves a few hairs that nobody sees.
            if changes(&d, |s| s.seed += 1) != style::has_grain(&d.style) && d.style.kind != "engraving" {
                wrong.push(told(&d));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn colours_and_lines_of_the_frame_are_offered_where_they_show() {
    let mut wrong = vec![];
    for mut d in in_every_style().into_iter().filter(|d| d.coat.layers.is_empty()) {
        for frame in ["auto", "none", "line", "rule", "lead", "hem", "rope"] {
            d.style.frame = frame.into();
            if !style::frame_takes_colour(&d) && changes(&d, |s| s.frame_ink = "vert".into()) {
                wrong.push(format!("colour: {}", told(&d)));
            }
            if frame == "rope" && !changes(&d, |s| s.frame_ink = "vert".into()) && style::colours(&d.style.kind) == style::Colours::Shown {
                wrong.push(format!("no colour: {}", told(&d)));
            }
            if !style::has_lines(&d) && changes(&d, |s| s.outline = 3.0) {
                wrong.push(format!("weight: {}", told(&d)));
            }
            if !style::has_lines(&d) && !style::has_inked_detail(&d) && changes(&d, |s| s.outline_ink = "vert".into()) {
                wrong.push(format!("line colour: {}", told(&d)));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_page_of_its_own_is_offered_where_there_is_one() {
    for d in in_every_style().into_iter().filter(|d| d.coat.layers.is_empty()) {
        let mut clear = d.clone();
        clear.background.transparent = true;
        assert_eq!(svg(&d) != svg(&clear), style::has_page(&d.style.kind), "{}", told(&d));
    }
}
