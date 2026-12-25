//! Procedural product shots of a design: flags in the wind, carved stone, coins, patches…
//!
//! Scenes are written for a picture whose longer side measures 1000 units and scale with
//! [`MockupOptions::size`]. The design should be about as large as the picture and have a
//! transparent background; its soft outer shadow, if any, is removed.

pub(crate) mod cloth;
mod metal;
mod print;
mod subject;
pub(crate) mod surface;
mod textile;
mod things;
mod wall;

pub(crate) use subject::Subject;
pub use crate::gfx::Metal;

use serde::{Deserialize, Serialize};
use crate::gfx::{rgb8, Buf, Field, V3};
use crate::Image;
use tabard_core::Info;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MockupOptions {
    /// Longer side in pixels, 128 to 4096.
    pub size: u32,
    /// Colour of the thing itself: shirt, wax, leather… `None` picks one that suits.
    pub color: Option<[u8; 3]>,
    /// Colour of what lies behind it.
    pub background: Option<[u8; 3]>,
    /// `None` uses the usual one of the scene.
    pub metal: Option<Metal>,
    /// Lettering where the scene has some (coin legend, passport title). Empty uses a default.
    pub text: String,
    /// Name of the design, for things that carry it: stamps, passports. May be empty.
    pub name: String,
    /// Changes the grain of wood, clouds, folds.
    pub seed: u32,
}

impl Default for MockupOptions {
    fn default() -> Self {
        MockupOptions { size: 1200, color: None, background: None, metal: None, text: String::new(), name: String::new(), seed: 1 }
    }
}

/// Which options matter for a scene, for building its settings panel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// Label for [`MockupOptions::color`].
    pub color: Option<&'static str>,
    /// Label for [`MockupOptions::background`].
    pub background: Option<&'static str>,
    pub metal: bool,
    /// Label for [`MockupOptions::text`].
    pub text: Option<&'static str>,
    /// The scene adds its own folds or recasts the design in relief, thread or line. Render the
    /// design without shading, texture and frame for the cleanest result.
    pub prefers_flat: bool,
    /// Whether [`MockupOptions::seed`] makes a difference that can be seen.
    pub varies: bool,
}

struct Scene {
    info: Info,
    controls: Controls,
    /// Width and height; the longer one is 1000.
    size: (u32, u32),
    draw: fn(&Stage) -> Image,
}

const fn scene(id: &'static str, name: &'static str, group: &'static str, size: (u32, u32), controls: Controls, draw: fn(&Stage) -> Image) -> Scene {
    Scene { info: Info::new(id, name, group), controls, size, draw }
}

const NONE: Controls = Controls { color: None, background: None, metal: false, text: None, prefers_flat: false, varies: true };
const FLAT: Controls = Controls { prefers_flat: true, ..NONE };

