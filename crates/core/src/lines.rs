//! Lines of partition: decorated edges for divisions and ordinaries.
//!
//! Every ornament is one drawn repeat (see [`PROFILES`]) that gets fitted a whole number of times
//! between two corners, along straight or curved edges.

use crate::model::Line;
use crate::svg::parse_d;
use crate::util::Info;
use kurbo::{Affine, PathEl, Point, Vec2};

/// How an ornament behaves on the two long edges of a band such as a fess.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sides {
    /// Both edges, mirrored: teeth point outwards all round.
    Both,
    /// Upper edge only (embattled and its relatives).
    Upper,
    /// Both edges run parallel (wavy, dancetty…).
    Parallel,
}

/// How a drawn repeat is fitted to an edge.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fit {
    Repeat,
    /// A single ornament in the middle of the edge.
    Once,
    /// One ornament as long as the edge.
    Stretch,
}

struct Profile {
    info: Info,
    /// Width of one repeat as a fraction of the field unit.
    period: f64,
    /// Height as a fraction of the field unit.
    depth: f64,
    /// Height (0..1) that lies on the geometric line.
    mid: f64,
    sides: Sides,
    fit: Fit,
    /// One repeat in a unit box; x along the edge, y = height of the teeth.
    art: &'static str,
}

const fn profile(id: &'static str, name: &'static str, group: &'static str, size: (f64, f64), sides: Sides, art: &'static str) -> Profile {
    Profile { info: Info::new(id, name, group), period: size.0, depth: size.1, mid: 0.5, sides, fit: Fit::Repeat, art }
}

impl Profile {
    const fn mid(mut self, mid: f64) -> Profile {
        self.mid = mid;
        self
    }

    const fn fit(mut self, fit: Fit) -> Profile {
        self.fit = fit;
        self
    }
}

const BATTLEMENT: &str = "M0 0L.25 0L.25 1L.75 1L.75 0L1 0";
const FLEURS: &str = "M0 .5L.225 .5C.222 .58 .201 .68 .167 .67C.148 .665 .141 .61 .158 .55C.108 .56 .085 .65 .085 .73C.085 .82 .111 .87 .141 .85C.177 .83 .201 .74 .217 .68C.191 .76 .184 .82 .201 .89C.214 .94 .237 .96 .25 1C.263 .96 .286 .94 .299 .89C.316 .82 .309 .76 .283 .68C.299 .74 .323 .83 .359 .85C.389 .87 .415 .82 .415 .73C.415 .65 .392 .56 .342 .55C.359 .61 .352 .665 .333 .67C.299 .68 .278 .58 .275 .5L.725 .5C.722 .42 .701 .32 .667 .33C.648 .335 .641 .39 .658 .45C.608 .44 .585 .35 .585 .27C.585 .18 .611 .13 .641 .15C.677 .17 .701 .26 .717 .32C.691 .24 .684 .18 .701 .11C.714 .06 .737 .04 .75 0C.763 .04 .786 .06 .799 .11C.816 .18 .809 .24 .783 .32C.799 .26 .823 .17 .859 .15C.889 .13 .915 .18 .915 .27C.915 .35 .892 .44 .842 .45C.859 .39 .852 .335 .833 .33C.799 .32 .778 .42 .775 .5L1 .5";
const MAPLE_LEAVES: &str = "M0 .5L.24 .5L.245 .607L.232 .619L.133 .6L.146 .64L.144 .649L.035 .744L.06 .756L.063 .766L.042 .837L.105 .823L.113 .827L.125 .858L.174 .802L.187 .809L.163 .939L.201 .916L.212 .919L.25 1L.288 .919L.299 .916L.337 .939L.313 .809L.326 .802L.375 .858L.387 .827L.395 .823L.458 .837L.437 .766L.44 .756L.465 .744L.356 .649L.354 .64L.367 .6L.268 .619L.255 .607L.26 .5L.74 .5L.745 .393L.732 .381L.633 .4L.646 .36L.644 .351L.535 .256L.56 .244L.563 .234L.542 .163L.605 .177L.613 .173L.625 .142L.674 .198L.687 .191L.663 .061L.701 .084L.712 .081L.75 0L.788 .081L.799 .084L.837 .061L.813 .191L.826 .198L.875 .142L.887 .173L.895 .177L.958 .163L.937 .234L.94 .244L.965 .256L.856 .351L.854 .36L.867 .4L.768 .381L.755 .393L.76 .5L1 .5";

