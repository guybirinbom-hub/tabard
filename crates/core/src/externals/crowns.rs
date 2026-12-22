//! Crowns, coronets and other headgear of rank. Drawn standing on y = 0 with the circlet 200 to
//! each side; most are assembled from a circlet in perspective, ornaments around it, cap and arches.

use super::art::Op::*;
use super::art::M::*;
use super::art::*;
use super::curve::*;
use crate::color::Ink;
use crate::model::Crown;
use crate::util::Info;
use kurbo::{Affine, BezPath, Point, Vec2};

pub const CROWNS: &[Info] = &[
    Info::new("royal", "Royal crown", "Royal"),
    Info::new("st_edward", "St Edward style", "Royal"),
    Info::new("tudor", "Tudor style", "Royal"),
    Info::new("imperial", "Imperial crown", "Royal"),
    Info::new("spanish", "Spanish royal", "Royal"),
    Info::new("prince", "Princely crown", "Royal"),
    Info::new("ancient", "Open crown", "Royal"),
    Info::new("duke", "Duke", "British peerage"),
    Info::new("marquess", "Marquess", "British peerage"),
    Info::new("earl", "Earl", "British peerage"),
    Info::new("viscount", "Viscount", "British peerage"),
    Info::new("baron", "Baron", "British peerage"),
    Info::new("french_duke", "Duke (France)", "Continental"),
    Info::new("french_marquis", "Marquis (France)", "Continental"),
    Info::new("french_count", "Count (France)", "Continental"),
    Info::new("german_noble", "Untitled noble, five points", "Continental"),
    Info::new("german_baron", "Baron, seven points", "Continental"),
    Info::new("german_count", "Count, nine points", "Continental"),
    Info::new("crest_coronet", "Crest coronet", "Heraldic"),
    Info::new("eastern", "Eastern (antique)", "Heraldic"),
    Info::new("celestial", "Celestial", "Heraldic"),
    Info::new("astral", "Astral", "Heraldic"),
    Info::new("mural", "Mural", "Heraldic"),
    Info::new("naval", "Naval", "Heraldic"),
    Info::new("vallary", "Vallary (camp)", "Heraldic"),
    Info::new("palisado", "Palisado", "Heraldic"),
    Info::new("papal_tiara", "Papal tiara", "Church"),
    Info::new("mitre", "Mitre", "Church"),
    Info::new("galero_cardinal", "Galero, 15 tassels (cardinal)", "Church"),
    Info::new("galero_archbishop", "Galero, 10 tassels (archbishop)", "Church"),
    Info::new("galero_bishop", "Galero, 6 tassels (bishop)", "Church"),
    Info::new("galero_priest", "Galero, 1 tassel (priest)", "Church"),
    Info::new("laurel", "Laurel crown", "Other"),
    Info::new("phrygian", "Phrygian cap", "Other"),
    Info::new("elven", "Elven crown", "Other"),
    Info::new("feathered", "Feather crown", "Other"),
];

/// Metal, cap and gems usual for a kind, for pickers and templates.
pub fn crown_inks(kind: &str) -> (Ink, Ink, Ink) {
    let (metal, cap, gems) = match kind {
        "galero_archbishop" | "galero_bishop" => ("or", "vert", "or"),
        "galero_priest" => ("or", "sable", "sable"),
        "papal_tiara" | "mitre" => ("or", "argent", "gules"),
        "laurel" => ("or", "vert", "gules"),
        "imperial" | "prince" => ("or", "gules", "azure"),
        "st_edward" => ("or", "purpure", "gules"),
        "eastern" | "astral" | "celestial" => ("or", "azure", "azure"),
        _ => ("or", "gules", "azure"),
    };
    (metal.into(), cap.into(), gems.into())
}

/// Ornaments stand on y = 0, about 90 high.
type Ornament = &'static [Op];

const FLEUR: Ornament = &[
    Fill2(A, LIT, "M7 -20C8 -44 20 -64 38 -62C54 -60 56 -40 45 -31C39 -26 31 -30 33 -38C27 -44 18 -36 13 -18Z"),
    Sym(A, LIT, "M0 -108C12 -94 22 -76 20 -58C18 -44 10 -34 8 -20L0 -20"),
    Sym(A, FALL, "M0 -16C8 -12 14 -4 24 2L0 2"),
    Sym(A, BAR, "M0 -26L18 -26C21 -24 21 -18 18 -15L0 -15"),
    Tint(A, 0.6, "M-3 -94C-12 -78 -13 -62 -8 -46C-5 -56 -4 -74 -3 -94Z"),
];

const LEAF: Ornament = &[
    Sym(A, LIT, "M0 -104C12 -100 20 -88 17 -74C25 -80 32 -73 28 -63C42 -72 58 -62 57 -46C56 -34 46 -28 37 -31C40 -22 32 -16 24 -20C15 -16 12 -8 14 2L0 2"),
    Line(A, 0.8, "M0 -84L0 -4M0 -34C12 -42 26 -48 42 -48M0 -34C-12 -42 -26 -48 -42 -48"),
    Tint(A, 0.55, "M-4 -96C-13 -90 -14 -80 -11 -70C-7 -78 -5 -86 -4 -96ZM-48 -58C-54 -52 -52 -42 -46 -38C-46 -46 -42 -52 -36 -56Z"),
    Dots(A, 5.0, &[(0.0, -36.0)]),
];

const SMALL_LEAF: Ornament = &[
    Sym(A, LIT, "M0 -62C8 -58 12 -50 10 -42C18 -46 28 -42 28 -32C28 -24 20 -20 14 -22C10 -16 9 -8 11 2L0 2"),
    Line(A, 0.7, "M0 -48L0 -4M0 -22C8 -26 14 -29 20 -30M0 -22C-8 -26 -14 -29 -20 -30"),
];

