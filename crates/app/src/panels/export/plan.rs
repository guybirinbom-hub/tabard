//! What the export dialog can make: the choices, a preview of the result, and the files.

use crate::platform::file_name;
use crate::task::Progress;
use crate::wave::{self, FilmOptions, Weather};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tabard_core::{blazon, charges, style, Document, Ink, Palette};
use tabard_raster::export::{credits, encode, is_cloth, FileOptions};
use tabard_raster::sheet::{contact_sheet, ContactOptions, Cut, StickerOptions, StickerSheet};
use tabard_raster::{icon, pixelate, placed, zip, Format, Image, Look, Page, PageSize, PdfOptions, PngOptions, Svg};

/// What the file is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Goal {
    #[default]
    Online,
    Print,
    Vector,
    Social,
    Icon,
    Game,
    Film,
    Stickers,
    Styles,
    Blazon,
    Design,
}

impl Goal {
    pub const ALL: [(Goal, &str, &str); 11] = [
        (Goal::Online, "Share online", "A picture for web pages, chats and documents"),
        (Goal::Print, "Print", "On paper, at an exact size"),
        (Goal::Vector, "Vector", "SVG: sharp at any size, for drawing programs, cutters and sign makers"),
        (Goal::Social, "Social media", "Profile picture, square post, link card and page header"),
        (Goal::Icon, "App icon", "Icon files for Windows, macOS and the web"),
        (Goal::Game, "Game", "Small pictures and pixel art for maps, menus and mods"),
        (Goal::Film, "Waving flag", "An endless film as a GIF"),
        (Goal::Stickers, "Stickers", "A page of stickers with lines to cut along"),
        (Goal::Styles, "Every style", "The same design in many styles"),
        (Goal::Blazon, "Blazon", "The design described in the language of heralds"),
        (Goal::Design, "Tabard file", "To go on working later or on another computer"),
    ];
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Backdrop {
    #[default]
    AsDesigned,
    Clear,
    Color(Ink),
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Icons {
    Everything,
    Windows,
    Mac,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Game {
    Smooth,
    Pixels,
    Banner,
}

/// Everything that can be chosen. Only the part that belongs to `goal` counts.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Choices {
    pub goal: Goal,

    pub backdrop: Backdrop,
    /// Space around the design in percent; `None` = as designed.
    pub margin: Option<f64>,
    pub frame: bool,
    pub externals: bool,
    pub light: bool,

    pub picture: Format,
    pub pixels: u32,

    pub paper: PageSize,
    pub width_cm: f64,
    pub paper_margin: f64,
    pub dpi: u32,
    /// File for an exact width; pages are always PDF.
    pub print_as: Format,

    pub simple: bool,

    /// Which of [`POSTS`].
    pub posts: [bool; 4],
    /// Behind social pictures and icons.
    pub ground: Option<Ink>,
    pub icons: Icons,

    pub game: Game,
    pub game_pixels: u32,
    pub columns: u32,
    pub colors: u32,
    pub enlarge: bool,
    /// Cut off the sides of a wide flag rather than leave stripes of ground.
    pub crop: bool,

    pub weather: Weather,
    pub film: FilmOptions,

    pub sticker_paper: PageSize,
    pub sticker_cm: f64,
    pub cut: Cut,
    pub cut_line: bool,
    pub edge: Ink,

    pub styles: Vec<String>,
    pub one_sheet: bool,
}

impl Default for Choices {
    fn default() -> Self {
        Choices {
            goal: Goal::Online,
            backdrop: Backdrop::AsDesigned,
            margin: None,
            frame: true,
            externals: true,
            light: true,
            picture: Format::Png,
            pixels: 2048,
            paper: PageSize::A4,
            width_cm: 12.0,
            paper_margin: 15.0,
            dpi: 300,
            print_as: Format::Pdf,
            simple: false,
            posts: [true, true, false, false],
            ground: Some("argent".into()),
            icons: Icons::Everything,
            game: Game::Smooth,
            game_pixels: 512,
            columns: 48,
            colors: 16,
            enlarge: true,
            crop: false,
            weather: Weather::default(),
            film: FilmOptions::default(),
            sticker_paper: PageSize::A4,
            sticker_cm: 5.0,
            cut: Cut::Shape,
            cut_line: true,
            edge: "argent".into(),
            styles: ["armorial", "heraldic_print", "flat", "bold_outline", "engraving", "stained_glass", "woodcut", "gold"].map(String::from).to_vec(),
            one_sheet: false,
        }
    }
}

/// Name, width, height, share of the space filled, shown in a circle.
pub const POSTS: [(&str, u32, u32, f32, bool); 4] = [
    ("Profile picture", 1024, 1024, 0.94, true),
    ("Square post", 1080, 1080, 0.86, false),
    ("Link card", 1200, 630, 0.84, false),
    ("Page header", 1500, 500, 0.80, false),
];

/// Largest side of a printed picture; beyond that memory runs short.
const MOST_PIXELS: f64 = 10_000.0;

/// The design and the drawing of it that was made last, which most changes of options reuse.
pub struct Source {
    pub doc: Document,
    last: Mutex<Option<(Look, u32, Arc<Image>)>>,
}

impl Source {
    pub fn new(doc: Document) -> Source {
        Source { doc, last: Mutex::new(None) }
    }

    fn art(&self, look: &Look, long_side: u32) -> Result<Arc<Image>, String> {
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((l, s, img)) = &*last {
            if l == look && *s == long_side {
                return Ok(img.clone());
            }
        }
        let img = Arc::new(look.draw(&self.doc, long_side)?);
        *last = Some((look.clone(), long_side, img.clone()));
        Ok(img)
    }
}

/// Facts about a design that decide which options make sense.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Study {
    pub has_background: bool,
    pub has_frame: bool,
    /// Whether that still goes for a design without light and texture.
    pub has_flat_frame: bool,
    /// An upright rectangle, which leaves nothing uncovered when it is cropped.
    pub is_rectangle: bool,
    pub has_externals: bool,
    pub has_light: bool,
    pub credits: Option<String>,
    /// Artwork that wants the design to be shared on its own terms.
    pub share_alike: Vec<String>,
    pub blazon: String,
    /// Height / width of what is drawn; with everything on, until the choices have been measured.
    pub ratio: f32,
}

impl Study {
    pub fn of(doc: &Document) -> Result<Study, String> {
        let (has_frame, has_externals, has_light) = Look::choices(doc);
        let as_is = Look::default().svg(doc);
        let (w, h) = Svg::parse(&as_is)?.size();
        Ok(Study {
            has_background: Look { page: Page::Clear, ..Default::default() }.svg(doc) != as_is,
            has_frame,
            has_flat_frame: Look::has_flat_frame(doc),
            is_rectangle: {
                let g = tabard_core::shapes::geom(&doc.shape);
                tabard_core::kurbo::Shape::area(&g.path).abs() > 0.995 * g.rect.area()
            },
            has_externals,
            has_light,
            credits: credits(&[doc]),
            share_alike: charges::share_alike(doc).into_iter().map(String::from).collect(),
            blazon: blazon::describe(doc),
            ratio: h / w,
        })
    }
}

impl Choices {
    fn rgb(palette: &Palette, ink: Ink) -> [u8; 3] {
        let c = palette.resolve(ink);
        [c.0, c.1, c.2]
    }

