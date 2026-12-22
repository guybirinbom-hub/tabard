//! Light laid over the field.

use super::fx::{Fx, In};
use super::sane;
use crate::color::Rgb;
use crate::geom::{inset, Geom};
use crate::render::Ctx;
use crate::svg::{d, num};
use crate::util::{Info, Rng};
use kurbo::{BezPath, Point, Rect};

type Draw = fn(&mut Ctx, &Geom, f64) -> String;

const TABLE: &[(Info, Draw)] = &[
    (Info::new("none", "None", "Shading"), |_, _, _| String::new()),
    (Info::new("fall", "Soft fall of light", "Light"), |c, g, a| fall(c, g, 0.5 * a, 0.95 * a)),
    (Info::new("sheen", "Diagonal sheen", "Light"), diagonal),
    (Info::new("sidelight", "Side light", "Light"), sidelight),
    (Info::new("spotlight", "Spotlight", "Light"), spotlight),
    (Info::new("candle", "Candlelight", "Light"), candle),
    (Info::new("window", "Window light", "Light"), window),
    (Info::new("sunburst", "Sunburst", "Light"), sunburst),
    (Info::new("curved", "Convex", "Form"), curved),
    (Info::new("concave", "Concave", "Form"), concave),
    (Info::new("bevel", "Bevelled edge", "Form"), bevel),
    (Info::new("ridge", "Central ridge", "Form"), ridge),
    (Info::new("gloss", "Gloss", "Form"), gloss),
    (Info::new("metallic", "Metallic", "Form"), metallic),
    (Info::new("cloth", "Cloth folds", "Fabric"), |c, g, a| folds(c, g, 1.7 * a)),
    (Info::new("ripple", "Rippling flag", "Fabric"), ripple),
    (Info::new("creases", "Fold creases", "Fabric"), creases),
    (Info::new("vignette", "Vignette", "Edges"), vignette),
    (Info::new("inner_shadow", "Inner shadow", "Edges"), |c, g, a| inner_shadow(c, g, 40.0, 22.0, 1.1 * a)),
    (Info::new("inner_glow", "Inner glow", "Edges"), inner_glow),
];

pub const ALL: &[Info] = &{
    let mut out = [TABLE[0].0; TABLE.len()];
    let mut i = 0;
    while i < TABLE.len() {
        out[i] = TABLE[i].0;
        i += 1;
    }
    out
};

pub fn overlay(ctx: &mut Ctx, geom: &Geom, id: &str, amount: f64) -> String {
    TABLE.iter().find(|t| t.0.id == id).map_or(String::new(), |t| (t.1)(ctx, geom, amount))
}

const WARM: Rgb = Rgb::hex(0xfff3da);
const DARK: Rgb = Rgb::hex(0x120806);

/// Gradient stop: offset, colour, opacity.
type Stop = (f64, Rgb, f64);

/// Brightens and darkens like light on a dyed surface, without greying the colour.
pub const SOFT_LIGHT: &str = "style=\"mix-blend-mode:soft-light\"";

pub fn stops(list: &[Stop]) -> String {
    list.iter()
        .map(|(o, c, a)| {
            format!("<stop offset=\"{}\" stop-color=\"{c}\" stop-opacity=\"{}\"/>", num(*o), num(a.clamp(0.0, 1.0)))
        })
        .collect()
}

/// Lays markup over the field as light: strong on the colour, only faintly as a white veil.
pub fn as_light(markup: &str) -> String {
    format!("<g {SOFT_LIGHT}>{markup}</g><g opacity=\".28\">{markup}</g>")
}

/// Rectangle over the whole field with the given paint.
pub fn cover(geom: &Geom, paint: &str) -> String {
    let r = geom.rect;
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{paint}\"/>",
        num(r.x0), num(r.y0), num(r.width()), num(r.height())
    )
}

/// Linear gradient over the field between two points given as fractions of its box.
pub fn linear(ctx: &mut Ctx, geom: &Geom, from: (f64, f64), to: (f64, f64), list: &[Stop]) -> String {
    let (a, b) = (geom.at(from.0, from.1), geom.at(to.0, to.1));
    let body = stops(list);
    let id = ctx.def(&format!("lin:{a:?}:{b:?}:{body}"), |id| {
        format!(
            "<linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">{body}</linearGradient>",
            num(a.x), num(a.y), num(b.x), num(b.y)
        )
    });
    cover(geom, &format!("url(#{id})"))
}

