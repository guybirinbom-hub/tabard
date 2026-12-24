//! The document model.
//!
//! Everything that names a *kind* of thing (shield shape, division, charge, line style, …) is a
//! string id looked up in that module's registry. Unknown ids never fail: each module falls back
//! to its default, so files from newer versions still open.
//!
//! Positions inside a coat are fractions of the field's bounding box (0..1, y down) and sizes are
//! fractions of the field's `unit` (the shorter side of its box), so designs survive a change of
//! shape or aspect ratio.

use crate::color::{Ink, Palette, Rgb};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FORMAT_VERSION: u32 = 1;

/// A complete design: flag, arms, seal, badge…
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    pub version: u32,
    pub name: String,
    pub notes: String,
    /// Outline of the field: a shield, flag, seal…
    pub shape: Shape,
    pub coat: Coat,
    /// Everything outside the field.
    pub achievement: Achievement,
    pub style: Style,
    pub palette: Palette,
    pub background: Background,
    /// Artwork imported by the user, referenced by charge id `custom:<key>`.
    pub assets: BTreeMap<String, CustomArt>,
}

impl Default for Document {
    fn default() -> Self {
        Document {
            version: FORMAT_VERSION,
            name: "Untitled".into(),
            notes: String::new(),
            shape: Shape::default(),
            coat: Coat::default(),
            achievement: Achievement::default(),
            style: Style::default(),
            palette: Palette::default(),
            background: Background::default(),
            assets: BTreeMap::new(),
        }
    }
}

/// Field outline. `kind` is an id from [`crate::shapes`].
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Shape {
    pub kind: String,
    /// Width / height. Only shapes flagged `resizable` in the registry (flags, mostly) use it.
    pub ratio: f64,
    /// Shape-specific amount, 0..1 (swallowtail depth, corner rounding, teeth…); 0.5 = typical.
    pub param: f64,
}

impl Default for Shape {
    fn default() -> Self {
        Shape { kind: "heater".into(), ratio: 1.5, param: 0.5 }
    }
}

impl Shape {
    /// The shape in the proportion that suits it.
    pub fn of(kind: &str) -> Shape {
        let ratio = if crate::shapes::resizable(kind) { crate::shapes::default_ratio(kind) } else { 1.5 };
        Shape { kind: kind.into(), ratio, ..Default::default() }
    }
}

/// What an area is painted with.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum Fill {
    Solid {
        ink: Ink,
    },
    /// Heraldic fur or repeating pattern; `kind` from [`crate::patterns`].
    Pattern {
        kind: String,
        /// Ground / first colour.
        a: Ink,
        /// Figure / second colour.
        b: Ink,
        #[serde(default = "one")]
        scale: f64,
        /// Degrees.
        #[serde(default)]
        angle: f64,
    },
    Gradient {
        a: Ink,
        b: Ink,
        #[serde(default)]
        angle: f64,
        #[serde(default)]
        radial: bool,
    },
}

fn one() -> f64 {
    1.0
}

impl Default for Fill {
    fn default() -> Self {
        Fill::Solid { ink: Ink::default() }
    }
}

impl<T: Into<Ink>> From<T> for Fill {
    fn from(t: T) -> Self {
        Fill::Solid { ink: t.into() }
    }
}

impl Fill {
    pub fn pattern(kind: &str, a: impl Into<Ink>, b: impl Into<Ink>) -> Fill {
        Fill::Pattern { kind: kind.into(), a: a.into(), b: b.into(), scale: 1.0, angle: 0.0 }
    }

    /// The ink that dominates; used for contrast checks and thumbnails.
    pub fn main_ink(&self) -> Ink {
        match self {
            Fill::Solid { ink } => *ink,
            Fill::Pattern { a, .. } | Fill::Gradient { a, .. } => *a,
        }
    }

    pub fn inks(&self) -> Vec<Ink> {
        match self {
            Fill::Solid { ink } => vec![*ink],
            Fill::Pattern { a, b, .. } | Fill::Gradient { a, b, .. } => vec![*a, *b],
        }
    }

    pub fn inks_mut(&mut self) -> Vec<&mut Ink> {
        match self {
            Fill::Solid { ink } => vec![ink],
            Fill::Pattern { a, b, .. } | Fill::Gradient { a, b, .. } => vec![a, b],
        }
    }
}

/// A decorated edge; `kind` from [`crate::lines`] (`plain`, `wavy`, `engrailed`, …).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Line {
    pub kind: String,
    /// Size of one repeat relative to the default, 1.0 = normal.
    pub scale: f64,
    /// Amplitude relative to the default, 1.0 = normal.
    pub depth: f64,
}

