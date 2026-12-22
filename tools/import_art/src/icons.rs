//! One-colour icons from game-icons.net.
//!
//! The icons are white figures whose inner drawing is simply missing. On a coat the field would
//! shine through every wrinkle, so narrow gaps are backed with the line colour: the icon then reads
//! as one solid, engraved object, like the hand-drawn charges.

use crate::catalog::Row;
use crate::encode::{normalise, Shape};
use crate::Charge;
use kurbo::{BezPath, Point, Shape as _};
use std::path::Path;
use tabard_core::geom::{boolean, flatten, inset, polygon, BoolOp};
use tabard_core::import::{self, Paint};
use tabard_core::Rgb;

/// Gaps up to twice this wide (in the icon's 512 units) are filled.
const REACH: f64 = 15.0;

pub fn load(dir: &Path, row: &Row) -> Result<Charge, String> {
    let path = dir.join("gameicons").join(format!("{}.svg", row.file));
    let art = import::parse(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    let mut figure = BezPath::new();
    for p in art.pieces.iter().filter(|p| p.fill != Paint::Solid(Rgb::BLACK) && p.fill != Paint::None) {
        figure.extend(p.path.iter());
    }
    if figure.elements().is_empty() {
        return Err("no figure".into());
    }
    let mut shapes = vec![];
    let gaps = gaps(&figure);
    if !gaps.elements().is_empty() {
        shapes.push(Shape::new(gaps, "K"));
    }
    shapes.push(Shape { stroke: 1.6, ..Shape::new(figure, "M") });
    let (width, height) = normalise(&mut shapes);
    let folder = row.file.split('/').next().unwrap();
    let cc0 = matches!(folder, "viscious-speed" | "zeromancer");
    Ok(Charge {
        row: row.clone(),
        shapes,
        width,
        height,
        author: author(folder),
        source: "https://game-icons.net".into(),
        license: if cc0 { "CC0" } else { "CC BY 3.0" }.into(),
        commercial: true,
    })
}

fn author(folder: &str) -> String {
    let special = match folder {
        "darkzaitzev" => "DarkZaitzev",
        "heavenly-dog" => "HeavenlyDog",
        "priorblue" => "PriorBlue",
        "seregacthtuf" => "SeregaCthtuf",
        "guard13007" => "Guard13007",
        "lucasms" => "Lucas",
        _ => "",
    };
    if !special.is_empty() {
        return special.into();
    }
    folder.split('-').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ")
}

fn gaps(figure: &BezPath) -> BezPath {
    let closed = inset(&inset(figure, -REACH), REACH);
    let gaps = boolean(&closed, figure, BoolOp::Subtract);
    let mut out = BezPath::new();
    // Closing also leaves little webs in every notch of the outline; only real lines are kept.
    let solid: Vec<_> = flatten(&gaps, 0.2).into_iter().filter(|p| polygon(p).area().abs() > 1.1 * REACH * REACH).collect();
    for p in solid.into_iter().chain(eyes(figure)) {
        out.extend(polygon(&p));
    }
    if out.elements().is_empty() {
        return out;
    }
    // Reach under the figure so that no field colour shows along the seam.
    let mut grown = BezPath::new();
    for p in flatten(&inset(&out, -1.2), 0.2) {
        grown.extend(polygon(&simplify(&p, 0.35)));
    }
    grown
}

/// Small enclosed holes: eyes, nostrils, rivets.
fn eyes(figure: &BezPath) -> Vec<Vec<Point>> {
    let mut outer = BezPath::new();
    // After a union the outlines of holes wind the other way.
    let clean = boolean(figure, figure, BoolOp::Union);
    let polys = flatten(&clean, 0.2);
    let sign = polys.iter().map(|p| polygon(p).area()).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(1.0).signum();
    for p in polys.iter().filter(|p| polygon(p).area() * sign > 0.0) {
        outer.extend(polygon(p));
    }
    let holes = boolean(&outer, figure, BoolOp::Subtract);
    flatten(&holes, 0.2).into_iter().filter(|p| polygon(p).area().abs() < 1500.0).collect()
}

/// Douglas-Peucker on a closed polygon.
fn simplify(p: &[Point], tolerance: f64) -> Vec<Point> {
    let far = (0..p.len()).max_by(|&a, &b| p[0].distance(p[a]).total_cmp(&p[0].distance(p[b]))).unwrap_or(0);
    let mut out = vec![];
    let second: Vec<Point> = p[far..].iter().chain(&p[..1]).copied().collect();
    reduce(&p[..=far], tolerance, &mut out);
    reduce(&second, tolerance, &mut out);
    out
}

fn reduce(p: &[Point], tolerance: f64, out: &mut Vec<Point>) {
    if p.len() < 2 {
        return;
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let along = b - a;
    let dist = |q: Point| {
        let l = along.hypot();
        if l < 1e-9 { a.distance(q) } else { (along.cross(q - a) / l).abs() }
    };
    let (i, d) = (1..p.len() - 1).map(|i| (i, dist(p[i]))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0));
    if d > tolerance {
        reduce(&p[..=i], tolerance, out);
        reduce(&p[i..], tolerance, out);
    } else {
        out.push(a);
    }
}
