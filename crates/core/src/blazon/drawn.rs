//! Tells what a drawing shows, so that a circle can be called a roundel.

use super::catalogue;
use super::words::key;
use crate::geom::Geom;
use crate::model::*;
use crate::render::figure_outline;
use kurbo::{PathEl, Point, Shape as _};

/// A band or a charge that looks like the drawing: what its name says, or else its outline.
pub fn known(d: &Drawing, name: &str, geom: &Geom) -> Option<LayerKind> {
    let outline = figure_outline(d, geom).0;
    let b = outline.bounding_box();
    if !b.is_finite() || b.width().max(b.height()) <= 0.0 {
        return None;
    }
    let charge = |id: &str, rotate: f64, points: Option<u32>| {
        let (fill, outline) = match &d.fill {
            Some(f) => (f.clone(), d.stroke.clone()),
            None => (d.stroke.ink.into(), Stroke::default()),
        };
        let r = geom.rect;
        let transform = Transform {
            x: (b.center().x - r.x0) / r.width(),
            y: (b.center().y - r.y0) / r.height(),
            size: b.width().max(b.height()) / geom.unit,
            rotate,
            ..Default::default()
        };
        let params = ChargeParams { points, ..Default::default() };
        Some(LayerKind::Charges(ChargeGroup { charge: id.into(), fill, outline, transform, params, ..Default::default() }))
    };
    let words = key(name);
    let words: Vec<&str> = words.split(' ').filter(|w| !w.is_empty()).collect();
    if let Some(hit) = catalogue::find(&words).filter(|h| h.len == words.len() && h.unused.is_empty()) {
        return charge(hit.id, 0.0, None);
    }

    let square = (b.width() / b.height() - 1.0).abs() < 0.03;
    if matches!(d.figure, Figure::Ellipse { .. }) {
        return if square { charge(if d.fill.is_some() { "roundel" } else { "annulet" }, 0.0, None) } else { None };
    }
    if d.fill.is_none() || matches!(d.figure, Figure::Path { smooth: true, .. }) {
        return None;
    }
    let mut v: Vec<Point> = vec![];
    for el in outline.elements() {
        match el {
            PathEl::MoveTo(p) if v.is_empty() => v.push(*p),
            PathEl::LineTo(p) => v.push(*p),
            PathEl::ClosePath => {}
            _ => return None,
        }
    }
    let near = |a: f64, b: f64| (a - b).abs() < geom.unit * 0.004;
    if v.len() > 1 && near(v[0].x, v[v.len() - 1].x) && near(v[0].y, v[v.len() - 1].y) {
        v.pop();
    }
    let on = |x: f64, y: f64| v.iter().any(|p| near(p.x, x) && near(p.y, y));
    let (c, r) = (b.center(), geom.rect);
    let tall = near(b.y0, r.y0) && near(b.y1, r.y1);
    let band = |kind: &str| Some(LayerKind::Ordinary(Ordinary { kind: kind.into(), fill: d.fill.clone()?, ..Default::default() }));
    match v.len() {
        3 if on(c.x, b.y0) && on(b.x0, b.y1) && on(b.x1, b.y1) => charge("triangle", 0.0, None),
        3 if on(c.x, b.y1) && on(b.x0, b.y0) && on(b.x1, b.y0) => charge("triangle", 180.0, None),
        3 if on(b.x1, c.y) && on(b.x0, b.y0) && on(b.x0, b.y1) => if tall && near(b.x0, r.x0) { band("hoist_triangle") } else { charge("triangle", 90.0, None) },
        3 if on(b.x0, c.y) && on(b.x1, b.y0) && on(b.x1, b.y1) => charge("triangle", 270.0, None),
        4 if on(b.x0, b.y0) && on(b.x1, b.y0) && on(b.x0, b.y1) && on(b.x1, b.y1) => match () {
            _ if tall && near(b.x0, r.x0) => band("hoist_band"),
            _ if tall && near(b.x1, r.x1) => band("fly_band"),
            _ if square => charge("delf", 0.0, None),
            _ => charge("billet", if b.width() > b.height() { 90.0 } else { 0.0 }, None),
        },
        4 if on(c.x, b.y0) && on(c.x, b.y1) && on(b.x0, c.y) && on(b.x1, c.y) => {
            if tall && near(b.x0, r.x0) { band("central_lozenge") } else { charge("lozenge", if b.width() > b.height() * 1.05 { 90.0 } else { 0.0 }, None) }
        }
        12 if square && [b.x0, b.x1].iter().all(|x| v.iter().filter(|p| near(p.x, *x)).count() == 2) && [b.y0, b.y1].iter().all(|y| v.iter().filter(|p| near(p.y, *y)).count() == 2) => {
            charge("cross_couped", 0.0, None)
        }
        n if n >= 6 => {
            // From the middle of a star, its corners are far and near by turns.
            let mid = (v.iter().fold(kurbo::Vec2::ZERO, |s, p| s + p.to_vec2()) / n as f64).to_point();
            let far: Vec<f64> = v.iter().map(|p| p.distance(mid)).collect();
            let (most, least) = (far.iter().copied().fold(0.0, f64::max), far.iter().copied().fold(f64::MAX, f64::min));
            if n >= 24 && least > most * 0.98 {
                return charge("roundel", 0.0, None);
            }
            let even = |odd: usize, r: f64| far.iter().skip(odd).step_by(2).all(|f| (f - r).abs() < most * 0.03);
            let first = usize::from(far[1] > far[0]);
            let up = |y: f64| v.iter().skip(first).step_by(2).any(|p| near(p.x, mid.x) && near(p.y, y));
            if n % 2 == 1 || n > 64 || least > most * 0.8 || !even(first, most) || !even(1 - first, least) || !(up(b.y0) || up(b.y1)) {
                return None;
            }
            let points = n as u32 / 2;
            charge("star", if up(b.y0) { 0.0 } else { 180.0 }, (points != 5).then_some(points))
        }
        _ => None,
    }
}
