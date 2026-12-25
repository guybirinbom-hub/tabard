//! Ordinaries and subordinaries: chief, pale, bend, cross, bordure, canton, Nordic cross…
//!
//! Each kind builds a plain outline from the field's measurements; voiding, cotises and
//! fimbriation then work on that outline and are the same for all of them.

use crate::color::Rgb;
use crate::geom::{boolean, flatten, inset, polygon, BoolOp, Geom};
use crate::lines::{self, Edge, Sides, Trim};
use crate::model::{Fill, Line, Ordinary};
use crate::render::Ctx;
use crate::style;
use crate::svg::{d, num, parse_d, path_stroked};
use crate::util::Info;
use kurbo::{Affine, BezPath, Circle, CubicBez, ParamCurve, Point, Rect, Shape as _, Vec2};

/// Which settings of an [`Ordinary`] have an effect, for showing the right controls. Size, fill,
/// edge and counterchanging work for all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Supports {
    pub line: bool,
    pub count: bool,
    /// Spacing of the repeats.
    pub gap: bool,
    pub cotises: bool,
    pub voided: bool,
    pub offset: bool,
    /// What a count of 1 (the model's default) means: more than 1 for a label, fretty…
    pub default_count: u32,
    /// The largest count that still makes a difference.
    pub most_count: u32,
}

/// The widest contrasting edge, as a fraction of the field unit.
pub const MOST_EDGE: f64 = 0.09;

struct Kind {
    info: Info,
    /// Default thickness (or extent) as a fraction of the field unit.
    size: f64,
    /// l = line, n = count, g = gap, c = cotises, v = voided, o = offset.
    flags: &'static str,
    count: u32,
}

const fn k(id: &'static str, name: &'static str, group: &'static str, size: f64, flags: &'static str) -> Kind {
    Kind { info: Info::new(id, name, group), size, flags, count: 1 }
}

impl Kind {
    const fn of(mut self, count: u32) -> Kind {
        self.count = count;
        self
    }
}

const BAND: &str = "lngcvo";
const PIECE: &str = "lcvo";

const KINDS: &[Kind] = &[
    k("fess", "Fess", "Ordinaries", 0.29, BAND),
    k("pale", "Pale", "Ordinaries", 0.27, BAND),
    k("bend", "Bend", "Ordinaries", 0.23, BAND),
    k("bend_sinister", "Bend sinister", "Ordinaries", 0.23, BAND),
    k("chevron", "Chevron", "Ordinaries", 0.19, BAND),
    k("chevron_inverted", "Chevron reversed", "Ordinaries", 0.19, BAND),
    k("cross", "Cross", "Ordinaries", 0.21, PIECE),
    k("saltire", "Saltire", "Ordinaries", 0.2, PIECE),
    k("chief", "Chief", "Ordinaries", 0.29, PIECE),
    k("base", "Base", "Ordinaries", 0.27, PIECE),
    k("pall", "Pall", "Ordinaries", 0.19, PIECE),
    k("pall_reversed", "Pall reversed", "Ordinaries", 0.19, PIECE),
    k("pile", "Pile", "Ordinaries", 0.56, "lngcvo"),
    k("pile_reversed", "Pile reversed", "Ordinaries", 0.56, "lngcvo"),
    k("pile_dexter", "Pile from dexter", "Ordinaries", 0.5, "lngcvo"),
    k("pile_sinister", "Pile from sinister", "Ordinaries", 0.5, "lngcvo"),
    k("bar", "Bar", "Diminutives", 0.15, BAND),
    k("barrulet", "Barrulet", "Diminutives", 0.07, BAND),
    k("bars_gemel", "Bars gemel", "Diminutives", 0.04, BAND),
    k("pallet", "Pallet", "Diminutives", 0.13, BAND),
    k("endorse", "Endorse", "Diminutives", 0.055, BAND),
    k("bendlet", "Bendlet", "Diminutives", 0.11, BAND),
    k("bendlet_sinister", "Bendlet sinister", "Diminutives", 0.11, BAND),
    k("ribbon", "Ribbon", "Diminutives", 0.05, BAND),
    k("baton", "Baton", "Diminutives", 0.085, "lo"),
    k("baton_sinister", "Baton sinister", "Diminutives", 0.085, "lo"),
    k("chevronel", "Chevronel", "Diminutives", 0.09, BAND),
    k("fillet_cross", "Fillet cross", "Diminutives", 0.075, "lvo"),
    k("fillet_saltire", "Fillet saltire", "Diminutives", 0.075, "lvo"),
    k("bordure", "Bordure (border)", "Subordinaries", 0.12, "lv"),
    k("orle", "Orle (inner frame)", "Subordinaries", 0.055, "lg"),
    k("tressure", "Tressure", "Subordinaries", 0.02, "lng").of(2),
    k("tressure_flory", "Tressure flory counter-flory", "Subordinaries", 0.02, "g"),
    k("canton", "Canton", "Subordinaries", 0.36, "lcvo"),
    k("canton_sinister", "Canton sinister", "Subordinaries", 0.36, "lcvo"),
    k("quarter", "Quarter", "Subordinaries", 0.5, "lcvo"),
    k("gyron", "Gyron", "Subordinaries", 1.0, "lcv"),
    k("gyron_sinister", "Gyron sinister", "Subordinaries", 1.0, "lcv"),
    k("flaunches", "Flaunches", "Subordinaries", 0.25, "lcvo"),
    k("flasques", "Flasques", "Subordinaries", 0.15, "lcvo"),
    k("gussets", "Gussets", "Subordinaries", 0.17, "lcvo"),
    k("escutcheon", "Inescutcheon", "Subordinaries", 0.4, "lcvo"),
    k("fret", "Fret", "Subordinaries", 0.065, "o"),
    k("fretty", "Fretty", "Subordinaries", 0.038, "n").of(6),
    k("label", "Label", "Subordinaries", 0.055, "no").of(3),
    k("fess_couped", "Fess couped", "Couped", 0.2, "lvo"),
    k("pale_couped", "Pale couped", "Couped", 0.2, "lvo"),
    k("bend_couped", "Bend couped", "Couped", 0.17, "lvo"),
    k("chevron_couped", "Chevron couped", "Couped", 0.15, "lvo"),
    k("cross_couped", "Cross couped", "Couped", 0.22, "lvo"),
    k("saltire_couped", "Saltire couped", "Couped", 0.18, "lvo"),
    k("shakefork", "Shakefork", "Couped", 0.16, "lvo"),
    k("cross_formy", "Cross formy throughout", "Crosses", 0.15, "cvo"),
    k("cross_pointed", "Cross pointed", "Crosses", 0.2, "lcvo"),
    k("cross_nowy", "Cross nowy", "Crosses", 0.19, "lcvo"),
    k("cross_quadrate", "Cross quadrate", "Crosses", 0.19, "lcvo"),
    k("cross_quarter_pierced", "Cross quarter-pierced", "Crosses", 0.24, "vo"),
    k("cross_parted", "Cross triple-parted and fretted", "Crosses", 0.045, "o"),
    k("saltire_parted", "Saltire triple-parted and fretted", "Crosses", 0.045, "o"),
    k("chevron_throughout", "Chevron throughout", "Variations", 0.16, "lcvo"),
    k("chevron_couched", "Chevron from dexter", "Variations", 0.17, BAND),
    k("pall_couched", "Pall from dexter", "Variations", 0.19, PIECE),
    k("chief_triangular", "Chief triangular", "Variations", 0.46, "lcvo"),
    k("chief_enarched", "Chief enarched", "Variations", 0.2, "lcvo"),
    k("chief_pale", "Chief-pale", "Variations", 0.26, "lcvo"),
    k("base_arched", "Champagne (arched base)", "Variations", 0.34, "lcvo"),
    k("point", "Point in base", "Variations", 0.44, "lcvo"),
    k("nordic_cross", "Nordic cross", "Flags", 1.0 / 7.0, PIECE),
    k("st_george_cross", "St George's cross", "Flags", 0.2, PIECE),
    k("st_patrick_saltire", "St Patrick's saltire (pinwheel)", "Flags", 1.0 / 15.0, "o"),
    k("hoist_triangle", "Hoist triangle", "Flags", 1.0, "lcvo"),
    k("hoist_band", "Hoist band", "Flags", 0.33, "lcvo"),
    k("fly_band", "Fly band", "Flags", 0.33, "lcvo"),
    k("canadian_pale", "Canadian pale", "Flags", 0.5, "lcvo"),
    k("corner_triangle", "Corner triangle", "Flags", 0.55, "lcvo"),
    k("corner_triangles", "Four corner triangles", "Flags", 0.34, "lcv"),
    k("corner_cantons", "Four corner cantons", "Flags", 0.28, "lcv"),
    k("sun_disc", "Sun disc", "Flags", 0.6, "lcvo"),
    k("half_disc", "Rising disc", "Flags", 0.6, "lcvo"),
    k("ring", "Ring", "Flags", 0.09, "o"),
    k("central_lozenge", "Central lozenge", "Flags", 0.757, "lcvo"),
    k("wave_band", "Flowing band", "Flags", 0.22, "ngcvo"),
    k("mount", "Mount", "Landscape", 0.3, "co"),
    k("trimount", "Trimount", "Landscape", 0.34, "co"),
    k("hills", "Rolling hills", "Landscape", 0.32, "o"),
    k("mountains", "Mountains", "Landscape", 0.42, "no").of(3),
    k("water", "Water in base", "Landscape", 0.3, "no").of(4),
    k("waves", "Waves in base", "Landscape", 0.035, "nlgo").of(4),
];

const fn infos<const N: usize>() -> [Info; N] {
    let mut out = [Info::new("", "", ""); N];
    let mut i = 0;
    while i < N {
        out[i] = KINDS[i].info;
        i += 1;
    }
    out
}

pub const ALL: &[Info] = &infos::<{ KINDS.len() }>();

fn lookup(kind: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.info.id == kind).unwrap_or(&KINDS[0])
}

pub fn supports(kind: &str) -> Supports {
    let k = lookup(kind);
    let has = |c| k.flags.contains(c);
    Supports {
        line: has('l'),
        count: has('n'),
        gap: has('g'),
        cotises: has('c'),
        voided: has('v'),
        offset: has('o'),
        default_count: k.count,
        most_count: match kind {
            "mountains" => 7,
            "tressure" => 8,
            _ => 12,
        },
    }
}

