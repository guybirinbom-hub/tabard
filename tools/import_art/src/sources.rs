//! Reading each collection.

use crate::catalog::Row;
use crate::encode::{normalise, Shape};
use crate::{icons, Charge};
use std::path::Path;
use tabard_core::import::{self, Art, Paint};
use tabard_core::Rgb;

type Loader = fn(&Path, &Row) -> Result<Charge, String>;

pub const ALL: &[(&str, Loader)] = &[("armoria.tsv", armoria), ("gameicons.tsv", icons::load)];

const MAIN: Rgb = Rgb(0xd7, 0x37, 0x4a);
const SECOND: Rgb = Rgb(0xfe, 0, 2);
const THIRD: Rgb = Rgb(0xfe, 0, 3);
/// Armoria colours areas by class; these colours stand in for the classes while parsing.
const CLASSES: &str = "<style>.secondary{fill:#fe0002}.tertiary{fill:#fe0003}.pseudostroke{fill:#000}</style>";

fn armoria(dir: &Path, row: &Row) -> Result<Charge, String> {
    let path = dir.join("armoria/static/charges").join(format!("{}.svg", row.file));
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let at = text.find("<svg").and_then(|i| text[i..].find('>').map(|j| i + j + 1)).ok_or("no svg")?;
    let styled = format!("{}{CLASSES}{}", &text[..at], &text[at..]);
    let art = import::parse(&styled).or_else(|e| {
        // One file has a closing tag too many.
        let i = styled.rfind("</g>").ok_or(e)?;
        import::parse(&format!("{}{}", &styled[..i], &styled[i + 4..]))
    })?;
    let mut shapes = shapes(&art);
    if row.options.split(' ').any(|o| o == "swap") {
        for s in &mut shapes {
            s.fill = match s.fill.as_str() { "M" => "S".into(), "S" => "M".into(), f => f.into() };
        }
    }
    let (width, height) = normalise(&mut shapes);
    let meta = |k: &str| {
        let m = text.split("<metadata").nth(1)?.split('>').next()?;
        Some(m.split(&format!("{k}=\"")).nth(1)?.split('"').next()?.trim().to_string())
    };
    let source = meta("source").unwrap_or_default();
    let (license, commercial) = license(&meta("license").unwrap_or_default());
    let author = meta("author").unwrap_or_else(|| {
        if source.contains("wappenwiki") { "WappenWiki".into() } else { "Unknown (via Armoria)".into() }
    });
    let source = if source.is_empty() { "https://github.com/Azgaar/armoria".into() } else { source };
    Ok(Charge { row: row.clone(), shapes, width, height, author, source, license, commercial })
}

/// Short licence name and whether it allows commercial use.
fn license(url: &str) -> (String, bool) {
    let known = [
        ("by-nc-sa/3.0", "CC BY-NC-SA 3.0", false),
        ("zero/1.0", "CC0", true),
        ("by-sa/2.5", "CC BY-SA 2.5", true),
        ("by-sa/3.0", "CC BY-SA 3.0", true),
        ("by-sa/4.0", "CC BY-SA 4.0", true),
        ("by/1.0", "CC BY 1.0", true),
        ("by/4.0", "CC BY 4.0", true),
        ("fdl-1.3", "GFDL 1.3", true),
        ("artlibre", "Free Art License", true),
    ];
    match known.iter().find(|k| url.contains(k.0)) {
        Some(k) => (k.1.into(), k.2),
        None => ("Unknown".into(), false),
    }
}

/// Paint of the art → roles of the library.
pub fn shapes(art: &Art) -> Vec<Shape> {
    art.pieces
        .iter()
        .map(|p| Shape {
            path: p.path.clone(),
            fill: role(p.fill, art),
            opacity: p.fill_opacity,
            stroke: if p.stroked() { p.stroke_width } else { 0.0 },
            even_odd: p.even_odd,
        })
        .filter(|s| s.fill != "N" || s.stroke > 0.0)
        .collect()
}

fn role(p: Paint, art: &Art) -> String {
    let c = match p {
        Paint::None => return "N".into(),
        Paint::Solid(c) => c,
        // Shading on one amphora; its middle colour is close enough.
        Paint::Gradient(i) => art.gradients[i].stops.first().map_or(MAIN, |s| s.1),
    };
    let (lo, hi) = (c.0.min(c.1).min(c.2), c.0.max(c.1).max(c.2));
    match c {
        MAIN => "M".into(),
        SECOND => "S".into(),
        THIRD => "T".into(),
        _ if hi < 0x3c => "K".into(),
        _ if lo > 0xee => "W".into(),
        _ => c.css(),
    }
}