    pub fn look(&self, palette: &Palette) -> Look {
        Look {
            style: None,
            flat: !self.light || (self.goal == Goal::Vector && self.simple),
            externals: self.externals,
            frame: self.frame,
            page: match self.backdrop {
                Backdrop::AsDesigned => Page::AsDesigned,
                Backdrop::Clear => Page::Clear,
                Backdrop::Color(i) => Page::Color(Self::rgb(palette, i)),
            },
            // Only where there is a slider for it.
            margin: self.margin.filter(|_| matches!(self.goal, Goal::Online | Goal::Vector)).map(|m| m / 100.0),
        }
    }

    /// Height / width of the design with the chosen parts and margin.
    pub fn ratio(&self, doc: &Document) -> Result<f32, String> {
        let (w, h) = Svg::parse(&self.look(&doc.palette).svg(doc))?.size();
        Ok(h / w)
    }

    /// For uses that bring their own ground.
    fn cut_out(&self, palette: &Palette) -> Look {
        Look { page: Page::Clear, margin: Some(0.0), ..self.look(palette) }
    }

    fn ground(&self, palette: &Palette) -> Option<[u8; 3]> {
        self.ground.map(|i| Self::rgb(palette, i))
    }

    /// The file always has something behind the design.
    pub fn is_solid(&self) -> bool {
        match self.goal {
            Goal::Online => self.picture == Format::Jpeg,
            Goal::Print => !self.exact_size() || self.print_as != Format::Png,
            _ => false,
        }
    }

    pub fn exact_size(&self) -> bool {
        self.paper == PageSize::Design
    }

    /// Format of the main file.
    pub fn format(&self) -> &'static str {
        match self.goal {
            Goal::Online => self.picture.extension(),
            Goal::Print if self.exact_size() => self.print_as.extension(),
            Goal::Print | Goal::Stickers => "pdf",
            Goal::Vector => "svg",
            Goal::Social if self.posts.iter().filter(|p| **p).count() == 1 => "png",
            Goal::Social => "zip",
            Goal::Icon => match self.icons {
                Icons::Everything => "zip",
                Icons::Windows => "ico",
                Icons::Mac => "icns",
            },
            Goal::Game => "png",
            Goal::Film => "gif",
            Goal::Styles if self.one_sheet => "png",
            Goal::Styles => "zip",
            Goal::Blazon => "txt",
            Goal::Design => "tabard",
        }
    }

