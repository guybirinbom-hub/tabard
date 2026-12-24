//! Encoders are checked by decoding their output, scenes by drawing them with hostile input.

use std::io::Cursor;
use tabard_core::{render, Coat, Document, Layer, RenderOptions};
use tabard_raster::*;

fn svg() -> String {
    let mut d = Document::flag("Test", 1.5, Coat::plain("azure").with(Layer::charge("mullet", "or").at(0.5, 0.5, 0.7)));
    d.background.fill = None;
    render(&d, &RenderOptions { background: false, ..Default::default() }).svg
}

/// Half transparent disc and opaque stripes.
fn sample(w: u32, h: u32) -> Image {
    let mut i = Image::new(w, h, [0; 4]);
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = (n as u32 % w, n as u32 / w);
        let inside = (x as f32 / w as f32 - 0.5).hypot(y as f32 / h as f32 - 0.5) < 0.45;
        p.copy_from_slice(&match (inside, x * 3 / w) {
            (false, _) => [0; 4],
            (_, 0) => [170, 30, 30, 255],
            (_, 1) => [240, 235, 220, 255],
            _ => [30, 50, 120, 200],
        });
    }
    i
}

fn quick() -> MockupOptions {
    MockupOptions { size: 128, ..Default::default() }
}

#[test]
fn draws_at_the_requested_size() {
    let s = Svg::parse(&svg()).unwrap();
    let a = s.draw(300).unwrap();
    assert_eq!(a.width.max(a.height), 300);
    assert_eq!(a, rasterize(&svg(), 300).unwrap());
    let b = rasterize_fit(&svg(), 100, 200).unwrap();
    assert_eq!((b.width, b.height), (100, 200));
    assert_eq!(b.pixel(50, 5)[3], 0);
    assert!(b.pixel(50, 100)[3] > 250);
    assert!(Svg::parse("<svg").is_err());
}

#[test]
fn refuses_pictures_that_do_not_fit_in_memory() {
    let blur = "<filter id='f'><feGaussianBlur stdDeviation='1'/></filter>";
    let nested = format!("<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'>{blur}{}<rect width='9' height='9'/>{}</svg>", "<g filter='url(#f)'>".repeat(9), "</g>".repeat(9));
    assert!(rasterize(&nested, MAX_SIDE).unwrap_err().contains("memory"));
}

#[test]
fn png_round_trip() {
    for (img, dpi) in [(sample(41, 30), None), (Image::new(9, 5, [1, 2, 3, 255]), Some(300.0))] {
        for small in [false, true] {
            let file = img.to_png_with(&PngOptions { dpi, small });
            let mut d = png::Decoder::new(Cursor::new(&file));
            d.set_transformations(png::Transformations::ALPHA);
            let mut r = d.read_info().unwrap();
            let ppu = r.info().pixel_dims.map(|p| p.xppu);
            assert_eq!(ppu, dpi.map(|_| 11811));
            let mut buf = vec![0; r.output_buffer_size().unwrap()];
            r.next_frame(&mut buf).unwrap();
            assert_eq!(buf, img.rgba);
        }
    }
}

#[test]
fn webp_round_trip() {
    let img = sample(37, 52);
    let file = img.to_webp().unwrap();
    let mut d = image_webp::WebPDecoder::new(Cursor::new(&file)).unwrap();
    assert_eq!(d.dimensions(), (37, 52));
    let mut buf = vec![0; d.output_buffer_size().unwrap()];
    d.read_image(&mut buf).unwrap();
    assert_eq!(buf, img.rgba);
}

#[test]
fn jpeg_has_background_and_density() {
    let file = sample(40, 30).to_jpeg(&JpegOptions { background: [250, 250, 250], dpi: Some(300.0), ..Default::default() }).unwrap();
    assert_eq!(&file[..3], [0xff, 0xd8, 0xff]);
    // JFIF: unit 1 = dots per inch, then the density.
    assert_eq!(&file[13..18], [1, 1, 44, 1, 44]);
    // resvg brings a decoder.
    let encoded = tabard_base64(&file);
    let shown = rasterize(&format!("<svg xmlns='http://www.w3.org/2000/svg' width='40' height='30'><image width='40' height='30' href='data:image/jpeg;base64,{encoded}'/></svg>"), 40).unwrap();
    let near = |a: [u8; 4], b: [u8; 3]| (0..3).all(|i| a[i].abs_diff(b[i]) < 12);
    assert!(near(shown.pixel(1, 1), [250, 250, 250]) && near(shown.pixel(8, 15), [170, 30, 30]));
}

