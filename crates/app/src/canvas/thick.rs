//! Handles on the edges of a band that make it thicker or thinner.

use super::frame::Frame;
use crate::app::App;
use crate::several::coat_geom;
use tabard_core::kurbo::{BezPath, Point, Shape as _, Vec2};
use tabard_core::{ordinaries, Geom, LayerKind, Ordinary};

/// A place on a band's edge that moves outwards as the band grows. In the field's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    pub at: Point,
    pub dir: Vec2,
    /// How far it moves along `dir` per unit of the band's size.
    pub rate: f64,
}

/// The last answer, since it takes a few dozen outline tests.
#[derive(Default)]
pub struct Cache(Option<((u64, u64), Vec<Grip>)>);

/// Grips of the selected band, if it is one and may be changed.
pub fn grips(app: &mut App, frame: &Frame) -> Vec<Grip> {
    // The arms around the band shape its field as well, so any change of the design may move them.
    let version = app.studio.version();
    // Several things are only moved together.
    let Some(l) = app.studio.selected_layer().filter(|l| !l.locked && app.studio.selected_ids().len() == 1) else { return vec![] };
    let LayerKind::Ordinary(o) = &l.kind else { return vec![] };
    let key = (version, l.id);
    if let Some((_, g)) = app.canvas.grips.0.as_ref().filter(|(k, _)| *k == key) {
        return g.clone();
    }
    let geom = coat_geom(&app.studio.doc, &app.studio.path);
    let place = frame.from_geom(&geom);
    let found = find(o, &geom).into_iter().map(|g| Grip { at: place * g.at, rate: g.rate * place.as_coeffs()[0], ..g }).collect::<Vec<_>>();
    app.canvas.grips.0 = Some((key, found.clone()));
    found
}

fn body(o: &Ordinary, size: f64, g: &Geom) -> BezPath {
    let bare = Ordinary { size, cotises: 0, voided: false, line: Default::default(), edge: Default::default(), ..o.clone() };
    ordinaries::outline(&bare, g)
}

/// Shoots rays from the middle of the band and keeps the directions in which growing it moves the
/// edge most: one, and the opposite one if the band grows both ways.
fn find(o: &Ordinary, g: &Geom) -> Vec<Grip> {
    let (now, more) = (body(o, o.size, g), body(o, o.size * 1.06, g));
    let Some(start) = inner_point(&now, g) else { return vec![] };
    let step = g.unit / 400.0;
    let edge = |b: &BezPath, d: Vec2| (0..600).map(|i| f64::from(i) * step).find(|r| b.winding(start + d * *r) == 0);
    let mut found: Vec<Grip> = (0..8)
        .filter_map(|i| {
            let dir = Vec2::from_angle(f64::from(i) * std::f64::consts::FRAC_PI_4);
            let (a, b) = (edge(&now, dir)?, edge(&more, dir)?);
            let at = start + dir * a;
            let rate = (b - a) / (o.size * 0.06).max(1e-6);
            // Along a slanting edge a hair's breadth takes the ray a long way: no handle for that.
            let even = b - a <= 0.1 * o.size.max(1.0) * g.unit;
            (b - a >= step && even && g.path.winding(at) != 0).then_some(Grip { at, dir, rate })
        })
        .collect();
    // Straight across the band the edge is nearest, so growth there is the clearest to grab.
    found.sort_by(|a, b| (a.at - start).hypot().total_cmp(&(b.at - start).hypot()));
    let Some(first) = found.first().copied() else { return vec![] };
    let mut out = vec![first];
    out.extend(found.into_iter().find(|b| (b.dir + first.dir).hypot() < 1e-6));
    out
}

/// A point inside the band and the field, near the field's middle.
fn inner_point(b: &BezPath, g: &Geom) -> Option<Point> {
    let inside = |p: &Point| b.winding(*p) != 0 && g.path.winding(*p) != 0;
    let mut spots: Vec<Point> = (0..441).map(|i| {
        let (x, y) = (f64::from(i % 21) / 20.0, f64::from(i / 21) / 20.0);
        Point::new(g.rect.x0 + g.rect.width() * x, g.rect.y0 + g.rect.height() * y)
    }).filter(inside).collect();
    spots.sort_by(|a, b| a.distance(g.center).total_cmp(&b.distance(g.center)));
    let near = *spots.first()?;
    // Centre it between the two edges, across the thinner way.
    let reach = |d: Vec2| (0..400).map(|i| f64::from(i) * g.unit / 400.0).take_while(|r| inside(&(near + d * *r))).last().unwrap_or(0.0);
    let ways = [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)].map(|d| (reach(d), reach(-d), d));
    let (a, b, d) = ways.into_iter().min_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)))?;
    Some(near + d * ((a - b) / 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::{shapes, Shape};

    #[test]
    fn most_bands_can_be_pulled_wider() {
        let g = shapes::geom(&Shape::of("heater"));
        for kind in ["fess", "pale", "bend", "chief", "chevron", "cross", "saltire", "bordure", "base"] {
            let o = Ordinary { kind: kind.into(), ..Default::default() };
            let grips = find(&o, &g);
            assert!(!grips.is_empty(), "{kind}");
            assert!(grips.iter().all(|g| g.rate > 1.0), "{kind}");
        }
    }

    #[test]
    fn a_fess_has_one_on_either_side() {
        let g = shapes::geom(&Shape::of("flag"));
        let grips = find(&Ordinary { kind: "fess".into(), ..Default::default() }, &g);
        assert_eq!(grips.len(), 2);
        assert!((grips[0].dir.y + grips[1].dir.y).abs() < 1e-9);
    }
}
