//! A design taken apart around some of its layers, so that these can be moved, turned and resized
//! on the screen without drawing anything.
//!
//! It takes five pictures: the design without the layers, the layers alone, and what lies over them
//! on black, grey and white, which tells how light and shade fall on whatever comes to lie below.
//! Styles that turn the finished coat into lines or grain need three: there the layers are drawn in
//! the light of the place they came from, and what lies over them by itself; see [`Lifting`].

use super::cut::{self, Outline};
use super::glass::{Glass, Panes, Spot};
use super::Done;
use eframe::egui::{self, pos2, vec2, Color32, Mesh, Painter, Pos2, Rect, TextureHandle, TextureOptions};
use std::sync::Arc;
use tabard_core::kurbo::{self, Affine, Point, Shape as _};
use tabard_core::motion::{self, Motion, Site};
use tabard_core::render::LayerBox;
use tabard_core::style::{self, Lifting};
use tabard_core::{geom, CoatStep, Document, Lift, Side};

/// Layers of one coat that may be moved.
#[derive(Clone, PartialEq, Debug)]
pub struct Hold {
    pub path: Vec<CoatStep>,
    pub ids: Vec<u64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Piece {
    /// The design without the layers.
    Rest,
    Held,
    /// What lies over the layers, over one of [`Side::GREYS`].
    Grey(usize),
    /// The same by itself.
    Over,
}

/// The pictures of a stack, in the order in which they are of use.
const SHADED: &[Piece] = &[Piece::Rest, Piece::Held, Piece::Grey(0), Piece::Grey(2), Piece::Grey(1)];
const LIT: &[Piece] = &[Piece::Rest, Piece::Held, Piece::Over];

#[derive(Clone)]
struct Sheet {
    texture: TextureHandle,
    /// Longer side in pixels.
    long: u32,
}

/// The picture of the layers, and the design it was drawn from.
struct Held {
    sheet: Sheet,
    doc: Arc<Document>,
    layers: Vec<LayerBox>,
    /// The part that is not empty, in shares of the page.
    ink: Rect,
}

pub struct Stack {
    /// Tells it from others.
    pub number: u64,
    pub hold: Hold,
    /// The design around the layers.
    doc: Arc<Document>,
    sites: Vec<Site>,
    view: Option<kurbo::Rect>,
    rest: Option<Sheet>,
    held: Option<Held>,
    greys: [Option<Sheet>; 3],
    over: Option<Sheet>,
    /// The layers are drawn in the light; see [`Lifting::Lit`].
    lit: bool,
}

/// Where the layers are in the design as it is now.
pub struct Pose {
    motion: Motion,
    /// Boxes of all layers of the design.
    pub layers: Option<Vec<LayerBox>>,
    /// The picture of the layers was drawn from this very design.
    pub fresh: bool,
}

impl Pose {
    /// Whether the layers look wrong and not just a little different in the light.
    pub fn is_rough(&self) -> bool {
        self.motion.rough
    }
}

impl Stack {
    /// `None` if the layers cannot be moved apart from the rest.
    pub fn new(number: u64, hold: &Hold, doc: &Arc<Document>) -> Option<Stack> {
        let sites = motion::sites(doc, &hold.path);
        let lifting = style::lifting(&doc.style.kind);
        if sites.is_empty() || lifting == Lifting::Never || is_laced(hold, doc, &sites[0]) {
            return None;
        }
        let lit = lifting == Lifting::Lit;
        Some(Stack { number, hold: hold.clone(), doc: doc.clone(), sites, view: None, rest: None, held: None, greys: Default::default(), over: None, lit })
    }

