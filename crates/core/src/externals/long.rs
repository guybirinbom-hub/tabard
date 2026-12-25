//! Long objects that stand or cross behind a field: swords, keys, crosiers, staves. The charge
//! library draws these for the field, too stout to be stretched to this length, so the usual ones
//! have their own drawing here. Each is upright, its top at (0, 0), in thousandths of the field.

use super::art::M::*;
use super::art::Op::*;
use super::art::*;
use super::curve::*;
use crate::model::Figurine;
use kurbo::{Affine, Point};

/// Charge ids drawn here; other charges work behind the field too.
pub const LONG_IDS: &[&str] = &[
    "sword", "key", "crosier", "cross_patriarchal", "cross_latin", "spear", "axe", "anchor", "arrow", "mace", "sceptre", "trident",
];

struct Long {
    /// Drawn at the top.
    head: &'static [Op],
    /// Drawn at the lower end, y = 0 being the very bottom.
    foot: &'static [Op],
    /// Width of the shaft, and whether it is wood.
    shaft: f64,
    wood: bool,
    /// Where the shaft starts and how far above the bottom it ends.
    from: f64,
    to: f64,
}

const FERRULE: &[Op] = &[Sym(B, LIT, "M0 -78L16 -78L18 -66L14 -60L9 -24L0 0"), Tint(B, -0.4, "M1 -74L15 -74L12 -56L8 -24L1 -6Z")];

const HILT: &[Op] = &[
    // Grip bound with wire, wheel pommel, guard with curled ends.
    Fill(C, LIT, "M-13 -182L13 -182L11 -62L-11 -62Z"),
    Tint(C, -0.4, "M3 -180L13 -180L11 -64L3 -64Z"),
    Line(B, 1.6, "M-13 -168L12 -158M-13 -150L12 -140M-12 -132L12 -122M-12 -114L12 -104M-12 -96L11 -86M-11 -78L11 -68"),
    Dots(B, 31.0, &[(0.0, -32.0)]),
    Dots(A, 14.0, &[(0.0, -32.0)]),
    Fill(B, LIT, "M-14 -214C-50 -216 -84 -206 -104 -190C-122 -178 -138 -190 -132 -204C-126 -214 -112 -210 -114 -200C-104 -214 -98 -232 -70 -236C-40 -240 -20 -232 0 -240C20 -232 40 -240 70 -236C98 -232 104 -214 114 -200C112 -210 126 -214 132 -204C138 -190 122 -178 104 -190C84 -206 50 -216 14 -214C18 -200 16 -188 0 -176C-16 -188 -18 -200 -14 -214Z"),
    Tint(B, 0.55, "M-94 -214C-70 -232 -40 -232 -8 -228C-40 -226 -66 -224 -94 -214Z"),
];

const CROSS_ENDS: &str = "M0 0C12 0 22 -2 30 -8C28 6 20 16 13 24L13 60C40 58 64 54 88 42L88 98C64 86 40 82 13 80L13 250L0 250";
const DOUBLE_ENDS: &str = "M0 0C10 0 18 -2 26 -8C24 6 17 14 12 22L12 46C30 44 46 42 62 34L62 78C46 70 30 68 12 66L12 116C46 114 78 110 106 98L106 154C78 142 46 138 12 136L12 260L0 260";