const PROFILES: &[Profile] = &[
    profile("plain", "Plain", "Simple", (1.0, 0.0), Sides::Both, "M0 0L1 0"),
    profile("wavy", "Wavy", "Curved", (0.21, 0.058), Sides::Parallel, "M0 0C.182 0 .318 1 .5 1C.682 1 .818 0 1 0"),
    profile("wavy_crested", "Wavy crested", "Curved", (0.25, 0.11), Sides::Upper,
        "M0 0C.2 0 .34 .36 .46 .66C.56 .92 .74 1.04 .88 .93C.97 .86 1 .7 .93 .58C.93 .72 .86 .79 .78 .76C.67 .72 .63 .56 .68 .38C.74 .16 .86 0 1 0").mid(0.4),
    profile("engrailed", "Engrailed", "Curved", (0.14, 0.045), Sides::Both, "M0 1C.1 .35 .3 0 .5 0C.7 0 .9 .35 1 1"),
    profile("invected", "Invected", "Curved", (0.14, 0.045), Sides::Both, "M0 0C.1 .65 .3 1 .5 1C.7 1 .9 .65 1 0"),
    profile("nebuly", "Nebuly", "Curved", (0.18, 0.115), Sides::Both,
        "M0 0C.2 0 .37 .08 .37 .26C.37 .46 .13 .54 .13 .74C.13 .92 .3 1 .5 1C.7 1 .87 .92 .87 .74C.87 .54 .63 .46 .63 .26C.63 .08 .8 0 1 0"),
    profile("rayonny", "Rayonny", "Curved", (0.14, 0.15), Sides::Both,
        "M0 0C.243 .167 .327 .333 .25 .5C.173 .667 .257 .833 .5 1C.423 .833 .507 .667 .75 .5C.993 .333 1.077 .167 1 0"),
    profile("thorny", "Thorny", "Curved", (0.12, 0.085), Sides::Both, "M0 0C.22 0 .46 .02 .5 .14C.58 .36 .78 .74 .98 1C.8 .6 .74 .22 .84 .06C.88 0 .94 0 1 0"),
    profile("indented", "Indented", "Angular", (0.09, 0.07), Sides::Both, "M0 0L.5 1L1 0"),
    profile("dancetty", "Dancetty", "Angular", (1.0 / 3.0, 0.17), Sides::Parallel, "M0 0L.5 1L1 0"),
    profile("raguly", "Raguly", "Angular", (0.17, 0.075), Sides::Both, "M0 0L.14 0L.34 1L.8 1L.6 0L1 0"),
    profile("dovetailed", "Dovetailed", "Angular", (0.16, 0.07), Sides::Both, "M0 0L.33 0L.19 1L.81 1L.67 0L1 0"),
    profile("potenty", "Potenty", "Angular", (0.15, 0.1), Sides::Both,
        "M0 0L.375 0L.375 .5L.125 .5L.125 1L.875 1L.875 .5L.625 .5L.625 0L1 0"),
    profile("urdy", "Urdy", "Angular", (0.12, 0.12), Sides::Both, "M0 0L.25 .28L.25 .72L.5 1L.75 .72L.75 .28L1 0"),
    profile("meander", "Meander (Greek key)", "Angular", (0.16, 0.115), Sides::Both,
        "M0 0L.16 0L.16 1L.88 1L.88 .32L.5 .32L.5 .55L.68 .55L.68 .78L.36 .78L.36 0L1 0").mid(0.3),
    profile("embattled", "Embattled", "Embattled", (0.17, 0.075), Sides::Upper, BATTLEMENT),
    profile("counter_embattled", "Counter-embattled", "Embattled", (0.17, 0.075), Sides::Parallel, BATTLEMENT),
    profile("bretessed", "Bretessed", "Embattled", (0.17, 0.075), Sides::Both, BATTLEMENT),
    profile("embattled_grady", "Embattled grady", "Embattled", (0.22, 0.11), Sides::Upper,
        "M0 0L.12 0L.12 .5L.3 .5L.3 1L.7 1L.7 .5L.88 .5L.88 0L1 0"),
    profile("embattled_arrondi", "Embattled arrondi", "Embattled", (0.16, 0.09), Sides::Upper,
        "M0 0L.24 0L.24 .54C.24 .82 .36 1 .5 1C.64 1 .76 .82 .76 .54L.76 0L1 0"),
    profile("embattled_ghibelline", "Embattled ghibelline", "Embattled", (0.19, 0.115), Sides::Upper,
        "M0 0L.22 0L.22 1C.35 .95 .45 .8 .5 .6C.55 .8 .65 .95 .78 1L.78 0L1 0"),
    profile("stepped", "Stepped", "Embattled", (0.34, 0.15), Sides::Both,
        "M0 0L.1 0L.1 .333L.2 .333L.2 .667L.33 .667L.33 1L.67 1L.67 .667L.8 .667L.8 .333L.9 .333L.9 0L1 0"),
    profile("escartelly", "Escartelly", "Single", (0.2, 0.1), Sides::Both, "M0 0L0 1L1 1L1 0").mid(0.0).fit(Fit::Once),
    profile("nowy", "Nowy", "Single", (0.27, 0.135), Sides::Both, "M0 0C0 .552 .224 1 .5 1C.776 1 1 .552 1 0").mid(0.0).fit(Fit::Once),
    profile("angled", "Angled", "Single", (0.1, 0.13), Sides::Parallel, "M0 1L.5 1L.5 0L1 0").fit(Fit::Once),
    profile("bevilled", "Bevilled", "Single", (0.17, 0.13), Sides::Parallel, "M0 1L1 1L0 0L1 0").fit(Fit::Once),
    profile("arched", "Arched", "Single", (1.2, 0.15), Sides::Parallel, "M0 0C.3 1.333 .7 1.333 1 0").mid(0.6).fit(Fit::Stretch),
    profile("double_arched", "Double arched", "Single", (1.2, 0.11), Sides::Parallel,
        "M0 0C.12 1.333 .38 1.333 .5 0C.62 1.333 .88 1.333 1 0").fit(Fit::Stretch),
    profile("trefly", "Trefly", "Foliate", (0.15, 0.125), Sides::Both,
        "M0 0L.464 0C.464 .1 .452 .2 .42 .27C.332 .14 .18 .2 .156 .46C.14 .7 .26 .8 .348 .7C.324 .88 .396 1 .5 1C.604 1 .676 .88 .652 .7C.74 .8 .86 .7 .844 .46C.82 .2 .668 .14 .58 .27C.548 .2 .536 .1 .536 0L1 0").mid(0.1),
    profile("flory_counter_flory", "Flory counter-flory", "Foliate", (0.32, 0.25), Sides::Both, FLEURS),
    profile("dancetty_floretty", "Dancetty floretty", "Foliate", (0.36, 0.27), Sides::Parallel,
        "M0 0L.455 .52C.471 .562 .449 .666 .415 .655C.395 .65 .388 .593 .405 .53C.354 .541 .33 .634 .33 .718C.33 .811 .357 .863 .388 .842C.425 .822 .449 .728 .466 .666C.439 .749 .432 .811 .449 .884C.463 .936 .486 .957 .5 1C.514 .957 .537 .936 .551 .884C.568 .811 .561 .749 .534 .666C.551 .728 .575 .822 .612 .842C.643 .863 .67 .811 .67 .718C.67 .634 .646 .541 .595 .53C.612 .593 .605 .65 .585 .655C.551 .666 .529 .562 .545 .52L1 0"),
    profile("fir_twig", "Fir twig", "Foliate", (0.15, 0.17), Sides::Both,
        "M0 0L.455 0L.455 .12C.305 .18 .155 .24 .08 .32C.193 .34 .324 .31 .455 .25L.455 .34C.315 .4 .175 .46 .105 .54C.21 .56 .333 .53 .455 .47L.455 .56C.351 .62 .247 .68 .195 .76C.273 .78 .364 .75 .455 .69C.455 .82 .475 .92 .5 1C.525 .92 .545 .82 .545 .69C.636 .75 .727 .78 .805 .76C.753 .68 .649 .62 .545 .56L.545 .47C.667 .53 .79 .56 .895 .54C.825 .46 .685 .4 .545 .34L.545 .25C.676 .31 .807 .34 .92 .32C.845 .24 .695 .18 .545 .12L.545 0L1 0").mid(0.2),
    profile("fir_tree", "Fir tree (sapinage)", "Foliate", (0.15, 0.17), Sides::Both,
        "M0 0L.43 0L.43 .12L.04 .12C.15 .2 .25 .3 .32 .42L.16 .42C.25 .5 .33 .6 .38 .7L.28 .7C.37 .78 .45 .88 .5 1C.55 .88 .63 .78 .72 .7L.62 .7C.67 .6 .75 .5 .84 .42L.68 .42C.75 .3 .85 .2 .96 .12L.57 .12L.57 0L1 0").mid(0.3),
    profile("erable", "Érablé (maple)", "Foliate", (0.34, 0.31), Sides::Both, MAPLE_LEAVES),
];