    /// The stack for a copy that has just been made of the only layer in this one, without drawing
    /// anything: the copy looks like the layer, and lies right on it. `hold` and `doc` are those
    /// with the copy, `before` tells of the design without it, `rest` is its picture, `long` pixels
    /// long, and `boxes` are those of its layers.
    pub fn for_copy(&self, number: u64, hold: &Hold, doc: &Document, before: &Document, rest: &TextureHandle, long: u32, boxes: &[LayerBox]) -> Option<Stack> {
        let (h, [own], [copy]) = (self.held.as_ref()?, self.hold.ids.as_slice(), hold.ids.as_slice()) else { return None };
        if !self.is_ready() || self.pose(before)?.is_rough() {
            return None;
        }
        // The copy where the layer was when it was drawn.
        let mut layer = h.doc.coat_at(&hold.path)?.layers.iter().find(|l| l.id == *own)?.clone();
        layer.id = *copy;
        let mut then = doc.clone();
        *then.coat_at_mut(&hold.path)?.layers.iter_mut().find(|l| l.id == *copy)? = layer;
        let then = Arc::new(then);
        let mut layers = vec![];
        let mut of_layer = h.layers.iter().filter(|b| b.id == *own);
        for b in boxes {
            layers.push(b.clone());
            if b.id == *own {
                layers.push(LayerBox { id: *copy, ..of_layer.next()?.clone() });
            }
        }
        let mut s = Stack::new(number, hold, &then)?;
        s.view = self.view;
        s.rest = Some(Sheet { texture: rest.clone(), long });
        s.held = Some(Held { sheet: h.sheet.clone(), doc: then, layers, ink: h.ink });
        (s.greys, s.over) = (self.greys.clone(), self.over.clone());
        Some(s)
    }

    /// The design and lift to draw for a piece.
    pub fn order(&self, piece: Piece, now: &Arc<Document>) -> (Arc<Document>, Option<Lift>) {
        let lift = |show| Some(Lift { coat: self.hold.path.clone(), layers: self.hold.ids.clone(), show });
        match piece {
            Piece::Held => (now.clone(), lift(if self.lit { Side::Held } else { Side::Bare })),
            Piece::Over => (self.doc.clone(), lift(Side::Over)),
            Piece::Grey(n) => (self.doc.clone(), lift(Side::Cast(Side::GREYS[n]))),
            Piece::Rest => {
                let mut doc = (*self.doc).clone();
                if let Some(coat) = doc.coat_at_mut(&self.hold.path) {
                    coat.layers.iter_mut().filter(|l| self.hold.ids.contains(&l.id)).for_each(|l| l.visible = false);
                }
                (Arc::new(doc), None)
            }
        }
    }

    pub fn put(&mut self, ctx: &egui::Context, piece: Piece, long: u32, doc: &Arc<Document>, done: Done) {
        let Done { image, output } = done;
        self.view = Some(output.view);
        let load = |image| Sheet { texture: ctx.load_texture("canvas piece", image, TextureOptions::LINEAR), long };
        match piece {
            Piece::Rest => self.rest = Some(load(image)),
            Piece::Grey(n) => self.greys[n] = Some(load(image)),
            Piece::Over => self.over = Some(load(image)),
            Piece::Held => {
                let ink = ink(&image);
                self.held = Some(Held { sheet: load(image), doc: doc.clone(), layers: output.layers, ink });
            }
        }
    }

    /// Longer side of a piece in pixels, 0 if it is missing.
    pub fn size(&self, piece: Piece) -> u32 {
        let sheet = match piece {
            Piece::Rest => self.rest.as_ref(),
            Piece::Held => self.held.as_ref().map(|h| &h.sheet),
            Piece::Grey(n) => self.greys[n].as_ref(),
            Piece::Over => self.over.as_ref(),
        };
        sheet.map_or(0, |s| s.long)
    }

    /// The first piece that is missing or smaller than `long`.
    pub fn wants(&self, long: u32) -> Option<Piece> {
        let pieces = if self.lit { LIT } else { SHADED };
        pieces.iter().copied().find(|p| self.size(*p) < long)
    }

    /// Enough is there to show the design. Without black and white the layers would lie on top of
    /// the frame and of everything else that covers them; without grey only soft light is missing.
    pub fn is_ready(&self) -> bool {
        let cover = if self.lit { self.over.is_some() } else { self.greys[0].is_some() && self.greys[2].is_some() };
        self.rest.is_some() && self.held.is_some() && cover
    }

    /// Whether `doc` is the design it was made for but for the layers.
    pub fn fits(&self, doc: &Document) -> bool {
        motion::alike(&self.doc, doc, &self.hold.path, &self.hold.ids)
    }

    /// Where the layers are in `doc`; `None` if it differs in more than the layers.
    pub fn pose(&self, doc: &Document) -> Option<Pose> {
        let h = self.held.as_ref()?;
        let motion = motion::between(&h.doc, doc, &self.hold.path, &self.hold.ids, &self.sites)?;
        let fresh = motion::alike(&h.doc, doc, &[], &[]);
        let layers = Some(moved(&h.layers, &self.hold, &motion));
        Some(Pose { motion, layers, fresh })
    }