/// Radial gradient in fractions of the field's box, so it follows the field's proportions.
pub fn radial(ctx: &mut Ctx, geom: &Geom, at: (f64, f64), r: f64, list: &[Stop]) -> String {
    let body = stops(list);
    let id = ctx.def(&format!("rad:{at:?}:{r}:{body}"), |id| {
        format!("<radialGradient id=\"{id}\" cx=\"{}\" cy=\"{}\" r=\"{}\">{body}</radialGradient>", num(at.0), num(at.1), num(r))
    });
    cover(geom, &format!("url(#{id})"))
}

/// Blur filter of `by` thousandths, for soft strokes and folds inside the field.
pub fn soft(ctx: &mut Ctx, geom: &Geom, by: f64) -> String {
    let u = geom.unit / 1000.0;
    let area = geom.rect.inflate(60.0 * u, 60.0 * u);
    ctx.def(&format!("soft:{by}"), |id| {
        let mut fx = Fx::new(u, 0);
        fx.blur(In::Source, by);
        fx.finish(id, area)
    })
}

/// Blurred line along the outline. The coat's clip keeps the inner half.
pub fn edge(ctx: &mut Ctx, geom: &Geom, c: Rgb, width: f64, blur: f64, opacity: f64, shift: (f64, f64)) -> String {
    let u = geom.unit / 1000.0;
    let f = soft(ctx, geom, blur);
    format!(
        "<g filter=\"url(#{f})\"><path d=\"{}\" transform=\"translate({} {})\" fill=\"none\" stroke=\"{c}\" \
         stroke-opacity=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/></g>",
        d(&geom.path), num(shift.0 * u), num(shift.1 * u), num(opacity.clamp(0.0, 1.0)), num(width * 2.0 * u)
    )
}

/// Warm light from the upper left falling off to the lower right.
pub fn fall(ctx: &mut Ctx, geom: &Geom, light: f64, dark: f64) -> String {
    let glow = radial(ctx, geom, (0.32, 0.16), 0.75, &[(0.0, WARM, 2.6 * light), (0.35, WARM, 1.3 * light), (1.0, WARM, 0.0)]);
    let shade = radial(ctx, geom, (0.32, 0.16), 1.02, &[
        (0.0, WARM, 0.2 * light),
        (0.4, DARK, 0.0),
        (0.72, DARK, dark * 0.28),
        (1.0, DARK, dark),
    ]);
    format!("<g {SOFT_LIGHT}>{glow}</g>{shade}")
}

/// Shadow cast on the field by the rim around it.
pub fn inner_shadow(ctx: &mut Ctx, geom: &Geom, width: f64, blur: f64, opacity: f64) -> String {
    edge(ctx, geom, DARK, width, blur, opacity, (3.0, 5.0))
}

pub fn inner_glow(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    edge(ctx, geom, WARM, 30.0, 24.0, 1.1 * a, (0.0, 0.0)) + &edge(ctx, geom, Rgb::WHITE, 7.0, 6.0, 0.8 * a, (0.0, 0.0))
}

pub fn diagonal(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let wash = as_light(&linear(ctx, geom, (0.1, 0.0), (0.8, 1.0), &[
        (0.0, Rgb::WHITE, 1.3 * a),
        (0.34, Rgb::WHITE, 0.5 * a),
        (0.52, Rgb::WHITE, 0.0),
        (0.53, Rgb::BLACK, 0.0),
        (1.0, Rgb::BLACK, 0.95 * a),
    ]));
    wash + &edge(ctx, geom, Rgb::WHITE, 5.0, 2.0, 0.6 * a, (4.0, 5.0))
}

fn sidelight(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    linear(ctx, geom, (0.0, 0.42), (1.0, 0.58), &[
        (0.0, WARM, 0.55 * a),
        (0.3, WARM, 0.14 * a),
        (0.45, WARM, 0.0),
        (0.46, DARK, 0.0),
        (0.75, DARK, 0.36 * a),
        (1.0, DARK, 0.8 * a),
    ])
}