fn tabard_base64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let v = c.iter().fold(0u32, |v, b| v << 8 | *b as u32) << (8 * (3 - c.len()));
        (0..4).for_each(|i| out.push(if i <= c.len() { A[(v >> (18 - 6 * i)) as usize & 63] as char } else { '=' }));
    }
    out
}

#[test]
fn icons_hold_every_size() {
    let s = Svg::parse(&svg()).unwrap();
    let ico = to_ico(&s).unwrap();
    assert_eq!(&ico[..6], [0, 0, 1, 0, 6, 0]);
    for e in ico[6..6 + 16 * 6].chunks_exact(16) {
        let (len, at) = (u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize, u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize);
        let r = png::Decoder::new(Cursor::new(&ico[at..at + len])).read_info().unwrap();
        assert_eq!(r.info().width as u8, e[0]);
    }
    let mut asked = Vec::new();
    to_ico_with(|n| {
        asked.push(n);
        &s
    })
    .unwrap();
    assert_eq!(asked, [16, 24, 32, 48, 64, 256], "each size may have a drawing of its own");
    let icns = to_icns(&s).unwrap();
    assert_eq!(&icns[..4], b"icns");
    assert_eq!(u32::from_be_bytes(icns[4..8].try_into().unwrap()) as usize, icns.len());
    let sizes: Vec<_> = icon_set(&s).unwrap().iter().map(|(n, i)| (*n, i.width, i.height)).collect();
    assert_eq!(sizes, ICON_SIZES.map(|n| (n, n, n)));
}

#[test]
fn gif_round_trip() {
    let design = rasterize(&svg(), 200).unwrap();
    for transparent in [false, true] {
        let frames = wave_frames(&design, 4, 120, 90, &WaveOptions { transparent, ..Default::default() }).unwrap();
        assert_eq!(frames[0].pixel(119, 89)[3] == 0, transparent);
        let file = to_gif(&frames, 12.5).unwrap();
        let mut o = gif::DecodeOptions::new();
        o.set_color_output(gif::ColorOutput::RGBA);
        let mut d = o.read_info(Cursor::new(&file)).unwrap();
        assert_eq!((d.width(), d.height()), (120, 90));
        let mut n = 0;
        while let Some(f) = d.read_next_frame().unwrap() {
            assert_eq!(f.delay, 8);
            if n == 0 {
                // Close to the source in the middle of the flag.
                let (i, p) = ((45 * 120 + 40) * 4, frames[0].pixel(40, 45));
                assert!((0..3).all(|c| f.buffer[i + c].abs_diff(p[c]) < 24), "{:?} {p:?}", &f.buffer[i..i + 4]);
            }
            n += 1;
        }
        assert_eq!(n, 4);
    }
    assert!(to_gif(&[], 10.0).is_err());
    assert!(to_gif(&[Image::new(2, 2, [0; 4]), Image::new(3, 2, [0; 4])], 10.0).is_err());
}

#[test]
fn pdf_pages() {
    let page = |f: &[u8]| -> Vec<i32> {
        let text = String::from_utf8_lossy(f).into_owned();
        let (_, rest) = text.split_once("/MediaBox [").unwrap();
        rest.split_once(']').unwrap().0.split(' ').map(|v| v.parse::<f32>().unwrap().round() as i32).collect()
    };
    let a4 = to_pdf(&svg(), &PdfOptions { page: PageSize::A4, title: "Größe".into(), dpi: 40.0, ..Default::default() }).unwrap();
    assert!(a4.starts_with(b"%PDF-"));
    // The flag is wide, so the page lies on its side.
    assert_eq!(page(&a4), [0, 0, 842, 595]);
    let fit = to_pdf(&svg(), &PdfOptions { width_mm: 254.0, dpi: 40.0, ..Default::default() }).unwrap();
    assert_eq!(page(&fit)[2], 720);
    let odd = PdfOptions { page: PageSize::Custom(f32::NAN, 1e9), margin_mm: f32::INFINITY, dpi: -1.0, ..Default::default() };
    assert!(page(&to_pdf(&svg(), &odd).unwrap()).iter().all(|v| (0..=14_400).contains(v)));
    assert!(to_pdf("nonsense", &PdfOptions::default()).is_err());
}