const CROSS: Ornament = &[
    Sym(A, LIT, "M0 -106C8 -106 15 -107 23 -109C15 -92 11 -80 10 -68C22 -69 34 -73 46 -80L46 -34C34 -41 22 -45 10 -46C11 -30 16 -12 26 2L0 2"),
    Tint(A, 0.55, "M-20 -106C-13 -92 -9 -80 -8 -66L-2 -66L-2 -103ZM-43 -75C-32 -69 -20 -66 -10 -65L-10 -59L-43 -62Z"),
    Dots(C, 8.0, &[(0.0, -57.0)]),
];

const PEARL_POINT: Ornament = &[
    Sym(A, LIT, "M0 -74L4 -70C6 -44 10 -18 20 2L0 2"),
    Dots(B, 15.0, &[(0.0, -84.0)]),
];
const TALL_PEARL: Ornament = &[
    Sym(A, LIT, "M0 -92L4 -90C6 -52 9 -20 16 2L0 2"),
    Dots(B, 14.0, &[(0.0, -102.0)]),
];
const LOW_PEARL: Ornament = &[Sym(A, LIT, "M0 -14L12 -12L16 2L0 2"), Dots(B, 17.0, &[(0.0, -24.0)])];
const BIG_PEARL: Ornament = &[Sym(A, LIT, "M0 -10L20 -8L24 2L0 2"), Dots(B, 31.0, &[(0.0, -36.0)])];

const RAY: Ornament = &[
    Sym(A, LIT, "M0 -112C5 -72 15 -30 32 2L0 2"),
    Line(A, 0.8, "M0 -92L0 -6"),
    Tint(A, 0.55, "M-1 -100C-6 -66 -14 -30 -26 -2L-14 -2C-8 -30 -3 -64 -1 -100Z"),
];
const STAR_RAY: Ornament = &[
    Sym(A, LIT, "M0 -84C5 -56 14 -24 28 2L0 2"),
    Sym(B, LIT, "M0 -128C3 -114 6 -110 11 -108C17 -107 22 -108 30 -110C22 -104 19 -99 19 -94C20 -88 24 -82 28 -72C18 -78 10 -82 0 -82"),
];
const WINGED_STAR: Ornament = &[
    Fill2(B, LIT, "M6 -20C14 -50 34 -78 62 -96C60 -84 58 -76 54 -70C60 -72 60 -70 56 -58C52 -48 48 -44 44 -42C48 -42 48 -40 42 -30C34 -16 20 -8 8 -2Z"),
    Line2(B, 0.7, "M12 -16C22 -38 36 -58 52 -72M14 -10C26 -24 36 -36 44 -44"),
    Sym(A, LIT, "M0 -112C4 -92 8 -86 26 -84C14 -76 12 -70 16 -54C8 -62 4 -62 0 -62"),
    Sym(A, FALL, "M0 -66L5 -60L10 2L0 2"),
];
const MERLON: Ornament = &[
    Sym(A, CYL, "M0 -76L34 -76L34 -58L42 -58L42 2L0 2"),
    Fill(Void, FLAT, "M-6 -48C-6 -56 6 -56 6 -48L6 -22L-6 -22Z"),
    Line(A, 0.8, "M-42 -58L-34 -58L34 -58L42 -58M-42 -34L-14 -34M14 -34L42 -34M-42 -12L42 -12M-22 -58L-22 -34M24 -34L24 -12M-28 -34L-28 -12M0 -12L0 2M20 -76L20 -58M-14 -76L-14 -58"),
];
const SAIL: Ornament = &[
    Sym(A, FALL, "M0 -112L4 -112L4 2L0 2"),
    Fill(B, LIT, "M-36 -96C-14 -92 14 -92 36 -96C48 -74 48 -44 34 -22C12 -30 -12 -30 -34 -22C-22 -46 -22 -74 -36 -96Z"),
    Line(B, 0.7, "M-14 -90C-4 -66 -4 -44 -12 -28M14 -90C24 -66 24 -44 14 -27"),
    Rod(A, 7.0, "M-42 -98C-14 -92 14 -92 42 -98"),
    Fill(C, LIT, "M4 -128C16 -132 24 -122 36 -126L34 -112C24 -108 16 -118 4 -114Z"),
];
const STERN: Ornament = &[
    Fill(A, LIT, "M-30 -86C-28 -98 -14 -102 -8 -94C-2 -86 -10 -78 -16 -82C-12 -70 0 -66 12 -68C28 -72 32 -80 30 -92C42 -84 48 -60 40 -34C34 -16 28 -6 26 2L-26 2C-32 -20 -40 -56 -30 -86Z"),
    Line(A, 0.8, "M-34 -52C-10 -44 16 -44 42 -52M-32 -34C-10 -26 14 -26 38 -34M-28 -16C-10 -10 12 -10 32 -16"),
    Fill(Void, FLAT, "M-14 -44L-4 -42L-4 -34L-14 -36ZM8 -42L18 -44L18 -36L8 -34Z"),
];
const STAKE: Ornament = &[
    Sym(A, LIT, "M0 -92C10 -80 20 -68 22 -58C14 -50 14 -22 22 2L0 2"),
    Line(A, 0.8, "M0 -84L0 -4"),
];
const PALE: Ornament = &[
    Sym(A, CYL, "M0 -100L16 -78L16 2L0 2"),
    Dots(B, 5.0, &[(0.0, -20.0)]),
    Line(A, 0.7, "M-16 -78L16 -78"),
];
const CREST_LEAF: Ornament = &[
    Sym(A, LIT, "M0 -118C16 -112 26 -98 22 -80C32 -88 42 -80 36 -68C54 -78 72 -64 70 -46C68 -32 56 -26 45 -30C48 -18 36 -12 26 -17C16 -13 14 -6 16 2L0 2"),
    Line(A, 0.9, "M0 -96L0 -4M0 -34C16 -44 32 -50 52 -50M0 -34C-16 -44 -32 -50 -52 -50M0 -66C6 -72 12 -76 18 -78M0 -66C-6 -72 -12 -76 -18 -78"),
    Tint(A, 0.55, "M-5 -108C-16 -100 -19 -88 -15 -76C-9 -84 -6 -96 -5 -108ZM-58 -62C-66 -54 -64 -42 -56 -38C-56 -48 -52 -56 -44 -60Z"),
];
const NONE: Ornament = &[];