pub fn spotlight(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    radial(ctx, geom, (0.5, 0.4), 0.72, &[
        (0.0, WARM, 0.5 * a),
        (0.3, WARM, 0.2 * a),
        (0.5, WARM, 0.0),
        (0.51, DARK, 0.0),
        (0.75, DARK, 0.55 * a),
        (1.0, DARK, 1.0 * a),
    ])
}

fn candle(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let (gold, ember) = (Rgb::hex(0xffc25a), Rgb::hex(0x2a0c04));
    radial(ctx, geom, (0.5, 0.96), 1.0, &[
        (0.0, gold, 0.62 * a),
        (0.28, gold, 0.3 * a),
        (0.55, gold, 0.04 * a),
        (0.56, ember, 0.04 * a),
        (0.8, ember, 0.5 * a),
        (1.0, ember, 0.95 * a),
    ])
}

/// Sun through a mullioned window, thrown across the field at an angle.
fn window(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let (o, u) = (geom.at(0.5, 0.42), geom.unit / 1000.0);
    let mut panes = BezPath::new();
    let place = |x: f64, y: f64| Point::new(o.x + (x + 0.24 * y) * u, o.y + (0.34 * x + y) * u);
    for i in 0..2 {
        for j in 0..3 {
            let (x0, y0) = (-300.0 + 310.0 * i as f64, -430.0 + 290.0 * j as f64);
            let (x1, y1) = (x0 + 285.0, y0 + 265.0);
            // The top panes are lancets.
            panes.move_to(place(x0, y1));
            panes.line_to(place(x0, y0 + if j == 0 { 120.0 } else { 0.0 }));
            if j == 0 {
                panes.quad_to(place(x0 + 20.0, y0 + 20.0), place((x0 + x1) / 2.0, y0 - 40.0));
                panes.quad_to(place(x1 - 20.0, y0 + 20.0), place(x1, y0 + 120.0));
            } else {
                panes.line_to(place(x1, y0));
            }
            panes.line_to(place(x1, y1));
            panes.close_path();
        }
    }
    let f = soft(ctx, geom, 7.0);
    let shade = cover(geom, &DARK.css()).replace("/>", &format!(" fill-opacity=\"{}\"/>", num(0.4 * a)));
    shade + &as_light(&format!(
        "<g filter=\"url(#{f})\"><path d=\"{}\" fill=\"#ffe9b8\" fill-opacity=\"{}\"/></g>",
        d(&panes), num((1.5 * a).min(1.0))
    ))
}

fn sunburst(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let c = geom.center;
    let r = geom.rect.width().hypot(geom.rect.height());
    let mut rays = BezPath::new();
    const N: usize = 32;
    for i in 0..N {
        let t = std::f64::consts::TAU * i as f64 / N as f64;
        let half = if i % 2 == 0 { 0.055 } else { 0.03 };
        rays.move_to(c);
        rays.line_to(c + r * kurbo::Vec2::from_angle(t - half));
        rays.line_to(c + r * kurbo::Vec2::from_angle(t + half));
        rays.close_path();
    }
    let body = stops(&[(0.0, WARM, 1.2 * a), (0.5, WARM, 0.9 * a), (1.0, WARM, 0.4 * a)]);
    let id = ctx.def(&format!("rays:{body}"), |id| {
        format!(
            "<radialGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" cx=\"{}\" cy=\"{}\" r=\"{}\">{body}</radialGradient>",
            num(c.x), num(c.y), num(r * 0.55)
        )
    });
    let f = soft(ctx, geom, 2.0);
    let glow = radial(ctx, geom, (0.5, 0.45), 0.5, &[(0.0, WARM, 0.5 * a), (1.0, WARM, 0.0)]);
    let rays = format!("<g filter=\"url(#{f})\"><path d=\"{}\" fill=\"url(#{id})\"/></g>{glow}", d(&rays));
    as_light(&rays) + &vignette(ctx, geom, 0.5 * a)
}

