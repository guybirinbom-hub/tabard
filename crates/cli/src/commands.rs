//! What the commands do.

use crate::args::{nearest, Args};
use crate::samples::{invented, samples, unknown_registry, Sample, REGISTRIES};
use crate::say;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use tabard_core::*;
use tabard_raster::export::{credits, encode, FileOptions};
use tabard_raster::sheet::{contact_sheet, ContactOptions};
use tabard_raster::wind::{Film, Mount, Scene, Sky};
use tabard_raster::*;

#[derive(Debug)]
pub enum Failure {
    /// The command line makes no sense.
    Usage(String),
    Run(String),
}

impl From<String> for Failure {
    fn from(e: String) -> Self {
        Failure::Run(e)
    }
}

type Done = Result<(), Failure>;

pub struct Command {
    pub name: &'static str,
    pub usage: &'static str,
    pub about: &'static str,
    pub more: &'static str,
    /// Accepted number of words after the command.
    pub words: RangeInclusive<usize>,
    pub options: &'static [&'static str],
    pub examples: &'static [&'static str],
    pub run: fn(&Args) -> Done,
}

const PICTURE: &[&str] = &["size", "dpi", "cm", "page", "style", "background", "margin", "quality", "flat", "bare", "no-frame"];

pub const COMMANDS: &[Command] = &[
    Command {
        name: "render",
        usage: "render DESIGN OUT [SIZE] [--options]",
        about: "Draw a design",
        more: "The extension of OUT decides the format: png jpg webp svg pdf ico icns tabard.",
        words: 2..=3,
        options: PICTURE,
        examples: &[
            "render arms.tabard arms.png --size 1024",
            "render arms.tabard print.png --cm 12 --dpi 300 --background \"#ffffff\"",
            "render flag.tabard flag.pdf --page a4 --margin 5",
            "render arms.tabard woodcut.svg --style woodcut --bare",
            "render template:blank_shield start.tabard",
        ],
        run: render_design,
    },
    Command {
        name: "convert",
        usage: "convert FOLDER|FILES… --to FORMAT [--options]",
        about: "Draw many designs at once",
        more: "Folders are searched for .tabard files, without subfolders.",
        words: 1..=10_000,
        options: &["to", "out", "size", "dpi", "cm", "page", "style", "background", "margin", "quality", "flat", "bare", "no-frame"],
        examples: &["convert designs --to png --out pictures --size 800", "convert a.tabard b.tabard --to pdf --page a5"],
        run: convert,
    },
    Command {
        name: "blazon",
        usage: "blazon \"TEXT\" OUT [--options]",
        about: "Draw a coat of arms from its blazon",
        more: "OUT may be a picture or a .tabard file to go on with in the app.",
        words: 2..=2,
        options: &["shape", "size", "dpi", "cm", "page", "style", "background", "margin", "quality", "flat", "no-frame"],
        examples: &["blazon \"Azure, a bend Or\" scrope.png", "blazon \"Gules, three lions passant guardant Or\" england.tabard --shape heater"],
        run: draw_blazon,
    },
    Command {
        name: "describe",
        usage: "describe DESIGN…",
        about: "Print the blazon of designs",
        more: "",
        words: 1..=10_000,
        options: &[],
        examples: &["describe arms.tabard"],
        run: describe,
    },
    Command {
        name: "random",
        usage: "random OUT [--options]",
        about: "Invent designs",
        more: "With --count, files are numbered: OUT-1.png, OUT-2.png… Each has the next seed.",
        words: 1..=1,
        options: &["theme", "mood", "charge", "shape", "colours", "seed", "count", "busy", "achievement", "strict", "size", "style", "background", "flat"],
        examples: &["random idea.png --seed 7", "random ideas.tabard --count 12 --strict --achievement", "random arms.png --theme druid --charge stag --colours vert/or"],
        run: invent,
    },
    Command {
        name: "mockup",
        usage: "mockup SCENE|all DESIGN OUT [--options]",
        about: "Show a design in use: on a coin, a mug, a castle gate…",
        more: "tabard-cli list mockups names the scenes. With all, OUT is a folder.",
        words: 3..=3,
        options: &["size", "color", "background", "metal", "text", "seed", "quality"],
        examples: &["mockup coin arms.tabard coin.png --metal silver --text \"FLOREAT\"", "mockup all flag.tabard pictures --size 900"],
        run: show_in_use,
    },
    Command {
        name: "wave",
        usage: "wave DESIGN OUT.gif [--options]",
        about: "Film a flag in the wind as an endless GIF",
        more: "",
        words: 2..=2,
        options: &["size", "wind", "waves", "sky", "background", "seconds", "fps", "banner"],
        examples: &["wave flag.tabard flag.gif --wind 60 --sky storm", "wave flag.tabard flag.gif --sky plain --background none --size 320"],
        run: wave_gif,
    },
    Command {
        name: "icons",
        usage: "icons LARGE SMALL FOLDER",
        about: "Make app icons: PNG, ICO and ICNS",
        more: "SMALL is a simpler design for icons of up to 32 pixels.",
        words: 3..=3,
        options: &[],
        examples: &["icons packaging/icon.tabard packaging/icon-small.tabard packaging"],
        run: icons,
    },
    Command {
        name: "list",
        usage: "list [REGISTRY]",
        about: "Ids and names of shapes, styles, charges…",
        more: "",
        words: 0..=1,
        options: &[],
        examples: &["list", "list styles"],
        run: list,
    },
    Command {
        name: "sheet",
        usage: "sheet REGISTRY OUT.png [CELL] [FILTER]",
        about: "One picture with an example of every entry",
        more: "For random, FILTER is a theme and wishes: \"druid arms free 0.8 @100 mood=fierce charge=stag vary=0.5\".",
        words: 2..=4,
        options: &[],
        examples: &["sheet frames frames.png", "sheet charges lions.png 200 lion"],
        run: sheet,
    },
    Command {
        name: "credits",
        usage: "credits DESIGN…",
        about: "Name the artists whose artwork designs use",
        more: "",
        words: 1..=10_000,
        options: &[],
        examples: &["credits arms.tabard"],
        run: print_credits,
    },
];

