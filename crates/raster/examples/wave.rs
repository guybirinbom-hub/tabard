//! Animated flag: `wave <design.svg> <out.gif> [width] [frames] [wind]`, plus a strip of frames as PNG.

use tabard_raster::{rasterize, to_gif, wave_frames, Image, WaveOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [design, out, rest @ ..] = a.as_slice() else { return Err("usage: wave <design.svg> <out.gif> [width] [frames] [wind]".into()) };
    let num = |i: usize, d: f32| rest.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (w, frames) = (num(0, 480.0) as u32, num(1, 24.0) as u32);
    let art = rasterize(&std::fs::read_to_string(design)?, 1200)?;
    let start = std::time::Instant::now();
    let opts = WaveOptions { wind: num(2, 0.85), transparent: false, ..Default::default() };
    let list = wave_frames(&art, frames, w, w * 3 / 4, &opts)?;
    println!("{frames} frames {:.2}s", start.elapsed().as_secs_f32());
    let gif = to_gif(&list, 20.0)?;
    println!("gif {} kB {:.2}s", gif.len() / 1000, start.elapsed().as_secs_f32());
    std::fs::write(out, gif)?;
    let shown: Vec<&Image> = list.iter().step_by((list.len() / 8).max(1)).take(8).collect();
    let (fw, fh) = (shown[0].width, shown[0].height);
    let mut strip = Image::new(fw * 4, fh * 2, [255; 4]);
    for (i, f) in shown.iter().enumerate() {
        strip.draw(f, (i as u32 % 4 * fw) as i64, (i as u32 / 4 * fh) as i64);
    }
    std::fs::write(format!("{out}.png"), strip.to_png())?;
    Ok(())
}