#[derive(Clone, Copy, PartialEq)]
enum Arches {
    None,
    /// Meeting in a round top.
    Round,
    /// Dipping where they meet.
    Dipped,
    /// Raised to a point.
    High,
    /// Eight visible half-arches fanned out.
    Many,
}

struct Spec {
    /// Ornaments all round, repeated `around` times; `shift` in degrees turns the first one off
    /// the front.
    ornaments: &'static [Ornament],
    around: u32,
    shift: f64,
    size: f64,
    band: f64,
    flare: f64,
    gems: bool,
    ermine: bool,
    /// Height of a soft cap without arches; 0 = open.
    cap: f64,
    arches: Arches,
}

const PLAIN: Spec = Spec {
    ornaments: &[FLEUR],
    around: 8,
    shift: 0.0,
    size: 1.0,
    band: 62.0,
    flare: 0.16,
    gems: true,
    ermine: false,
    cap: 0.0,
    arches: Arches::None,
};

fn spec(kind: &str) -> Spec {
    let peer = Spec { gems: false, ermine: true, cap: 128.0, band: 50.0, ..PLAIN };
    let points = |around, size| Spec { ornaments: &[PEARL_POINT], around, size, ..PLAIN };
    match kind {
        "st_edward" => Spec { ornaments: &[CROSS, FLEUR], ermine: true, arches: Arches::Dipped, ..PLAIN },
        "tudor" => Spec { ornaments: &[CROSS, FLEUR], ermine: true, arches: Arches::High, ..PLAIN },
        "spanish" => Spec { ornaments: &[LEAF, LOW_PEARL], around: 16, size: 0.8, arches: Arches::Many, ..PLAIN },
        "prince" => Spec { ornaments: &[LEAF, LOW_PEARL], around: 12, size: 0.86, arches: Arches::Round, ..PLAIN },
        "ancient" => Spec { ornaments: &[FLEUR, SMALL_LEAF], around: 16, size: 1.12, ..PLAIN },
        "duke" => Spec { ornaments: &[LEAF], ..peer },
        "marquess" => Spec { ornaments: &[LEAF, PEARL_POINT], ..peer },
        "earl" => Spec { ornaments: &[TALL_PEARL, SMALL_LEAF], around: 16, size: 1.05, ..peer },
        "viscount" => Spec { ornaments: &[LOW_PEARL], around: 16, ..peer },
        "baron" => Spec { ornaments: &[BIG_PEARL], around: 6, shift: 30.0, ..peer },
        "french_duke" => Spec { ornaments: &[CREST_LEAF], size: 0.9, ..PLAIN },
        "french_marquis" => Spec { ornaments: &[LEAF, PEARL_POINT], ..PLAIN },
        "french_count" => points(16, 0.8),
        "german_noble" => points(8, 1.1),
        "german_baron" => points(12, 0.95),
        "german_count" => points(16, 0.95),
        "crest_coronet" => Spec { ornaments: &[CREST_LEAF, SMALL_LEAF], around: 8, size: 1.08, gems: false, band: 56.0, ..PLAIN },
        "eastern" => Spec { ornaments: &[RAY], around: 12, size: 1.1, ..PLAIN },
        "celestial" => Spec { ornaments: &[STAR_RAY], around: 12, size: 1.0, ..PLAIN },
        "astral" => Spec { ornaments: &[WINGED_STAR], around: 8, size: 1.15, ..PLAIN },
        "mural" => Spec { ornaments: &[MERLON], around: 8, size: 1.1, gems: false, band: 74.0, flare: 0.1, ..PLAIN },
        "naval" => Spec { ornaments: &[STERN, SAIL], around: 8, size: 1.12, ..PLAIN },
        "vallary" => Spec { ornaments: &[STAKE], around: 12, size: 1.0, gems: false, ..PLAIN },
        "palisado" => Spec { ornaments: &[PALE], around: 14, size: 1.05, gems: false, flare: 0.05, ..PLAIN },
        _ => Spec { ornaments: &[LEAF, PEARL_POINT], arches: Arches::Round, size: 0.95, ..PLAIN },
    }
}

const R: f64 = 200.0;
/// How much the circlet's ends rise, from looking at it slightly from above.
const RISE: f64 = 26.0;

/// Point on the circlet at an angle from the front, `z` above its lower edge.
fn on_ring(s: &Spec, deg: f64, z: f64) -> Point {
    let (sin, cos) = deg.to_radians().sin_cos();
    Point::new((R - s.flare * s.band + s.flare * z) * sin, -z - RISE * (1.0 - cos))
}

/// Curve along the circlet between two angles.
fn ring(s: &Spec, from: f64, to: f64, z: f64) -> BezPath {
    let pts: Vec<Point> = (0..=18).map(|i| on_ring(s, from + (to - from) * i as f64 / 18.0, z)).collect();
    smooth(&pts, false)
}

fn ring_band(s: &Spec, from: f64, to: f64, z0: f64, z1: f64) -> BezPath {
    join(ring(s, from, to, z0), ring(s, to, from, z1))
}

/// Inside of an open circlet. Ornaments on the far side are left out, as heraldic drawing does.
fn far_side(a: &mut Art, s: &Spec, m: &Mats) {
    a.fill(&ring_band(s, 90.0, 270.0, 0.0, s.band), &m.a, HOLLOW);
}