const fn infos<const N: usize>() -> [Info; N] {
    let mut out = [Info::new("", "", ""); N];
    let mut i = 0;
    while i < N {
        out[i] = PROFILES[i].info;
        i += 1;
    }
    out
}

pub const ALL: &[Info] = &infos::<{ PROFILES.len() }>();

fn lookup(kind: &str) -> &'static Profile {
    PROFILES.iter().find(|p| p.info.id == kind).unwrap_or(&PROFILES[0])
}

/// Which edges of a band carry this line.
pub fn sides(kind: &str) -> Sides {
    lookup(kind).sides
}

/// True for lines that make one ornament per edge (nowy, angled, arched…).
pub fn is_single(kind: &str) -> bool {
    lookup(kind).fit != Fit::Repeat
}

/// True for lines that have one ornament in the middle of an edge (nowy, escartelly…).
pub fn is_in_the_middle(kind: &str) -> bool {
    lookup(kind).fit == Fit::Once
}

/// Whether [`Line::scale`] has an effect. A line that is one arch from end to end is as wide as the edge.
pub fn has_width(kind: &str) -> bool {
    lookup(kind).fit != Fit::Stretch
}

/// True when the line has no ornament (including unknown kinds and a depth of zero).
pub fn is_plain(line: &Line) -> bool {
    lookup(&line.kind).info.id == "plain" || finite_or(line.depth, 1.0) <= 0.0
}