    pub fn file_name(&self, doc: &Document) -> String {
        let suffix = match self.goal {
            Goal::Social => " - social",
            Goal::Icon => " - icon",
            Goal::Game => " - game",
            Goal::Stickers => " - stickers",
            Goal::Styles => " - styles",
            Goal::Blazon => " - blazon",
            _ => "",
        };
        file_name(&format!("{}{suffix}", doc.name), self.format())
    }

    /// Why nothing can be made of these choices.
    pub fn objection(&self, study: &Study) -> Option<String> {
        match self.goal {
            Goal::Social if !self.posts.contains(&true) => Some("Choose at least one kind of picture.".into()),
            Goal::Styles if self.styles.is_empty() => Some("Choose at least one style.".into()),
            Goal::Blazon if study.blazon.is_empty() => Some("There is no blazon for this design yet.".into()),
            Goal::Print if self.exact_size() && self.print_as != Format::Pdf && self.print_pixels(study.ratio).max_side() > MOST_PIXELS => {
                Some("That would be too many pixels. Choose a smaller width or resolution, or a PDF.".into())
            }
            _ => None,
        }
    }

    fn print_pixels(&self, ratio: f32) -> Pixels {
        let w = self.width_cm / 2.54 * self.dpi as f64;
        Pixels(w, w * ratio as f64)
    }

    pub fn pdf(&self) -> PdfOptions {
        PdfOptions {
            page: self.paper,
            margin_mm: if self.exact_size() { 0.0 } else { self.paper_margin as f32 },
            width_mm: self.width_cm as f32 * 10.0,
            dpi: self.dpi as f32,
            ..Default::default()
        }
    }

    fn file_options(&self, doc: &Document, study: &Study) -> FileOptions {
        let print = self.goal == Goal::Print;
        // Measured here again: what the dialog knows may be about earlier choices.
        let print_size = || self.print_pixels(self.ratio(doc).unwrap_or(study.ratio)).max_side().round() as u32;
        FileOptions {
            look: self.look(&doc.palette),
            size: if print { print_size() } else { self.pixels },
            dpi: print.then_some(self.dpi as f64),
            pdf: self.pdf(),
            ..Default::default()
        }
    }

    /// The parts of the choices that the preview shows; the rest does not need a new one.
    pub fn for_preview(&self) -> Choices {
        let d = Choices::default();
        let mut c = self.clone();
        (c.pixels, c.dpi, c.film, c.icons, c.enlarge) = (d.pixels, d.dpi, FilmOptions::default(), d.icons, d.enlarge);
        c.picture = if c.picture == Format::Jpeg { Format::Jpeg } else { Format::Png };
        if c.print_as != Format::Png {
            c.print_as = Format::Pdf;
        }
        if c.exact_size() {
            c.width_cm = d.width_cm;
        }
        if c.goal != Goal::Styles {
            c.styles.clear();
        }
        // The live view draws the film.
        if c.goal == Goal::Film {
            return Choices { goal: Goal::Film, ..d };
        }
        c
    }

    /// Size of the result in words.
    pub fn measure(&self, study: &Study) -> String {
        let px = |w: f64, h: f64| format!("{w:.0} × {h:.0} pixels");
        let ratio = study.ratio.max(0.01) as f64;
        match self.goal {
            Goal::Online => {
                let s = self.pixels as f64;
                px(s.min(s / ratio), s.min(s * ratio))
            }
            Goal::Print if self.exact_size() => {
                let size = format!("{:.1} × {:.1} cm", self.width_cm, self.width_cm * ratio);
                let p = self.print_pixels(study.ratio);
                if self.print_as == Format::Pdf { size } else { format!("{size}, {}", px(p.0, p.1)) }
            }
            Goal::Print => {
                let (page, (w, h)) = self.pdf().layout(1.0, study.ratio);
                format!("Page {:.1} × {:.1} cm, design {:.1} × {:.1} cm", page.0 / 10.0, page.1 / 10.0, w / 10.0, h / 10.0)
            }
            Goal::Film => px(self.film.width as f64, self.film.height(self.weather.mount) as f64),
            Goal::Styles => match self.styles.len() {
                1 => "1 style".into(),
                n => format!("{n} styles"),
            },
            _ => String::new(),
        }
    }
}

struct Pixels(f64, f64);

impl Pixels {
    fn max_side(&self) -> f64 {
        self.0.max(self.1)
    }
}

// ---- Preview ----

pub struct Shown {
    pub image: Image,
    pub caption: String,
}

pub struct Preview {
    pub pictures: Vec<Shown>,
    /// Pixel for pixel instead of filling the space.
    pub true_size: bool,
    /// Show pixels as squares.
    pub crisp: bool,
}