fn near_side(a: &mut Art, s: &Spec, m: &Mats) {
    let mut order: Vec<(f64, usize)> = (0..s.around)
        .map(|i| (s.shift + 360.0 * i as f64 / s.around.max(1) as f64, i as usize))
        .map(|(d, i)| (if d > 180.0 { d - 360.0 } else { d }, i))
        .filter(|(d, _)| d.abs() <= 91.0)
        .collect();
    // Outermost first, so the front one overlaps its neighbours.
    order.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    for (deg, i) in order {
        let at = on_ring(s, deg, s.band - 4.0);
        let (sin, cos) = deg.to_radians().sin_cos();
        let place = Affine::translate(at.to_vec2())
            * Affine::rotate((sin * 9.0f64).to_radians())
            * Affine::scale_non_uniform(cos.max(0.34) * s.size, s.size);
        a.with(place, |a| a.play(s.ornaments[i % s.ornaments.len()], m));
    }
    a.fill(&ring_band(s, -90.0, 90.0, 0.0, s.band), &m.a, CYL);
    let b = s.band;
    for z in [b * 0.1, b * 0.9] {
        a.rod(&ring(s, -90.0, 90.0, z), &m.a, b * 0.15);
    }
    if s.gems {
        for (i, deg) in [-78.0, -58.0, -39.0, -19.5, 0.0, 19.5, 39.0, 58.0, 78.0f64].into_iter().enumerate() {
            let c = on_ring(s, deg, b * 0.5);
            let sx = deg.to_radians().cos().max(0.25);
            a.with(Affine::translate(c.to_vec2()) * Affine::scale_non_uniform(sx, 1.0), |a| {
                if i % 2 == 0 {
                    a.fill(&pd("M0 -17L23 0L0 17L-23 0Z"), &m.a, LIT);
                    a.fill(&pd("M0 -12L17 0L0 12L-17 0Z"), &m.c, LIT);
                    a.tint(&pd("M0 -10L-14 0L0 0Z"), &m.c, 0.7);
                } else {
                    a.bead(-8.0, 0.0, 7.5, &m.b);
                    a.bead(8.0, 0.0, 7.5, &m.b);
                }
            });
        }
    } else {
        let mut dots = BezPath::new();
        for i in -8..=8 {
            let deg = i as f64 * 10.6;
            let c = on_ring(s, deg, b * 0.5);
            let sx = deg.to_radians().cos().max(0.2);
            dots.extend(Affine::translate(c.to_vec2()) * (Affine::scale_non_uniform(sx, 1.0) * pd("M0 -11C3 -4 6 -2 12 0C6 2 3 4 0 11C-3 4 -6 2 -12 0C-6 -2 -3 -4 0 -11Z")));
        }
        a.tint(&dots, &m.a, -0.6);
    }
}

/// Turned-up ermine below the circlet.
fn ermine(a: &mut Art, s: &Spec, white: &Mat, spot: &Mat) {
    let roll = join(ring(s, -92.0, 92.0, -36.0), ring(s, 92.0, -92.0, 6.0));
    a.fill(&roll, white, BAR);
    let mut tails = BezPath::new();
    for i in -7..=7 {
        let deg = i as f64 * 12.0;
        let c = on_ring(s, deg, if i % 2 == 0 { -10.0 } else { -20.0 });
        let sx = deg.to_radians().cos().max(0.3);
        tails.extend(Affine::translate(c.to_vec2()) * (Affine::scale_non_uniform(sx, 1.0) * pd("M0 -8C2 -2 3 4 6 10C3 8 1 9 0 12C-1 9 -3 8 -6 10C-3 4 -2 -2 0 -8Z")));
    }
    a.ink(&tails, spot);
}

const ORB: &[Op] = &[
    Dots(A, 22.0, &[(0.0, -18.0)]),
    Line(A, 1.0, "M-21 -22C-8 -16 8 -16 21 -22M0 -40L0 -19"),
    Sym(A, LIT, "M0 -92C6 -92 11 -93 17 -95C12 -82 9 -74 8 -66C16 -67 24 -70 32 -75L32 -45C24 -50 16 -53 8 -54L10 -40L0 -39"),
];

/// Velvet cap and arches, closed at the top.
fn arches(a: &mut Art, s: &Spec, m: &Mats, velvet: &Mat) {
    let (top, bulge, shoulder) = match s.arches {
        Arches::Dipped => (-250.0, 252.0, -318.0),
        Arches::High => (-345.0, 226.0, -318.0),
        Arches::Many => (-300.0, 262.0, -330.0),
        _ => (-296.0, 244.0, -316.0),
    };
    let base = on_ring(s, 90.0, s.band * 0.7);
    let half = |x: f64, bulge: f64, sh: f64| {
        let mut p = BezPath::new();
        p.move_to((x, base.y));
        p.curve_to((x + (bulge - x) * 1.1, base.y - 120.0), (bulge * 0.62, sh), (0.0, top));
        p
    };
    // Cap puffed out inside the arches.
    let side = Affine::translate((0.0, 14.0)) * half(base.x * 0.97, bulge * 0.93, shoulder);
    let cap = join(side.clone(), mirror(&side).reverse_subpaths());
    a.fill(&cap, velvet, LIT);
    a.inside(&cap, |a| {
        for x in [-0.72, -0.36, 0.36, 0.72] {
            let f = |k: f64| sliver((x * 150.0, -70.0), (x * 220.0, -160.0), (x * 150.0 * k, -240.0), (x * 30.0, top + 24.0), 26.0);
            a.tint(&f(1.0), velvet, -0.5);
            a.tint(&(Affine::translate((-24.0, 4.0)) * f(0.9)), velvet, 0.3);
        }
    });
    let mut bar = |a: &mut Art, p: &BezPath, w: f64| {
        let s = Spine::from_path(p);
        a.fill(&s.band(0.0, 1.0, -w, w), &m.a, LIT);
        let n = (s.len / 23.0) as usize;
        for i in 1..n {
            let c = s.point(i as f64 / n as f64);
            a.bead(c.x, c.y, w * 0.62, &m.b);
        }
    };
    let steps: &[f64] = if s.arches == Arches::Many { &[1.0, 0.52] } else { &[1.0] };
    for k in steps {
        let p = half(base.x * k, bulge * k, shoulder);
        a.twice(|a| bar(a, &p, 13.0 - 2.0 * (1.0 - k)));
    }
    bar(a, &pd(&format!("M0 -60L0 {top}")), 11.0);
    a.with(Affine::translate((0.0, top)), |a| a.play(ORB, m));
}

