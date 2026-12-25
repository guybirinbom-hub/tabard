//! Field outlines: shields, flags, seals, badges.
//!
//! Symmetrical outlines are written once, as the path of their right half; the left is mirrored.
//! Artwork may use any coordinates: [`geom`] scales the result into the field's box.

mod flags;
mod seals;
mod shields;

use crate::geom::{Geom, UNIT};
use crate::model::Shape;
use crate::svg::parse_d;
use crate::util::Info;
use kurbo::{Affine, Arc, BezPath, Ellipse, PathEl, Point, Shape as _, Vec2};

/// One outline of the registry.
#[derive(Clone, Copy)]
struct Entry {
    info: Info,
    art: Art,
    /// Width / height that suits the shape, for shapes that honour [`Shape::ratio`].
    ratio: Option<f64>,
    /// Label of the [`Shape::param`] slider.
    param: Option<&'static str>,
}

#[derive(Clone, Copy)]
enum Art {
    /// Right half around the axis x = 0, from the top of the axis to its foot, and the y of the
    /// visual centre. `param` changes the length.
    Half(&'static str, f64),
    /// Complete outline and its visual centre. `param` changes the length.
    Whole(&'static str, (f64, f64)),
    /// Computed from width / height and `param`.
    Draw(fn(Size) -> Drawn),
}

/// What a [`Art::Draw`] function gets: the box to fill, with the shorter side [`UNIT`].
#[derive(Clone, Copy)]
struct Size {
    w: f64,
    h: f64,
    /// 0..1
    param: f64,
}

/// Outline and visual centre (`None` = centre of the box).
type Drawn = (BezPath, Option<Point>);

const fn half(id: &'static str, name: &'static str, d: &'static str, center_y: f64) -> Entry {
    Entry { info: Info::new(id, name, "Shields"), art: Art::Half(d, center_y), ratio: None, param: Some("Length") }
}

const fn whole(id: &'static str, name: &'static str, d: &'static str, center: (f64, f64)) -> Entry {
    Entry { info: Info::new(id, name, "Shields"), art: Art::Whole(d, center), ratio: None, param: Some("Length") }
}

const fn draw(
    id: &'static str,
    name: &'static str,
    group: &'static str,
    ratio: Option<f64>,
    param: Option<&'static str>,
    f: fn(Size) -> Drawn,
) -> Entry {
    Entry { info: Info::new(id, name, group), art: Art::Draw(f), ratio, param }
}

const TABLES: [&[Entry]; 3] = [shields::ENTRIES, flags::ENTRIES, seals::ENTRIES];
const COUNT: usize = TABLES[0].len() + TABLES[1].len() + TABLES[2].len();
const INFOS: [Info; COUNT] = {
    let mut out = [Info::new("", "", ""); COUNT];
    let (mut table, mut n) = (0, 0);
    while table < TABLES.len() {
        let mut i = 0;
        while i < TABLES[table].len() {
            out[n] = TABLES[table][i].info;
            i += 1;
            n += 1;
        }
        table += 1;
    }
    out
};

pub const ALL: &[Info] = &INFOS;

fn entry(kind: &str) -> &'static Entry {
    TABLES.iter().flat_map(|t| t.iter()).find(|e| e.info.id == kind).unwrap_or(&shields::ENTRIES[0])
}

/// Outline in user units with the shorter side of the box equal to [`UNIT`], top-left at (0, 0).
pub fn geom(shape: &Shape) -> Geom {
    let e = entry(&shape.kind);
    let param = if shape.param.is_finite() { shape.param.clamp(0.0, 1.0) } else { 0.5 };
    let length = Affine::scale_non_uniform(1.0, 1.25f64.powf(param * 2.0 - 1.0));
    let (path, center) = match e.art {
        Art::Half(d, y) => (length * mirrored(&parse_d(d)), Some(length * Point::new(0.0, y))),
        Art::Whole(d, c) => (length * parse_d(d), Some(length * Point::from(c))),
        Art::Draw(f) => {
            let r = ratio_of(e, shape.ratio);
            let (w, h) = if r >= 1.0 { (UNIT * r, UNIT) } else { (UNIT, UNIT / r) };
            f(Size { w, h, param })
        }
    };
    fit(path, center)
}

/// The proportion actually used: limited to what the shape can bear.
fn ratio_of(e: &Entry, asked: f64) -> f64 {
    match e.ratio {
        None => 1.0,
        Some(own) if !asked.is_finite() => own,
        Some(_) => asked.clamp(*limits(e).start(), *limits(e).end()),
    }
}

fn limits(e: &Entry) -> std::ops::RangeInclusive<f64> {
    // Vertical banners stay vertical.
    if e.info.group == "Banners" { 0.2..=1.0 } else { 0.2..=5.0 }
}

/// The proportions that a [`resizable`] shape can have.
pub fn ratios(kind: &str) -> std::ops::RangeInclusive<f64> {
    limits(entry(kind))
}

/// Whether [`Shape::ratio`] has an effect.
pub fn resizable(kind: &str) -> bool {
    entry(kind).ratio.is_some()
}

/// Width / height to start from when this kind is picked. For kinds that are not [`resizable`]
/// it is the proportion of the outline.
pub fn default_ratio(kind: &str) -> f64 {
    entry(kind).ratio.unwrap_or_else(|| {
        let r = geom(&Shape { kind: kind.into(), ..Default::default() }).rect;
        r.width() / r.height()
    })
}

/// What [`Shape::param`] controls, as a label for its slider; `None` when it does nothing.
pub fn has_param(kind: &str) -> Option<&'static str> {
    entry(kind).param
}