/// How far the line reaches to the left and to the right of the geometric edge, in user units.
pub fn reach(line: &Line, unit: f64) -> (f64, f64) {
    Trim::new(line, unit).map_or((0.0, 0.0), |t| {
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for &(_, h) in &t.art {
            lo = lo.min(h);
            hi = hi.max(h);
        }
        (hi, -lo)
    })
}

fn finite_or(v: f64, default: f64) -> f64 {
    if v.is_finite() { v } else { default }
}

/// An ornament scaled to a field: one repeat in user units, height measured from the edge.
#[derive(Clone, Debug)]
pub struct Trim {
    art: Vec<(f64, f64)>,
    period: f64,
    fit: Fit,
    /// Distance from the start over which the ornament grows to full height.
    taper: f64,
}

impl Trim {
    /// `None` when the line is plain. `unit` is the field unit, or less for thin ordinaries.
    pub fn new(line: &Line, unit: f64) -> Option<Trim> {
        if is_plain(line) || !(unit.is_finite() && unit > 0.0) {
            return None;
        }
        let p = lookup(&line.kind);
        let unit = unit.min(1e6);
        // `scale` enlarges the whole ornament so that it keeps its proportions; `depth` stretches it.
        let scale = finite_or(line.scale, 1.0).clamp(0.25, 6.0);
        let period = p.period * unit * scale;
        let depth = p.depth * unit * scale * finite_or(line.depth, 1.0).clamp(0.0, 3.0);
        let place = Affine::new([period, 0.0, 0.0, depth, 0.0, -p.mid * depth]);
        let mut art = vec![];
        // Invisible at 2000 pixels, whatever the size of the ornament.
        kurbo::flatten(place * parse_d(p.art), 0.15f64.min(period * 0.02), |el| {
            if let PathEl::MoveTo(q) | PathEl::LineTo(q) = el {
                art.push((q.x, q.y));
            }
        });
        Some(Trim { art, period, fit: p.fit, taper: 0.0 })
    }

    /// Lets the ornament grow from nothing over the first `length` of the edge.
    pub fn tapered(mut self, length: f64) -> Trim {
        self.taper = length.max(0.0);
        self
    }

    fn ends(&self) -> (f64, f64) {
        let first = if self.taper > 0.0 { 0.0 } else { self.art[0].1 };
        (first, self.art[self.art.len() - 1].1)
    }

