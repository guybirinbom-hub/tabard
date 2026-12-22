//! Building SVG text.

use crate::color::Rgb;
use kurbo::{Affine, BezPath, PathEl, Point};
use std::fmt::Write;

/// Formats a number with at most 3 decimals and no trailing zeros.
pub fn num(v: f64) -> String {
    let mut s = String::with_capacity(8);
    push_num(&mut s, v);
    s
}

/// Adds what [`num`] gives.
pub fn push_num(s: &mut String, v: f64) {
    push_fixed(s, v, 3);
}

/// Adds a number with at most `places` decimals, up to 6, and no trailing zeros.
fn push_fixed(s: &mut String, v: f64, places: usize) {
    if !v.is_finite() {
        return s.push('0');
    }
    let scale = [1.0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6][places];
    let scaled = v.abs() * scale;
    let whole = scaled.floor();
    let rest = scaled - whole;
    // The product is rounded, so numbers close to the middle between two results take the exact way.
    if scaled > 1e12 || (rest - 0.5).abs() < 1e-3 {
        return exact(s, v, places);
    }
    let mut n = whole as u64 + (rest > 0.5) as u64;
    if n == 0 {
        return s.push('0');
    }
    if v < 0.0 {
        s.push('-');
    }
    // Digits from the back.
    let mut out = [0u8; 24];
    let mut at = out.len();
    let (mut left, mut any) = (places, false);
    while left > 0 {
        let digit = (n % 10) as u8;
        n /= 10;
        left -= 1;
        if digit != 0 || any {
            any = true;
            at -= 1;
            out[at] = b'0' + digit;
        }
    }
    if any {
        at -= 1;
        out[at] = b'.';
    }
    loop {
        at -= 1;
        out[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    s.extend(out[at..].iter().map(|b| *b as char));
}

fn exact(s: &mut String, v: f64, places: usize) {
    let from = s.len();
    let _ = write!(s, "{v:.places$}");
    if places > 0 {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if &s[from..] == "-0" {
        s.truncate(from);
        s.push('0');
    }
}

/// Path data for the `d` attribute.
pub fn d(p: &BezPath) -> String {
    let mut s = String::with_capacity(p.elements().len() * 24);
    let pt = |s: &mut String, p: Point| {
        push_num(s, p.x);
        s.push(' ');
        push_num(s, p.y);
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
    let mut s = String::from("matrix(");
    for (i, v) in c.into_iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        // More decimals than `num`: small errors in scale factors are visible on large art.
        push_fixed(&mut s, v, 6);
    }
    s + ")"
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

/// Cuts markup into its outermost elements. Markup that is not well formed stays whole.
pub fn elements(markup: &str) -> Vec<&str> {
    let bytes = markup.as_bytes();
    let (mut out, mut depth, mut from, mut at) = (vec![], 0usize, 0, 0);
    while let Some(open) = markup[at..].find('<').map(|i| at + i) {
        let Some(close) = markup[open..].find('>').map(|i| open + i) else { return vec![markup] };
        at = close + 1;
        if bytes[open + 1] == b'/' {
            if depth == 0 {
                return vec![markup];
            }
            depth -= 1;
        } else if bytes[close - 1] != b'/' {
            depth += 1;
        }
        if depth == 0 {
            out.push(&markup[from..at]);
            from = at;
        }
    }
    if depth != 0 || !markup[from..].trim().is_empty() {
        return vec![markup];
    }
    out
}

/// Ids that markup refers to, in order and possibly several times.
pub fn references(markup: &str) -> impl Iterator<Item = &str> {
    markup.match_indices('#').filter_map(|(i, _)| {
        let (before, after) = (&markup[..i], &markup[i + 1..]);
        let end = if before.ends_with("url(") { ')' } else if before.ends_with("href=\"") { '"' } else { return None };
        after.split_once(end).map(|(id, _)| id)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_as_ever() {
        let plain = |v: f64, places: usize| {
            let s = format!("{v:.places$}");
            let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
            if s == "-0" { "0".into() } else { s }
        };
        let mut rng = crate::Rng::new(3);
        let check = |v: f64| {
            assert_eq!(num(v), plain(v, 3), "{v:?}");
            let mut s = String::new();
            push_fixed(&mut s, v, 6);
            assert_eq!(s, plain(v, 6), "{v:?}");
        };
        for v in [0.0, -0.0, 0.0005, 0.0015, 0.0025, -0.0004, -0.0005, 0.0625, 1.0625, 2.0005, 999.9995, 1e9, 1e15, 1e300, -1e-300, 1234567.8915, 0.1 + 0.2, 100.0, 1e-7] {
            check(v);
            check(-v);
        }
        for i in 0..400_000 {
            let size = 10f64.powi(i % 13 - 4);
            check(rng.range(-size, size));
            // Halves of the last digit, where rounding is decided.
            check((rng.range(-1e6, 1e6)).round() / 2000.0);
        }
        assert_eq!(num(f64::NAN), "0");
        assert_eq!(num(f64::INFINITY), "0");
    }

    #[test]
    fn markup_comes_apart() {
        let s = "<g a=\"1\"><path/><g><path/></g></g><path d=\"M0 0\"/><g></g>";
        assert_eq!(elements(s), ["<g a=\"1\"><path/><g><path/></g></g>", "<path d=\"M0 0\"/>", "<g></g>"]);
        assert_eq!(elements("<g><path/>"), ["<g><path/>"]);
        assert_eq!(elements("</g><path/>"), ["</g><path/>"]);
        assert!(elements("").is_empty());
        let r: Vec<_> = references("<use xlink:href=\"#a\"/><path fill=\"#123456\" filter=\"url(#b)\"/>").collect();
        assert_eq!(r, ["a", "b"]);
    }
}