fn soft_cap(a: &mut Art, s: &Spec, m: &Mats, velvet: &Mat) {
    let h = s.cap;
    let cap = sym(&format!("M0 {}C90 {} 170 {} 172 -74L0 -40", -h - 38.0, -h - 34.0, -h));
    a.fill(&cap, velvet, LIT);
    a.inside(&cap, |a| {
        for x in [-0.8, -0.4, 0.4, 0.8] {
            a.tint(&sliver((x * 160.0, -60.0), (x * 170.0, -110.0), (x * 110.0, -h - 6.0), (x * 14.0, -h - 32.0), 20.0), velvet, -0.5);
        }
    });
    a.with(Affine::translate((0.0, -h - 44.0)), |a| {
        a.play(&[
            Dots(A, 15.0, &[(0.0, 0.0)]),
            Fill(A, FALL, "M-14 6L14 6L24 34C12 40 -12 40 -24 34Z"),
            Line(A, 0.7, "M-8 10L-12 34M0 10L0 36M8 10L12 34"),
        ], m);
    });
}

/// What a crest needs to know about the crown under it.
pub struct Top {
    /// Height at which a figure stands.
    pub y: f64,
    /// Whether the figure rises from inside, behind the front of the crown.
    pub open: bool,
}

pub fn top(kind: &str) -> Top {
    let open = |y| Top { y, open: true };
    let closed = |y| Top { y, open: false };
    match kind {
        "papal_tiara" => closed(-470.0),
        "mitre" => closed(-395.0),
        "laurel" => open(-40.0),
        "phrygian" => closed(-300.0),
        k if k.starts_with("galero") => closed(-150.0),
        "imperial" => closed(-400.0),
        "elven" | "feathered" => open(-56.0),
        _ => {
            let s = spec(kind);
            match s.arches {
                Arches::None if s.cap == 0.0 => open(-s.band - 4.0),
                Arches::None => closed(-186.0),
                Arches::Dipped => closed(-340.0),
                Arches::High => closed(-435.0),
                _ => closed(-388.0),
            }
        }
    }
}

/// Whether an ermine roll hangs below the circlet.
pub fn has_ermine(kind: &str) -> bool {
    is_built(kind) && spec(kind).ermine
}

/// Kinds assembled from a [`Spec`], as opposed to drawn ones.
fn is_built(kind: &str) -> bool {
    !matches!(kind, "papal_tiara" | "mitre" | "phrygian" | "imperial" | "laurel" | "elven" | "feathered") && !kind.starts_with("galero")
}

/// Half width of the art at the base, for scaling.
pub fn half_width(kind: &str) -> f64 {
    if kind.starts_with("galero") { 330.0 } else { R }
}

/// Draws a crown; `inside` is drawn between its far and near side when it is open.
pub fn draw(a: &mut Art, c: &Crown, inside: &mut dyn FnMut(&mut Art)) {
    let metal = a.metal(c.metal);
    let pearl = a.metal("argent".into());
    let gems = a.metal(c.gems);
    let velvet = a.dye(c.cap);
    let m = a.mats(metal, pearl, gems);
    match c.kind.as_str() {
        "papal_tiara" => return tiara(a, c),
        "mitre" => return mitre(a, c),
        "phrygian" => return phrygian(a, c),
        "imperial" => return imperial(a, &m, &velvet),
        "laurel" => return laurel(a, c, inside),
        "elven" => return elven(a, &m, inside),
        "feathered" => return feathered(a, c, &m, inside),
        k if k.starts_with("galero") => return hat(a, c),
        _ => {}
    }
    let s = spec(&c.kind);
    let open = s.arches == Arches::None && s.cap == 0.0;
    if open {
        far_side(a, &s, &m);
        inside(a);
    } else if s.arches == Arches::None {
        soft_cap(a, &s, &m, &velvet);
    } else {
        arches(a, &s, &m, &velvet);
    }
    if s.ermine {
        let white = a.dye("argent".into());
        let spot = a.dye("sable".into());
        near_side(a, &s, &m);
        ermine(a, &s, &white, &spot);
    } else {
        near_side(a, &s, &m);
    }
}

