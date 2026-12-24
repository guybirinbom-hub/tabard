//! Where a new object fits on a design, and in which colour it can be seen.

use crate::color::{Ink, Tincture, TinctureClass};
use crate::externals::Piece;
use crate::geom::Geom;
use crate::model::{Coat, CoatStep, Document, Drawing, Fill, LayerKind, TextItem, Transform};
use crate::render::{LayerBox, RenderOutput};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _};

/// The coat being worked on, as it was last drawn.
pub struct Site<'a> {
    pub doc: &'a Document,
    pub out: &'a RenderOutput,
    pub path: &'a [CoatStep],
    /// The coat's field in its own axes, and the way from there to the document.
    pub field: Rect,
    pub to_doc: Affine,
}

/// Lettering scaled about the middle of the field, and moved up.
fn scaled(t: &TextItem, k: f64, up: f64) -> TextItem {
    let mut t = t.clone();
    let tr = &mut t.transform;
    (tr.x, tr.y, tr.size) = (0.5 + (tr.x - 0.5) * k, 0.5 + (tr.y - 0.5) * k - up, tr.size * k);
    if t.path.starts_with("circle") {
        t.bend *= k;
    }
    t
}

/// A free place: position as fractions of the field and size as fraction of its shorter side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

const CELLS: usize = 36;

/// Room to leave between lettering and the edge, as a frame may cover that.
const AIR: f64 = 1.1;

fn corners(hit: &BezPath) -> impl Iterator<Item = Point> + '_ {
    hit.elements().iter().filter_map(|e| e.end_point())
}

/// Field and axes of a coat in a small shield, which may be turned and mirrored: the same ones that
/// the layers of the coat get. `None` outside of small shields.
fn in_inset(out: &RenderOutput, path: &[CoatStep]) -> Option<(Rect, Affine)> {
    let (last, id) = path.iter().enumerate().rev().find_map(|(i, s)| match s {
        CoatStep::Inset(id) => Some((i, *id)),
        CoatStep::Part(_) => None,
    })?;
    let b = out.layers.iter().find(|b| b.id == id)?;
    let [o, x, c, y] = b.quad;
    let (w, h) = (o.distance(x), o.distance(y));
    if w < 1e-9 || h < 1e-9 {
        return None;
    }
    let (u, v) = ((x - o) / w, (y - o) / h);
    // Arms are turned and mirrored about their middle.
    let middle = o.midpoint(c);
    let own = b.to_doc.inverse() * middle;
    let to_doc = Affine::new([u.x, u.y, v.x, v.y, middle.x, middle.y]) * Affine::translate(-own.to_vec2());
    let whole = Rect::from_center_size(own, (w, h));
    let back = to_doc.inverse();
    let parts = out.regions.iter().filter(|r| last + 1 < path.len() && r.coat == path).map(|r| (back * r.path.clone()).bounding_box());
    let seen = parts.reduce(|a, b| a.union(b)).map(|r| r.intersect(whole)).filter(|r| r.is_finite() && r.area() > 0.0);
    Some((seen.unwrap_or(whole), to_doc))
}

impl<'a> Site<'a> {
    pub fn new(doc: &'a Document, out: &'a RenderOutput, path: &'a [CoatStep]) -> Site<'a> {
        // Layers know their field exactly; an empty coat only has its regions to go by.
        if let Some(b) = out.layers.iter().find(|b| b.coat == path) {
            return Site { doc, out, path, field: b.field, to_doc: b.to_doc };
        }
        let regions = out.regions.iter().filter(|r| r.coat == path).map(|r| r.path.bounding_box());
        let seen = regions.reduce(|a, b| a.union(b)).filter(|r| r.is_finite() && r.area() > 0.0);
        if let Some((field, to_doc)) = in_inset(out, path) {
            return Site { doc, out, path, field, to_doc };
        }
        let field = if path.is_empty() { out.field } else { seen.unwrap_or(out.field).intersect(out.field) };
        Site { doc, out, path, field, to_doc: Affine::IDENTITY }
    }

    /// The coat under a point of the document: the innermost one there.
    pub fn at(doc: &'a Document, out: &'a RenderOutput, p: Point) -> Site<'a> {
        let coat = out.regions.iter().rev().find(|r| r.path.winding(p) != 0).map_or(&[][..], |r| &r.coat);
        Site::new(doc, out, coat)
    }

    pub fn unit(&self) -> f64 {
        self.field.width().min(self.field.height()).max(1e-6)
    }

    fn coat(&self) -> Option<&Coat> {
        self.doc.coat_at(self.path)
    }

    /// Position in the document as fractions of the field.
    pub fn fraction(&self, p: Point) -> (f64, f64) {
        let q = self.to_doc.inverse() * p;
        ((q.x - self.field.x0) / self.field.width().max(1e-9), (q.y - self.field.y0) / self.field.height().max(1e-9))
    }

