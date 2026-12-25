//! Divisions of the field: per pale, quarterly, barry, gyronny…
//!
//! Neighbouring regions are cut from the same decorated line, so they fit without gaps.

use crate::geom::{boolean, inset, polygon, BoolOp, Geom};
use crate::lines::{self, Edge, Trim};
use crate::model::Division;
use crate::util::Info;
use kurbo::{Affine, BezPath, CubicBez, ParamCurve, Point, Rect, Shape as _, Vec2};

/// One piece of a divided field.
#[derive(Clone, Debug)]
pub struct Region {
    /// Outline; may extend past the field, the renderer clips it.
    pub path: BezPath,
    /// Position in heraldic order (dexter chief first).
    pub index: usize,
    /// 0 or 1: colour when only two tinctures alternate.
    pub slot: usize,
}

const fn i(id: &'static str, name: &'static str, group: &'static str) -> Info {
    Info::new(id, name, group)
}

pub const ALL: &[Info] = &[
    i("plain", "Plain", "Basic"),
    i("per_pale", "Per pale", "Basic"),
    i("per_fess", "Per fess", "Basic"),
    i("per_bend", "Per bend", "Basic"),
    i("per_bend_sinister", "Per bend sinister", "Basic"),
    i("per_chevron", "Per chevron", "Basic"),
    i("per_chevron_inverted", "Per chevron inverted", "Basic"),
    i("quarterly", "Quarterly (per cross)", "Basic"),
    i("per_saltire", "Per saltire", "Basic"),
    i("per_pile", "Per pile", "Basic"),
    i("tierced_per_pale", "Tierced per pale", "In three"),
    i("tierced_per_fess", "Tierced per fess", "In three"),
    i("tierced_per_bend", "Tierced per bend", "In three"),
    i("tierced_per_bend_sinister", "Tierced per bend sinister", "In three"),
    i("per_pall", "Per pall (tierced in pairle)", "In three"),
    i("per_pall_reversed", "Per pall reversed", "In three"),
    i("per_pall_couched", "Per pall from the hoist", "In three"),
    i("per_fess_chief_per_pale", "Per fess, the chief per pale", "In three"),
    i("per_fess_base_per_pale", "Per fess, the base per pale", "In three"),
    i("per_pale_dexter_per_fess", "Per pale, the dexter per fess", "In three"),
    i("per_pale_sinister_per_fess", "Per pale, the sinister per fess", "In three"),
    i("per_pale_and_chief", "Per pale and a chief", "In three"),
    i("chape", "Chapé (per chevron throughout)", "Chapé and enté"),
    i("mantele", "Mantelé (chapé ployé)", "Chapé and enté"),
    i("chausse", "Chaussé", "Chapé and enté"),
    i("chausse_ploye", "Chaussé ployé", "Chapé and enté"),
    i("vetu", "Vêtu (lozenge throughout)", "Chapé and enté"),
    i("embrasse", "Embrassé (per pile from dexter)", "Chapé and enté"),
    i("ente_en_point", "Enté en point", "Chapé and enté"),
    i("per_chevron_ploye", "Per chevron ployé", "Chapé and enté"),
    i("barry", "Barry", "Stripes"),
    i("paly", "Paly", "Stripes"),
    i("bendy", "Bendy", "Stripes"),
    i("bendy_sinister", "Bendy sinister", "Stripes"),
    i("chevronny", "Chevronny", "Stripes"),
    i("chevronny_inverted", "Chevronny inverted", "Stripes"),
    i("chevronny_couched", "Chevrons from the hoist", "Stripes"),
    i("pily", "Pily", "Stripes"),
    i("barry_per_pale", "Barry per pale counterchanged", "Stripes"),
    i("paly_per_fess", "Paly per fess counterchanged", "Stripes"),
    i("barry_flowing", "Flowing stripes", "Stripes"),
    i("chequy", "Chequy", "Checks and lozenges"),
    i("lozengy", "Lozengy", "Checks and lozenges"),
    i("fusily", "Fusily", "Checks and lozenges"),
    i("fusily_bendy", "Fusily in bend", "Checks and lozenges"),
    i("barry_bendy", "Barry-bendy", "Checks and lozenges"),
    i("paly_bendy", "Paly-bendy", "Checks and lozenges"),
    i("triangly", "Barry indented (triangles)", "Checks and lozenges"),
    i("gyronny", "Gyronny", "Rays and rings"),
    i("gyronny_arrondi", "Gyronny arrondi", "Rays and rings"),
    i("sunburst", "Sunburst", "Rays and rings"),
    i("sunrise", "Sunrise over a base", "Rays and rings"),
    i("corner_rays", "Rays from the corner", "Rays and rings"),
    i("rings", "Concentric rings", "Rays and rings"),
    i("frames", "Concentric frames", "Rays and rings"),
    i("lozenges", "Concentric lozenges", "Rays and rings"),
    i("quarterly_of_six", "Quarterly of six", "Quartering"),
    i("quarterly_of_eight", "Quarterly of eight", "Quartering"),
    i("quarterly_of_nine", "Quarterly of nine", "Quartering"),
    i("quarterly_of_twelve", "Quarterly of twelve", "Quartering"),
    i("quarterly_with_heart", "Quarterly with an escutcheon", "Quartering"),
    i("quarterly_ente_en_point", "Quarterly, enté en point", "Quartering"),
    i("hoist_triangle", "Hoist triangle", "Flags"),
    i("hoist_triangle_stripes", "Hoist triangle and stripes", "Flags"),
    i("hoist_band_stripes", "Hoist band and stripes", "Flags"),
    i("canton_stripes", "Canton and stripes", "Flags"),
    i("sash", "Sash", "Flags"),
    i("sash_sinister", "Sash sinister", "Flags"),
    i("per_pale_arrondi", "Per pale arrondi", "Flags"),
    i("per_fess_arrondi", "Per fess arrondi", "Flags"),
    i("per_bend_arrondi", "Per bend arrondi", "Flags"),
];

/// Which settings of a [`Division`] have an effect, for showing the right controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Uses {
    pub count: bool,
    pub offset: bool,
    pub line: bool,
    pub weights: bool,
    /// Number of regions when it is fixed; `None` when it follows from the count.
    pub regions: Option<usize>,
    /// How many different fills the division is normally drawn with.
    pub fills: usize,
}

pub fn uses(kind: &str) -> Uses {
    let u = |flags: &str, regions: usize, fills: usize| Uses {
        count: flags.contains('c'),
        offset: flags.contains('o'),
        line: flags.contains('l'),
        weights: flags.contains('w'),
        regions: (regions > 0).then_some(regions),
        fills,
    };
    match kind {
        "per_pale" | "per_fess" | "per_bend" | "per_bend_sinister" | "per_chevron" | "per_chevron_inverted"
        | "ente_en_point" | "per_chevron_ploye" | "hoist_triangle" | "per_pale_arrondi" | "per_fess_arrondi"
        | "per_bend_arrondi" => u("ol", 2, 2),
        "quarterly" | "per_saltire" => u("ol", 4, 2),
        "per_pile" | "chape" | "mantele" | "chausse" | "chausse_ploye" | "embrasse" => u("ol", 3, 2),
        "vetu" => u("l", 5, 2),
        "tierced_per_pale" | "tierced_per_fess" | "tierced_per_bend" | "tierced_per_bend_sinister" => u("olw", 3, 3),
        "sash" | "sash_sinister" => u("olw", 3, 3),
        "per_pall" | "per_pall_reversed" | "per_pall_couched" | "per_fess_chief_per_pale" | "per_fess_base_per_pale"
        | "per_pale_dexter_per_fess" | "per_pale_sinister_per_fess" | "per_pale_and_chief" => u("ol", 3, 3),
        "barry" | "paly" | "bendy" | "bendy_sinister" | "chevronny" | "chevronny_inverted" | "chevronny_couched" => u("colw", 0, 2),
        "barry_flowing" => u("cow", 0, 3),
        "barry_per_pale" | "paly_per_fess" => u("colw", 0, 2),
        "pily" => u("cl", 0, 2),
        "chequy" | "lozengy" | "fusily" | "fusily_bendy" | "barry_bendy" | "paly_bendy" | "triangly" => u("c", GROUPS, 2),
        "gyronny" => u("col", 0, 2),
        "gyronny_arrondi" | "sunburst" | "corner_rays" | "rings" => u("co", 0, 2),
        "sunrise" => u("co", 3, 3),
        "frames" | "lozenges" => u("c", 0, 2),
        "quarterly_of_six" => u("ol", 6, 2),
        "quarterly_of_eight" => u("ol", 8, 2),
        "quarterly_of_nine" => u("ol", 9, 2),
        "quarterly_of_twelve" => u("ol", 12, 2),
        "quarterly_with_heart" | "quarterly_ente_en_point" => u("ol", 5, 5),
        "hoist_triangle_stripes" | "hoist_band_stripes" => u("colw", 0, 3),
        "canton_stripes" => u("cw", 3, 3),
        _ => u("", 1, 1),
    }
}

