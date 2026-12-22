//! A picture as separate pieces of markup that are laid on one another, and the memory that lets
//! only those pieces be made again that a change to the design touches.
//!
//! Ids of definitions are digests of what they define. Equal markup therefore looks the same
//! wherever and whenever it was made, and its digest can stand for its picture.

use crate::geom::Geom;
use crate::svg::{num, references};
use crate::util::Digest;
use kurbo::{Affine, BezPath, PathEl, Point, Rect};
use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

/// A gradient, pattern, filter, clip path or group for `<use>`.
#[derive(Debug)]
pub struct Def {
    pub id: String,
    pub markup: String,
}

/// Markup that needs nothing but its own definitions.
#[derive(Debug)]
pub struct Art {
    pub markup: String,
    /// Digest of the markup, and so of everything it refers to.
    pub key: u128,
    /// All definitions it needs, also indirectly.
    pub defs: Vec<Arc<Def>>,
}

#[derive(Clone, Debug)]
pub enum Node {
    Art(Arc<Art>),
    /// Things that are drawn together before something is done to them.
    Group(Effect, Vec<Node>),
}

/// What is done to a group. The strings are ids of definitions.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    None,
    Clip(String),
    Filter(String),
    /// A filter that lays the group on its shadow, and another that gives the shadow alone. The
    /// shadow depends only on the outline.
    Shadow { both: String, alone: String },
    /// The last so many of the group are light that falls on the others, and only there. SVG has
    /// no simple words for this, so there it also falls beside them.
    Lit(usize),
}

/// A whole picture.
#[derive(Clone, Debug)]
pub struct Scene {
    pub view: Rect,
    pub title: String,
    /// Back to front.
    pub nodes: Vec<Node>,
    /// Definitions that effects use.
    pub defs: HashMap<String, Arc<Def>>,
}

impl Scene {
    /// The self-contained SVG.
    pub fn svg(&self) -> String {
        fn collect<'a>(s: &'a Scene, nodes: &'a [Node], seen: &mut HashSet<&'a str>, out: &mut Vec<&'a Def>) {
            let mut add = |d: &'a Arc<Def>| {
                if seen.insert(&d.id) {
                    out.push(d);
                }
            };
            for n in nodes {
                match n {
                    Node::Art(a) => a.defs.iter().for_each(&mut add),
                    Node::Group(e, _) => e.id().and_then(|id| s.defs.get(id)).into_iter().for_each(&mut add),
                }
            }
            for n in nodes {
                if let Node::Group(_, inner) = n {
                    collect(s, inner, seen, out);
                }
            }
        }
        let mut defs = vec![];
        collect(self, &self.nodes, &mut HashSet::new(), &mut defs);
        let mut out = head(self.view);
        out.reserve(defs.iter().map(|d| d.markup.len()).sum::<usize>() + 4096);
        if !self.title.is_empty() {
            out.push_str("<title>");
            out.push_str(&crate::svg::esc(&self.title));
            out.push_str("</title>");
        }
        out.push_str("<defs>");
        defs.iter().for_each(|d| out.push_str(&d.markup));
        out.push_str("</defs>");
        write(&self.nodes, &mut out);
        out.push_str("</svg>");
        out
    }

    /// An SVG of a group that has the definition with this id as its `clip-path` or `filter`, with
    /// something large in it. For drawing what the effect does to other things. User units are
    /// document coordinates.
    pub fn effect_svg(&self, attribute: &str, id: &str) -> String {
        let def = self.defs.get(id).map_or("", |d| d.markup.as_str());
        let r = self.view.inflate(self.view.width(), self.view.height());
        let mut out = head(PLAIN);
        out.push_str(&format!(
            "<defs>{def}</defs><g {attribute}=\"url(#{id})\"><path d=\"M{} {}H{}V{}H{}Z\"/></g></svg>",
            num(r.x0), num(r.y0), num(r.x1), num(r.y1), num(r.x0)
        ));
        out
    }
}

/// A view in which user units are document coordinates.
const PLAIN: Rect = Rect::new(0.0, 0.0, 1000.0, 1000.0);