/// Outline of everything the ordinary covers, for hit testing. May extend past the field.
pub fn outline(o: &Ordinary, geom: &Geom) -> BezPath {
    let body = Plan::new(o, geom).body();
    let edge = edge_width(o, geom);
    if edge > 0.0 { boolean(&body, &inset(&body, -edge), BoolOp::Union) } else { body }
}

/// Draws the ordinary with `fill` (which replaces `o.fill` when counterchanged).
pub fn draw(ctx: &mut Ctx, o: &Ordinary, fill: &Fill, geom: &Geom) -> String {
    let plan = Plan::new(o, geom);
    let body = plan.body();
    if body.elements().is_empty() {
        return String::new();
    }
    let (ink, w) = ctx.line();
    let mut out = String::new();
    let edge = edge_width(o, geom);
    if edge > 0.0 {
        // The fimbriation is a stroke under the ordinary, so its width is exact all round.
        let paint = ctx.ink(o.edge.ink, geom.unit);
        let data = d(&body);
        let mut stroke = |paint: &str, width: f64| {
            out.push_str(&format!(
                "<path d=\"{data}\" fill=\"{paint}\" stroke=\"{paint}\" stroke-width=\"{}\" stroke-linejoin=\"miter\" stroke-miterlimit=\"8\"/>",
                num(width)
            ));
        };
        if w > 0.0 {
            stroke(&ink.css(), 2.0 * edge + w);
        }
        stroke(&paint, 2.0 * edge);
    }
    let paint = ctx.paint(fill, geom.unit);
    out.push_str(&path_stroked(&body, &paint, ink, w));
    out.push_str(&plan.details(ctx, fill, &body));
    out
}

fn edge_width(o: &Ordinary, geom: &Geom) -> f64 {
    if o.edge.width.is_finite() { o.edge.width.clamp(0.0, MOST_EDGE) * geom.unit } else { 0.0 }
}

/// Finite value within limits, or the default.
fn tame(v: f64, default: f64, lo: f64, hi: f64) -> f64 {
    if v.is_finite() { v.clamp(lo, hi) } else { default }
}

const UP: Vec2 = Vec2::new(0.0, -1.0);
const DOWN: Vec2 = Vec2::new(0.0, 1.0);
const RIGHT: Vec2 = Vec2::new(1.0, 0.0);
const LEFT: Vec2 = Vec2::new(-1.0, 0.0);

/// Centre, direction, half length and half width of a straight strip.
type Strip = (Point, Vec2, f64, f64);

/// How the arms of a cross-like figure end.
#[derive(Clone, Copy)]
enum End {
    /// Beyond the edge of the field.
    Through,
    /// Square, this far from the centre.
    Couped(f64),
    /// With a point this far from the centre.
    Pointed(f64),
}

/// Cleaned-up settings and the field's measurements.
struct Plan<'a> {
    o: &'a Ordinary,
    kind: &'static Kind,
    geom: &'a Geom,
    /// The field's box.
    r: Rect,
    over: Rect,
    /// Centre of the field, moved by the offset setting.
    c: Point,
    /// The offset setting in user units.
    shift: Vec2,
    u: f64,
    /// Thickness or extent in user units.
    t: f64,
    /// The size setting.
    size: f64,
    n: usize,
    gap: f64,
    bend: Vec2,
    bend_sinister: Vec2,
    /// Whether the field narrows towards the base, as shields do.
    tapered: bool,
    /// Whether the field has a round or straight outline broken up by many small teeth.
    toothed: bool,
    /// Whether several sharp notches cut into the field, which mitred insets would turn into long spikes.
    notched: bool,
    far: f64,
}

