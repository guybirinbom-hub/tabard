//! The library's text format; see `crates/core/src/charges/library.rs` for the reader.

use crate::Charge;
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _};

/// Longer side of every charge in the library.
pub const SIZE: f64 = 1000.0;

/// One outline. `fill` is a role: M main, S second, T third, K line colour, W white, N none, or
/// `#rrggbb`.
#[derive(Clone)]
pub struct Shape {
    pub path: BezPath,
    pub fill: String,
    pub opacity: f64,
    /// 0 = no stroke.
    pub stroke: f64,
    pub even_odd: bool,
}

impl Shape {
    pub fn new(path: BezPath, fill: &str) -> Shape {
        Shape { path, fill: fill.into(), opacity: 1.0, stroke: 0.0, even_odd: false }
    }
}

/// Moves and scales shapes into a box from the origin with longer side [`SIZE`]; returns its size.
pub fn normalise(shapes: &mut [Shape]) -> (f64, f64) {
    let b: Rect = shapes.iter().map(|s| s.path.bounding_box().inflate(s.stroke / 2.0, s.stroke / 2.0)).reduce(|a, b| a.union(b)).unwrap();
    let k = SIZE / b.width().max(b.height());
    let a = Affine::scale(k) * Affine::translate(-b.origin().to_vec2());
    for s in shapes {
        s.path = a * std::mem::take(&mut s.path);
        s.stroke *= k;
    }
    (b.width() * k, b.height() * k)
}

pub fn library(charges: &[Charge]) -> String {
    charges.iter().map(record).collect()
}

fn record(c: &Charge) -> String {
    let r = &c.row;
    let colors = 1 + ["S", "T"].iter().filter(|k| c.shapes.iter().any(|s| s.fill == **k)).count();
    let proper: Vec<String> = r.proper.iter().map(|p| format!("{p:06x}")).collect();
    let defaults: Vec<&str> = r.options.split(' ').filter(|o| o.contains('=')).collect();
    let fields = [
        &r.id, &r.name, &r.group, &r.tags, &r.blazon, &r.plural, &colors.to_string(), &proper.join(","),
        &c.author, &c.source, &c.license, &(c.commercial as u8).to_string(),
        &short(c.width), &short(c.height), &defaults.join(" "),
    ];
    assert!(fields.iter().all(|f| !f.contains(['\t', '\n', '@'])), "{}", r.id);
    let mut s = format!("@{}\n", fields.map(String::as_str).join("\t"));
    for p in &c.shapes {
        s.push_str(&p.fill);
        if p.opacity < 0.99 {
            s.push_str(&format!(" o{}", short(p.opacity)));
        }
        if p.stroke > 0.0 {
            s.push_str(&format!(" w{}", short(p.stroke)));
        }
        if p.even_odd {
            s.push_str(" e");
        }
        s.push('\t');
        s.push_str(&compact(&p.path));
        s.push('\n');
    }
    s
}

fn short(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Path data in relative coordinates with one decimal. Rounding never accumulates: every step is
/// the difference of two rounded absolute positions.
fn compact(p: &BezPath) -> String {
    let mut w = Writer { s: String::new(), last: ' ', cur: (0, 0) };
    let mut start = (0, 0);
    for el in p.elements() {
        match *el {
            PathEl::MoveTo(a) => {
                w.s.push('M');
                w.last = 'M';
                w.cur = (0, 0);
                w.points(&[a]);
                start = w.cur;
            }
            PathEl::LineTo(a) => {
                let q = tenths(a);
                if q != w.cur {
                    if q.1 == w.cur.1 {
                        w.op('h');
                        w.number(q.0 - w.cur.0);
                    } else if q.0 == w.cur.0 {
                        w.op('v');
                        w.number(q.1 - w.cur.1);
                    } else {
                        w.op('l');
                        w.pair(q);
                    }
                    w.cur = q;
                }
            }
            PathEl::QuadTo(a, b) => {
                w.op('q');
                w.points(&[a, b]);
            }
            PathEl::CurveTo(a, b, c) => {
                w.op('c');
                w.points(&[a, b, c]);
            }
            PathEl::ClosePath => {
                w.s.push('z');
                w.last = 'z';
                w.cur = start;
            }
        }
    }
    w.s
}

fn tenths(p: Point) -> (i64, i64) {
    ((p.x * 10.0).round() as i64, (p.y * 10.0).round() as i64)
}

struct Writer {
    s: String,
    last: char,
    cur: (i64, i64),
}

impl Writer {
    fn op(&mut self, c: char) {
        if self.last != c {
            self.s.push(c);
            self.last = c;
        }
    }

    /// All points are relative to the position before the command.
    fn points(&mut self, pts: &[Point]) {
        let q: Vec<_> = pts.iter().map(|p| tenths(*p)).collect();
        q.iter().for_each(|&p| self.pair(p));
        self.cur = q[q.len() - 1];
    }

    fn pair(&mut self, p: (i64, i64)) {
        self.number(p.0 - self.cur.0);
        self.number(p.1 - self.cur.1);
    }

    fn number(&mut self, tenths: i64) {
        let (n, neg) = (tenths.unsigned_abs(), tenths < 0);
        let mut t = String::new();
        if neg {
            t.push('-');
        } else if self.s.ends_with(|c: char| c.is_ascii_digit()) {
            t.push(' ');
        }
        t.push_str(&(n / 10).to_string());
        if n % 10 != 0 {
            t.push_str(&format!(".{}", n % 10));
        }
        self.s.push_str(&t);
    }
}
