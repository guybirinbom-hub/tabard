//! Where a new object fits on a design, and in which colour it can be seen.

use crate::color::{Ink, Tincture, TinctureClass};
use crate::geom::Geom;
use crate::model::{Coat, CoatStep, Document, Drawing, Fill, LayerKind, TextItem, Transform};
use crate::render::RenderOutput;
use kurbo::{Affine, BezPath, Point, Rect, Shape as _};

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

impl<'a> Site<'a> {
    pub fn new(doc: &'a Document, out: &'a RenderOutput, path: &'a [CoatStep]) -> Site<'a> {
        // Layers know their field exactly; an empty coat only has its regions to go by.
        if let Some(b) = out.layers.iter().find(|b| b.coat == path) {
            return Site { doc, out, path, field: b.field, to_doc: b.to_doc };
        }
        let regions = out.regions.iter().filter(|r| r.coat == path).map(|r| r.path.bounding_box());
        let seen = regions.reduce(|a, b| a.union(b)).filter(|r| r.is_finite() && r.area() > 0.0);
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
                !self.inside(p) || taken.iter().any(|t| t.winding(p) != 0) || pending.iter().any(on)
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
        let middle = self.field.center();
        let corners = |hit: &BezPath| -> Vec<Point> { hit.elements().iter().filter_map(|e| e.end_point()).collect() };
        // With some air, as a frame may cover the edge.
        let inside = |hit: &BezPath| corners(hit).iter().all(|p| self.inside(self.to_doc * (middle + (*p - middle) * 1.1)));
        let layers = self.coat().map_or(&[][..], |c| &c.layers);
        let there: Vec<BezPath> = layers
            .iter()
            .filter(|l| l.visible)
            .filter_map(|l| if let LayerKind::Text(t) = &l.kind { Some(crate::text::layout_among(self.doc, t, layers, &geom).hit) } else { None })
            .collect();
        let meet = |a: &BezPath, b: &BezPath| a.bounding_box().overlaps(b.bounding_box()) && corners(a).iter().any(|p| b.winding(*p) != 0);
        let free = |hit: &BezPath| there.iter().all(|t| !meet(hit, t) && !meet(t, hit));
        for apart in [true, false] {
            for step in 0..=12 {
                let k = 1.0 - f64::from(step) * 0.05;
                for up in [0.0, 0.04, 0.08, 0.12] {
                    let moved: Vec<TextItem> = lines.iter().map(|t| scaled(t, k, up)).collect();
                    let mut hits = moved.iter().map(|t| crate::text::layout(self.doc, t, &geom).hit);
                    if hits.all(|h| inside(&h) && (!apart || free(&h))) {
                        lines.clone_from_slice(&moved);
                        return;
                    }
                }
            }
        }
    }

    /// Fills seen within `size` of a place, topmost layer first where layers overlap.
    pub fn under(&self, x: f64, y: f64, size: f64) -> Vec<Fill> {
        let mut out: Vec<Fill> = vec![];
        let r = size * 0.3 * self.unit();
        for (dx, dy) in [(0.0, 0.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, -1.2), (0.0, 1.2), (-1.2, 0.0), (1.2, 0.0)] {
            let p = self.point(x + dx * r / self.field.width(), y + dy * r / self.field.height());
            for f in p.is_finite().then(|| self.seen_at(p)).unwrap_or_default() {
                if !out.contains(&f) {
                    out.push(f);
                }
            }
        }
        out
    }

    fn seen_at(&self, p: Point) -> Vec<Fill> {
        let mut out = vec![];
        for b in self.out.layers.iter().rev().filter(|b| b.coat.starts_with(self.path) && b.hit.winding(p) != 0) {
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
        let region = self.out.regions.iter().rev().find(|r| r.coat.starts_with(self.path) && r.path.winding(p) != 0);
        out.extend(region.and_then(|r| self.doc.coat_at(&r.coat)?.parts.get(r.part)).map(|p| p.fill.clone()));
        out
    }

    /// Colour for an object on top of `under`: metal on colour and colour on metal, clearly
    /// visible, and preferably one the design already uses.
    pub fn ink_on(&self, under: &[Fill]) -> Ink {
        ink_on(self.doc, under)
    }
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
    fn quick_clicks_do_not_pile_up() {
        let mut doc = Document::new("t", "heater", Coat::plain("argent"));
        let out = render(&doc, &Default::default());
        let first = Site::new(&doc, &out, &[]).free_spot();
        doc.coat.layers.push(crate::model::Layer::charge("lion_rampant", "gules").at(first.x, first.y, first.size));
        // The picture still shows the empty shield.
        let second = Site::new(&doc, &out, &[]).free_spot();
        assert!((second.x - first.x).hypot(second.y - first.y) > 0.2, "{first:?} {second:?}");
    }
}
