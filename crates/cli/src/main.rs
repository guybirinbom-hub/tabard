//! Command-line companion for Tabard. Run without arguments for help.

use std::process::ExitCode;
use tabard_core::*;
use tabard_raster::{rasterize, Image};

const HELP: &str = "\
Usage:
  tabard-cli render <design.json|-> <out.svg|out.png> [size]   Render a design
  tabard-cli sheet <registry> <out.png> [cell] [filter]        Contact sheet of a registry:
        shapes divisions lines ordinaries patterns charges arrangements styles shadings
        textures frames helms mantlings crowns surrounds compartments scrolls pavilions
        behinds wreaths collars poles finials fonts text_paths templates palettes themes random
  sheet random takes a theme id and wishes as filter, such as \"druid arms free 0.8 @100 mood=fierce\"
  tabard-cli list <registry>                                   Ids and names";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match a.as_slice() {
        ["render", file, out, rest @ ..] => render_file(file, out, rest.first().and_then(|s| s.parse().ok()).unwrap_or(1000)),
        ["sheet", reg, out, rest @ ..] => sheet(reg, out, rest.first().and_then(|s| s.parse().ok()).unwrap_or(160), rest.get(1).unwrap_or(&"")),
        ["list", reg] => samples(reg).map(|v| v.iter().for_each(|(id, name, _)| println!("{id}\t{name}"))),
        _ => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn render_file(file: &str, out: &str, size: u32) -> Result<(), String> {
    let json = if file == "-" {
        std::io::read_to_string(std::io::stdin()).map_err(|e| e.to_string())?
    } else {
        std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?
    };
    let r = render(&Document::from_json(&json)?, &RenderOptions::default());
    let bytes = if out.ends_with(".svg") { r.svg.into_bytes() } else { rasterize(&r.svg, size)?.to_png() };
    std::fs::write(out, bytes).map_err(|e| format!("{out}: {e}"))
}

type Sample = (String, String, Document);