fn spec(id: &str) -> Option<Long> {
    let staff = Long { head: &[], foot: FERRULE, shaft: 23.0, wood: true, from: 100.0, to: 70.0 };
    Some(match id {
        "sword" => Long { head: &[], foot: HILT, ..staff },
        "key" => Long {
            head: &[
                Fill(A, LIT, "M14 34L112 34L112 92L78 92L78 72L56 72L56 104L78 104L78 122L112 122L112 180L14 180Z"),
                Tint(A, 0.6, "M18 38L108 38L108 44L18 44ZM60 108L74 108L74 112L60 112ZM18 100L24 100L24 172L18 172Z"),
                Tint(A, -0.45, "M18 170L108 170L108 178L18 178ZM82 82L108 82L108 90L82 90Z"),
                Sym(A, LIT, "M0 -26C12 -22 22 -10 20 0L20 12L0 12"),
            ],
            foot: &[
                // Quatrefoil bow.
                Sym(A, CYL, "M0 -262L24 -262L28 -246L24 -230L30 -214L22 -200L0 -200"),
                Rod(A, 25.0, "M0 -196C-34 -196 -48 -168 -36 -146C-62 -164 -92 -140 -92 -110C-92 -80 -62 -56 -36 -74C-48 -52 -34 -18 0 -18C34 -18 48 -52 36 -74C62 -56 92 -80 92 -110C92 -140 62 -164 36 -146C48 -168 34 -196 0 -196Z"),
                Dots(A, 15.0, &[(-46.0, -156.0), (46.0, -156.0), (-46.0, -64.0), (46.0, -64.0)]),
            ],
            shaft: 32.0,
            wood: false,
            from: 0.0,
            to: 250.0,
        },
        "crosier" => Long { wood: false, from: 262.0, ..staff },
        "cross_patriarchal" | "cross_double" => Long {
            head: &[
                Sym(A, LIT, DOUBLE_ENDS),
                Tint(A, 0.55, "M-8 6L-3 6L-3 250L-8 250ZM-58 40C-42 48 -26 50 -8 50L-8 54L-58 54ZM-102 106C-70 118 -40 120 -8 121L-8 126L-102 126Z"),
                Dots(C, 11.0, &[(0.0, 126.0), (0.0, 56.0)]),
                Sym(B, BALL, "M0 226C26 226 34 238 34 250C34 264 24 274 0 274"),
            ],
            wood: false,
            from: 250.0,
            ..staff
        },
        "cross_latin" | "cross_calvary" => Long {
            head: &[
                Sym(A, LIT, CROSS_ENDS),
                Tint(A, 0.55, "M-9 6L-3 6L-3 240L-9 240ZM-84 50C-58 60 -34 64 -9 64L-9 69L-84 69Z"),
                Dots(C, 12.0, &[(0.0, 70.0)]),
                Sym(B, BALL, "M0 216C26 216 34 228 34 240C34 254 24 264 0 264"),
            ],
            wood: false,
            from: 240.0,
            ..staff
        },
        "spear" | "lance_head" => Long {
            head: &[
                Sym(A, LIT, "M0 0C16 44 44 88 40 128C36 156 18 166 14 188L0 188"),
                Tint(A, -0.42, "M1 12L1 186L12 186C16 162 32 152 36 128C38 90 14 50 1 12Z"),
                Line(A, 0.8, "M0 20L0 186"),
                Sym(B, CYL, "M0 184L18 184L20 196L16 204L16 236L20 244L0 244"),
            ],
            from: 220.0,
            ..staff
        },
        "axe" | "battle_axe" => Long {
            head: &[
                Sym(A, LIT, "M0 0C8 24 14 50 12 84L0 84"),
                Fill(A, LIT, "M12 84C52 76 92 52 124 18C160 66 160 176 124 226C96 188 54 164 12 160Z"),
                Tint(A, 0.65, "M122 26C150 72 150 170 122 218C134 168 134 76 122 26Z"),
                Line(A, 0.8, "M106 42C128 84 128 160 106 202"),
                Fill(A, LIT, "M-12 96C-40 92 -64 98 -96 120C-64 128 -40 140 -12 148Z"),
                Sym(B, CYL, "M0 78L20 78L20 168L0 168"),
                Dots(B, 7.0, &[(0.0, 100.0), (0.0, 146.0)]),
            ],
            from: 20.0,
            ..staff
        },
        "anchor" => Long {
            head: &[
                Rod(A, 15.0, "M0 -8C-26 -8 -40 12 -40 30C-40 50 -24 66 0 66C24 66 40 50 40 30C40 12 26 -8 0 -8Z"),
                Sym(C, BAR, "M0 92L96 96C122 98 124 130 96 130L0 134"),
                Fill2(B, CYL, "M60 90L76 90L76 136L60 136Z"),
            ],
            foot: &[
                Sym(A, LIT, "M0 0C-14 -8 -20 -20 -24 -36C-84 -48 -134 -88 -150 -150L-184 -138C-176 -172 -160 -204 -132 -232C-116 -198 -104 -176 -100 -146L-122 -152C-104 -104 -64 -78 -18 -74L-18 -120L0 -120"),
                Tint(A, 0.5, "M-146 -152C-130 -96 -84 -56 -22 -46L-22 -40C-88 -52 -134 -96 -148 -146Z"),
                Tint(A, -0.4, "M24 -68C66 -76 104 -106 118 -146L112 -150C98 -108 62 -82 22 -78Z"),
            ],
            shaft: 36.0,
            wood: false,
            from: 60.0,
            to: 100.0,
        },
        "arrow" => Long {
            head: &[Sym(A, LIT, "M0 0C10 34 32 72 48 104L16 92L12 120L0 120"), Tint(A, -0.42, "M1 12L1 118L10 118L14 90L42 100C26 72 10 40 1 12Z")],
            foot: &[
                Sym(B, LIT, "M0 -210C10 -214 34 -224 52 -244L52 -58C34 -38 14 -24 0 -10"),
                Line2(B, 0.8, "M6 -190L50 -212M6 -164L50 -186M6 -138L50 -160M6 -112L50 -134M6 -86L50 -108M6 -60L50 -82"),
                Rod(C, 15.0, "M0 -240L0 0"),
            ],
            shaft: 15.0,
            to: 200.0,
            from: 90.0,
            ..staff
        },
        "trident" => Long {
            head: &[
                Sym(A, LIT, "M0 0C8 24 22 48 30 66L12 60L12 176C40 172 60 150 60 116L60 78L42 86C54 62 66 38 72 12C82 38 94 62 104 86L84 78L84 118C82 166 50 198 14 204L14 224L0 224"),
                Tint(A, 0.55, "M-9 60L-3 60L-3 220L-9 220ZM-80 82L-76 82L-76 120C-74 156 -50 184 -14 192L-14 197C-54 190 -80 160 -80 118Z"),
                Sym(B, BALL, "M0 206C24 206 30 218 30 230C30 242 22 250 0 250"),
            ],
            from: 230.0,
            ..staff
        },
        "mace" | "sceptre" => Long { head: &[], foot: &[], ..staff },
        _ => return None,
    })
}