    /// Paints the design with the layers where they are. `screen` leads from the page to the
    /// screen, `scale` is points per unit and `pixel` the size of a pixel in points.
    pub fn paint(&self, p: &Painter, glass: Option<&Glass>, pose: &Pose, screen: impl Fn(Point) -> Pos2, scale: f32, pixel: f32) {
        let (Some(rest), Some(held), Some(view)) = (&self.rest, &self.held, self.view) else { return };
        let page = Rect::from_two_pos(screen(view.origin()), screen(Point::new(view.x1, view.y1)));
        let page = super::easel::crisp(page, rest.texture.resolution(), pixel);
        let all = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        p.image(rest.texture.id(), page, all, Color32::WHITE);

        let share = |q: Point| pos2(((q.x - view.x0) / view.width()) as f32, ((q.y - view.y0) / view.height()) as f32);
        let back = |s: Pos2| {
            let v = (s - page.min) / scale;
            Point::new(f64::from(v.x) + view.x0, f64::from(v.y) + view.y0)
        };
        // With one pixel for each on the screen, whole steps keep fine lines crisp.
        let crisp = (held.sheet.long as f32 * pixel - page.width().max(page.height())).abs() < pixel;
        let mut spots = vec![];
        for step in &pose.motion.steps {
            let by = if crisp { whole_steps(step.by, f64::from(pixel / scale)) } else { step.by };
            if by.determinant().abs() < 1e-12 {
                continue;
            }
            let ink = kurbo::Rect::new(
                view.x0 + f64::from(held.ink.min.x) * view.width(),
                view.y0 + f64::from(held.ink.min.y) * view.height(),
                view.x0 + f64::from(held.ink.max.x) * view.width(),
                view.y0 + f64::from(held.ink.max.y) * view.height(),
            );
            let cell = step.cell.map_or(ink, |c| c.intersect(ink));
            if cell.width() <= 0.0 || cell.height() <= 0.0 {
                continue;
            }
            let corners = tabard_core::render::corners(cell).map(|q| screen(by * q));
            let frame: Outline = vec![corners.to_vec()];
            let within = Rect::from_points(&corners).intersect(p.clip_rect()).intersect(page);
            if !within.is_positive() {
                continue;
            }
            let cuts: Vec<Outline> = self.sites[step.site].cut.iter().map(|c| {
                geom::flatten(c, 0.2 / f64::from(scale)).iter().map(|poly| poly.iter().map(|q| screen(*q)).collect()).collect()
            }).collect();
            let outlines: Vec<&Outline> = cuts.iter().chain([&frame]).collect();
            let from = by.inverse();
            for (at, shows) in cut::triangles(&cut::slabs(&outlines, within), pixel) {
                let q = back(at);
                spots.push(Spot { at, page: share(q), held: share(from * q), shows });
            }
        }
        if spots.is_empty() {
            return;
        }
        match glass {
            Some(g) => p.add(g.paint(p.clip_rect(), &spots, self.panes(held))),
            None => {
                let mut mesh = Mesh::with_texture(held.sheet.texture.id());
                for (i, s) in spots.iter().enumerate() {
                    mesh.vertices.push(egui::epaint::Vertex { pos: s.at, uv: s.held, color: Color32::from_white_alpha((s.shows * 255.0) as u8) });
                    mesh.indices.push(i as u32);
                }
                p.add(mesh)
            }
        };
    }

    fn panes(&self, held: &Held) -> Panes {
        let id = |s: &Option<Sheet>| s.as_ref().map(|s| s.texture.id());
        Panes { held: held.sheet.texture.id(), greys: self.greys.each_ref().map(id), over: id(&self.over) }
    }

    /// Paints nothing, so that the graphics card gets ready: many put that off until something is
    /// painted, and the first drag would stall.
    pub fn warm_up(&self, p: &Painter, glass: &Glass) {
        let Some(held) = &self.held else { return };
        let corner = p.clip_rect().min;
        let spot = |x, y| Spot { at: corner + vec2(x, y), page: Pos2::ZERO, held: Pos2::ZERO, shows: 0.0 };
        p.add(glass.paint(p.clip_rect(), &[spot(0.0, 0.0), spot(2.0, 0.0), spot(0.0, 2.0)], self.panes(held)));
    }

