//! Text set as outlines, so exported files need no fonts.
//!
//! `fonts` holds the embedded families, `writing` puts Latin letters into the alphabet of a font,
//! `shape` turns characters into positioned outlines and `warp` bends them. This file puts lines
//! together and paints them.

mod fonts;
mod shape;
mod warp;
mod writing;

use crate::geom::Geom;
use crate::model::{Document, Layer, LayerKind, TextItem};
use crate::render::{corners, Ctx};
use crate::style;
use crate::svg::{d, num};
use crate::util::Info;
use fonts::{Font, Kin};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};
use shape::{Line, Unit};
use std::borrow::Cow;
use std::f64::consts::{PI, TAU};
use warp::{on_rail, Track};

pub use fonts::{keywords, reading_files, specimen, FONTS};

pub const PATHS: &[Info] = &[
    Info::new("straight", "Straight", "Line"),
    Info::new("rise", "Rising", "Line"),
    Info::new("arc_up", "Arc over", "Curve"),
    Info::new("arc_down", "Arc under", "Curve"),
    Info::new("arch", "Arch, letters upright", "Curve"),
    Info::new("valley", "Valley, letters upright", "Curve"),
    Info::new("wave", "Wave", "Curve"),
    Info::new("flag", "Waving flag", "Curve"),
    Info::new("circle_top", "Top of a circle", "Circle"),
    Info::new("circle_bottom", "Bottom of a circle", "Circle"),
    Info::new("circle_full", "All round a circle", "Circle"),
    Info::new("bulge", "Bulge", "Envelope"),
    Info::new("pinch", "Pinch", "Envelope"),
    Info::new("dome", "Domed top", "Envelope"),
    Info::new("bowl", "Rounded base", "Envelope"),
    Info::new("diamond", "Diamond", "Envelope"),
    Info::new("perspective", "Perspective", "Envelope"),
    Info::new("receding", "Receding", "Envelope"),
];

/// Longest text that is set, in characters, and the most lines.
const MAX_CHARS: usize = 2000;
const MAX_LINES: usize = 60;
/// Radius at which to space letters whose crowded side follows a circle of radius `r`: less than
/// half way up the letters, and on tight circles lower still, or they would touch.
fn spacing_radius(r: f64, cap: f64) -> f64 {
    r + cap * (0.4 - (cap / r.max(1e-6) * 0.6).min(0.32))
}

/// Text converted to outlines in field coordinates.
pub struct TextArt {
    pub path: BezPath,
    /// Box centred on the item's position, rotated with it.
    pub quad: [Point; 4],
    /// Area to click on: one patch per letter and gap, so that a ring of text leaves its middle free.
    pub hit: BezPath,
    /// Cap height in user units.
    pub cap: f64,
}

/// Position of a line on a path that is longer or shorter than it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// Which part of the letters rests on a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Baseline,
    /// The middle of the capitals: for the centre line of a scroll or band.
    Middle,
}

/// Size of a line of text in user units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub advance: f64,
    /// Box of the visible outline, baseline at y 0.
    pub ink: Rect,
    /// Height of the capitals.
    pub cap: f64,
}

/// What the `bend` of a text item controls for a path: "Radius", "Bend", or nothing at all.
pub fn bend_label(path: &str) -> Option<&'static str> {
    match path {
        "circle_top" | "circle_bottom" | "circle_full" => Some("Radius"),
        "straight" => None,
        _ if PATHS.iter().any(|p| p.id == path) => Some("Bend"),
        _ => None,
    }
}

/// Outline of a single line of text with its baseline starting at the origin, `size` = em size in
/// user units, and its advance width.
pub fn outline(_doc: &Document, text: &str, font: &str, size: f64, tracking: f64) -> (BezPath, f64) {
    let line = set(font, text, size, tracking);
    (line.path(), line.advance)
}

/// Like [`outline`] with the font file (TrueType or OpenType) given as bytes. `None` when the data
/// is not a font.
pub fn outline_with(data: &[u8], text: &str, size: f64, tracking: f64) -> Option<(BezPath, f64)> {
    let font = Font::parse(data, Kin::Serif)?;
    let line = set_in(&font, text, size, tracking);
    Some((line.path(), line.advance))
}

/// Measures a single line; arguments as for [`outline`].
pub fn measure(_doc: &Document, text: &str, font: &str, size: f64, tracking: f64) -> Measure {
    let line = set(font, text, size, tracking);
    Measure { advance: line.advance, ink: line.ink(), cap: cap_height(font) * em(size) }
}

/// Cap height of a font as a fraction of its em size: divide by it to get equally tall letters
/// from different fonts.
pub fn cap_height(font: &str) -> f64 {
    fonts::embedded(font).map_or(0.7, |f| f.cap)
}

/// Largest em size, up to `max`, at which the line is no longer than `width`.
pub fn fit_size(doc: &Document, text: &str, font: &str, max: f64, tracking: f64, width: f64) -> f64 {
    let max = em(max);
    // Advances grow in proportion to the size.
    let full = measure(doc, text, font, 100.0, tracking).advance / 100.0;
    if full <= 0.0 { max } else { max.min(clamp(width, 0.0, 1e6, 0.0) / full) }
}

