//! Where the time goes when a design is drawn:
//!   cargo run --release -p tabard-raster --example time -- [PIXELS] [TEMPLATE|FILE.tabard]... [--style ID]
use std::time::Instant;
use tabard_core::{render, templates, Document, Fill, Layer, LayerKind, Lift, RenderOptions, Side, Tincture};
use tabard_raster::Painter;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut lines = vec![];
    let style = args.iter().position(|a| a == "--style").map(|i| args.drain(i..=i + 1).nth(1).expect("a style"));
    let px: u32 = if args.is_empty() { 1280 } else { args.remove(0).parse().expect("pixels") };
    println!("{:<24}{:>9}{:>9}{:>9}{:>9}{:>9}{:>9}", "", "SVG kB", "layout", "parse", "raster", "draft", "¼ size");
    for a in &args {
        let mut doc = templates::all().iter().find(|t| t.id == a).map(|t| (t.build)()).unwrap_or_else(|| serde_json::from_str(&std::fs::read_to_string(a).expect("file")).expect("design"));
        if let Some(s) = &style {
            doc.style.kind = s.clone();
        }
        let time = |draft: bool, px: u32| {
            let mut best = [f64::MAX; 3];
            let mut kb = 0;
            for _ in 0..4 {
                let t = Instant::now();
                let out = render(&doc, &RenderOptions { pixels: px, draft, ..Default::default() });
                let a = t.elapsed();
                let svg = tabard_raster::Svg::parse(&out.svg).unwrap();
                let b = t.elapsed();
                svg.draw(px).unwrap();
                let c = t.elapsed();
                let ms = [a, b - a, c - b].map(|d| d.as_secs_f64() * 1e3);
                (0..3).for_each(|i| best[i] = best[i].min(ms[i]));
                kb = out.svg.len() / 1024;
            }
            (kb, best)
        };
        let (kb, full) = time(false, px);
        let sum = |t: (usize, [f64; 3])| t.1.iter().sum::<f64>();
        println!("{a:<24}{kb:>9}{:>9.1}{:>9.1}{:>9.1}{:>9.1}{:>9.1}", full[0], full[1], full[2], sum(time(true, px)), sum(time(false, px / 4)));
        for px in [px, px / 2] {
            lines.push(format!("{:<24}{}", format!("{a} {px}"), edits(&doc, px).map(|t| format!("{t:>9.1}")).concat()));
        }
    }
    println!("\n{:<24}{}", "painter", ["first", "same", "move", "colour", "field", "lift", "drop", "outside", "back"].map(|n| format!("{n:>9}")).concat());
    println!("{}", lines.join("\n"));
}

/// Milliseconds for the first picture of a design and for those after changes to it.
fn edits(doc: &Document, px: u32) -> [f64; 9] {
    let mut doc = doc.clone();
    if !matches!(doc.coat.layers.last().map(|l| &l.kind), Some(LayerKind::Charges(_))) {
        doc.coat.layers.push(Layer::charge("lion_rampant", "or").at(0.4, 0.5, 0.4));
    }
    doc.assign_ids();
    let mut best = [f64::MAX; 9];
    let options = RenderOptions::default();
    let last = doc.coat.layers.last().map(|l| l.id);
    for round in 0..5 {
        let mut p = Painter::new();
        let mut step = 0;
        let mut draw = |doc: &Document, sides: &[Option<Side>]| {
            let t = Instant::now();
            for show in sides {
                let lift = show.map(|show| Lift { coat: vec![], layers: last.into_iter().collect(), show });
                p.draw(doc, &RenderOptions { lift, ..options.clone() }, px, None).unwrap();
            }
            best[step] = best[step].min(t.elapsed().as_secs_f64() * 1e3);
            step += 1;
        };
        let mut d = doc.clone();
        let k = 0.01 * (round + 1) as f64;
        draw(&d, &[None]);
        draw(&d, &[None]);
        shift(&mut d, k);
        draw(&d, &[None]);
        if let Some(LayerKind::Charges(g)) = d.coat.layers.last_mut().map(|l| &mut l.kind) {
            g.fill = Fill::from(Tincture::Vert);
        }
        draw(&d, &[None]);
        d.coat.parts[0].fill = Fill::from(Tincture::Purpure);
        d.coat.parts[0].coat = None;
        draw(&d, &[None]);
        draw(&d, &[Some(Side::Under), Some(Side::Held), Some(Side::Over)]);
        shift(&mut d, k);
        draw(&d, &[None]);
        if let Some(m) = &mut d.achievement.motto {
            m.text = format!("Round {round}");
        } else {
            d.achievement.motto = Some(tabard_core::Motto { text: format!("Round {round}"), ..Default::default() });
        }
        draw(&d, &[None]);
        d.achievement = doc.achievement.clone();
        draw(&d, &[None]);
    }
    best
}

fn shift(d: &mut Document, by: f64) {
    if let Some(LayerKind::Charges(g)) = d.coat.layers.last_mut().map(|l| &mut l.kind) {
        g.transform.x += by;
    }
}