impl<'a> Plan<'a> {
    fn new(o: &'a Ordinary, geom: &'a Geom) -> Plan<'a> {
        let kind = lookup(&o.kind);
        let r = geom.rect;
        let v = geom.center - Point::new(r.x0, r.y0);
        let bend = v / v.hypot().max(1e-9);
        let moves = kind.flags.contains('o');
        let part = |v: f64| if moves { tame(v, 0.0, -1.5, 1.5) } else { 0.0 };
        let hung = matches!(kind.info.id, "chief" | "chief_triangular" | "chief_enarched" | "chief_pale" | "label");
        let sunk = if hung { sunken_top(geom) } else { 0.0 };
        let shift = Vec2::new(part(o.offset.0) * r.width(), part(o.offset.1) * r.height() + sunk);
        let size = tame(o.size, 1.0, 0.05, 6.0);
        let n = if !kind.flags.contains('n') { 1 } else if o.count <= 1 { kind.count } else { o.count.min(24) };
        Plan {
            o,
            kind,
            geom,
            r,
            over: geom.over(),
            c: geom.center + shift,
            shift,
            u: geom.unit,
            t: kind.size * geom.unit * size,
            size,
            n: n as usize,
            gap: tame(o.gap, 1.0, 0.0, 6.0),
            bend,
            bend_sinister: Vec2::new(bend.x, -bend.y),
            tapered: geom.center.y < r.center().y - 0.01 * r.height() || narrow_foot(geom),
            toothed: toothed(geom),
            notched: notched(geom),
            far: 2.0 * (r.width() + r.height()),
        }
    }

    /// The finished outline: shape, voiding and cotises, cut to the surroundings of the field.
    fn body(&self) -> BezPath {
        let plain = Line::default();
        let line = if self.kind.flags.contains('l') { &self.o.line } else { &plain };
        let mut body = self.shape(line);
        if self.o.voided && self.kind.flags.contains('v') {
            let rim = 0.21 * self.t.min(self.kind.size.min(0.3) * self.size * self.u);
            body = boolean(&body, &inset(&body, rim.min(0.055 * self.u)), BoolOp::Subtract);
        }
        let cotises = self.cotises();
        if cotises > 0 {
            // Parallel lines are followed by the cotises; other ornaments get plain ones.
            let follow = lines::sides(&line.kind) == Sides::Parallel;
            let (reach, base) = if follow { (0.0, self.shape(line)) } else { (self.line_reach(), self.shape(&plain)) };
            let (gap, width) = self.cotise_size();
            for i in 0..cotises {
                let from = reach + gap + (gap * 0.8 + width) * i as f64;
                let strip = boolean(&inset(&base, -(from + width)), &inset(&base, -from), BoolOp::Subtract);
                body.extend(strip.iter());
            }
        }
        boolean(&body, &self.over.to_path(0.1), BoolOp::Intersect)
    }

    fn cotises(&self) -> usize {
        if self.kind.flags.contains('c') { self.o.cotises.min(4) as usize } else { 0 }
    }

    /// Distance to the first cotise and its width.
    fn cotise_size(&self) -> (f64, f64) {
        let k = (self.t / (0.2 * self.u)).clamp(0.4, 1.0) * self.u;
        (0.042 * k, 0.036 * k)
    }

    /// How far the line stands out from the ordinary, within reason.
    fn line_reach(&self) -> f64 {
        lines::reach(&self.o.line, self.line_unit()).0.min(0.15 * self.u)
    }

    /// Room taken by the cotises on each side.
    fn cotise_room(&self) -> f64 {
        let (gap, width) = self.cotise_size();
        let n = self.cotises() as f64;
        if n > 0.0 { self.line_reach() + (gap + width) * n } else { 0.0 }
    }

    /// Unit for the line's ornament: smaller on thin pieces.
    fn line_unit(&self) -> f64 {
        self.u * (self.t / (0.27 * self.u)).clamp(0.12, 1.0).powf(0.7)
    }

    fn trim(&self, line: &Line) -> Option<Trim> {
        Trim::new(line, self.line_unit())
    }

    // ---- building blocks ----

    /// Half length that takes a line through `p` across the whole field.
    fn run(&self, p: Point, dir: Vec2) -> f64 {
        crate::render::corners(self.over).iter().map(|q| (*q - p).dot(dir).abs()).fold(0.0, f64::max) + 0.1 * self.u
    }

    fn spine(&self, p: Point, dir: Vec2) -> [Point; 2] {
        let l = self.run(p, dir);
        [p - dir * l, p + dir * l]
    }

    /// A band along `spine`. `across` leads from the upper edge to the lower one, which must lie to
    /// the right of travel.
    fn band(&self, spine: &[Point], across: Vec2, line: &Line, both: bool) -> BezPath {
        let trim = self.trim(line);
        let moved = |v: Vec2| -> Vec<Point> { spine.iter().map(|p| *p + v).collect() };
        let trace = |pts: Vec<Point>, trim: &Option<Trim>| {
            lines::trace(&pts.windows(2).map(|w| Edge::straight(w[0], w[1], trim.clone())).collect::<Vec<_>>(), false)
        };
        let mut upper = trace(moved(across * -0.5), &trim);
        let lower = match lines::sides(&line.kind) {
            Sides::Parallel => upper.iter().rev().map(|p| *p + across).collect(),
            sides => {
                let mut pts = moved(across * 0.5);
                pts.reverse();
                trace(pts, if sides == Sides::Both || both { &trim } else { &None })
            }
        };
        upper.extend(lower);
        polygon(&upper)
    }

    /// Centres of `n` parallel pieces along an axis, evenly spread over `room` (half the length
    /// available), and their thickness.
    fn spread(&self, room: f64, thickness: f64) -> (Vec<f64>, f64) {
        let n = self.n as f64;
        if self.n == 1 {
            return (vec![0.0], thickness);
        }
        let extra = 2.0 * self.cotise_room();
        let t = thickness.min(2.2 * room / (2.0 * n + 1.0) * self.size.max(1.0)).min(2.0 * room / n);
        let space = ((2.0 * room - n * (t + extra)) / (n + 1.0)).max(0.12 * t) * self.gap;
        let pitch = t + extra + space;
        ((0..self.n).map(|i| (i as f64 - (n - 1.0) / 2.0) * pitch).collect(), t)
    }

    /// Straight bands across the field: fess, pale, bend and their diminutives.
    fn bands(&self, dir: Vec2, line: &Line) -> BezPath {
        let axis = Vec2::new(-dir.y, dir.x);
        let middle = self.geom.center;
        let room = if dir.y == 0.0 {
            (middle.y - self.r.y0).min(self.r.y1 - middle.y)
        } else if dir.x == 0.0 {
            self.r.width() / 2.0
        } else {
            0.75 * (axis.x.abs() * self.r.width() + axis.y.abs() * (middle.y - self.r.y0) * 2.0) / 2.0
        };
        let (at, t) = self.spread(room, self.t);
        self.collect(at.iter().map(|&x| self.band(&self.spine(self.c + axis * x, dir), axis * t, line, dir.x == 0.0)))
    }

    fn gemels(&self, line: &Line) -> BezPath {
        let inner = 1.15 * self.t * self.gap.max(0.3);
        let (at, _) = self.spread(self.c.y - self.r.y0, 2.0 * self.t + inner);
        let half = (inner + self.t) / 2.0;
        self.collect(at.iter().flat_map(|&y| [y - half, y + half]).map(|y| {
            self.band(&self.spine(self.c + DOWN * y, RIGHT), DOWN * self.t, line, false)
        }))
    }

    fn collect(&self, parts: impl Iterator<Item = BezPath>) -> BezPath {
        let mut out = BezPath::new();
        let mut n = 0;
        for p in parts {
            out.extend(p.iter());
            n += 1;
        }
        if n > 1 { boolean(&out, &BezPath::new(), BoolOp::Union) } else { out }
    }

    /// Chevrons: apex up for `way` 1, down for -1.
    fn chevrons(&self, way: f64, line: &Line) -> BezPath {
        let slope = self.bend.y / self.bend.x;
        let drop = self.r.width() / 2.0 * slope;
        // The figure as a whole is centred, not its apex.
        let rise = drop * if self.tapered { 0.27 } else { 0.45 };
        let half = self.over.width() + self.shift.x.abs();
        let high = self.t / self.bend.x;
        let (at, t) = self.spread(0.62 * self.r.height() / 2.0 + 0.1 * self.u, high);
        self.collect(at.iter().map(|&y| {
            let tip = self.c + DOWN * (y - way * rise);
            let v = Vec2::new(half, half * slope * way);
            self.band(&[tip + Vec2::new(-v.x, v.y), tip, tip + v], DOWN * t, line, false)
        }))
    }

    fn chevrons_couched(&self, line: &Line) -> BezPath {
        let slope = self.bend.x / self.bend.y;
        let half = self.over.height() + self.shift.y.abs();
        let reach = (self.c.y - self.r.y0) * slope;
        let (at, t) = self.spread(0.4 * self.r.width(), self.t / self.bend.y);
        self.collect(at.iter().map(|&x| {
            let tip = self.c + RIGHT * (x + 0.42 * reach);
            let v = Vec2::new(half * slope, half);
            // Runs down, so that its left hand side faces the fly.
            self.band(&[tip - v, tip, tip + Vec2::new(-v.x, v.y)], LEFT * t, line, true)
        }))
    }

    /// Closed outline from corners in clockwise order; `edges[i]` tells whether the edge from
    /// corner i to the next carries the line.
    fn figure(&self, corners: &[Point], line: &Line, edges: impl Fn(usize) -> bool) -> BezPath {
        let trim = self.trim(line);
        let n = corners.len();
        let list: Vec<Edge> = (0..n)
            .map(|i| Edge::straight(corners[i], corners[(i + 1) % n], if edges(i) { trim.clone() } else { None }))
            .collect();
        polygon(&lines::trace(&list, true))
    }

    /// Arms of half width `w` along `dirs` (clockwise) joined at `c`.
    fn arms(&self, c: Point, dirs: &[Vec2], w: f64, end: End, line: &Line) -> BezPath {
        let n = dirs.len();
        let side = |d: Vec2| Vec2::new(d.y, -d.x) * w; // anticlockwise edge
        let mut pts = vec![];
        let mut decorated = vec![];
        for (i, &d) in dirs.iter().enumerate() {
            let next = dirs[(i + 1) % n];
            let l = match end {
                End::Through => self.run(c, d),
                End::Couped(l) | End::Pointed(l) => l.max(w * 1.2),
            };
            let s = side(d);
            match end {
                End::Pointed(_) => {
                    let neck = c + d * (l - w * 1.6).max(w * 1.05);
                    pts.extend([neck + s, c + d * l, neck - s]);
                    decorated.extend([false, false]);
                }
                _ => {
                    pts.extend([c + d * l + s, c + d * l - s]);
                    decorated.push(false);
                }
            }
            // Where the clockwise edge of this arm meets the next one.
            let turn = d.cross(next);
            let corner = if turn.abs() < 1e-6 { c - s } else { c + d * ((side(next) + s).cross(next) / turn) - s };
            pts.push(corner);
            decorated.extend([true, true]);
        }
        self.figure(&pts, line, |i| decorated[i])
    }

    /// Cross or saltire. Lines that run parallel, or make one ornament, are drawn as crossing bands.
    fn crossing(&self, c: Point, dirs: [Vec2; 4], w: f64, end: End, line: &Line) -> BezPath {
        let bands = lines::sides(&line.kind) == Sides::Parallel || lines::is_single(&line.kind);
        if !bands || lines::is_plain(line) {
            return self.arms(c, &dirs, w, end, line);
        }
        let l = |d: Vec2| match end {
            End::Through => self.run(c, d),
            End::Couped(l) | End::Pointed(l) => l,
        };
        self.collect([dirs[1], if dirs[0].x > 0.0 { dirs[0] } else { -dirs[0] }].into_iter().map(|d| {
            let axis = Vec2::new(-d.y, d.x);
            self.band(&[c - d * l(d), c + d * l(d)], axis * (2.0 * w), line, true)
        }))
    }

    fn cross_dirs(&self) -> [Vec2; 4] {
        [UP, RIGHT, DOWN, LEFT]
    }

    fn saltire_dirs(&self) -> [Vec2; 4] {
        [self.bend_sinister, self.bend, -self.bend_sinister, -self.bend]
    }

    /// Everything beyond a line: `line` runs so that the ordinary is on its right.
    fn beyond(&self, line: &[Point], toward: Vec2) -> BezPath {
        let mut v = line.to_vec();
        if let (Some(&a), Some(&b)) = (line.first(), line.last()) {
            v.push(b + toward * self.far);
            v.push(a + toward * self.far);
        }
        polygon(&v)
    }

    /// Chief and base: a strip along the top or bottom edge. Moved away from its edge, it becomes a
    /// free strip.
    fn flush(&self, up: bool, line: &Line) -> BezPath {
        let (edge, out) = if up { (self.r.y0, UP) } else { (self.r.y1, DOWN) };
        // On a shield the visible part of the base starts higher.
        let t = self.t + if !up && self.tapered { 0.16 * self.u } else { 0.0 };
        let y = edge + self.shift.y - out.y * t;
        let sunk = if up { sunken_top(self.geom) } else { 0.0 };
        let loose = (self.shift.y - sunk) * out.y < -1e-6 * self.u;
        let l = self.over.width();
        let (a, b) = (Point::new(self.geom.center.x - l, y), Point::new(self.geom.center.x + l, y));
        let run = if up { [b, a] } else { [a, b] };
        let traced = lines::trace(&[Edge::straight(run[0], run[1], self.trim(line))], false);
        let far = if loose { edge + self.shift.y } else { edge + out.y * self.far };
        let mut v = traced;
        v.push(Point::new(run[1].x, far));
        v.push(Point::new(run[0].x, far));
        polygon(&v)
    }

    fn side_band(&self, dexter: bool, line: &Line) -> BezPath {
        let (edge, out) = if dexter { (self.r.x0, LEFT) } else { (self.r.x1, RIGHT) };
        let t = self.t.max(self.size * 0.27 * self.r.width()).min(0.9 * self.r.width());
        let x = edge + self.shift.x - out.x * t;
        let l = self.over.height();
        let (a, b) = (Point::new(x, self.c.y - l), Point::new(x, self.c.y + l));
        let run = if dexter { [a, b] } else { [b, a] };
        let loose = self.shift.x * out.x < 0.0;
        let far = if loose { edge + self.shift.x } else { edge + out.x * self.far };
        let mut v = lines::trace(&[Edge::straight(run[0], run[1], self.trim(line))], false);
        v.push(Point::new(far, run[1].y));
        v.push(Point::new(far, run[0].y));
        polygon(&v)
    }

    /// A rectangle in a corner of the field; the two inner edges carry the line.
    fn corner_box(&self, w: f64, h: f64, right: bool, bottom: bool, line: &Line) -> BezPath {
        let (x, sx) = if right { (self.r.x1, -1.0) } else { (self.r.x0, 1.0) };
        let (y, sy) = if bottom { (self.r.y1, -1.0) } else { (self.r.y0, 1.0) };
        let at = |loose: bool, edge: f64, shift: f64, s: f64| if loose { edge + shift } else { edge + shift - s * 0.4 * self.u };
        let x_out = at(self.shift.x * sx > 0.0, x, self.shift.x, sx);
        let y_out = at(self.shift.y * sy > 0.0, y, self.shift.y, sy);
        let (x_in, y_in) = (x + self.shift.x + sx * w, y + self.shift.y + sy * h);
        let mut pts = vec![Point::new(x_out, y_out), Point::new(x_in, y_out), Point::new(x_in, y_in), Point::new(x_out, y_in)];
        let mut inner = [1, 2];
        if sx * sy < 0.0 {
            pts.reverse();
            inner = [0, 1];
        }
        self.figure(&pts, line, |i| inner.contains(&i))
    }

    fn canton_size(&self) -> (f64, f64) {
        if self.is_flag() {
            let h = 0.46 * self.r.height() * self.size;
            ((0.38 * self.r.width() * self.size).min(1.5 * h), h)
        } else {
            (self.t, self.t)
        }
    }

    /// Whether the field is a plain rectangle.
    fn is_flag(&self) -> bool {
        let area: f64 = self.geom.path.area().abs();
        area > 0.985 * self.r.area()
    }

    /// Wedge from outside the field to `tip`: `open` is half the width at distance `long`.
    fn wedge(&self, tip: Point, back: Vec2, open: f64, long: f64, line: &Line) -> BezPath {
        let side = Vec2::new(-back.y, back.x) * open;
        let v = back * long;
        let k = 1.5;
        let run = [tip + (v - side) * k, tip, tip + (v + side) * k];
        // Keep the ordinary on the right of travel.
        let run = if (run[1] - run[0]).cross(run[2] - run[1]) > 0.0 { run } else { [run[2], run[1], run[0]] };
        let trim = self.trim(line);
        let mut pts = lines::trace(&[Edge::straight(run[0], run[1], trim.clone()), Edge::straight(run[1], run[2], trim)], false);
        let far = back * self.far;
        pts.push(run[2] + far);
        pts.push(run[0] + far);
        polygon(&pts)
    }

    /// `n` piles side by side along an edge. `back` points to that edge.
    fn piles(&self, back: Vec2, line: &Line) -> BezPath {
        let along = Vec2::new(back.y.abs(), back.x.abs());
        let (length, breadth) = if back.y != 0.0 { (self.r.height(), self.r.width()) } else { (self.r.width(), self.r.height()) };
        let edge = if back.y < 0.0 { self.r.y0 } else if back.y > 0.0 { self.r.y1 } else if back.x < 0.0 { self.r.x0 } else { self.r.x1 };
        let n = self.n as f64;
        let breadth = if back.x != 0.0 { breadth.min((self.geom.center.y - self.r.y0) * 2.0) } else { breadth };
        let wide = self.t.min(breadth / n * 0.96 * self.size.max(1.0));
        let pitch = if self.n > 1 { (breadth / n).max(wide) * self.gap } else { 0.0 };
        let long = length * if self.n > 1 { 0.74 } else { 0.86 };
        let base = if back.y != 0.0 { Point::new(self.c.x, edge + self.shift.y) } else { Point::new(edge + self.shift.x, self.c.y) };
        self.collect((0..self.n).map(|i| {
            let tip = base + along * ((i as f64 - (n - 1.0) / 2.0) * pitch) - back * long;
            self.wedge(tip, back, wide / 2.0, long, line)
        }))
    }

    /// Outline following the field at distance `by`, as polygons turning anticlockwise.
    /// Toothed fields (starbursts, gears) are followed smoothly rather than tooth by tooth.
    fn follow(&self, by: f64) -> Vec<Vec<Point>> {
        let path = &self.geom.path;
        let inner = if self.notched && by > 0.0 { worn(path, by) } else { inset(path, by) };
        let mut polys = flatten(&inner, 0.1);
        // Specks left over in the corners.
        polys.retain(|p| polygon(p).area().abs() > 1e-3 * self.u * self.u);
        if self.toothed && !polys.is_empty() {
            polys = vec![hull(polys.concat())];
        }
        for p in &mut polys {
            if clockwise(p) {
                p.reverse();
            }
        }
        polys
    }

    /// Everything within a contour that follows the field; its ornament points inwards.
    fn opening(&self, by: f64, line: &Line) -> BezPath {
        let mut out = BezPath::new();
        for p in self.follow(by) {
            out.extend(polygon(&lines::decorate_closed(line, &p, self.line_unit().max(0.55 * self.u))));
        }
        out
    }

    fn orle(&self, from: f64, width: f64, line: &Line) -> BezPath {
        let mut outer = BezPath::new();
        for mut p in self.follow(from) {
            p.reverse();
            outer.extend(polygon(&lines::decorate_closed(line, &p, self.line_unit())));
        }
        let mut inner = BezPath::new();
        for p in self.follow(from + width) {
            inner.extend(polygon(&lines::decorate_closed(line, &p, self.line_unit())));
        }
        boolean(&outer, &inner, BoolOp::Subtract)
    }

    fn tressures(&self, first: f64, line: &Line) -> BezPath {
        let pitch = self.t + 0.03 * self.u * self.gap;
        self.collect((0..self.n.min(8)).map(|i| self.orle(first + i as f64 * pitch, self.t, line)))
    }

    /// Double tressure with half fleurs-de-lis growing alternately outwards and inwards.
    fn tressure_flory(&self) -> BezPath {
        let gap = 0.036 * self.u * self.gap.max(0.2);
        let first = 0.125 * self.u;
        let mid = first + self.t + gap / 2.0;
        let mut bands = self.orle(first, self.t, &Line::default());
        bands.extend(self.orle(first + self.t + gap, self.t, &Line::default()).iter());
        let mut fleurs = BezPath::new();
        let (head, foot) = (parse_d(FLEUR), parse_d(FLEUR_FOOT));
        let h = 0.09 * self.u * self.size.clamp(0.6, 1.6);
        for p in self.follow(mid) {
            let spacing = 0.13 * self.u;
            let length = |run: &[Point]| run.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
            let mut runs = lines::split_at_corners(&p);
            if runs.len() > 8 && runs.iter().map(|r| length(r)).sum::<f64>() < 3.0 * spacing * runs.len() as f64 {
                // A toothed outline: its sides are too short to carry fleurs of their own.
                runs = vec![runs.concat()];
            }
            let smooth = runs.len() == 1;
            for run in runs {
                let len = length(&run);
                let pairs = |odd: f64| ((len / spacing - odd) / 2.0).round().clamp(1.0 - odd, 60.0) as usize * 2;
                // An odd number, so that every side is symmetrical and has a head at both ends;
                // around a smooth outline an even one, so that heads and feet keep alternating.
                let (n, lead) = if smooth { (pairs(0.0), 0.0) } else { (pairs(1.0) + 1, 0.5) };
                for i in 0..n {
                    let (at, dir) = along(&run, len * (i as f64 + lead) / n as f64);
                    // The run turns anticlockwise: outwards is to the right of travel.
                    let outwards = Vec2::new(-dir.y, dir.x) * if i % 2 == 0 { 1.0 } else { -1.0 };
                    let up = Affine::new([-outwards.y, outwards.x, outwards.x, outwards.y, at.x, at.y]);
                    let rim = gap / 2.0 + self.t * 0.6;
                    fleurs.extend((up * Affine::translate((0.0, rim)) * Affine::scale_non_uniform(h * 0.58, h) * head.clone()).iter());
                    fleurs.extend((up * Affine::translate((0.0, -rim)) * Affine::scale_non_uniform(h * 0.58, -h) * foot.clone()).iter());
                }
            }
        }
        boolean(&bands, &same_way(&fleurs), BoolOp::Union)
    }

    fn flanks(&self, line: &Line) -> BezPath {
        let half = (self.geom.center.y - self.r.y0) * 1.04;
        let s = self.t.min(0.48 * self.r.width());
        let radius = (half * half + s * s) / (2.0 * s);
        let trim = self.trim(line);
        let arc = |edge: f64, way: f64| {
            let centre = Point::new(edge + way * (s - radius), self.geom.center.y + self.shift.y);
            let open = (half / radius).clamp(-1.0, 1.0).asin();
            let open = if s > half { std::f64::consts::PI - open } else { open };
            let mut pts: Vec<Point> = (0..=80)
                .map(|i| {
                    let a = open * (i as f64 / 40.0 - 1.0);
                    centre + Vec2::new(way * a.cos(), a.sin()) * radius
                })
                .collect();
            if way < 0.0 {
                pts.reverse();
            }
            self.beyond(&lines::trace(&[Edge { points: pts, trim: trim.clone() }], false), Vec2::new(-way, 0.0))
        };
        let dx = self.shift.x;
        self.collect([arc(self.r.x0 + dx, 1.0), arc(self.r.x1 - dx, -1.0)].into_iter())
    }

    fn gussets(&self, line: &Line) -> BezPath {
        let w = self.t.min(0.45 * self.r.width());
        let trim = self.trim(line);
        let side = |x: f64, way: f64| {
            let top = Point::new(x, self.r.y0 + self.shift.y);
            let knee = top + Vec2::new(way * w, w * 1.25);
            let mut pts = [top - Vec2::new(way * w, w * 1.25), knee, Point::new(knee.x, self.over.y1 + self.u * 0.2)];
            if way < 0.0 {
                pts.reverse();
            }
            let edges: Vec<Edge> = pts.windows(2).map(|p| Edge::straight(p[0], p[1], trim.clone())).collect();
            self.beyond(&lines::trace(&edges, false), Vec2::new(-way, 0.0))
        };
        self.collect([side(self.r.x0 + self.shift.x, 1.0), side(self.r.x1 - self.shift.x, -1.0)].into_iter())
    }

    /// A closed smooth or angular outline whose ornament points outwards.
    fn closed(&self, path: &BezPath, line: &Line) -> BezPath {
        let mut out = BezPath::new();
        for mut p in flatten(path, 0.1) {
            if !clockwise(&p) {
                p.reverse();
            }
            out.extend(polygon(&lines::decorate_closed(line, &p, self.line_unit())));
        }
        out
    }

    /// Curves from `tip` to both sides, as one run from left to right.
    fn hill(&self, tip: Point, half: f64, a: (f64, f64), b: (f64, f64), drop: f64) -> Vec<Point> {
        let run = |s: f64| -> Vec<Point> {
            let at = |x: f64, y: f64| tip + Vec2::new(s * x * half, y * drop);
            let c = CubicBez::new(tip, at(a.0, a.1), at(b.0, b.1), at(1.0, 1.0));
            (0..=64).map(|i| c.eval(i as f64 / 64.0)).collect()
        };
        let mut v = run(-1.0);
        v.reverse();
        v.pop();
        v.extend(run(1.0));
        v
    }

    /// The area above or below a curve that carries the line.
    fn curved(&self, mut points: Vec<Point>, up: bool, line: &Line) -> BezPath {
        if up {
            points.reverse();
        }
        let peak = points.len() / 2;
        let sharp = {
            let (a, b, c) = (points[peak - 1], points[peak], points[peak + 1]);
            (b - a).cross(c - b).abs() > 0.2 * a.distance(b) * b.distance(c)
        };
        let trim = self.trim(line);
        let edges = if sharp {
            vec![Edge { points: points[..=peak].to_vec(), trim: trim.clone() }, Edge { points: points[peak..].to_vec(), trim }]
        } else {
            vec![Edge { points, trim }]
        };
        self.beyond(&lines::trace(&edges, false), if up { UP } else { DOWN })
    }

    /// Straight strips laid over and under each other. `over(i, j)` tells whether strip `i`
    /// passes over strip `j`; the lower one is cut, leaving a hairline gap. Only the first `drawn`
    /// strips are returned.
    fn weave(&self, strips: &[Strip], drawn: usize, gap: f64, over: impl Fn(usize, usize) -> bool) -> BezPath {
        let mut out = BezPath::new();
        for (i, &(p, dir, half, w)) in strips.iter().enumerate().take(drawn) {
            let side = Vec2::new(-dir.y, dir.x) * w;
            // Cuts as (from, to) distances along the two edges of this strip.
            let mut cuts: Vec<[f64; 4]> = vec![];
            for (j, &(q, other, other_half, other_w)) in strips.iter().enumerate() {
                let turn = dir.cross(other);
                if i == j || turn.abs() < 0.05 || over(i, j) {
                    continue;
                }
                let meet = (q - p).cross(other) / turn;
                let theirs = (q - p).cross(dir) / turn;
                if meet.abs() > half + w || theirs.abs() > other_half + w {
                    continue;
                }
                let normal = Vec2::new(-other.y, other.x);
                let at = |s: Vec2, reach: f64| ((q - p - s).dot(normal) + reach) / dir.dot(normal);
                let r = other_w + gap;
                let (a, b) = if dir.dot(normal) > 0.0 { (-r, r) } else { (r, -r) };
                cuts.push([at(-side, a), at(side, a), at(-side, b), at(side, b)]);
            }
            cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let mut from = [-half, -half];
            for c in cuts.iter().chain([&[half; 4]]) {
                if c[0] > from[0] || c[1] > from[1] {
                    let corner = |t: f64, s: f64| p + dir * t + side * s;
                    out.extend(polygon(&[corner(from[0], -1.0), corner(c[0], -1.0), corner(c[1], 1.0), corner(from[1], 1.0)]));
                }
                from = [c[2], c[3]];
            }
        }
        same_way(&out)
    }

    fn hairline(&self) -> f64 {
        0.0055 * self.u
    }

    /// A mascle interlaced with two crossing batons.
    fn fret(&self) -> BezPath {
        let w = self.t / 2.0;
        let half = self.bend * (0.4 * self.u / self.bend.y.max(self.bend.x * 0.5));
        let corner = [Vec2::new(0.0, -half.y), Vec2::new(half.x, 0.0), Vec2::new(0.0, half.y), Vec2::new(-half.x, 0.0)];
        let side = |i: usize| corner[(i + 1) % 4] - corner[i % 4];
        let mut strips: Vec<Strip> = [self.bend, self.bend_sinister].map(|d| (self.c, d, self.run(self.c, d), w)).to_vec();
        for (i, v) in corner.iter().enumerate() {
            let along = side(i);
            strips.push((self.c + *v + along * 0.5, along / along.hypot(), along.hypot() / 2.0, w));
        }
        // The first baton passes over the mascle and under the second, which dives under the mascle.
        let mut out = self.weave(&strips, 2, self.hairline(), |i, j| i == 1 && j == 0 || i == 0 && j > 1);
        let grow = |by: f64| {
            let k = 1.0 + by / (half.x * half.y / half.hypot());
            polygon(&corner.map(|v| self.c + v * k))
        };
        let ring = boolean(&grow(w), &grow(-w), BoolOp::Subtract);
        let (p, d, l, _) = strips[0];
        let gap = Vec2::new(-d.y, d.x) * (w + self.hairline());
        let cut = polygon(&[p - d * l - gap, p + d * l - gap, p + d * l + gap, p - d * l + gap]);
        out.extend(boolean(&ring, &cut, BoolOp::Subtract).iter());
        out
    }

    fn fretty(&self) -> BezPath {
        let w = self.t / 2.0;
        let c = self.geom.center;
        // Strands keep to the shorter side so that long flags get the same mesh as shields.
        let pitch = (1.18 * self.u / self.n as f64).max(2.6 * w);
        // Lattice points every `pitch` along the horizontal through the centre.
        let mesh = Vec2::new(0.66, 0.75);
        let reach = self.over.width() / 2.0 + self.over.height() * mesh.x / mesh.y;
        let n = (reach / pitch).ceil().min(60.0) as i32;
        let mut strips = vec![];
        for dir in [mesh, Vec2::new(mesh.x, -mesh.y)] {
            for i in -n..=n {
                strips.push((c + RIGHT * ((i as f64 + 0.5) * pitch), dir, self.run(c, dir) * 1.8, w));
            }
        }
        let family = 2 * n as usize + 1;
        self.weave(&strips, strips.len(), self.hairline(), |i, j| {
            let (a, b, flip) = if i < family { (i, j - family, false) } else { (j, i - family, true) };
            (a + b) % 2 == usize::from(flip)
        })
    }

    fn parted(&self, dirs: [Vec2; 2]) -> BezPath {
        let w = self.t / 2.0;
        let pitch = self.t * 1.9;
        let mut strips = vec![];
        for d in dirs {
            let axis = Vec2::new(-d.y, d.x);
            for i in [-1.0, 0.0, 1.0] {
                strips.push((self.c + axis * (i * pitch), d, self.run(self.c, d), w));
            }
        }
        self.weave(&strips, strips.len(), self.hairline(), |i, j| (i + j) % 2 == usize::from(i < j))
    }

    fn label(&self) -> BezPath {
        let n = self.n.min(20) as f64;
        let y = self.r.y0 + self.shift.y + 0.15 * self.u;
        let top = self.geom.span_at_y((y + self.t).clamp(self.r.y0, self.r.y1)).unwrap_or((self.r.x0, self.r.x1));
        let wide = (0.84 * (top.1 - top.0)).min(1.5 * self.u);
        let (bar, drop) = (self.t, self.t * 2.9);
        let (neck, foot) = ((0.085 * self.u * self.size).min(0.42 * wide / n), (0.13 * self.u * self.size).min(0.6 * wide / n));
        let c = (top.0 + top.1) / 2.0 + self.shift.x;
        let mut v = vec![Point::new(c - wide / 2.0, y), Point::new(c + wide / 2.0, y), Point::new(c + wide / 2.0, y + bar)];
        // Points hang just inside the ends of the bar, from right to left.
        let inner = wide - foot * 1.6;
        for i in (0..self.n.min(20)).rev() {
            let x = if self.n > 1 { c + inner * (i as f64 / (n - 1.0) - 0.5) } else { c };
            let hang = |dx: f64, dy: f64| Point::new(x + dx, y + bar + dy);
            v.extend([hang(neck / 2.0, 0.0), hang(neck * 0.55, drop * 0.35), hang(foot / 2.0, drop), hang(-foot / 2.0, drop), hang(-neck * 0.55, drop * 0.35), hang(-neck / 2.0, 0.0)]);
        }
        v.push(Point::new(c - wide / 2.0, y + bar));
        polygon(&v)
    }

    fn cross_formy(&self) -> BezPath {
        let w = self.t / 2.0;
        let c = self.c;
        let mut p = BezPath::new();
        let ends = [c.y - self.r.y0, self.r.x1 - c.x, (self.r.y1 - c.y).min((c.y - self.r.y0) * 1.25), c.x - self.r.x0];
        for (i, (d, long)) in self.cross_dirs().into_iter().zip(ends).enumerate() {
            let s = Vec2::new(d.y, -d.x);
            let long = long.max(w * 3.0);
            // Flare so that neighbouring arms leave an even, almond-shaped gap.
            let open = (0.31 * self.u * self.size.min(1.6)).max(w * 1.4);
            let at = |along: f64, side: f64| c + d * along + s * side;
            if i == 0 { p.move_to(at(w, w)) } else { p.line_to(at(w, w)) }
            p.curve_to(at(w + 0.42 * long, w), at(long * 0.88, w + 0.32 * open), at(long, open));
            p.line_to(at(long + self.u, open * 1.6));
            p.line_to(at(long + self.u, -open * 1.6));
            p.line_to(at(long, -open));
            p.curve_to(at(long * 0.88, -(w + 0.32 * open)), at(w + 0.42 * long, -w), at(w, -w));
        }
        p.close_path();
        p
    }

    fn pinwheel(&self) -> BezPath {
        let w = self.t;
        self.collect(self.saltire_dirs().into_iter().map(|d| {
            // Each arm lies on the anticlockwise side of its diagonal.
            let s = Vec2::new(d.y, -d.x) * w;
            let end = d * self.run(self.c, d);
            polygon(&[self.c, self.c + end, self.c + end + s, self.c + s])
        }))
    }

    fn corners(&self, line: &Line, triangles: bool) -> BezPath {
        let (w, h) = (self.t.min(0.5 * self.r.width()), self.t.min(0.5 * self.r.height()));
        // A shield has no corners in base.
        let all = [(false, false), (true, false), (true, true), (false, true)];
        self.collect(all.into_iter().take(if self.tapered { 2 } else { 4 }).map(|(right, bottom)| {
            if !triangles {
                return self.corner_box(w, h, right, bottom, line);
            }
            let corner = Point::new(if right { self.r.x1 } else { self.r.x0 }, if bottom { self.r.y1 } else { self.r.y0 });
            self.corner_triangle(corner, w, line)
        }))
    }

    fn corner_triangle(&self, corner: Point, leg: f64, line: &Line) -> BezPath {
        let middle = self.r.center();
        let out = Vec2::new((corner.x - middle.x).signum(), (corner.y - middle.y).signum());
        let (a, b) = (corner - Vec2::new(out.x * leg, 0.0), corner - Vec2::new(0.0, out.y * leg));
        let v = (b - a) * 0.6;
        let mut run = [a - v, b + v];
        if (run[1] - run[0]).cross(corner - a) < 0.0 {
            run.reverse();
        }
        self.beyond(&lines::trace(&[Edge::straight(run[0], run[1], self.trim(line))], false), out * 0.7)
    }

    fn hoist_triangle(&self, line: &Line) -> BezPath {
        let high = (self.geom.center.y - self.r.y0).min(self.r.y1 - self.geom.center.y);
        let long = (1.732 * high).min(0.5 * self.r.width()).max(0.4 * self.r.width());
        let long = (long * self.size).min(self.r.width());
        self.wedge(Point::new(self.r.x0 + long + self.shift.x, self.c.y), LEFT, high, long, line)
    }

    fn lozenge(&self) -> BezPath {
        let k = self.t / self.u;
        let half = Vec2::new(self.r.width() / 2.0 - (1.0 - k) * self.u / 2.0, (self.geom.center.y - self.r.y0) - (1.0 - k) * self.u / 2.0);
        let (x, y) = (half.x.max(0.02 * self.u), half.y.max(0.02 * self.u));
        polygon(&[self.c - Vec2::new(0.0, y), self.c + Vec2::new(x, 0.0), self.c + Vec2::new(0.0, y), self.c - Vec2::new(x, 0.0)])
    }

    fn flowing(&self) -> BezPath {
        // Narrow fields show part of a wave rather than a crumpled one.
        let (w, h) = (self.r.width().max(0.8 * self.u), 0.085 * self.u);
        let (at, t) = self.spread((self.geom.center.y - self.r.y0) * 0.85, self.t);
        self.collect(at.iter().map(|&y| {
            let edge = |dy: f64| {
                (0..=200).map(move |i| {
                    let x = (self.over.x0 - self.r.x0 - self.shift.x + self.over.width() * i as f64 / 200.0) / w;
                    let swing = (std::f64::consts::TAU * x).sin() * (1.1 - 0.25 * x);
                    Point::new(self.r.x0 + self.shift.x + x * w, self.c.y + y + dy - h * swing)
                })
            };
            let mut v: Vec<Point> = edge(-t / 2.0).collect();
            v.extend(edge(t / 2.0).rev());
            polygon(&v)
        }))
    }

    // ---- landscapes ----

    /// Height of the top of a landscape: higher on shields, whose base is a narrow point.
    fn ground(&self) -> f64 {
        self.r.y1 + self.shift.y - self.t - if self.tapered { 0.2 * self.u } else { 0.0 }
    }

    /// Outlines of the hills, back to front.
    fn hills(&self) -> Vec<BezPath> {
        let top = self.ground();
        let (w, u) = (self.r.width(), self.u);
        let hill = |x: f64, y: f64, half: f64, drop: f64| {
            let mut v = self.hill(Point::new(self.c.x + x * w, top + y * u), half * w, (0.3, 0.0), (0.62, 0.55), drop * u);
            v.insert(0, v[0] + Vec2::new(-u, 0.4 * u));
            v.push(v[v.len() - 1] + Vec2::new(u, 0.4 * u));
            self.beyond(&v, DOWN)
        };
        match self.kind.info.id {
            "trimount" => {
                let dome = |x: f64, y: f64| {
                    let half = 0.17 * u;
                    let v = self.hill(Point::new(self.c.x + x * u, top + y * u), half, (0.62, 0.0), (0.98, 0.3), 0.27 * u);
                    self.beyond(&v, DOWN)
                };
                // The side mounts stand in front of the middle one.
                vec![dome(0.0, 0.0), dome(-0.2, 0.09), dome(0.2, 0.09)]
            }
            "hills" => vec![hill(0.2, 0.0, 0.5, 0.2), hill(-0.26, 0.05, 0.55, 0.24), hill(0.1, 0.17, 0.75, 0.16)],
            _ => vec![hill(0.0, 0.0, 0.6, 0.27)],
        }
    }

    /// Peaks of a mountain range: outline and the shaded face of each, back to front.
    fn peaks(&self) -> Vec<(BezPath, BezPath)> {
        // Position, height, and how far the ridge leans, for up to seven peaks.
        const PEAKS: [(f64, f64, f64); 7] =
            [(-0.31, 0.7, 0.05), (0.3, 0.78, -0.06), (0.0, 1.0, 0.04), (-0.52, 0.5, 0.04), (0.53, 0.52, -0.04), (-0.17, 0.56, 0.06), (0.16, 0.5, -0.05)];
        let n = self.n.clamp(1, 7);
        let u = self.u;
        let base = self.ground() + self.t + 0.3 * u;
        let list: Vec<(f64, f64, f64)> = if n == 1 { vec![PEAKS[2]] } else if n == 2 { vec![PEAKS[0], (0.18, 1.0, -0.05)] } else { PEAKS[..n].to_vec() };
        let spread = (self.r.width() / u).clamp(0.6, 1.8);
        let wide = spread.max(1.0).powf(0.7);
        let mut list = list;
        list.sort_by(|a, b| b.1.total_cmp(&a.1));
        list.into_iter()
            .map(|(x, high, lean)| {
                let tip = Point::new(self.c.x + x * u * spread, self.ground() + (1.0 - high) * self.t * 0.9);
                let h = base - tip.y;
                let at = |fx: f64, fy: f64| tip + Vec2::new(fx * h * wide, fy * h);
                // Hand-cut slopes: uneven shoulders rather than ruled lines.
                let outline = [
                    at(0.0, 0.0), at(0.07, 0.1), at(0.1, 0.2), at(0.21, 0.33), at(0.26, 0.45), at(0.42, 0.63), at(0.5, 0.78), at(0.72, 1.0),
                    at(-0.7, 1.0), at(-0.51, 0.76), at(-0.39, 0.64), at(-0.3, 0.46), at(-0.17, 0.32), at(-0.12, 0.19), at(-0.05, 0.1),
                ];
                let ridge = [
                    at(lean, 0.17), at(-0.02, 0.27), at(lean + 0.03, 0.42), at(-0.05, 0.55), at(lean, 0.7), at(-0.08, 1.0),
                ];
                let mut shade: Vec<Point> = outline[..8].to_vec();
                shade.extend(ridge.iter().rev());
                (polygon(&outline), polygon(&shade))
            })
            .collect()
    }

    fn sea(&self) -> BezPath {
        let wave = Line { scale: 0.62, ..Line::from("wavy") };
        self.beyond(&self.wave_line(self.ground(), &wave), DOWN)
    }

    fn wave_line(&self, y: f64, line: &Line) -> Vec<Point> {
        let [a, b] = self.spine(Point::new(self.geom.center.x, y), RIGHT);
        lines::trace(&[Edge::straight(a + RIGHT * self.shift.x, b + RIGHT * self.shift.x, Trim::new(line, self.u))], false)
    }

    /// Bars wavy across the base.
    fn waves(&self, line: &Line) -> BezPath {
        let own = Line { scale: 0.62, ..Line::from("wavy") };
        let line = if lines::is_plain(line) { &own } else { line };
        let pitch = self.t * (1.0 + self.gap);
        let top = self.r.y1 + self.shift.y - pitch * self.n as f64 - if self.tapered { 0.17 * self.u } else { 0.02 * self.u };
        self.collect((0..self.n).map(|i| {
            let upper = self.wave_line(top + pitch * (i as f64 + 0.5), line);
            let mut v = upper.clone();
            v.extend(upper.iter().rev().map(|p| *p + DOWN * self.t));
            polygon(&v)
        }))
    }

    // ---- the kinds ----

    fn shape(&self, line: &Line) -> BezPath {
        let (u, c, r) = (self.u, self.c, self.r);
        let half = self.t / 2.0;
        match self.kind.info.id {
            "pale" | "pallet" | "endorse" => self.bands(DOWN, line),
            "bend" | "bendlet" | "ribbon" => self.bands(self.bend, line),
            "bend_sinister" | "bendlet_sinister" => self.bands(self.bend_sinister, line),
            "bars_gemel" => self.gemels(line),
            "chevron" | "chevronel" => self.chevrons(1.0, line),
            "chevron_inverted" => self.chevrons(-1.0, line),
            "chevron_couched" => self.chevrons_couched(line),
            "cross" | "fillet_cross" | "st_george_cross" => self.crossing(c, self.cross_dirs(), half, End::Through, line),
            "saltire" | "fillet_saltire" => self.crossing(c, self.saltire_dirs(), half, End::Through, line),
            "nordic_cross" => {
                // The two hoist quarters are square, as on the flags of Denmark and Norway.
                let x = r.x0 + (0.5 * r.height()).min(0.42 * r.width());
                self.crossing(Point::new(x + self.shift.x, c.y), self.cross_dirs(), half, End::Through, line)
            }
            "pall" => self.arms(c, &[self.bend_sinister, DOWN, -self.bend], half, End::Through, line),
            "pall_reversed" => self.arms(c, &[UP, self.bend, -self.bend_sinister], half, End::Through, line),
            "pall_couched" => {
                let node = if self.is_flag() { Point::new(r.x0 + (0.5 * r.width()).min(r.height() * 0.72) + self.shift.x, c.y) } else { c };
                self.arms(node, &[RIGHT, -self.bend_sinister, -self.bend], half, End::Through, line)
            }
            "chief" => self.flush(true, line),
            "base" => self.flush(false, line),
            "pile" => self.piles(UP, line),
            "pile_reversed" => self.piles(DOWN, line),
            "pile_dexter" => self.piles(LEFT, line),
            "pile_sinister" => self.piles(RIGHT, line),
            "baton" | "baton_sinister" => {
                let d = if self.kind.info.id == "baton" { self.bend } else { self.bend_sinister };
                self.couped_band(d, 0.36 * u, line)
            }
            "bend_couped" => self.couped_band(self.bend, 0.36 * u, line),
            "fess_couped" => self.couped_band(RIGHT, 0.36 * r.width().min(1.5 * u), line),
            "pale_couped" => self.couped_band(DOWN, 0.36 * u, line),
            "chevron_couped" => {
                let slope = self.bend.y / self.bend.x;
                let v = Vec2::new(0.34 * u, 0.34 * u * slope);
                let tip = c - DOWN * (v.y / 2.0);
                self.band(&[tip + Vec2::new(-v.x, v.y), tip, tip + v], DOWN * (self.t / self.bend.x), line, false)
            }
            "cross_couped" => self.crossing(c, self.cross_dirs(), half, End::Couped(0.35 * u), line),
            "saltire_couped" => self.crossing(c, self.saltire_dirs(), half, End::Couped(0.4 * u), line),
            "shakefork" => self.arms(c, &[self.bend_sinister, DOWN, -self.bend], half, End::Pointed(0.45 * u), line),
            "cross_pointed" => self.arms(c, &self.cross_dirs(), half, End::Pointed(0.47 * u), line),
            "cross_formy" => self.cross_formy(),
            "cross_nowy" => self.with_hub(Circle::new(c, self.t * 1.08).to_path(0.05), line),
            "cross_quadrate" => self.with_hub(Rect::from_center_size(c, (self.t * 1.8, self.t * 1.8)).to_path(0.1), line),
            "cross_quarter_pierced" => {
                let hole = Rect::from_center_size(c, (self.t, self.t)).to_path(0.1);
                boolean(&self.arms(c, &self.cross_dirs(), half, End::Through, line), &hole, BoolOp::Subtract)
            }
            "cross_parted" => self.parted([RIGHT, DOWN]),
            "saltire_parted" => self.parted([self.bend, self.bend_sinister]),
            "chevron_throughout" => {
                let foot = r.y0 + r.height() * if self.tapered { 0.8 } else { 1.0 } + self.shift.y;
                let top = r.y0 + self.shift.y;
                let k = (foot - top) / (r.width() / 2.0);
                let high = self.t * (1.0 + k * k).sqrt();
                let tip = Point::new(c.x, top + high / 2.0);
                let w = self.over.width() + self.shift.x.abs();
                self.band(&[tip + Vec2::new(-w, w * k), tip, tip + Vec2::new(w, w * k)], DOWN * high, line, false)
            }
            "chief_triangular" => {
                let long = self.t;
                self.wedge(Point::new(c.x, r.y0 + long + self.shift.y), UP, r.width() / 2.0, long, line)
            }
            "chief_enarched" => {
                let run = self.hill(Point::new(c.x, r.y0 + self.t + self.shift.y), 0.62 * r.width(), (0.4, 0.0), (0.78, 0.45), 0.22 * u);
                self.curved(run, true, line)
            }
            "base_arched" => {
                let run = self.hill(Point::new(c.x, self.ground()), 0.62 * r.width(), (0.4, 0.0), (0.78, 0.45), self.t * 0.8);
                self.curved(run, false, line)
            }
            "point" => {
                let half = (if self.tapered { 0.46 } else { 0.5 } * u * self.size.sqrt()).min(0.5 * r.width());
                let drop = self.t + if self.tapered { 0.1 * u } else { 0.0 };
                let tip = Point::new(c.x, r.y1 - drop + self.shift.y);
                let run = self.hill(tip, half * 1.6, (0.07, 0.6), (0.42, 1.1), drop * 1.25);
                self.curved(run, false, line)
            }
            "chief_pale" => {
                let y = r.y0 + self.t + self.shift.y;
                let far = self.over.width();
                let (l, rt) = (c.x - half, c.x + half);
                let up = r.y0 - 0.4 * u;
                let bottom = self.over.y1 + 0.2 * u;
                let pts = [
                    Point::new(c.x - far, up), Point::new(c.x + far, up), Point::new(c.x + far, y), Point::new(rt, y),
                    Point::new(rt, bottom), Point::new(l, bottom), Point::new(l, y), Point::new(c.x - far, y),
                ];
                self.figure(&pts, line, |i| matches!(i, 2 | 3 | 5 | 6))
            }
            "bordure" => {
                let field = self.over.to_path(0.1);
                boolean(&field, &self.opening(self.t, line), BoolOp::Subtract)
            }
            "orle" => self.orle(0.09 * u * self.gap, self.t, line),
            "tressure" => self.tressures(0.085 * u * self.gap.clamp(0.4, 1.6), line),
            "tressure_flory" => self.tressure_flory(),
            "canton" | "canton_sinister" => {
                let (w, h) = self.canton_size();
                self.corner_box(w, h, self.kind.info.id == "canton_sinister", false, line)
            }
            "quarter" => self.corner_box(0.5 * r.width() * self.size, (self.geom.center.y - r.y0) * self.size, false, false, line),
            "gyron" | "gyron_sinister" => {
                let way = if self.kind.info.id == "gyron" { 1.0 } else { -1.0 };
                let x = if way > 0.0 { r.x0 } else { r.x1 };
                let reach = Vec2::new((self.geom.center.x - x) * self.size, (self.geom.center.y - r.y0) * self.size);
                let tip = Point::new(x, self.geom.center.y) + Vec2::new(reach.x, 0.0);
                let out = Vec2::new(-way * u, 0.0);
                let slope = Vec2::new(-way * u, -u * reach.y / reach.x.abs().max(1e-6));
                let mut pts = vec![tip + (Vec2::new(-reach.x, -reach.y)) + slope, tip, Point::new(x, tip.y) + out];
                if way < 0.0 {
                    pts.reverse();
                }
                self.figure(&pts, line, |i| i < 2)
            }
            "flaunches" | "flasques" => self.flanks(line),
            "gussets" => self.gussets(line),
            "escutcheon" => {
                let k = self.t / r.width().min(r.height()) * if self.is_flag() { 1.15 } else { 1.0 };
                let place = Affine::translate(c.to_vec2()) * Affine::scale(k) * Affine::translate(-self.geom.center.to_vec2());
                self.closed(&(place * self.geom.path.clone()), line)
            }
            "fret" => self.fret(),
            "fretty" => self.fretty(),
            "label" => self.label(),
            "st_patrick_saltire" => self.pinwheel(),
            "hoist_triangle" => self.hoist_triangle(line),
            "hoist_band" => self.side_band(true, line),
            "fly_band" => self.side_band(false, line),
            "canadian_pale" => {
                let w = (0.5 * r.width() * self.size).min(self.size * r.height().max(0.5 * r.width()));
                self.band(&self.spine(c, DOWN), LEFT * w, line, true)
            }
            "corner_triangle" => self.corner_triangle(Point::new(r.x0, r.y0) + self.shift, self.t, line),
            "corner_triangles" => self.corners(line, true),
            "corner_cantons" => self.corners(line, false),
            "sun_disc" => self.closed(&Circle::new(c, half).to_path(0.05), line),
            "half_disc" => {
                // On a shield it fills the point.
                let y = r.y1 + self.shift.y - if self.tapered { 0.12 * u } else { 0.0 };
                let disc = self.closed(&Circle::new((c.x, y), half * 1.1).to_path(0.05), line);
                let horizon = Rect::new(self.over.x0 - u, y - self.far, self.over.x1 + u, y).to_path(0.1);
                if self.shift.y < 0.0 { boolean(&disc, &horizon, BoolOp::Intersect) } else { disc }
            }
            "ring" => {
                let outer = Circle::new(c, 0.33 * u).to_path(0.05);
                boolean(&outer, &Circle::new(c, (0.33 * u - self.t).max(0.02 * u)).to_path(0.05), BoolOp::Subtract)
            }
            "central_lozenge" => self.closed(&self.lozenge(), line),
            "wave_band" => self.flowing(),
            "mount" | "trimount" | "hills" => self.collect(self.hills().into_iter()),
            "mountains" => self.collect(self.peaks().into_iter().map(|p| p.0)),
            "water" => self.sea(),
            "waves" => self.waves(line),
            // Fess, bar, barrulet.
            _ => self.bands(RIGHT, line),
        }
    }

    /// A single band that stops short of the edges.
    fn couped_band(&self, dir: Vec2, half: f64, line: &Line) -> BezPath {
        let axis = Vec2::new(-dir.y, dir.x);
        self.band(&[self.c - dir * half, self.c + dir * half], axis * self.t, line, dir.x == 0.0)
    }

    /// A cross with a figure on its centre.
    fn with_hub(&self, hub: BezPath, line: &Line) -> BezPath {
        let mut out = self.crossing(self.c, self.cross_dirs(), self.t / 2.0, End::Through, line);
        out.extend(self.closed(&hub, line).iter());
        same_way(&out)
    }

    // ---- interior drawing ----

    /// Tone-on-tone modelling for landscapes.
    fn details(&self, ctx: &mut Ctx, fill: &Fill, body: &BezPath) -> String {
        if !matches!(self.kind.info.id, "trimount" | "hills" | "mountains" | "water" | "mount") {
            return String::new();
        }
        let base = style::tone(ctx, fill.main_ink());
        let deep = deepen(base);
        let light = base.lighten(0.3);
        let (ink, w) = ctx.line();
        let line = w.max(0.0035 * self.u);
        let mut out = String::new();
        let mut stroke = |p: &BezPath, c: Rgb, width: f64, opacity: f64| {
            out.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-opacity=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
                d(p), c.css(), num(width), num(opacity)
            ));
        };
        let clip = ctx.clip(body);
        match self.kind.info.id {
            "mountains" => {
                let mut out = String::new();
                let paint = ctx.paint(fill, self.u);
                for (peak, shade) in self.peaks() {
                    out.push_str(&path_stroked(&peak, &paint, if w > 0.0 { ink } else { deep }, line));
                    out.push_str(&format!("<path d=\"{}\" fill=\"{}\" fill-opacity=\"0.38\"/>", d(&shade), deep.css()));
                }
                return format!("<g clip-path=\"url(#{clip})\">{out}</g>");
            }
            "water" => {
                let wave = Line { scale: 0.62, ..Line::from("wavy") };
                let depth = (self.r.y1 - self.ground()) / (self.n as f64 + 0.4);
                for i in 1..=self.n {
                    let y = self.ground() + depth * i as f64;
                    stroke(&open(&self.wave_line(y, &wave)), deep, 0.009 * self.u, 0.55);
                    stroke(&open(&self.wave_line(y + 0.009 * self.u, &wave)), light, 0.007 * self.u, 0.6);
                }
            }
            _ => {
                let hills = self.hills();
                for (i, h) in hills.iter().enumerate() {
                    if i > 0 {
                        let hidden = overlap(h, &hills[..i]);
                        stroke(&hidden, if w > 0.0 { ink } else { deep }, line, 1.0);
                    }
                }
                // Contours that sink away inside each hill.
                for (i, h) in hills.iter().enumerate() {
                    let mut seen = h.clone();
                    for front in &hills[i + 1..] {
                        seen = boolean(&seen, front, BoolOp::Subtract);
                    }
                    for k in 1..=3 {
                        let by = 0.022 * self.u * k as f64;
                        let lower = Affine::translate((0.0, by * 1.2)) * h.clone();
                        stroke(&outline_within(&lower, &seen), if k == 1 { light } else { deep }, 0.0045 * self.u, 0.5 / k as f64);
                    }
                }
            }
        }
        format!("<g clip-path=\"url(#{clip})\">{out}</g>")
    }
}