const SCENES: &[Scene] = &[
    scene("flag_pole", "Flag on a pole", "Flags and cloth", (1000, 750), Controls { color: Some("Flag cloth"), background: Some("Sky"), ..FLAT }, cloth::flag_pole),
    scene("desk_flag", "Desk flag", "Flags and cloth", (900, 1000), Controls { color: Some("Flag cloth"), background: Some("Room"), metal: true, ..FLAT }, cloth::desk_flag),
    scene("crossbar_banner", "Hanging banner", "Flags and cloth", (800, 1000), Controls { color: Some("Banner cloth"), background: Some("Wall"), ..FLAT }, cloth::crossbar_banner),
    scene("castle_gate", "Castle gate tapestry", "Flags and cloth", (860, 1000), Controls { color: Some("Tapestry cloth"), background: Some("Stone"), ..FLAT }, cloth::castle_gate),
    scene("wall_shield", "Shield on a stone wall", "Walls", (900, 1000), Controls { background: Some("Stone"), ..NONE }, wall::wall_shield),
    scene("carved_stone", "Carved in stone", "Walls", (900, 1000), Controls { color: Some("Stone"), ..FLAT }, wall::carved_stone),
    scene("carved_wood", "Carved in oak", "Walls", (900, 1000), Controls { color: Some("Wood"), ..FLAT }, wall::carved_wood),
    scene("pub_sign", "Hanging inn sign", "Walls", (920, 1000), Controls { color: Some("Board"), background: Some("Sky"), ..NONE }, wall::pub_sign),
    scene("framed_print", "Framed print", "Walls", (880, 1000), Controls { background: Some("Wall"), varies: false, ..NONE }, wall::framed_print),
    scene("coin", "Struck coin", "Metal and enamel", (1000, 1000), Controls { background: Some("Cloth"), metal: true, text: Some("Legend"), ..FLAT }, metal::coin),
    scene("signet_ring", "Signet ring", "Metal and enamel", (1000, 900), Controls { background: Some("Surface"), metal: true, ..FLAT }, metal::signet_ring),
    scene("enamel_pin", "Enamel pin", "Metal and enamel", (1000, 1000), Controls { background: Some("Denim"), metal: true, ..FLAT }, metal::enamel_pin),
    scene("car_badge", "Car badge", "Metal and enamel", (1000, 800), Controls { color: Some("Enamel ring"), background: Some("Car paint"), metal: true, text: Some("Lettering"), varies: false, ..NONE }, metal::car_badge),
    scene("wax_seal", "Wax seal on a letter", "Paper and print", (1000, 860), Controls { color: Some("Wax"), background: Some("Paper"), ..FLAT }, print::wax_seal),
    scene("postage_stamp", "Postage stamp", "Paper and print", (1000, 820), Controls { color: Some("Stamp ground"), background: Some("Envelope"), text: Some("Country"), ..NONE }, print::postage_stamp),
    scene("passport", "Passport cover", "Paper and print", (860, 1000), Controls { color: Some("Cover"), background: Some("Table"), metal: true, text: Some("Title"), ..FLAT }, print::passport),
    scene("book_cover", "Leather-bound book", "Paper and print", (860, 1000), Controls { color: Some("Leather"), background: Some("Table"), metal: true, text: Some("Title"), ..NONE }, print::book_cover),
    scene("stickers", "Sticker sheet", "Paper and print", (1000, 900), Controls { background: Some("Cutting mat"), varies: false, ..NONE }, print::stickers),
    scene("phone", "Phone wallpaper", "Everyday things", (860, 1000), Controls { color: Some("Wallpaper"), background: Some("Table"), metal: true, ..NONE }, things::phone),
    scene("mug", "Mug", "Everyday things", (1000, 880), Controls { color: Some("Glaze"), background: Some("Backdrop"), varies: false, ..NONE }, things::mug),
    scene("patch", "Embroidered patch", "Clothing", (1000, 1000), Controls { color: Some("Border thread"), background: Some("Fabric"), ..FLAT }, textile::patch),
    scene("tshirt", "T-shirt", "Clothing", (960, 1000), Controls { color: Some("Shirt"), background: Some("Surface"), ..FLAT }, textile::tshirt),
    scene("football_shirt", "Football shirt badge", "Clothing", (1000, 880), Controls { color: Some("Shirt"), ..FLAT }, textile::football_shirt),
];

pub const MOCKUPS: &[Info] = &{
    let mut list = [SCENES[0].info; SCENES.len()];
    let mut i = 0;
    while i < list.len() {
        list[i] = SCENES[i].info;
        i += 1;
    }
    list
};

/// Settings that affect a scene.
pub fn controls(kind: &str) -> Controls {
    find(kind).controls
}

/// Width / height of a scene's picture.
pub fn aspect(kind: &str) -> f32 {
    let (w, h) = find(kind).size;
    w as f32 / h as f32
}

fn find(kind: &str) -> &'static Scene {
    SCENES.iter().find(|s| s.info.id == kind).unwrap_or(&SCENES[0])
}

/// Draws a scene from [`MOCKUPS`] with the design in it. Unknown kinds give the first scene.
pub fn mockup(kind: &str, design: &Image, opts: &MockupOptions) -> Result<Image, String> {
    let subject = Subject::new(design)?;
    let scene = find(kind);
    let k = opts.size.clamp(128, 4096) as f32 / 1000.0;
    let px = |v: u32| (v as f32 * k).round() as usize;
    Ok((scene.draw)(&Stage { s: &subject, o: opts, w: px(scene.size.0), h: px(scene.size.1), k }))
}

/// Whether the design is the cloth of a scene itself, so that [`MockupOptions::color`] does nothing.
pub fn is_own_cloth(kind: &str, design: &Image) -> Result<bool, String> {
    // The others need no closer look.
    if !matches!(kind, "flag_pole" | "desk_flag" | "crossbar_banner") {
        return Ok(false);
    }
    Ok(Subject::new(design)?.is_cloth_of(kind))
}

