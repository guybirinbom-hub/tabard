//! A painter that remembers has to give the same pictures as one that knows nothing.
mod designs;

use tabard_core::{Document, Lift, RenderOptions, Rng, Side};
use tabard_raster::{Image, Painter};

/// Largest difference of any channel, as seen on a page.
fn apart(a: &Image, b: &Image) -> i32 {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let seen = |p: &[u8], i: usize| if i == 3 { p[3] as i32 } else { p[i] as i32 * p[3] as i32 / 255 };
    a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)).map(|(a, b)| (0..4).map(|i| (seen(a, i) - seen(b, i)).abs()).max().unwrap()).max().unwrap_or(0)
}

/// Leaves two pictures and their difference where they can be looked at, and tells where that is.
fn show(a: &Image, b: &Image) -> String {
    let dir = std::env::temp_dir();
    let mut diff = a.clone();
    let (mut from, mut to) = ((u32::MAX, u32::MAX), (0, 0));
    for (i, (d, b)) in diff.rgba.chunks_exact_mut(4).zip(b.rgba.chunks_exact(4)).enumerate() {
        let by = (0..4).map(|i| d[i].abs_diff(b[i])).max().unwrap();
        d.copy_from_slice(&[by.saturating_mul(12), by.saturating_mul(12), by.saturating_mul(12), 255]);
        if by > 2 {
            let (x, y) = (i as u32 % a.width, i as u32 / a.width);
            (from, to) = ((from.0.min(x), from.1.min(y)), (to.0.max(x), to.1.max(y)));
        }
    }
    let mut sheet = Image::new(a.width * 3, a.height, [128, 128, 128, 255]);
    for (i, img) in [a, b, &diff].into_iter().enumerate() {
        sheet.draw(img, (i as u32 * a.width) as i64, 0);
    }
    let file = dir.join("tabard-apart.png");
    std::fs::write(&file, sheet.to_png()).unwrap();
    format!("{from:?} to {to:?} of {} x {}, see {}", a.width, a.height, file.display())
}

/// Draws a design that changes again and again, and compares every picture with one drawn afresh.
fn chain(seed: u64, steps: usize, px: u32) -> i32 {
    let mut rng = Rng::new(seed);
    let bases = ["grand_ashcombe", "arms_england", "blank_seal", "club_harbour", "blank_flag", "grand_valdoria", "blank_shield"];
    let mut others: Vec<Document> = bases.iter().map(|b| designs::template(b)).collect();
    others.push(designs::own());
    others.extend((0..6).map(|i| tabard_core::random::generate(&Default::default(), seed * 100 + i)));
    let mut doc = others[seed as usize % others.len()].clone();
    doc.assign_ids();
    let mut painter = Painter::new();
    let mut past = vec![doc.clone()];
    let mut worst = 0;
    for step in 0..steps {
        if step > 0 {
            // Now and then a step back, for which everything is still remembered.
            doc = if rng.chance(0.15) { past[rng.below(past.len())].clone() } else { doc };
            let id = doc.style.kind.clone();
            designs::edit(&mut doc, &others, &mut rng);
            if doc.style.kind == id && rng.chance(0.05) {
                doc.style.kind = rng.pick(tabard_core::style::ALL).id.into();
            }
            doc.assign_ids();
            past.push(doc.clone());
        }
        let lift = rng.chance(0.25).then(|| {
            let layers: Vec<u64> = doc.coat.layers.iter().map(|l| l.id).collect();
            Lift { coat: vec![], layers: layers.into_iter().filter(|_| rng.chance(0.4)).collect(), show: *rng.pick(&[Side::Under, Side::Held, Side::Over]) }
        });
        let opts = RenderOptions { lift, draft: rng.chance(0.1), background: rng.chance(0.9), externals: rng.chance(0.9), ..Default::default() };
        let (a, la) = painter.draw(&doc, &opts, px, None).unwrap();
        let (b, lb) = Painter::new().draw(&doc, &opts, px, None).unwrap();
        assert_eq!(serde_json::to_string(&la).unwrap(), serde_json::to_string(&lb).unwrap(), "seed {seed}, step {step}");
        let by = apart(&a, &b);
        if by > 4 {
            panic!("seed {seed}, step {step}: {by} apart at {}; {opts:?} {:?}", show(&a, &b), doc.style);
        }
        worst = worst.max(by);
    }
    worst
}

#[test]
fn a_changed_design_looks_as_if_drawn_afresh() {
    for seed in 0..14 {
        println!("{seed}: {}", chain(seed, 14, 220));
    }
}

/// The same for much longer: `cargo test --release -p tabard-raster --test painter -- --ignored`.
#[test]
#[ignore]
fn many_changed_designs_look_as_if_drawn_afresh() {
    for seed in 100..148 {
        // Every third picture is large enough to be shared out over the cores.
        println!("{seed}: {}", chain(seed, 40, if seed % 3 == 0 { 800 } else { 300 }));
    }
}

#[test]
fn rows_are_those_of_the_whole_picture() {
    let mut worst = 0;
    for (i, (name, doc)) in designs::all().iter().enumerate().filter(|(i, _)| i % 9 == 0) {
        let px = 300 + i as u32 % 50;
        let mut painter = Painter::new();
        let (whole, _) = painter.draw(doc, &RenderOptions::default(), px, None).unwrap();
        for (from, to) in [(0, 70), (70, 151), (151, 2000)] {
            // Every other time by a painter that has never seen the whole.
            let mut own = Painter::new();
            let p = if i % 2 == 0 { &mut painter } else { &mut own };
            let (part, _) = p.draw(doc, &RenderOptions::default(), px, Some(from..to)).unwrap();
            let (from, to) = (from.min(whole.height), to.min(whole.height));
            assert_eq!((part.width, part.height), (whole.width, to - from), "{name}");
            let wide = whole.width as usize * 4;
            let same = Image { width: part.width, height: part.height, rgba: whole.rgba[from as usize * wide..to as usize * wide].to_vec() };
            let by = apart(&part, &same);
            assert!(by <= 2, "{name}: rows {from} to {to} are {by} apart at {}", show(&part, &same));
            worst = worst.max(by);
        }
    }
    println!("at most {worst} apart");
}