/// One example document per entry of a registry.
fn samples(reg: &str) -> Result<Vec<Sample>, String> {
    let each = |list: &[Info], f: &dyn Fn(&str, &mut Document)| -> Vec<Sample> {
        list.iter()
            .map(|i| {
                let mut d = Document::new(i.name, "heater", Coat::plain("azure"));
                f(i.id, &mut d);
                d.assign_ids();
                (i.id.to_string(), i.name.to_string(), d)
            })
            .collect()
    };
    let arms = || Coat::divided("per_pale", vec!["gules".into(), "argent".into()])
        .with(Layer::charge("lion_rampant", "or").at(0.5, 0.45, 0.6));
    Ok(match reg {
        "shapes" => each(shapes::ALL, &|id, d| { d.shape = Shape::of(id); d.coat = Coat::divided("quarterly", vec!["gules".into(), "argent".into()]) }),
        "divisions" => each(divisions::ALL, &|id, d| {
            d.coat = Coat::divided(id, ["gules", "argent", "azure", "or", "vert", "sable"].map(Fill::from)[..if id.contains("tierced") || id.contains("pall") { 3 } else { 2 }].to_vec())
        }),
        "lines" => each(lines::ALL, &|id, d| {
            d.coat = Coat::divided("per_fess", vec!["azure".into(), "argent".into()]).line(id)
                .with(Layer::ordinary("chief", "gules").ord(|o| o.line = id.into()))
        }),
        "ordinaries" => each(ordinaries::ALL, &|id, d| d.coat = Coat::plain("azure").with(Layer::ordinary(id, "or"))),
        "patterns" => each(patterns::ALL, &|id, d| {
            let (a, b) = patterns::default_inks(id).unwrap_or(("argent".into(), "azure".into()));
            d.coat = Coat::plain(Fill::pattern(id, a, b))
        }),
        "charges" => charges::all().iter().map(|c| {
            let mut d = Document::new(&c.name, "flag", Coat::plain("celeste").with(Layer::charge(&c.id, "gules").at(0.5, 0.5, 0.9)));
            d.shape.ratio = 1.0;
            (c.id.clone(), c.name.clone(), d)
        }).collect(),
        "arrangements" => each(arrange::ALL, &|id, d| d.coat = Coat::plain("azure").with(Layer::charge("mullet", "or").grp(|g| g.arrangement = Arrangement::of(id, 6)))),
        "styles" => each(style::ALL, &|id, d| { d.coat = arms(); d.style.kind = id.into() }),
        "shadings" => each(style::SHADINGS, &|id, d| { d.coat = arms(); d.style.shading = id.into() }),
        "textures" => each(style::TEXTURES, &|id, d| { d.coat = arms(); d.style.texture = id.into(); d.style.texture_amount = 0.8 }),
        "frames" => each(style::FRAMES, &|id, d| { d.coat = arms(); d.style.frame = id.into() }),
        "helms" => each(externals::HELMS, &|id, d| d.achievement.helm = Some(Helm { kind: id.into(), ..Default::default() })),
        "mantlings" => each(externals::MANTLINGS, &|id, d| { d.achievement.helm = Some(Helm::default()); d.achievement.mantling = Some(Mantling { kind: id.into(), ..Default::default() }) }),
        "crowns" => each(externals::CROWNS, &|id, d| d.achievement.crown = Some(Crown { kind: id.into(), ..Default::default() })),
        "surrounds" => each(externals::CREST_SURROUNDS, &|id, d| {
            d.achievement.helm = Some(Helm::default());
            d.achievement.crest = Some(Crest { between: id.into(), ..Default::default() })
        }),
        "compartments" => each(externals::COMPARTMENTS, &|id, d| {
            d.achievement.compartment = Some(Compartment { kind: id.into(), ..Default::default() });
            d.achievement.supporters = Some(Supporters { dexter: Some(Figurine::default()), sinister: Some(Figurine::default()) })
        }),
        "scrolls" => each(externals::SCROLLS, &|id, d| d.achievement.motto = Some(Motto { kind: id.into(), ..Default::default() })),
        "pavilions" => each(externals::PAVILIONS, &|id, d| d.achievement.pavilion = Some(Pavilion { kind: id.into(), ..Default::default() })),
        "behinds" => each(externals::BEHINDS, &|id, d| d.achievement.behind = Some(Behind { kind: id.into(), ..Default::default() })),
        "wreaths" => each(externals::WREATHS, &|id, d| d.achievement.wreath = Some(Wreath { kind: id.into(), ..Default::default() })),
        "collars" => each(externals::COLLARS, &|id, d| d.achievement.collar = Some(Collar { kind: id.into(), ..Default::default() })),
        "poles" => each(externals::POLES, &|id, d| { d.shape.kind = "flag".into(); d.achievement.hardware = Some(Hardware { pole: id.into(), fringe: true, cords: true, ..Default::default() }) }),
        "finials" => each(externals::FINIALS, &|id, d| { d.shape.kind = "flag".into(); d.achievement.hardware = Some(Hardware { finial: id.into(), ..Default::default() }) }),
        "fonts" => each(text::FONTS, &|id, d| {
            d.shape.kind = "flag".into();
            d.coat = Coat::plain("argent").with(Layer::text(text::specimen(id), "sable").at(0.5, 0.5, 0.13).txt(|t| t.font = id.into()))
        }),
        "text_paths" => each(text::PATHS, &|id, d| {
            d.shape.kind = "flag".into();
            let bend = if id.starts_with("circle") { 0.3 } else { 0.6 };
            d.coat = Coat::plain("azure").with(Layer::text("SEMPER FIDELIS", "or").at(0.5, 0.5, 0.11).txt(|t| { t.path = id.into(); t.bend = bend }))
        }),
        "templates" => templates::all().iter().map(|t| (t.id.into(), t.name.into(), (t.build)())).collect(),
        "palettes" => palettes::all().into_iter().map(|p| {
            let mut d = Document::new(&p.name, "heater", Coat::striped("barry", 7, ["or", "argent", "gules", "azure", "vert", "purpure", "sable"].map(Fill::from).to_vec()));
            let name = p.name.clone();
            d.palette = p;
            (name.clone(), name, d)
        }).collect(),
        "random" => invented(""),
        "themes" => random::THEMES.iter().map(|t| {
            let r = random::Recipe { theme: t.id.into(), complexity: 0.4, strict: true, ..Default::default() };
            (t.id.into(), t.name.into(), random::generate(&r, 1))
        }).collect(),
        _ => return Err(format!("unknown registry {reg:?}\n{HELP}")),
    })
}

