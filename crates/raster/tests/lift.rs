//! Lifted layers, moved and put in the light of their new place, against a design drawn anew.

use tabard_core::kurbo::{Point, Shape as _};
use tabard_core::style::{self, Lifting};
use tabard_core::{motion, templates, Arrangement, Coat, CoatStep, Document, Layer, Lift, RenderOptions, Side};
use tabard_raster::{Image, Painter};

/// Colour between four pixels, as graphics cards find it: 0..1, straight, with the share covered.
fn between(i: &Image, x: f64, y: f64) -> [f64; 4] {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let mut o = [0.0; 4];
    for (dx, dy, w) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
        let p = i.pixel(x0 as i64 + dx, y0 as i64 + dy).map(|v| f64::from(v) / 255.0);
        (0..3).for_each(|c| o[c] += p[c] * p[3] * w);
        o[3] += p[3] * w;
    }
    [o[0] / o[3].max(1e-9), o[1] / o[3].max(1e-9), o[2] / o[3].max(1e-9), o[3]]
}

/// What the canvas shows while the layer `id` is being changed by `edit`, and what it shows
/// afterwards: mean difference, 0..255. Also that to the design as it was, for comparison.
fn compare(mut doc: Document, path: &[CoatStep], id: Option<u64>, edit: impl Fn(&mut Layer)) -> (f64, f64) {
    const LONG: u32 = 420;
    let lit = style::lifting(&doc.style.kind) == Lifting::Lit;
    doc.assign_ids();
    let id = id.unwrap_or_else(|| doc.coat_at(path).unwrap().layers.last().unwrap().id);
    let change = |doc: &Document, f: &dyn Fn(&mut Layer)| {
        let mut d = doc.clone();
        f(d.coat_at_mut(path).unwrap().layers.iter_mut().find(|l| l.id == id).unwrap());
        d
    };
    let mut painter = Painter::new();
    let mut draw = |doc: &Document, show: Option<Side>| {
        let lift = show.map(|show| Lift { coat: path.to_vec(), layers: vec![id], show });
        painter.draw(doc, &RenderOptions { lift, ..Default::default() }, LONG, None).unwrap()
    };
    let now = change(&doc, &edit);
    let (want, out) = draw(&now, None);
    let was = draw(&doc, None).0;
    let mut got = draw(&change(&doc, &|l| l.visible = false), None).0;
    let held = draw(&doc, Some(if lit { Side::Held } else { Side::Bare })).0;
    let over: Vec<Image> = if lit { vec![draw(&doc, Some(Side::Over)).0] } else { Side::GREYS.iter().map(|g| draw(&doc, Some(Side::Cast(*g))).0).collect() };

    let sites = motion::sites(&doc, path);
    let m = motion::between(&doc, &now, path, &[id], &sites).unwrap();
    assert!(!m.rough && !m.steps.is_empty());
    let k = f64::from(want.width) / out.view.width();
    for s in &m.steps {
        let back = s.by.inverse();
        for (n, p) in got.rgba.chunks_exact_mut(4).enumerate() {
            let at = |v: usize, from: f64| (v as f64 + 0.5) / k + from;
            let q = Point::new(at(n % want.width as usize, out.view.x0), at(n / want.width as usize, out.view.y0));
            let from = back * q;
            if s.cell.is_some_and(|c| !c.contains(from)) || sites[s.site].cut.iter().any(|c| c.winding(q) == 0) {
                continue;
            }
            let c = between(&held, (from.x - out.view.x0) * k - 0.5, (from.y - out.view.y0) * k - 0.5);
            for i in 0..3 {
                let lies = |o: &Image| f64::from(o.rgba[n * 4 + i]) / 255.0;
                let seen = match over.as_slice() {
                    [black, grey, white] => Side::shaded(c[i], [black, grey, white].map(lies)),
                    [o, ..] => {
                        let a = f64::from(o.rgba[n * 4 + 3]) / 255.0;
                        lies(o) * a + c[i] * (1.0 - a)
                    }
                    [] => c[i],
                };
                p[i] = (seen * c[3] * 255.0 + f64::from(p[i]) * (1.0 - c[3])).round() as u8;
            }
        }
    }
    let off = |a: &Image| {
        let sum: f64 = a.rgba.iter().zip(&want.rgba).map(|(x, y)| f64::from(x.abs_diff(*y)).powi(2)).sum();
        (sum / a.rgba.len() as f64).sqrt()
    };
    (off(&got), off(&was))
}

