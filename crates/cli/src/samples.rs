//! One example design per entry of each registry.

use crate::commands::{known, known_charge, known_colours, message, Failure};
use tabard_core::*;

/// Everything `list` and `sheet` know.
pub const REGISTRIES: &[&str] = &[
    "shapes", "divisions", "lines", "ordinaries", "patterns", "charges", "arrangements", "styles", "shadings",
    "textures", "frames", "helms", "mantlings", "crowns", "surrounds", "compartments", "scrolls", "pavilions",
    "behinds", "wreaths", "collars", "poles", "finials", "sets", "fonts", "text_paths", "templates", "palettes", "themes", "moods",
    "mockups", "random", "roll",
];

pub fn unknown_registry(name: &str) -> String {
    match crate::args::nearest(name, REGISTRIES.iter().copied()) {
        Some(n) => format!("there is no list called {name:?}; did you mean {n}?"),
        None => format!("there is no list called {name:?}; choose from: {}", REGISTRIES.join(" ")),
    }
}

/// Id, name and example.
pub type Sample = (String, String, Document);

/// One example document per entry of a registry.
pub fn samples(reg: &str) -> Result<Vec<Sample>, String> {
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
            d.coat = Coat::divided(id, ["gules", "argent", "azure", "or", "vert", "sable"].map(Fill::from)[..divisions::uses(id).fills.clamp(2, 6)].to_vec())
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
            let (fill, second) = externals::compartment_inks(id);
            d.achievement.compartment = Some(Compartment { kind: id.into(), fill: fill.into(), second });
            d.achievement.supporters = Some(Supporters { dexter: Some(Figurine::default()), sinister: Some(Figurine::default()) })
        }),
        "scrolls" => each(externals::SCROLLS, &|id, d| d.achievement.motto = Some(Motto { kind: id.into(), ..Default::default() })),
        "pavilions" => each(externals::PAVILIONS, &|id, d| d.achievement.pavilion = Some(Pavilion { kind: id.into(), ..Default::default() })),
        "behinds" => each(externals::BEHINDS, &|id, d| d.achievement.behind = Some(Behind { kind: id.into(), ..Default::default() })),
        "wreaths" => each(externals::WREATHS, &|id, d| d.achievement.wreath = Some(Wreath { kind: id.into(), ..Default::default() })),
        "collars" => each(externals::COLLARS, &|id, d| d.achievement.collar = Some(Collar { kind: id.into(), ..Default::default() })),
        "poles" => each(externals::POLES, &|id, d| { d.shape.kind = "flag".into(); d.achievement.hardware = Some(Hardware { pole: id.into(), fringe: true, cords: true, ..Default::default() }) }),
        "sets" => each(externals::SETS, &|id, d| { d.coat = arms(); externals::apply_set(d, id) }),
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
        "random" => return invented("").map_err(message),
        "themes" => random::THEMES.iter().map(|t| {
            let r = random::Recipe { theme: t.id.into(), complexity: 0.4, strict: true, ..Default::default() };
            (t.id.into(), t.name.into(), random::generate(&r, 1))
        }).collect(),
        "moods" => random::MOODS.iter().map(|m| {
            let r = random::Recipe { mood: m.id.into(), complexity: 0.4, strict: true, ..Default::default() };
            (m.id.into(), m.name.into(), random::generate(&r, 1))
        }).collect(),
        "mockups" => each(tabard_raster::MOCKUPS, &|_, d| d.coat = arms()),
        "roll" => blazon::roll::ROLL.iter().filter_map(|e| {
            let coat = blazon::parse(e.blazon).inspect_err(|m| eprintln!("{}: {m}", e.name)).ok()?.coat;
            Some((e.name.into(), e.name.into(), Document::new(e.name, "heater", coat)))
        }).collect(),
        // Blazons from a text file, one a line.
        file if file.ends_with(".txt") => std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?.lines().enumerate().filter_map(|(i, line)| {
            Some(((i + 1).to_string(), line.to_string(), Document::new(line, "heater", blazon::parse(line).ok()?.coat)))
        }).collect(),
        _ => return Err(unknown_registry(reg)),
    })
}

/// Generated designs. The filter is a list of a theme id and wishes: `druid arms free 0.8 @100 mood=fierce`.
/// `free` leaves the rule of tincture, `arms` adds helm and crest, a number is the complexity and
/// `@n` the first seed. `vary=0.5` shows variations of the first design instead, and `recolour` the same
/// in other colours.
pub fn invented(filter: &str) -> Result<Vec<Sample>, Failure> {
    let mut r = random::Recipe { strict: true, complexity: f64::NAN, ..Default::default() };
    let mut first = 0;
    let mut vary: Option<f64> = None;
    for w in filter.split_whitespace() {
        match w.split_once('=') {
            Some(("mood", v)) => r.mood = known("mood", v, random::MOODS)?.into(),
            Some(("charge", v)) => r.charge = known_charge(v)?.into(),
            Some(("shape", v)) => r.shape = known("shape", v, shapes::ALL)?.into(),
            Some(("style", v)) => r.style = known("style", v, style::ALL)?.into(),
            Some(("colours", v)) => r.colours = known_colours(v)?,
            Some(("vary", v)) => vary = Some(v.parse().map_err(|_| Failure::Usage(format!("{w:?}: say how much, such as vary=0.5")))?),
            _ if w == "recolour" => vary = Some(-1.0),
            _ if w == "arms" => r.achievement = true,
            _ if w == "free" => r.strict = false,
            _ if w.starts_with('@') => first = w[1..].parse().unwrap_or(0),
            _ => match w.parse() {
                Ok(c) => r.complexity = c,
                Err(_) => r.theme = known("theme", w, random::THEMES)?.into(),
            },
        }
    }
    let spread = r.complexity.is_nan();
    if let Some(amount) = vary {
        r.complexity = if spread { 0.5 } else { r.complexity };
        let base = random::generate(&r, first);
        return Ok((0..48).map(|i| {
            let doc = match i {
                0 => base.clone(),
                _ if amount < 0.0 => random::recolour(&base, i),
                _ => random::vary(&base, i, amount),
            };
            (i.to_string(), doc.name.clone(), doc)
        }).collect());
    }
    Ok((first..first + 48).map(|i| {
        if spread {
            r.complexity = [0.1, 0.3, 0.5, 0.7, 0.9][i as usize % 5];
        }
        let doc = random::generate(&r, i);
        (format!("{i} {}", doc.name), doc.name.clone(), doc)
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_registry_has_samples() {
        for r in REGISTRIES.iter().filter(|r| **r != "random") {
            let list = samples(r).unwrap();
            assert!(!list.is_empty(), "{r}");
        }
        assert!(samples("shape").unwrap_err().contains("shapes"));
    }
}
