//! The charge library: lions, eagles, stars, crosses…
//!
//! Three kinds of art share one renderer: the drawn collection ([`library`]), shapes computed from
//! parameters ([`parametric`]) and the user's imports ([`custom`]). Art is a list of outlines with
//! *roles* instead of colours; a [`Look`] decides what the roles are painted with.

mod custom;
mod demi;
mod inks;
mod library;
mod parametric;
mod search;
mod used;

use crate::color::{Ink, Rgb};
use crate::geom::{boolean, BoolOp};
use crate::model::{ChargeParams, Document, Fill, Stroke};
use crate::render::{Ctx, Place};
use crate::svg::{d, matrix, num, parse_d};
use inks::{Habit, Inks};
use kurbo::{BezPath, Rect, Shape as _};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub use custom::text_key;
pub use demi::halves;
pub use parametric::Range;
pub use search::search;
pub use used::{credits_of, non_commercial, share_alike, used};

/// How to draw a charge.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub charge: &'a str,
    pub fill: &'a Fill,
    pub second: Option<Ink>,
    pub third: Option<Ink>,
    pub proper: bool,
    pub detail: bool,
    pub outline: &'a Stroke,
    pub params: ChargeParams,
}

impl<'a> Look<'a> {
    /// A detailed charge without outline, second colours chosen automatically.
    pub fn new(charge: &'a str, fill: &'a Fill) -> Look<'a> {
        static NO_OUTLINE: Stroke = Stroke { ink: Ink::Custom(Rgb(0, 0, 0)), width: 0.0 };
        Look {
            charge,
            fill,
            second: None,
            third: None,
            proper: false,
            detail: true,
            outline: &NO_OUTLINE,
            params: ChargeParams::default(),
        }
    }
}

/// Which parameters a charge has: their names, defaults and limits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    pub points: Option<Range<u32>>,
    pub inner: Option<Range<f64>>,
    /// Can have a hole; the value is the default.
    pub pierced: Option<bool>,
}

/// Parameters of a charge; none for charges that are not parametric.
pub fn controls(id: &str) -> Controls {
    parametric::find(id).map_or_else(Controls::default, |d| Controls { points: d.points, inner: d.inner, pierced: d.pierced })
}

/// Catalogue entry.
#[derive(Clone, Debug)]
pub struct ChargeInfo {
    pub id: String,
    pub name: String,
    pub group: String,
    /// Extra search words, space separated.
    pub tags: String,
    /// Blazon phrase, singular and plural: "lion rampant" / "lions rampant".
    pub blazon: String,
    pub plural: String,
    /// How many colours the art distinguishes, 1..=3.
    pub colors: u8,
    /// Has natural colours for "proper".
    pub proper: bool,
    /// Uses [`ChargeParams`].
    pub parametric: bool,
    pub author: String,
    pub source: String,
    /// Short licence name ("CC0", "CC BY 3.0", "CC BY-NC-SA 3.0", "own work").
    pub license: String,
    /// Whether the licence allows commercial use.
    pub commercial: bool,
}

impl ChargeInfo {
    /// Whether what is made from it has to be shared on the same terms.
    pub fn shares_alike(&self) -> bool {
        ["-SA", "GFDL", "Free Art"].iter().any(|l| self.license.contains(l))
    }
}

/// What an outline is painted with.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Role {
    None,
    Main,
    Second,
    Third,
    /// Engraved lines: a dark relative of the main colour.
    Line,
    /// Eyes and teeth.
    White,
    /// A plane turned to the light; a translucent tint over whatever is beneath.
    Light,
    /// A plane turned away from the light.
    Shade,
    Fixed(Rgb),
}

#[derive(Clone, Debug)]
pub(crate) struct Shape {
    pub d: Cow<'static, str>,
    pub fill: Role,
    pub alpha: f64,
    /// Width of the ink line around it in art units; 0 = none.
    pub stroke: f64,
    pub even_odd: bool,
    /// The outline of something below: dropped in styles without outlines.
    pub edge: bool,
}

/// Art ready to be painted.
#[derive(Debug)]
pub(crate) struct Drawn {
    pub bbox: Rect,
    pub shapes: Vec<Shape>,
    silhouette: OnceLock<String>,
    cut: Option<demi::Cut>,
}

impl Drawn {
    pub fn new(bbox: Rect, shapes: Vec<Shape>) -> Drawn {
        Drawn { bbox, shapes, silhouette: OnceLock::new(), cut: None }
    }

    /// Everything the art covers, minus the second-colour areas that lie on top of it (windows,
    /// eyes, tongues), so that it stays legible in one colour.
    fn silhouette(&self) -> &str {
        self.silhouette.get_or_init(|| {
            let mut solid = BezPath::new();
            for s in &self.shapes {
                let p = parse_d(&s.d);
                let on_top = match s.fill {
                    Role::Second | Role::Third | Role::White | Role::Fixed(_) => {
                        let shared = boolean(&p, &solid, BoolOp::Intersect).area().abs();
                        shared > 0.6 * boolean(&p, &p, BoolOp::Union).area().abs()
                    }
                    Role::Main | Role::Line => false,
                    _ => continue,
                };
                solid = boolean(&solid, &p, if on_top { BoolOp::Subtract } else { BoolOp::Union });
            }
            d(&solid)
        })
    }
}