/// The values of [`Shape::param`] that make a difference at the usual proportions.
pub fn params(kind: &str) -> std::ops::RangeInclusive<f64> {
    match kind {
        "splittail" => 0.0..=0.725,
        "schwenkel" => 0.0..=0.888,
        "oriflamme" => 0.05..=0.893,
        "ribbon" => 0.0..=0.909,
        "gonfanon" => 0.0..=0.9,
        "gonfalon" => 0.275..=1.0,
        "guidon" => 0.05..=1.0,
        "tag" => 0.0..=0.76,
        _ => 0.0..=1.0,
    }
}

/// Scales uniformly so that the shorter side is [`UNIT`] and moves the box to the origin.
fn fit(mut path: BezPath, center: Option<Point>) -> Geom {
    if path.elements().last() != Some(&PathEl::ClosePath) {
        path.close_path();
    }
    let r = path.bounding_box();
    let k = UNIT / r.width().min(r.height()).max(1e-6);
    let a = Affine::scale(k) * Affine::translate(-r.origin().to_vec2());
    Geom::new(a * path, center.map(|c| a * c))
}

/// Completes a right half (one open subpath) with its mirror image about x = 0.
pub(crate) fn mirrored(right: &BezPath) -> BezPath {
    let left = (Affine::scale_non_uniform(-1.0, 1.0) * right.clone()).reverse_subpaths();
    let mut p = right.clone();
    p.extend(left.elements().iter().map(|e| match *e {
        PathEl::MoveTo(q) => PathEl::LineTo(q),
        e => e,
    }));
    p.close_path();
    p
}

/// Ellipse filling a box of the given size.
fn ellipse(w: f64, h: f64) -> Drawn {
    (Ellipse::new((w / 2.0, h / 2.0), (w / 2.0, h / 2.0), 0.0).to_path(0.05), None)
}

/// Polygon with every corner eased by a curve that starts `r` before it.
fn rounded(points: &[Point], r: f64) -> BezPath {
    let n = points.len();
    let mut p = BezPath::new();
    for i in 0..n {
        let (a, b, c) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
        let toward = |to: Point| b + (to - b).normalize() * r.min((to - b).hypot() / 2.0);
        let (from, to) = (toward(a), toward(c));
        if i == 0 { p.move_to(from) } else { p.line_to(from) }
        if r > 0.0 {
            p.curve_to(from.lerp(b, 0.6), to.lerp(b, 0.6), to);
        }
    }
    p.close_path();
    p
}

/// Continues `p` with a circular arc; angles in radians, clockwise on screen.
fn arc_to(p: &mut BezPath, c: Point, r: f64, from: f64, sweep: f64) {
    let start = c + Vec2::from_angle(from) * r;
    if p.elements().is_empty() { p.move_to(start) } else { p.line_to(start) }
    p.extend(Arc::new(c, (r, r), from, sweep, 0.0).append_iter(0.05));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::d;

    fn all_kinds(ratio: f64, param: f64) -> impl Iterator<Item = (&'static str, Geom)> {
        ALL.iter().map(move |i| (i.id, geom(&Shape { kind: i.id.into(), ratio, param })))
    }

    fn check(id: &str, g: &Geom) {
        assert!((g.rect.x0.abs() < 0.5) && (g.rect.y0.abs() < 0.5), "{id} starts at {:?}", g.rect);
        assert!((g.unit - UNIT).abs() < 0.5, "{id} has unit {}", g.unit);
        assert!(g.path.area().abs() > UNIT * UNIT * 0.2, "{id} has area {}", g.path.area());
        assert!(g.contains(g.center), "{id} does not contain its centre {:?}", g.center);
        assert_eq!(g.path.elements().last(), Some(&PathEl::ClosePath), "{id} is open");
        let text = d(&g.path);
        assert!(!text.contains("NaN") && !text.contains("inf"), "{id}");
    }

    #[test]
    fn outlines_are_sound() {
        for (id, g) in all_kinds(1.5, 0.5).chain(all_kinds(0.5, 0.5)) {
            check(id, &g);
        }
    }

    #[test]
    fn extreme_numbers_are_survived() {
        for v in [0.0, -3.0, 1.0, 1e9, 1e-9, f64::NAN, f64::INFINITY] {
            for (id, g) in all_kinds(v, v) {
                check(id, &g);
            }
        }
    }

    #[test]
    fn ids_are_unique_and_unknown_is_a_heater() {
        let ids: std::collections::HashSet<_> = ALL.iter().map(|i| i.id).collect();
        assert_eq!(ids.len(), ALL.len());
        let unknown = geom(&Shape { kind: "no such thing".into(), ..Default::default() });
        assert_eq!(unknown.path, geom(&Shape::default()).path);
    }

    #[test]
    fn ratio_is_honoured_exactly_where_promised() {
        for i in ALL {
            let at = |ratio| geom(&Shape { kind: i.id.into(), ratio, param: 0.5 }).rect;
            let (a, b) = (at(0.5), at(0.9));
            assert_eq!(resizable(i.id), (a.aspect_ratio_width() - b.aspect_ratio_width()).abs() > 0.05, "{}", i.id);
            assert!(default_ratio(i.id) > 0.15 && default_ratio(i.id) < 6.0, "{}", i.id);
        }
    }

    #[test]
    fn param_label_matches_effect() {
        for i in ALL {
            let at = |param| geom(&Shape { kind: i.id.into(), ratio: 1.5, param }).path;
            assert_eq!(has_param(i.id).is_some(), at(0.1) != at(0.9), "{}", i.id);
        }
    }
}