    /// Greatest height above or below the edge.
    pub fn extent(&self) -> f64 {
        self.art.iter().fold(0.0, |m, p| m.max(p.1.abs()))
    }

    /// Flat length needed next to a corner where the room along the edge shrinks by `slope` per
    /// unit of height, so that the corner stays open.
    fn stand_off(&self, slope: f64, at_end: bool) -> f64 {
        if self.fit != Fit::Repeat {
            return 0.0;
        }
        let ends = self.ends();
        let from = if at_end { ends.1 } else { ends.0 };
        let top = self.art.iter().fold(from, |m, p| m.max(p.1));
        // Only the upper half of a tooth matters: near its foot every tooth touches the corner.
        let need = self
            .art
            .iter()
            .filter(|p| p.1 > (from + top) / 2.0)
            .map(|&(x, h)| slope * (h - from) - if at_end { self.period - x } else { x })
            .fold(f64::MIN, f64::max)
            .min(self.period);
        // Closer than a tenth of a repeat would leave a mere slit.
        if top > from && slope > 0.0 && need > -0.1 * self.period { need + 0.22 * self.period } else { 0.0 }
    }

    /// Ornament for an edge of length `len` as (distance along, height) pairs.
    fn fitted(&self, len: f64) -> Vec<(f64, f64)> {
        let mut out = vec![];
        let shrink = (len / self.period).clamp(0.0, 1.0);
        match self.fit {
            Fit::Repeat => {
                let most = (20_000 / self.art.len()).min(160) as f64;
                let n = (len / self.period).round().clamp(1.0, most);
                let k = len / (n * self.period);
                for i in 0..n as usize {
                    out.extend(self.art.iter().map(|&(x, h)| ((x + i as f64 * self.period) * k, h * shrink)));
                }
            }
            Fit::Once => {
                let k = (len * 0.8 / self.period).clamp(0.0, 1.0);
                let at = (len - self.period * k) / 2.0;
                out.push((0.0, self.art[0].1 * k));
                out.extend(self.art.iter().map(|&(x, h)| (at + x * k, h * k)));
                out.push((len, self.art[self.art.len() - 1].1 * k));
            }
            Fit::Stretch => {
                let k = len / self.period;
                out.extend(self.art.iter().map(|&(x, h)| (x * k, h * k.min(1.0))));
            }
        }
        if self.taper > 0.0 {
            for p in &mut out {
                let t = (p.0 / self.taper).clamp(0.0, 1.0);
                p.1 *= t * t * (3.0 - 2.0 * t);
            }
        }
        out
    }
}

/// One edge of an outline: a smooth run of points (two for a straight edge) and its ornament.
#[derive(Clone, Debug)]
pub struct Edge {
    pub points: Vec<Point>,
    pub trim: Option<Trim>,
}

impl Edge {
    pub fn straight(a: Point, b: Point, trim: Option<Trim>) -> Edge {
        Edge { points: vec![a, b], trim }
    }

    fn heights(&self) -> (f64, f64) {
        self.trim.as_ref().map_or((0.0, 0.0), Trim::ends)
    }
}

/// Unit vector to the left of travel direction `t` (y points down).
fn left(t: Vec2) -> Vec2 {
    Vec2::new(t.y, -t.x)
}

fn direction(a: Point, b: Point) -> Vec2 {
    let v = b - a;
    let l = v.hypot();
    if l > 1e-12 { v / l } else { Vec2::new(1.0, 0.0) }
}

/// Measures positions along a run of points, with smoothly turning normals.
struct Track<'a> {
    points: &'a [Point],
    /// Distance of each point from the start.
    along: Vec<f64>,
    normals: Vec<Vec2>,
}

