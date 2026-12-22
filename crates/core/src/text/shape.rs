//! From characters to positioned outlines: direction, fonts per run, kerning, ligatures, joining.

use super::fonts::{stand_in, Font, Kin};
use kurbo::{Affine, BezPath, Rect, Shape as _};
use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder, Tag};
use rustybuzz::{Direction, Feature, UnicodeBuffer};

/// Letters (with their marks) that move as one when text follows a curve.
pub(super) struct Unit {
    /// Outline in the coordinates of the line: baseline at y 0, line starting at x 0.
    pub path: BezPath,
    pub x: f64,
    pub advance: f64,
    /// Touches its neighbours, so it has to bend with a curve instead of turning rigidly.
    pub joined: bool,
    pub space: bool,
}

/// One line of set text, y down.
#[derive(Default)]
pub(super) struct Line {
    pub units: Vec<Unit>,
    pub advance: f64,
    /// The first letter read is the last unit.
    pub right_to_left: bool,
    /// Its letters stand on one long stroke, as in Ogham.
    pub on_stem: bool,
}

impl Line {
    pub fn path(&self) -> BezPath {
        self.units.iter().flat_map(|u| u.path.iter()).collect()
    }

    /// Width of a word space, if the line has one.
    pub fn space(&self) -> Option<f64> {
        self.units.iter().find(|u| u.space).map(|u| u.advance)
    }

    /// Box of the visible marks, or of the advance when nothing is visible.
    pub fn ink(&self) -> Rect {
        self.units
            .iter()
            .filter(|u| !u.path.elements().is_empty())
            .map(|u| u.path.bounding_box())
            .reduce(|a, b| a.union(b))
            .unwrap_or(Rect::new(0.0, 0.0, self.advance, 0.0))
    }
}

/// Sets one line. `size` is the em size of `font`; stand-ins are scaled to the same cap height.
pub(super) fn set_line(font: &Font, text: &str, size: f64, tracking: f64) -> Line {
    let chars = clean(text);
    let mut runs = split_runs(font, &chars);
    reorder(&mut runs);
    let mut line = Line { right_to_left: base_level(&chars) == 1, ..Default::default() };
    let mut gap = 0.0;
    for run in &runs {
        set_run(font, run, size, tracking * size, &mut line, &mut gap);
    }
    line
}

/// Characters that no available font can show.
pub(super) fn missing(font: &Font, text: &str) -> Vec<char> {
    let mut out = borrowed(font, text);
    out.retain(|&c| stand_in(font.kin, c).is_none());
    out
}

/// Characters that the font itself cannot show.
pub(super) fn borrowed(font: &Font, text: &str) -> Vec<char> {
    let mut out: Vec<char> =
        clean(text).into_iter().filter(|&c| !invisible(c) && !is_mark(c) && font.glyph(c).is_none()).collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn clean(text: &str) -> Vec<char> {
    text.chars().map(|c| if c.is_whitespace() && c != OGHAM_SPACE { ' ' } else { c }).filter(|c| !c.is_control()).map(sign).collect()
}

/// A sign of the fonts for a picture sign with the same meaning.
fn sign(c: char) -> char {
    match c {
        '❤' | '💙' | '💚' | '💛' | '💜' | '🖤' | '🧡' | '🤍' | '💖' | '💗' | '💕' => '♥',
        '🌟' | '✨' | '💫' => '★',
        '🌙' | '🌛' | '🌜' => '☾',
        '🌞' | '🌝' => '☀',
        '👑' => '♔',
        '🗡' => '⚔',
        '🌸' | '🌹' | '🌺' | '🌻' | '🌼' | '🌷' => '✿',
        '🎵' => '♪',
        '🎶' => '♫',
        '✅' => '✔',
        '❌' => '✖',
        '❗' => '!',
        '❓' => '?',
        _ => c,
    }
}

/// The space of Ogham is a bare piece of the line that its letters stand on.
const OGHAM_SPACE: char = '\u{1680}';

/// Joiners, direction marks and variation selectors: they steer shaping but have no shape.
fn invisible(c: char) -> bool {
    matches!(c as u32, 0xad | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfe00..=0xfe0f | 0xfeff)
}

fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x300..=0x36f | 0x483..=0x489 | 0x591..=0x5c7 | 0x610..=0x61a | 0x64b..=0x65f | 0x670
        | 0x900..=0x903 | 0x93a..=0x94f | 0xe31 | 0xe34..=0xe3a | 0xe47..=0xe4e | 0x135d..=0x135f | 0x2de0..=0x2dff)
}

fn is_arabic(c: char) -> bool {
    matches!(c as u32, 0x600..=0x8ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff)
}

#[derive(Clone, Copy, PartialEq)]
enum Bidi {
    Left,
    Right,
    Number,
    Neutral,
}

