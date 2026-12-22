//! Building SVG text.

use crate::color::Rgb;
use kurbo::{Affine, BezPath, PathEl, Point};
use std::fmt::Write;

/// Formats a number with at most 3 decimals and no trailing zeros.
pub fn num(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let mut s = format!("{v:.3}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" { "0".into() } else { s }
}

/// Path data for the `d` attribute.
pub fn d(p: &BezPath) -> String {
    let mut s = String::with_capacity(p.elements().len() * 16);
    let pt = |s: &mut String, p: Point| {
        let _ = write!(s, "{} {}", num(p.x), num(p.y));
    };
    for el in p.elements() {
        match *el {
            PathEl::MoveTo(a) => { s.push('M'); pt(&mut s, a); }
            PathEl::LineTo(a) => { s.push('L'); pt(&mut s, a); }
            PathEl::QuadTo(a, b) => { s.push('Q'); pt(&mut s, a); s.push(' '); pt(&mut s, b); }
            PathEl::CurveTo(a, b, c) => {
                s.push('C'); pt(&mut s, a); s.push(' '); pt(&mut s, b); s.push(' '); pt(&mut s, c);
            }
            PathEl::ClosePath => s.push('Z'),
        }
    }
    s
}

/// Parses path data; invalid data gives an empty path.
pub fn parse_d(d: &str) -> BezPath {
    BezPath::from_svg(d).unwrap_or_default()
}

/// Escapes text for element content or attribute values.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            // Control characters are not allowed in XML at all.
            c if (c as u32) < 32 && !matches!(c, '\n' | '\t' | '\r') => {}
            c => o.push(c),
        }
    }
    o
}

/// `matrix(…)` for the `transform` attribute.
pub fn matrix(a: Affine) -> String {
    let c = a.as_coeffs();
    // More decimals than `num`: small errors in scale factors are visible on large art.
    let f = |v: f64| {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    format!("matrix({} {} {} {} {} {})", f(c[0]), f(c[1]), f(c[2]), f(c[3]), f(c[4]), f(c[5]))
}

/// `<path>` with a fill paint (`"none"`, `"#rrggbb"`, `"url(#id)"`).
pub fn path(p: &BezPath, fill: &str) -> String {
    format!("<path d=\"{}\" fill=\"{fill}\"/>", d(p))
}

/// `<path>` with fill and stroke.
pub fn path_stroked(p: &BezPath, fill: &str, stroke: Rgb, width: f64) -> String {
    if width <= 0.0 {
        return path(p, fill);
    }
    format!(
        "<path d=\"{}\" fill=\"{fill}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
        d(p), stroke.css(), num(width)
    )
}