// ---- Reading ----

fn open(name: &str) -> Result<Document, Failure> {
    if let Some(id) = name.strip_prefix("template:") {
        let list = templates::all();
        let t = list.iter().find(|t| t.id == id).ok_or_else(|| not_found("template", id, list.iter().map(|t| t.id)))?;
        return Ok((t.build)());
    }
    let json = if name == "-" { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(name) };
    Ok(json.map_err(|e| e.to_string()).and_then(|j| Document::from_json(&j)).map_err(|e| format!("{name}: {e}"))?)
}

fn not_found<'a>(what: &str, id: &str, list: impl Iterator<Item = &'a str>) -> Failure {
    let list: Vec<&str> = list.collect();
    // "france" means flag_france.
    let part = |w: &&str| id.len() > 2 && w.contains(&id.to_lowercase());
    let guess = match nearest(id, list.iter().copied()).or_else(|| list.iter().copied().find(part)) {
        Some(n) => format!("; did you mean {n}?"),
        None => format!("; see tabard-cli list {}", if what == "scene" { "mockups".into() } else { format!("{what}s") }),
    };
    Failure::Usage(format!("there is no {what} {id:?}{guess}"))
}

/// The entry of a registry with this id or name.
pub fn known(what: &str, wanted: &str, list: &[Info]) -> Result<&'static str, Failure> {
    let plain = |s: &str| s.trim().to_lowercase().replace([' ', '-', '\''], "_");
    let w = plain(wanted);
    let found = list.iter().find(|i| i.id == w).or_else(|| list.iter().find(|i| plain(i.name) == w));
    found.map(|i| i.id).ok_or_else(|| not_found(what, wanted, list.iter().map(|i| i.id)))
}