/// Half a fleur-de-lis standing on y = 0, one unit high (y up), and the foot on its other side.
const FLEUR: &str = "M-.15 0C-.17 .16 -.3 .36 -.5 .34C-.62 .33 -.66 .22 -.56 .1C-.86 .12 -1 .3 -1 .46C-1 .64 -.84 .74 -.66 .7C-.44 .66 -.3 .48 -.2 .36C-.36 .52 -.4 .64 -.3 .78C-.22 .88 -.08 .92 0 1C.08 .92 .22 .88 .3 .78C.4 .64 .36 .52 .2 .36C.3 .48 .44 .66 .66 .7C.84 .74 1 .64 1 .46C1 .3 .86 .12 .56 .1C.66 .22 .62 .33 .5 .34C.3 .36 .17 .16 .15 0Z";
const FLEUR_FOOT: &str = "M-.15 0C-.17 .1 -.3 .2 -.52 .24C-.36 .34 -.16 .32 -.08 .3C-.1 .42 -.06 .5 0 .58C.06 .5 .1 .42 .08 .3C.16 .32 .36 .34 .52 .24C.3 .2 .17 .1 .15 0Z";

/// A darker relative of a colour, for lines and shade drawn on it.
fn deepen(c: Rgb) -> Rgb {
    let (h, s, l) = c.to_hsl();
    Rgb::from_hsl(h, (s * 1.05).min(1.0), l * 0.5)
}