/// Sets a line along the first subpath of `path`, spaced evenly by arc length, each letter
/// upright on the curve. Text longer than an open path runs straight on at its ends.
#[allow(clippy::too_many_arguments)]
pub fn along(doc: &Document, text: &str, font: &str, size: f64, tracking: f64, path: &BezPath, align: Align) -> BezPath {
    along_seat(doc, text, font, size, tracking, path, align, Seat::Baseline)
}

/// [`along`] with a choice of what rests on the path.
#[allow(clippy::too_many_arguments)]
pub fn along_seat(
    _doc: &Document,
    text: &str,
    font: &str,
    size: f64,
    tracking: f64,
    path: &BezPath,
    align: Align,
    seat: Seat,
) -> BezPath {
    if !path.is_finite() {
        return BezPath::new();
    }
    let line = set(font, text, size, tracking);
    let cap = cap_height(font) * em(size);
    let drop = if seat == Seat::Middle { cap / 2.0 } else { 0.0 };
    let track = Track::new(path, -drop, cap - drop);
    let rail = |s: f64| {
        let (p, t) = track.at(s);
        (p + Vec2::new(-t.y, t.x) * drop, t)
    };
    let spare = track.length() - line.advance;
    let start = match align {
        Align::Start => 0.0,
        Align::Center => spare / 2.0,
        Align::End => spare,
    };
    on_rail(&line.units, &rail, start).into_iter().flatten().collect()
}

/// What a font makes of a text: a font of runes writes "hello" as ᚺᛖᛚᛚᛟ. Fonts of Latin letters,
/// and texts in the font's own script, leave it as it is.
pub fn written<'t>(text: &'t str, font: &str) -> Cow<'t, str> {
    written_with(text, font, "")
}

/// [`written`] with a sign in place of the spaces between words, where the script has such signs.
pub fn written_with<'t>(text: &'t str, font: &str, between: &str) -> Cow<'t, str> {
    fonts::alphabet(font).map_or(text.into(), |a| writing::write(text, a, between))
}

/// The alphabet that a font writes Latin letters in, as in "Written in …".
pub fn writes(font: &str) -> Option<&'static str> {
    fonts::alphabet(font).map(|a| a.name())
}

/// Whether a font writes in runes, whose words can be divided by one of the [`DIVIDERS`].
pub fn writes_runes(font: &str) -> bool {
    fonts::alphabet(font).is_some_and(|a| a.is_runes())
}

/// Whether a font writes numbers in strokes to be counted instead of figures.
pub fn counts_in_strokes(font: &str) -> bool {
    fonts::alphabet(font).is_some() && fonts::carved(font)
}

/// Signs that rune carvers put between words, with their names.
pub const DIVIDERS: &[(&str, &str)] = &[("", "Spaces"), ("᛫", "Dots"), ("᛬", "Double dots"), ("᛭", "Crosses")];

/// Fonts that a description names, as they change what one reads.
pub const HANDS: &[(&str, &str)] = &[
    ("futhark", "in runes"),
    ("futhark_rough", "in rough runes"),
    ("futhark_younger", "in Viking age runes"),
    ("futhorc", "in Old English runes"),
    ("runes_medieval", "in medieval runes"),
    ("runic", "in plain runes"),
    ("ogham_carved", "in Ogham"),
    ("ogham", "in plain Ogham"),
    ("greek_letters", "in Greek letters"),
    ("cyrillic_letters", "in Cyrillic letters"),
    ("hebrew_letters", "in Hebrew letters"),
    ("arabic_letters", "in Arabic letters"),
    ("georgian", "in Georgian letters"),
    ("armenian", "in Armenian letters"),
    ("devanagari", "in Devanagari"),
    ("thai", "in Thai letters"),
    ("ethiopic", "in Ethiopic letters"),
    ("carved", "in Viking letters"),
    ("carved_rough", "in rough Viking letters"),
];

/// Whether a font answers to every word of a search: by its name, its kind or what it is good for.
pub fn font_matches(font: &Info, query: &str) -> bool {
    let known = format!("{} {} {}", font.name, font.group, keywords(font.id)).to_lowercase();
    query.to_lowercase().split_whitespace().all(|w| known.contains(w) || known.contains(w.trim_end_matches('s')))
}

/// Characters of `text` that no embedded font has; they are left blank.
pub fn missing(text: &str, font: &str) -> Vec<char> {
    fonts::embedded(font).map(|f| shape::missing(f, &written(text, font))).unwrap_or_default()
}

/// Characters that `font` itself lacks. Unless they are [`missing`] altogether, they are set in
/// a similar font instead.
pub fn borrowed(text: &str, font: &str) -> Vec<char> {
    fonts::embedded(font).map(|f| shape::borrowed(f, &written(text, font))).unwrap_or_default()
}

/// Fonts that have every character of `text`, those most like `font` first.
pub fn fonts_with(text: &str, font: &str) -> Vec<&'static Info> {
    let group = crate::util::find(FONTS, font).map_or("", |f| f.group);
    // Letters that turn into those of another alphabet are not there for reading.
    let own = |f: &&Info| written(text, f.id) == text && borrowed(text, f.id).is_empty();
    let mut fit: Vec<&Info> = FONTS.iter().filter(own).collect();
    fit.sort_by_key(|f| f.group != group);
    fit
}