enum Body {
    Library(library::Record),
    Parametric(&'static parametric::Def),
}

struct Catalogue {
    infos: Vec<ChargeInfo>,
    bodies: Vec<Body>,
    index: HashMap<String, usize>,
}

fn catalogue() -> &'static Catalogue {
    static CATALOGUE: OnceLock<Catalogue> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        let mut entries: Vec<(ChargeInfo, Body)> =
            parametric::all().map(|p| (p.info(), Body::Parametric(p))).collect();
        let own: Vec<String> = entries.iter().map(|e| e.0.id.clone()).collect();
        entries.extend(library::load().into_iter().filter(|(i, _)| !own.contains(&i.id)).map(|(i, r)| (i, Body::Library(r))));
        // Stable: within a group, the order of the tables is kept.
        entries.sort_by_key(|(i, _)| search::group_rank(&i.group));
        let (infos, bodies): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
        let index = infos.iter().enumerate().map(|(i, c)| (c.id.clone(), i)).collect();
        Catalogue { infos, bodies, index }
    })
}

pub fn all() -> &'static [ChargeInfo] {
    &catalogue().infos
}

pub fn get(id: &str) -> Option<&'static ChargeInfo> {
    let c = catalogue();
    c.index.get(id).map(|&i| &c.infos[i])
}

/// Group headings in the order pickers should show them.
pub fn groups() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = all().iter().map(|c| c.group.as_str()).collect();
    v.dedup();
    v
}

/// Attribution lines for the given charges, one per author and licence; own work is left out.
pub fn credits<'a>(ids: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut by: std::collections::BTreeMap<(&str, &str), Vec<&str>> = Default::default();
    for c in ids.into_iter().filter_map(get).filter(|c| c.license != "own work") {
        let names = by.entry((&c.author, &c.license)).or_default();
        if !names.contains(&c.name.as_str()) {
            names.push(&c.name);
        }
    }
    by.into_iter().map(|((author, license), names)| format!("{} by {author} ({license})", names.join(", "))).collect()
}