fn bidi(c: char) -> Bidi {
    match c as u32 {
        0x660..=0x669 | 0x6f0..=0x6f9 => Bidi::Number,
        0x590..=0x8ff | 0xfb1d..=0xfdff | 0xfe70..=0xfeff => Bidi::Right,
        _ if c.is_ascii_digit() => Bidi::Number,
        _ if c.is_alphabetic() || is_mark(c) => Bidi::Left,
        _ => Bidi::Neutral,
    }
}

fn is_strong(b: &Bidi) -> bool {
    matches!(b, Bidi::Left | Bidi::Right)
}

/// 1 when the first letter belongs to a right-to-left script.
fn base_level(chars: &[char]) -> u8 {
    u8::from(chars.iter().map(|&c| bidi(c)).find(is_strong) == Some(Bidi::Right))
}

/// Embedding level per character: odd runs right to left. A simplification of the Unicode
/// algorithm that covers everything but explicit embeddings.
fn levels(chars: &[char]) -> Vec<u8> {
    let kinds: Vec<Bidi> = chars.iter().map(|&c| bidi(c)).collect();
    let base = base_level(chars);
    let left = base * 2;
    let mut out = vec![base; chars.len()];
    let mut before = base;
    for (i, k) in kinds.iter().enumerate() {
        let next = |f: &dyn Fn(&Bidi) -> bool| kinds[i + 1..].iter().find(|b| f(b));
        out[i] = match k {
            Bidi::Left => left,
            Bidi::Right => 1,
            // Numbers read left to right even inside right-to-left text.
            Bidi::Number => if before == 1 { 2 } else { left },
            Bidi::Neutral => {
                let inside_number = i > 0 && kinds[i - 1] == Bidi::Number && kinds.get(i + 1) == Some(&Bidi::Number)
                    && matches!(chars[i], '.' | ',' | ':' | '/');
                let after = match next(&is_strong) {
                    Some(Bidi::Right) => 1,
                    Some(_) => left,
                    None => base,
                };
                if inside_number { out[i - 1] } else if after == before { before } else { base }
            }
        };
        if is_strong(k) {
            before = out[i];
        }
    }
    out
}

struct Run<'f> {
    font: &'f Font<'f>,
    text: String,
    level: u8,
    arabic: bool,
}

fn split_runs<'f>(font: &'f Font<'f>, chars: &[char]) -> Vec<Run<'f>> {
    let mut runs: Vec<Run> = vec![];
    for (&c, level) in chars.iter().zip(levels(chars)) {
        let last = runs.last_mut();
        // Marks and joiners stay with the letter they follow.
        if let Some(r) = last {
            if invisible(c) || is_mark(c) || (c == ' ' && r.level == level && r.font.glyph(' ').is_some()) {
                r.text.push(c);
                continue;
            }
        }
        if invisible(c) {
            continue;
        }
        let (f, c) = match font.glyph(c) {
            Some(_) => (font, c),
            // A blank is kinder than the box fonts draw for unknown characters.
            None => stand_in(font.kin, c).map_or((font, ' '), |f| (f, c)),
        };
        let arabic = is_arabic(c);
        match runs.last_mut() {
            Some(r) if r.level == level && r.arabic == arabic && std::ptr::eq(r.font, f) => r.text.push(c),
            _ => runs.push(Run { font: f, text: c.into(), level, arabic }),
        }
    }
    runs
}

/// Puts runs in visual order: reverses every stretch at each level, highest first.
fn reorder(runs: &mut [Run]) {
    for level in (1..=2).rev() {
        let mut i = 0;
        while i < runs.len() {
            let n = runs[i..].iter().take_while(|r| r.level >= level).count();
            runs[i..i + n].reverse();
            i += n.max(1);
        }
    }
}