#[test]
fn pixel_art_uses_few_colours_and_square_blocks() {
    let img = pixelate(&rasterize(&svg(), 320).unwrap(), 32, 4);
    assert_eq!(img.width, 320);
    let mut seen: Vec<_> = img.pixels().filter(|p| p[3] > 0).collect();
    seen.sort();
    seen.dedup();
    assert!(seen.len() <= 4);
    assert!((0..10).all(|i| img.pixel(100 + i, 100 + i) == img.pixel(100, 100)));
}

#[test]
fn colour_tools() {
    let mut img = Image::new(30, 10, [200, 20, 20, 255]);
    img.draw(&Image::new(10, 10, [20, 20, 200, 255]), 0, 0);
    img.draw(&Image::new(3, 10, [0; 4]), 0, 0);
    let c = dominant_colors(&img, 5);
    assert_eq!(c.iter().map(|s| s.rgb).collect::<Vec<_>>(), [[200, 20, 20], [20, 20, 200]]);
    assert!((c[0].share - 2.0 / 3.0).abs() < 0.01);
    let g = to_grey(&img);
    assert!(g.pixels().all(|p| p[0] == p[1] && p[1] == p[2]));
    // Grey stays grey for everyone.
    for v in VISIONS {
        let p = simulate(&Image::new(1, 1, [128, 128, 128, 77]), v.id).pixel(0, 0);
        assert!((0..3).all(|i| p[i].abs_diff(128) <= 1) && p[3] == 77, "{} {p:?}", v.id);
    }
    assert_eq!(simulate(&img, "?"), img);
}

#[test]
fn wave_is_pinned_seamless_and_finite() {
    let o = WaveOptions::default();
    for i in 0..=10 {
        let v = i as f32 / 10.0;
        let (dx, dy, _) = wave(0.0, v, 0.3, &o);
        assert!(dx.abs() < 1e-4 && dy.abs() < 1e-4, "the hoist moves: {dx} {dy}");
        let (a, b) = (wave(0.8, v, 0.0, &o), wave(0.8, v, 0.99999, &o));
        assert!((a.0 - b.0).abs() < 1e-2 && (a.1 - b.1).abs() < 1e-2);
    }
    let odd = [0.0, -1.0, 1e9, f32::NAN, f32::INFINITY];
    for a in odd {
        for b in odd {
            let o = WaveOptions { wind: a, amplitude: b, aspect: a, ..Default::default() };
            let (x, y, s) = wave(b, a, b, &o);
            assert!(x.is_finite() && y.is_finite() && (0.0..=2.0).contains(&s), "{a} {b}: {x} {y} {s}");
        }
    }
}

#[test]
fn every_scene_accepts_odd_designs() {
    let odd = [
        Image::new(1, 1, [255; 4]),
        Image::new(300, 1, [10, 200, 30, 255]),
        Image::new(2, 200, [0, 0, 0, 255]),
        sample(60, 40),
    ];
    for m in MOCKUPS {
        for (i, d) in odd.iter().enumerate() {
            let o = MockupOptions { text: if i % 2 == 0 { "W".repeat(5000) } else { "\u{0}<&\"".into() }, seed: u32::MAX, color: Some([0; 3]), ..quick() };
            let img = mockup(m.id, d, &o).unwrap();
            assert_eq!(img.width.max(img.height), 128, "{}", m.id);
            assert!(img.is_valid() && img.is_opaque(), "{}", m.id);
        }
        assert!(mockup(m.id, &Image::new(20, 20, [9, 9, 9, 0]), &quick()).is_err());
    }
    for broken in [Image::new(0, 0, [0; 4]), Image { width: 9, height: 9, rgba: vec![] }] {
        assert!(mockup("coin", &broken, &quick()).is_err());
        assert!(broken.to_jpeg(&JpegOptions::default()).is_err() && broken.to_webp().is_err());
        assert!(!broken.to_png().is_empty());
        assert_eq!(pixelate(&broken, 0, 0), broken);
        assert!(dominant_colors(&broken, 3).is_empty());
    }
}