fn open(points: &[Point]) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in points.iter().enumerate() {
        if i == 0 { p.move_to(*q) } else { p.line_to(*q) }
    }
    p
}

fn overlap(h: &BezPath, behind: &[BezPath]) -> BezPath {
    let mut all = BezPath::new();
    behind.iter().for_each(|b| all.extend(b.iter()));
    outline_within(h, &all)
}

/// The parts of a polygon's outline that lie inside an area.
fn outline_within(p: &BezPath, area: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    for poly in flatten(p, 0.3) {
        let mut drawing = false;
        for i in 0..=poly.len() {
            let q = poly[i % poly.len()];
            let inside = area.winding(q) != 0;
            match (drawing, inside) {
                (false, true) => out.move_to(q),
                (true, true) => out.line_to(q),
                _ => {}
            }
            drawing = inside;
        }
    }
    out
}

/// Whether a polygon turns clockwise on screen (y down).
fn clockwise(p: &[Point]) -> bool {
    (0..p.len()).map(|i| p[i].to_vec2().cross(p[(i + 1) % p.len()].to_vec2())).sum::<f64>() > 0.0
}

/// Merges overlapping pieces whichever way each of them turns.
fn same_way(p: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    for mut q in flatten(p, 0.1) {
        if !clockwise(&q) {
            q.reverse();
        }
        out.extend(polygon(&q));
    }
    boolean(&out, &BezPath::new(), BoolOp::Union)
}