pub fn curved(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let body = radial(ctx, geom, (0.36, 0.28), 0.86, &[
        (0.0, Rgb::WHITE, 0.62 * a),
        (0.14, Rgb::WHITE, 0.4 * a),
        (0.44, Rgb::WHITE, 0.0),
        (0.45, DARK, 0.0),
        (0.8, DARK, 0.42 * a),
        (1.0, DARK, 0.85 * a),
    ]);
    body + &edge(ctx, geom, DARK, 50.0, 34.0, 0.8 * a, (0.0, 0.0))
        + &edge(ctx, geom, WARM, 5.0, 5.0, 0.55 * a, (-7.0, -8.0))
}

fn concave(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let body = linear(ctx, geom, (0.15, 0.0), (0.75, 1.0), &[
        (0.0, DARK, 0.75 * a),
        (0.45, DARK, 0.08 * a),
        (0.55, WARM, 0.0),
        (1.0, WARM, 0.55 * a),
    ]);
    body + &edge(ctx, geom, DARK, 34.0, 20.0, 0.9 * a, (16.0, 20.0)) + &edge(ctx, geom, WARM, 5.0, 3.0, 0.7 * a, (-5.0, -6.0))
}

/// Turns the slopes of a shape into light and dark, transparent where it is flat.
pub fn slopes(fx: &mut Fx, height: In, depth: f64, by: f64) -> In {
    const EL: f64 = 42.0;
    let flat = EL.to_radians().sin();
    let lit = fx.diffuse(height, depth, EL, Rgb::WHITE);
    let dark = fx.stain(lit, DARK, [-2.2 * by, 0.0, 0.0, 0.0, 2.2 * by * flat]);
    let light = fx.stain(lit, WARM, [3.0 * by, 0.0, 0.0, 0.0, -3.0 * by * flat]);
    fx.merge(&[dark, light])
}

fn bevel(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    if ctx.opts.draft {
        return edge(ctx, geom, DARK, 18.0, 6.0, 0.5 * a, (-6.0, -6.0));
    }
    let u = geom.unit / 1000.0;
    let area = geom.rect.inflate(60.0 * u, 60.0 * u);
    let f = ctx.def("bevel", |id| {
        let mut fx = Fx::new(u, 0);
        let h = fx.blur(In::Alpha, 7.0);
        slopes(&mut fx, h, 7.0, 0.85 * a);
        fx.finish(id, area)
    });
    // A plateau set in from the edge: its slope is the bevel.
    format!("<g filter=\"url(#{f})\"><path d=\"{}\"/></g>", d(&inset(&geom.path, 30.0 * u)))
        + &edge(ctx, geom, DARK, 4.0, 2.0, 0.7 * a, (0.0, 0.0))
}

/// Keel down the middle, as on jousting shields.
fn ridge(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let m = (geom.center.x - geom.rect.x0) / geom.rect.width().max(1e-6);
    linear(ctx, geom, (0.0, 0.5), (1.0, 0.5), &[
        (0.0, DARK, 0.35 * a),
        (0.18, WARM, 0.0),
        (m - 0.03, WARM, 0.42 * a),
        (m - 0.001, WARM, 0.75 * a),
        (m + 0.001, DARK, 0.75 * a),
        (m + 0.05, DARK, 0.46 * a),
        (0.86, DARK, 0.18 * a),
        (1.0, DARK, 0.55 * a),
    ])
}

pub fn gloss(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let u = geom.unit / 1000.0;
    let r = geom.rect;
    let (w, h) = (r.width(), r.height());
    // The reflection ends in a long curve and keeps clear of the edge.
    let mut lens = BezPath::new();
    lens.move_to((r.x0 - w * 0.1, r.y0 - h * 0.1));
    lens.line_to((r.x1 + w * 0.1, r.y0 - h * 0.1));
    lens.line_to((r.x1 + w * 0.1, r.y0 + h * 0.26));
    lens.curve_to((r.x0 + w * 0.72, r.y0 + h * 0.3), (r.x0 + w * 0.34, r.y0 + h * 0.42), (r.x0 - w * 0.1, r.y0 + h * 0.72));
    lens.close_path();
    let lens = crate::geom::boolean(&lens, &inset(&geom.path, 20.0 * u), crate::geom::BoolOp::Intersect);
    let body = stops(&[(0.0, Rgb::WHITE, 1.5 * a), (1.0, Rgb::WHITE, 0.25 * a)]);
    let id = ctx.def(&format!("gloss:{body}"), |id| {
        format!("<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\".25\" y2=\"1\">{body}</linearGradient>")
    });
    let f = soft(ctx, geom, 1.2);
    let dim = linear(ctx, geom, (0.5, 0.4), (0.5, 1.0), &[(0.0, DARK, 0.0), (0.75, DARK, 0.35 * a), (1.0, WARM, 0.3 * a)]);
    dim + &as_light(&format!("<g filter=\"url(#{f})\"><path d=\"{}\" fill=\"url(#{id})\"/></g>", d(&lens)))
        + &edge(ctx, geom, DARK, 8.0, 6.0, 0.6 * a, (0.0, 0.0))
}