/// A charge by its id, or the best one for a word such as "stag".
pub fn known_charge(wanted: &str) -> Result<&'static str, Failure> {
    let found = charges::get(wanted).or_else(|| charges::search(wanted).first().copied()).map(|c| c.id.as_str());
    let found = found.ok_or_else(|| Failure::Usage(format!("there is no charge {wanted:?}; see tabard-cli list charges")))?;
    if found != wanted {
        eprintln!("note: {wanted:?} is drawn as {found}");
    }
    Ok(found)
}

/// Colours separated by slashes.
pub fn known_colours(text: &str) -> Result<Vec<Ink>, Failure> {
    let one = |c: &str| Ink::parse(c.trim()).ok_or_else(|| Failure::Usage(format!("{c:?} is not a colour; use names such as azure/or, or #rrggbb")));
    text.split('/').filter(|c| !c.trim().is_empty()).map(one).collect()
}

fn color(option: &str, text: &str) -> Result<[u8; 3], Failure> {
    let c = Rgb::parse(text).ok_or_else(|| Failure::Usage(format!("--{option}: {text:?} is not a colour like #aa2211")))?;
    Ok([c.0, c.1, c.2])
}

fn number(a: &Args, name: &str, range: RangeInclusive<f64>, default: f64) -> Result<f64, Failure> {
    a.number_or(name, range, default).map_err(Failure::Usage)
}

fn page(name: &str) -> Result<PageSize, Failure> {
    let plain = name.to_lowercase();
    if plain == "fit" {
        return Ok(PageSize::Design);
    }
    if let Some((w, h)) = plain.split_once('x') {
        if let (Ok(w), Ok(h)) = (w.parse::<f32>(), h.parse::<f32>()) {
            if !(10.0..=5000.0).contains(&w) || !(10.0..=5000.0).contains(&h) {
                return Err(Failure::Usage(format!("--page: {name} mm is no size for a page; each side can have 10 to 5000 mm")));
            }
            return Ok(PageSize::Custom(w, h));
        }
    }
    let found = PageSize::ALL.iter().find(|(_, n)| n.to_lowercase().trim_start_matches("us ") == plain);
    found.map(|p| p.0).ok_or_else(|| Failure::Usage(format!("--page: {name:?} is not a page size; use fit, a5, a4, a3, letter, legal, tabloid or 100x150")))
}

fn file_options(a: &Args) -> Result<FileOptions, Failure> {
    let mut o = FileOptions::default();
    o.look.flat = a.has("flat");
    o.look.externals = !a.has("bare");
    o.look.frame = !a.has("no-frame");
    if let Some(s) = a.get("style") {
        o.look.style = Some(known("style", s, style::ALL)?.into());
    }
    o.look.margin = a.number("margin", 0.0..=100.0).map_err(Failure::Usage)?.map(|m| m / 100.0);
    o.look.page = match a.get("background") {
        None => Page::AsDesigned,
        Some("none") => Page::Clear,
        Some(c) => Page::Color(color("background", c)?),
    };
    o.size = number(a, "size", 8.0..=MAX_SIDE as f64, o.size as f64)? as u32;
    let dpi = a.number("dpi", 10.0..=2400.0).map_err(Failure::Usage)?;
    let cm = a.number("cm", 0.5..=400.0).map_err(Failure::Usage)?;
    o.dpi = dpi.or(cm.map(|_| 300.0));
    if let Some(cm) = cm {
        o.pdf.width_mm = cm as f32 * 10.0;
    }
    o.pdf.dpi = o.dpi.unwrap_or(300.0) as f32;
    if let Some(p) = a.get("page") {
        o.pdf.page = page(p)?;
        o.pdf.margin_mm = 10.0;
    }
    o.quality = number(a, "quality", 1.0..=100.0, 92.0)? as u8;
    Ok(o)
}