fn imperial(a: &mut Art, m: &Mats, velvet: &Mat) {
    let s = Spec { ornaments: &[FLEUR], around: 8, size: 0.95, ..PLAIN };
    // Two horns of the mitre-like cap, with the single high arch running between them.
    a.play(&[
        Fill2(A, ROUND, "M36 -60C30 -170 40 -262 78 -336C150 -300 214 -210 192 -88C140 -66 80 -60 36 -60Z"),
    ], m);
    a.twice(|a| {
        let panel = pd("M58 -84C54 -170 62 -240 86 -300C140 -262 184 -194 170 -104C130 -90 90 -84 58 -84Z");
        a.fill(&panel, velvet, LIT);
        a.inside(&panel, |a| {
            a.tint(&sliver((70.0, -90.0), (72.0, -160.0), (80.0, -230.0), (96.0, -290.0), 22.0), velvet, -0.4);
            a.tint(&sliver((120.0, -92.0), (130.0, -150.0), (124.0, -210.0), (100.0, -280.0), 18.0), velvet, 0.35);
        });
        let edge = Spine::from_path(&pd("M47 -72C42 -170 52 -252 82 -320C146 -282 202 -204 181 -96"));
        for i in 0..=22 {
            let p = edge.point(i as f64 / 22.0);
            a.bead(p.x, p.y, 7.0, &m.b);
        }
    });
    a.fill(&sym("M0 -336C20 -334 30 -320 30 -300L26 -56L0 -56"), &m.a, CYL);
    for (i, y) in [-300.0, -258.0, -216.0, -174.0, -132.0].into_iter().enumerate() {
        if i % 2 == 0 {
            a.with(Affine::translate((0.0, y)), |a| {
                a.fill(&pd("M0 -17L14 0L0 17L-14 0Z"), &m.c, LIT);
                a.tint(&pd("M0 -14L-10 0L0 0Z"), &m.c, 0.7);
            });
        } else {
            a.bead(0.0, y, 9.0, &m.b);
        }
    }
    a.with(Affine::translate((0.0, -330.0)), |a| a.play(ORB, m));
    near_side(a, &s, m);
}

fn laurel(a: &mut Art, c: &Crown, inside: &mut dyn FnMut(&mut Art)) {
    inside(a);
    let leaf = a.metal(c.metal);
    let berry = a.dye(c.gems);
    a.twice(|a| {
        let s = Spine::from_path(&pd("M10 -10C90 -8 180 -30 206 -84C214 -104 212 -124 204 -140"));
        a.rod(&s.path(), &leaf, 7.0);
        for i in (0..9).rev() {
            let u = 0.02 + i as f64 * 0.112;
            for side in [-1.0, 1.0] {
                let f = s.frame(u) * Affine::rotate((side * 34.0f64).to_radians()) * Affine::scale(1.0 - 0.02 * i as f64);
                a.with(f, |a| {
                    a.fill(&pd("M0 0C16 -22 48 -24 78 0C48 20 18 18 0 0Z"), &leaf, if side < 0.0 { LIT } else { FALL });
                    a.ink(&sliver((4.0, 0.0), (26.0, -3.0), (48.0, -3.0), (70.0, 0.0), 3.0), &leaf);
                });
            }
        }
        for u in [0.18, 0.41, 0.63] {
            let p = s.map(u, -10.0);
            a.bead(p.x, p.y, 8.0, &berry);
        }
    });
    a.bead(0.0, -10.0, 13.0, &leaf);
}

fn elven(a: &mut Art, m: &Mats, inside: &mut dyn FnMut(&mut Art)) {
    let s = Spec { ornaments: &[NONE], around: 1, band: 40.0, flare: 0.1, gems: false, ..PLAIN };
    far_side(a, &s, m);
    inside(a);
    a.play(&[
        Fill2(A, LIT, "M196 -60C214 -110 212 -160 186 -214C184 -164 168 -132 140 -110C128 -84 130 -66 134 -52Z"),
        Fill2(A, LIT, "M150 -54C160 -130 140 -210 96 -268C102 -196 92 -140 62 -104C54 -80 56 -62 60 -46Z"),
        Line2(A, 0.8, "M192 -66C202 -110 202 -150 190 -190M142 -58C146 -130 132 -190 106 -238"),
        Sym(A, LIT, "M0 -330C14 -250 34 -170 70 -110C78 -84 72 -56 64 -44L0 -38"),
        Fill(Void, FLAT, "M0 -214C14 -176 26 -146 26 -122C26 -102 14 -90 0 -90C-14 -90 -26 -102 -26 -122C-26 -146 -14 -176 0 -214Z"),
        Fill(C, LIT, "M0 -196C10 -168 18 -142 18 -122C18 -106 10 -98 0 -98C-10 -98 -18 -106 -18 -122C-18 -142 -10 -168 0 -196Z"),
        Tint(C, 0.7, "M-3 -180C-12 -154 -15 -132 -11 -116C-4 -130 -2 -156 -3 -180Z"),
        Line2(A, 0.8, "M0 -300C10 -240 26 -180 50 -130M0 -230C18 -190 36 -150 36 -120C36 -96 20 -80 0 -80"),
    ], m);
    a.fill(&ring_band(&s, -90.0, 90.0, 0.0, 40.0), &m.a, CYL);
    // Interlace on the band.
    for phase in [0.0, 1.0] {
        let pts: Vec<Point> = (0..=36).map(|i| {
            let t = i as f64 / 36.0;
            on_ring(&s, -88.0 + 176.0 * t, 20.0 + 9.0 * (t * 9.0 * std::f64::consts::TAU / 2.0 + phase * std::f64::consts::PI).sin())
        }).collect();
        a.rod(&smooth(&pts, false), &m.a, 6.0);
    }
}

/// A feather along a spine: `w` is the half width.
pub fn feather(a: &mut Art, s: &Spine, w: f64, vane: &Mat, quill: &Mat, tip: Option<&Mat>) {
    const VANE: &str = "M.06 0C.10 -.5 .3 -1 .6 -1C.84 -1 .97 -.6 1.01 0C.97 .6 .84 1 .6 1C.3 1 .1 .5 .06 0Z";
    let shape = s.warp(&pd(VANE), w);
    a.fill(&shape, vane, LIT);
    a.inside(&shape, |a| {
        if let Some(t) = tip {
            a.face(&s.warp(&pd("M.70 -1.2L1.1 -1.2L1.1 1.2L.70 1.2C.74 .5 .78 .3 .80 0C.78 -.3 .74 -.5 .70 -1.2Z"), w), t, LIT);
        }
        a.tint(&s.warp(&pd("M.05 0L1.02 0L1.02 1.1L.05 1.1Z"), w), vane, -0.32);
        // Barbs swept towards the tip, with a few open splits.
        let mut barbs = BezPath::new();
        for i in 0..16 {
            let u = 0.1 + i as f64 * 0.053;
            for side in [-1.0, 1.0] {
                barbs.extend(sliver((u, 0.03 * side), (u + 0.03, 0.3 * side), (u + 0.07, 0.7 * side), (u + 0.13, 1.05 * side), 0.012));
            }
        }
        a.ink(&s.warp(&barbs, w), vane);
    });
    a.fill(&s.warp(&pd("M-.02 -.07C.4 -.07 .7 -.05 .95 0C.7 .05 .4 .07 -.02 .07Z"), w), quill, FLAT);
}