impl Preview {
    fn one(image: Image) -> Preview {
        Preview { pictures: vec![Shown { image, caption: String::new() }], true_size: false, crisp: false }
    }

    fn many(pictures: Vec<(String, Image)>) -> Preview {
        Preview { pictures: pictures.into_iter().map(|(caption, image)| Shown { image, caption }).collect(), true_size: false, crisp: false }
    }
}

const PREVIEW: u32 = if cfg!(test) { 160 } else { 1100 };

pub fn preview(src: &Source, c: &Choices, study: &Study, p: &Progress) -> Result<Preview, String> {
    let palette = &src.doc.palette;
    match c.goal {
        Goal::Online | Goal::Vector | Goal::Design => {
            let look = if c.goal == Goal::Design { Look::default() } else { c.look(palette) };
            let art = src.art(&look, PREVIEW)?;
            Ok(Preview::one(if c.is_solid() { on_white(&art, art.width, art.height) } else { (*art).clone() }))
        }
        Goal::Print => Ok(Preview::one(paper(src, c)?)),
        Goal::Social => Ok(Preview::many(posts(src, c, true)?)),
        Goal::Icon => {
            let list = icons(src, c, &[256, 128, 64, 48, 32, 16])?;
            Ok(Preview { true_size: true, ..Preview::many(list) })
        }
        Goal::Game => Ok(Preview { crisp: c.game != Game::Smooth, ..Preview::one(game(src, c, true)?) }),
        Goal::Stickers => Ok(Preview::one(sticker_sheet(src, c, 900)?.to_image(PREVIEW))),
        Goal::Styles => {
            let list = in_styles(src, c, 300, p)?;
            Ok(if c.one_sheet { Preview::one(style_sheet(&list, 300, &src.doc.name)?) } else { Preview::many(list) })
        }
        Goal::Blazon | Goal::Film => {
            let _ = study;
            Ok(Preview::many(vec![]))
        }
    }
}

fn on_white(art: &Image, w: u32, h: u32) -> Image {
    let mut out = Image::new(w, h, [255; 4]);
    out.draw(art, (w as i64 - art.width as i64) / 2, (h as i64 - art.height as i64) / 2);
    out
}

fn paper(src: &Source, c: &Choices) -> Result<Image, String> {
    let look = c.look(&src.doc.palette);
    if c.exact_size() && c.print_as == Format::Png {
        return Ok((*src.art(&look, PREVIEW)?).clone());
    }
    let (w, h) = Svg::parse(&look.svg(&src.doc))?.size();
    let (page, art) = c.pdf().layout(w, h);
    let k = PREVIEW as f32 / page.0.max(page.1);
    let drawn = src.art(&look, (art.0.max(art.1) * k).round().max(8.0) as u32)?;
    Ok(on_white(&drawn, (page.0 * k) as u32, (page.1 * k) as u32))
}

// ---- Pictures ----

/// The chosen social pictures. For the preview at half size, with what a round frame hides veiled.
fn posts(src: &Source, c: &Choices, preview: bool) -> Result<Vec<(String, Image)>, String> {
    let palette = &src.doc.palette;
    let svg = Svg::parse(&c.cut_out(palette).svg(&src.doc))?;
    let k = if preview { 2 } else { 1 };
    let chosen = POSTS.iter().zip(c.posts).filter(|p| p.1);
    chosen
        .map(|((name, w, h, share, round), _)| {
            let mut img = placed(&svg, *w / k, *h / k, *share, *round, c.ground(palette))?;
            if preview && *round {
                veil(&mut img);
            }
            Ok((name.to_string(), img))
        })
        .collect()
}

fn veil(img: &mut Image) {
    let r = img.width as f32 / 2.0;
    let w = img.width as usize;
    for (i, p) in img.rgba.chunks_exact_mut(4).enumerate() {
        let d = ((i % w) as f32 + 0.5 - r).hypot((i / w) as f32 + 0.5 - r);
        let inside = (r - d).clamp(0.0, 1.0);
        for c in &mut p[..3] {
            *c = (*c as f32 * (0.4 + 0.6 * inside)) as u8;
        }
        p[3] = (p[3] as f32 * (0.35 + 0.65 * inside)) as u8;
    }
}

fn icons(src: &Source, c: &Choices, sizes: &[u32]) -> Result<Vec<(String, Image)>, String> {
    let palette = &src.doc.palette;
    let look = c.cut_out(palette);
    let one = |s: u32| {
        let svg = Svg::parse(&look.svg_at(&src.doc, s))?;
        match c.ground(palette) {
            Some(g) => placed(&svg, s, s, 0.84, false, Some(g)),
            None => icon(&svg, s),
        }
    };
    sizes.iter().map(|s| Ok((s.to_string(), one(*s)?))).collect()
}