/// Appends a run to the line. `gap` is letter spacing owed before the next visible unit.
fn set_run(main: &Font, run: &Run, size: f64, tracking: f64, line: &mut Line, gap: &mut f64) {
    let font = run.font;
    let k = size * main.cap / font.cap / font.upem;
    let stem = font.glyph(OGHAM_SPACE).filter(|_| run.text.chars().any(|c| matches!(c, OGHAM_SPACE..='\u{169c}')));
    line.on_stem |= stem.is_some();
    let joined = run.arabic || font.kin == Kin::Script || stem.is_some();
    let mut buffer = UnicodeBuffer::new();
    buffer.push_str(&run.text);
    buffer.guess_segment_properties();
    buffer.set_direction(if run.level % 2 == 1 { Direction::RightToLeft } else { Direction::LeftToRight });
    // Ligatures would stand out as tight pairs in spaced lettering.
    let spaced = !joined && tracking > size * 0.05;
    let off = |tag| Feature::new(Tag::from_bytes(tag), 0, ..);
    let mut features = font.features.clone();
    if spaced {
        features.extend([off(b"liga"), off(b"clig")]);
    }
    let shaped = rustybuzz::shape(&font.face, &features, buffer);

    let mut cluster = None;
    for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
        if cluster != Some(info.cluster) {
            if let Some(stem) = stem.filter(|_| *gap > 0.0 && cluster.is_some()) {
                line.units.push(stretched(font, stem, k, line.advance, *gap));
            }
            line.advance += *gap;
            let space = run.text[info.cluster as usize..].starts_with([' ', OGHAM_SPACE]);
            line.units.push(Unit { path: BezPath::new(), x: line.advance, advance: 0.0, joined, space });
            // Spacing out connected letters would tear them apart: only words are spaced.
            *gap = if !joined || space || stem.is_some() { tracking } else { 0.0 };
            cluster = Some(info.cluster);
        }
        let at = Affine::new([k, 0.0, 0.0, -k, line.advance + f64::from(pos.x_offset) * k, -f64::from(pos.y_offset) * k]);
        let advance = f64::from(pos.x_advance) * k;
        if let Some(unit) = line.units.last_mut() {
            if info.glyph_id != 0 {
                let mut pen = Pen { at, path: &mut unit.path };
                font.face.outline_glyph(GlyphId(info.glyph_id as u16), &mut pen);
            }
            unit.advance += advance;
        }
        line.advance += advance;
    }
}

/// A piece of the stem line of Ogham as long as the gap between two letters.
fn stretched(font: &Font, stem: GlyphId, k: f64, x: f64, gap: f64) -> Unit {
    let width = f64::from(font.face.glyph_hor_advance(stem).unwrap_or(1).max(1));
    let mut path = BezPath::new();
    font.face.outline_glyph(stem, &mut Pen { at: Affine::new([gap / width, 0.0, 0.0, -k, x, 0.0]), path: &mut path });
    Unit { path, x, advance: gap, joined: true, space: false }
}

/// Collects a glyph outline through a transform.
struct Pen<'a> {
    at: Affine,
    path: &'a mut BezPath,
}

impl Pen<'_> {
    fn p(&self, x: f32, y: f32) -> kurbo::Point {
        self.at * kurbo::Point::new(x.into(), y.into())
    }
}

impl OutlineBuilder for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.p(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.p(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.path.quad_to(self.p(x1, y1), self.p(x, y));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.path.curve_to(self.p(x1, y1), self.p(x2, y2), self.p(x, y));
    }
    fn close(&mut self) {
        self.path.close_path();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::fonts::embedded;

    fn visual(text: &str) -> String {
        let font = embedded("plain").unwrap();
        let mut runs = split_runs(font, &clean(text));
        reorder(&mut runs);
        runs.iter()
            .map(|r| if r.level % 2 == 1 { r.text.chars().rev().collect() } else { r.text.clone() })
            .collect::<Vec<String>>()
            .concat()
    }

    #[test]
    fn mixed_directions() {
        assert_eq!(visual("abc 12"), "abc 12");
        assert_eq!(visual("אבג"), "גבא");
        assert_eq!(visual("אב 12 גד"), "דג 12 בא");
        assert_eq!(visual("ab אב cd"), "ab בא cd");
        assert_eq!(visual("אב cd אב"), "בא cd בא");
        assert_eq!(visual("אב!"), "!בא");
    }

    #[test]
    fn arabic_letters_join() {
        let font = embedded("amiri").unwrap();
        let word = set_line(font, "سلام", 100.0, 0.0).advance;
        let apart: f64 = "سلام".chars().map(|c| set_line(font, &c.to_string(), 100.0, 0.0).advance).sum();
        assert!(word < apart * 0.9, "{word} {apart}");
    }

    #[test]
    fn ogham_stands_on_an_unbroken_line() {
        for id in ["ogham", "ogham_carved"] {
            let line = set_line(embedded(id).unwrap(), "ᚐᚁ ᚉ\u{1680}ᚐ", 100.0, 20.0);
            let middle = line.units[0].path.bounding_box().center().y;
            // Wherever one looks along it, there is some ink.
            let ink: Vec<Rect> = line.units.iter().map(|u| u.path.bounding_box()).filter(|b| b.y0 <= middle && b.y1 >= middle).collect();
            let end = line.units.iter().find(|u| u.space).unwrap().x;
            for i in 0..100 {
                let x = 1.0 + (end - 22.0) * f64::from(i) / 100.0;
                assert!(ink.iter().any(|b| b.x0 <= x && x <= b.x1), "{id}: gap at {x} of {end}");
            }
        }
    }

    #[test]
    fn kerning_and_marks() {
        let font = embedded("cinzel").unwrap();
        let w = |s: &str| set_line(font, s, 100.0, 0.0).advance;
        assert!(w("AVA") < w("A") * 2.0 + w("V") - 1.0);
        assert!((w("E\u{301}") - w("É")).abs() < 0.01);
    }
}
