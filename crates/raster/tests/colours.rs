//! What the styles make of colours, against what the editor tells about it.

use tabard_core::style::{self, Colours};
use tabard_core::{render, Coat, Document, Layer, RenderOptions};
use tabard_raster::rasterize;

const DYES: [&str; 5] = ["gules", "azure", "vert", "or", "purpure"];

fn picture(d: &Document) -> Vec<[f64; 3]> {
    let img = rasterize(&render(d, &RenderOptions::default()).svg, 200).unwrap();
    img.rgba.chunks_exact(4).map(|p| [0, 1, 2].map(|i| f64::from(p[i]))).collect()
}

/// How far two pictures lie apart in colour alone, and in anything, on average.
fn apart(a: &[[f64; 3]], b: &[[f64; 3]]) -> (f64, f64) {
    let hue = |p: &[f64; 3]| (p[0] - p[1], (p[0] + p[1]) / 2.0 - p[2]);
    let (mut colour, mut all) = (0.0, 0.0);
    for (a, b) in a.iter().zip(b) {
        let (p, q) = (hue(a), hue(b));
        colour += (p.0 - q.0).hypot(p.1 - q.1);
        all += (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f64>();
    }
    (colour / a.len() as f64, all / a.len() as f64)
}

/// The mean of [`apart`] over all pairs of dyes.
fn spread(kind: &str, build: impl Fn(&str) -> Document) -> (f64, f64) {
    let seen: Vec<_> = DYES.iter().map(|c| {
        let mut d = build(c);
        d.style.kind = kind.into();
        picture(&d)
    }).collect();
    let mut sum = (0.0, 0.0, 0.0);
    for i in 0..seen.len() {
        for k in 0..i {
            let (c, a) = apart(&seen[i], &seen[k]);
            sum = (sum.0 + c, sum.1 + a, sum.2 + 1.0);
        }
    }
    (sum.0 / sum.2, sum.1 / sum.2)
}

fn field(c: &str) -> Document {
    Document::new("t", "heater", Coat::plain(c))
}

fn charge(c: &str) -> Document {
    Document::new("t", "heater", Coat::plain("argent").with(Layer::charge("roundel", c).at(0.5, 0.5, 0.9)))
}

#[test]
fn styles_do_with_colours_what_the_editor_says() {
    // As a share of what the flat style makes of the same colours.
    let full = (spread("flat", field).0, spread("flat", charge).0);
    let mut wrong = vec![];
    for s in style::ALL {
        let (f, c) = (spread(s.id, field).0 / full.0, spread(s.id, charge).0 / full.1);
        let told = style::colours(s.id);
        println!("{:<18} field {f:.2} charge {c:.2} {told:?}", s.id);
        let fits = match told {
            Colours::Shown => f > 0.35 && c > 0.35,
            // A bookplate has two inks of its own, one of them red.
            Colours::Own => f < 0.5 && c < 0.5,
            Colours::Lines | Colours::Bare => f < 0.1 && c < 0.1,
            Colours::Field => f > 0.2 && c < 0.2,
            Colours::Glow => f < 0.35 && c > 0.05,
        };
        if !fits {
            wrong.push(format!("{}: field {f:.2} charge {c:.2}, told as {told:?}", s.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn lines_have_the_colour_one_chooses_or_that_of_the_style() {
    for s in style::ALL {
        let all = spread(s.id, |c| {
            let mut d = Document::new("t", "heater", Coat::plain("argent").with(Layer::charge("lion_rampant", "argent")));
            d.style.outline_ink = c.into();
            d
        }).1;
        assert_eq!(all < 0.1, style::has_own_lines(s.id), "{}: {all:.2}", s.id);
    }
}