/// Writing systems: name, and letters that a font must have to count as covering it.
pub const SCRIPTS: &[(&str, &str)] = &[
    ("Latin", "ABCabc"),
    ("Latin with accents", "ÉÖñçŁőŞ"),
    ("Greek", "ΑΩαω"),
    ("Cyrillic", "ЖЯжя"),
    ("Hebrew", "אבש"),
    ("Arabic", "ابن"),
    ("Runes", "ᚠᚱᛟ"),
    ("Ogham", "ᚁᚐᚅ"),
    ("Georgian", "აბგ"),
    ("Armenian", "Աբգ"),
    ("Devanagari", "अकस"),
    ("Thai", "กขอ"),
    ("Ethiopic", "አበገ"),
];

/// Whether a font has letters of one of the [`SCRIPTS`].
pub fn covers(font: &str, script: &str) -> bool {
    let Some(sample) = SCRIPTS.iter().find(|s| s.0 == script).map(|s| s.1) else { return false };
    if let Some(a) = fonts::alphabet(font) {
        return a.script() == script;
    }
    fonts::embedded(font).is_some_and(|f| sample.chars().all(|c| f.glyph(c).is_some()))
}

fn clamp(v: f64, lo: f64, hi: f64, otherwise: f64) -> f64 {
    if v.is_nan() { otherwise } else { v.clamp(lo, hi) }
}

fn em(size: f64) -> f64 {
    clamp(size, 0.0, 1e5, 0.0)
}

fn set(font: &str, text: &str, size: f64, tracking: f64) -> Line {
    fonts::embedded(font).map(|f| set_in(f, &written(text, font), size, tracking)).unwrap_or_default()
}

fn set_in(font: &Font, text: &str, size: f64, tracking: f64) -> Line {
    let text: String = text.chars().take(MAX_CHARS).collect();
    shape::set_line(font, &text, em(size), clamp(tracking, -0.3, 5.0, 0.0))
}

/// Lines of text placed around the origin, before the item's own transform.
struct Block {
    lines: Vec<Line>,
    /// Baseline of each line; the middle of the block is y 0.
    baselines: Vec<f64>,
    cap: f64,
    leading: f64,
}

impl Block {
    fn new(t: &TextItem, cap: f64) -> Block {
        let size = cap / cap_height(&t.font);
        let text: String = t.text.chars().take(MAX_CHARS).collect();
        let text: String = text.lines().take(MAX_LINES).map(|l| written_with(l.trim_end(), &t.font, &t.between) + "\n").collect();
        let lines: Vec<Line> = text.lines().map(|l| set(&t.font, l, size, t.tracking)).collect();
        // The carved signs all stand between two lines, as capitals do.
        let carved = fonts::carved(&t.font);
        // Capitals need less space between lines than text with descenders, tall scripts more.
        let leading = cap
            * if carved { 1.5 }
            else if text.chars().any(|c| (c as u32) >= 0x600 && c.is_alphabetic()) { 2.3 }
            else if text.chars().any(char::is_lowercase) { 1.85 }
            else { 1.5 };
        let depth = leading * lines.len().saturating_sub(1) as f64;
        let mut baselines: Vec<f64> = (0..lines.len()).map(|i| cap / 2.0 - depth / 2.0 + leading * i as f64).collect();
        if !carved && !has_capitals(&text) {
            // No cap height to centre on: use what is visible.
            let ink = lines.iter().zip(&baselines).map(|(l, &y)| l.ink() + Vec2::new(0.0, y)).reduce(|a, b| a.union(b));
            let off = ink.map_or(0.0, |r| r.center().y);
            baselines.iter_mut().for_each(|y| *y -= off);
        }
        Block { lines, baselines, cap, leading }
    }

    /// Width of the widest line and, with it, the box between the first cap line and last baseline.
    fn area(&self) -> Rect {
        let half = self.lines.iter().map(|l| l.ink().width()).fold(0.0, f64::max) / 2.0;
        let (first, last) = (self.baselines.first().copied().unwrap_or(0.0), self.baselines.last().copied().unwrap_or(0.0));
        Rect::new(-half, first - self.cap, half, last)
    }

    /// Letters of all lines on straight baselines, every line centred by what is visible.
    fn straight(&self) -> Vec<BezPath> {
        let mut out = vec![];
        for (l, &y) in self.lines.iter().zip(&self.baselines) {
            let a = Affine::translate((-l.ink().center().x, y));
            out.extend(l.units.iter().map(|u| a * u.path.clone()));
        }
        out
    }

    /// Letters of all lines, each line centred on the rail that `rail` makes for its baseline.
    fn on_rails<R: Fn(f64) -> (Point, Vec2)>(&self, rail: impl Fn(usize, f64) -> R) -> Vec<BezPath> {
        self.lines
            .iter()
            .zip(&self.baselines)
            .enumerate()
            .flat_map(|(i, (l, &y))| on_rail(&l.units, &rail(i, y), -l.ink().center().x))
            .collect()
    }
}

/// Height the capitals of a text are meant to have.
pub fn cap(t: &TextItem, geom: &Geom) -> f64 {
    clamp(t.transform.size, 0.001, 5.0, 0.1) * geom.unit.clamp(1e-3, 1e5)
}

/// Scripts whose letters stand between a baseline and a cap line.
fn has_capitals(text: &str) -> bool {
    text.chars().all(|c| (c as u32) < 0x600 || !c.is_alphabetic()) && text.chars().any(char::is_alphanumeric)
}