fn shift(l: &mut Layer) {
    let t = l.transform_mut().unwrap();
    (t.x, t.y) = (t.x + 0.06, t.y + 0.03);
}

fn check(what: &str, (got, was): (f64, f64)) {
    println!("{what}: off by {got:.2}, the old picture by {was:.2}");
    // The light on the layers themselves turns with them.
    let most = if what.starts_with("turned") { 7.0 } else { 3.0 };
    assert!(got < 1.0 || (got < most && got < was / 2.5), "{what}: off by {got:.2}, the old picture by {was:.2}");
}

#[test]
fn moved_layers_look_like_drawn_anew() {
    let arms = |l: Layer| Document::new("t", "heater", Coat::plain("azure").with(l));
    let lion = || arms(Layer::charge("lion_rampant", "or"));
    check("charge", compare(lion(), &[], None, shift));
    check("turned and resized", compare(lion(), &[], None, |l| {
        let t = l.transform_mut().unwrap();
        (t.rotate, t.size, t.flip_x) = (30.0, t.size * 0.8, true);
    }));
    let three = Layer::charge("mullet", "or").grp(|g| g.arrangement = Arrangement::of("rows", 3));
    check("three charges", compare(arms(three), &[], None, shift));

    let mut quartered = Document::new("t", "heater", Coat::divided("quarterly", vec!["azure".into(), "or".into()]));
    quartered.coat.parts[0].coat = Some(Box::new(Coat::plain("gules").with(Layer::charge("lion_rampant", "or").at(0.5, 0.5, 0.8))));
    quartered.coat.parts[1].fill = "or".into();
    check("over the edge of a quarter", compare(quartered, &[CoatStep::Part(0)], None, |l| l.transform_mut().unwrap().x = 0.9));

    let shield = Layer::inset("heater", Coat::plain("gules").with(Layer::charge("mullet", "argent")));
    check("shield on the shield", compare(arms(shield), &[], None, shift));
}

/// Designs with everything around them, text on arcs and other things among them.
#[test]
fn layers_of_templates_move() {
    for id in ["grand_ashcombe", "arms_england", "seal_university", "flag_usa", "club_harbour"] {
        let doc = (templates::get(id).unwrap().build)();
        let Some(n) = doc.coat.layers.iter().rposition(|l| l.visible && l.transform().is_some()) else { panic!("{id}") };
        let mut doc = doc;
        doc.assign_ids();
        let layer = doc.coat.layers[n].id;
        check(id, compare(doc, &[], Some(layer), shift));
    }
}

/// Nothing changes on the screen when a layer is taken up, whatever the style.
#[test]
fn layers_look_the_same_when_lifted() {
    for s in style::ALL.iter().filter(|s| style::lifting(s.id) != Lifting::Never) {
        let arms = Coat::plain("azure").with(Layer::ordinary("chief", "argent")).with(Layer::charge("lion_rampant", "or").at(0.45, 0.5, 0.6)).with(Layer::charge("mullet", "gules").at(0.7, 0.3, 0.25));
        let mut d = Document::new("t", "heater", arms);
        d.style.kind = s.id.into();
        d.assign_ids();
        let id = d.coat.layers[1].id;
        let (off, _) = compare(d, &[], Some(id), |l| l.transform_mut().unwrap().x += 1e-6);
        println!("{}: off by {off:.2}", s.id);
        // Whole stitches along the edge of the layers come out a little differently.
        let most = if s.id == "cross_stitch" { 10.0 } else { 5.0 };
        assert!(off < most, "{} looks different when lifted: off by {off:.2}", s.id);
    }
}