/// The numbers of pieces that look different, and how far apart they are.
pub fn counts(kind: &str) -> (std::ops::RangeInclusive<u32>, u32) {
    match kind {
        "gyronny" | "gyronny_arrondi" => (4..=40, 2),
        "sunburst" => (3..=40, 1),
        "pily" => (2..=24, 1),
        "chequy" | "lozengy" | "fusily" | "fusily_bendy" | "barry_bendy" | "paly_bendy" | "triangly" | "rings" | "frames" | "lozenges" => (2..=32, 1),
        _ => (2..=40, 1),
    }
}

/// The shifts that make a difference.
pub fn offsets(kind: &str) -> std::ops::RangeInclusive<f64> {
    if matches!(kind, "per_pile" | "embrasse") { -1.0..=0.0 } else { -1.0..=1.0 }
}

/// Whether a line can be seen on this division. An ornament in the middle of an edge cannot where that
/// is outside the field or covered.
pub fn takes_line(d: &Division, line: &str) -> bool {
    let covered = match d.kind.as_str() {
        "gyronny" | "chevronny_couched" => true,
        // Shifted, the edges are no longer covered in the middle.
        "quarterly_with_heart" => d.offset.abs() < 0.3,
        _ => false,
    };
    !(covered && matches!(line, "nowy" | "escartelly"))
}

/// Fine patterns (chequy…) are gathered into this many compound regions: it divides evenly by two,
/// three, four and six, so any of those numbers of fills cycles correctly.
const GROUPS: usize = 12;

type Shapes = Vec<BezPath>;