/// [`layout`] of a text among the layers around it. Legends at the top and the bottom of the same
/// circle become smaller together before they run into each other.
pub fn layout_among(doc: &Document, t: &TextItem, layers: &[Layer], geom: &Geom) -> TextArt {
    let facing = match t.path.as_str() {
        "circle_top" => "circle_bottom",
        "circle_bottom" => "circle_top",
        _ => return layout(doc, t, geom),
    };
    // How much two legends count as one: fully on the same circle, and ever less as they come
    // apart, so that nothing leaps while one of them is moved.
    let bound = |o: &TextItem| {
        let (a, b) = (&t.transform, &o.transform);
        let cap = a.size.min(b.size).max(1e-6);
        let turned = (a.rotate - b.rotate).rem_euclid(360.0);
        let apart = [(a.x - b.x) / 0.01, (a.y - b.y) / 0.01, turned.min(360.0 - turned), (a.stretch - b.stretch) / 0.01, (t.bend - o.bend) / cap];
        let most = apart.iter().map(|v| v.abs()).fold(0.0, f64::max);
        if o.path == facing { ((4.0 - most) / 3.0).clamp(0.0, 1.0) } else { 0.0 }
    };
    let texts = layers.iter().filter(|l| l.visible).filter_map(|l| if let LayerKind::Text(o) = &l.kind { Some(o) } else { None });
    let share = texts.map(|o| (o, bound(o))).filter(|(_, w)| *w > 0.0).map(|(o, w)| {
        let (a, b) = (turn(t, geom), turn(o, geom));
        1.0 - w * (1.0 - most_that(|k| a(k) + b(k) <= TAU))
    });
    let k = share.fold(1.0, f64::min);
    if k == 1.0 {
        return layout(doc, t, geom);
    }
    let mut smaller = t.clone();
    smaller.transform.size *= k;
    layout(doc, &smaller, geom)
}

/// The largest share, up to all, for which `fits` holds, if it holds for all smaller ones as well.
fn most_that(fits: impl Fn(f64) -> bool) -> f64 {
    if fits(1.0) {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if fits(mid) { lo = mid } else { hi = mid }
    }
    lo
}

/// The part of its circle that a legend takes, as an angle, with room to breathe; for letters of
/// any share of their size.
fn turn(t: &TextItem, geom: &Geom) -> impl Fn(f64) -> f64 {
    let (cap, radius) = sizes(t, geom);
    let widest = Block::new(t, cap).lines.iter().map(|l| l.advance).fold(0.0, f64::max);
    move |k| (widest + 0.8 * cap) * k / spacing_radius(radius, cap * k)
}

/// Height of the largest capitals that a text has room for, as its size: letters on a circle grow
/// no further once they are all round it.
pub fn most_size(t: &TextItem, geom: &Geom) -> f64 {
    if !t.path.starts_with("circle") {
        return f64::INFINITY;
    }
    let mut large = t.clone();
    large.transform.size = 5.0;
    let (cap, radius) = sizes(&large, geom);
    5.0 * room_on_circle(&large.path, &Block::new(&large, cap), radius)
}

/// Height of capitals and radius of the circle in units of the field.
fn sizes(t: &TextItem, geom: &Geom) -> (f64, f64) {
    let unit = geom.unit.clamp(1e-3, 1e5);
    (cap(t, geom), clamp(t.bend, 0.02, 10.0, 0.4) * unit)
}

pub fn layout(_doc: &Document, t: &TextItem, geom: &Geom) -> TextArt {
    let tr = &t.transform;
    let (cap, radius) = sizes(t, geom);
    let (letters, cap) = shape_letters(t, cap, radius);

    let place = Affine::translate(geom.at(clamp(tr.x, -10.0, 10.0, 0.5), clamp(tr.y, -10.0, 10.0, 0.5)).to_vec2())
        * Affine::rotate(clamp(tr.rotate, -1e6, 1e6, 0.0).to_radians())
        * Affine::scale_non_uniform(
            clamp(tr.stretch, 0.05, 20.0, 1.0) * if tr.flip_x { -1.0 } else { 1.0 },
            if tr.flip_y { -1.0 } else { 1.0 },
        );
    let boxes: Vec<Rect> = letters.iter().filter(|p| !p.elements().is_empty()).map(|p| p.bounding_box()).collect();
    let ink = boxes.iter().copied().reduce(|a, b| a.union(b)).unwrap_or(Rect::new(-cap / 2.0, -cap / 2.0, cap / 2.0, cap / 2.0));
    let (mut w, mut h) = (ink.x0.abs().max(ink.x1.abs()), ink.y0.abs().max(ink.y1.abs()));
    if t.path.starts_with("circle") {
        w = w.max(h).max(radius + cap);
        h = w;
    }
    let patches = boxes.iter().map(|b| corners(b.inflate(cap * 0.12, cap * 0.12)));
    let gaps = boxes.windows(2).filter_map(|b| bridge(b[0], b[1], cap));
    let hit = patches.chain(gaps).flat_map(|c| crate::geom::polygon(&c.map(|p| place * p))).collect();
    TextArt {
        path: place * letters.into_iter().flatten().collect::<BezPath>(),
        quad: corners(Rect::new(-w, -h, w, h)).map(|p| place * p),
        hit,
        cap,
    }
}