fn feathered(a: &mut Art, c: &Crown, m: &Mats, inside: &mut dyn FnMut(&mut Art)) {
    let s = Spec { ornaments: &[NONE], around: 1, band: 54.0, ..PLAIN };
    let vane = a.dye("argent".into());
    let tips = [a.dye(c.cap), a.dye(c.gems)];
    far_side(a, &s, m);
    inside(a);
    for i in [-5i32, 5, -4, 4, -3, 3, -2, 2, -1, 1, 0] {
        let deg = i as f64 * 16.5;
        let p = on_ring(&s, deg, 30.0);
        let len = 290.0 - 18.0 * (i.abs() as f64);
        let spine = Spine::grow(p, -90.0 + deg * 0.62, len, &[0.0, deg * 0.15, deg * 0.4]);
        feather(a, &spine, 27.0, &vane, &m.a, Some(&tips[(i.unsigned_abs() % 2) as usize]));
    }
    near_side(a, &s, m);
}

fn phrygian(a: &mut Art, c: &Crown) {
    let cap = a.dye(c.cap);
    let trim = a.metal(c.metal);
    let body = pd("M-176 -10C-196 -90 -186 -170 -130 -236C-86 -290 -10 -330 70 -320C130 -312 168 -268 160 -222C154 -190 122 -176 98 -190C80 -202 84 -226 100 -230C92 -246 66 -244 56 -226C44 -200 88 -170 124 -140C158 -110 178 -60 176 -10C70 26 -80 26 -176 -10Z");
    a.fill(&body, &cap, LIT);
    a.inside(&body, |a| {
        a.tint(&pd("M100 -230C80 -250 50 -240 48 -214C50 -180 120 -150 140 -100C150 -60 140 -20 120 20L190 20L190 -120L120 -180Z"), &cap, -0.45);
        a.tint(&sliver((-150.0, -60.0), (-160.0, -160.0), (-90.0, -250.0), (10.0, -290.0), 40.0), &cap, 0.4);
        a.ink(&sliver((-60.0, -10.0), (-70.0, -100.0), (-30.0, -170.0), (50.0, -210.0), 7.0), &cap);
        a.ink(&sliver((20.0, -10.0), (0.0, -80.0), (20.0, -140.0), (66.0, -186.0), 7.0), &cap);
        a.ink(&sliver((80.0, -300.0), (110.0, -290.0), (128.0, -262.0), (120.0, -236.0), 6.0), &cap);
    });
    a.fill(&pd("M-184 -16C-190 -34 -186 -50 -178 -58C-80 -26 76 -26 178 -58C188 -48 190 -30 184 -14C80 22 -80 22 -184 -16Z"), &cap, BAR);
    // Cockade.
    let m = a.mats(trim.clone(), cap.clone(), cap);
    a.with(Affine::translate((-118.0, -70.0)), |a| {
        a.play(&[Dots(A, 34.0, &[(0.0, 0.0)]), Dots(B, 22.0, &[(0.0, 0.0)]), Dots(A, 10.0, &[(0.0, 0.0)])], &m);
    });
}

const LAPPET: &str = "M20 -30C60 -20 84 10 92 60C98 96 112 116 128 130L78 152C62 130 54 100 50 70C46 40 34 20 6 8Z";

fn tiara(a: &mut Art, c: &Crown) {
    let gold = a.metal(c.metal);
    let white = a.metal("argent".into());
    let gems = a.metal(c.gems);
    let lappet = a.dye(c.cap);
    a.twice(|a| {
        let l = Affine::translate((74.0, 0.0)) * pd(LAPPET);
        a.fill(&l, &lappet, FALL);
        a.line(&(Affine::translate((74.0, 0.0)) * pd("M80 96C86 116 98 130 110 138M72 116L104 104")), &lappet, 0.9);
    });
    let m = a.mats(gold, white, gems);
    // Beehive body.
    let body = "M0 -400C70 -396 130 -330 150 -230C164 -150 156 -70 140 -10C100 12 50 18 0 18";
    a.fill(&sym(body), &m.b, CYL);
    a.play(&[Line2(B, 0.7, "M24 -396C60 -300 70 -150 60 10M66 -374C112 -290 124 -140 106 4")], &m);
    for (y, k) in [(4.0, 0.76), (-124.0, 0.80), (-246.0, 0.68)] {
        let s = Spec { ornaments: &[LEAF, LOW_PEARL], around: 16, size: 0.62, band: 46.0, flare: 0.02, ..PLAIN };
        a.with(Affine::translate((0.0, y)) * Affine::scale(k), |a| near_side(a, &s, &m));
    }
    a.with(Affine::translate((0.0, -388.0)), |a| a.play(ORB, &m));
}