/// Library or computed art for an id; unknown ids give a plain star.
enum Art {
    Shared(&'static library::Record),
    Computed(Arc<Drawn>),
}

impl Art {
    fn drawn(&self) -> &Drawn {
        match self {
            Art::Shared(r) => r.drawn(),
            Art::Computed(d) => d,
        }
    }
}

fn art(id: &str, params: &ChargeParams) -> Art {
    let c = catalogue();
    match c.index.get(id).map(|&i| &c.bodies[i]) {
        Some(Body::Library(r)) if params.demi && halves(id) => Art::Computed(remembered(format!("demi:{id}"), || demi::cut(r.drawn()))),
        Some(Body::Library(r)) => Art::Shared(r),
        Some(Body::Parametric(def)) => Art::Computed(computed(def, params)),
        None => Art::Computed(computed(parametric::fallback(), params)),
    }
}

fn computed(def: &'static parametric::Def, params: &ChargeParams) -> Arc<Drawn> {
    remembered(format!("{}:{params:?}", def.id), || def.draw(params))
}

/// Computed art is kept, because a semy field asks for the same star hundreds of times.
fn remembered(key: String, make: impl FnOnce() -> Drawn) -> Arc<Drawn> {
    static CACHE: Mutex<Option<HashMap<String, Arc<Drawn>>>> = Mutex::new(None);
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() > 400 {
        map.clear();
    }
    map.entry(key).or_insert_with(|| Arc::new(make())).clone()
}

/// Width / height of the charge's art. 1.0 for unknown charges.
pub fn aspect(doc: &Document, id: &str, params: &ChargeParams) -> f64 {
    if let Some(key) = id.strip_prefix("custom:") {
        return doc.assets.get(key).and_then(custom::art).map_or(1.0, |a| ratio(a.bbox));
    }
    match art(id, params) {
        Art::Shared(r) => r.aspect(),
        Art::Computed(d) => ratio(d.bbox),
    }
}

/// Outlines of everything painted in the art, and the box they lie in, in art coordinates: for
/// telling clicks on the charge from clicks beside it. `None` for imported art and unknown ids.
pub fn outlines(id: &str, params: &ChargeParams) -> Option<(Rect, Vec<kurbo::BezPath>)> {
    get(id)?;
    let art = art(id, params);
    let drawn = art.drawn();
    if drawn.cut.is_some() {
        return Some((drawn.bbox, vec![crate::svg::parse_d(drawn.silhouette())]));
    }
    let solid = drawn.shapes.iter().filter(|s| s.fill != Role::None);
    Some((drawn.bbox, solid.map(|s| crate::svg::parse_d(&s.d)).collect()))
}

fn ratio(b: Rect) -> f64 {
    (b.width() / b.height().max(1e-9)).clamp(0.01, 100.0)
}

/// Draws one copy. `field_unit` is the unit of the field it sits on. The art is defined once per
/// look and placed with `<use>`, so many copies stay cheap.
pub fn draw(ctx: &mut Ctx, look: &Look, place: &Place, field_unit: f64) -> String {
    let ok = [place.center.x, place.center.y, place.size, place.stretch, place.rotate].iter().all(|v| v.is_finite());
    if !ok || place.size <= 0.0 || place.stretch == 0.0 {
        return String::new();
    }
    if let Some(key) = look.charge.strip_prefix("custom:") {
        let doc = ctx.doc;
        return match doc.assets.get(key).and_then(custom::art) {
            Some(a) => custom::draw(ctx, look, &a, &doc.assets[key], place, field_unit),
            None => String::new(),
        };
    }
    let art = art(look.charge, &look.params);
    let info = get(look.charge).unwrap_or(&all()[0]);
    let habit = match &art {
        Art::Shared(r) => Habit { natural: &r.natural, suggested: r.suggested },
        Art::Computed(_) => match (parametric::find(&info.id), catalogue().index.get(&info.id).map(|&i| &catalogue().bodies[i])) {
            (Some(p), _) => Habit { natural: p.natural, suggested: p.suggested },
            (_, Some(Body::Library(r))) => Habit { natural: &r.natural, suggested: r.suggested },
            _ => Habit::default(),
        },
    };
    let drawn = art.drawn();
    let scale = place.size / drawn.bbox.width().max(drawn.bbox.height());
    let inks = Inks::new(ctx, look, &info.group, &habit, field_unit / scale);
    let outline = outline_attrs(ctx, look.outline, field_unit / scale);
    let clip = drawn.cut.as_ref().map(|c| ctx.def(&format!("cut:{}", c.clip), |id| format!("<clipPath id=\"{id}\"><path d=\"{}\"/></clipPath>", c.clip)));
    let key = format!("charge:{}:{:?}:{}:{outline}:{}", info.id, look.params, look.detail, inks.key());
    let id = ctx.def(&key, |id| {
        let mut body = if look.detail { painted(drawn, &inks) } else { flat(drawn, &inks) };
        if let (Some(cut), Some(clip), true) = (&drawn.cut, &clip, look.detail) {
            let edge = if inks.weight > 0.0 { format!("<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>", cut.edge, inks.paint(Role::Main).1.css(), num(9.0 * inks.weight)) } else { String::new() };
            body = format!("<g clip-path=\"url(#{clip})\">{body}</g>{edge}");
        }
        let rim = if outline.is_empty() { String::new() } else { format!("<path d=\"{}\"{outline}/>", drawn.silhouette()) };
        format!("<g id=\"{id}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{rim}{body}</g>")
    });
    place_def(&id, place, drawn.bbox)
}

pub(crate) fn place_def(id: &str, place: &Place, bbox: Rect) -> String {
    format!("<use xlink:href=\"#{id}\" transform=\"{}\"/>", matrix(place.affine(bbox)))
}

/// The widest outline, as a fraction of the field unit.
pub const MOST_OUTLINE: f64 = 0.1;

/// Attributes of the contrasting rim behind the art, or nothing. `unit`: field unit in art units.
fn outline_attrs(ctx: &Ctx, s: &Stroke, unit: f64) -> String {
    if !(s.width > 0.0) {
        return String::new();
    }
    let c = crate::style::tone(ctx, s.ink);
    // Centred on the edge, so half of it shows.
    let w = 2.0 * s.width.min(MOST_OUTLINE) * unit;
    format!(" fill=\"{c}\" stroke=\"{c}\" stroke-width=\"{}\"", num(w))
}

fn flat(art: &Drawn, inks: &Inks) -> String {
    format!("<path d=\"{}\" fill=\"{}\"/>", art.silhouette(), inks.main)
}

fn painted(art: &Drawn, inks: &Inks) -> String {
    let mut out = String::with_capacity(art.shapes.iter().map(|s| s.d.len() + 60).sum());
    for s in &art.shapes {
        let (fill, line) = inks.paint(s.fill);
        if fill == "none" && s.stroke <= 0.0 {
            continue;
        }
        out.push_str(&format!("<path d=\"{}\" fill=\"{fill}\"", s.d));
        let alpha = s.alpha * inks.alpha(s.fill);
        if alpha < 0.999 && fill != "none" {
            out.push_str(&format!(" fill-opacity=\"{}\"", num(alpha)));
        }
        if s.even_odd {
            out.push_str(" fill-rule=\"evenodd\"");
        }
        if s.stroke > 0.0 {
            // Lines that are all there is to a shape stay visible in styles without outlines.
            let k = if s.fill == Role::None && !s.edge { inks.weight.max(0.6) } else { inks.weight };
            if k > 0.0 {
                out.push_str(&format!(" stroke=\"{line}\" stroke-width=\"{}\"", num(s.stroke * k)));
            }
        }
        out.push_str("/>");
    }
    out
}

#[cfg(test)]
mod tests;
