//! The user's own artwork, drawn from [`CustomArt`].

use super::{outline_attrs, place_def, Habit, Inks, Look};
use crate::color::Rgb;
use crate::import::{self, Paint};
use crate::model::CustomArt;
use crate::render::{Ctx, Place};
use crate::svg::{d, num};
use kurbo::{Rect, Shape as _};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};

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
    let mut h = DefaultHasher::new();
    c.body.hash(&mut h);
    let hash = h.finish();
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() > 64 && !map.contains_key(&hash) {
        map.clear();
    }
    map.entry(hash).or_insert_with(|| read(c, hash).map(Arc::new)).clone()
}

fn read(c: &CustomArt, hash: u64) -> Option<Custom> {
    let art = import::reread(&c.body)?;
    let bbox = art.bounds().filter(|b| b.width().max(b.height()) > 1e-6)?;
    let mut areas: Vec<(Rgb, f64)> = vec![];
    for p in &art.pieces {
        if let Paint::Solid(c) = p.fill {
            let a = p.path.area().abs();
            match areas.iter_mut().find(|x| x.0 == c) {
                Some(x) => x.1 += a,
                None => areas.push((c, a)),
            }
        }
    }
    areas.sort_by(|a, b| b.1.total_cmp(&a.1));
    Some(Custom { bbox, art, colors: areas.into_iter().map(|a| a.0).collect(), hash })
}

pub fn draw(ctx: &mut Ctx, look: &Look, a: &Custom, tintable: bool, place: &Place, field_unit: f64) -> String {
    let unit = field_unit * a.bbox.width().max(a.bbox.height()) / place.size;
    let outline = outline_attrs(ctx, look.outline, unit);
    let inks = (tintable || !look.detail).then(|| Inks::new(ctx, look, "", &Habit::default(), unit));
    let key = format!("custom:{}:{}:{outline}:{}", a.hash, look.detail, inks.as_ref().map(Inks::key).unwrap_or_default());
    let id = ctx.def(&key, |id| {
        let rim = if outline.is_empty() { String::new() } else { shapes(a, &|_| outline.clone()) };
        let body = match &inks {
            None => a.art.markup(id),
            Some(i) if look.detail => shapes(a, &|p| tint(a, i, p)),
            Some(i) => shapes(a, &|p| all_main(i, p)),
        };
        format!("<g id=\"{id}\">{rim}{body}</g>")
    });
    place_def(&id, place, a.bbox)
}

fn shapes(a: &Custom, attrs: &dyn Fn(&import::Piece) -> String) -> String {
    a.art
        .pieces
        .iter()
        .map(|p| {
            let rule = if p.even_odd { " fill-rule=\"evenodd\"" } else { "" };
            format!("<path d=\"{}\"{rule}{}/>", d(&p.path), attrs(p))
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

/// Recolours by area: the largest colour becomes the main one, near-black turns into line colour.
fn tint(a: &Custom, i: &Inks, p: &import::Piece) -> String {
    use super::Role::*;
    let many = a.colors.len() > 1;
    let role = |c: Rgb| {
        if many && c.luminance() < 0.02 {
            return Line;
        }
        match a.colors.iter().filter(|x| x.luminance() >= 0.02).position(|x| *x == c) {
            Some(1) => Second,
            Some(2) => Third,
            _ => Main,
        }
    };
    let paint = |p: Paint| match p {
        Paint::None => "none".to_string(),
        Paint::Solid(c) => i.paint(role(c)).0,
        Paint::Gradient(_) => i.main.clone(),
    };
    format!(" fill=\"{}\" fill-opacity=\"{}\"{}", paint(p.fill), num(p.fill_opacity), stroke(p, &paint(p.stroke)))
}
