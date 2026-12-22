//! Renders mockups of an SVG or PNG-less design: `mockups <design.svg> <out dir> [size] [filter]`.

use tabard_raster::{mockup, rasterize, MockupOptions, MOCKUPS};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [design, out, rest @ ..] = a.as_slice() else { return Err("usage: mockups <design.svg> <out dir> [size] [filter]".into()) };
    let size = rest.first().and_then(|s| s.parse().ok()).unwrap_or(1000);
    let filter = rest.get(1).map_or("", |s| s.as_str());
    let art = rasterize(&std::fs::read_to_string(design)?, 1600)?;
    for m in MOCKUPS.iter().filter(|m| m.id.contains(filter)) {
        let t = std::time::Instant::now();
        let img = mockup(m.id, &art, &MockupOptions { size, ..Default::default() })?;
        println!("{} {:.2}s", m.id, t.elapsed().as_secs_f32());
        std::fs::write(format!("{out}/{}.png", m.id), img.to_png())?;
    }
    Ok(())
}