/// Covers the gap between two letters or words, so that a text can be taken hold of there as well.
fn bridge(a: Rect, b: Rect, cap: f64) -> Option<[Point; 4]> {
    let apart = (a.x0.max(b.x0) - a.x1.min(b.x1)).max(0.0).hypot((a.y0.max(b.y0) - a.y1.min(b.y1)).max(0.0));
    let (p, q) = (a.center(), b.center());
    if apart == 0.0 || apart > cap * 1.5 {
        return None;
    }
    let along = (q - p) / (q - p).hypot() * cap * 0.4;
    let side = Vec2::new(-along.y, along.x);
    Some([p - side, q - side, q + side, p + side])
}

/// Outlines of all letters around the origin, and the cap height used: circles shrink text that
/// would run into itself.
fn shape_letters(t: &TextItem, cap: f64, radius: f64) -> (Vec<BezPath>, f64) {
    let block = Block::new(t, cap);
    let bend = clamp(t.bend, -1.0, 1.0, 0.4);
    if t.path.starts_with("circle") {
        return circle_text(t, block, radius);
    }
    let area = block.area();
    let mut letters = match t.path.as_str() {
        "arc_up" | "arc_down" if bend.abs() > 1e-3 && area.width() > 1e-6 => arc_text(&block, bend, t.path == "arc_up"),
        "wave" => wave_text(&block, area, bend),
        id => {
            let straight = block.straight();
            match warp::envelope(id, area, bend) {
                Some(map) => straight.iter().map(|p| warp::warp(p, &map)).collect(),
                None => return (straight, cap),
            }
        }
    };
    // Bending moves the text off its middle; bring it back.
    if t.path != "rise" {
        let ink = letters.iter().filter(|p| !p.elements().is_empty()).map(|p| p.bounding_box()).reduce(|a, b| a.union(b));
        let off = ink.map_or(Vec2::ZERO, |r| r.center().to_vec2());
        letters.iter_mut().for_each(|p| p.apply_affine(Affine::translate(-off)));
    }
    (letters, cap)
}

/// `bend` 1 makes the widest line a half circle.
fn arc_text(block: &Block, bend: f64, over: bool) -> Vec<BezPath> {
    let over = over == (bend > 0.0);
    let side = if over { 1.0 } else { -1.0 };
    let deepest = block.leading * block.lines.len() as f64;
    let r = (block.area().width() / (bend.abs() * PI)).max(deepest / 2.0 + block.cap * 0.8);
    block.on_rails(|_, y| {
        let radius = r - side * y;
        let inner = if over { radius } else { radius - block.cap };
        warp::circle(Point::new(0.0, side * r), radius, spacing_radius(inner, block.cap).max(1e-6), over)
    })
}

fn wave_text(block: &Block, area: Rect, bend: f64) -> Vec<BezPath> {
    let half = area.width() / 2.0 + block.cap;
    let height = bend * (0.16 * half + 0.1 * block.cap);
    let step = 1.0 / 16.0;
    let at = |u: f64| Point::new(half * (2.0 * u - 1.0), height * (TAU * u).sin());
    // A third of the way along the tangent: the handle of a cubic.
    let handle = |u: f64| Vec2::new(2.0 * half, height * TAU * (TAU * u).cos()) * step / 3.0;
    let mut curve = BezPath::new();
    curve.move_to(at(0.0));
    for i in 0..16 {
        let (u, v) = (f64::from(i) * step, f64::from(i + 1) * step);
        curve.curve_to(at(u) + handle(u), at(v) - handle(v), at(v));
    }
    let track = Track::new(&curve, 0.0, block.cap);
    let track = &track;
    block.on_rails(|_, y| {
        move |s| {
            let (p, t) = track.at(s + track.length() / 2.0);
            (p + Vec2::new(0.0, y), t)
        }
    })
}

/// Radius of the inner side of line `i` of `n`.
fn inner(i: usize, n: usize, top: bool, radius: f64, cap: f64, leading: f64) -> f64 {
    let inward = leading * if top { i } else { n - 1 - i } as f64;
    (radius - inward).max(cap * 0.2)
}

/// How much of its size a text can have before it runs into itself on a circle. The larger the
/// letters, the less room there is, so there is one answer and it changes smoothly.
fn room_on_circle(path: &str, block: &Block, radius: f64) -> f64 {
    let (top, n) = (path != "circle_bottom", block.lines.len());
    most_that(|k| {
        let cap = block.cap * k;
        block.lines.iter().enumerate().all(|(i, l)| {
            let measure = spacing_radius(inner(i, n, top, radius, cap, block.leading * k), cap);
            (l.advance + 0.4 * block.cap) * k <= TAU * measure
        })
    })
}

/// Text in the band between `radius` and one cap height more, further lines inside it. Text at
/// the top and at the bottom of the same circle therefore lines up.
fn circle_text(t: &TextItem, block: Block, radius: f64) -> (Vec<BezPath>, f64) {
    let full = t.path == "circle_full";
    let top = t.path != "circle_bottom";
    let n = block.lines.len();
    let k = room_on_circle(&t.path, &block, radius);
    let block = if k < 1.0 { Block::new(t, block.cap * k) } else { block };
    // Of line `i`: baseline radius, and the radius at which it is measured.
    let radii = |i: usize, b: &Block| {
        let r = inner(i, n, top, radius, b.cap, b.leading);
        (if top { r } else { r + b.cap }, spacing_radius(r, b.cap))
    };
    let cap = block.cap;
    let letters = block.lines.iter().enumerate().flat_map(|(i, l)| {
        let (r, measure) = radii(i, &block);
        // Ogham stays in one piece, with the feathers at its ends beside each other.
        if full && !l.on_stem {
            return spread(l, r, measure, if closes(t.text.lines().nth(i)) { l.space().unwrap_or(0.4 * cap) } else { 0.0 });
        }
        on_rail(&l.units, &warp::circle(Point::ORIGIN, r, measure, top), -l.ink().center().x)
    });
    (letters.collect(), cap)
}