impl Default for Line {
    fn default() -> Self {
        Line { kind: "plain".into(), scale: 1.0, depth: 1.0 }
    }
}

impl From<&str> for Line {
    fn from(s: &str) -> Self {
        Line { kind: s.into(), ..Default::default() }
    }
}

/// How a field is divided; `kind` from [`crate::divisions`] (`plain`, `per_pale`, `barry`, …).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Division {
    pub kind: String,
    pub line: Line,
    /// Number of pieces for repeating divisions (barry of N, gyronny of N…).
    pub count: u32,
    /// Moves the dividing line(s), -1..1 with 0 = centred.
    pub offset: f64,
    /// Relative widths of pieces for barry/paly-like divisions; empty = equal.
    pub weights: Vec<f64>,
}

impl Default for Division {
    fn default() -> Self {
        Division { kind: "plain".into(), line: Line::default(), count: 6, offset: 0.0, weights: vec![] }
    }
}

/// One region of a divided field: a fill, or a whole coat (quartering, impalement).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Part {
    pub fill: Fill,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coat: Option<Box<Coat>>,
}

impl<T: Into<Fill>> From<T> for Part {
    fn from(f: T) -> Self {
        Part { fill: f.into(), coat: None }
    }
}

/// Contents of a field: division, then layers from back to front.
///
/// `parts` is mapped onto regions like this: region `i` uses `parts[i]` when there are enough
/// parts; with fewer parts, two parts alternate by the region's heraldic slot (so "quarterly
/// gules and argent" needs two), otherwise parts repeat cyclically.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Coat {
    pub division: Division,
    pub parts: Vec<Part>,
    pub layers: Vec<Layer>,
}

impl Default for Coat {
    fn default() -> Self {
        Coat { division: Division::default(), parts: vec![Part::default()], layers: vec![] }
    }
}

impl Coat {
    pub fn plain(fill: impl Into<Fill>) -> Coat {
        Coat { parts: vec![Part::from(fill)], ..Default::default() }
    }

    pub fn divided(kind: &str, fills: Vec<Fill>) -> Coat {
        Coat {
            division: Division { kind: kind.into(), ..Default::default() },
            parts: fills.into_iter().map(Part::from).collect(),
            layers: vec![],
        }
    }

    /// `divided` with a piece count, e.g. `Coat::striped("barry", 13, …)`.
    pub fn striped(kind: &str, count: u32, fills: Vec<Fill>) -> Coat {
        let mut c = Coat::divided(kind, fills);
        c.division.count = count;
        c
    }

    pub fn line(mut self, kind: &str) -> Coat {
        self.division.line.kind = kind.into();
        self
    }

    /// Adds a layer on top.
    pub fn with(mut self, layer: Layer) -> Coat {
        self.layers.push(layer);
        self
    }

    /// Fill for region `index` whose two-colour slot is `slot` out of `regions` regions.
    pub fn part_index(&self, index: usize, slot: usize, regions: usize) -> usize {
        let n = self.parts.len().max(1);
        if n >= regions {
            index
        } else if n == 2 {
            slot % 2
        } else {
            index % n
        }
    }

    /// Visits this coat and all nested coats.
    pub fn visit(&self, f: &mut dyn FnMut(&Coat)) {
        f(self);
        for p in &self.parts {
            if let Some(c) = &p.coat {
                c.visit(f);
            }
        }
        for l in &self.layers {
            if let LayerKind::Inset(i) = &l.kind {
                i.coat.visit(f);
            }
        }
    }

    pub fn visit_mut(&mut self, f: &mut dyn FnMut(&mut Coat)) {
        f(self);
        for p in &mut self.parts {
            if let Some(c) = &mut p.coat {
                c.visit_mut(f);
            }
        }
        for l in &mut self.layers {
            if let LayerKind::Inset(i) = &mut l.kind {
                i.coat.visit_mut(f);
            }
        }
    }
}

/// Outline drawn around something. Width is in fractions of the field unit; 0 = none.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Stroke {
    pub ink: Ink,
    pub width: f64,
}

impl Default for Stroke {
    fn default() -> Self {
        Stroke { ink: Ink::T(crate::color::Tincture::Argent), width: 0.0 }
    }
}