impl<'a> Track<'a> {
    fn new(points: &'a [Point]) -> Track<'a> {
        let mut along = vec![0.0];
        for w in points.windows(2) {
            along.push(along[along.len() - 1] + w[0].distance(w[1]));
        }
        let last = points.len() - 1;
        let normals = (0..=last)
            .map(|i| {
                let into = direction(points[i.max(1) - 1], points[i.max(1)]);
                let out = direction(points[i.min(last - 1)], points[i.min(last - 1) + 1]);
                let sum = left(into) + left(out);
                let l = sum.hypot();
                if l > 1e-6 { sum / l } else { left(out) }
            })
            .collect();
        Track { points, along, normals }
    }

    fn len(&self) -> f64 {
        self.along[self.along.len() - 1]
    }

    /// Point at distance `s` (may run past the ends), raised by `h`.
    fn at(&self, s: f64, h: f64) -> Point {
        let i = self.along.partition_point(|&a| a <= s).clamp(1, self.points.len() - 1) - 1;
        let (a, b) = (self.points[i], self.points[i + 1]);
        let span = self.along[i + 1] - self.along[i];
        let t = if span > 1e-12 { (s - self.along[i]) / span } else { 0.0 };
        let u = t.clamp(0.0, 1.0);
        let n = self.normals[i] * (1.0 - u) + self.normals[i + 1] * u;
        a + (b - a) * t + n * h
    }
}

/// How far to move the end of one edge and the start of the next along themselves so that the two,
/// raised by `h1` and `h2`, meet in a mitred corner.
fn mitre(t1: Vec2, h1: f64, t2: Vec2, h2: f64) -> (f64, f64) {
    let turn = t1.cross(t2);
    if turn.abs() < 0.05 {
        return (0.0, 0.0);
    }
    let gap = left(t2) * h2 - left(t1) * h1;
    let limit = 8.0 * h1.abs().max(h2.abs());
    ((gap.cross(t2) / turn).clamp(-limit, limit), (gap.cross(t1) / turn).clamp(-limit, limit))
}

/// Draws a chain of edges, each with its own ornament, joining them with mitred corners. The last
/// point of each edge must be the first of the next; a closed chain also joins its ends.
pub fn trace(edges: &[Edge], closed: bool) -> Vec<Point> {
    let edges: Vec<&Edge> = edges.iter().filter(|e| e.points.len() > 1).collect();
    let n = edges.len();
    let tracks: Vec<Track> = edges.iter().map(|e| Track::new(&e.points)).collect();
    let mut from = vec![0.0; n];
    let mut to: Vec<f64> = tracks.iter().map(Track::len).collect();
    let (mut before, mut after) = (vec![0.0; n], vec![0.0; n]);
    let corners = if closed { n } else { n.saturating_sub(1) };
    let mut across = vec![None; corners];
    let mut sharp = vec![false; n];

    for i in 0..corners {
        let j = (i + 1) % n;
        let (p, q) = (&edges[i].points, &edges[j].points);
        let t1 = direction(p[p.len() - 2], p[p.len() - 1]);
        let t2 = direction(q[0], q[1]);
        let (h1, h2) = (edges[i].heights().1, edges[j].heights().0);
        let (u, v) = mitre(t1, h1, t2, h2);
        // Mitres are long needles in a sharp point: leave the point itself plain.
        let (ku, kv) = mitre(t1, 1.0, t2, 1.0);
        if ku.abs() > 2.2 {
            sharp[i] = true;
            let room = |e: &Edge| e.trim.as_ref().map_or(0.0, |t| (0.6 * t.period).max(2.0 * ku.abs() * t.extent()));
            after[i] = room(edges[i]).min(tracks[i].len() / 3.0);
            before[j] = room(edges[j]).min(tracks[j].len() / 3.0);
            continue;
        }
        // Never let a mitre eat more than a third of an edge.
        let (l1, l2) = (tracks[i].len() / 3.0, tracks[j].len() / 3.0);
        to[i] += u.clamp(-l1, l1);
        from[j] += v.clamp(-l2, l2);
        // In a corner that closes in on the teeth, the first tooth stands off until it fits.
        after[i] = edges[i].trim.as_ref().map_or(0.0, |t| t.stand_off(-ku, true)).min(l1);
        before[j] = edges[j].trim.as_ref().map_or(0.0, |t| t.stand_off(kv, false)).min(l2);
        if (u, v) != (0.0, 0.0) && (h1 - h2).abs() < 1e-9 && (t1 + t2).hypot() > 0.1 {
            let size = |e: &Edge| e.trim.as_ref().map_or(0.0, Trim::extent);
            across[i] = Some((q[0], t1 + t2, 6.0 * size(edges[i]).max(size(edges[j]))));
        }
    }
    let mut runs: Vec<Vec<Point>> = (0..n).map(|i| run(&edges[i].trim, &tracks[i], (from[i], to[i]), (before[i], after[i]), (sharp[(i + n - 1) % n], sharp[i]))).collect();
    for (i, corner) in across.iter().enumerate() {
        let &Some((at, along, near)) = corner else { continue };
        // Ornament that would cross its mirror image in the corner is cut at the mitre.
        let beyond = |p: &Point, way: f64| (*p - at).dot(along) * way > 1e-6 && p.distance(at) < near;
        let r = &mut runs[i];
        let (half, last) = (r.len() / 2, r.len() - 1);
        if let Some(k) = (half..last).find(|&k| beyond(&r[k], 1.0)) {
            r.drain(k..last);
        }
        let r = &mut runs[(i + 1) % n];
        if let Some(k) = (1..r.len() / 2).rev().find(|&k| beyond(&r[k], -1.0)) {
            r.drain(1..=k);
        }
    }
    let mut out = runs.concat();
    out.dedup_by(|a, b| a.distance(*b) < 1e-6);
    out
}

/// Ornaments one edge between two distances, with plain lead-ins at both ends. A `sharp` end starts
/// on the edge itself.
fn run(trim: &Option<Trim>, track: &Track, (from, to): (f64, f64), (before, after): (f64, f64), sharp: (bool, bool)) -> Vec<Point> {
    let mut out = vec![];
    let len = (to - from).max(0.0);
    let mut art = trim.as_ref().map_or(vec![(0.0, 0.0), (len, 0.0)], |t| t.fitted((len - before - after).max(0.0)));
    if before + after > 0.0 {
        let (first, last) = (art[0].1, art[art.len() - 1].1);
        art.iter_mut().for_each(|p| p.0 += before);
        art.insert(0, (0.0, if sharp.0 { 0.0 } else { first }));
        art.push((len, if sharp.1 { 0.0 } else { last }));
    }
    let curved = track.points.len() > 2;
    let mut last = (0.0, art[0].1);
    for (s, h) in art {
        if curved {
            // Long straight pieces of the ornament follow the bend of the edge.
            let steps = ((s - last.0).abs() / 6.0).ceil().clamp(1.0, 4000.0);
            for k in 1..steps as usize {
                let t = k as f64 / steps;
                out.push(track.at(from + last.0 + (s - last.0) * t, last.1 + (h - last.1) * t));
            }
        }
        out.push(track.at(from + s, h));
        last = (s, h);
    }
    out
}

/// Points of a decorated line from `a` to `b` (both included). `unit` is the field unit. Teeth
/// point to the left of travel (up, for a line drawn left to right).
pub fn decorate(line: &Line, a: Point, b: Point, unit: f64) -> Vec<Point> {
    let ok = a.x.is_finite() && a.y.is_finite() && b.x.is_finite() && b.y.is_finite();
    match Trim::new(line, unit) {
        Some(t) if ok => {
            let mut v = vec![a];
            v.extend(trace(&[Edge::straight(a, b, Some(t))], false));
            v.push(b);
            v.dedup_by(|a, b| a.distance(*b) < 1e-6);
            v
        }
        _ => vec![a, b],
    }
}

/// Decorates a chain of straight edges, mitring the corners. The ends are at the ornament's own
/// starting height rather than exactly on the first and last point.
pub fn decorate_chain(line: &Line, points: &[Point], unit: f64) -> Vec<Point> {
    let trim = Trim::new(line, unit);
    let edges: Vec<Edge> = points.windows(2).map(|w| Edge::straight(w[0], w[1], trim.clone())).collect();
    trace(&edges, false)
}

/// Decorates a closed outline, for bordures and orles. Smooth stretches between corners each get a
/// whole number of repeats. Teeth point to the left of travel.
pub fn decorate_closed(line: &Line, outline: &[Point], unit: f64) -> Vec<Point> {
    let mut pts = outline.to_vec();
    pts.dedup_by(|a, b| a.distance(*b) < 1e-6);
    while pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) < 1e-6 {
        pts.pop();
    }
    let trim = Trim::new(line, unit);
    // A step in the line cannot close up again on its way round.
    if trim.is_none() || pts.len() < 3 || matches!(line.kind.as_str(), "angled" | "bevilled") {
        return pts;
    }
    let edges: Vec<Edge> = split_at_corners(&pts).into_iter().map(|points| Edge { points, trim: trim.clone() }).collect();
    trace(&edges, true)
}

