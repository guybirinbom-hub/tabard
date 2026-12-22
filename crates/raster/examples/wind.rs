//! Every sky and mount in one picture: `wind <design.svg> <out.png> [width] [t]`.

use tabard_raster::wind::{Film, Mount, Scene, Sky};
use tabard_raster::{rasterize, Image, WaveOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [design, out, rest @ ..] = a.as_slice() else { return Err("usage: wind <design.svg> <out.png> [width] [t]".into()) };
    let w: u32 = rest.first().and_then(|s| s.parse().ok()).unwrap_or(480);
    let t: f32 = rest.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.3);
    let h = w * 2 / 3;
    let art = rasterize(&std::fs::read_to_string(design)?, 1200)?;
    let mut page = Image::new(w * 5, h * 2, [255; 4]);
    for (y, (mount, _)) in Mount::ALL.into_iter().enumerate() {
        for (x, (sky, _)) in Sky::ALL.into_iter().enumerate() {
            let scene = Scene { mount, sky, wave: WaveOptions { transparent: false, ..Default::default() } };
            page.draw(&Film::new(&art, &scene, w, h)?.frame(t), x as i64 * w as i64, y as i64 * h as i64);
        }
    }
    std::fs::write(out, page.to_png())?;
    Ok(())
}