pub fn metallic(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let (w, k) = (Rgb::WHITE, Rgb::hex(0x0a0a10));
    as_light(&linear(ctx, geom, (0.0, 0.05), (1.0, 0.95), &[
        (0.0, k, 0.9 * a),
        (0.13, w, 0.3 * a),
        (0.2, w, 1.5 * a),
        (0.27, w, 0.3 * a),
        (0.4, k, 1.1 * a),
        (0.52, w, 0.1 * a),
        (0.6, w, 1.3 * a),
        (0.66, w, 0.2 * a),
        (0.82, k, 1.2 * a),
        (0.93, w, 0.6 * a),
        (1.0, k, 0.8 * a),
    ]))
}

/// Long soft folds of flying cloth, leaning towards the fly and deepening on the way.
pub fn folds(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let r = geom.rect;
    let (u, w, h) = (geom.unit / 1000.0, r.width(), r.height());
    let mut rng = Rng::new(ctx.doc.style.seed as u64 ^ 0x0f01d);
    let n = ((w / (430.0 * u)).round() as usize).clamp(2, 8);
    let (mut dark, mut light, mut crest) = (BezPath::new(), BezPath::new(), BezPath::new());
    for i in 0..n {
        let f = (i as f64 + 0.6 + rng.range(-0.2, 0.2)) / n as f64;
        let x = r.x0 + w * f;
        let lean = (0.12 + 0.3 * f + rng.range(-0.06, 0.06)) * h.min(w);
        let bow = rng.range(0.05, 0.13) * h.min(w);
        let width = (95.0 + 60.0 * f + rng.range(0.0, 50.0)) * u;
        fold(&mut dark, r, x, lean, bow, width);
        fold(&mut light, r, x - width * 1.15, lean, bow, width * 0.9);
        fold(&mut crest, r, x - width * 0.62, lean, bow, width * 0.16);
    }
    let (wide, near) = (soft(ctx, geom, 34.0), soft(ctx, geom, 11.0));
    let dim = linear(ctx, geom, (0.0, 0.2), (1.0, 0.8), &[
        (0.0, WARM, 0.1 * a),
        (0.35, WARM, 0.0),
        (0.36, DARK, 0.0),
        (1.0, DARK, 0.26 * a),
    ]);
    let shape = |p: &BezPath, c: &str, o: f64| format!("<path d=\"{}\" fill=\"{c}\" fill-opacity=\"{}\"/>", d(p), num(o.min(1.0)));
    format!(
        "{dim}<g {SOFT_LIGHT} filter=\"url(#{wide})\">{}{}</g><g {SOFT_LIGHT} filter=\"url(#{near})\">{}</g>\
         <g filter=\"url(#{wide})\">{}{}</g>",
        shape(&dark, "#000", 0.5 * a),
        shape(&light, "#fff", 0.7 * a),
        shape(&crest, "#fff", 0.6 * a),
        shape(&dark, "#0b0710", 0.3 * a),
        shape(&light, "#fff6e4", 0.05 * a),
    )
}

/// One fold: a tapering, slightly S-shaped sliver from top to bottom.
fn fold(p: &mut BezPath, r: Rect, x: f64, lean: f64, bow: f64, width: f64) {
    let (y0, y1) = (r.y0 - r.height() * 0.06, r.y1 + r.height() * 0.06);
    let h = y1 - y0;
    let (top, foot) = (x + lean * 0.5, x - lean * 0.5);
    p.move_to((top - width * 0.1, y0));
    p.curve_to((top + bow - width * 0.3, y0 + h * 0.33), (foot - bow - width * 0.5, y0 + h * 0.66), (foot - width * 0.55, y1));
    p.line_to((foot + width * 0.55, y1));
    p.curve_to((foot - bow + width * 0.45, y0 + h * 0.66), (top + bow + width * 0.3, y0 + h * 0.33), (top + width * 0.1, y0));
    p.close_path();
}

