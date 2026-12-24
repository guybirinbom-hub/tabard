//! Importing the user's own SVG artwork.
//!
//! Nothing of the source markup survives: the file is read into a flat list of painted outlines
//! ([`Art`]) and written again from scratch. Scripts, links, text, images and anything else unknown
//! simply have no representation. Artwork stored in documents goes through the same reader before it
//! is drawn, so a hand-edited file cannot smuggle markup into the output.

use crate::color::Rgb;
use crate::model::{CustomArt, Tint};
use crate::svg::{d, matrix, num};
use kurbo::{Affine, BezPath, Circle, Ellipse, Point, Rect, RoundedRect, RoundedRectRadii, Shape, Vec2};
use roxmltree::{Document as Xml, Node, ParsingOptions};
use std::collections::HashMap;

const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_DEPTH: usize = 48;
const MAX_NODES: u32 = 60_000;
/// Limits on what `<use>` can multiply a small file into.
const MAX_PIECES: usize = 8_000;
const MAX_VISITS: usize = 80_000;
const MAX_SEGMENTS: usize = 400_000;
/// Imported art is scaled so that its longer side has this length.
const SIZE: f64 = 1000.0;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Paint {
    #[default]
    None,
    Solid(Rgb),
    /// Index into [`Art::gradients`].
    Gradient(usize),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Gradient {
    pub radial: bool,
    /// x1 y1 x2 y2, or cx cy r fx fy.
    pub coords: [f64; 5],
    pub transform: Affine,
    pub spread: &'static str,
    pub stops: Vec<(f64, Rgb, f64)>,
}

/// One outline with its paint, in the coordinates of the whole artwork.
#[derive(Clone, PartialEq, Debug)]
pub struct Piece {
    pub path: BezPath,
    pub fill: Paint,
    pub fill_opacity: f64,
    pub even_odd: bool,
    pub stroke: Paint,
    pub stroke_opacity: f64,
    pub stroke_width: f64,
    pub cap: &'static str,
    pub join: &'static str,
    /// Indices into [`Art::clips`]; all of them apply.
    pub clips: Vec<usize>,
}

impl Piece {
    pub fn stroked(&self) -> bool {
        self.stroke != Paint::None && self.stroke_width > 0.0
    }

    pub fn bounds(&self) -> Rect {
        let m = if self.stroked() { self.stroke_width / 2.0 } else { 0.0 };
        self.path.bounding_box().inflate(m, m)
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Art {
    pub pieces: Vec<Piece>,
    pub gradients: Vec<Gradient>,
    pub clips: Vec<BezPath>,
    /// The file also has text or pictures, which cannot be brought in.
    pub skipped: bool,
}

impl Art {
    pub fn bounds(&self) -> Option<Rect> {
        self.pieces
            .iter()
            .map(|p| p.clips.iter().filter_map(|&c| self.clips.get(c)).fold(p.bounds(), |b, c| b.intersect(c.bounding_box())))
            .filter(|b| b.is_finite())
            .reduce(|a, b| a.union(b))
    }

    /// The colour a paint amounts to; the middle of a gradient.
    pub fn color_of(&self, p: Paint) -> Option<Rgb> {
        match p {
            Paint::None => None,
            Paint::Solid(c) => Some(c),
            Paint::Gradient(i) => {
                let stops = &self.gradients.get(i)?.stops;
                stops.get(stops.len() / 2).map(|s| s.1)
            }
        }
    }

    /// Colours with the area each one covers, largest first. Hidden parts count as well.
    pub fn colors(&self) -> Vec<(Rgb, f64)> {
        let mut areas: Vec<(Rgb, f64)> = vec![];
        let mut add = |c: Option<Rgb>, area: f64| {
            let (Some(c), true) = (c, area.is_finite()) else { return };
            match areas.iter_mut().find(|x| x.0 == c) {
                Some(x) => x.1 += area,
                None => areas.push((c, area)),
            }
        };
        for p in &self.pieces {
            add(self.color_of(p.fill), p.path.area().abs());
            if p.stroked() {
                add(self.color_of(p.stroke), p.path.perimeter(1.0) * p.stroke_width);
            }
        }
        areas.sort_by(|a, b| b.1.total_cmp(&a.1));
        areas
    }

    pub fn transform(&mut self, a: Affine) {
        let k = scale_of(a);
        for p in &mut self.pieces {
            p.path = a * std::mem::take(&mut p.path);
            p.stroke_width *= k;
        }
        for g in &mut self.gradients {
            g.transform = a * g.transform;
        }
        for c in &mut self.clips {
            *c = a * std::mem::take(c);
        }
    }

    /// Writes the art as SVG markup. `prefix` makes element ids unique within the document.
    pub fn markup(&self, prefix: &str) -> String {
        let mut s = String::new();
        for (i, g) in self.gradients.iter().enumerate() {
            s.push_str(&gradient_markup(g, &format!("{prefix}g{i}")));
        }
        s.push_str(&self.clip_paths(prefix));
        for p in &self.pieces {
            s.push_str(&clipped(p, prefix, &piece_markup(p, prefix)));
        }
        s
    }

    /// Definitions that [`clipped`] refers to.
    pub fn clip_paths(&self, prefix: &str) -> String {
        let one = |(i, c)| format!("<clipPath id=\"{prefix}c{i}\"><path d=\"{}\"/></clipPath>", d(c));
        self.clips.iter().enumerate().map(one).collect()
    }
}

/// Markup for a piece within the clip paths that apply to it.
pub fn clipped(p: &Piece, prefix: &str, markup: &str) -> String {
    let open: String = p.clips.iter().map(|c| format!("<g clip-path=\"url(#{prefix}c{c})\">")).collect();
    format!("{open}{markup}{}", "</g>".repeat(p.clips.len()))
}

fn paint_markup(p: Paint, prefix: &str) -> String {
    match p {
        Paint::None => "none".into(),
        Paint::Solid(c) => c.css(),
        Paint::Gradient(i) => format!("url(#{prefix}g{i})"),
    }
}

fn piece_markup(p: &Piece, prefix: &str) -> String {
    let mut s = format!("<path d=\"{}\" fill=\"{}\"", d(&p.path), paint_markup(p.fill, prefix));
    if p.fill_opacity < 0.999 {
        s.push_str(&format!(" fill-opacity=\"{}\"", num(p.fill_opacity)));
    }
    if p.even_odd {
        s.push_str(" fill-rule=\"evenodd\"");
    }
    // Always written, because the art may be placed inside a group that has a stroke.
    s.push_str(&format!(" stroke=\"{}\"", if p.stroked() { paint_markup(p.stroke, prefix) } else { "none".into() }));
    if p.stroked() {
        s.push_str(&format!(
            " stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",
            num(p.stroke_width), p.cap, p.join
        ));
        if p.stroke_opacity < 0.999 {
            s.push_str(&format!(" stroke-opacity=\"{}\"", num(p.stroke_opacity)));
        }
    }
    s + "/>"
}

fn gradient_markup(g: &Gradient, id: &str) -> String {
    let c = g.coords.map(num);
    let stops: String = g
        .stops
        .iter()
        .map(|(o, c, a)| {
            format!("<stop offset=\"{}\" stop-color=\"{c}\" stop-opacity=\"{}\"/>", num(*o), num(*a))
        })
        .collect();
    let (tag, geo) = if g.radial {
        ("radialGradient", format!("cx=\"{}\" cy=\"{}\" r=\"{}\" fx=\"{}\" fy=\"{}\"", c[0], c[1], c[2], c[3], c[4]))
    } else {
        ("linearGradient", format!("x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"", c[0], c[1], c[2], c[3]))
    };
    format!(
        "<{tag} id=\"{id}\" gradientUnits=\"userSpaceOnUse\" {geo} spreadMethod=\"{}\" gradientTransform=\"{}\">{stops}</{tag}>",
        g.spread, matrix(g.transform)
    )
}

/// Rough visual difference between two colours, 0..=765.
pub fn difference(a: Rgb, b: Rgb) -> u32 {
    [(a.0, b.0), (a.1, b.1), (a.2, b.2)].iter().map(|(a, b)| u32::from(a.abs_diff(*b))).sum()
}

/// The main colours of stored artwork with their share of its area, largest first. Similar colours
/// (the shades of a gradient, say) count as one; at most `max` are given.
pub fn main_colors(art: &CustomArt, max: usize) -> Vec<(Rgb, f64)> {
    let all = reread(&art.body).map(|a| a.colors()).unwrap_or_default();
    let total = all.iter().map(|c| c.1).sum::<f64>().max(1e-9);
    let mut out: Vec<(Rgb, f64)> = vec![];
    for (c, area) in all {
        match out.iter_mut().find(|o| difference(o.0, c) < 60) {
            Some(o) => o.1 += area / total,
            None => out.push((c, area / total)),
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.truncate(max);
    out
}

/// A first guess at recolouring: near-black is line work, the rest are the first, second and third
/// colour by area, and white stays white.
pub fn guess_tints(colors: &[(Rgb, f64)]) -> Vec<(Rgb, Tint)> {
    let mut order = [Tint::First, Tint::Second, Tint::Third].into_iter();
    let only_one = colors.len() == 1;
    colors
        .iter()
        .map(|&(c, _)| {
            let tint = match c.luminance() {
                l if l < 0.02 && !only_one => Tint::Line,
                l if l > 0.93 && !only_one => Tint::Own(c),
                _ => order.next().unwrap_or(Tint::Own(c)),
            };
            (c, tint)
        })
        .collect()
}

/// Reads an SVG file into sanitised artwork (no scripts, links, or external references).
pub fn svg(name: &str, data: &str) -> Result<CustomArt, String> {
    store(name, parse(data)?)
}

/// Brings artwork to standard size and writes it down for a document.
pub fn store(name: &str, mut art: Art) -> Result<CustomArt, String> {
    let b = art.bounds().filter(|b| b.width().max(b.height()) > 1e-6).ok_or("The artwork has no size.")?;
    let k = SIZE / b.width().max(b.height());
    art.transform(Affine::scale(k) * Affine::translate(-b.origin().to_vec2()));
    let name = name.trim().chars().filter(|c| !c.is_control()).take(80).collect::<String>();
    let body = art.markup("a");
    if body.len() > MAX_BYTES {
        return Err("The artwork is too detailed (the limit is 2 MB). Simplify it first.".into());
    }
    Ok(CustomArt {
        name: if name.is_empty() { "Imported art".into() } else { name },
        body: body.into(),
        bbox: (0.0, 0.0, b.width() * k, b.height() * k),
        ..Default::default()
    })
}

/// Reads stored artwork again; `None` when nothing drawable is left.
pub fn reread(body: &str) -> Option<Art> {
    parse(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\">{body}</svg>"
    ))
    .ok()
}

/// Whether stored artwork contains only markup that [`svg`] itself writes.
pub fn is_safe(body: &str) -> bool {
    let text = format!("<svg>{body}</svg>");
    let Ok(xml) = open(&text) else { return false };
    let safe = xml.root_element().descendants().skip(1).all(|n| {
        n.is_element()
            && matches!(n.tag_name().name(), "g" | "path" | "clipPath" | "linearGradient" | "radialGradient" | "stop")
            && n.attributes().all(|a| {
                let v = a.value();
                let local = !v.contains("url(") || v.starts_with("url(#");
                local && !a.name().starts_with("on") && !matches!(a.name(), "href" | "style" | "class")
            })
    });
    safe
}

fn open(data: &str) -> Result<Xml<'_>, String> {
    if nesting(data) > MAX_DEPTH * 2 {
        return Err("The file is nested too deeply.".into());
    }
    let opt = ParsingOptions { allow_dtd: true, nodes_limit: MAX_NODES };
    Xml::parse_with_options(data, opt).map_err(|e| match e {
        roxmltree::Error::NodesLimitReached => "The file has too many parts. Simplify it first.".into(),
        e => format!("This is not a valid SVG file: {e}"),
    })
}

/// Upper bound of element nesting, found without recursion so that it can guard the parser.
fn nesting(s: &str) -> usize {
    let b = s.as_bytes();
    let (mut depth, mut max) = (0usize, 0usize);
    let mut i = 0;
    while i < b.len() {
        match (b[i], b.get(i + 1)) {
            (b'<', Some(b'/')) => depth = depth.saturating_sub(1),
            (b'<', Some(b'!' | b'?')) => {}
            (b'<', _) => {
                depth += 1;
                max = max.max(depth);
            }
            (b'/', Some(b'>')) => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    max
}

/// Reads an SVG file into flat pieces, with all transforms applied.
pub fn parse(data: &str) -> Result<Art, String> {
    // A little slack for the wrapper that `reread` adds.
    if data.len() > MAX_BYTES + 200 {
        return Err("The file is too large (the limit is 2 MB). Simplify it or remove embedded images.".into());
    }
    let xml = open(data.trim_start_matches('\u{feff}').trim_start())?;
    let root = xml.root_element();
    if root.tag_name().name() != "svg" {
        return Err("This is not an SVG file: the outermost element should be <svg>.".into());
    }
    let mut r = Reader {
        ids: xml.descendants().filter_map(|n| n.attribute("id").map(|i| (i, n))).collect(),
        rules: xml.descendants().filter(|n| n.has_tag_name("style") || n.tag_name().name() == "style").flat_map(|n| css_rules(n.text().unwrap_or(""))).collect(),
        view: view_box(&root).map_or(Vec2::new(100.0, 100.0), |v| v.size().to_vec2()),
        art: Art::default(),
        visits: 0,
        segments: 0,
    };
    r.children(root, &State::default().apply(&r.props(&root)), 0)?;
    if r.art.pieces.is_empty() {
        return Err(if r.art.skipped {
            "Only text or images were found. Convert text to outlines (paths) and trace images first.".into()
        } else {
            "The file contains no shapes.".into()
        });
    }
    Ok(r.art)
}

/// Unresolved paint, as inherited.
#[derive(Clone, PartialEq, Debug)]
enum Source {
    None,
    Solid(Rgb, f64),
    Ref(String),
    Current,
}

/// Inherited properties.
#[derive(Clone, Debug)]
struct State {
    ctm: Affine,
    fill: Source,
    stroke: Source,
    color: (Rgb, f64),
    fill_opacity: f64,
    stroke_opacity: f64,
    opacity: f64,
    stroke_width: f64,
    even_odd: bool,
    cap: &'static str,
    join: &'static str,
    visible: bool,
    display: bool,
    clips: Vec<usize>,
}

impl Default for State {
    fn default() -> Self {
        State {
            ctm: Affine::IDENTITY,
            fill: Source::Solid(Rgb::BLACK, 1.0),
            stroke: Source::None,
            color: (Rgb::BLACK, 1.0),
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
            opacity: 1.0,
            stroke_width: 1.0,
            even_odd: false,
            cap: "butt",
            join: "miter",
            visible: true,
            display: true,
            clips: vec![],
        }
    }
}

type Props = HashMap<String, String>;

impl State {
    fn apply(&self, props: &Props) -> State {
        let mut s = self.clone();
        let get = |k: &str| props.get(k).map(|v| v.trim()).filter(|v| !v.is_empty() && *v != "inherit");
        let opacity = |v: &str| length(v, 1.0).map(|v| v.clamp(0.0, 1.0));
        if let Some(v) = get("color").and_then(color) {
            s.color = v;
        }
        if let Some(v) = get("fill").and_then(source) {
            s.fill = v;
        }
        if let Some(v) = get("stroke").and_then(source) {
            s.stroke = v;
        }
        if let Some(v) = get("fill-opacity").and_then(opacity) {
            s.fill_opacity = v;
        }
        if let Some(v) = get("stroke-opacity").and_then(opacity) {
            s.stroke_opacity = v;
        }
        if let Some(v) = get("opacity").and_then(opacity) {
            s.opacity *= v;
        }
        if let Some(v) = get("stroke-width").and_then(|v| length(v, 100.0)) {
            s.stroke_width = v.clamp(0.0, 1e6);
        }
        if let Some(v) = get("fill-rule") {
            s.even_odd = v == "evenodd";
        }
        match get("stroke-linecap") {
            Some("round") => s.cap = "round",
            Some("square") => s.cap = "square",
            Some("butt") => s.cap = "butt",
            _ => {}
        }
        match get("stroke-linejoin") {
            Some("round") => s.join = "round",
            Some("bevel") => s.join = "bevel",
            Some("miter") => s.join = "miter",
            _ => {}
        }
        if let Some(v) = get("visibility") {
            s.visible = v == "visible";
        }
        if get("display") == Some("none") {
            s.display = false;
        }
        if let Some(t) = get("transform") {
            s.ctm *= transform(t);
        }
        s
    }
}

struct Reader<'a, 'i> {
    ids: HashMap<&'a str, Node<'a, 'i>>,
    rules: Vec<Rule>,
    /// Size that percentages refer to.
    view: Vec2,
    art: Art,
    visits: usize,
    segments: usize,
}

impl<'a, 'i> Reader<'a, 'i> {
    /// Presentation attributes, then style rules by specificity, then the inline style.
    fn props(&self, n: &Node) -> Props {
        let mut p: Props = n
            .attributes()
            .filter(|a| a.namespace().is_none())
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect();
        let classes: Vec<&str> = n.attribute("class").unwrap_or("").split_whitespace().collect();
        let mut hits: Vec<&Rule> = self.rules.iter().filter(|r| r.matches(n, &classes)).collect();
        hits.sort_by_key(|r| r.weight());
        for r in hits {
            p.extend(r.props.iter().cloned());
        }
        p.extend(declarations(n.attribute("style").unwrap_or("")));
        p
    }

    fn children(&mut self, n: Node<'a, 'i>, s: &State, depth: usize) -> Result<(), String> {
        for c in n.children().filter(|c| c.is_element()) {
            self.node(c, s, depth + 1)?;
        }
        Ok(())
    }

    fn node(&mut self, n: Node<'a, 'i>, parent: &State, depth: usize) -> Result<(), String> {
        self.visits += 1;
        if depth > MAX_DEPTH {
            return Err("The file is nested too deeply.".into());
        }
        if self.visits > MAX_VISITS {
            return Err("The file is too complex. Simplify it first.".into());
        }
        let tag = n.tag_name().name();
        if matches!(tag, "text" | "image") {
            self.art.skipped |= parent.apply(&self.props(&n)).display;
        }
        if !matches!(tag, "g" | "a" | "svg" | "switch" | "use" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon") {
            return Ok(());
        }
        let props = self.props(&n);
        let mut s = parent.apply(&props);
        if !s.display {
            return Ok(());
        }
        if let Some(id) = props.get("clip-path").and_then(|v| local_url(v)) {
            self.clip(id, &mut s, depth);
        }
        match tag {
            "g" | "a" | "switch" => self.children(n, &s, depth),
            "svg" => {
                s.ctm *= self.viewport(&n);
                self.children(n, &s, depth)
            }
            "use" => self.reuse(n, s, depth),
            _ => match self.outline(&n) {
                Some(p) => self.piece(p, &s),
                None => Ok(()),
            },
        }
    }

    fn reuse(&mut self, n: Node<'a, 'i>, mut s: State, depth: usize) -> Result<(), String> {
        let href = n.attributes().find(|a| a.name() == "href").map(|a| a.value().trim());
        let Some(target) = href.and_then(|h| h.strip_prefix('#')).and_then(|i| self.ids.get(i).copied()) else {
            return Ok(());
        };
        s.ctm *= Affine::translate((self.len(&n, "x"), self.len(&n, "y")));
        if target.tag_name().name() == "symbol" {
            let s = s.apply(&self.props(&target));
            if let Some(v) = view_box(&target) {
                let mut s = s;
                let (w, h) = (self.len(&n, "width"), self.len(&n, "height"));
                if w > 0.0 && h > 0.0 {
                    s.ctm *= fit(v, w, h);
                }
                return self.children(target, &s, depth + 1);
            }
            return self.children(target, &s, depth + 1);
        }
        self.node(target, &s, depth + 1)
    }

    fn viewport(&self, n: &Node) -> Affine {
        let shift = Affine::translate((self.len(n, "x"), self.len(n, "y")));
        let (w, h) = (self.len(n, "width"), self.len(n, "height"));
        match view_box(n) {
            Some(v) if w > 0.0 && h > 0.0 => shift * fit(v, w, h),
            _ => shift,
        }
    }

    fn len(&self, n: &Node, attr: &str) -> f64 {
        let whole = match attr {
            "x" | "width" | "cx" | "rx" | "x1" | "x2" => self.view.x,
            "y" | "height" | "cy" | "ry" | "y1" | "y2" => self.view.y,
            _ => self.view.length() / std::f64::consts::SQRT_2,
        };
        n.attribute(attr).and_then(|v| length(v, whole)).unwrap_or(0.0)
    }

    /// Outline of a basic shape in its own coordinates.
    fn outline(&self, n: &Node) -> Option<BezPath> {
        let l = |a: &str| self.len(n, a);
        let p = match n.tag_name().name() {
            "path" => BezPath::from_svg(n.attribute("d")?).ok()?,
            "rect" => {
                let (w, h) = (l("width"), l("height"));
                if w <= 0.0 || h <= 0.0 {
                    return None;
                }
                let r = Rect::new(l("x"), l("y"), l("x") + w, l("y") + h);
                let (mut rx, mut ry) = (l("rx"), l("ry"));
                if n.attribute("rx").is_none() { rx = ry }
                if n.attribute("ry").is_none() { ry = rx }
                let (rx, ry) = (rx.clamp(0.0, w / 2.0), ry.clamp(0.0, h / 2.0));
                if rx > 0.0 && ry > 0.0 {
                    // Elliptic corners: round corners on a squashed box.
                    let k = ry / rx;
                    let flat = Rect::new(r.x0, r.y0 / k, r.x1, r.y1 / k);
                    Affine::scale_non_uniform(1.0, k) * RoundedRect::from_rect(flat, RoundedRectRadii::from_single_radius(rx)).to_path(rx * 1e-3)
                } else {
                    r.to_path(0.1)
                }
            }
            "circle" if l("r") > 0.0 => Circle::new((l("cx"), l("cy")), l("r")).to_path(l("r") * 1e-3),
            "ellipse" if l("rx") > 0.0 && l("ry") > 0.0 => {
                Ellipse::new((l("cx"), l("cy")), (l("rx"), l("ry")), 0.0).to_path(l("rx").min(l("ry")) * 1e-3)
            }
            "line" => {
                let mut p = BezPath::new();
                p.move_to((l("x1"), l("y1")));
                p.line_to((l("x2"), l("y2")));
                p
            }
            t @ ("polyline" | "polygon") => {
                let v = numbers(n.attribute("points")?);
                let mut p = BezPath::new();
                for (i, c) in v.chunks_exact(2).enumerate() {
                    if i == 0 { p.move_to((c[0], c[1])) } else { p.line_to((c[0], c[1])) }
                }
                if t == "polygon" && !p.is_empty() {
                    p.close_path();
                }
                p
            }
            _ => return None,
        };
        (!p.elements().is_empty() && p.is_finite()).then_some(p)
    }

    fn piece(&mut self, local: BezPath, s: &State) -> Result<(), String> {
        self.segments += local.elements().len();
        if self.art.pieces.len() >= MAX_PIECES || self.segments > MAX_SEGMENTS {
            return Err("The file is too complex. Simplify it first.".into());
        }
        if !s.visible || s.opacity <= 0.0 {
            return Ok(());
        }
        let bbox = local.bounding_box();
        let (fill, fa) = self.resolve(&s.fill, s, bbox);
        let (mut stroke, sa) = self.resolve(&s.stroke, s, bbox);
        let k = scale_of(s.ctm);
        if s.stroke_width * k <= 0.0 {
            stroke = Paint::None;
        }
        let path = s.ctm * local;
        if (fill == Paint::None && stroke == Paint::None) || !path.is_finite() || path.bounding_box().width() > 1e9 {
            return Ok(());
        }
        self.art.pieces.push(Piece {
            path,
            fill,
            fill_opacity: s.fill_opacity * s.opacity * fa,
            even_odd: s.even_odd,
            stroke,
            stroke_opacity: s.stroke_opacity * s.opacity * sa,
            stroke_width: s.stroke_width * k,
            cap: s.cap,
            join: s.join,
            clips: s.clips.clone(),
        });
        Ok(())
    }

    fn resolve(&mut self, src: &Source, s: &State, bbox: Rect) -> (Paint, f64) {
        match src {
            Source::None => (Paint::None, 1.0),
            Source::Solid(c, a) => (Paint::Solid(*c), *a),
            Source::Current => (Paint::Solid(s.color.0), s.color.1),
            Source::Ref(id) => match self.gradient(id, s.ctm, bbox) {
                Some(g) if g.stops.len() > 1 => {
                    let i = self.art.gradients.iter().position(|x| *x == g).unwrap_or_else(|| {
                        self.art.gradients.push(g);
                        self.art.gradients.len() - 1
                    });
                    (Paint::Gradient(i), 1.0)
                }
                Some(g) if g.stops.len() == 1 => (Paint::Solid(g.stops[0].1), g.stops[0].2),
                // Patterns are not supported; a neutral grey keeps the shape visible.
                _ => (Paint::Solid(Rgb(140, 140, 140)), 1.0),
            },
        }
    }

    /// Resolves a gradient, including the ones it inherits from, to artwork coordinates.
    fn gradient(&self, id: &str, ctm: Affine, bbox: Rect) -> Option<Gradient> {
        let mut chain = vec![*self.ids.get(id)?];
        while chain.len() < 8 {
            let next = chain[chain.len() - 1]
                .attributes()
                .find(|a| a.name() == "href")
                .and_then(|a| a.value().strip_prefix('#'))
                .and_then(|i| self.ids.get(i));
            match next {
                Some(n) if !chain.contains(n) => chain.push(*n),
                _ => break,
            }
        }
        let radial = match chain[0].tag_name().name() {
            "radialGradient" => true,
            "linearGradient" => false,
            _ => return None,
        };
        let attr = |k: &str| chain.iter().find_map(|n| n.attribute(k));
        let user = attr("gradientUnits") == Some("userSpaceOnUse");
        let size = if user { self.view } else { Vec2::new(1.0, 1.0) };
        let get = |k: &str, whole: f64, default: f64| attr(k).and_then(|v| length(v, whole)).unwrap_or(default * whole);
        let coords = if radial {
            let (cx, cy) = (get("cx", size.x, 0.5), get("cy", size.y, 0.5));
            let r = get("r", size.x.min(size.y), 0.5).max(0.0);
            let f = |k: &str, whole: f64, default: f64| attr(k).and_then(|v| length(v, whole)).unwrap_or(default);
            [cx, cy, r, f("fx", size.x, cx), f("fy", size.y, cy)]
        } else {
            [get("x1", size.x, 0.0), get("y1", size.y, 0.0), get("x2", size.x, 1.0), get("y2", size.y, 0.0), 0.0]
        };
        let own = attr("gradientTransform").map_or(Affine::IDENTITY, transform);
        let units = if user {
            Affine::IDENTITY
        } else {
            Affine::translate(bbox.origin().to_vec2()) * Affine::scale_non_uniform(bbox.width(), bbox.height())
        };
        let holder = chain.iter().find(|n| n.children().any(|c| c.tag_name().name() == "stop"))?;
        let mut last = 0.0f64;
        let stops = holder
            .children()
            .filter(|c| c.tag_name().name() == "stop")
            .take(64)
            .map(|n| {
                let p = self.props(&n);
                let (c, a) = p.get("stop-color").and_then(|v| color(v)).unwrap_or((Rgb::BLACK, 1.0));
                let a = a * p.get("stop-opacity").and_then(|v| length(v, 1.0)).unwrap_or(1.0).clamp(0.0, 1.0);
                last = p.get("offset").and_then(|v| length(v, 1.0)).unwrap_or(0.0).clamp(0.0, 1.0).max(last);
                (last, c, a)
            })
            .collect();
        let spread = match attr("spreadMethod") {
            Some("reflect") => "reflect",
            Some("repeat") => "repeat",
            _ => "pad",
        };
        let transform = ctm * units * own;
        (transform.is_finite() && coords.iter().all(|c| c.is_finite())).then_some(Gradient { radial, coords, transform, spread, stops })
    }

    /// Adds a clip path (basic shapes inside `<clipPath>`) to the state.
    fn clip(&mut self, id: &str, s: &mut State, depth: usize) {
        let Some(&n) = self.ids.get(id) else { return };
        if n.tag_name().name() != "clipPath" || n.attribute("clipPathUnits") == Some("objectBoundingBox") || depth > MAX_DEPTH {
            return;
        }
        let own = n.attribute("transform").map_or(Affine::IDENTITY, transform);
        let mut area = BezPath::new();
        for c in n.children().filter(|c| c.is_element()).take(500) {
            let t = own * c.attribute("transform").map_or(Affine::IDENTITY, transform);
            let shape = match c.tag_name().name() {
                "use" => c
                    .attributes()
                    .find(|a| a.name() == "href")
                    .and_then(|a| a.value().strip_prefix('#'))
                    .and_then(|i| self.ids.get(i))
                    .and_then(|n| self.outline(n)),
                _ => self.outline(&c),
            };
            if let Some(p) = shape {
                area.extend(t * p);
            }
        }
        if area.elements().is_empty() || self.art.clips.len() > 500 {
            return;
        }
        let area = s.ctm * area;
        let i = self.art.clips.iter().position(|c| *c == area).unwrap_or_else(|| {
            self.art.clips.push(area);
            self.art.clips.len() - 1
        });
        if !s.clips.contains(&i) {
            s.clips.push(i);
        }
    }
}

/// `viewBox` → box of size w × h, centred, keeping proportions.
fn fit(v: Rect, w: f64, h: f64) -> Affine {
    let k = (w / v.width()).min(h / v.height());
    Affine::translate(((w - v.width() * k) / 2.0, (h - v.height() * k) / 2.0))
        * Affine::scale(k)
        * Affine::translate(-v.origin().to_vec2())
}

fn view_box(n: &Node) -> Option<Rect> {
    let v = numbers(n.attribute("viewBox")?);
    (v.len() == 4 && v[2] > 0.0 && v[3] > 0.0).then(|| Rect::new(v[0], v[1], v[0] + v[2], v[1] + v[3]))
}

/// Mean scale factor of a transform, for stroke widths.
fn scale_of(a: Affine) -> f64 {
    a.determinant().abs().sqrt()
}

/// One selector of a style rule; only `tag`, `.class`, `#id`, `*` and `tag.class` are understood.
struct Rule {
    tag: Option<String>,
    class: Option<String>,
    id: Option<String>,
    props: Vec<(String, String)>,
}

impl Rule {
    fn matches(&self, n: &Node, classes: &[&str]) -> bool {
        self.tag.as_deref().is_none_or(|t| t == n.tag_name().name())
            && self.class.as_deref().is_none_or(|c| classes.contains(&c))
            && self.id.as_deref().is_none_or(|i| n.attribute("id") == Some(i))
    }

    fn weight(&self) -> u8 {
        self.id.is_some() as u8 * 4 + self.class.is_some() as u8 * 2 + self.tag.is_some() as u8
    }
}

fn css_rules(css: &str) -> Vec<Rule> {
    let mut text = String::new();
    let mut rest = css;
    while let Some((a, b)) = rest.split_once("/*") {
        text.push_str(a);
        rest = b.split_once("*/").map_or("", |x| x.1);
    }
    text.push_str(rest);
    let mut out = vec![];
    for block in text.split('}').take(5000) {
        let Some((sel, body)) = block.rsplit_once('{') else { continue };
        let props = declarations(body);
        for one in sel.split(',').map(str::trim) {
            let ok = !one.is_empty() && one.chars().all(|c| c.is_alphanumeric() || "-_.#*".contains(c));
            if !ok {
                continue;
            }
            let (head, id) = one.split_once('#').map_or((one, None), |(h, i)| (h, Some(i.to_string())));
            let (tag, class) = head.split_once('.').map_or((head, None), |(t, c)| (t, Some(c.to_string())));
            out.push(Rule { tag: (!tag.is_empty() && tag != "*").then(|| tag.into()), class, id, props: props.clone() });
        }
    }
    out
}

fn declarations(s: &str) -> Vec<(String, String)> {
    s.split(';')
        .filter_map(|d| d.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().trim_end_matches("!important").trim().to_string()))
        .collect()
}

fn local_url(v: &str) -> Option<&str> {
    v.trim().strip_prefix("url(")?.split(')').next()?.trim().trim_matches(['"', '\'']).strip_prefix('#')
}

fn source(v: &str) -> Option<Source> {
    match v {
        "none" | "transparent" => Some(Source::None),
        "currentColor" | "currentcolor" => Some(Source::Current),
        _ => match local_url(v) {
            Some(id) => Some(Source::Ref(id.into())),
            None => color(v).map(|(c, a)| Source::Solid(c, a)),
        },
    }
}

/// Number with an optional unit; percentages are of `whole`.
fn length(v: &str, whole: f64) -> Option<f64> {
    let v = v.trim();
    let end = v.find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c))).unwrap_or(v.len());
    // "1em": the exponent letter belongs to the unit.
    let (n, unit) = match v[..end].parse::<f64>() {
        Ok(n) => (n, &v[end..]),
        Err(_) => {
            let e = v.find(['e', 'E'])?;
            (v[..e].parse().ok()?, &v[e..])
        }
    };
    let k = match unit.trim() {
        "%" => whole / 100.0,
        "pt" => 4.0 / 3.0,
        "pc" | "em" => 16.0,
        "mm" => 96.0 / 25.4,
        "cm" => 96.0 / 2.54,
        "in" => 96.0,
        _ => 1.0,
    };
    Some(n * k).filter(|n| n.is_finite() && n.abs() < 1e9)
}

fn numbers(s: &str) -> Vec<f64> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut flush = |cur: &mut String| {
        if let Ok(v) = cur.parse::<f64>() {
            if v.is_finite() {
                out.push(v)
            }
        }
        cur.clear();
    };
    for c in s.chars() {
        let after_exp = cur.ends_with(['e', 'E']);
        match c {
            '0'..='9' | 'e' | 'E' => cur.push(c),
            '.' if !cur.contains('.') => cur.push(c),
            '-' | '+' if cur.is_empty() || after_exp => cur.push(c),
            '-' | '+' | '.' => {
                flush(&mut cur);
                cur.push(c);
            }
            _ => flush(&mut cur),
        }
    }
    flush(&mut cur);
    out
}

fn transform(s: &str) -> Affine {
    let mut a = Affine::IDENTITY;
    for part in s.split(')').take(64) {
        let Some((name, args)) = part.split_once('(') else { continue };
        let v = numbers(args);
        let at = |i: usize| v.get(i).copied();
        let first = at(0).unwrap_or(0.0);
        a *= match name.trim_matches(|c: char| c == ',' || c.is_whitespace()) {
            "translate" => Affine::translate((first, at(1).unwrap_or(0.0))),
            "scale" => Affine::scale_non_uniform(first, at(1).unwrap_or(first)),
            "rotate" => match (at(1), at(2)) {
                (Some(x), Some(y)) => Affine::rotate_about(first.to_radians(), Point::new(x, y)),
                _ => Affine::rotate(first.to_radians()),
            },
            "skewX" => Affine::skew(first.to_radians().tan(), 0.0),
            "skewY" => Affine::skew(0.0, first.to_radians().tan()),
            "matrix" if v.len() == 6 => Affine::new([v[0], v[1], v[2], v[3], v[4], v[5]]),
            _ => Affine::IDENTITY,
        };
    }
    if a.is_finite() { a } else { Affine::IDENTITY }
}

/// CSS colour with its alpha.
fn color(v: &str) -> Option<(Rgb, f64)> {
    let v = v.trim();
    if let Some(h) = v.strip_prefix('#') {
        if !h.is_ascii() {
            return None;
        }
        let alpha = |s: &str| u8::from_str_radix(s, 16).ok().map(|a| a as f64 / 255.0);
        return match h.len() {
            4 => Some((Rgb::parse(&h[..3])?, alpha(&h[3..4].repeat(2))?)),
            8 => Some((Rgb::parse(&h[..6])?, alpha(&h[6..])?)),
            _ => Rgb::parse(h).map(|c| (c, 1.0)),
        };
    }
    if let Some((name, args)) = v.split_once('(') {
        let parts: Vec<&str> = args.trim_end_matches(')').split([',', ' ', '/']).filter(|p| !p.is_empty()).collect();
        if parts.len() < 3 {
            return None;
        }
        let a = parts.get(3).and_then(|p| length(p, 1.0)).unwrap_or(1.0).clamp(0.0, 1.0);
        let ch = |i: usize, whole: f64| length(parts[i], whole);
        return match name.trim() {
            "rgb" | "rgba" => {
                let c = |i| ch(i, 255.0).map(|v| v.round().clamp(0.0, 255.0) as u8);
                Some((Rgb(c(0)?, c(1)?, c(2)?), a))
            }
            "hsl" | "hsla" => {
                Some((Rgb::from_hsl(ch(0, 360.0)?, ch(1, 1.0)?.clamp(0.0, 1.0), ch(2, 1.0)?.clamp(0.0, 1.0)), a))
            }
            _ => None,
        };
    }
    let name = v.to_ascii_lowercase();
    NAMED.iter().find(|n| n.0 == name).map(|n| (Rgb::hex(n.1), 1.0))
}

/// The CSS colour names that drawing programs actually write.
#[rustfmt::skip]
const NAMED: &[(&str, u32)] = &[
    ("black", 0x000000), ("white", 0xffffff), ("red", 0xff0000), ("green", 0x008000), ("blue", 0x0000ff),
    ("yellow", 0xffff00), ("cyan", 0x00ffff), ("aqua", 0x00ffff), ("magenta", 0xff00ff), ("fuchsia", 0xff00ff),
    ("gray", 0x808080), ("grey", 0x808080), ("silver", 0xc0c0c0), ("maroon", 0x800000), ("olive", 0x808000),
    ("lime", 0x00ff00), ("teal", 0x008080), ("navy", 0x000080), ("purple", 0x800080), ("orange", 0xffa500),
    ("gold", 0xffd700), ("goldenrod", 0xdaa520), ("darkgoldenrod", 0xb8860b), ("brown", 0xa52a2a),
    ("saddlebrown", 0x8b4513), ("sienna", 0xa0522d), ("chocolate", 0xd2691e), ("tan", 0xd2b48c),
    ("beige", 0xf5f5dc), ("ivory", 0xfffff0), ("wheat", 0xf5deb3), ("khaki", 0xf0e68c), ("cornsilk", 0xfff8dc),
    ("crimson", 0xdc143c), ("firebrick", 0xb22222), ("darkred", 0x8b0000), ("tomato", 0xff6347),
    ("coral", 0xff7f50), ("salmon", 0xfa8072), ("orangered", 0xff4500), ("darkorange", 0xff8c00),
    ("pink", 0xffc0cb), ("hotpink", 0xff69b4), ("deeppink", 0xff1493), ("plum", 0xdda0dd), ("violet", 0xee82ee),
    ("orchid", 0xda70d6), ("indigo", 0x4b0082), ("darkviolet", 0x9400d3), ("rebeccapurple", 0x663399),
    ("lavender", 0xe6e6fa), ("midnightblue", 0x191970), ("darkblue", 0x00008b), ("mediumblue", 0x0000cd),
    ("royalblue", 0x4169e1), ("steelblue", 0x4682b4), ("dodgerblue", 0x1e90ff), ("cornflowerblue", 0x6495ed),
    ("deepskyblue", 0x00bfff), ("skyblue", 0x87ceeb), ("lightskyblue", 0x87cefa), ("lightblue", 0xadd8e6),
    ("powderblue", 0xb0e0e6), ("slateblue", 0x6a5acd), ("slategray", 0x708090), ("slategrey", 0x708090),
    ("darkslategray", 0x2f4f4f), ("darkgreen", 0x006400), ("forestgreen", 0x228b22), ("seagreen", 0x2e8b57),
    ("limegreen", 0x32cd32), ("olivedrab", 0x6b8e23), ("yellowgreen", 0x9acd32), ("lightgreen", 0x90ee90),
    ("palegreen", 0x98fb98), ("springgreen", 0x00ff7f), ("turquoise", 0x40e0d0), ("darkcyan", 0x008b8b),
    ("dimgray", 0x696969), ("dimgrey", 0x696969), ("darkgray", 0xa9a9a9), ("darkgrey", 0xa9a9a9),
    ("lightgray", 0xd3d3d3), ("lightgrey", 0xd3d3d3), ("gainsboro", 0xdcdcdc), ("whitesmoke", 0xf5f5f5),
    ("snow", 0xfffafa), ("linen", 0xfaf0e6), ("antiquewhite", 0xfaebd7), ("bisque", 0xffe4c4),
    ("peachpuff", 0xffdab9), ("burlywood", 0xdeb887), ("sandybrown", 0xf4a460), ("peru", 0xcd853f),
    ("rosybrown", 0xbc8f8f), ("lightyellow", 0xffffe0), ("aliceblue", 0xf0f8ff), ("azure", 0xf0ffff),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn wrap(inner: &str) -> String {
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 100 50\">{inner}</svg>")
    }

    #[test]
    fn drops_everything_active() {
        let a = svg("x", &wrap(
            "<script>alert(1)</script><foreignObject><b/></foreignObject><image href=\"http://a/b.png\"/>\
             <a href=\"javascript:x\"><rect onclick=\"evil()\" width=\"40\" height=\"20\" style=\"fill:url(http://a/b)\"/></a>\
             <use xlink:href=\"http://a/b.svg#x\"/><text>hi</text>",
        )).unwrap();
        for bad in ["script", "evil", "http", "javascript", "image", "text", "href", "foreign"] {
            assert!(!a.body.contains(bad), "{bad} in {}", a.body);
        }
        assert!(is_safe(&a.body));
        assert_eq!(a.bbox, (0.0, 0.0, 1000.0, 500.0));
    }

    #[test]
    fn styles_transforms_and_use() {
        let a = parse(&wrap(
            "<style>.r{fill:#f00} rect{fill:blue}</style><defs><rect id=\"b\" class=\"r\" width=\"2\" height=\"2\"/></defs>\
             <g transform=\"translate(10 0) scale(2)\"><use href=\"#b\" x=\"1\"/></g><circle r=\"3\" style=\"fill:none;stroke:gold;stroke-width:2\"/>",
        )).unwrap();
        assert_eq!(a.pieces.len(), 2);
        assert_eq!(a.pieces[0].fill, Paint::Solid(Rgb(255, 0, 0)));
        assert_eq!(a.pieces[0].bounds(), Rect::new(12.0, 0.0, 16.0, 4.0));
        assert!(a.pieces[1].stroked());
    }

    #[test]
    fn output_reads_back_the_same() {
        let src = wrap(
            "<defs><linearGradient id=\"q\"><stop offset=\"0\" stop-color=\"red\"/><stop offset=\"100%\" stop-color=\"#00f8\"/></linearGradient>\
             <clipPath id=\"k\"><circle cx=\"20\" cy=\"20\" r=\"9\"/></clipPath></defs>\
             <g clip-path=\"url(#k)\"><rect width=\"40\" height=\"30\" rx=\"4\" fill=\"url(#q)\" opacity=\".5\"/></g>",
        );
        let a = svg("x", &src).unwrap();
        assert!(is_safe(&a.body), "{}", a.body);
        let again = reread(&a.body).unwrap();
        assert_eq!((again.gradients.len(), again.clips.len(), again.pieces.len()), (1, 1, 1));
        assert_eq!(again.markup("a").len(), a.body.len());
    }

    #[test]
    fn hostile_input_is_refused_politely() {
        assert!(svg("x", "hello").is_err());
        assert!(svg("x", "<html/>").unwrap_err().contains("SVG"));
        assert!(svg("x", &wrap("<text>a</text>")).unwrap_err().contains("outlines"));
        assert!(svg("x", &wrap(&"<g>".repeat(100_000))).is_err());
        assert!(svg("x", &" ".repeat(MAX_BYTES + 300)).unwrap_err().contains("2 MB"));
        // Each level uses the previous one ten times.
        let mut bomb = String::from("<rect id=\"l0\" width=\"1\" height=\"1\"/>");
        for i in 1..9 {
            bomb += &format!("<g id=\"l{i}\">{}</g>", format!("<use href=\"#l{}\"/>", i - 1).repeat(10));
        }
        assert!(svg("x", &wrap(&bomb)).unwrap_err().contains("complex"));
        assert!(svg("x", &wrap("<g id=\"a\"><use href=\"#a\"/><path d=\"M0 0h1v1z\"/></g>")).is_err());
        assert!(svg("x", &wrap("<rect width=\"NaN\" height=\"1e999\"/><path d=\"M0 0L1e308 1e308\"/>")).is_err());
        assert!(!is_safe("<path onload=\"x\"/>") && !is_safe("<script/>") && !is_safe("<g"));
    }

    #[test]
    fn says_when_something_was_left_out() {
        let with = |more: &str| parse(&wrap(&format!("<rect width=\"9\" height=\"9\"/>{more}"))).unwrap().skipped;
        assert!(with("<text>a</text>") && with("<image/>") && !with(""));
        assert!(!with("<text display=\"none\">a</text>") && !with("<defs><text>a</text></defs>"));
    }
}