/// Point and direction at a distance along a run of points.
fn along(run: &[Point], mut s: f64) -> (Point, Vec2) {
    for w in run.windows(2) {
        let l = w[0].distance(w[1]);
        if s <= l && l > 0.0 {
            return (w[0] + (w[1] - w[0]) * (s / l), (w[1] - w[0]) / l);
        }
        s -= l;
    }
    (run[run.len() - 1], RIGHT)
}

/// Whether an upright-centred outline is much narrower near its foot (round seals are not).
fn narrow_foot(geom: &Geom) -> bool {
    let at = |f: f64| geom.span_at_y(geom.rect.y0 + f * geom.rect.height()).map_or(0.0, |(a, b)| b - a);
    at(0.92) < 0.55 * geom.rect.width() && at(0.08) > 0.8 * geom.rect.width()
}

/// How far the middle of the top edge lies, on average, below the highest tip of the field;
/// nothing for ordinary straight or curved tops.
fn sunken_top(geom: &Geom) -> f64 {
    let r = geom.rect;
    let tops: Vec<f64> = (0..=20)
        .filter_map(|i| geom.span_at_x(r.x0 + r.width() * (0.25 + 0.025 * i as f64)))
        .map(|(top, _)| top - r.y0)
        .collect();
    let mean = tops.iter().sum::<f64>() / tops.len().max(1) as f64;
    if mean > 0.06 * geom.unit { mean } else { 0.0 }
}