/// Icon file whose pictures have the chosen ground.
fn icon_svg(src: &Source, c: &Choices) -> Result<Svg, String> {
    let palette = &src.doc.palette;
    let Some(g) = c.ground(palette) else { return Svg::parse(&c.cut_out(palette).svg_at(&src.doc, 256)) };
    Svg::parse(&squared(&Look { page: Page::Color(g), margin: Some(0.08), ..c.look(palette) }.svg_at(&src.doc, 256), g))
}

/// The drawing in the middle of a coloured square.
fn squared(svg: &str, [r, g, b]: [u8; 3]) -> String {
    let Ok((w, h)) = Svg::parse(svg).map(|s| s.size()) else { return svg.into() };
    let s = w.max(h);
    let (x, y) = ((s - w) / 2.0, (s - h) / 2.0);
    let inner = svg.replacen("<svg ", &format!("<svg x=\"{x}\" y=\"{y}\" "), 1);
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{s}\" height=\"{s}\" viewBox=\"0 0 {s} {s}\"><rect width=\"{s}\" height=\"{s}\" fill=\"rgb({r},{g},{b})\"/>{inner}</svg>")
}

/// Blocks of a banner in well-known block games.
const BANNER: (u32, u32) = (20, 40);

fn game(src: &Source, c: &Choices, enlarge: bool) -> Result<Image, String> {
    let palette = &src.doc.palette;
    let look = c.cut_out(palette);
    match c.game {
        Game::Smooth => look.draw(&src.doc, c.game_pixels),
        Game::Pixels => {
            let art = src.art(&look, 1024)?;
            // Columns count along the longer side.
            let across = (c.columns as f32 * (art.width as f32 / art.height as f32).min(1.0)).round() as u32;
            let img = pixelate(&art, across, c.colors as usize);
            Ok(if enlarge { img } else { shrunk(&img, across.max(4)) })
        }
        Game::Banner => {
            let svg = Svg::parse(&Look { flat: true, externals: false, frame: false, ..look }.svg(&src.doc))?;
            let (w, h) = svg.size();
            let (bw, bh) = (BANNER.0 as f32, BANNER.1 as f32);
            let cover = (bw / w).max(bh / h) / (bw / w).min(bh / h);
            let share = if c.crop { cover * 1.05 } else if is_cloth(&src.doc) { 1.0 } else { 0.9 };
            let ground = c.ground(palette).unwrap_or([255; 3]);
            let art = placed(&svg, BANNER.0 * 20, BANNER.1 * 20, share, false, Some(ground))?;
            let img = pixelate(&art, BANNER.0, c.colors as usize);
            Ok(if enlarge { img } else { shrunk(&img, BANNER.0) })
        }
    }
}

/// Undoes the enlargement of pixel art.
fn shrunk(img: &Image, columns: u32) -> Image {
    let k = (img.width / columns).max(1);
    let (w, h) = (img.width / k, img.height / k);
    let mut out = Image::new(w, h, [0; 4]);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            out.rgba[i..i + 4].copy_from_slice(&img.pixel((x * k + k / 2) as i64, (y * k + k / 2) as i64));
        }
    }
    out
}

fn sticker_sheet(src: &Source, c: &Choices, pixels: u32) -> Result<StickerSheet, String> {
    let palette = &src.doc.palette;
    let art = src.art(&c.cut_out(palette), pixels)?;
    let page = PdfOptions { page: c.sticker_paper, auto_rotate: false, ..Default::default() }.layout(1.0, 1.0).0;
    let o = StickerOptions { page, size: c.sticker_cm as f32 * 10.0, cut: c.cut, line: c.cut_line, color: Choices::rgb(palette, c.edge), ..Default::default() };
    StickerSheet::new(&art, &o)
}

fn in_styles(src: &Source, c: &Choices, pixels: u32, p: &Progress) -> Result<Vec<(String, Image)>, String> {
    let mut out = vec![];
    each_style(src, c, pixels, p, |name, img| out.push((name, img)))?;
    Ok(out)
}

/// Hands over one picture after the other: together, large ones may take more memory than there is.
fn each_style(src: &Source, c: &Choices, pixels: u32, p: &Progress, mut take: impl FnMut(String, Image)) -> Result<(), String> {
    // Many styles have a paper of their own.
    let look = Look { page: Page::AsDesigned, ..c.look(&src.doc.palette) };
    for (i, id) in c.styles.iter().enumerate() {
        p.set(0.95 * i as f32 / c.styles.len() as f32)?;
        let name = tabard_core::util::find(style::ALL, id).map_or(id.as_str(), |s| s.name);
        let look = Look { style: Some(id.clone()), flat: false, ..look.clone() };
        take(name.to_string(), look.draw(&src.doc, pixels)?);
    }
    Ok(())
}

fn style_sheet(list: &[(String, Image)], cell: u32, title: &str) -> Result<Image, String> {
    contact_sheet(list, &ContactOptions { cell, title: title.into(), ..Default::default() })
}