/// With --cm the width is given, but pictures are drawn by their longer side.
fn picture_size(a: &Args, doc: &Document, o: &mut FileOptions) -> Result<(), Failure> {
    let Some(cm) = a.number("cm", 0.5..=400.0).map_err(Failure::Usage)? else { return Ok(()) };
    let wide = cm / 2.54 * o.dpi.unwrap_or(300.0);
    let (w, h) = Svg::parse(&o.look.svg(doc))?.size();
    let long = wide * (h as f64 / w as f64).max(1.0);
    if long > MAX_SIDE as f64 {
        return Err(Failure::Usage(format!("{cm} cm at this resolution would be {long:.0} pixels; the limit is {MAX_SIDE}")));
    }
    o.size = long.round() as u32;
    Ok(())
}

// ---- Writing ----

fn format_of(out: &str) -> Result<Format, Failure> {
    match Format::of(out) {
        Some(Format::Gif) => Err(Failure::Usage("GIF is for moving pictures; use the wave command".into())),
        Some(f) => Ok(f),
        None => Err(Failure::Usage(format!("cannot tell the format of {out:?}; end it in .png, .jpg, .webp, .svg, .pdf, .ico, .icns or .tabard"))),
    }
}

fn write(out: &Path, data: &[u8]) -> Result<(), String> {
    let folder = out.parent().filter(|p| !p.as_os_str().is_empty());
    folder.map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(out, data)).map_err(|e| format!("{}: {e}", out.display()))
}

fn save_picture(out: &Path, img: &Image, quality: u8) -> Done {
    let data = match format_of(&out.to_string_lossy())? {
        Format::Png => img.to_png_with(&PngOptions::default()),
        Format::Jpeg => img.to_jpeg(&JpegOptions { quality, ..Default::default() })?,
        Format::Webp => img.to_webp()?,
        _ => return Err(Failure::Usage("scenes are pictures; use .png, .jpg or .webp".into())),
    };
    Ok(write(out, &data)?)
}

fn draw(a: &Args, doc: &Document, out: &str, mut o: FileOptions) -> Done {
    let format = format_of(out)?;
    picture_size(a, doc, &mut o)?;
    Ok(write(Path::new(out), &encode(doc, format, &o)?)?)
}

// ---- Commands ----

fn render_design(a: &Args) -> Done {
    let mut o = file_options(a)?;
    if let Some(s) = a.words.get(2) {
        let size = s.parse().ok().filter(|s| (8..=MAX_SIDE).contains(s));
        o.size = size.ok_or_else(|| Failure::Usage(format!("{s:?} is not a size in pixels")))?;
    }
    format_of(&a.words[1])?;
    draw(a, &open(&a.words[0])?, &a.words[1], o)
}

/// The designs meant by files and folders.
fn gather(words: &[String]) -> Result<Vec<PathBuf>, Failure> {
    let mut files = vec![];
    for w in words {
        let p = PathBuf::from(w);
        if !p.is_dir() {
            files.push(p);
            continue;
        }
        let inside = std::fs::read_dir(&p).map_err(|e| format!("{w}: {e}"))?;
        let mut found: Vec<PathBuf> = inside.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "tabard")).collect();
        found.sort();
        files.extend(found);
    }
    if files.is_empty() {
        return Err(Failure::Run("no .tabard files there".into()));
    }
    Ok(files)
}