pub fn regions(div: &Division, geom: &Geom) -> Vec<Region> {
    let f = Frame::new(div, geom);
    let slotted = |paths: Shapes, slots: &[usize]| -> Vec<Region> {
        paths.into_iter().enumerate().map(|(index, path)| Region { path, index, slot: slots[index % slots.len()] }).collect()
    };
    let alternate = |paths: Shapes| slotted(paths, &[0, 1]);
    let (up, down) = (Vec2::new(0.0, -1.0), Vec2::new(0.0, 1.0));
    let (right, dexter) = (Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0));
    let c = f.c;
    match div.kind.as_str() {
        "per_pale" => alternate(f.carve(vec![f.half(f.moved(right), down, dexter)])),
        "per_fess" => alternate(f.carve(vec![f.half(f.moved(down), right, up)])),
        "per_bend" => alternate(f.carve(vec![f.upper(f.bend, f.off)])),
        "per_bend_sinister" => alternate(f.carve(vec![f.upper(f.bend_sinister, f.off)])),
        "per_chevron" => alternate(f.carve(vec![f.above(&f.chevron(c + down * (f.off * f.half.y - 0.17 * f.u), 1.0))])),
        "per_chevron_inverted" => alternate(f.carve(vec![f.above(&f.chevron(c + down * (f.off * f.half.y + 0.17 * f.u), -1.0))])),
        "quarterly" => slotted(f.cross(f.moved(down)), &[0, 1, 1, 0]),
        "per_saltire" => slotted(f.saltire(), &[0, 1, 1, 0]),
        "per_pile" => slotted(f.flanked(f.above(&f.pile())), &[0, 1, 1]),
        "tierced_per_pale" => slotted(f.strips(right, down, 3, (f.box_.x0, f.box_.x1)), &[0, 1, 0]),
        "tierced_per_fess" => slotted(f.strips(down, right, 3, (f.box_.y0, f.box_.y1)), &[0, 1, 0]),
        "tierced_per_bend" => slotted(f.diagonal(f.bend, 3, 0.24 * 1.5 * f.u), &[0, 1, 0]),
        "tierced_per_bend_sinister" => slotted(f.diagonal(f.bend_sinister, 3, 0.24 * 1.5 * f.u), &[0, 1, 0]),
        "sash" => slotted(f.diagonal(f.bend, 3, 0.1 * 1.5 * f.u), &[0, 1, 0]),
        "sash_sinister" => slotted(f.diagonal(f.bend_sinister, 3, 0.1 * 1.5 * f.u), &[0, 1, 0]),
        "per_pall" => {
            let node = f.moved(down);
            slotted(f.carve(vec![f.above(&f.chevron(node, -1.0)), f.half(node, down, dexter)]), &[0, 1, 0])
        }
        "per_pall_reversed" => {
            let node = f.moved(down);
            let below = f.side(&f.chain(&f.chevron(node, 1.0)), down);
            let mut v = f.carve(vec![below, f.half(node, down, dexter)]);
            v.rotate_left(1);
            slotted(v, &[0, 1, 0])
        }
        "per_pall_couched" => {
            let node = f.moved(right);
            let hoist = f.side(&f.chain(&f.couched(node)), dexter);
            slotted(f.carve(vec![hoist, f.half(node, right, up)]), &[1, 0, 0])
        }
        "per_fess_chief_per_pale" => {
            let mut v = f.carve(vec![f.half(f.moved(down), right, down), f.half(c, down, dexter)]);
            v.rotate_left(1);
            slotted(v, &[0, 1, 0])
        }
        "per_fess_base_per_pale" => slotted(f.carve(vec![f.half(f.moved(down), right, up), f.half(c, down, dexter)]), &[0, 1, 0]),
        "per_pale_and_chief" => {
            let y = f.box_.y0 + 0.3 * f.u + f.off * 0.25 * f.u;
            slotted(f.carve(vec![f.half(Point::new(c.x, y), right, up), f.half(c, down, dexter)]), &[0, 1, 0])
        }
        "per_pale_dexter_per_fess" => {
            let mut v = f.carve(vec![f.half(f.moved(right), down, right), f.half(c, right, up)]);
            v.swap(0, 1);
            slotted(v, &[0, 1, 1])
        }
        "per_pale_sinister_per_fess" => slotted(f.carve(vec![f.half(f.moved(right), down, dexter), f.half(c, right, up)]), &[0, 1, 0]),
        "chape" => slotted(f.flanked(f.side(&f.chain(&f.tent(1.0)), down)), &[0, 1, 1]),
        "chausse" => slotted(f.flanked(f.above(&f.tent(-1.0))), &[0, 1, 1]),
        "mantele" => slotted(f.flanked(f.side(&f.curved_tent(1.0), down)), &[0, 1, 1]),
        "chausse_ploye" => slotted(f.flanked(f.side(&f.curved_tent(-1.0), up)), &[0, 1, 1]),
        "embrasse" => {
            let r = f.box_;
            let tip = Point::new(r.x1 + f.off.min(0.0) * 0.5 * r.width(), c.y);
            let rise = Vec2::new(r.x0 - tip.x, (c.y - r.y0) * 0.94);
            let pts = [tip + rise * 1.4, tip, tip + Vec2::new(rise.x, -rise.y) * 1.4];
            let body = f.side(&f.chain(&pts), dexter);
            slotted(f.carve(vec![body, f.half(c, right, up)]), &[0, 1, 1])
        }
        "vetu" => slotted(f.vetu(), &[0, 1, 1, 1, 1]),
        "ente_en_point" => {
            let mut v = f.carve(vec![f.point()]);
            v.reverse();
            alternate(v)
        }
        "per_chevron_ploye" => alternate(f.carve(vec![f.side(&f.swoop(c + down * (f.off * f.half.y - 0.2 * f.u)), up)])),
        "barry" => alternate(f.strips(down, right, f.n, (f.box_.y0, f.box_.y1))),
        "paly" => alternate(f.strips(right, down, f.n, (f.box_.x0, f.box_.x1))),
        "bendy" => alternate(f.diagonal(f.bend, f.n, 0.0)),
        "bendy_sinister" => alternate(f.diagonal(f.bend_sinister, f.n, 0.0)),
        "chevronny" => alternate(f.chevronny(1.0)),
        "chevronny_inverted" => alternate(f.chevronny(-1.0)),
        "chevronny_couched" => alternate(f.chevronny_couched()),
        "barry_flowing" => alternate(f.flowing()),
        "pily" => f.pily(),
        "barry_per_pale" => f.counter_striped(f.strips(down, right, f.n, (f.box_.y0, f.box_.y1)), f.half(c, down, dexter)),
        "paly_per_fess" => f.counter_striped(f.strips(right, down, f.n, (f.box_.x0, f.box_.x1)), f.half(c, right, up)),
        "chequy" => alternate(f.chequy()),
        "lozengy" => alternate(f.lozengy(1.25, 0.0)),
        "fusily" => alternate(f.lozengy(2.4, 0.0)),
        "fusily_bendy" => alternate(f.lozengy(1.9, 0.5)),
        "barry_bendy" => alternate(f.barry_bendy()),
        "paly_bendy" => alternate(f.paly_bendy()),
        "triangly" => alternate(f.triangly()),
        "gyronny" => alternate(f.gyronny(0.0)),
        "gyronny_arrondi" => alternate(f.gyronny(0.9)),
        "sunburst" => alternate(f.sunburst()),
        "sunrise" => slotted(f.sunrise(), &[0, 1, 1]),
        "corner_rays" => alternate(f.corner_rays()),
        "rings" => alternate(f.nested(|k| kurbo::Circle::new(f.moved(right), f.u * 0.56 * k).to_path(0.05))),
        "lozenges" => alternate(f.nested(|k| f.lozenge(c, Vec2::new(f.box_.width(), f.box_.height()) * (0.5 * k)))),
        "frames" => alternate(f.nested(|k| inset(&geom.path, f.u * 0.5 * (1.0 - k)))),
        "quarterly_of_six" => f.grid(3, 2),
        "quarterly_of_eight" => f.grid(4, 2),
        "quarterly_of_nine" => f.grid(3, 3),
        "quarterly_of_twelve" => f.grid(4, 3),
        "quarterly_with_heart" => {
            let node = f.moved(down);
            let k = 0.36 * f.u / f.box_.width().min(f.box_.height());
            let small = Affine::translate(node.to_vec2()) * Affine::scale(k) * Affine::translate(-c.to_vec2());
            slotted(f.over_quarters(small * geom.path.clone(), node), &[0, 1, 1, 0, 1])
        }
        "quarterly_ente_en_point" => slotted(f.over_quarters(f.point(), f.moved(down) - Vec2::new(0.0, 0.03 * f.u)), &[0, 1, 1, 0, 1]),
        "hoist_triangle" => alternate(f.carve(vec![f.hoist_triangle()])),
        "hoist_triangle_stripes" => f.device_and_stripes(f.hoist_triangle()),
        "hoist_band_stripes" => {
            let x = f.box_.x0 + f.box_.width() * (0.28 + 0.28 * f.off).clamp(0.02, 0.95);
            f.device_and_stripes(f.half(Point::new(x, c.y), down, dexter))
        }
        "canton_stripes" => {
            let rows = f.boundaries(f.n, (f.box_.y0, f.box_.y1));
            let y = rows[(f.n / 2 + 1).min(f.n)];
            let w = (f.box_.width() * 0.4).min((y - f.box_.y0) * 1.42);
            let canton = Rect::new(f.over.x0 - f.u, f.over.y0 - f.u, f.box_.x0 + w, y).to_path(0.1);
            let stripes = alternately(f.strips(down, right, f.n, (f.box_.y0, f.box_.y1)));
            let mut v = vec![canton.clone()];
            v.extend(stripes.iter().map(|s| boolean(s, &canton, BoolOp::Subtract)));
            slotted(v, &[0, 0, 1])
        }
        "per_pale_arrondi" => alternate(f.carve(vec![f.side(&f.s_curve(down, f.moved(right)), dexter)])),
        "per_fess_arrondi" => alternate(f.carve(vec![f.side(&f.s_curve(right, f.moved(down)), up)])),
        "per_bend_arrondi" => {
            let n = perpendicular(f.bend);
            alternate(f.carve(vec![f.side(&f.s_curve(f.bend, c - n * (f.off * f.half.y)), n)]))
        }
        _ => vec![Region { path: f.over.to_path(0.1), index: 0, slot: 0 }],
    }
}

/// Merges every second shape: two compound outlines.
fn alternately(shapes: Shapes) -> Shapes {
    let mut out = vec![BezPath::new(), BezPath::new()];
    for (k, s) in shapes.into_iter().enumerate() {
        out[k % 2].extend(s.iter());
    }
    out
}

/// Unit normal of a falling or rising diagonal, pointing up.
fn perpendicular(d: Vec2) -> Vec2 {
    let n = Vec2::new(d.y, -d.x);
    if n.y > 0.0 { -n } else { n }
}

/// Everything the drawing functions need: cleaned-up settings and the main measurements.
struct Frame<'a> {
    div: &'a Division,
    geom: &'a Geom,
    /// Area to cover: the field's box and a little more.
    over: Rect,
    /// The field's box.
    box_: Rect,
    /// Half the size of the box.
    half: Vec2,
    c: Point,
    u: f64,
    /// Offset setting, -1..1.
    off: f64,
    /// Count setting.
    n: usize,
    /// Unit vector from the dexter chief corner through the centre, and its mirror image.
    bend: Vec2,
    bend_sinister: Vec2,
    /// Longer than anything on the field.
    far: f64,
}