#[test]
fn scenes_are_registered_well_and_repeatable() {
    assert!(MOCKUPS.len() >= 16);
    let mut ids: Vec<_> = MOCKUPS.iter().map(|m| m.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), MOCKUPS.len());
    assert!(ids.iter().all(|i| i.chars().all(|c| c.is_ascii_lowercase() || c == '_')));
    let d = sample(60, 40);
    assert_eq!(mockup("coin", &d, &quick()).unwrap(), mockup("coin", &d, &quick()).unwrap());
    // Size is clamped, and unknown kinds still show something.
    assert_eq!(mockup("?", &d, &MockupOptions { size: 0, ..Default::default() }).unwrap().width, 128);
}

#[test]
fn pictures_are_placed_inside_the_circle() {
    let svg = Svg::parse(&svg()).unwrap();
    let round = placed(&svg, 200, 200, 1.0, true, Some([1, 2, 3])).unwrap();
    assert!(round.is_opaque());
    assert_eq!(round.pixel(2, 2), [1, 2, 3, 255]);
    let fg = |x: i64, y: i64| round.pixel(x, y) != [1, 2, 3, 255];
    // The corners of a 3:2 flag touch the circle.
    assert!(fg(100, 100) && fg(22, 50) && !fg(12, 40));
    let full = placed(&svg, 300, 200, 1.0, false, None).unwrap();
    assert!(full.pixel(3, 3)[3] > 200 && full.pixel(296, 196)[3] > 200);
    assert!(placed(&svg, 0, 0, f32::NAN, true, None).is_ok());
}

#[test]
fn looks_change_only_what_they_say() {
    use tabard_core::{Achievement, Fill, Motto};
    let mut d = Document::new("Test", "heater", Coat::plain("azure").with(Layer::charge("mullet", "or")));
    d.achievement = Achievement { motto: Some(Motto::default()), ..Default::default() };
    d.background.fill = Some(Fill::from("argent"));
    let draw = |l: &Look| rasterize(&l.svg(&d), 200).unwrap();
    let whole = draw(&Look::default());
    assert_eq!(whole, rasterize(&render(&d, &RenderOptions::default()).svg, 200).unwrap());
    assert!(whole.is_opaque());
    assert_eq!(draw(&Look { page: Page::Clear, ..Default::default() }).pixel(1, 1)[3], 0);
    assert_eq!(draw(&Look { page: Page::Color([9, 8, 7]), ..Default::default() }).pixel(1, 1), [9, 8, 7, 255]);
    let bare = draw(&Look { externals: false, ..Default::default() });
    assert_ne!((bare.width, bare.height), (whole.width, whole.height));
    // Styles with a page of their own give way to the colour asked for.
    let paper = Look { style: Some("blueprint".into()), page: Page::Color([250, 1, 1]), ..Default::default() };
    assert_eq!(draw(&paper).pixel(1, 1), [250, 1, 1, 255]);
    assert_eq!(d.style.kind, "armorial");
}

#[test]
fn every_format_encodes() {
    let d = Document::flag("Test", 1.5, Coat::plain("azure"));
    let o = export::FileOptions { size: 64, look: Look { flat: true, ..Look::cut_out() }, ..Default::default() };
    for (f, names) in Format::ALL {
        assert!(names.iter().all(|n| Format::of(&format!("x.{}", n.to_uppercase())) == Some(f)));
        let r = export::encode(&d, f, &o);
        assert_eq!(r.is_ok(), f != Format::Gif, "{f:?}");
        assert!(r.map_or(true, |b| b.len() > 40));
    }
    assert_eq!(Format::of("design.doc"), None);
    let back = export::encode(&d, Format::Tabard, &o).unwrap();
    assert_eq!(Document::from_json(std::str::from_utf8(&back).unwrap()).unwrap(), d);
}