/// Everything a scene needs while drawing.
pub(crate) struct Stage<'a> {
    s: &'a Subject,
    o: &'a MockupOptions,
    w: usize,
    h: usize,
    /// Pixels per scene unit.
    k: f32,
}

impl Stage<'_> {
    fn color(&self, default: V3) -> V3 { self.o.color.map_or(default, rgb8) }
    fn background(&self, default: V3) -> V3 { self.o.background.map_or(default, rgb8) }
    fn metal(&self, default: Metal) -> Metal { self.o.metal.unwrap_or(default) }
    fn seed(&self, n: u32) -> u32 { self.o.seed.wrapping_mul(101).wrapping_add(n) }
    /// Lettering, or the scene's own.
    fn text<'b>(&'b self, default: &'b str) -> &'b str {
        let t = self.o.text.trim();
        if t.is_empty() { default } else { t }
    }
    /// The design's name if it has one of its own, short enough to print.
    fn name(&self) -> Option<&str> {
        let n = self.o.name.trim();
        (!n.is_empty() && n != tabard_core::Document::default().name && n.chars().count() <= 28).then_some(n)
    }
}

/// Shadow layers (dx, dy, softness, strength) in pixels: a contact shadow plus wider, fainter ones.
fn cast(b: &mut Buf, mask: &Field, layers: &[(f32, f32, f32, f32)]) {
    for &(dx, dy, sigma, strength) in layers {
        b.shade_by(&mask.clone().blur(sigma), dx, dy, strength);
    }
}

/// Coverage of an SVG drawing (plain markup without a root element) in scene units.
fn stencil(s: &Stage, markup: &str) -> Field {
    let (w, h) = (s.w as f32 / s.k, s.h as f32 / s.k);
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">{markup}</svg>");
    let img = crate::rasterize_fit(&svg, s.w as u32, s.h as u32);
    img.map(|i| Buf::from_image(&i).alpha()).unwrap_or_else(|_| Field::from_fn(s.w, s.h, |_, _| 0.0))
}

/// Capitals in the manner of inscriptions, and a plain modern face.
const ROMAN: &str = "cinzel";
const SANS: &str = "jost";

/// Lettering as SVG paths, each point placed by `map(x, y)` with x running over the centred line.
/// Lines longer than `max` are set smaller. Sizes in scene units; `tracking` in ems.
fn lettering(text: &str, font: &str, size: f32, tracking: f32, max: f32, map: impl Fn(f64, f64) -> (f64, f64)) -> String {
    // Nobody engraves a novel on a coin.
    let text: String = text.chars().filter(|c| !c.is_control()).take(80).collect();
    let doc = tabard_core::Document::default();
    let line = |size: f32| tabard_core::text::outline(&doc, &text, font, size as f64, tracking as f64);
    let (mut outline, mut width) = line(size);
    if width > max as f64 {
        (outline, width) = line(size * max / width as f32);
    }
    let mut d = String::new();
    for ring in tabard_core::geom::flatten(&outline, 0.1) {
        let pts: Vec<(f64, f64)> = ring.iter().map(|p| map(p.x - width / 2.0, p.y)).collect();
        d.push_str(&tabard_core::svg::d(&tabard_core::geom::poly(&pts)));
    }
    if d.is_empty() { d } else { format!("<path d=\"{d}\"/>") }
}

/// A line of text centred on (x, y).
fn straight_text(text: &str, font: &str, size: f32, tracking: f32, max: f32, (x, y): (f32, f32)) -> String {
    lettering(text, font, size, tracking, max, |px, py| (px + x as f64, py + y as f64))
}

/// Text over the top of a circle, taking up at most three quarters of it, with three small stars
/// at the bottom.
fn ring_text(text: &str, font: &str, size: f32, tracking: f32, (cx, cy): (f32, f32), radius: f32) -> String {
    let (cx, cy, r) = (cx as f64, cy as f64, radius as f64);
    let mid = r + size as f64 * 0.35;
    let stars: String = [(-0.20f64, 0.13), (0.0, 0.20), (0.20, 0.13)]
        .iter()
        .map(|(a, k)| {
            let star = tabard_core::geom::star((cx + mid * a.sin(), cy + mid * a.cos()).into(), size as f64 * k * 1.6, 5, 0.42);
            tabard_core::svg::path(&star, "#000")
        })
        .collect();
    stars + &lettering(text, font, size, tracking, radius * 4.7, |x, y| {
        let a = x / r;
        (cx + (r - y) * a.sin(), cy - (r - y) * a.cos())
    })
}