fn mitre(a: &mut Art, c: &Crown) {
    let gold = a.metal(c.metal);
    let cloth = a.dye(c.cap);
    let gems = a.metal(c.gems);
    let m = a.mats(gold, cloth, gems);
    a.play(&[
        Fill2(B, FALL, LAPPET),
        Line2(B, 0.9, "M80 96C86 116 98 130 110 138M72 116L104 104"),
        // Back horn seen past the front one.
        Sym(B, HOLLOW, "M0 -372C60 -330 118 -262 150 -190L150 -120L0 -120"),
        Sym(B, LIT, "M0 -385C22 -340 120 -250 158 -150C166 -110 160 -50 150 -8C110 14 50 22 0 22"),
        InSym("M0 -385C22 -340 120 -250 158 -150C166 -110 160 -50 150 -8C110 14 50 22 0 22", &[
            Tint(B, -0.35, "M20 -385C60 -280 90 -140 80 30L180 30L180 -385Z"),
        ]),
        Rod2(A, 13.0, "M0 -385C22 -340 120 -250 158 -150C166 -110 160 -50 150 -8"),
        Sym(A, CYL, "M0 -330L22 -300L22 -62L0 -58"),
        Sym(A, CYL, "M0 -64C60 -64 112 -74 157 -92C160 -62 156 -32 150 -6C110 16 50 24 0 24"),
        Dots(C, 13.0, &[(0.0, -270.0), (0.0, -190.0), (0.0, -112.0)]),
        Dots(A, 6.0, &[(0.0, -230.0), (0.0, -150.0)]),
        Dots2(C, 12.0, &[(56.0, -26.0), (110.0, -36.0)]),
        Dots(C, 14.0, &[(0.0, -22.0)]),
        Dots2(A, 6.0, &[(28.0, -24.0), (84.0, -31.0), (136.0, -44.0)]),
        Fill2(A, LIT, "M82 -196C86 -180 92 -174 108 -170C92 -166 86 -160 82 -144C78 -160 72 -166 56 -170C72 -174 78 -180 82 -196Z"),
        Dots2(C, 7.0, &[(82.0, -170.0)]),
        Dots(A, 14.0, &[(0.0, -396.0)]),
    ], &m);
}

/// The wide-brimmed hat itself; its cords depend on the field and are drawn by [`cords`].
fn hat(a: &mut Art, c: &Crown) {
    let felt = a.dye(c.cap);
    let m = a.mats(felt.clone(), felt.clone(), felt);
    a.play(&[
        Sym(A, HOLLOW, "M0 -8C130 -8 250 -20 322 -44C300 -10 170 12 0 12"),
        Sym(A, LIT, "M0 -96C140 -96 270 -80 326 -52C334 -44 328 -36 316 -36C240 -14 110 -4 0 -4"),
        InSym("M0 -96C140 -96 270 -80 326 -52C334 -44 328 -36 316 -36C240 -14 110 -4 0 -4", &[
            Tint(A, 0.4, "M-300 -52C-220 -78 -120 -88 -60 -88C-140 -70 -220 -56 -280 -44Z"),
            TintSym(A, -0.5, "M0 -76C70 -76 130 -70 156 -58C110 -44 50 -40 0 -40"),
        ]),
        Sym(A, CYL, "M0 -168C74 -168 118 -150 126 -116L132 -68C100 -54 50 -50 0 -50"),
        InSym("M0 -168C74 -168 118 -150 126 -116L132 -68C100 -54 50 -50 0 -50", &[
            Tint(A, 0.35, "M-108 -120C-96 -146 -60 -158 -20 -162C-50 -146 -74 -126 -84 -100Z"),
        ]),
        Rod2(A, 11.0, "M0 -64C50 -64 100 -68 132 -82"),
        Dots(A, 9.0, &[(-20.0, -62.0), (20.0, -62.0)]),
    ], &m);
}

/// Tassel hanging from (0, 0), 100 long.
pub fn tassel(a: &mut Art, m: &Mat) {
    let skirt = pd("M-13 34C-20 56 -26 78 -27 98C-14 104 14 104 27 98C26 78 20 56 13 34Z");
    a.fill(&skirt, m, CYL);
    let mut threads = BezPath::new();
    for i in -2..=2 {
        let x = i as f64;
        threads.extend(sliver((x * 5.0, 40.0), (x * 6.5, 58.0), (x * 8.5, 80.0), (x * 10.0, 98.0), 2.2));
    }
    a.ink(&threads, m);
    a.fill(&pd("M-9 4C-22 10 -22 28 -13 34C-4 37 4 37 13 34C22 28 22 10 9 4C4 1 -4 1 -9 4Z"), m, BALL);
    a.fill(&pd("M-14 31L14 31L15 40L-15 40Z"), m, BAR);
}

/// Rows of tassels on each side of a galero.
pub fn tassel_rows(kind: &str) -> usize {
    match kind {
        "galero_cardinal" => 5,
        "galero_archbishop" => 4,
        "galero_bishop" => 3,
        "galero_priest" => 1,
        _ => 0,
    }
}

/// Knotted cords from the hat's brim (`from`, right side) to a triangle of tassels whose top knot
/// is at `to`. `pitch` is the distance between tassels.
pub fn cords(a: &mut Art, ink: Ink, rows: usize, from: Point, to: Point, pitch: f64) {
    let m = a.dye(ink);
    let w = pitch * 0.16;
    let mid = from.lerp(to, 0.5) + Vec2::new(pitch * 0.5, -pitch * 0.4);
    let lead = Spine::through(&[from, mid, to]);
    a.rod(&lead.path(), &m, w);
    let row_h = pitch * 1.75;
    let at = |r: usize, i: usize| to + Vec2::new((i as f64 - r as f64 / 2.0) * pitch, r as f64 * row_h);
    for r in 0..rows {
        for i in 0..=r {
            let p = at(r, i);
            if r + 1 < rows {
                for q in [at(r + 1, i), at(r + 1, i + 1)] {
                    a.rod(&Spine::through(&[p, p.lerp(q, 0.5) + Vec2::new((q.x - p.x) * 0.22, 0.0), q]).path(), &m, w * 0.8);
                }
            }
        }
    }
    for r in 0..rows {
        for i in 0..=r {
            let k = pitch / 100.0 * 1.3;
            a.with(Affine::translate(at(r, i).to_vec2()) * Affine::scale(k), |a| tassel(a, &m));
        }
    }
}