/// Regular waves of a flag streaming in the wind.
fn ripple(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let (w, k) = (Rgb::hex(0xfffaf0), Rgb::hex(0x0b0710));
    let waves = (geom.rect.width() / geom.unit * 2.2).clamp(2.0, 8.0);
    let mut list = vec![];
    for i in 0..=56 {
        let t = i as f64 / 56.0;
        // Crests sharpen towards the fly.
        let s = (std::f64::consts::TAU * waves * t.powf(0.9) + 0.6).sin();
        let s = s.signum() * s.abs().powf(1.25) * (0.35 + 0.65 * t);
        list.push(if s > 0.0 { (t, w, 1.3 * a * s) } else { (t, k, -1.4 * a * s) });
    }
    as_light(&linear(ctx, geom, (0.0, 0.36), (1.0, 0.64), &list))
}

/// The grid of creases a folded sheet keeps.
fn creases(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    let r = geom.rect;
    let across = (r.width() / geom.unit * 3.0).round().clamp(2.0, 9.0) as usize;
    let down = (r.height() / geom.unit * 3.0).round().clamp(2.0, 9.0) as usize;
    let mut out = String::new();
    for (n, vertical) in [(across, true), (down, false)] {
        let mut list = vec![];
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
            // Each panel tilts the other way, and the crease itself catches light.
            let (from, to) = if i % 2 == 0 { ((Rgb::WHITE, 0.2), (DARK, 0.24)) } else { ((DARK, 0.03), (Rgb::WHITE, 0.03)) };
            list.push((t0 + 0.001, from.0, from.1 * a));
            list.push(((t0 + t1) / 2.0, from.0, 0.0));
            list.push(((t0 + t1) / 2.0 + 0.001, to.0, 0.0));
            list.push((t1 - 0.007, to.0, to.1 * a));
            if i + 1 < n {
                list.push((t1 - 0.004, DARK, 0.62 * a));
                list.push((t1, Rgb::WHITE, 0.62 * a));
            }
        }
        let to = if vertical { (1.0, 0.0) } else { (0.0, 1.0) };
        out.push_str(&linear(ctx, geom, (0.0, 0.0), to, &list));
    }
    out
}

pub fn vignette(ctx: &mut Ctx, geom: &Geom, a: f64) -> String {
    radial(ctx, geom, (0.5, 0.46), 0.74, &[(0.0, DARK, 0.0), (0.5, DARK, 0.04 * a), (0.8, DARK, 0.5 * a), (1.0, DARK, 0.95 * a)])
        + &edge(ctx, geom, DARK, 30.0, 40.0, 0.6 * a, (0.0, 0.0))
}

/// Two rows of stitches along a seam, on this region's side of it.
pub fn stitched_seam(path: &BezPath, e: &super::Env) -> String {
    let u = sane(e.u, 1e-6, 1e6, 1.0);
    let line = |by: f64| d(&inset(path, by * u));
    let shade = format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"#0b0710\" stroke-opacity=\".2\" stroke-width=\"{}\"/>",
        d(path), num(13.0 * u)
    );
    shade + &stitches(&line(8.5), u, 1.0)
}

/// Thread along path data: a light dash on a dark hole.
pub fn stitches(data: &str, u: f64, by: f64) -> String {
    let (dash, gap) = (num(8.0 * u), num(4.4 * u));
    format!(
        "<g fill=\"none\" stroke-dasharray=\"{dash} {gap}\" stroke-linecap=\"round\">\
         <path d=\"{data}\" transform=\"translate({0} {0})\" stroke=\"#0b0710\" stroke-opacity=\"{1}\" stroke-width=\"{2}\"/>\
         <path d=\"{data}\" stroke=\"#fff8e8\" stroke-opacity=\"{3}\" stroke-width=\"{4}\"/></g>",
        num(1.1 * u), num(0.42 * by), num(2.4 * u), num(0.5 * by), num(1.7 * u)
    )
}