// ---- Files ----

fn png(img: &Image) -> Vec<u8> {
    img.to_png_with(&PngOptions { small: true, ..Default::default() })
}

fn pack(mut files: Vec<(String, Vec<u8>)>, study: &Study) -> Result<Vec<u8>, String> {
    files.extend(study.credits.as_ref().map(|c| ("Credits.txt".to_string(), c.clone().into_bytes())));
    zip::write(&files)
}

/// The finished file.
pub fn make(src: &Source, c: &Choices, study: &Study, p: &Progress) -> Result<Vec<u8>, String> {
    let doc = &src.doc;
    let named = |list: Vec<(String, Image)>| -> Result<Vec<(String, Vec<u8>)>, String> {
        list.iter().map(|(n, img)| p.set(0.96).map(|_| (format!("{n}.png"), png(img)))).collect()
    };
    match c.goal {
        Goal::Online => encode(doc, c.picture, &c.file_options(doc, study)),
        Goal::Print if c.exact_size() => encode(doc, c.print_as, &c.file_options(doc, study)),
        Goal::Print => encode(doc, Format::Pdf, &c.file_options(doc, study)),
        Goal::Vector => encode(doc, Format::Svg, &c.file_options(doc, study)),
        Goal::Social => {
            let mut files = named(posts(src, c, false)?)?;
            if files.len() == 1 { Ok(files.remove(0).1) } else { pack(files, study) }
        }
        Goal::Icon => icon_files(src, c, study, p),
        Goal::Game => Ok(png(&game(src, c, c.enlarge)?)),
        Goal::Film => wave::film(doc, &c.weather, &c.film, p),
        Goal::Stickers => Ok(sticker_sheet(src, c, sticker_pixels(c))?.to_pdf(&doc.name)),
        Goal::Styles if c.one_sheet => Ok(png(&style_sheet(&in_styles(src, c, 600, p)?, 600, &doc.name)?)),
        Goal::Styles => {
            let mut files = vec![];
            each_style(src, c, c.pixels, p, |name, img| files.push((format!("{name}.png"), png(&img))))?;
            pack(files, study)
        }
        Goal::Blazon => Ok(format!("{}\n", study.blazon).into_bytes()),
        Goal::Design => Ok(crate::library::for_file(doc).to_json().into_bytes()),
    }
}

/// Sizes that web pages and app stores ask for.
const ICONS: [u32; 10] = [16, 32, 48, 64, 128, 180, 192, 256, 512, 1024];

fn icon_files(src: &Source, c: &Choices, study: &Study, p: &Progress) -> Result<Vec<u8>, String> {
    let svg = icon_svg(src, c)?;
    match c.icons {
        Icons::Windows => tabard_raster::to_ico(&svg),
        Icons::Mac => tabard_raster::to_icns(&svg),
        Icons::Everything => {
            let mut files = vec![];
            for (i, s) in ICONS.iter().enumerate() {
                p.set(i as f32 * 0.05)?;
                files.push((format!("icon-{s}.png"), png(&icons(src, c, &[*s])?[0].1)));
            }
            files.push(("icon.ico".into(), tabard_raster::to_ico(&svg)?));
            p.set(0.7)?;
            files.push(("icon.icns".into(), tabard_raster::to_icns(&svg)?));
            pack(files, study)
        }
    }
}

/// 300 dpi.
fn sticker_pixels(c: &Choices) -> u32 {
    ((c.sticker_cm / 2.54 * 300.0) as u32).clamp(300, 3000)
}

/// The result as one picture, for the clipboard. `None` if it is not a picture.
pub fn picture(src: &Source, c: &Choices, study: &Study, p: &Progress) -> Result<Option<Image>, String> {
    let big = Choices { pixels: c.pixels.min(4096), ..c.clone() };
    Ok(match c.goal {
        Goal::Online | Goal::Vector | Goal::Print => {
            let look = c.look(&src.doc.palette);
            Some(look.draw(&src.doc, if c.goal == Goal::Online { big.pixels } else { 2048 })?)
        }
        Goal::Game => Some(game(src, c, c.enlarge)?),
        Goal::Social => posts(src, c, false)?.into_iter().next().map(|x| x.1),
        Goal::Icon => Some(icons(src, c, &[512])?.remove(0).1),
        Goal::Styles if c.one_sheet => Some(preview(src, c, study, p)?.pictures.remove(0).image),
        _ => None,
    })
}

pub fn can_copy(c: &Choices) -> bool {
    match c.goal {
        Goal::Online | Goal::Vector | Goal::Print | Goal::Game | Goal::Icon => true,
        Goal::Social => c.posts.iter().filter(|p| **p).count() == 1,
        Goal::Styles => c.one_sheet,
        _ => false,
    }
}