/// Whether the outline is a simple shape edged with many small teeth.
fn toothed(geom: &Geom) -> bool {
    let polys = flatten(&geom.path, 0.1);
    let corners: usize = polys.iter().filter(|p| p.len() > 2).map(|p| lines::split_at_corners(p).len()).sum();
    corners > 20 && polygon(&hull(polys.concat())).area().abs() < 1.3 * geom.path.area().abs()
}

/// The field without everything closer than `by` to its edge; round where notches cut in.
fn worn(path: &BezPath, by: f64) -> BezPath {
    let rim = kurbo::stroke(path.clone(), &kurbo::Stroke::new(2.0 * by), &Default::default(), 0.2);
    boolean(path, &rim, BoolOp::Subtract)
}

/// Whether mitred insets waste much of the field on long spikes.
fn notched(geom: &Geom) -> bool {
    let by = 0.1 * geom.unit;
    let lost = worn(&geom.path, by).area().abs() - inset(&geom.path, by).area().abs();
    lost > 0.029 * geom.path.area().abs()
}

/// Convex hull (Andrew's monotone chain).
fn hull(mut pts: Vec<Point>) -> Vec<Point> {
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = &Point>| {
        let mut chain: Vec<Point> = Vec::new();
        for &p in points {
            while let [.., a, b] = chain[..] {
                if (b - a).cross(p - b) > 1e-9 {
                    break;
                }
                chain.pop();
            }
            chain.push(p);
        }
        chain.pop();
        chain
    };
    let mut out = half(&mut pts.iter());
    out.extend(half(&mut pts.iter().rev()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Coat, Document, Layer, LayerKind, Shape, Stroke};
    use crate::render::{render, RenderOptions};

    fn field(kind: &str, ratio: f64) -> Geom {
        crate::shapes::geom(&Shape { kind: kind.into(), ratio, ..Default::default() })
    }

    fn ordinary(kind: &str) -> Ordinary {
        Ordinary { kind: kind.into(), ..Default::default() }
    }

    /// Outline cut to the field, as the renderer shows it.
    fn visible(o: &Ordinary, g: &Geom) -> BezPath {
        boolean(&outline(o, g), &g.path, BoolOp::Intersect)
    }

    #[test]
    fn every_ordinary_covers_part_of_every_field() {
        let sliver = Geom::new(crate::geom::poly(&[(0.0, 0.0), (300.0, 40.0), (280.0, 900.0), (20.0, 800.0)]), None);
        for g in [field("heater", 1.0), field("flag", 2.0), field("flag", 0.6), sliver] {
            for info in ALL {
                let share = visible(&ordinary(info.id), &g).area().abs() / g.path.area().abs();
                assert!((0.004..0.9).contains(&share), "{} covers {share}", info.id);
            }
        }
    }

    #[test]
    fn symmetrical_kinds_are_symmetrical() {
        let g = field("flag", 1.5);
        let mirror = Affine::new([-1.0, 0.0, 0.0, 1.0, 1500.0, 0.0]);
        for kind in ["fess", "chevron", "cross", "saltire", "pall", "chief", "bordure", "orle", "label", "flaunches", "cross_formy", "tressure_flory"] {
            for line in ["plain", "engrailed", "bretessed"] {
                let a = visible(&Ordinary { line: line.into(), ..ordinary(kind) }, &g);
                let diff = boolean(&a, &(mirror * a.clone()), BoolOp::Xor);
                assert!(diff.area().abs() < 60.0, "{kind} {line}: {}", diff.area());
            }
        }
    }

    #[test]
    fn repeats_do_not_touch() {
        let g = field("flag", 1.5);
        for kind in ["fess", "bar", "barrulet", "pallet", "bendlet", "chevronel", "pile"] {
            for count in [2, 3, 5] {
                let shape = visible(&Ordinary { count, ..ordinary(kind) }, &g);
                assert_eq!(flatten(&shape, 0.1).len(), count as usize, "{count} {kind}");
            }
        }
    }

    #[test]
    fn cotises_and_voiding() {
        let g = field("flag", 1.5);
        let pieces = |o: &Ordinary| flatten(&outline(o, &g), 0.1).len();
        assert_eq!(pieces(&Ordinary { cotises: 1, ..ordinary("fess") }), 3);
        assert_eq!(pieces(&Ordinary { cotises: 2, ..ordinary("pale") }), 5);
        assert_eq!(pieces(&Ordinary { cotises: 1, ..ordinary("cross") }), 5);
        assert_eq!(pieces(&Ordinary { voided: true, ..ordinary("bend") }), 2);
        assert_eq!(pieces(&Ordinary { voided: true, ..ordinary("saltire") }), 4);
    }

    #[test]
    fn edge_is_added_outside() {
        let g = field("flag", 1.5);
        let plain = ordinary("fess");
        let edged = Ordinary { edge: Stroke { width: 0.02, ..Default::default() }, ..plain.clone() };
        let height = |o| visible(o, &g).bounding_box().height();
        assert!((height(&edged) - height(&plain) - 40.0).abs() < 0.1);
    }

    #[test]
    fn union_jack_proportions() {
        // On a 60 by 30 flag the red cross is 6 wide and the red saltire 2.
        let g = field("flag", 2.0);
        let cross = visible(&ordinary("st_george_cross"), &g);
        assert!(cross.winding(Point::new(300.0, 599.0)) != 0 && cross.winding(Point::new(300.0, 601.0)) == 0);
        let red = visible(&ordinary("st_patrick_saltire"), &g);
        let n = Vec2::new(1.0, -2.0) / 5f64.sqrt();
        let hoist = Point::new(400.0, 200.0);
        assert!(red.winding(hoist - n * 60.0) != 0 && red.winding(hoist + n * 5.0) == 0 && red.winding(hoist - n * 70.0) == 0);
        let fly = Point::new(1600.0, 200.0);
        let n = Vec2::new(-1.0, -2.0) / 5f64.sqrt();
        assert!(red.winding(fly + n * 60.0) != 0 && red.winding(fly - n * 5.0) == 0);
    }

    #[test]
    fn extreme_numbers_are_harmless() {
        let n = [0.0, -4.0, 1e9, f64::NAN, f64::INFINITY];
        let mut d = Document::new("x", "heater", Coat::divided("per_pale", vec!["or".into(), "azure".into()]));
        for (i, info) in ALL.iter().enumerate() {
            for (j, &x) in n.iter().enumerate() {
                let line = Line { kind: lines::ALL[(i + j) % lines::ALL.len()].id.into(), scale: x, depth: n[(j + 1) % 5] };
                let o = Ordinary {
                    line,
                    size: x,
                    offset: (n[(j + 2) % 5], x),
                    count: [0, 4, if i % 4 == 0 { u32::MAX } else { 2 }, 3, 50][j],
                    gap: x,
                    edge: Stroke { width: x, ..Default::default() },
                    cotises: [0, 0, u32::MAX, 2, 3][j],
                    voided: j % 2 == 0,
                    counterchanged: j == 3,
                    ..ordinary(info.id)
                };
                d.coat.layers = vec![Layer::new(LayerKind::Ordinary(o))];
                let svg = render(&d, &RenderOptions { draft: true, ..Default::default() }).svg;
                assert!(!svg.contains("NaN") && !svg.contains("inf"), "{} {x}", info.id);
            }
        }
    }
}