/// Whether a legend that runs full circle needs a gap between its end and its beginning: between
/// two words, and beside a cross, star or dot that has a space on its other side.
fn closes(line: Option<&str>) -> bool {
    let chars: Vec<char> = line.unwrap_or("").trim_end().chars().collect();
    let sign = |i: usize| chars.get(i).is_some_and(|c| !c.is_alphanumeric());
    let n = chars.len();
    match (sign(0), n > 0 && sign(n - 1)) {
        (false, false) => true,
        (first, last) => (first && chars.get(1) == Some(&' ')) || (last && n > 1 && chars[n - 2] == ' '),
    }
}

/// Spreads a line evenly over a whole circle. Like the legend of a seal, it begins at the top.
fn spread(l: &Line, radius: f64, measure: f64, closing: f64) -> Vec<BezPath> {
    let rail = warp::circle(Point::ORIGIN, radius, measure, true);
    // Connected letters stay together, so there it is the words that spread.
    let pieces: Vec<&[Unit]> = l.units.chunk_by(|a, b| (a.joined || b.joined) && !b.space).collect();
    let gaps = pieces.len() + usize::from(closing > 0.0);
    let extra = (TAU * measure - l.advance - closing) / gaps.max(1) as f64;
    let first = if l.right_to_left { l.units.last() } else { l.units.first() };
    let mut start = -first.map_or(0.0, |u| u.x + u.advance / 2.0);
    if l.right_to_left {
        start -= extra * pieces.len().saturating_sub(1) as f64;
    }
    pieces.iter().enumerate().flat_map(|(i, units)| on_rail(units, &rail, start + i as f64 * extra)).collect()
}