    fn point(&self, x: f64, y: f64) -> Point {
        self.to_doc * Point::new(self.field.x0 + self.field.width() * x, self.field.y0 + self.field.height() * y)
    }

    fn inside(&self, p: Point) -> bool {
        self.out.regions.iter().any(|r| r.coat.starts_with(self.path) && r.path.winding(p) != 0)
    }

    /// Boxes of what reaches over the field from outside.
    fn covering(&self) -> impl Iterator<Item = Rect> + '_ {
        let above = |p: Piece| matches!(p, Piece::Helm | Piece::Crown | Piece::Motto);
        self.out.pieces.iter().filter(move |b| above(b.piece)).map(|b| b.rect)
    }

    /// Outlines of what already lies on this coat.
    fn taken(&self) -> Vec<&BezPath> {
        let edging = |id: u64| {
            let layer = self.coat().and_then(|c| c.layers.iter().find(|l| l.id == id));
            // Text and strewn charges may be laid over; a bordure only narrows the field.
            layer.is_none_or(|l| !l.visible)
        };
        self.out.layers.iter().filter(|b| b.coat == self.path && !edging(b.id)).map(|b| &b.hit).collect()
    }

    /// Layers added since the picture was drawn, by their position and size alone.
    fn pending(&self) -> Vec<&Transform> {
        let drawn = |id: u64| self.out.layers.iter().any(|b| b.id == id && b.coat == self.path);
        let layers = self.coat().map_or(&[][..], |c| &c.layers);
        layers.iter().filter(|l| l.visible && !drawn(l.id)).filter_map(|l| l.transform()).collect()
    }

    /// The best place for one more object: as large as the space allows and preferably in the
    /// middle. When the field is full, a smaller object in the centre.
    pub fn free_spot(&self) -> Spot {
        let taken = self.taken();
        let pending = self.pending();
        let (w, h) = (self.field.width() / self.unit(), self.field.height() / self.unit());
        let long = w.max(h);
        let step = long / CELLS as f64;
        let (nx, ny) = ((w / step).round().max(2.0) as usize, (h / step).round().max(2.0) as usize);
        let center = |x: usize, y: usize| ((x as f64 + 0.5) / nx as f64, (y as f64 + 0.5) / ny as f64);
        let blocked: Vec<(f64, f64)> = (0..ny)
            .flat_map(|y| (0..nx).map(move |x| center(x, y)))
            .filter(|&(x, y)| {
                let p = self.point(x, y);
                let on = |t: &&Transform| ((x - t.x) * w).hypot((y - t.y) * h) < t.size * 0.5;
                !self.inside(p) || taken.iter().any(|t| t.winding(p) != 0) || pending.iter().any(on) || self.covering().any(|r| r.contains(p))
            })
            .map(|(x, y)| (x * w, y * h))
            .collect();
        // Free half-width around a place, in units. A little rounder than a square, as charges are.
        let room = |x: f64, y: f64| {
            let edge = (x * w).min((1.0 - x) * w).min(y * h).min((1.0 - y) * h);
            blocked.iter().map(|&(bx, by)| {
                let (dx, dy) = ((bx - x * w).abs(), (by - y * h).abs());
                dx.max(dy).max((dx + dy) * 0.7) - step / 2.0
            }).fold(edge, f64::min)
        };
        let mut best = (0.0, Spot { x: 0.5, y: 0.5, size: 0.0 });
        let (px, py) = (2 * nx, 2 * ny);
        for iy in 1..py {
            for ix in 1..px {
                let (x, y) = (ix as f64 / px as f64, iy as f64 / py as f64);
                let r = room(x, y);
                // Symmetry is worth more than a few percent of size.
                let off = (x - 0.5).abs() * 0.5 + (y - 0.47).abs() * 0.12 + if ix * 2 == px { 0.0 } else { 0.12 };
                let score = r * (1.0 - off);
                if score > best.0 + 1e-9 {
                    best = (score, Spot { x, y, size: r * 2.0 });
                }
            }
        }
        let Spot { x, y, size } = best.1;
        if size < 0.13 {
            return Spot { x: 0.5, y: 0.5, size: 0.4 };
        }
        Spot { x, y, size: (size * 0.86).clamp(0.1, 0.74) }
    }

    /// Shrinks and shifts lettering made for a square until all of it lies on the field, and beside
    /// the lettering already there if possible: a second legend runs inside the first.
    pub fn fit_text(&self, lines: &mut [TextItem]) {
        let geom = Geom::rect(self.field);
        let layers = self.coat().map_or(&[][..], |c| &c.layers);
        let there: Vec<BezPath> = layers
            .iter()
            .filter(|l| l.visible)
            .filter_map(|l| if let LayerKind::Text(t) = &l.kind { Some(crate::text::layout_among(self.doc, t, layers, &geom).hit) } else { None })
            .collect();
        let meet = |a: &BezPath, b: &BezPath| a.bounding_box().overlaps(b.bounding_box()) && corners(a).any(|p| b.winding(p) != 0);
        let free = |hit: &BezPath| there.iter().all(|t| !meet(hit, t) && !meet(t, hit));
        for apart in [true, false] {
            for step in 0..=12 {
                let k = 1.0 - f64::from(step) * 0.05;
                for up in [0.0, 0.04, 0.08, 0.12] {
                    let moved: Vec<TextItem> = lines.iter().map(|t| scaled(t, k, up)).collect();
                    let mut hits = moved.iter().map(|t| crate::text::layout(self.doc, t, &geom).hit);
                    if hits.all(|h| self.covers(&h, AIR) && (!apart || free(&h))) {
                        lines.clone_from_slice(&moved);
                        return;
                    }
                }
            }
        }
    }

    /// Whether the field reaches under all of `hit`, blown up by `air` from the middle.
    fn covers(&self, hit: &BezPath, air: f64) -> bool {
        let middle = self.field.center();
        corners(hit).all(|p| self.inside(self.to_doc * (middle + (p - middle) * air)))
    }

    fn patches(&self, t: &TextItem) -> BezPath {
        let layers = self.coat().map_or(&[][..], |c| &c.layers);
        crate::text::layout_among(self.doc, t, layers, &Geom::rect(self.field)).hit
    }

    /// Ids of the bands and discs that a text stands on without leaving them.
    pub fn grounds(&self, t: &TextItem) -> Vec<u64> {
        let letters = self.to_doc * self.patches(t);
        if letters.elements().is_empty() {
            return vec![];
        }
        self.bands().filter(|(_, b)| within(&letters, b)).map(|(id, _)| id).collect()
    }

    fn bands(&self) -> impl Iterator<Item = (u64, &'a BezPath)> + '_ {
        let is_band = |id: u64| self.coat().and_then(|c| c.layers.iter().find(|l| l.id == id)).is_some_and(|l| l.visible && matches!(l.kind, LayerKind::Ordinary(_)));
        self.out.layers.iter().filter(move |b| b.coat == self.path && is_band(b.id)).map(|b| (b.id, &b.hit))
    }

    /// Whether letters lie on one of the charges, of which only the boxes are known, or below a helm.
    pub fn is_crossed(&self, t: &TextItem) -> bool {
        let letters = (self.to_doc * self.patches(t)).bounding_box();
        let is_charge = |id: u64| {
            let layer = self.coat().and_then(|c| c.layers.iter().find(|l| l.id == id));
            layer.is_some_and(|l| l.visible && matches!(&l.kind, LayerKind::Charges(g) if g.arrangement.kind != "semy"))
        };
        let charges = self.out.layers.iter().filter(|b| b.coat == self.path && is_charge(b.id));
        charges.flat_map(|b| b.hit.elements().chunk_by(|_, e| !matches!(e, PathEl::MoveTo(_))))
            .filter_map(|c| c.iter().filter_map(|e| e.end_point()).map(|p| Rect::from_points(p, p)).reduce(|a, b| a.union(b)))
            .chain(self.covering())
            .any(|c| c.overlaps(letters))
    }

    /// Finds the place for a new line of text that was fitted to an empty field: all of it on a disc
    /// or band in the middle, or beside the charges if it `may_move`.
    pub fn settle(&self, t: &mut TextItem, may_move: bool) {
        let most = t.transform.size;
        let middle = self.point(t.transform.x, t.transform.y);
        if let Some((band, _)) = self.bands().filter(|(_, b)| b.winding(middle) != 0).last() {
            if let Some(on) = self.shrunk(t, most, &[band]).filter(|on| on.transform.size > most * 0.5) {
                *t = on;
            }
        }
        if !may_move || !self.is_crossed(t) {
            return;
        }
        let mut best = (most * 0.4, t.clone());
        for step in 4..=46 {
            let mut at = t.clone();
            at.transform.y = f64::from(step) / 50.0;
            for size in (8..=20).rev().map(|s| most * f64::from(s) / 20.0).take_while(|s| *s > best.0) {
                at.transform.size = size;
                if self.is_inside(&at) && !self.is_crossed(&at) {
                    best = (size, at);
                    break;
                }
            }
        }
        *t = best.1;
    }

    /// Whether some of a text is cut off by the edge of the field.
    pub fn cuts(&self, t: &TextItem) -> bool {
        !self.covers(&self.patches(t), 1.0)
    }

    /// Whether a text lies well within the field, clear of a frame.
    pub fn is_inside(&self, t: &TextItem) -> bool {
        self.covers(&self.patches(t), AIR)
    }

    /// The text where it is, no larger than `most` and smaller if it has to be, to lie well within
    /// the field and the bands with the ids `grounds`. `None` if it does not at any size.
    pub fn shrunk(&self, t: &TextItem, most: f64, grounds: &[u64]) -> Option<TextItem> {
        let grounds: Vec<&BezPath> = self.bands().filter(|(id, _)| grounds.contains(id)).map(|(_, b)| b).collect();
        let fits = |t: &TextItem| {
            let letters = self.patches(t);
            self.covers(&letters, AIR) && (grounds.is_empty() || grounds.iter().all(|g| within(&(self.to_doc * &letters), g)))
        };
        let sized = |size: f64| {
            let mut s = t.clone();
            if s.path.starts_with("circle") {
                s.bend *= size / s.transform.size.max(1e-6);
            }
            s.transform.size = size;
            s
        };
        if fits(&sized(most)) {
            return Some(sized(most));
        }
        let (mut low, mut high) = (LEAST.min(most), most);
        if !fits(&sized(low)) {
            return None;
        }
        for _ in 0..8 {
            let middle = (low + high) / 2.0;
            if fits(&sized(middle)) { low = middle } else { high = middle }
        }
        Some(sized(low))
    }

    /// Brings a text that runs over the edge back onto the field: smaller, or in the middle if there
    /// is much more room.
    pub fn make_fit(&self, t: &TextItem) -> TextItem {
        let most = t.transform.size;
        let mut central = t.clone();
        (central.transform.x, central.transform.y) = (0.5, if self.field.height() > self.field.width() { 0.44 } else { 0.5 });
        let (here, there) = (self.shrunk(t, most, &[]), self.shrunk(&central, most, &[]));
        let size = |t: &Option<TextItem>| t.as_ref().map_or(0.0, |t| t.transform.size);
        if size(&here) >= size(&there) * 0.6 { here } else { there }.unwrap_or_else(|| t.clone())
    }

    /// The words of a text on as many lines as let them be largest, up to `most`.
    pub fn on_lines(&self, t: &TextItem, most: f64) -> TextItem {
        let words: Vec<&str> = t.text.split_whitespace().collect();
        let mut best = self.make_fit(t);
        for n in 2..=words.len().min(8) {
            let lines = TextItem { text: broken(&words, n), ..t.clone() };
            let sized = self.make_fit(&TextItem { transform: Transform { size: most, ..lines.transform }, ..lines });
            // One line more has to be worth it.
            if sized.transform.size > best.transform.size * 1.08 && self.is_inside(&sized) {
                best = sized;
            }
        }
        best
    }

    /// Fills seen within `size` of a place, topmost layer first where layers overlap.
    pub fn under(&self, x: f64, y: f64, size: f64) -> Vec<Fill> {
        let mut out: Vec<Fill> = vec![];
        let r = size * 0.3 * self.unit();
        for (dx, dy) in [(0.0, 0.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, -1.2), (0.0, 1.2), (-1.2, 0.0), (1.2, 0.0)] {
            let p = self.point(x + dx * r / self.field.width(), y + dy * r / self.field.height());
            for f in p.is_finite().then(|| self.seen_at(p, &|_, _| true)).unwrap_or_default() {
                if !out.contains(&f) {
                    out.push(f);
                }
            }
        }
        out
    }

    /// Fills that a layer lies on, looked up at each of its copies or letters, without itself and
    /// what is above it. None where nobody can say: before it was drawn, or on something counterchanged.
    pub fn beneath(&self, id: u64) -> Vec<Fill> {
        let Some(own) = self.out.layers.iter().find(|b| b.id == id && b.coat == self.path) else { return vec![] };
        let lower: Vec<u64> = self.coat().map_or(&[][..], |c| &c.layers).iter().take_while(|l| l.id != id).map(|l| l.id).collect();
        // What lies in the arms of a layer is as high as that.
        let counts = |coat: &[CoatStep], layer: Option<u64>| match coat.get(self.path.len()) {
            Some(CoatStep::Inset(i)) => lower.contains(i),
            Some(CoatStep::Part(_)) => true,
            None => layer.is_none_or(|i| lower.contains(&i)),
        };
        let changing = |b: &&LayerBox| {
            let layer = self.doc.coat_at(&b.coat).and_then(|c| c.layers.iter().find(|l| l.id == b.id));
            layer.is_some_and(|l| match &l.kind {
                LayerKind::Ordinary(o) => o.counterchanged,
                LayerKind::Charges(g) => g.counterchanged,
                _ => false,
            })
        };
        let boxes: Vec<Rect> = own.hit.elements().chunk_by(|_, e| !matches!(e, PathEl::MoveTo(_)))
            .filter_map(|c| c.iter().filter_map(|e| e.end_point()).map(|p| Rect::from_points(p, p)).reduce(|a, b| a.union(b)))
            .collect();
        let changing: Vec<&LayerBox> = self.out.layers.iter().filter(|b| b.coat.starts_with(self.path) && counts(&b.coat, Some(b.id))).filter(changing).collect();
        let mut out: Vec<Fill> = vec![];
        for b in boxes.iter().step_by(boxes.len().div_ceil(24).max(1)) {
            for (dx, dy) in [(0.0, 0.0), (-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (-0.25, 0.25)] {
                let p = b.center() + kurbo::Vec2::new(dx * b.width(), dy * b.height());
                if !p.is_finite() {
                    continue;
                }
                if changing.iter().any(|b| b.hit.winding(p) != 0) {
                    return vec![];
                }
                for f in self.seen_at(p, &counts) {
                    if !out.contains(&f) {
                        out.push(f);
                    }
                }
            }
        }
        out
    }

    /// `counts` says which layers to look at, by the coat they are in and their id, and which regions.
    fn seen_at(&self, p: Point, counts: &dyn Fn(&[CoatStep], Option<u64>) -> bool) -> Vec<Fill> {
        let mut out = vec![];
        for b in self.out.layers.iter().rev().filter(|b| b.coat.starts_with(self.path) && counts(&b.coat, Some(b.id)) && b.hit.winding(p) != 0) {
            let Some(l) = self.doc.coat_at(&b.coat).and_then(|c| c.layers.iter().find(|l| l.id == b.id)) else { continue };
            match &l.kind {
                LayerKind::Ordinary(o) if !o.counterchanged => out.push(o.fill.clone()),
                LayerKind::Drawing(Drawing { fill: Some(f), .. }) => out.push(f.clone()),
                // A charge is known only by its box, where what lies beneath shows as well.
                LayerKind::Charges(g) if !g.counterchanged && g.arrangement.kind != "semy" => {
                    out.push(g.fill.clone());
                    continue;
                }
                _ => continue,
            }
            return out;
        }
        let region = self.out.regions.iter().rev().find(|r| r.coat.starts_with(self.path) && counts(&r.coat, None) && r.path.winding(p) != 0);
        out.extend(region.and_then(|r| self.doc.coat_at(&r.coat)?.parts.get(r.part)).map(|p| p.fill.clone()));
        out
    }

    /// Colour for an object on top of `under`: metal on colour and colour on metal, clearly
    /// visible, and preferably one the design already uses.
    pub fn ink_on(&self, under: &[Fill]) -> Ink {
        ink_on(self.doc, under)
    }
}

fn within(letters: &BezPath, ground: &BezPath) -> bool {
    corners(letters).all(|p| ground.winding(p) != 0)
}

/// Height of the smallest letters that a text is shrunk to by itself.
const LEAST: f64 = 0.008;

/// Words on `n` lines that are as equally long as possible.
fn broken(words: &[&str], n: usize) -> String {
    let long = |w: &[&str]| w.iter().map(|w| w.chars().count() + 1).sum::<usize>();
    let fill = |most: usize| {
        let mut lines: Vec<Vec<&str>> = vec![vec![]];
        for w in words {
            if lines.last().is_some_and(|l| !l.is_empty() && long(l) + w.chars().count() + 1 > most) {
                lines.push(vec![]);
            }
            lines.last_mut().into_iter().for_each(|l| l.push(w));
        }
        lines
    };
    let lines = (1..=long(words)).map(fill).find(|l| l.len() <= n).unwrap_or_default();
    lines.iter().map(|l| l.join(" ")).collect::<Vec<_>>().join("\n")
}

/// See [`Site::ink_on`].
pub fn ink_on(doc: &Document, under: &[Fill]) -> Ink {
    use Tincture::*;
    let used = used_inks(&doc.coat);
    let grounds: Vec<Ink> = under.iter().flat_map(Fill::inks).collect();
    let is_metal = |i: Ink| match i {
        Ink::T(t) if t.class() == TinctureClass::Metal => true,
        Ink::T(t) if t.class() == TinctureClass::Colour => false,
        other => doc.palette.resolve(other).luminance() > 0.35,
    };
    let score = |rank: usize, t: Tincture| {
        let c = doc.palette.get(t);
        let contrast = grounds.iter().map(|g| c.contrast(doc.palette.resolve(*g))).fold(21.0, f64::min);
        let clash = grounds.iter().filter(|g| is_metal(**g) == is_metal(Ink::T(t))).count() as f64;
        let known = if used.contains(&Ink::T(t)) { 0.6 } else { 0.0 };
        // An equally bright colour would hardly show.
        let contrast = if contrast < 1.4 { -3.0 } else { contrast.min(4.5) };
        contrast - clash * 1.5 + known - rank as f64 * 0.25
    };
    let choices = [Or, Gules, Argent, Azure, Sable, Vert];
    let best = choices.iter().enumerate().max_by(|a, b| score(a.0, *a.1).total_cmp(&score(b.0, *b.1)));
    Ink::T(best.map_or(Or, |b| *b.1))
}

fn used_inks(coat: &Coat) -> Vec<Ink> {
    let mut out = vec![];
    coat.visit(&mut |c| {
        for l in &c.layers {
            match &l.kind {
                LayerKind::Ordinary(o) => out.extend(o.fill.inks()),
                LayerKind::Charges(g) => out.extend(g.fill.inks()),
                LayerKind::Text(t) => out.push(t.ink),
                _ => {}
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Layer;
    use crate::render::{render, RenderOptions};

    fn draw(shape: &str, coat: Coat) -> (Document, RenderOutput) {
        let mut d = Document::new("t", shape, coat);
        d.assign_ids();
        let out = render(&d, &RenderOptions { draft: true, ..Default::default() });
        (d, out)
    }

    #[test]
    fn an_empty_field_gets_one_large_charge_in_the_middle() {
        for shape in ["heater", "flag", "circle"] {
            let (d, out) = draw(shape, Coat::plain("azure"));
            let s = Site::new(&d, &out, &[]).free_spot();
            assert!((s.x - 0.5).abs() < 1e-9 && (0.35..0.6).contains(&s.y) && s.size > 0.5, "{shape} {s:?}");
        }
    }

    #[test]
    fn a_second_charge_avoids_the_first() {
        let (d, out) = draw("heater", Coat::plain("azure").with(Layer::ordinary("fess", "or")));
        let s = Site::new(&d, &out, &[]).free_spot();
        assert!(s.size > 0.15 && (s.y - 0.45).abs() > 0.15, "{s:?}");
        let p = Site::new(&d, &out, &[]).point(s.x, s.y);
        assert_eq!(out.layers[0].hit.winding(p), 0);
    }

    #[test]
    fn metal_goes_on_colour_and_colour_on_metal() {
        let doc = Document::default();
        let class = |under: &[&str]| {
            let f: Vec<Fill> = under.iter().map(|u| Fill::from(*u)).collect();
            match ink_on(&doc, &f) {
                Ink::T(t) => t.class(),
                _ => panic!(),
            }
        };
        for dark in ["azure", "gules", "sable", "vert", "purpure"] {
            assert_eq!(class(&[dark]), TinctureClass::Metal, "{dark}");
        }
        for light in ["or", "argent"] {
            assert_eq!(class(&[light]), TinctureClass::Colour, "{light}");
        }
    }

    #[test]
    fn colours_show_on_all_that_lies_beneath() {
        let doc = Document::default();
        let on = |inks: &[&str]| ink_on(&doc, &inks.iter().map(|i| Fill::from(*i)).collect::<Vec<_>>());
        assert_eq!(on(&["or", "azure"]), "argent".into());
        assert_eq!(on(&["or", "azure", "gules"]), "argent".into());
    }

    #[test]
    fn colours_come_from_what_lies_beneath() {
        let coat = Coat::plain("azure").with(Layer::ordinary("fess", "or"));
        let (d, out) = draw("flag", coat);
        let site = Site::new(&d, &out, &[]);
        assert_eq!(site.under(0.5, 0.5, 0.1), vec![Fill::from("or")]);
        assert_eq!(site.under(0.5, 0.1, 0.05), vec![Fill::from("azure")]);
        assert_eq!(site.under(0.5, 0.5, 0.9).len(), 2);
        assert!(site.under(9.0, 9.0, f64::NAN).is_empty());
        // The field shows around a charge.
        let coat = Coat::plain("azure").with(Layer::charge("mullet", "or").at(0.5, 0.5, 0.6));
        let (d, out) = draw("flag", coat);
        assert_eq!(Site::new(&d, &out, &[]).under(0.5, 0.5, 0.1), ["or", "azure"].map(Fill::from));
    }

    #[test]
    fn a_full_field_still_has_an_answer() {
        let (d, out) = draw("heater", Coat::plain("azure").with(Layer::charge("mullet", "or").at(0.5, 0.5, 2.5)));
        let s = Site::new(&d, &out, &[]).free_spot();
        assert_eq!((s.x, s.y), (0.5, 0.5));
        let gone = [CoatStep::Inset(77)];
        assert!(Site::new(&d, &out, &gone).free_spot().size > 0.0);
    }

    #[test]
    fn legends_shrink_to_fit_a_shield() {
        let doc = Document::new("t", "heater", Coat::plain("argent"));
        let out = render(&doc, &Default::default());
        let site = Site::new(&doc, &out, &[]);
        let ring = TextItem { text: "ALL ROUND THE SHIELD".into(), path: "circle_full".into(), bend: 0.45, ..Default::default() };
        let mut lines = [ring.clone()];
        site.fit_text(&mut lines);
        assert!(lines[0].bend < 0.45 && lines[0].bend > 0.25, "{:?}", lines[0]);
        let mut short = [TextItem { text: "A".into(), ..ring }];
        short[0].path = "straight".into();
        let before = short.clone();
        site.fit_text(&mut short);
        assert_eq!(short, before);
    }

    #[test]
    fn long_words_are_brought_back_onto_the_field() {
        for (shape, ratio) in [("heater", 1.2), ("flag", 0.6), ("circle", 1.0), ("pennant", 0.6)] {
            let (mut doc, _) = draw(shape, Coat::plain("argent"));
            doc.shape.ratio = ratio;
            let out = render(&doc, &Default::default());
            let site = Site::new(&doc, &out, &[]);
            let words = "Bjorn the mighty and his very long and brave family of the north";
            let t = TextItem { text: words.into(), font: "futhark".into(), transform: Transform { size: 0.13, ..Default::default() }, ..Default::default() };
            assert!(site.cuts(&t), "{shape}");
            let one = site.make_fit(&t);
            assert!(site.is_inside(&one) && !site.cuts(&one), "{shape} {one:?}");
            let many = site.on_lines(&t, 0.13);
            assert!(site.is_inside(&many) && many.transform.size > one.transform.size * 1.5, "{shape} {many:?}");
            assert_eq!(many.text.replace('\n', " "), words);
            // A text far out comes back to the middle.
            let out = TextItem { text: "Bjorn".into(), transform: Transform { x: 1.4, ..t.transform }, ..t };
            assert_eq!(site.make_fit(&out).transform.x, 0.5, "{shape}");
        }
    }

    #[test]
    fn a_new_text_stands_beside_a_charge_and_stays_on_a_disc() {
        let words = || TextItem { text: "Your words".into(), font: "futhark".into(), transform: Transform { y: 0.42, size: 0.13, ..Default::default() }, ..Default::default() };
        for (shape, charge) in [("heater", "lion_rampant"), ("circle", "eagle_displayed"), ("flag", "lion_rampant")] {
            let (doc, out) = draw(shape, Coat::plain("argent").with(Layer::charge(charge, "gules").at(0.5, 0.5, 0.5)));
            let site = Site::new(&doc, &out, &[]);
            let mut t = words();
            site.settle(&mut t, true);
            assert!(!site.is_crossed(&t) && site.is_inside(&t), "{shape} {t:?}");
        }
        let mut disc = Layer::ordinary("sun_disc", "argent");
        disc = disc.ord(|o| o.size = 1.1);
        let (doc, out) = draw("circle", Coat::plain("azure").with(disc));
        let site = Site::new(&doc, &out, &[]);
        let mut t = words();
        t.transform.y = 0.5;
        assert!(site.grounds(&t).is_empty());
        site.settle(&mut t, true);
        let on = site.grounds(&t);
        assert_eq!(on.len(), 1);
        t.text.push_str(" and more of them");
        let longer = site.shrunk(&t, 0.13, &on).unwrap();
        assert!(longer.transform.size < t.transform.size && site.grounds(&longer).len() == 1);
        // A motto shrinks onto the disc, but stays low.
        let mut motto = words();
        (motto.path, motto.bend, motto.transform.y) = ("arc_down".into(), 0.42, 0.62);
        site.settle(&mut motto, false);
        assert!(motto.transform.y == 0.62 && site.grounds(&motto).len() == 1, "{motto:?}");
        // With no room at all, it stays where it was.
        let (doc, out) = draw("heater", Coat::plain("argent").with(Layer::charge("lion_rampant", "gules").at(0.5, 0.5, 1.6)));
        let mut t = words();
        Site::new(&doc, &out, &[]).settle(&mut t, true);
        assert_eq!(t, words());
    }

    #[test]
    fn lines_are_equally_long() {
        let words: Vec<&str> = "the quick brown fox jumps over the lazy dog".split(' ').collect();
        assert_eq!(broken(&words, 3), "the quick brown\nfox jumps over\nthe lazy dog");
        assert_eq!(broken(&words, 1), words.join(" "));
        assert_eq!(broken(&["a"], 4), "a");
    }

    #[test]
    fn a_second_legend_runs_inside_the_first() {
        let ring = |path: &str, bend: f64| TextItem { text: "SIGILLVM CIVITATIS".into(), path: path.into(), bend, ..Default::default() };
        let coat = Coat::plain("argent").with(Layer::new(LayerKind::Text(ring("circle_top", 0.38))));
        let (doc, out) = draw("circle", coat);
        let site = Site::new(&doc, &out, &[]);
        let mut lines = [ring("circle_full", 0.38)];
        site.fit_text(&mut lines);
        assert!(lines[0].bend + lines[0].transform.size < 0.38 && lines[0].bend > 0.15, "{:?}", lines[0]);
    }

    #[test]
    fn nothing_new_hides_behind_a_helm() {
        let mut doc = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("lion_rampant", "or").at(0.5, 0.5, 0.75)));
        [Piece::Helm, Piece::Motto].into_iter().for_each(|p| p.add(&mut doc));
        let out = render(&doc, &Default::default());
        let site = Site::new(&doc, &out, &[]);
        let at = site.free_spot();
        // Touching is no harm.
        let r = at.size * 0.48 * site.unit();
        let place = Rect::from_center_size(site.point(at.x, at.y), (2.0 * r, 2.0 * r));
        assert!(site.covering().count() > 1 && !site.covering().any(|c| c.overlaps(place)), "{at:?}");
    }

    #[test]
    fn what_lies_beneath_a_layer() {
        let coat = Coat::divided("per_pale", vec!["or".into(), "azure".into()])
            .with(Layer::ordinary("fess", "gules"))
            .with(Layer::charge("mullet", "or").at(0.5, 0.45, 0.15))
            .with(Layer::charge("mullet", "or").at(0.25, 0.15, 0.1))
            .with(Layer::ordinary("chief", "vert"));
        let (doc, out) = draw("heater", coat);
        let site = Site::new(&doc, &out, &[]);
        let ids: Vec<u64> = doc.coat.layers.iter().map(|l| l.id).collect();
        assert_eq!(site.beneath(ids[1]), [Fill::from("gules")], "the band");
        assert_eq!(site.beneath(ids[2]), [Fill::from("or")], "the field, not the chief that covers it");
        assert_eq!(site.beneath(ids[0]).len(), 2, "both halves");
        assert!(site.beneath(999).is_empty());
    }

    #[test]
    fn quick_clicks_do_not_pile_up() {
        let mut doc = Document::new("t", "heater", Coat::plain("argent"));
        let out = render(&doc, &Default::default());
        let first = Site::new(&doc, &out, &[]).free_spot();
        doc.coat.layers.push(crate::model::Layer::charge("lion_rampant", "gules").at(first.x, first.y, first.size));
        // The picture still shows the empty shield.
        let second = Site::new(&doc, &out, &[]).free_spot();
        assert!((second.x - first.x).hypot(second.y - first.y) > 0.2, "{first:?} {second:?}");
    }

    #[test]
    fn empty_small_shields_have_the_axes_of_their_layers() {
        let divided = || {
            let mut c = Coat::divided("per_fess", vec!["or".into(), "vert".into()]);
            c.parts[1].coat = Some(Box::new(Coat::plain("argent")));
            c
        };
        for (flip, turn, inner, part) in [(true, 0.0, Coat::plain("or"), None), (false, 45.0, Coat::plain("or"), None), (true, 30.0, divided(), Some(1))] {
            // One in another, so that both turns count.
            let mut inset = Layer::inset("heater", inner).at(0.6, 0.4, 0.5);
            let t = inset.transform_mut().unwrap();
            (t.flip_x, t.rotate, t.stretch) = (flip, turn, 1.4);
            let mut outer = Layer::inset("square", Coat::plain("gules").with(inset)).at(0.3, 0.5, 0.6);
            outer.transform_mut().unwrap().rotate = 20.0;
            let (mut doc, out) = draw("square", Coat::plain("azure").with(outer));
            let LayerKind::Inset(i) = &doc.coat.layers[0].kind else { panic!() };
            let mut path = vec![CoatStep::Inset(doc.coat.layers[0].id), CoatStep::Inset(i.coat.layers[0].id)];
            path.extend(part.map(CoatStep::Part));
            let empty = Site::new(&doc, &out, &path);
            let (field, to_doc) = (empty.field, empty.to_doc);
            doc.coat_at_mut(&path).unwrap().layers.push(Layer::charge("mullet", "gules"));
            doc.assign_ids();
            let out = render(&doc, &RenderOptions { draft: true, ..Default::default() });
            let full = Site::new(&doc, &out, &path);
            assert!(out.layers.iter().any(|b| b.coat == path));
            for (x, y) in [(field.x0, field.y0), (field.x1, field.y1)] {
                let at = to_doc * Point::new(x, y);
                let (u, v) = full.fraction(at);
                assert!((at - full.to_doc * Point::new(x, y)).hypot() < 0.5, "other axes, {flip} {turn}");
                assert!((u - if x == field.x0 { 0.0 } else { 1.0 }).abs() < 0.01 && (v - if y == field.y0 { 0.0 } else { 1.0 }).abs() < 0.01, "{flip} {turn}: {u} {v}");
            }
        }
    }
}