/// Whether a charge is drawn as one of these when it stands behind the shield.
pub fn is_long(charge: &str) -> bool {
    spec(charge).is_some()
}

/// Draws the object when it is one of [`LONG_IDS`], `len` thousandths long; false otherwise.
pub fn draw(a: &mut Art, f: &Figurine, len: f64) -> bool {
    let Some(s) = spec(&f.charge) else { return false };
    let main = a.metal_fill(&f.fill);
    let trim = a.metal(f.second.unwrap_or("or".into()));
    let third = a.dye(f.third.unwrap_or(match f.charge.as_str() {
        "anchor" | "arrow" => "brunatre",
        _ => "gules",
    }.into()));
    let wood = a.dye("brunatre".into());
    let m = a.mats(main.clone(), trim.clone(), third.clone());
    match f.charge.as_str() {
        "sword" => blade(a, &main, len - 222.0),
        "crosier" => {
            shaft(a, &s, &main, len);
            crook(a, &main, &trim);
        }
        "mace" => baton(a, &third, &trim, len),
        "sceptre" => {
            a.rod(&pd(&format!("M0 150L0 {}", len - 30.0)), &main, 24.0);
            a.with(Affine::translate((0.0, 212.0)), |a| a.play(super::hardware::finial("fleur_de_lis"), &m));
            for y in [186.0, len * 0.5, len - 60.0] {
                a.fill(&ellipse(0.0, y, 24.0, 17.0), &trim, BALL);
            }
            a.bead(0.0, len - 18.0, 20.0, &trim);
        }
        _ => shaft(a, &s, if s.wood { &wood } else { &main }, len),
    }
    a.play(s.head, &m);
    a.with(Affine::translate((0.0, len)), |a| a.play(s.foot, &m));
    true
}

fn shaft(a: &mut Art, s: &Long, m: &Mat, len: f64) {
    if len - s.to > s.from {
        a.rod(&pd(&format!("M0 {}L0 {}", s.from, len - s.to)), m, s.shaft);
    }
}

