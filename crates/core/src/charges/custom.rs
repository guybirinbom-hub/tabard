//! The user's own artwork, drawn from [`CustomArt`].

use super::{outline_attrs, place_def, Habit, Inks, Look, Role};
use crate::color::Rgb;
use crate::import::{self, Paint};
use crate::model::{CustomArt, Tint};
use crate::render::{Ctx, Place};
use crate::svg::{d, num};
use kurbo::Rect;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, Weak};

pub struct Custom {
    pub bbox: Rect,
    art: import::Art,
    /// Solid colours by area, largest first.
    colors: Vec<Rgb>,
    hash: u64,
}

/// Reads stored art through the sanitiser. Documents are untrusted, so the stored markup itself is
/// never written to the output; reading is remembered because drawing happens on every frame.
pub fn art(c: &CustomArt) -> Option<Arc<Custom>> {
    static CACHE: Mutex<Option<HashMap<u64, Option<Arc<Custom>>>>> = Mutex::new(None);
    let hash = text_key(&c.body);
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() > 64 && !map.contains_key(&hash) {
        map.clear();
    }
    map.entry(hash).or_insert_with(|| read(c, hash).map(Arc::new)).clone()
}

/// A hash of the markup of some artwork. That can be megabytes, so it is remembered for as long as
/// the text is in memory.
pub fn text_key(text: &Arc<str>) -> u64 {
    static KNOWN: Mutex<Vec<(Weak<str>, u64)>> = Mutex::new(vec![]);
    let same = |k: &&(Weak<str>, u64)| std::ptr::addr_eq(k.0.as_ptr(), Arc::as_ptr(text)) && k.0.strong_count() > 0;
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, key)) = known.iter().find(same) {
        return *key;
    }
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    known.retain(|k| k.0.strong_count() > 0);
    known.push((Arc::downgrade(text), h.finish()));
    h.finish()
}

fn read(c: &CustomArt, hash: u64) -> Option<Custom> {
    let art = import::reread(&c.body)?;
    let bbox = art.bounds().filter(|b| b.width().max(b.height()) > 1e-6)?;
    let colors = art.colors().into_iter().map(|c| c.0).collect();
    Some(Custom { bbox, art, colors, hash })
}

pub fn draw(ctx: &mut Ctx, look: &Look, a: &Custom, stored: &CustomArt, place: &Place, field_unit: f64) -> String {
    let unit = field_unit * a.bbox.width().max(a.bbox.height()) / place.size;
    let outline = outline_attrs(ctx, look.outline, unit);
    let tints = &stored.tints;
    let inks = (stored.tintable || !look.detail).then(|| Inks::new(ctx, look, "", &Habit::default(), unit));
    let key = format!("custom:{}:{}:{outline}:{}:{tints:?}", a.hash, look.detail, inks.as_ref().map(Inks::key).unwrap_or_default());
    let id = ctx.def(&key, |id| {
        let rim = if outline.is_empty() { String::new() } else { shapes(a, id, &|_| outline.clone()) };
        let body = match &inks {
            None => a.art.markup(id),
            Some(i) if look.detail => shapes(a, id, &|p| tint(a, tints, i, p)),
            Some(i) => shapes(a, id, &|p| all_main(i, p)),
        };
        // Written with the art itself if that keeps its own colours.
        let clips = if inks.is_some() { a.art.clip_paths(id) } else { String::new() };
        format!("<g id=\"{id}\">{clips}{rim}{body}</g>")
    });
    place_def(&id, place, a.bbox)
}

fn shapes(a: &Custom, id: &str, attrs: &dyn Fn(&import::Piece) -> String) -> String {
    a.art
        .pieces
        .iter()
        .map(|p| {
            let rule = if p.even_odd { " fill-rule=\"evenodd\"" } else { "" };
            import::clipped(p, id, &format!("<path d=\"{}\"{rule}{}/>", d(&p.path), attrs(p)))
        })
        .collect()
}

fn stroke(p: &import::Piece, paint: &str) -> String {
    if p.stroked() {
        format!(
            " stroke=\"{paint}\" stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",
            num(p.stroke_width), p.cap, p.join
        )
    } else {
        String::new()
    }
}

fn all_main(i: &Inks, p: &import::Piece) -> String {
    let fill = if p.fill == Paint::None { "none" } else { &i.main };
    format!(" fill=\"{fill}\"{}", stroke(p, &i.main))
}

/// Recolours as `tints` says; without instructions by area: the largest colour becomes the main
/// one, near-black turns into line colour.
fn tint(a: &Custom, tints: &[(Rgb, Tint)], i: &Inks, p: &import::Piece) -> String {
    let paint = |p: Paint| {
        let Some(c) = a.art.color_of(p) else { return "none".to_string() };
        match nearest(tints, c).unwrap_or_else(|| by_area(a, c)) {
            Tint::First => i.main.clone(),
            Tint::Second => i.paint(Role::Second).0,
            Tint::Third => i.paint(Role::Third).0,
            Tint::Line => i.paint(Role::Line).0,
            Tint::Own(c) => i.paint(Role::Fixed(c)).0,
        }
    };
    let (fill, line) = (paint(p.fill), paint(p.stroke));
    format!(" fill=\"{fill}\" fill-opacity=\"{}\"{}", num(p.fill_opacity), stroke(p, &line))
}

fn nearest(tints: &[(Rgb, Tint)], c: Rgb) -> Option<Tint> {
    tints.iter().min_by_key(|t| import::difference(t.0, c)).map(|t| t.1)
}

fn by_area(a: &Custom, c: Rgb) -> Tint {
    let dark = |c: Rgb| c.luminance() < 0.02;
    if a.colors.len() > 1 && dark(c) {
        return Tint::Line;
    }
    match a.colors.iter().filter(|x| !dark(**x)).position(|x| *x == c) {
        Some(1) => Tint::Second,
        Some(2) => Tint::Third,
        _ => Tint::First,
    }
}
