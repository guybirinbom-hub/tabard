//! Where the time goes when a design is drawn:
//!   cargo run --release -p tabard-raster --example time -- [PIXELS] [TEMPLATE|FILE.tabard]... [--style ID]
use std::time::Instant;
use tabard_core::{render, templates, RenderOptions};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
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
    }
}