pub fn draw(ctx: &mut Ctx, t: &TextItem, art: &TextArt, geom: &Geom) -> String {
    if art.path.elements().is_empty() {
        return String::new();
    }
    let data = d(&art.path);
    let (fill, ink) = style::lettering(ctx, t.ink, geom.unit);
    let (line, line_width) = ctx.line();
    // A dark relative of the letters' own colour rather than one line colour for everything.
    let line = line.mix(ink, 0.2);
    // Lettering is finer than charges, so its contour is too. Around dark letters it would only
    // fatten them and clog the counters.
    let fine = if ink.contrast(line) > 2.0 { 0.03 } else { 0.008 };
    let contour = line_width.min(art.cap * fine).max(0.0);
    let band = clamp(t.outline.width, 0.0, 0.2, 0.0) * geom.unit;
    let mut out = String::new();
    // Strokes go behind the letters, so only their outer half shows and the letters stay crisp.
    let mut behind = |colour: &str, width: f64| {
        if width > 0.0 {
            out.push_str(&format!(
                "<path d=\"{data}\" fill=\"{colour}\" stroke=\"{colour}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
                num(width * 2.0)
            ));
        }
    };
    if band > 0.0 {
        behind(&line.css(), band + contour);
        behind(&style::tone(ctx, t.outline.ink).css(), band);
    }
    behind(&line.css(), contour);
    out.push_str(&format!("<path d=\"{data}\" fill=\"{fill}\"/>"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(text: &str, font: &str, path: &str) -> TextItem {
        TextItem { text: text.into(), font: font.into(), path: path.into(), ..Default::default() }
    }

    fn field() -> Geom {
        Geom::rect(Rect::new(0.0, 0.0, 2000.0, 1000.0))
    }

    fn lay(t: &TextItem) -> TextArt {
        layout(&Document::default(), t, &field())
    }

    #[test]
    fn capitals_have_the_same_height_in_every_font() {
        for f in FONTS {
            // The Arabic h is a low ring.
            let tall = if f.id == "arabic_letters" { "L" } else { "H" };
            let h = lay(&TextItem { tracking: 0.0, ..item(tall, f.id, "straight") }).path.bounding_box().height();
            assert!((90.0..190.0).contains(&h), "{} {h}", f.id);
        }
    }

    #[test]
    fn quads_are_centred_and_contain_the_text() {
        for p in PATHS {
            let mut t = item("SEMPER FIDELIS\nMMXXVI", "cinzel", p.id);
            t.transform.rotate = 30.0;
            t.transform.x = 0.4;
            let art = lay(&t);
            let c = art.quad[0].midpoint(art.quad[2]);
            assert!(c.distance(Point::new(800.0, 500.0)) < 1.0, "{} {c:?}", p.id);
            let q = crate::geom::polygon(&art.quad).bounding_box().inflate(2.0, 2.0);
            let b = art.path.bounding_box();
            assert_eq!(q.union(b), q, "{}", p.id);
            assert!(!art.hit.elements().is_empty());
        }
    }

    #[test]
    fn circles_share_a_band() {
        let r = |p: &str| {
            let art = lay(&item("HEH", "cinzel", p));
            let c = Point::new(1000.0, 500.0);
            let d: Vec<f64> = art.path.elements().iter().filter_map(|e| e.end_point()).map(|p| p.distance(c)).collect();
            (d.iter().copied().fold(f64::MAX, f64::min), d.iter().copied().fold(0.0, f64::max))
        };
        for p in ["circle_top", "circle_bottom", "circle_full"] {
            let (a, b) = r(p);
            assert!((390.0..405.0).contains(&a) && (515.0..535.0).contains(&b), "{p} {a} {b}");
        }
    }

    #[test]
    fn a_text_can_be_held_between_its_words() {
        for (words, font) in [("HAIL ODIN", "futhark"), ("AA AA", "cinzel")] {
            let art = lay(&item(words, font, "straight"));
            let b = art.hit.bounding_box();
            for i in 1..60 {
                let p = Point::new(b.x0 + b.width() * f64::from(i) / 60.0, b.center().y);
                assert_ne!(art.hit.winding(p), 0, "{words} {i}");
            }
        }
        let ring = lay(&item("HAIL ODIN HAIL THOR", "futhark", "circle_full"));
        assert_eq!(ring.hit.winding(ring.hit.bounding_box().center()), 0);
    }

    #[test]
    fn long_text_does_not_overrun_a_circle() {
        let one = lay(&item(&"LOREM IPSUM ".repeat(20), "cinzel", "circle_top"));
        assert!(one.cap < 60.0 && one.path.bounding_box().height() > 700.0, "{}", one.cap);
    }

    /// Letters that grow until they fill their circle stop there, and nothing flickers.
    #[test]
    fn growing_letters_settle_on_a_circle() {
        for (words, path) in [("Raised in memory of Harald", "circle_full"), ("LOREM IPSUM DOLOR SIT AMET", "circle_top"), ("ONE LINE\nAND ANOTHER", "circle_bottom")] {
            let mut last = 0.0;
            for i in 1..200 {
                let mut t = item(words, "futhark", path);
                (t.transform.size, t.bend) = (f64::from(i) * 0.005, 0.36);
                let cap = lay(&t).cap;
                assert!(cap >= last - 1e-6, "{path}: from {last} to {cap}");
                assert!(cap <= most_size(&t, &field()) * field().unit + 1e-3);
                last = cap;
            }
        }
    }

    #[test]
    fn legends_make_room_for_each_other() {
        let (doc, geom) = (Document::default(), Geom::rect(Rect::new(0.0, 0.0, 1000.0, 1000.0)));
        let legend = |words: &str, path: &str| Layer::text(words, "or").at(0.5, 0.5, 0.1).txt(|t| (t.path, t.bend) = (path.into(), 0.38));
        let caps = |top: &str, bottom: &str| {
            let layers = [legend(top, "circle_top"), legend(bottom, "circle_bottom")];
            let art = |l: &Layer| if let LayerKind::Text(t) = &l.kind { layout_among(&doc, t, &layers, &geom) } else { unreachable!() };
            let (a, b) = (art(&layers[0]), art(&layers[1]));
            let low = a.path.bounding_box().y1;
            // Beside each other, the top one ends above where the bottom one begins.
            assert!(low < b.path.bounding_box().y0 + a.cap, "{top}");
            (a.cap, b.cap)
        };
        assert_eq!(caps("ABC", "DEF"), (100.0, 100.0));
        let long = caps("WORSHIPFUL COMPANY", "OF CARTOGRAPHERS");
        assert!(long.0 < 90.0 && long.0 == long.1, "{long:?}");
    }

    #[test]
    fn along_follows_the_path() {
        let doc = Document::default();
        let line = BezPath::from_svg("M0 0 L0 500").unwrap();
        let b = along(&doc, "MOTTO", "cinzel", 50.0, 0.0, &line, Align::Center).bounding_box();
        let m = measure(&doc, "MOTTO", "cinzel", 50.0, 0.0);
        assert!((b.height() - m.ink.width()).abs() < 1.0 && (b.center().y - 250.0).abs() < 3.0, "{b:?}");
        // Going down, the tops of the letters point right.
        assert!(b.x0 > -3.0 && b.x1 > 30.0, "{b:?}");
        let mid = along_seat(&doc, "MOTTO", "cinzel", 50.0, 0.0, &line, Align::Center, Seat::Middle).bounding_box();
        assert!(mid.center().x.abs() < 1.0, "{mid:?}");
    }

    #[test]
    fn fits_a_width() {
        let doc = Document::default();
        let s = fit_size(&doc, "FORTITER ET FIDELITER", "cinzel", 200.0, 0.05, 700.0);
        assert!((measure(&doc, "FORTITER ET FIDELITER", "cinzel", s, 0.05).advance - 700.0).abs() < 0.5);
        assert_eq!(fit_size(&doc, "A", "cinzel", 20.0, 0.0, 700.0), 20.0);
        assert_eq!(fit_size(&doc, "", "cinzel", 20.0, 0.0, 700.0), 20.0);
    }

    #[test]
    fn unknown_characters_are_blank_and_reported() {
        assert_eq!(missing("A\u{10ffff}ב★✠Ж\u{200d}", "cinzel"), vec!['\u{10ffff}']);
        assert_eq!(outline(&Document::default(), "\u{10ffff}", "cinzel", 10.0, 0.0).0.elements().len(), 0);
    }

    #[test]
    fn finds_a_font_that_has_the_letters() {
        assert_eq!(borrowed("Aא", "cinzel"), vec!['א']);
        let hebrew = fonts_with("אריה", "cinzel");
        assert!(hebrew.iter().any(|f| f.id == "frank_ruhl") && hebrew.iter().all(|f| f.id != "cinzel"));
        assert_eq!(fonts_with("ABC", "oswald")[0].group, "Sans");
        assert!(covers("cinzel", "Latin") && !covers("runic", "Latin") && !covers("cinzel", "nonsense script "));
        for (name, _) in SCRIPTS {
            assert!(FONTS.iter().any(|f| covers(f.id, name)), "no font for {name}");
        }
    }

    #[test]
    fn whatever_is_typed_can_be_written() {
        let keyboard: String = (' '..='~').collect();
        let accents = "ÀÉÎÕÜàéîõüñçşžłøåæœßþð £€§°“”‘’–—…";
        for f in FONTS {
            for text in keyboard.chars().chain(accents.chars()).map(|c| c.to_string()).chain([keyboard.clone(), accents.into()]) {
                assert!(missing(&text, f.id).is_empty(), "{} lacks {text}", f.id);
                let lent = borrowed(&text, f.id);
                assert!(!lent.iter().any(|c| c.is_alphabetic()) || !HANDS.iter().any(|h| h.0 == f.id), "{} borrows {lent:?}", f.id);
                if writes_runes(f.id) || f.id.starts_with("ogham") {
                    let rare = ['£', '€', '§', '°'];
                    assert!(lent.iter().all(|c| rare.contains(c)), "{} borrows {lent:?} for {text}", f.id);
                }
            }
        }
    }

    #[test]
    fn typed_and_pasted_runes_are_the_same() {
        for (font, typed) in [("futhark", "Harald"), ("runic", "Harald"), ("ogham_carved", "clann"), ("ogham", "clann")] {
            let pasted = written(typed, font).into_owned();
            assert!(pasted.chars().all(|c| !c.is_ascii()));
            assert_eq!(borrowed(&pasted, font), vec![]);
            assert_eq!(lay(&item(typed, font, "arc_up")).path, lay(&item(&pasted, font, "arc_up")).path);
        }
        let divided = TextItem { between: "᛭".into(), ..item("ulf the red", "futhark", "straight") };
        assert_eq!(lay(&divided).path, lay(&item("ᚢᛚᚠ᛭ᚦᛖ᛭ᚱᛖᛞ", "futhark", "straight")).path);
    }

    #[test]
    fn every_font_of_another_alphabet_has_a_phrase() {
        for f in FONTS {
            assert!(writes(f.id).is_none() || HANDS.iter().any(|h| h.0 == f.id), "{}", f.id);
        }
        assert!(HANDS.iter().all(|h| crate::util::find(FONTS, h.0).is_some()));
    }

    #[test]
    fn searching_for_runes_finds_them_all() {
        for q in ["rune", "runes", "Runic", "viking", "norse"] {
            let found: Vec<_> = FONTS.iter().filter(|f| font_matches(f, q)).map(|f| f.id).collect();
            for id in ["futhark", "futhark_rough", "futhark_younger", "futhorc", "runes_medieval", "runic", "carved", "carved_rough"] {
                assert!(found.contains(&id), "{q} misses {id}");
            }
        }
        assert!(FONTS.iter().any(|f| font_matches(f, "irish")) && !FONTS.iter().any(|f| font_matches(f, "xyzzy")));
    }

    #[test]
    fn outline_with_rejects_other_files() {
        assert!(outline_with(b"not a font", "A", 10.0, 0.0).is_none());
    }

    #[test]
    fn survives_extreme_values() {
        let doc = Document::default();
        let extremes = [0.0, -1.0, 1e9, -1e9, f64::NAN, f64::INFINITY];
        let texts = ["", "\n\n", "Aé אב 12 سلام\u{301}\u{202e}", "\u{301}\u{200d}ক্ষ"];
        let check = |t: &TextItem| {
            let mut ctx = Ctx::new(&doc, Default::default());
            let art = layout(&doc, t, &field());
            assert!(art.quad.iter().all(|p| p.is_finite()), "{t:?}");
            let svg = draw(&mut ctx, t, &art, &field());
            assert!(art.path.is_finite() && !svg.contains("NaN") && !svg.contains("inf"), "{t:?}");
        };
        for text in texts {
            for f in FONTS {
                check(&item(text, f.id, "straight"));
            }
            for p in PATHS {
                for v in extremes {
                    let mut t = item(text, "cinzel", p.id);
                    check(&TextItem { bend: v, ..t.clone() });
                    check(&TextItem { tracking: v, ..t.clone() });
                    t.outline.width = v;
                    t.transform = crate::model::Transform { x: v, y: v, size: v, stretch: v, rotate: v, flip_x: true, flip_y: true };
                    check(&t);
                    check(&TextItem { bend: v, tracking: v, ..t });
                }
            }
        }
        check(&item(&"W".repeat(100_000), "nonsense", "nonsense"));
        for v in extremes {
            outline(&doc, "Ab", "cinzel", v, v);
            fit_size(&doc, "Ab", "cinzel", v, v, v);
            let path = BezPath::from_vec(vec![kurbo::PathEl::MoveTo(Point::new(v, v)), kurbo::PathEl::LineTo(Point::new(1.0, v))]);
            assert!(along(&doc, "Ab", "cinzel", v, v, &path, Align::End).is_finite());
        }
        assert!(along(&doc, "Ab", "cinzel", 10.0, 0.0, &BezPath::new(), Align::Center).is_finite());
    }
}
