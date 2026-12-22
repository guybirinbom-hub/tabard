//! The packed collection of drawn charges, built by `tools/import_art`.
//!
//! The asset is deflated text. Each charge starts with a line `@id⇥name⇥group⇥tags⇥blazon⇥plural⇥
//! colours⇥natural colours⇥author⇥source⇥licence⇥commercial⇥width⇥height⇥default inks`, followed by one line
//! per outline: `role options⇥path data`. Art fills a box from the origin with longer side 1000.

use super::{ChargeInfo, Drawn, Role, Shape};
use crate::color::Rgb;
use kurbo::Rect;
use std::borrow::Cow;
use std::sync::OnceLock;

static PACKED: &[u8] = include_bytes!("../../assets/charges.bin");

pub struct Record {
    pub natural: Vec<Rgb>,
    /// Preferred second and third colours, see [`super::inks::suggestion`].
    pub suggested: [&'static str; 2],
    width: f64,
    height: f64,
    body: &'static str,
    drawn: OnceLock<Drawn>,
}

impl Record {
    pub fn aspect(&self) -> f64 {
        self.width / self.height.max(1e-9)
    }

    pub fn drawn(&self) -> &Drawn {
        self.drawn.get_or_init(|| {
            Drawn::new(Rect::new(0.0, 0.0, self.width, self.height), self.body.lines().filter_map(shape).collect())
        })
    }
}

/// Inflates and indexes the collection. Outlines are parsed when a charge is first drawn.
pub fn load() -> Vec<(ChargeInfo, Record)> {
    let bytes = miniz_oxide::inflate::decompress_to_vec_with_limit(PACKED, 64 << 20).unwrap_or_default();
    // Kept for the life of the program, like the packed form.
    let text: &'static str = String::from_utf8(bytes).unwrap_or_default().leak();
    text.split('@').skip(1).filter_map(record).collect()
}

fn record(s: &'static str) -> Option<(ChargeInfo, Record)> {
    let (head, body) = s.split_once('\n')?;
    let f: Vec<&str> = head.split('\t').collect();
    if f.len() < 15 {
        return None;
    }
    let natural: Vec<Rgb> = f[7].split(',').filter_map(Rgb::parse).collect();
    let info = ChargeInfo {
        id: f[0].into(),
        name: f[1].into(),
        group: f[2].into(),
        tags: f[3].into(),
        blazon: f[4].into(),
        plural: f[5].into(),
        colors: f[6].parse().unwrap_or(1),
        proper: !natural.is_empty(),
        parametric: false,
        author: f[8].into(),
        source: f[9].into(),
        license: f[10].into(),
        commercial: f[11] == "1",
    };
    let size = |i: usize| f[i].parse().ok().filter(|v: &f64| *v > 0.0);
    let pick = |k: &str| f[14].split(' ').find_map(|o| o.strip_prefix(k)).unwrap_or("");
    let suggested = [pick("2="), pick("3=")];
    Some((info, Record { natural, suggested, width: size(12)?, height: size(13)?, body, drawn: OnceLock::new() }))
}

fn shape(line: &'static str) -> Option<Shape> {
    let (head, d) = line.split_once('\t')?;
    let mut opts = head.split(' ');
    let fill = match opts.next()? {
        "M" => Role::Main,
        "S" => Role::Second,
        "T" => Role::Third,
        "K" => Role::Line,
        "W" => Role::White,
        "N" => Role::None,
        "L" => Role::Light,
        "D" => Role::Shade,
        hex => Role::Fixed(Rgb::parse(hex)?),
    };
    let mut s = Shape { d: Cow::Borrowed(d), fill, alpha: 1.0, stroke: 0.0, even_odd: false, edge: false };
    for o in opts {
        match o.split_at(1) {
            ("o", v) => s.alpha = v.parse().ok()?,
            ("w", v) => s.stroke = v.parse().ok()?,
            ("e", _) => s.even_odd = true,
            _ => {}
        }
    }
    Some(s)
}