    /// Whether the layers have been turned or resized so much since they were drawn that light or
    /// sharpness suffer.
    pub fn is_stale(&self, pose: &Pose) -> bool {
        pose.motion.steps.iter().any(|s| {
            let [a, b, c, d, ..] = s.by.as_coeffs();
            (a - 1.0).abs().max((d - 1.0).abs()).max(b.abs()).max(c.abs()) > 0.03
        })
    }
}

/// Whether another layer lies on one of the layers and under the next, so that they cannot be one
/// picture.
fn is_laced(hold: &Hold, doc: &Document, site: &Site) -> bool {
    let Some(coat) = doc.coat_at(&hold.path) else { return true };
    let layers: Vec<_> = coat.layers.iter().filter(|l| l.visible).collect();
    let held = |l: &&tabard_core::Layer| hold.ids.contains(&l.id);
    let (Some(first), Some(last)) = (layers.iter().position(held), layers.iter().rposition(held)) else { return true };
    let area = |l: &tabard_core::Layer| motion::outline(doc, l, coat, &site.geom).1.bounding_box();
    let own: Vec<_> = layers[first..=last].iter().filter(|l| held(l)).map(|l| area(l)).collect();
    layers[first..=last].iter().filter(|l| !held(l)).any(|l| own.iter().any(|a| !a.intersect(area(l)).is_zero_area()))
}

/// `by` with a shift of whole pixels, if it does nothing but shift.
fn whole_steps(by: Affine, pixel: f64) -> Affine {
    let [a, b, c, d, x, y] = by.as_coeffs();
    if (a - 1.0).abs().max((d - 1.0).abs()).max(b.abs()).max(c.abs()) > 1e-6 {
        return by;
    }
    Affine::translate(((x / pixel).round() * pixel, (y / pixel).round() * pixel))
}

/// The part of a picture that is not empty, in shares of its size, with a pixel to spare.
fn ink(image: &egui::ColorImage) -> Rect {
    let [w, h] = image.resolution();
    let (mut x, mut y) = ((w, 0), (h, 0));
    for (n, line) in image.pixels().chunks_exact(w.max(1)).enumerate() {
        let Some(first) = line.iter().position(|c| c.a() > 0) else { continue };
        let last = line.iter().rposition(|c| c.a() > 0).unwrap_or(first);
        x = (x.0.min(first), x.1.max(last + 1));
        y = (y.0.min(n), n + 1);
    }
    if x.0 >= x.1 {
        return Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 0.0));
    }
    let share = |v: usize, by: i64, of: usize| ((v as i64 + by) as f32 / of as f32).clamp(0.0, 1.0);
    Rect::from_min_max(pos2(share(x.0, -1, w), share(y.0, -1, h)), pos2(share(x.1, 1, w), share(y.1, 1, h)))
}

/// Boxes of all layers after some of them have moved, with what lies in these.
fn moved(boxes: &[LayerBox], hold: &Hold, m: &Motion) -> Vec<LayerBox> {
    let mut seen = vec![0; hold.ids.len()];
    let mut inside = vec![Affine::IDENTITY; hold.ids.len()];
    let held = |id: u64| hold.ids.iter().position(|i| *i == id);
    let carried = |b: &LayerBox| match b.coat.strip_prefix(hold.path.as_slice())?.first()? {
        CoatStep::Inset(id) => held(*id),
        CoatStep::Part(_) => None,
    };
    let mut out = vec![];
    for b in boxes {
        if let Some(i) = held(b.id).filter(|_| b.coat == hold.path) {
            // The same layer may lie on several fields.
            let site = seen[i];
            seen[i] += 1;
            let now = m.boxes.iter().find(|(n, now, _)| *n == site && now.id == b.id);
            out.push(now.map_or_else(|| b.clone(), |(_, now, _)| now.clone()));
            inside[i] = now.map_or(Affine::IDENTITY, |n| n.2);
        } else if let Some(i) = carried(b) {
            let by = inside[i];
            out.push(LayerBox { quad: b.quad.map(|q| by * q), hit: by * b.hit.clone(), to_doc: by * b.to_doc, ..b.clone() });
        } else {
            out.push(b.clone());
        }
    }
    out
}