impl Art {
    /// The piece as an SVG of its own, whose user units are document coordinates. The view is
    /// always the same and says nothing about the size of the piece.
    pub fn svg(&self) -> String {
        let mut out = head(PLAIN);
        out.reserve(self.defs.iter().map(|d| d.markup.len()).sum::<usize>() + self.markup.len() + 32);
        out.push_str("<defs>");
        self.defs.iter().for_each(|d| out.push_str(&d.markup));
        out.push_str("</defs>");
        out.push_str(&self.markup);
        out.push_str("</svg>");
        out
    }
}

impl Effect {
    pub fn id(&self) -> Option<&str> {
        match self {
            Effect::None | Effect::Lit(_) => None,
            Effect::Clip(id) | Effect::Filter(id) | Effect::Shadow { both: id, .. } => Some(id),
        }
    }
}

/// Markup of nodes without their definitions.
pub fn write(nodes: &[Node], out: &mut String) {
    for n in nodes {
        let (effect, inner) = match n {
            Node::Art(a) => {
                out.push_str(&a.markup);
                continue;
            }
            Node::Group(e, inner) => (e, inner),
        };
        let attribute = match effect {
            Effect::None | Effect::Lit(_) => {
                write(inner, out);
                continue;
            }
            Effect::Clip(_) => "clip-path",
            Effect::Filter(_) | Effect::Shadow { .. } => "filter",
        };
        out.push_str(&format!("<g {attribute}=\"url(#{})\">", effect.id().unwrap_or_default()));
        write(inner, out);
        out.push_str("</g>");
    }
}

fn head(view: Rect) -> String {
    let (x, y, w, h) = (num(view.x0), num(view.y0), num(view.width()), num(view.height()));
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         viewBox=\"{x} {y} {w} {h}\" width=\"{w}\" height=\"{h}\">"
    )
}

/// The definitions that markup needs, those needed by others first.
pub(crate) fn needed(markup: &str, known: &HashMap<String, Arc<Def>>) -> Vec<Arc<Def>> {
    fn add<'a>(markup: &'a str, known: &'a HashMap<String, Arc<Def>>, seen: &mut HashSet<&'a str>, out: &mut Vec<Arc<Def>>) {
        for id in references(markup) {
            if let (Some(d), true) = (known.get(id), !seen.contains(id)) {
                seen.insert(id);
                add(&d.markup, known, seen, out);
                out.push(d.clone());
            }
        }
    }
    let mut out = vec![];
    add(markup, known, &mut HashSet::new(), &mut out);
    out
}

/// Markup cut into pieces where that lets a change leave more of it alone: objects with a filter
/// of their own, and light that mixes with what lies below.
pub(crate) fn pieces(markup: &str, known: &HashMap<String, Arc<Def>>) -> Vec<Node> {
    let mut runs: Vec<(bool, String)> = vec![];
    for e in crate::svg::elements(markup) {
        let tag = &e[..e.find('>').unwrap_or(e.len())];
        let apart = tag.contains("filter=\"") || tag.contains("mix-blend-mode");
        match runs.last_mut() {
            Some((false, run)) if !apart => run.push_str(e),
            _ => runs.push((apart, e.into())),
        }
    }
    runs.into_iter().map(|(_, markup)| Node::Art(Arc::new(Art { key: Digest::of(&markup), defs: needed(&markup, known), markup }))).collect()
}

/// Something that a piece of a picture is made from. All of it has to go into the digest: what is
/// left out would leave the piece as it was when it changes.
pub trait Input {
    fn digest(&self, d: &mut Digest);
}

/// Remembers pieces of earlier pictures. Copies share their memory.
#[derive(Clone, Default)]
pub struct Memo(Arc<Mutex<Shelf>>);

#[derive(Default)]
struct Shelf {
    held: HashMap<u128, Held>,
    bytes: usize,
    turn: u64,
}

struct Held {
    value: Arc<dyn Any + Send + Sync>,
    bytes: usize,
    used: u64,
}

