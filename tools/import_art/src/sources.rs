//! Reading each collection.

use crate::catalog::Row;
use crate::encode::{normalise, Shape};
use crate::{icons, Charge};
use kurbo::{BezPath, PathEl, Shape as _};
use std::path::Path;
use tabard_core::import::{self, Art, Paint};
use tabard_core::Rgb;

type Loader = fn(&Path, &Row) -> Result<Charge, String>;

pub const ALL: &[(&str, Loader)] = &[("armoria.tsv", armoria), ("gameicons.tsv", icons::load), ("region.tsv", region)];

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

/// All but the first subpath.
fn without_first(p: &BezPath) -> BezPath {
    let starts = |e: &PathEl| matches!(e, PathEl::MoveTo(_));
    let e = p.elements();
    let second = e.iter().skip(1).position(starts).map_or(0, |i| i + 1);
    BezPath::from_vec(e[second..].to_vec())
}

/// Emblems on flags. Options: `#rrggbb>R` gives the pieces of one colour a role, other colours are
/// left out; `box=x0,y0,x1,y1` keeps the pieces that lie inside; `hole` takes what a piece leaves open.
fn region(dir: &Path, row: &Row) -> Result<Charge, String> {
    let path = dir.join("region/svg").join(format!("{}.svg", row.file.split(':').next().unwrap()));
    let art = import::parse(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    let roles: Vec<(&str, &str)> = row.options.split(' ').filter_map(|o| o.split_once('>')).collect();
    let area: Option<Vec<f64>> =
        row.options.split(' ').find_map(|o| o.strip_prefix("box=")).map(|b| b.split(',').map(|n| n.parse().unwrap()).collect());
    let hole = row.options.split(' ').any(|o| o == "hole");
    let mut shapes = vec![];
    for p in &art.pieces {
        let b = p.path.bounding_box();
        if area.as_ref().is_some_and(|a| b.x0 < a[0] || b.x1 > a[2] || b.y0 < a[1] || b.y1 > a[3]) {
            continue;
        }
        let of = |paint: Paint| match paint {
            Paint::Solid(c) => roles.iter().find(|r| r.0 == c.css()).map(|r| r.1.to_string()),
            _ => None,
        };
        let (fill, line) = (of(p.fill), p.stroked() && of(p.stroke).is_some());
        // Borders of shields are wider than any engraved line.
        if line && p.stroke_width > 0.02 * b.width().max(1000.0) {
            continue;
        }
        if fill.is_none() && !line {
            continue;
        }
        shapes.push(Shape {
            path: if hole { without_first(&p.path) } else { p.path.clone() },
            fill: fill.unwrap_or("N".into()),
            opacity: 1.0,
            stroke: if line { p.stroke_width } else { 0.0 },
            even_odd: p.even_odd,
        });
    }
    if shapes.is_empty() {
        return Err("nothing selected".into());
    }
    let (width, height) = normalise(&mut shapes);
    Ok(Charge {
        row: row.clone(),
        shapes,
        width,
        height,
        author: "Wikimedia Commons".into(),
        source: "https://github.com/fonttools/region-flags".into(),
        license: "Public domain".into(),
        commercial: true,
    })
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