impl<'a> Frame<'a> {
    fn new(div: &'a Division, geom: &'a Geom) -> Frame<'a> {
        let r = geom.rect;
        let v = geom.center - Point::new(r.x0, r.y0);
        let l = v.hypot().max(1e-9);
        let bend = v / l;
        Frame {
            div,
            geom,
            over: geom.over(),
            box_: r,
            half: Vec2::new(r.width() / 2.0, r.height() / 2.0),
            c: geom.center,
            u: geom.unit,
            off: if div.offset.is_finite() { div.offset.clamp(-1.0, 1.0) } else { 0.0 },
            n: div.count.clamp(1, 64) as usize,
            bend,
            bend_sinister: Vec2::new(-bend.x, bend.y),
            far: 3.0 * (r.width() + r.height()),
        }
    }

    /// Centre moved by the offset setting along an axis.
    fn moved(&self, axis: Vec2) -> Point {
        self.c + Vec2::new(axis.x * self.half.x, axis.y * self.half.y) * (self.off * 0.9)
    }

    /// The line setting, sized for pieces of the given width.
    fn trim(&self, width: f64) -> Option<Trim> {
        Trim::new(&self.div.line, self.u * (width / (0.3 * self.u)).clamp(0.05, 1.0).powf(0.75))
    }

    /// Decorated line through `p` that crosses the whole field symmetrically about `p`.
    fn cut(&self, p: Point, dir: Vec2, trim: Option<Trim>) -> Vec<Point> {
        let l = self.over_corners().iter().map(|q| (*q - p).dot(dir).abs()).fold(0.0, f64::max) + 1.0;
        lines::trace(&[Edge::straight(p - dir * l, p + dir * l, trim)], false)
    }

    fn over_corners(&self) -> [Point; 4] {
        crate::render::corners(self.over)
    }

    /// Everything on the `toward` side of a line whose ends lie outside the field.
    fn side(&self, line: &[Point], toward: Vec2) -> BezPath {
        let mut v = line.to_vec();
        if let (Some(&a), Some(&b)) = (line.first(), line.last()) {
            v.push(b + toward * self.far);
            v.push(a + toward * self.far);
        }
        polygon(&v)
    }

    fn half(&self, p: Point, dir: Vec2, toward: Vec2) -> BezPath {
        self.side(&self.cut(p, dir, self.trim(self.u)), toward)
    }

    /// The part above a diagonal through the centre, which `off` moves downwards.
    fn upper(&self, dir: Vec2, off: f64) -> BezPath {
        let n = perpendicular(dir);
        self.half(self.c - n * (off * self.reach(n)), dir, n)
    }

    fn chain(&self, points: &[Point]) -> Vec<Point> {
        self.chain_sized(points, self.u)
    }

    fn chain_sized(&self, points: &[Point], width: f64) -> Vec<Point> {
        let trim = self.trim(width);
        let edges: Vec<Edge> = points.windows(2).map(|w| Edge::straight(w[0], w[1], trim.clone())).collect();
        lines::trace(&edges, false)
    }

    /// Everything above a chain of points running left to right.
    fn above(&self, points: &[Point]) -> BezPath {
        self.side(&self.chain(points), Vec2::new(0.0, -1.0))
    }

    /// Points of a chevron with its apex at `tip`; `way` is 1 for apex up, -1 for apex down.
    fn chevron(&self, tip: Point, way: f64) -> [Point; 3] {
        let l = (self.over.width() + self.off.abs() * self.box_.width()) / self.bend.x.max(0.05);
        let v = Vec2::new(self.bend.x, self.bend.y * way) * l;
        [tip + Vec2::new(-v.x, v.y), tip, tip + v]
    }

    /// Points of a chevron pointing to the fly.
    fn couched(&self, tip: Point) -> [Point; 3] {
        let v = self.bend * ((self.over.height() * 1.6) / self.bend.y.max(0.05));
        [tip + Vec2::new(-v.x, v.y), tip, tip - v]
    }

    /// Longest distance from the centre to the field's edge along `n`, averaged over both ways.
    fn reach(&self, n: Vec2) -> f64 {
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for q in self.geom.polys.iter().flatten() {
            let d = (*q - self.c).dot(n);
            lo = lo.min(d);
            hi = hi.max(d);
        }
        (hi - lo) / 2.0
    }

    /// Cuts the field into the given shapes, earlier ones on top, and whatever remains.
    fn carve(&self, shapes: Shapes) -> Shapes {
        let mut rest = self.over.to_path(0.1);
        let mut out = vec![];
        for s in shapes {
            out.push(boolean(&rest, &s, BoolOp::Intersect));
            rest = boolean(&rest, &s, BoolOp::Subtract);
        }
        out.push(rest);
        out
    }

    fn clipped(&self, shapes: Shapes) -> Shapes {
        let area = self.over.to_path(0.1);
        shapes.iter().map(|s| boolean(s, &area, BoolOp::Intersect)).collect()
    }

    /// A middle piece, then the remainder split into dexter and sinister.
    fn flanked(&self, body: BezPath) -> Shapes {
        let split = self.side(&self.cut(self.c, Vec2::new(0.0, 1.0), None), Vec2::new(-1.0, 0.0));
        self.carve(vec![body, split])
    }

    /// Dexter chief, sinister chief, dexter base, sinister base.
    fn cross(&self, node: Point) -> Shapes {
        let top = self.half(node, Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0));
        let dexter = self.half(self.c, Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0));
        self.quadrants(&top, &dexter)
    }

    /// Both, only the first, only the second, neither.
    fn quadrants(&self, a: &BezPath, b: &BezPath) -> Shapes {
        let area = self.over.to_path(0.1);
        let (inside, outside) = (boolean(&area, a, BoolOp::Intersect), boolean(&area, a, BoolOp::Subtract));
        vec![
            boolean(&inside, b, BoolOp::Intersect),
            boolean(&inside, b, BoolOp::Subtract),
            boolean(&outside, b, BoolOp::Intersect),
            boolean(&outside, b, BoolOp::Subtract),
        ]
    }

    /// Chief, dexter, sinister, base.
    fn saltire(&self) -> Shapes {
        let node = self.moved(Vec2::new(0.0, 1.0));
        let left = self.half(node, self.bend_sinister, perpendicular(self.bend_sinister));
        let right = self.half(node, self.bend, perpendicular(self.bend));
        self.quadrants(&left, &right)
    }

    fn pile(&self) -> [Point; 3] {
        let r = self.box_;
        let tip = Point::new(self.c.x, r.y1 - (0.02 - 0.45 * self.off.min(0.0)) * r.height());
        let v = Vec2::new(0.47 * r.width(), r.y0 - tip.y) * 1.4;
        [tip + Vec2::new(-v.x, v.y), tip, tip + v]
    }

    /// Chapé (`way` 1, from the top edge down to the flanks) or chaussé (-1).
    fn tent(&self, way: f64) -> [Point; 3] {
        let (tip, foot) = self.tent_measures(way);
        let v = Vec2::new(self.half.x, foot - tip.y) * 1.6;
        [tip + Vec2::new(-v.x, v.y), tip, tip + v]
    }

    fn tent_measures(&self, way: f64) -> (Point, f64) {
        let r = self.box_;
        let shift = self.off * 0.25;
        if way > 0.0 {
            // Shields dip at the top centre: start where the outline is.
            let top = self.geom.span_at_x(self.c.x).map_or(r.y0, |s| s.0);
            (Point::new(self.c.x, top), r.y0 + r.height() * (0.74 + shift))
        } else {
            (Point::new(self.c.x, r.y1), r.y0 + r.height() * (0.2 + shift))
        }
    }

    fn curved_tent(&self, way: f64) -> Vec<Point> {
        let (tip, foot) = self.tent_measures(way);
        let (w, h) = (self.half.x, foot - tip.y);
        self.mirrored_curve(tip, |s| {
            [tip + Vec2::new(s * 0.05 * w, 0.42 * h), tip + Vec2::new(s * 0.42 * w, 0.86 * h), tip + Vec2::new(s * w, h), tip + Vec2::new(s * w * 1.6, h * 1.12)]
        })
    }

    /// Sagging curves falling from an apex to both flanks.
    fn swoop(&self, tip: Point) -> Vec<Point> {
        let (w, h) = (self.half.x, 0.62 * self.u);
        self.mirrored_curve(tip, |s| {
            [tip + Vec2::new(s * 0.12 * w, 0.4 * h), tip + Vec2::new(s * 0.45 * w, 0.8 * h), tip + Vec2::new(s * w, h), tip + Vec2::new(s * w * 1.6, h * 1.18)]
        })
    }

    /// Runs in from the left along a curve to `tip` and out to the right. `half` gives the two
    /// control points and the end for a side (-1 or 1), and where the line leaves the field.
    fn mirrored_curve(&self, tip: Point, half: impl Fn(f64) -> [Point; 4]) -> Vec<Point> {
        let run = |s: f64| {
            let [a, b, end, out] = half(s);
            let mut v: Vec<Point> = sample(CubicBez::new(tip, a, b, end));
            v.push(out);
            v
        };
        let mut left = run(-1.0);
        left.reverse();
        let trim = self.trim(self.u);
        lines::trace(&[Edge { points: left, trim: trim.clone() }, Edge { points: run(1.0), trim }], false)
    }

    /// The pointed base of an enté-en-point field.
    fn point(&self) -> BezPath {
        let r = self.box_;
        // On a tapering shield the visible base is narrower and further down.
        let foot = self.geom.span_at_y(r.y1 - 0.06 * r.height()).map_or(self.half.x, |(a, b)| (b - a) / 2.0);
        let flat = foot > 0.8 * self.half.x;
        let (w, h) = if flat { ((0.42 * self.u).min(self.half.x), 0.36 * self.u) } else { (0.66 * self.half.x, 0.5 * self.u) };
        let tip = Point::new(self.c.x, r.y1 - h * (1.0 + 0.5 * self.off));
        let drop = r.y1 - tip.y;
        let line = self.mirrored_curve(tip, |s| {
            [tip + Vec2::new(s * 0.1 * w, 0.45 * drop), tip + Vec2::new(s * 0.45 * w, 0.85 * drop), tip + Vec2::new(s * w, drop), tip + Vec2::new(s * w * 1.8, drop * 1.35 + 0.1 * r.height())]
        });
        self.side(&line, Vec2::new(0.0, 1.0))
    }

    fn vetu(&self) -> Shapes {
        let r = self.box_;
        let bottom = self.c.y * 2.0 - r.y0;
        let base = if r.y1 - bottom > 0.02 * self.u { r.y1 } else { bottom };
        let pts = [Point::new(self.c.x, r.y0), Point::new(r.x1, self.c.y), Point::new(self.c.x, base), Point::new(r.x0, self.c.y)];
        let edges: Vec<Edge> = (0..4).map(|k| Edge::straight(pts[k], pts[(k + 1) % 4], self.trim(self.u))).collect();
        let body = polygon(&lines::trace(&edges, true));
        let plain = |dir, toward| self.side(&self.cut(self.c, dir, None), toward);
        let mut out = vec![boolean(&body, &self.over.to_path(0.1), BoolOp::Intersect)];
        let corners = self.quadrants(&plain(Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0)), &plain(Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0)));
        out.extend(corners.iter().map(|q| boolean(q, &body, BoolOp::Subtract)));
        out
    }

    /// Relative width of each of `n` pieces, averaging 1. Weights repeat when there are too few.
    fn weights(&self, n: usize) -> Vec<f64> {
        let given = &self.div.weights;
        let w: Vec<f64> = (0..n)
            .map(|k| match given.get(k % given.len().max(1)) {
                Some(w) if w.is_finite() => w.clamp(0.0, 1e6),
                Some(_) => 0.0,
                None => 1.0,
            })
            .collect();
        let sum: f64 = w.iter().sum();
        if sum <= 0.0 {
            return vec![1.0; n];
        }
        w.iter().map(|x| x * n as f64 / sum).collect()
    }

    /// `n + 1` positions from one end of `range` to the other. The offset moves the inner ones.
    fn boundaries(&self, n: usize, range: (f64, f64)) -> Vec<f64> {
        let step = (range.1 - range.0) / n as f64;
        let mut at = range.0;
        let mut v = vec![at];
        for w in self.weights(n) {
            at += w * step;
            v.push(at);
        }
        for x in &mut v[1..n] {
            *x += self.off * step * 0.9;
        }
        v
    }

    /// Stripes along `dir`, ordered in direction `axis`, between two positions on that axis.
    fn strips(&self, axis: Vec2, dir: Vec2, n: usize, range: (f64, f64)) -> Shapes {
        let at = self.boundaries(n, range);
        let base = Point::new(self.c.x * dir.x.abs(), self.c.y * dir.y.abs());
        self.between(axis, &at[1..n].iter().map(|&x| base + axis * x).collect::<Vec<_>>(), (range.1 - range.0) / n as f64, |p, trim| self.cut(p, dir, trim))
    }

    /// The pieces between parallel copies of one line.
    fn between(&self, axis: Vec2, at: &[Point], width: f64, line: impl Fn(Point, Option<Trim>) -> Vec<Point>) -> Shapes {
        let mut out = vec![];
        let Some(&first) = at.first() else {
            return vec![self.over.to_path(0.1)];
        };
        let master = line(first, self.trim(width));
        let copy = |p: Point| -> Vec<Point> { master.iter().map(|q| *q + (p - first)).collect() };
        out.push(self.side(&master, -axis));
        for w in at.windows(2) {
            let mut v = copy(w[0]);
            v.extend(copy(w[1]).into_iter().rev());
            out.push(polygon(&v));
        }
        out.push(self.side(&copy(at[at.len() - 1]), axis));
        self.clipped(out)
    }

    /// Diagonal stripes from the chief down. `total` is the width of all of them together before
    /// the outer ones fill the corners; 0 = the whole field.
    fn diagonal(&self, dir: Vec2, n: usize, total: f64) -> Shapes {
        let axis = -perpendicular(dir);
        let half = if total > 0.0 { total } else { self.reach(axis) };
        let at = self.boundaries(n, (-half, half));
        let points: Vec<Point> = at[1..n].iter().map(|&x| self.c + axis * x).collect();
        self.between(axis, &points, 2.0 * half / n as f64, |p, trim| self.cut(p, dir, trim))
    }

    fn chevronny(&self, way: f64) -> Shapes {
        let n = self.n;
        let step = self.box_.height() / (n as f64 - 0.9).max(0.7);
        let mut sum = 0.0;
        let w = self.weights(n);
        let drop = if way < 0.0 { self.half.x * self.bend.y / self.bend.x } else { 0.0 };
        let at: Vec<Point> = w[..n - 1]
            .iter()
            .map(|x| {
                sum += x;
                Point::new(self.c.x, self.box_.y0 + (sum - 0.6 + self.off * 0.5) * step + drop * 0.75)
            })
            .collect();
        self.between(Vec2::new(0.0, 1.0), &at, step * self.bend.x, |p, trim| self.chevron_line(p, way, trim))
    }

    fn chevron_line(&self, tip: Point, way: f64, trim: Option<Trim>) -> Vec<Point> {
        let [a, b, c] = self.chevron(tip, way);
        lines::trace(&[Edge::straight(a, b, trim.clone()), Edge::straight(b, c, trim)], false)
    }

    fn chevronny_couched(&self) -> Shapes {
        let n = self.n;
        // A solid triangle on the hoist, then stripes up to the fly.
        let first = self.box_.width() * if n > 2 { 0.3 } else { 0.5 };
        let step = (0.97 * self.box_.width() - first) / (n as f64 - 2.0).max(1.0);
        let mut sum = -1.0;
        let w = self.weights(n);
        let at: Vec<Point> = w[..n - 1]
            .iter()
            .map(|x| {
                sum += x;
                Point::new(self.box_.x0 + first + (sum + self.off * 0.5) * step, self.c.y)
            })
            .collect();
        self.between(Vec2::new(1.0, 0.0), &at, step * self.bend.y, |p, trim| {
            let [a, b, c] = self.couched(p);
            lines::trace(&[Edge::straight(a, b, trim.clone()), Edge::straight(b, c, trim)], false)
        })
    }

    /// Stripes that share one long, slow wave.
    fn flowing(&self) -> Shapes {
        let r = self.box_;
        let at = self.boundaries(self.n, (r.y0, r.y1));
        let points: Vec<Point> = at[1..self.n].iter().map(|&y| Point::new(self.c.x, y)).collect();
        let (w, h) = (r.width(), 0.09 * self.u);
        self.between(Vec2::new(0.0, 1.0), &points, r.height(), |p, _| {
            (0..=200)
                .map(|k| {
                    let t = (self.over.x0 - r.x0 + self.over.width() * k as f64 / 200.0) / w;
                    // The second half swings a little less, as a flag in the wind does.
                    let swing = (std::f64::consts::TAU * t).sin() * (1.1 - 0.25 * t);
                    Point::new(r.x0 + t * w, p.y - h * swing)
                })
                .collect()
        })
    }

    fn pily(&self) -> Vec<Region> {
        let n = self.n.clamp(1, 24);
        let r = self.box_;
        let step = r.width() / n as f64;
        let bottom = r.y1 - 0.02 * r.height();
        let slope = Vec2::new(step / 2.0, bottom - r.y0);
        let k = (self.over.y1 - self.over.y0) / (bottom - r.y0);
        let mut out = vec![];
        let mut piles = BezPath::new();
        for j in 0..n {
            let tip = Point::new(r.x0 + (j as f64 + 0.5) * step, bottom);
            let v = slope * k;
            let pile = self.side(&self.chain_sized(&[tip - v, tip, tip + Vec2::new(v.x, -v.y)], step * 0.5), Vec2::new(0.0, -1.0));
            // Neighbouring piles meet at the chief and would overlap above it.
            let pile = boolean(&boolean(&pile, &self.over.to_path(0.1), BoolOp::Intersect), &piles, BoolOp::Subtract);
            piles.extend(pile.iter());
            out.push(Region { path: pile, index: 2 * j, slot: 0 });
        }
        let ground = boolean(&self.over.to_path(0.1), &piles, BoolOp::Subtract);
        // The ground between two piles belongs to the pile on its dexter side.
        for j in 0..n {
            let x0 = if j == 0 { self.over.x0 - 1.0 } else { r.x0 + j as f64 * step };
            let x1 = if j == n - 1 { self.over.x1 + 1.0 } else { r.x0 + (j + 1) as f64 * step };
            let band = Rect::new(x0 + if j == 0 { 0.0 } else { step / 2.0 }, self.over.y0 - 1.0, x1 + if j == n - 1 { 0.0 } else { step / 2.0 }, self.over.y1 + 1.0);
            out.push(Region { path: boolean(&ground, &band.to_path(0.1), BoolOp::Intersect), index: 2 * j + 1, slot: 1 });
        }
        out.sort_by_key(|r| r.index);
        out
    }

    /// Stripes cut in two, with the colours swapped in the second half.
    fn counter_striped(&self, strips: Shapes, first: BezPath) -> Vec<Region> {
        let mut out = vec![];
        for (row, s) in strips.iter().enumerate() {
            for (col, op) in [BoolOp::Intersect, BoolOp::Subtract].into_iter().enumerate() {
                out.push(Region { path: boolean(s, &first, op), index: 2 * row + col, slot: (row + col) % 2 });
            }
        }
        out
    }

    /// Tiles the plane with the parallelogram `e1`, `e2` and gathers the cells of each diagonal.
    fn lattice(&self, origin: Point, e1: Vec2, e2: Vec2) -> Shapes {
        let det = e1.cross(e2);
        let mut out = vec![BezPath::new(); GROUPS];
        if det.abs() < 1e-9 {
            return out;
        }
        let area = self.over.to_path(0.1);
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for q in self.over_corners() {
            let v = q - origin;
            let (a, b) = (v.cross(e2) / det, e1.cross(v) / det);
            lo = (lo.0.min(a), lo.1.min(b));
            hi = (hi.0.max(a), hi.1.max(b));
        }
        for a in lo.0.floor() as i32..=hi.0.floor() as i32 {
            for b in lo.1.floor() as i32..=hi.1.floor() as i32 {
                let p = origin + e1 * a as f64 + e2 * b as f64;
                let cell = [p, p + e1, p + e1 + e2, p + e2];
                let outside = |f: &dyn Fn(&Point) -> bool| cell.iter().all(f);
                let o = self.over;
                if outside(&|q| q.x <= o.x0) || outside(&|q| q.x >= o.x1) || outside(&|q| q.y <= o.y0) || outside(&|q| q.y >= o.y1) {
                    continue;
                }
                out[(a + b).rem_euclid(GROUPS as i32) as usize].extend(polygon(&cell));
            }
        }
        out.iter().map(|g| boolean(g, &area, BoolOp::Intersect)).collect()
    }

    /// Pieces across the field, limited so that long fields stay affordable.
    fn columns(&self) -> f64 {
        self.n.clamp(2, 32) as f64
    }

    fn chequy(&self) -> Shapes {
        let r = self.box_;
        let w = r.width() / self.columns();
        let h = r.height() / (r.height() / w).round().clamp(1.0, 60.0);
        self.lattice(Point::new(r.x0, r.y0), Vec2::new(w, 0.0), Vec2::new(0.0, h))
    }

    /// Lozenges `tall` times as high as wide, turned by a fraction of the way to the bend.
    fn lozengy(&self, tall: f64, lean: f64) -> Shapes {
        let w = self.box_.width() / self.columns();
        let turn = Affine::rotate(self.bend.x.atan2(self.bend.y) * -lean * 1.6);
        let v = |x: f64, y: f64| (turn * Point::new(x, y)).to_vec2();
        let (e1, e2) = (v(w / 2.0, w * tall / 2.0), v(-w / 2.0, w * tall / 2.0));
        self.lattice(self.c - (e1 + e2) * 0.5, e1, e2)
    }

    fn barry_bendy(&self) -> Shapes {
        let r = self.box_;
        let h = r.height() / self.columns();
        // The bends keep to about 45 degrees: on a long flag the diagonal would be too flat.
        let d = Vec2::new((self.bend.x / self.bend.y).min(1.0) * h, h);
        let across = h * 1.2;
        self.lattice(Point::new(self.c.x - d.x * (self.c.y - r.y0) / h, r.y0), Vec2::new(across, 0.0), d)
    }

    fn paly_bendy(&self) -> Shapes {
        let r = self.box_;
        let w = r.width() / self.columns();
        let d = self.bend * (w / self.bend.x);
        self.lattice(Point::new(r.x0, r.y0), Vec2::new(0.0, w * 1.15), d)
    }

    fn triangly(&self) -> Shapes {
        let r = self.box_;
        let w = r.width() / self.columns();
        let h = r.height() / (r.height() / (w * 0.95)).round().clamp(1.0, 60.0);
        let mut out = vec![BezPath::new(); GROUPS];
        let (rows, cols) = ((r.height() / h) as i32 + 1, self.columns() as i32 + 1);
        let margin = ((self.over.y1 - r.y1) / h).ceil() as i32;
        let side = ((self.over.x1 - r.x1) / w).ceil() as i32;
        for row in -margin..rows + margin {
            let y = r.y0 + row as f64 * h;
            for col in -side - 1..cols + side {
                let x = r.x0 + col as f64 * w;
                let level = (2 * row).rem_euclid(GROUPS as i32) as usize;
                out[level].extend(crate::geom::poly(&[(x, y + h), (x + w / 2.0, y), (x + w, y + h)]));
                out[level + 1].extend(crate::geom::poly(&[(x + w / 2.0, y), (x + 1.5 * w, y), (x + w, y + h)]));
            }
        }
        self.clipped(out)
    }

    /// The wedges between arms that run from one node to far outside, given clockwise.
    fn fan(&self, arms: &[Vec<Point>]) -> Shapes {
        let n = arms.len();
        let shapes = (0..n)
            .map(|k| {
                let mut v = arms[k].clone();
                v.extend(arms[(k + 1) % n].iter().rev());
                polygon(&v)
            })
            .collect();
        self.clipped(shapes)
    }

    /// Point far along the direction `deg` clockwise from up, on the ellipse through the corners.
    fn aim(&self, deg: f64) -> Vec2 {
        let (s, c) = deg.to_radians().sin_cos();
        let v = Vec2::new(s * self.bend.x, -c * self.bend.y);
        v / v.hypot().max(1e-9)
    }

    fn gyronny(&self, swirl: f64) -> Shapes {
        let n = (self.n.clamp(4, 48) + 1) / 2 * 2;
        let step = 360.0 / n as f64;
        let node = self.moved(Vec2::new(1.0, 0.0));
        let width = self.u * (std::f64::consts::PI / n as f64);
        // Ornaments grow with the distance from the centre, where neighbouring lines run close.
        let narrow = (0..n).map(|k| self.aim(k as f64 * step).cross(self.aim((k + 1) as f64 * step)).abs()).fold(1.0, f64::min);
        let trim = self.trim(width).map(|t| {
            let length = (0.3 * self.u).max(3.0 * t.extent() / narrow.max(1e-3));
            t.tapered(length)
        });
        let arms: Vec<Vec<Point>> = (0..n)
            .map(|k| {
                let deg = (k as f64 - 1.0) * step;
                if swirl == 0.0 {
                    return lines::trace(&[Edge::straight(node, node + self.aim(deg) * self.far, trim.clone())], false);
                }
                // Quarter-circle sweep near the centre, straightening outside the field.
                let reach = 0.75 * self.u.max(self.half.x);
                let steps = 60;
                (0..=steps)
                    .map(|s| {
                        let t = s as f64 / steps as f64;
                        let dist = t * reach * 1.6;
                        node + self.aim(deg - 90.0 * swirl * (1.0 - t * 0.9) * (dist / reach).min(1.6)) * dist
                    })
                    .chain([node + self.aim(deg - 90.0 * swirl * 0.16) * self.far])
                    .collect()
            })
            .collect();
        self.fan(&arms)
    }

    fn sunburst(&self) -> Shapes {
        let n = self.n.clamp(3, 48) * 2;
        let node = self.moved(Vec2::new(1.0, 0.0));
        let step = 360.0 / n as f64;
        // Piece 1 is a ray pointing straight up.
        let arms: Vec<Vec<Point>> = (0..n)
            .map(|k| vec![node, node + crate::render::dir((k as f64 - 1.5) * step) * self.far])
            .collect();
        self.fan(&arms)
    }

    /// Rays fanning out over the upper half in two alternating colours, and the base below them.
    fn sunrise(&self) -> Shapes {
        let n = self.n.clamp(1, 48);
        let node = self.moved(Vec2::new(0.0, 1.0));
        let step = 180.0 / n as f64;
        let rays: Shapes = (0..n)
            .map(|k| {
                let dir = |i: usize| node + crate::render::dir(-90.0 + i as f64 * step) * self.far;
                // A wide wedge needs its middle too, or the chord would cut the field.
                polygon(&[node, dir(k), node + crate::render::dir(-90.0 + (k as f64 + 0.5) * step) * self.far, dir(k + 1)])
            })
            .collect();
        let mut shapes = alternately(rays);
        shapes.push(self.side(&[node - Vec2::new(self.far, 0.0), node + Vec2::new(self.far, 0.0)], Vec2::new(0.0, 1.0)));
        self.clipped(shapes)
    }

    fn corner_rays(&self) -> Shapes {
        let n = self.n.clamp(2, 48);
        let r = self.box_;
        // Shields have no corner in base; their rays start low on the dexter flank.
        let y = r.y1.min(self.c.y * 2.0 - r.y0);
        let x = self.geom.span_at_y(y - 0.02 * self.u).map_or(r.x0, |s| s.0);
        let node = Point::new(if (x - r.x0) < 0.02 * self.u { r.x0 } else { x }, y);
        // Equal steps along the far edges, as on the flag of the Seychelles.
        let (w, h) = (r.x1 - node.x, node.y - r.y0);
        let along = |t: f64| {
            let s = t * (w + h);
            if s < w { Vec2::new(s, -h) } else { Vec2::new(w, -h + (s - w)) }
        };
        let trail = self.off * 0.5;
        let ease = |t: f64| t.powf(2f64.powf(-trail * 2.0));
        let ray = |k: usize| {
            if k == 0 { return node + Vec2::new(-1.0, -1.0) * self.far; }
            if k == n { return node + Vec2::new(1.0, 1.0) * self.far; }
            let v = along(ease(k as f64 / n as f64));
            node + v * (self.far / v.hypot().max(1e-9))
        };
        let shapes = (0..n)
            .map(|k| polygon(&[node, ray(k), node + ((ray(k) - node) + (ray(k + 1) - node)), ray(k + 1)]))
            .collect::<Shapes>();
        let mut out = self.clipped(shapes);
        // What lies behind the corner belongs to the two outer rays.
        let used = out.iter().fold(BezPath::new(), |mut a, s| { a.extend(s.iter()); a });
        let rest = boolean(&self.over.to_path(0.1), &used, BoolOp::Subtract);
        if let Some(last) = out.last_mut() {
            *last = boolean(last, &rest, BoolOp::Union);
        }
        out
    }

    /// Shapes inside one another, outermost first. `shape` gets a relative size below 1.
    fn nested(&self, shape: impl Fn(f64) -> BezPath) -> Shapes {
        let n = self.n.clamp(1, 32);
        let mut out = vec![];
        let mut outer = self.over.to_path(0.1);
        for k in 1..n {
            let inner = shape(1.0 - k as f64 / n as f64);
            out.push(boolean(&outer, &inner, BoolOp::Subtract));
            outer = boolean(&outer, &inner, BoolOp::Intersect);
        }
        out.push(outer);
        out
    }

    fn lozenge(&self, c: Point, half: Vec2) -> BezPath {
        polygon(&[c - Vec2::new(0.0, half.y), c + Vec2::new(half.x, 0.0), c + Vec2::new(0.0, half.y), c - Vec2::new(half.x, 0.0)])
    }

    /// Quarterly of many: columns and rows, first row first.
    fn grid(&self, cols: usize, rows: usize) -> Vec<Region> {
        let r = self.box_;
        // Rows share the height that is visible at full width, so the base point gets the excess.
        let bottom = (self.c.y * 2.0 - r.y0).min(r.y1);
        let at = |k: usize, n: usize, a: f64, b: f64| a + (b - a) * k as f64 / n as f64;
        let across: Vec<Point> = (1..cols).map(|k| Point::new(at(k, cols, r.x0, r.x1), self.c.y)).collect();
        let shift = self.off * 0.3 * (bottom - r.y0) / rows as f64;
        let down: Vec<Point> = (1..rows).map(|k| Point::new(self.c.x, at(k, rows, r.y0, bottom) + shift)).collect();
        let (x, y) = (Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0));
        let columns = self.between(x, &across, r.width() / cols as f64, |p, t| self.cut(p, y, t));
        let bars = self.between(y, &down, r.width() / cols as f64, |p, t| self.cut(p, x, t));
        let mut out = vec![];
        for (i, bar) in bars.iter().enumerate() {
            for (j, col) in columns.iter().enumerate() {
                out.push(Region { path: boolean(bar, col, BoolOp::Intersect), index: i * cols + j, slot: (i + j) % 2 });
            }
        }
        out
    }

    /// The four quarters with a fifth shape on top.
    fn over_quarters(&self, top: BezPath, node: Point) -> Shapes {
        let mut v: Shapes = self.cross(node).iter().map(|q| boolean(q, &top, BoolOp::Subtract)).collect();
        v.push(boolean(&top, &self.over.to_path(0.1), BoolOp::Intersect));
        v
    }

    fn hoist_triangle(&self) -> BezPath {
        let r = self.box_;
        // Equilateral on a flag, as on most national flags.
        let tip = Point::new(r.x0 + (0.866 * r.height()).min(0.5 * r.width()) * (1.0 + 0.9 * self.off), self.c.y);
        let v = Vec2::new(r.x0 - tip.x, r.y1.min(self.c.y * 2.0 - r.y0) - self.c.y) * 1.8;
        self.side(&self.chain(&[tip + v, tip, tip + Vec2::new(v.x, -v.y)]), Vec2::new(-1.0, 0.0))
    }

    /// A shape at the hoist over horizontal stripes. A few stripes are separate regions; many
    /// alternate, so that three fills are enough.
    fn device_and_stripes(&self, device: BezPath) -> Vec<Region> {
        let plain = Division { line: Default::default(), offset: 0.0, ..self.div.clone() };
        let f = Frame::new(&plain, self.geom);
        let n = self.n.max(2);
        let mut stripes = f.strips(Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0), n, (f.box_.y0, f.box_.y1));
        if n > 4 {
            stripes = alternately(stripes);
        }
        let mut out = vec![Region { path: boolean(&device, &self.over.to_path(0.1), BoolOp::Intersect), index: 0, slot: 1 }];
        for (k, s) in stripes.iter().enumerate() {
            out.push(Region { path: boolean(s, &device, BoolOp::Subtract), index: k + 1, slot: k % 2 });
        }
        out
    }

    /// A line that swings once to each side of `p`, along `dir`.
    fn s_curve(&self, dir: Vec2, p: Point) -> Vec<Point> {
        let n = Vec2::new(dir.y, -dir.x);
        let l = if dir.x.abs() > 0.9 { self.half.x } else if dir.y.abs() > 0.9 { self.c.y - self.box_.y0 } else { self.half.hypot() };
        let b = 0.23 * self.u;
        let at = |along: f64, up: f64| p + dir * (along * l) + n * (up * b);
        let mut v = sample(CubicBez::new(at(-1.0, 0.0), at(-0.75, 1.15), at(-0.3, 1.15), at(0.0, 0.0)));
        v.pop();
        v.extend(sample(CubicBez::new(at(0.0, 0.0), at(0.3, -1.15), at(0.75, -1.15), at(1.0, 0.0))));
        // Leave the field along the last tangent.
        let t = Vec2::new(0.25 * l * dir.x, 0.25 * l * dir.y) + n * (1.15 * b);
        let t = t / t.hypot();
        v.insert(0, v[0] - t * self.far * 0.4);
        v.push(v[v.len() - 1] + t * self.far * 0.4);
        lines::trace(&[Edge { points: v, trim: self.trim(self.u) }], false)
    }
}