/// Most that is remembered, in bytes of markup.
const MOST: usize = if cfg!(target_pointer_width = "32") { 24 << 20 } else { 96 << 20 };

impl Memo {
    fn shelf(&self) -> std::sync::MutexGuard<'_, Shelf> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn get<T: Send + Sync + 'static>(&self, key: u128) -> Option<Arc<T>> {
        let mut s = self.shelf();
        let turn = s.turn;
        let held = s.held.get_mut(&key)?;
        held.used = turn;
        held.value.clone().downcast().ok()
    }

    pub(crate) fn put<T: Send + Sync + 'static>(&self, key: u128, value: Arc<T>, bytes: usize) {
        let mut s = self.shelf();
        let used = s.turn;
        s.bytes += bytes;
        if let Some(old) = s.held.insert(key, Held { value, bytes, used }) {
            s.bytes -= old.bytes;
        }
    }

    /// Starts another picture, and forgets what has not been used for longest if there is too much.
    pub(crate) fn turn(&self) {
        let mut s = self.shelf();
        s.turn += 1;
        if s.bytes > MOST {
            let mut ages: Vec<(u64, usize)> = s.held.values().map(|h| (h.used, h.bytes)).collect();
            ages.sort_unstable();
            let mut excess = s.bytes - MOST / 2;
            let limit = ages.iter().find(|(_, b)| {
                excess = excess.saturating_sub(*b);
                excess == 0
            });
            let limit = limit.map_or(u64::MAX, |a| a.0);
            s.held.retain(|_, h| h.used > limit);
            s.bytes = s.held.values().map(|h| h.bytes).sum();
        }
    }
}

// How the building blocks of pieces go into a digest.

impl<T: Input + ?Sized> Input for &T {
    fn digest(&self, d: &mut Digest) {
        (**self).digest(d);
    }
}

impl<T: Input> Input for [T] {
    fn digest(&self, d: &mut Digest) {
        d.number(self.len() as u64);
        self.iter().for_each(|v| v.digest(d));
    }
}

impl<T: Input> Input for Option<T> {
    fn digest(&self, d: &mut Digest) {
        d.number(self.is_some() as u64);
        if let Some(v) = self {
            v.digest(d);
        }
    }
}

impl Input for str {
    fn digest(&self, d: &mut Digest) {
        d.text(self);
    }
}

impl Input for f64 {
    fn digest(&self, d: &mut Digest) {
        d.float(*self);
    }
}

impl Input for usize {
    fn digest(&self, d: &mut Digest) {
        d.number(*self as u64);
    }
}

impl Input for Point {
    fn digest(&self, d: &mut Digest) {
        d.float(self.x);
        d.float(self.y);
    }
}

impl Input for Rect {
    fn digest(&self, d: &mut Digest) {
        [self.x0, self.y0, self.x1, self.y1].iter().for_each(|v| d.float(*v));
    }
}

impl Input for Affine {
    fn digest(&self, d: &mut Digest) {
        self.as_coeffs().iter().for_each(|v| d.float(*v));
    }
}

impl Input for BezPath {
    fn digest(&self, d: &mut Digest) {
        d.number(self.elements().len() as u64);
        for el in self.elements() {
            let (kind, points): (u64, [Option<Point>; 3]) = match *el {
                PathEl::MoveTo(a) => (0, [Some(a), None, None]),
                PathEl::LineTo(a) => (1, [Some(a), None, None]),
                PathEl::QuadTo(a, b) => (2, [Some(a), Some(b), None]),
                PathEl::CurveTo(a, b, c) => (3, [Some(a), Some(b), Some(c)]),
                PathEl::ClosePath => (4, [None; 3]),
            };
            d.number(kind);
            points.iter().flatten().for_each(|p| p.digest(d));
        }
    }
}

impl Input for Geom {
    fn digest(&self, d: &mut Digest) {
        // The polygons are the path once more.
        let Geom { path, rect, center, unit, polys: _ } = self;
        path.digest(d);
        rect.digest(d);
        center.digest(d);
        unit.digest(d);
    }
}