/// Tapering double-edged blade with a fuller, its point up.
fn blade(a: &mut Art, m: &Mat, len: f64) {
    let len = len.max(120.0);
    a.fill(&sym(&format!("M0 0C12 26 23 58 25 96L30 {len}L0 {len}")), m, FLAT);
    a.tint(&pd(&format!("M0 6C11 30 21 60 23 98L28 {len}L0 {len}Z")), m, -0.38);
    a.tint(&pd(&format!("M-2 14C-12 36 -19 62 -20 98L-25 {len}L-18 {len}L-13 98C-12 66 -8 40 -2 14Z")), m, 0.6);
    let top = 0.3 * len;
    a.ink(&sliver((0.0, top), (-3.0, 0.5 * len), (-3.0, 0.8 * len), (0.0, len), 7.0), m);
}

/// Scrolled head of a crosier with crockets along its back and a flower inside.
fn crook(a: &mut Art, m: &Mat, trim: &Mat) {
    let s = Spine::grow(Point::new(0.0, 262.0), -90.0, 560.0, &[0.0, 40.0, 260.0, 620.0, 1250.0]);
    for i in 0..7 {
        let u = 0.20 + 0.075 * i as f64;
        a.with(s.frame(u) * Affine::translate((0.0, -14.0)) * Affine::scale(0.9 - 0.06 * i as f64), |a| {
            a.fill(&pd("M-10 4C-14 -14 -2 -24 12 -30C8 -20 12 -16 22 -18C20 -6 14 2 8 4Z"), trim, LIT);
        });
    }
    a.fill(&s.swell(|u| 17.0 * (1.0 - 0.62 * u)), m, LIT);
    a.tint(&s.swell(|u| 5.0 * (1.0 - 0.62 * u)), m, 0.5);
    let end = s.point(1.0);
    a.with(Affine::translate(end.to_vec2()) * Affine::scale(0.52), |a| {
        for i in 0..5 {
            a.fill(&(Affine::rotate((72.0 * i as f64).to_radians()) * pd("M0 0C-22 -8 -30 -30 -16 -46C-8 -54 8 -54 16 -46C30 -30 22 -8 0 0Z")), trim, LIT);
        }
        a.bead(0.0, 0.0, 12.0, m);
    });
    let m = a.mats(trim.clone(), m.clone(), m.clone());
    a.play(&[Sym(A, BALL, "M0 238C32 238 42 252 42 266C42 282 32 296 0 296"), Sym(A, CYL, "M0 292L22 292L20 316L0 316"), Line2(A, 0.9, "M10 240C18 254 18 280 10 294M26 244C36 256 36 278 26 290")], &m);
}

/// Marshal's baton: velvet sown with stars between chased caps.
fn baton(a: &mut Art, velvet: &Mat, m: &Mat, len: f64) {
    a.fill(&rect(-32.0, 40.0, 32.0, len - 40.0), velvet, FLAT);
    a.tint(&rect(10.0, 40.0, 32.0, len - 40.0), velvet, -0.42);
    a.tint(&rect(-22.0, 40.0, -13.0, len - 40.0), velvet, 0.4);
    let n = (len / 74.0).clamp(3.0, 60.0) as usize;
    for i in 1..n {
        let y = 60.0 + (len - 120.0) * i as f64 / n as f64;
        let x = if i % 2 == 0 { -12.0 } else { 12.0 };
        a.face(&(Affine::translate((x, y)) * pd("M0 -12L3.500 -4L12 -3.500L5.500 2L7.500 10L0 5.500L-7.500 10L-5.500 2L-12 -3.500L-3.500 -4Z")), m, FLAT);
    }
    for (y, flip) in [(0.0, 1.0), (len, -1.0)] {
        a.with(Affine::translate((0.0, y)) * Affine::scale_non_uniform(1.0, flip), |a| {
            a.fill(&sym("M0 -10C22 -10 34 -4 36 6L38 60C38 66 34 70 28 70L0 70"), m, CYL);
            a.line(&pd("M-37 14L37 14M-37 56L37 56M-26 20L-14 50L-2 20L10 50L22 20L32 46"), m, 0.8);
        });
    }
}