fn convert(a: &Args) -> Done {
    let to = a.get("to").ok_or_else(|| Failure::Usage("say which format: --to png".into()))?;
    let format = format_of(&format!("x.{to}"))?;
    let o = file_options(a)?;
    let files = gather(&a.words)?;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failed = std::sync::atomic::AtomicUsize::new(0);
    let target = |file: &Path| {
        let folder = a.get("out").map_or_else(|| file.parent().unwrap_or(Path::new("")).to_path_buf(), PathBuf::from);
        // Not `with_extension`, which would cut "St. Andrew" short.
        folder.join(format!("{}.{}", file.file_stem().unwrap_or_default().to_string_lossy(), format.extension()))
    };
    let mut taken = std::collections::HashMap::new();
    for file in &files {
        if let Some(other) = taken.insert(target(file), file).filter(|o| *o != file) {
            return Err(Failure::Run(format!("{} and {} would both become {}", other.display(), file.display(), target(file).display())));
        }
    }
    let one = |file: &Path| -> Result<PathBuf, String> {
        let out = target(file);
        let doc = open(&file.to_string_lossy()).map_err(message)?;
        draw(a, &doc, &out.to_string_lossy(), o.clone()).map_err(|e| format!("{}: {}", file.display(), message(e)))?;
        Ok(out)
    };
    std::thread::scope(|s| {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(files.len());
        for _ in 0..threads {
            s.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    match one(file) {
                        Ok(out) => say(&out.to_string_lossy()),
                        Err(e) => {
                            failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            eprintln!("{e}");
                        }
                    }
                }
            });
        }
    });
    match failed.into_inner() {
        0 => Ok(()),
        n => Err(Failure::Run(format!("{n} of {} designs failed", files.len()))),
    }
}

pub fn message(f: Failure) -> String {
    match f {
        Failure::Usage(e) | Failure::Run(e) => e,
    }
}

fn draw_blazon(a: &Args) -> Done {
    let o = file_options(a)?;
    let shape = known("shape", a.get("shape").unwrap_or("heater"), shapes::ALL)?;
    format_of(&a.words[1])?;
    let p = blazon::parse(&a.words[0]).map_err(|e| format!("could not read the blazon: {e}"))?;
    p.notes.iter().for_each(|n| eprintln!("note: {}", n.text));
    let mut doc = Document::new(&a.words[0], shape, p.coat);
    p.outside.apply(&mut doc.achievement);
    draw(a, &doc, &a.words[1], o)
}

fn describe(a: &Args) -> Done {
    for w in &a.words {
        let doc = open(w)?;
        let text = blazon::describe(&doc);
        let text = if text.is_empty() { "(this design has no blazon)" } else { text.as_str() };
        say(&if a.words.len() > 1 { format!("{w}: {text}") } else { text.to_string() });
    }
    Ok(())
}

fn invent(a: &Args) -> Done {
    let o = file_options(a)?;
    let theme = a.get("theme").map_or(Ok(""), |t| known("theme", t, random::THEMES))?;
    let mood = a.get("mood").map_or(Ok(""), |m| known("mood", m, random::MOODS))?;
    let charge = a.get("charge").map_or(Ok(""), known_charge)?;
    let recipe = random::Recipe {
        theme: theme.into(),
        complexity: number(a, "busy", 0.0..=100.0, 50.0)? / 100.0,
        strict: a.has("strict"),
        achievement: a.has("achievement"),
        mood: mood.into(),
        charge: charge.into(),
        shape: a.get("shape").map_or(Ok(""), |s| known("shape", s, shapes::ALL))?.into(),
        style: a.get("style").map_or(Ok(""), |s| known("style", s, style::ALL))?.into(),
        colours: known_colours(a.get("colours").unwrap_or_default())?,
    };
    let seed = seed(a)?;
    let count = number(a, "count", 1.0..=1000.0, 1.0)? as u64;
    let out = &a.words[0];
    let format = format_of(out)?;
    for i in 0..count {
        let doc = random::generate(&recipe, seed + i);
        let name = if count == 1 { out.clone() } else { numbered(out, i + 1, format) };
        draw(a, &doc, &name, o.clone())?;
        if count > 1 {
            say(&name);
        }
    }
    Ok(())
}

fn numbered(out: &str, n: u64, format: Format) -> String {
    let stem = out.rsplit_once('.').map_or(out, |s| s.0);
    format!("{stem}-{n}.{}", format.extension())
}