#[test]
fn credits_name_artists_of_everything_shown() {
    use tabard_core::{charges, Crest, Figurine};
    let of = |commercial: bool| charges::all().iter().find(|c| !c.parametric && c.commercial == commercial && !charges::credits([c.id.as_str()]).is_empty()).unwrap();
    let (free, barred) = (of(true), of(false));
    let mut d = Document::new("Arms", "heater", Coat::plain("azure").with(Layer::inset("heater", Coat::plain("or").with(Layer::charge(&free.id, "gules")))));
    assert!(charges::non_commercial(&d).is_empty());
    d.achievement.crest = Some(Crest { figure: Figurine::new(&barred.id, "or"), ..Default::default() });
    let text = export::credits(&[&d]).unwrap();
    assert!(text.contains(&free.author) && text.contains(&barred.author));
    assert_eq!(charges::non_commercial(&d), [barred.name.as_str()]);
    assert_eq!(export::credits(&[&Document::flag("Plain", 1.5, Coat::plain("or"))]), None);
}

/// Lifting a layer out and laying it back gives nearly the same picture.
#[test]
fn lifted_layers_fit_back_in() {
    use tabard_core::{templates, Lift, RenderOptions, Side};
    let mut painter = tabard_raster::Painter::new();
    for (i, style) in tabard_core::style::ALL.iter().enumerate() {
        let id = ["grand_ashcombe", "arms_england", "flag_brazil"][i % 3];
        let mut doc = templates::all().iter().find(|t| t.id == id).map(|t| (t.build)()).unwrap();
        doc.style.kind = style.id.into();
        doc.assign_ids();
        let held = doc.coat.layers.last().unwrap().id;
        let mut draw = |lift| painter.draw(&doc, &RenderOptions { lift, ..Default::default() }, 300, None).unwrap();
        let (whole, layout) = draw(None);
        let mut stack = vec![0f32; whole.rgba.len()];
        for show in [Side::Under, Side::Held, Side::Over] {
            let (img, l) = draw(Some(Lift { coat: vec![], layers: vec![held], show }));
            assert_eq!((img.width, img.height, l.view), (whole.width, whole.height, layout.view));
            for (s, p) in stack.chunks_exact_mut(4).zip(img.rgba.chunks_exact(4)) {
                let a = p[3] as f32 / 255.0;
                (0..3).for_each(|i| s[i] = s[i] * (1.0 - a) + p[i] as f32 * a);
                s[3] = s[3] * (1.0 - a) + 255.0 * a;
            }
        }
        // The stack is premultiplied.
        let apart: f32 = stack.chunks_exact(4).zip(whole.rgba.chunks_exact(4)).map(|(s, p)| {
            let a = p[3] as f32 / 255.0;
            (0..3).map(|i| (s[i] - p[i] as f32 * a).abs()).sum::<f32>() / 3.0
        }).sum::<f32>() / (whole.rgba.len() / 4) as f32;
        // Styles that redraw the whole picture at once cannot fit exactly.
        let most = match style.id {
            "woodcut" | "engraving" | "crayon" | "rubber_stamp" => 8.0,
            "neon" | "cross_stitch" | "oil" | "roll_of_arms" | "pixel" => 4.0,
            _ => 1.0,
        };
        assert!(apart < most, "{} {id}: {apart}", style.id);
    }
}

#[test]
fn the_page_has_its_colour_without_a_name() {
    for name in ["", "Test", "a <defs> b"] {
        let d = Document::new(name, "heater", Coat::plain("azure"));
        let look = Look { page: Page::Color([9, 8, 7]), ..Default::default() };
        assert_eq!(look.draw(&d, 100).unwrap().pixel(1, 1), [9, 8, 7, 255], "{name:?}");
    }
}

#[test]
fn only_flags_that_fit_a_scene_are_its_cloth() {
    let own = |shape: &str| {
        let d = Document::new("x", shape, Coat::plain("azure"));
        ["flag_pole", "desk_flag", "crossbar_banner", "castle_gate"].map(|s| mockup::is_own_cloth(s, &Look::for_mockup(s, &d).draw(&d, 400).unwrap()).unwrap())
    };
    assert_eq!(own("flag"), [true, true, true, false]);
    assert_eq!(own("pennant"), [true, true, false, false]);
    assert_eq!(own("streamer")[..2], [false, false]);
    assert_eq!(own("heater"), [false; 4]);
}