fn sample(c: CubicBez) -> Vec<Point> {
    (0..=64).map(|k| c.eval(k as f64 / 64.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Line, Shape};

    fn fields() -> Vec<Geom> {
        let shape = |kind: &str, ratio| crate::shapes::geom(&Shape { kind: kind.into(), ratio, ..Default::default() });
        let circle = Geom::new(kurbo::Circle::new((500.0, 500.0), 500.0).to_path(0.1), None);
        let sliver = Geom::new(crate::geom::poly(&[(0.0, 0.0), (120.0, 40.0), (90.0, 900.0), (20.0, 700.0)]), None);
        vec![shape("heater", 1.0), shape("flag", 2.0), circle, sliver]
    }

    fn area(p: &BezPath) -> f64 {
        p.area().abs()
    }

    fn check_tiling(d: &Division, g: &Geom) {
        let what = format!("{} {}", d.kind, d.line.kind);
        let rs = regions(d, g);
        let field = g.over().to_path(0.1);
        let whole = area(&field);
        let sum: f64 = rs.iter().map(|r| area(&boolean(&r.path, &field, BoolOp::Intersect))).sum();
        assert!((sum - whole).abs() < whole * 5e-4, "{what}: pieces cover {sum} of {whole}");
        let mut all = BezPath::new();
        rs.iter().for_each(|r| all.extend(r.path.iter()));
        let union = area(&boolean(&all, &field, BoolOp::Intersect));
        assert!((union - whole).abs() < whole * 5e-4, "{what}: union is {union} of {whole}");
        let mut seen: Vec<usize> = rs.iter().map(|r| r.index).collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..rs.len()).collect::<Vec<_>>(), "{what}");
        if let Some(n) = uses(&d.kind).regions {
            assert_eq!(n, rs.len(), "{what}");
        }
    }

    #[test]
    fn regions_tile_the_field() {
        for g in fields() {
            for info in ALL {
                for (line, offset) in [("plain", 0.0), ("engrailed", 0.3), ("nebuly", -0.4)] {
                    let d = Division { kind: info.id.into(), line: line.into(), offset, count: 8, ..Default::default() };
                    check_tiling(&d, &g);
                }
            }
        }
    }

    #[test]
    fn every_line_tiles_too() {
        let g = &fields()[0];
        for l in lines::ALL {
            for kind in ["per_pale", "quarterly", "per_saltire", "per_chevron", "per_pall", "barry", "bendy", "gyronny", "mantele"] {
                check_tiling(&Division { kind: kind.into(), line: l.id.into(), ..Default::default() }, g);
            }
        }
    }

    #[test]
    fn weights_set_the_stripes() {
        let g = &fields()[1];
        let d = Division { kind: "barry".into(), count: 3, weights: vec![2.0, 1.0, 1.0], ..Default::default() };
        let r = regions(&d, g);
        assert!((r[0].path.bounding_box().y1 - 500.0).abs() < 1e-3);
        assert!((r[1].path.bounding_box().height() - 250.0).abs() < 1e-3);
    }

    #[test]
    fn lines_meet_at_the_centre() {
        for g in fields() {
            for kind in ["per_pale", "per_fess", "per_bend", "per_bend_sinister", "quarterly", "per_saltire", "per_pall", "gyronny"] {
                let rs = regions(&Division { kind: kind.into(), count: 8, ..Default::default() }, &g);
                for r in rs {
                    let near = crate::geom::flatten(&r.path, 0.1).iter().flat_map(|p| {
                        (0..p.len()).map(|k| {
                            use kurbo::ParamCurveNearest;
                            kurbo::Line::new(p[k], p[(k + 1) % p.len()]).nearest(g.center, 1e-6).distance_sq
                        }).collect::<Vec<_>>()
                    }).fold(f64::MAX, f64::min);
                    assert!(near < 1e-3, "{kind} misses the centre by {near}");
                }
            }
        }
    }

    #[test]
    fn extreme_numbers_are_harmless() {
        let g = &fields()[0];
        let n = [0.0, -2.0, 1e9, f64::NAN, f64::NEG_INFINITY];
        for info in ALL {
            for (k, &x) in n.iter().enumerate() {
                let d = Division {
                    kind: info.id.into(),
                    line: Line { kind: lines::ALL[(k * 7 + 3) % lines::ALL.len()].id.into(), scale: x, depth: n[(k + 1) % 5] },
                    count: [0, u32::MAX, 1, 2, 1000][k],
                    offset: x,
                    weights: vec![x, 1.0, n[(k + 2) % 5]],
                };
                for r in regions(&d, g) {
                    assert!(r.path.elements().len() < 400_000);
                    assert!(r.path.is_finite(), "{} {x}", info.id);
                }
            }
        }
    }
}