fn seed(a: &Args) -> Result<u64, Failure> {
    a.get("seed").map_or(Ok(1), |s| s.parse::<u32>().map(u64::from).map_err(|_| Failure::Usage(format!("--seed: {s:?} is not a whole number"))))
}

fn show_in_use(a: &Args) -> Done {
    let [scene, design, out] = [&a.words[0], &a.words[1], &a.words[2]];
    let every = scene == "all";
    if !every {
        known("scene", scene, MOCKUPS)?;
        format_of(out)?;
    }
    let optional = |name: &str| a.get(name).map(|c| color(name, c)).transpose();
    let metal = a.get("metal").map(|m| {
        let found = mockup::Metal::ALL.iter().find(|(_, n)| n.eq_ignore_ascii_case(m));
        found.map(|f| f.0).ok_or_else(|| Failure::Usage(format!("--metal: {m:?} is not gold, silver, bronze or copper")))
    });
    let doc = open(design)?;
    let o = MockupOptions {
        size: number(a, "size", 128.0..=4096.0, 1600.0)? as u32,
        color: optional("color")?,
        background: optional("background")?,
        metal: metal.transpose()?,
        text: a.get("text").unwrap_or_default().into(),
        name: doc.name.clone(),
        seed: seed(a)? as u32,
    };
    let quality = number(a, "quality", 1.0..=100.0, 92.0)? as u8;
    for m in MOCKUPS.iter().filter(|m| every || m.id == scene) {
        let art = Look::for_mockup(m.id, &doc).draw(&doc, o.size.max(1200))?;
        let img = mockup(m.id, &art, &o)?;
        let file = if every { Path::new(out).join(m.id).with_extension("png") } else { out.into() };
        save_picture(&file, &img, quality)?;
        if every {
            say(&file.to_string_lossy());
        }
    }
    Ok(())
}

fn wave_gif(a: &Args) -> Done {
    if Format::of(&a.words[1]) != Some(Format::Gif) {
        return Err(Failure::Usage("the film is a GIF; end the name in .gif".into()));
    }
    let sky = a.get("sky").unwrap_or("day");
    let sky = Sky::ALL.iter().find(|(_, n)| n.eq_ignore_ascii_case(sky)).map(|s| s.0);
    let sky = sky.ok_or_else(|| Failure::Usage("--sky must be day, sunset, night, storm or plain".into()))?;
    let mut wave = WaveOptions {
        wind: number(a, "wind", 0.0..=100.0, 85.0)? as f32 / 100.0,
        amplitude: number(a, "waves", 0.0..=200.0, 100.0)? as f32 / 100.0,
        transparent: false,
        ..Default::default()
    };
    match a.get("background") {
        Some("none") => wave.transparent = true,
        Some(c) => wave.background = color("background", c)?,
        None => {}
    }
    let w = number(a, "size", 32.0..=2048.0, 560.0)? as u32;
    let fps = number(a, "fps", 5.0..=50.0, 20.0)? as f32;
    let frames = ((number(a, "seconds", 0.2..=12.0, 2.0)? as f32 * fps).round() as u32).max(2);
    if frames as u64 * w as u64 * w as u64 > 400_000_000 {
        return Err(Failure::Usage("that film would be enormous; choose a smaller --size or fewer --seconds".into()));
    }
    let doc = open(&a.words[0])?;
    let art = Look { flat: true, ..Look::cut_out() }.draw(&doc, 1400)?;
    let (mount, h) = if a.has("banner") { (Mount::Crossbar, w * 6 / 5) } else { (Mount::Pole, w * 3 / 4) };
    let film = Film::new(&art, &Scene { mount, sky, wave }, w, h)?;
    let list: Vec<Image> = (0..frames).map(|i| film.frame(i as f32 / frames as f32)).collect();
    Ok(write(Path::new(&a.words[1]), &to_gif(&list, fps)?)?)
}