/// Placement of an object: centre position (fractions of the field box), size and rotation.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Transform {
    pub x: f64,
    pub y: f64,
    /// Height or width (whichever is larger) as a fraction of the field unit.
    pub size: f64,
    /// Extra horizontal stretch, 1.0 = natural proportions.
    pub stretch: f64,
    /// Degrees clockwise.
    pub rotate: f64,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Default for Transform {
    fn default() -> Self {
        Transform { x: 0.5, y: 0.5, size: 0.7, stretch: 1.0, rotate: 0.0, flip_x: false, flip_y: false }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Layer {
    /// Unique within the document; 0 means "not assigned yet" (see [`Document::assign_ids`]).
    pub id: u64,
    /// User label; empty = derive one from the content.
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub opacity: f64,
    /// Drop shadow strength, 0..1.
    pub shadow: f64,
    pub kind: LayerKind,
}

impl Default for Layer {
    fn default() -> Self {
        Layer {
            id: 0,
            name: String::new(),
            visible: true,
            locked: false,
            opacity: 1.0,
            shadow: 0.0,
            kind: LayerKind::Ordinary(Ordinary::default()),
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum LayerKind {
    Ordinary(Ordinary),
    Charges(ChargeGroup),
    Text(TextItem),
    /// A smaller coat laid over this one: inescutcheon, canton with its own arms, flag in canton.
    Inset(Inset),
    Drawing(Drawing),
}

impl Layer {
    pub fn new(kind: LayerKind) -> Layer {
        Layer { kind, ..Default::default() }
    }

    pub fn ordinary(kind: &str, fill: impl Into<Fill>) -> Layer {
        Layer::new(LayerKind::Ordinary(Ordinary { kind: kind.into(), fill: fill.into(), ..Default::default() }))
    }

    pub fn charge(id: &str, fill: impl Into<Fill>) -> Layer {
        Layer::new(LayerKind::Charges(ChargeGroup { charge: id.into(), fill: fill.into(), ..Default::default() }))
    }

    pub fn text(text: &str, ink: impl Into<Ink>) -> Layer {
        Layer::new(LayerKind::Text(TextItem { text: text.into(), ink: ink.into(), ..Default::default() }))
    }

    pub fn inset(shape: &str, coat: Coat) -> Layer {
        let shape = Shape { kind: shape.into(), ..Default::default() };
        Layer::new(LayerKind::Inset(Inset { shape, coat: Box::new(coat), ..Default::default() }))
    }

    /// Edits the ordinary, if this layer is one. For building designs in code.
    pub fn ord(mut self, f: impl FnOnce(&mut Ordinary)) -> Layer {
        if let LayerKind::Ordinary(o) = &mut self.kind {
            f(o)
        }
        self
    }

    /// Edits the charge group, if this layer is one.
    pub fn grp(mut self, f: impl FnOnce(&mut ChargeGroup)) -> Layer {
        if let LayerKind::Charges(g) = &mut self.kind {
            f(g)
        }
        self
    }

    /// Edits the text, if this layer is one.
    pub fn txt(mut self, f: impl FnOnce(&mut TextItem)) -> Layer {
        if let LayerKind::Text(t) = &mut self.kind {
            f(t)
        }
        self
    }

    pub fn named(mut self, name: &str) -> Layer {
        self.name = name.into();
        self
    }

    /// Sets position and size on layers that have a [`Transform`].
    pub fn at(mut self, x: f64, y: f64, size: f64) -> Layer {
        if let Some(t) = self.transform_mut() {
            t.x = x;
            t.y = y;
            t.size = size;
        }
        self
    }

    pub fn transform(&self) -> Option<&Transform> {
        match &self.kind {
            LayerKind::Ordinary(_) => None,
            LayerKind::Charges(g) => Some(&g.transform),
            LayerKind::Text(t) => Some(&t.transform),
            LayerKind::Inset(i) => Some(&i.transform),
            LayerKind::Drawing(d) => Some(&d.transform),
        }
    }

    /// Makes a layer larger or smaller as a whole, as far as it goes: a ring of letters with its
    /// circle. Returns by how much.
    pub fn resize(&mut self, by: f64) -> f64 {
        if let LayerKind::Charges(g) = &mut self.kind {
            if crate::arrange::fills_field(&g.arrangement.kind) {
                // Its place is the whole field, so it is the copies that grow.
                let before = g.arrangement.item.max(1e-6);
                g.arrangement.item = (before * by).clamp(0.2, 3.0);
                return g.arrangement.item / before;
            }
        }
        let Some(before) = self.transform().map(|t| t.size.max(1e-6)) else { return 1.0 };
        let most = match &self.kind {
            LayerKind::Charges(g) => crate::arrange::most_size(&g.arrangement.kind).max(before),
            _ => f64::INFINITY,
        };
        let mut by = (before * by).clamp(0.01, 5.0).min(most) / before;
        if let LayerKind::Text(t) = &mut self.kind {
            if t.path.starts_with("circle") {
                let radius = t.bend.max(1e-6);
                by = (radius * by).clamp(0.02, 5.0) / radius;
                t.bend = radius * by;
            }
        }
        if let Some(t) = self.transform_mut() {
            t.size = before * by;
        }
        by
    }

    pub fn transform_mut(&mut self) -> Option<&mut Transform> {
        match &mut self.kind {
            LayerKind::Ordinary(_) => None,
            LayerKind::Charges(g) => Some(&mut g.transform),
            LayerKind::Text(t) => Some(&mut t.transform),
            LayerKind::Inset(i) => Some(&mut i.transform),
            LayerKind::Drawing(d) => Some(&mut d.transform),
        }
    }
}

/// Bend, chevron, cross, bordure, Nordic cross… `kind` from [`crate::ordinaries`].
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ordinary {
    pub kind: String,
    pub fill: Fill,
    pub line: Line,
    /// Thickness relative to the ordinary's default, 1.0 = normal.
    pub size: f64,
    /// Shift as a fraction of the field box (x, y).
    pub offset: (f64, f64),
    /// Number of repeats for diminutives (three bars, two pallets…); 1 = single.
    pub count: u32,
    /// Spacing between repeats relative to default.
    pub gap: f64,
    /// Contrasting edge (fimbriation).
    pub edge: Stroke,
    /// Thin parallel strips either side (cotises); 0 = none, 1 = cotised, 2 = double cotised.
    pub cotises: u32,
    /// Hollowed out, showing the field through the middle.
    pub voided: bool,
    /// Swap the field's colours along its division instead of using `fill`.
    pub counterchanged: bool,
}

impl Default for Ordinary {
    fn default() -> Self {
        Ordinary {
            kind: "fess".into(),
            fill: Fill::from("gules"),
            line: Line::default(),
            size: 1.0,
            offset: (0.0, 0.0),
            count: 1,
            gap: 1.0,
            edge: Stroke::default(),
            cotises: 0,
            voided: false,
            counterchanged: false,
        }
    }
}

/// One or more copies of a charge arranged on the field.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ChargeGroup {
    /// Charge id from [`crate::charges`], or `custom:<key>` for [`Document::assets`].
    pub charge: String,
    /// Main colour of the charge.
    pub fill: Fill,
    /// Details "armed", "crowned", "hafted"… `None` = pick automatically from the art's default.
    pub second: Option<Ink>,
    /// Details "langued", "garnished"…
    pub third: Option<Ink>,
    /// Draw the art's natural colours, where it has them.
    pub proper: bool,
    /// Interior line art; off gives a clean silhouette.
    pub detail: bool,
    /// Contrasting outline around each copy.
    pub outline: Stroke,
    /// Place of the whole arrangement. `size` is the size of the arrangement's area.
    pub transform: Transform,
    pub arrangement: Arrangement,
    /// Overrides for parametric charges (star points etc.).
    pub params: ChargeParams,
    pub counterchanged: bool,
}

impl Default for ChargeGroup {
    fn default() -> Self {
        ChargeGroup {
            charge: "mullet".into(),
            fill: Fill::from("or"),
            second: None,
            third: None,
            proper: false,
            detail: true,
            outline: Stroke::default(),
            transform: Transform::default(),
            arrangement: Arrangement::default(),
            params: ChargeParams::default(),
            counterchanged: false,
        }
    }
}

/// Parameters for parametric (procedural) charges. `None` = the charge's own default.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ChargeParams {
    /// Points of a star, petals of a flower, rays of a sun, spokes of a wheel…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<u32>,
    /// Inner radius, thickness… 0..1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inner: Option<f64>,
    /// Pierced centre.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pierced: Option<bool>,
    /// Only the upper half of a beast, see [`crate::charges::halves`].
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub demi: bool,
}

/// How copies are laid out; `kind` from [`crate::arrange`].
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Arrangement {
    /// `single`, `in_pale`, `in_fess`, `in_bend`, `rows`, `circle`, `semy`, …
    pub kind: String,
    pub count: u32,
    /// Explicit rows for `rows`, e.g. `[2, 1]` or `[4, 3, 2, 1]`; empty = automatic.
    pub rows: Vec<u32>,
    /// Size of each copy relative to the automatic size, 1.0 = automatic.
    pub item: f64,
    /// Distance between copies relative to default.
    pub spread: f64,
    /// Turn copies to follow the arrangement (radially in a circle, along a bend).
    pub follow: bool,
    /// Angle of the first copy for circular arrangements, degrees.
    pub phase: f64,
}

impl Default for Arrangement {
    fn default() -> Self {
        Arrangement {
            kind: "single".into(),
            count: 1,
            rows: vec![],
            item: 1.0,
            spread: 1.0,
            follow: false,
            phase: 0.0,
        }
    }
}

impl Arrangement {
    pub fn of(kind: &str, count: u32) -> Arrangement {
        Arrangement { kind: kind.into(), count, ..Default::default() }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TextItem {
    pub text: String,
    /// Font id from [`crate::text`], or `custom:<key>`.
    pub font: String,
    pub ink: Ink,
    pub outline: Stroke,
    /// `size` is the cap height scale: 1.0 = the field unit.
    pub transform: Transform,
    /// Extra letter spacing in em.
    pub tracking: f64,
    /// `straight`, `arc_up`, `arc_down`, `circle_top`, `circle_bottom`, `wave`.
    pub path: String,
    /// Curvature amount, or circle radius as a fraction of the field unit.
    pub bend: f64,
    /// Sign in place of the spaces between words, for scripts that have one: `᛫` in runes.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub between: String,
}

impl Default for TextItem {
    fn default() -> Self {
        TextItem {
            text: "Text".into(),
            font: "cinzel".into(),
            ink: Ink::T(crate::color::Tincture::Sable),
            outline: Stroke::default(),
            transform: Transform { size: 0.12, ..Default::default() },
            tracking: 0.02,
            path: "straight".into(),
            bend: 0.4,
            between: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Inset {
    pub shape: Shape,
    pub coat: Box<Coat>,
    pub transform: Transform,
    pub edge: Stroke,
}

impl Default for Inset {
    fn default() -> Self {
        Inset {
            shape: Shape::default(),
            coat: Box::default(),
            transform: Transform { size: 0.4, ..Default::default() },
            edge: Stroke::default(),
        }
    }
}

/// Freely drawn geometry.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Drawing {
    pub figure: Figure,
    pub fill: Option<Fill>,
    pub stroke: Stroke,
    pub transform: Transform,
}

impl Default for Drawing {
    fn default() -> Self {
        Drawing {
            figure: Figure::default(),
            fill: Some(Fill::from("gules")),
            stroke: Stroke::default(),
            transform: Transform { size: 0.3, ..Default::default() },
        }
    }
}

/// Geometry of a [`Drawing`], in a box from -0.5 to 0.5.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum Figure {
    /// `round` = corner radius 0..0.5; `aspect` = width / height.
    Rect { aspect: f64, round: f64 },
    Ellipse { aspect: f64 },
    Polygon { sides: u32 },
    Star { points: u32, inner: f64 },
    /// Free polyline or smooth curve through points.
    Path { points: Vec<(f64, f64)>, closed: bool, smooth: bool },
    /// Outlines drawn with the pen: Bézier curves through nodes. Overlaps are filled (non-zero).
    Shape { contours: Vec<Contour> },
    /// Band along a circle. `sweep` in degrees (360 = ring); `width` of the band, 1 = to the centre.
    Arc { sweep: f64, width: f64 },
    /// Banner with folded ends. `bend` -1..1 curves it; `tail` 0..1 is the length of the ends.
    Ribbon { bend: f64, tail: f64 },
}

impl Default for Figure {
    fn default() -> Self {
        Figure::Rect { aspect: 1.0, round: 0.0 }
    }
}

/// One outline of a [`Figure::Shape`].
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Contour {
    pub nodes: Vec<Node>,
    pub closed: bool,
}

/// Point of a [`Contour`]. The handles are relative to `at`; (0, 0) means a straight side.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Node {
    pub at: (f64, f64),
    /// Handles towards the previous and the next node.
    pub before: (f64, f64),
    pub after: (f64, f64),
    /// The curve runs on without a corner: an editor keeps the handles in line.
    pub smooth: bool,
}

/// What a colour of imported artwork turns into.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Tint {
    /// The charge's first, second and third colour.
    #[default]
    First,
    Second,
    Third,
    /// Contour lines: a dark relative of the first colour.
    Line,
    /// Always this colour.
    Own(Rgb),
}

/// User-imported artwork. `body` is sanitised SVG markup, `bbox` its (x, y, w, h). It may hold a
/// photograph, so copies of a design, such as those for undo, share it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CustomArt {
    pub name: String,
    pub body: std::sync::Arc<str>,
    pub bbox: (f64, f64, f64, f64),
    /// Recolour with the group's fill instead of keeping the art's own colours.
    pub tintable: bool,
    /// How to recolour: each colour in the art takes the tint of the nearest one listed. Empty =
    /// decide by area.
    pub tints: Vec<(Rgb, Tint)>,
    /// Who made it and on what terms, as the user wrote it.
    pub credit: String,
}

/// Everything outside the field. Each `Option` is absent when `None`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Achievement {
    pub helm: Option<Helm>,
    pub mantling: Option<Mantling>,
    /// Coronet or crown resting on the shield, or on the helm when there is one.
    pub crown: Option<Crown>,
    pub crest: Option<Crest>,
    pub supporters: Option<Supporters>,
    pub compartment: Option<Compartment>,
    pub motto: Option<Motto>,
    /// Second scroll above the crest (Scottish style / war cry).
    pub slogan: Option<Motto>,
    /// Robe of estate / pavilion behind everything.
    pub pavilion: Option<Pavilion>,
    /// Crossed objects behind the shield: swords, keys, batons, anchors, flags…
    pub behind: Option<Behind>,
    /// Branches or a wreath around the shield.
    pub wreath: Option<Wreath>,
    /// Collar or ribbon of an order around the shield.
    pub collar: Option<Collar>,
    /// Flag hardware: pole, finial, fringe, cords.
    pub hardware: Option<Hardware>,
}

/// `kind` ids for the types below come from the registries in [`crate::externals`].
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Helm {
    pub kind: String,
    pub metal: Ink,
    pub trim: Ink,
    pub scale: f64,
    /// Twisted wreath beneath the crest.
    pub torse: bool,
    pub torse_inks: (Ink, Ink),
    pub flip: bool,
}

impl Default for Helm {
    fn default() -> Self {
        Helm {
            kind: "barred".into(),
            metal: Ink::Custom(Rgb::hex(0xb9bec6)),
            trim: "or".into(),
            scale: 1.0,
            torse: true,
            torse_inks: ("argent".into(), "gules".into()),
            flip: false,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Mantling {
    pub kind: String,
    pub outer: Fill,
    pub lining: Fill,
    pub scale: f64,
}

impl Default for Mantling {
    fn default() -> Self {
        Mantling { kind: "acanthus".into(), outer: Fill::from("gules"), lining: Fill::from("argent"), scale: 1.0 }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Crown {
    pub kind: String,
    pub metal: Ink,
    pub cap: Ink,
    pub gems: Ink,
    pub scale: f64,
}

impl Default for Crown {
    fn default() -> Self {
        Crown {
            kind: "royal".into(),
            metal: "or".into(),
            cap: "gules".into(),
            gems: "azure".into(),
            scale: 1.0,
        }
    }
}

/// A charge used outside the shield (crest, supporter, crossed behind).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Figurine {
    pub charge: String,
    pub fill: Fill,
    pub second: Option<Ink>,
    pub third: Option<Ink>,
    pub proper: bool,
    pub scale: f64,
    pub flip: bool,
    /// Only the upper half of a beast.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub demi: bool,
}

impl Default for Figurine {
    fn default() -> Self {
        Figurine {
            charge: "lion_rampant".into(),
            fill: Fill::from("or"),
            second: None,
            third: None,
            proper: false,
            scale: 1.0,
            flip: false,
            demi: false,
        }
    }
}

impl Figurine {
    pub fn new(charge: &str, fill: impl Into<Fill>) -> Figurine {
        Figurine { charge: charge.into(), fill: fill.into(), ..Default::default() }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Crest {
    pub figure: Figurine,
    /// Placed between wings, horns, plumes… from the crest-surround registry; empty = nothing.
    pub between: String,
    pub between_fill: Option<Fill>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Supporters {
    /// Viewer's left.
    pub dexter: Option<Figurine>,
    /// Viewer's right; art is mirrored automatically to face the shield.
    pub sinister: Option<Figurine>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Compartment {
    pub kind: String,
    pub fill: Fill,
    pub second: Ink,
}

impl Default for Compartment {
    fn default() -> Self {
        Compartment { kind: "grassy_mound".into(), fill: Fill::from("vert"), second: "or".into() }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Motto {
    pub text: String,
    pub font: String,
    /// Scroll shape.
    pub kind: String,
    pub scroll: Ink,
    /// Back of the scroll.
    pub back: Ink,
    pub ink: Ink,
    pub scale: f64,
}

impl Default for Motto {
    fn default() -> Self {
        Motto {
            text: "FORTITER ET FIDELITER".into(),
            font: "cinzel".into(),
            kind: "classic".into(),
            scroll: "argent".into(),
            back: "gules".into(),
            ink: "sable".into(),
            scale: 1.0,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Pavilion {
    pub kind: String,
    pub outer: Fill,
    pub lining: Fill,
    pub trim: Ink,
    pub crown: bool,
}

impl Default for Pavilion {
    fn default() -> Self {
        Pavilion {
            kind: "mantle".into(),
            outer: Fill::from("gules"),
            lining: Fill::pattern("ermine", "argent", "sable"),
            trim: "or".into(),
            crown: true,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Behind {
    /// `saltire`, `pale`, `saltire_and_pale`, `fan`, `flags`.
    pub kind: String,
    pub figure: Figurine,
}

impl Default for Behind {
    fn default() -> Self {
        Behind { kind: "saltire".into(), figure: Figurine::new("sword", "argent") }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wreath {
    pub kind: String,
    pub fill: Fill,
    /// Fruit, berries, ribbon.
    pub second: Ink,
    pub scale: f64,
}

impl Default for Wreath {
    fn default() -> Self {
        Wreath { kind: "laurel".into(), fill: Fill::from("vert"), second: "or".into(), scale: 1.0 }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Collar {
    pub kind: String,
    pub metal: Ink,
    pub enamel: Ink,
    /// Charge hanging as the badge; empty = none.
    pub badge: String,
    pub text: String,
}

impl Default for Collar {
    fn default() -> Self {
        Collar {
            kind: "chain".into(),
            metal: "or".into(),
            enamel: "azure".into(),
            badge: "cross_maltese".into(),
            text: String::new(),
        }
    }
}

/// Flag hardware.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Hardware {
    /// `none`, `side` (flag pole at the hoist), `crossbar` (hanging gonfalon).
    pub pole: String,
    pub pole_ink: Ink,
    pub finial: String,
    pub finial_ink: Ink,
    pub fringe: bool,
    pub fringe_ink: Ink,
    pub cords: bool,
}

impl Default for Hardware {
    fn default() -> Self {
        Hardware {
            pole: "side".into(),
            pole_ink: "brunatre".into(),
            finial: "spear".into(),
            finial_ink: "or".into(),
            fringe: false,
            fringe_ink: "or".into(),
            cords: false,
        }
    }
}

/// Rendering style. `kind` from [`crate::style`].
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub kind: String,
    /// Strength of the style's effect, 0..1.
    pub amount: f64,
    /// Lighting laid over the field: `none`, `gloss`, `curved`, `bevel`, `spotlight`, `cloth`…
    pub shading: String,
    pub shading_amount: f64,
    /// Surface texture: `none`, `paper`, `linen`, `grunge`, `scratches`, `stone`, `leather`…
    pub texture: String,
    pub texture_amount: f64,
    /// Line art thickness, 1.0 = normal, 0 = none.
    pub outline: f64,
    pub outline_ink: Ink,
    /// Decorative frame around the field, from the frame registry; `none`, or `auto` for
    /// the one that belongs to the style (a moulded gilt rim for armorial shields, a hem for flags).
    pub frame: String,
    pub frame_ink: Ink,
    /// Drop shadow of the whole design, 0..1.
    pub shadow: f64,
    pub seed: u32,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            kind: "armorial".into(),
            amount: 0.5,
            shading: "none".into(),
            shading_amount: 0.5,
            texture: "none".into(),
            texture_amount: 0.4,
            outline: 1.0,
            outline_ink: Ink::Custom(Rgb::hex(0x1a1613)),
            frame: "auto".into(),
            frame_ink: "or".into(),
            shadow: 0.0,
            seed: 1,
        }
    }
}

/// Page behind the design.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Background {
    /// `None` = transparent.
    pub fill: Option<Fill>,
    /// Margin around the design as a fraction of its larger side.
    pub margin: f64,
    /// Nothing behind the design, not even the paper that belongs to a style. `fill` is ignored.
    pub transparent: bool,
}

impl Default for Background {
    fn default() -> Self {
        Background { fill: None, margin: 0.04, transparent: false }
    }
}

/// One step into nested coats, for addressing them from an editor.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CoatStep {
    /// The coat inside `parts[i]`.
    Part(usize),
    /// The coat of the inset layer with this id.
    Inset(u64),
}

impl Document {
    /// A document showing `coat` on `shape`.
    pub fn new(name: &str, shape: &str, coat: Coat) -> Document {
        let mut d = Document {
            name: name.into(),
            shape: Shape::of(shape),
            coat,
            ..Default::default()
        };
        d.assign_ids();
        d
    }

    /// A rectangular flag with the given width / height ratio.
    pub fn flag(name: &str, ratio: f64, coat: Coat) -> Document {
        let mut d = Document::new(name, "flag", coat);
        d.shape.ratio = ratio;
        d
    }

    /// Gives every layer a unique non-zero id, keeping ids that are already unique.
    /// Call after building or loading a document and after pasting layers.
    pub fn assign_ids(&mut self) {
        let mut used = std::collections::BTreeSet::new();
        let mut max = 0;
        self.coat.visit(&mut |c| max = c.layers.iter().map(|l| l.id).fold(max, u64::max));
        self.coat.visit_mut(&mut |c| {
            for l in &mut c.layers {
                // A file may use up the highest ids; counting then starts over.
                while l.id == 0 || !used.insert(l.id) {
                    max = max.wrapping_add(1);
                    l.id = max;
                }
            }
        });
    }

    pub fn coat_at(&self, path: &[CoatStep]) -> Option<&Coat> {
        let mut c = &self.coat;
        for s in path {
            c = match s {
                CoatStep::Part(i) => c.parts.get(*i)?.coat.as_deref()?,
                CoatStep::Inset(id) => c.layers.iter().find(|l| l.id == *id).and_then(|l| match &l.kind {
                    LayerKind::Inset(i) => Some(&*i.coat),
                    _ => None,
                })?,
            };
        }
        Some(c)
    }

    pub fn coat_at_mut(&mut self, path: &[CoatStep]) -> Option<&mut Coat> {
        let mut c = &mut self.coat;
        for s in path {
            c = match s {
                CoatStep::Part(i) => c.parts.get_mut(*i)?.coat.as_deref_mut()?,
                CoatStep::Inset(id) => {
                    c.layers.iter_mut().find(|l| l.id == *id).and_then(|l| match &mut l.kind {
                        LayerKind::Inset(i) => Some(&mut *i.coat),
                        _ => None,
                    })?
                }
            };
        }
        Some(c)
    }

    /// Finds a layer anywhere in the document, with the path of the coat holding it.
    pub fn find_layer(&self, id: u64) -> Option<(Vec<CoatStep>, &Layer)> {
        fn go<'a>(c: &'a Coat, id: u64, path: &mut Vec<CoatStep>) -> Option<&'a Layer> {
            if let Some(l) = c.layers.iter().find(|l| l.id == id) {
                return Some(l);
            }
            for (i, p) in c.parts.iter().enumerate() {
                if let Some(n) = &p.coat {
                    path.push(CoatStep::Part(i));
                    if let Some(l) = go(n, id, path) {
                        return Some(l);
                    }
                    path.pop();
                }
            }
            for l in &c.layers {
                if let LayerKind::Inset(n) = &l.kind {
                    path.push(CoatStep::Inset(l.id));
                    if let Some(l) = go(&n.coat, id, path) {
                        return Some(l);
                    }
                    path.pop();
                }
            }
            None
        }
        let mut path = vec![];
        let l = go(&self.coat, id, &mut path)?;
        Some((path, l))
    }

    pub fn find_layer_mut(&mut self, id: u64) -> Option<&mut Layer> {
        let (path, _) = self.find_layer(id)?;
        self.coat_at_mut(&path)?.layers.iter_mut().find(|l| l.id == id)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("document serialises")
    }

    /// Loads a document, assigning ids. Rejects files from an incompatible newer format. The first
    /// line of the reason is in plain words; a second one may have details for those who write files
    /// by hand.
    pub fn from_json(s: &str) -> Result<Document, String> {
        let mut d: Document = serde_json::from_str(s).map_err(|e| format!("it is damaged, or not a Tabard design\n{e}"))?;
        if d.version > FORMAT_VERSION {
            return Err(format!("it was made by a newer version of Tabard (format {})", d.version));
        }
        d.version = FORMAT_VERSION;
        d.assign_ids();
        Ok(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_of_strange_files_become_unique() {
        let mut coat = Coat::default();
        for id in [u64::MAX, 0, u64::MAX, 1, 0] {
            coat.layers.push(Layer { id, ..Layer::charge("mullet", "or") });
        }
        let d = Document::from_json(&serde_json::to_string(&Document { coat, ..Default::default() }).unwrap()).unwrap();
        let ids: std::collections::BTreeSet<u64> = d.coat.layers.iter().map(|l| l.id).collect();
        assert!(ids.len() == 5 && !ids.contains(&0), "{ids:?}");
    }
}