// ---- Estimate ----

/// Bytes, and whether that is exact.
pub type Size = (usize, bool);

/// Size of a smaller version, scaled up. Twice the size has a bit more than three times the bytes.
fn scaled(small: usize, from: f64, to: f64) -> usize {
    (small as f64 * (to / from).powf(1.72)) as usize
}

pub fn estimate(src: &Source, c: &Choices, study: &Study, p: &Progress) -> Result<Size, String> {
    const SMALL: u32 = 512;
    let doc = &src.doc;
    let o = c.file_options(doc, study);
    let picture = |format: Format, size: u32| -> Result<Size, String> {
        let small = encode(doc, format, &FileOptions { size: size.min(SMALL), ..o.clone() })?.len();
        Ok(if size <= SMALL { (small, true) } else { (scaled(small, SMALL as f64, size as f64), false) })
    };
    match c.goal {
        Goal::Online => picture(c.picture, c.pixels),
        Goal::Print if c.exact_size() && c.print_as != Format::Pdf => picture(c.print_as, o.size),
        Goal::Print => {
            // Shapes always take the same room, shaded parts grow with the resolution.
            let at = |dpi: f32| encode(doc, Format::Pdf, &FileOptions { pdf: PdfOptions { dpi, ..o.pdf.clone() }, ..o.clone() }).map(|d| d.len());
            let (a, b) = (at(36.0)?, at(72.0)?);
            p.set(0.5)?;
            let growth = b.saturating_sub(a) as f64 / (2f64.powf(1.72) - 1.0);
            Ok((a + (growth * ((c.dpi as f64 / 36.0).powf(1.72) - 1.0)) as usize, false))
        }
        Goal::Film => {
            let all = c.film.frames(&c.weather);
            // A few frames of a faster film.
            let some = Weather { speed: c.film.fps as f64 / 4.0, ..c.weather.clone() };
            let n = c.film.frames(&some);
            Ok((wave::film(doc, &some, &c.film, p)?.len() * all as usize / n as usize, false))
        }
        Goal::Icon => {
            let small = png(&icons(src, c, &[256])?[0].1).len();
            let sum = |sizes: &[u32]| sizes.iter().map(|s| scaled(small, 256.0, *s as f64)).sum::<usize>();
            let (ico, icns) = (sum(&[16, 24, 32, 48, 64, 256]), sum(&[16, 32, 32, 64, 64, 128, 256, 256, 512, 1024]));
            let size = match c.icons {
                Icons::Windows => ico,
                Icons::Mac => icns,
                Icons::Everything => ico + icns + sum(&ICONS),
            };
            Ok((size, false))
        }
        Goal::Styles => {
            let pixels = if c.one_sheet { 600 } else { c.pixels };
            let list = in_styles(src, c, 256, p)?;
            let small: usize = list.iter().map(|(_, i)| png(i).len()).sum();
            Ok((scaled(small, 256.0, pixels as f64), false))
        }
        _ => make(src, c, study, p).map(|d| (d.len(), true)),
    }
}