/// Cuts a closed polygon into its smooth stretches.
pub fn split_at_corners(pts: &[Point]) -> Vec<Vec<Point>> {
    let n = pts.len();
    let is_corner = |i: usize| {
        let t1 = direction(pts[(i + n - 1) % n], pts[i]);
        let t2 = direction(pts[i], pts[(i + 1) % n]);
        t1.dot(t2) < 28f64.to_radians().cos()
    };
    let corners: Vec<usize> = (0..n).filter(|&i| is_corner(i)).collect();
    if corners.is_empty() {
        // A smooth outline starts at its top so that the ornament is symmetrical about the middle.
        let mid = pts.iter().map(|p| p.x).sum::<f64>() / n as f64;
        let start = (0..n)
            .min_by(|&a, &b| {
                let key = |i: usize| pts[i].y + (pts[i].x - mid).abs();
                key(a).total_cmp(&key(b))
            })
            .unwrap_or(0);
        return vec![(0..=n).map(|k| pts[(start + k) % n]).collect()];
    }
    (0..corners.len())
        .map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
            let steps = if b > a { b - a } else { b + n - a };
            (0..=steps).map(|s| pts[(a + s) % n]).collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTREMES: [f64; 7] = [0.0, -3.0, 1.0, 1e-9, 1e9, f64::NAN, f64::INFINITY];

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn every_profile_is_drawn_within_its_box() {
        for prof in PROFILES {
            let art = parse_d(prof.art);
            assert!(art.elements().len() > 1, "{} does not parse", prof.info.id);
            let b = kurbo::Shape::bounding_box(&art);
            assert!(b.y0 > -0.05 && b.y1 < 1.05, "{} {b:?}", prof.info.id);
        }
    }

    #[test]
    fn whole_repeats_between_the_ends() {
        for info in ALL {
            let v = decorate(&info.id.into(), p(0.0, 0.0), p(1400.0, 0.0), 1000.0);
            assert!(v[0].distance(p(0.0, 0.0)) < 1e-6 && v[v.len() - 1].distance(p(1400.0, 0.0)) < 1e-6, "{}", info.id);
        }
        // One repeat every 140 units: ten of them, cusps up and symmetrical.
        let v = decorate(&"engrailed".into(), p(0.0, 0.0), p(1400.0, 0.0), 1000.0);
        let cusps = v.iter().filter(|q| q.y < -22.4).count();
        assert!(cusps >= 11, "{cusps}");
        for q in &v {
            assert!(v.iter().any(|r| (r.x - (1400.0 - q.x)).abs() < 1e-6 && (r.y - q.y).abs() < 1e-6));
        }
    }

    #[test]
    fn teeth_point_left_of_travel() {
        let up = decorate(&"nowy".into(), p(0.0, 0.0), p(1000.0, 0.0), 1000.0);
        assert!(up.iter().any(|q| q.y < -100.0) && up.iter().all(|q| q.y <= 0.0));
        let down = decorate(&"nowy".into(), p(1000.0, 0.0), p(0.0, 0.0), 1000.0);
        assert!(down.iter().any(|q| q.y > 100.0));
    }

    #[test]
    fn closed_outline_keeps_square_corners() {
        // Clockwise square: teeth point outwards, so the corners move out by the embattled valley.
        let sq = [p(0.0, 0.0), p(900.0, 0.0), p(900.0, 900.0), p(0.0, 900.0)];
        let v = decorate_closed(&"embattled".into(), &sq, 1000.0);
        let half = 0.075 * 1000.0 / 2.0;
        assert!(v.iter().any(|q| q.distance(p(half, half)) < 1e-6), "{:?}", &v[..4]);
        assert!(v.iter().all(|q| q.x > -half - 1e-6 && q.x < 900.0 + half + 1e-6));
    }

    #[test]
    fn extreme_numbers_are_harmless() {
        for info in ALL {
            for scale in EXTREMES {
                for depth in EXTREMES {
                    let line = Line { kind: info.id.into(), scale, depth };
                    for unit in EXTREMES {
                        let v = decorate(&line, p(0.0, 0.0), p(1000.0, 400.0), unit);
                        assert!(v.len() < 100_000, "{line:?} {unit}: {}", v.len());
                        assert!(v.iter().all(|q| q.x.is_finite() && q.y.is_finite()), "{line:?} {unit}");
                    }
                }
            }
        }
        assert_eq!(decorate(&"wavy".into(), p(f64::NAN, 0.0), p(1.0, 1.0), 1000.0).len(), 2);
    }
}