fn list(a: &Args) -> Done {
    let Some(reg) = a.words.first() else {
        say(&REGISTRIES.join("\n"));
        return Ok(());
    };
    let names: Vec<(String, String)> = match reg.as_str() {
        "charges" => charges::all().iter().map(|c| (c.id.clone(), c.name.clone())).collect(),
        "templates" => templates::all().iter().map(|t| (t.id.into(), t.name.into())).collect(),
        _ => all_samples(reg)?.into_iter().map(|s| (s.0, s.1)).collect(),
    };
    say(&names.iter().map(|(id, name)| format!("{id}\t{name}")).collect::<Vec<_>>().join("\n"));
    Ok(())
}

fn icons(a: &Args) -> Done {
    let load = |name: &str| Ok::<_, Failure>(Svg::parse(&render(&open(name)?, &RenderOptions::default()).svg)?);
    let (large, small) = (load(&a.words[0])?, load(&a.words[1])?);
    let drawing = |size: u32| if size <= 32 { &small } else { &large };
    let folder = Path::new(&a.words[2]);
    for size in ICON_SIZES {
        write(&folder.join(format!("icon-{size}.png")), &icon(drawing(size), size)?.to_png())?;
    }
    write(&folder.join("icon.ico"), &to_ico_with(drawing)?)?;
    Ok(write(&folder.join("icon.icns"), &to_icns_with(drawing)?)?)
}

fn all_samples(reg: &str) -> Result<Vec<Sample>, Failure> {
    if REGISTRIES.contains(&reg) || reg.ends_with(".txt") { Ok(samples(reg)?) } else { Err(Failure::Usage(unknown_registry(reg))) }
}

fn sheet(a: &Args) -> Done {
    let cell = a.words.get(2).map_or(Some(160), |s| s.parse().ok()).filter(|c| (32..=1000).contains(c));
    let cell: u32 = cell.ok_or_else(|| Failure::Usage("CELL is the size of one picture, 32 to 1000".into()))?;
    let filter = a.words.get(3).map_or("", |s| s.as_str());
    if format_of(&a.words[1])? != Format::Png {
        return Err(Failure::Usage("sheets are PNG files; end the name in .png".into()));
    }
    let random = a.words[0] == "random";
    let list: Vec<Sample> = if random { invented(filter)? } else { all_samples(&a.words[0])? };
    let wanted = filter.to_lowercase();
    let list: Vec<Sample> = list.into_iter().filter(|s| random || s.0.to_lowercase().contains(&wanted) || s.1.to_lowercase().contains(&wanted)).collect();
    if list.is_empty() {
        return Err(Failure::Run(format!("nothing among the {} is called {filter:?}", a.words[0])));
    }
    let mut pictures = vec![];
    for (id, _, doc) in &list {
        let picture = if a.words[0] == "mockups" {
            let size = cell.max(400);
            rasterize(&Look::for_mockup(id, doc).svg(doc), size).and_then(|art| mockup(id, &art, &MockupOptions { size, ..Default::default() }))
        } else {
            rasterize(&render(doc, &RenderOptions { pixels: cell, ..Default::default() }).svg, cell)
        };
        match picture {
            Ok(img) => pictures.push((id.clone(), img)),
            Err(e) => eprintln!("{id}: {e}"),
        }
    }
    let o = ContactOptions { cell, columns: (1400 / (cell + cell / 14)).max(1), background: [236, 236, 232], label_font: "plain", ..Default::default() };
    write(Path::new(&a.words[1]), &contact_sheet(&pictures, &o)?.to_png())?;
    say(&list.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(" "));
    Ok(())
}

fn print_credits(a: &Args) -> Done {
    let docs = a.words.iter().map(|w| open(w)).collect::<Result<Vec<_>, _>>()?;
    let text = credits(&docs.iter().collect::<Vec<_>>());
    say(text.as_deref().unwrap_or("All artwork here is Tabard's own; nobody needs to be named."));
    if docs.iter().any(|d| !charges::non_commercial(d).is_empty()) {
        eprintln!("note: some of this artwork may not be used commercially");
    }
    Ok(())
}