pub fn bytes((n, exact): Size) -> String {
    let k = n as f64 / 1024.0;
    let text = if k < 1.0 { format!("{n} bytes") } else if k < 1000.0 { format!("{k:.0} KB") } else { format!("{:.1} MB", k / 1024.0) };
    if exact { text } else { format!("about {text}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::Coat;

    fn source() -> (Source, Study) {
        let doc = Document::new("Test", "heater", Coat::plain("gules"));
        let study = Study::of(&doc).unwrap();
        (Source::new(doc), study)
    }

    /// Small enough for a test.
    fn quick(goal: Goal) -> Choices {
        Choices { goal, pixels: 64, dpi: 40, icons: Icons::Windows, posts: [true, false, false, false], sticker_cm: 2.0, styles: vec!["flat".into(), "gold".into()], film: FilmOptions { width: 64, fps: 5 }, ..Default::default() }
    }

    #[test]
    fn every_goal_makes_its_file() {
        let (src, study) = source();
        let p = Progress::ignored();
        for (goal, name, _) in Goal::ALL {
            let c = quick(goal);
            preview(&src, &c.for_preview(), &study, &p).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(estimate(&src, &c, &study, &p).unwrap().0 > 0, "{name}");
            let data = make(&src, &c, &study, &p).unwrap();
            let magic: &[u8] = match c.format() {
                "png" => b"\x89PNG",
                "zip" => b"PK",
                "pdf" => b"%PDF",
                "gif" => b"GIF89a",
                "svg" => b"<svg",
                "tabard" => b"{",
                _ => b"",
            };
            assert!(data.starts_with(magic), "{name}");
            assert!(c.file_name(&src.doc).starts_with("Test") && c.file_name(&src.doc).ends_with(c.format()));
            assert_eq!(picture(&src, &c, &study, &p).unwrap().is_some(), can_copy(&c), "{name}");
        }
    }

    #[test]
    fn game_pictures_have_the_promised_size() {
        let (src, _) = source();
        let c = Choices { goal: Goal::Game, game: Game::Banner, ..Default::default() };
        let small = game(&src, &c, false).unwrap();
        assert_eq!((small.width, small.height), BANNER);
        assert!(small.is_opaque() && game(&src, &c, true).unwrap().width == 400);
        let c = Choices { game: Game::Pixels, columns: 32, ..c };
        let small = game(&src, &c, false).unwrap();
        assert_eq!(small.width.max(small.height), 32);
    }

    #[test]
    fn previews_only_follow_what_shows() {
        let c = Choices::default();
        let same = Choices { pixels: 64, picture: Format::Webp, dpi: 72, ..c.clone() };
        assert!(c.for_preview() == same.for_preview());
        assert!(c.for_preview() != Choices { picture: Format::Jpeg, ..c.clone() }.for_preview());
        assert!(c.for_preview() != Choices { margin: Some(3.0), ..c.clone() }.for_preview());
    }

    #[test]
    fn objections_and_sizes_in_words() {
        let (_, study) = source();
        assert!(Choices::default().objection(&study).is_none());
        assert!(Choices { styles: vec![], ..quick(Goal::Styles) }.objection(&study).is_some());
        assert!(Choices { posts: [false; 4], ..quick(Goal::Social) }.objection(&study).is_some());
        let huge = Choices { paper: PageSize::Design, print_as: Format::Png, width_cm: 90.0, dpi: 600, ..quick(Goal::Print) };
        assert!(huge.objection(&study).is_some() && Choices { print_as: Format::Pdf, ..huge }.objection(&study).is_none());
        assert_eq!([bytes((12, true)), bytes((20480, true)), bytes((3 << 20, false))], ["12 bytes", "20 KB", "about 3.0 MB"]);
        assert!(Choices::default().measure(&study).ends_with("× 2048 pixels"));
    }

    #[test]
    fn the_margin_counts_only_where_it_can_be_seen() {
        let palette = Palette::default();
        let margin = |goal| Choices { goal, margin: Some(40.0), ..Default::default() }.look(&palette).margin;
        assert_eq!([margin(Goal::Online), margin(Goal::Vector)], [Some(0.4); 2]);
        assert_eq!([margin(Goal::Print), margin(Goal::Styles)], [None; 2]);
    }

    #[test]
    fn styles_bring_their_own_paper() {
        let (src, _) = source();
        for backdrop in [Backdrop::Clear, Backdrop::Color("azure".into())] {
            let c = Choices { styles: vec!["illuminated".into(), "flat".into()], backdrop, ..quick(Goal::Styles) };
            let list = in_styles(&src, &c, 64, &Progress::ignored()).unwrap();
            assert!(list[0].1.is_opaque() && !list[1].1.is_opaque());
        }
    }

    #[test]
    fn prints_are_as_wide_as_asked_whatever_is_left_out() {
        let mut doc = Document::new("Test", "heater", Coat::plain("gules"));
        tabard_core::externals::apply_set(&mut doc, "knight");
        let mut study = Study::of(&doc).unwrap();
        let whole = study.ratio;
        for externals in [true, false] {
            let c = Choices { paper: PageSize::Design, print_as: Format::Png, externals, dpi: 40, ..quick(Goal::Print) };
            let data = encode(&doc, Format::Png, &c.file_options(&doc, &study)).unwrap();
            let side = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
            let img = (side(16), side(20));
            study.ratio = c.ratio(&doc).unwrap();
            assert!((img.0 as f64 - 12.0 / 2.54 * 40.0).abs() <= 1.0, "{img:?} with externals {externals}");
            let said = c.measure(&study);
            assert!(said.ends_with(&format!("{} × {} pixels", img.0, img.1)), "{said}: {img:?}");
        }
        assert!((study.ratio - whole).abs() > 0.05, "the test needs a shape that changes");
    }

    #[test]
    fn cropped_banners_are_filled_by_the_longest_flags() {
        for shape in ["flag", "streamer", "standard"] {
            let mut doc = Document::new("Test", shape, Coat::plain("gules"));
            if shape == "flag" {
                doc = (tabard_core::templates::get("flag_qatar").unwrap().build)();
                doc.coat = Coat::plain("gules");
            }
            let c = Choices { goal: Goal::Game, game: Game::Banner, crop: true, backdrop: Backdrop::Color("vert".into()), ..Default::default() };
            let img = game(&Source::new(doc), &c, false).unwrap();
            // Down the middle; the tails of a standard end beyond the sides.
            for y in 0..img.height as i64 {
                let p = img.pixel(img.width as i64 / 2, y);
                assert!(p[0] > p[1], "{shape}: {p:?} at {y}");
            }
        }
    }
}
