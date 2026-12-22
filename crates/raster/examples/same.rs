//! Compares pictures from before and after a change to the drawing code:
//!   cargo run --release -p tabard-raster --example same -- save DIR [PIXELS] [NAME]...
//!   cargo run --release -p tabard-raster --example same -- check DIR [PIXELS] [NAME]...
//! `check` prints the largest and the mean difference, worst first, and puts the pictures that
//! differ most, side by side with their differences, into DIR/worst.
#[path = "../tests/designs/mod.rs"]
mod designs;

use tabard_core::{render, RenderOptions};
use tabard_raster::{rasterize, Image, Painter};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mode, dir) = (args[0].as_str(), std::path::Path::new(&args[1]));
    let px: u32 = args.get(2).map_or(700, |p| p.parse().expect("pixels"));
    let names = args.get(3..).unwrap_or_default();
    std::fs::create_dir_all(dir.join("worst")).unwrap();
    let mut found = vec![];
    for (name, doc) in designs::all() {
        if !names.is_empty() && !names.contains(&name) {
            continue;
        }
        let opts = RenderOptions { pixels: px, ..Default::default() };
        let file = dir.join(format!("{name}.rgba"));
        if mode == "save" {
            let img = rasterize(&render(&doc, &opts).svg, px).unwrap();
            let mut data = [img.width.to_le_bytes(), img.height.to_le_bytes()].concat();
            data.extend(img.rgba);
            std::fs::write(file, data).unwrap();
            continue;
        }
        let Ok(data) = std::fs::read(file) else { continue };
        let side = |i: usize| u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
        let old = Image { width: side(0), height: side(4), rgba: data[8..].to_vec() };
        let way = [("painter", Painter::new().draw(&doc, &opts, px, None).unwrap().0), ("rasterize", rasterize(&render(&doc, &opts).svg, px).unwrap())];
        for (how, new) in way {
            if (old.width, old.height) != (new.width, new.height) {
                println!("{name} {how}: {}x{} became {}x{}", old.width, old.height, new.width, new.height);
                continue;
            }
            let (mut most, mut sum, mut many) = (0, 0u64, 0u64);
            for (a, b) in old.rgba.chunks_exact(4).zip(new.rgba.chunks_exact(4)) {
                let on = |p: &[u8], i: usize| if i == 3 { p[3] as i32 } else { p[i] as i32 * p[3] as i32 / 255 };
                let d = (0..4).map(|i| (on(a, i) - on(b, i)).abs()).max().unwrap();
                most = most.max(d);
                sum += d as u64;
                many += (d > 6) as u64;
            }
            let n = (old.width * old.height) as f64;
            found.push((many as f64 / n, most, sum as f64 / n, name.clone(), how, old.clone(), new));
            found.sort_by(|a, b| (b.0, b.2).partial_cmp(&(a.0, a.2)).unwrap());
            // Pictures only of the worst.
            found.iter_mut().skip(12).for_each(|f| (f.5.rgba, f.6.rgba) = (vec![], vec![]));
        }
    }
    println!("{:<44}{:>10}{:>9}{:>9}", "", "over 6 ‰", "largest", "mean");
    for (i, (many, most, mean, name, how, old, new)) in found.iter().enumerate() {
        println!("{:<44}{:>10.3}{most:>9}{mean:>9.3}", format!("{name} {how}"), many * 1000.0);
        if i < 12 {
            let (w, h) = (old.width, old.height);
            let mut sheet = Image::new(w * 3, h, [128, 128, 128, 255]);
            sheet.draw(old, 0, 0);
            sheet.draw(new, w as i64, 0);
            let diff = old.rgba.chunks_exact(4).zip(new.rgba.chunks_exact(4)).flat_map(|(a, b)| {
                let d = (0..4).map(|i| (a[i] as i32 * a[3] as i32 / 255 - b[i] as i32 * b[3] as i32 / 255).abs()).max().unwrap();
                let v = (d * 12).min(255) as u8;
                [v, v, v, 255]
            }).collect();
            sheet.draw(&Image { width: w, height: h, rgba: diff }, 2 * w as i64, 0);
            std::fs::write(dir.join(format!("worst/{i:02}_{name}_{how}.png")), sheet.to_png()).unwrap();
        }
    }
    if !found.is_empty() {
        let n = found.len() as f64;
        println!("{} pictures; largest {}, mean {:.3}", found.len(), found.iter().map(|f| f.1).max().unwrap(), found.iter().map(|f| f.2).sum::<f64>() / n);
    }
}