/// Generated designs. The filter is a list of a theme id and wishes: `druid arms free 0.8 @100 mood=fierce`.
/// `free` leaves the rule of tincture, `arms` adds helm and crest, a number is the complexity and
/// `@n` the first seed. `vary=0.5` shows variations of the first design instead, and `recolour` the same
/// in other colours.
fn invented(filter: &str) -> Vec<Sample> {
    let mut r = random::Recipe { strict: true, complexity: f64::NAN, ..Default::default() };
    let mut first = 0;
    let mut vary: Option<f64> = None;
    for w in filter.split_whitespace() {
        match w.split_once('=') {
            Some(("mood", v)) => r.mood = v.into(),
            Some(("charge", v)) => r.charge = v.into(),
            Some(("shape", v)) => r.shape = v.into(),
            Some(("style", v)) => r.style = v.into(),
            Some(("colours", v)) => r.colours = v.split('/').filter_map(tabard_core::Ink::parse).collect(),
            Some(("vary", v)) => vary = v.parse().ok(),
            _ if w == "recolour" => vary = Some(-1.0),
            _ if w == "arms" => r.achievement = true,
            _ if w == "free" => r.strict = false,
            _ if w.starts_with('@') => first = w[1..].parse().unwrap_or(0),
            _ => match w.parse() {
                Ok(c) => r.complexity = c,
                Err(_) => r.theme = w.into(),
            },
        }
    }
    let spread = r.complexity.is_nan();
    if let Some(amount) = vary {
        r.complexity = if spread { 0.5 } else { r.complexity };
        let base = random::generate(&r, first);
        return (0..48).map(|i| {
            let doc = match i {
                0 => base.clone(),
                _ if amount < 0.0 => random::recolour(&base, i),
                _ => random::vary(&base, i, amount),
            };
            (i.to_string(), doc.name.clone(), doc)
        }).collect();
    }
    (first..first + 48).map(|i| {
        if spread {
            r.complexity = [0.1, 0.3, 0.5, 0.7, 0.9][i as usize % 5];
        }
        let doc = random::generate(&r, i);
        (format!("{i} {}", doc.name), doc.name.clone(), doc)
    }).collect()
}

fn sheet(reg: &str, out: &str, cell: u32, filter: &str) -> Result<(), String> {
    let list: Vec<Sample> = match reg {
        "random" => invented(filter),
        _ => samples(reg)?.into_iter().filter(|s| s.0.contains(filter) || s.1.contains(filter)).collect(),
    };
    if list.is_empty() {
        return Err("nothing to show".into());
    }
    let cell = cell.clamp(32, 1000);
    let label = 16;
    let cols = (1400 / (cell + 8)).max(1).min(list.len() as u32);
    let rows = (list.len() as u32).div_ceil(cols);
    let mut page = Image::new(cols * (cell + 8), rows * (cell + 8 + label), [236, 236, 232, 255]);
    for (i, (id, _, doc)) in list.iter().enumerate() {
        let (x, y) = ((i as u32 % cols * (cell + 8) + 4) as i64, (i as u32 / cols * (cell + 8 + label) + 4) as i64);
        match rasterize(&render(doc, &RenderOptions::default()).svg, cell) {
            Ok(img) => page.draw(&img, x + (cell - img.width) as i64 / 2, y + (cell - img.height) as i64 / 2),
            Err(e) => eprintln!("{id}: {e}"),
        }
        // Labels need the text engine; without fonts this draws nothing.
        let (p, w) = text::outline(&Document::default(), id, "plain", 11.0, 0.0);
        if w > 0.0 {
            let w = w.max(1.0) + 2.0;
            let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-1 -11 {w} 15\" width=\"{w}\" height=\"15\"><path d=\"{}\"/></svg>", svg::d(&p));
            if let Ok(img) = rasterize(&svg, w.round().max(15.0) as u32) {
                page.draw(&img, x, y + cell as i64);
            }
        }
    }
    println!("{}", list.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(" "));
    std::fs::write(out, page.to_png()).map_err(|e| format!("{out}: {e}"))
}
