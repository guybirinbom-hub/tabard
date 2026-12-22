//! The twenty-six letters of the International Code of Signals.

use super::build::*;
use super::Row;
use crate::model::*;

const RED: u32 = 0xc8102e;
const BLUE: u32 = 0x003f87;
const YELLOW: u32 = 0xffcd00;
const BLACK: u32 = 0x111111;
const WHITE: u32 = 0xffffff;

pub const LIST: &[Row] = &[
    ("signal_a", "A, Alfa", "signal maritime diver down", || tailed(pales(&[(1.0, WHITE), (1.0, BLUE)]), "A, Alfa")),
    ("signal_b", "B, Bravo", "signal maritime dangerous goods", || tailed(solid(RED), "B, Bravo")),
    ("signal_c", "C, Charlie", "signal maritime yes affirmative", || square("C, Charlie", fesses(&[(1.0, BLUE), (1.0, WHITE), (1.0, RED), (1.0, WHITE), (1.0, BLUE)]))),
    ("signal_d", "D, Delta", "signal maritime keep clear", || square("D, Delta", fesses(&[(1.0, YELLOW), (2.0, BLUE), (1.0, YELLOW)]))),
    ("signal_e", "E, Echo", "signal maritime starboard", || square("E, Echo", fesses(&[(1.0, BLUE), (1.0, RED)]))),
    ("signal_f", "F, Foxtrot", "signal maritime disabled diamond", foxtrot),
    ("signal_g", "G, Golf", "signal maritime pilot wanted", || square("G, Golf", Coat::striped("paly", 6, two(YELLOW, BLUE)))),
    ("signal_h", "H, Hotel", "signal maritime pilot on board", || square("H, Hotel", pales(&[(1.0, WHITE), (1.0, RED)]))),
    ("signal_i", "I, India", "signal maritime port", || field(YELLOW).disc((5.0, 5.0), 2.5, hex(BLACK)).done("I, India")),
    ("signal_j", "J, Juliett", "signal maritime fire", || square("J, Juliett", fesses(&[(1.0, BLUE), (1.0, WHITE), (1.0, BLUE)]))),
    ("signal_k", "K, Kilo", "signal maritime communicate", || square("K, Kilo", pales(&[(1.0, YELLOW), (1.0, BLUE)]))),
    ("signal_l", "L, Lima", "signal maritime stop", || square("L, Lima", Coat::divided("quarterly", four(YELLOW, BLACK, BLACK, YELLOW)))),
    ("signal_m", "M, Mike", "signal maritime stopped", || field(BLUE).saltire(2.0, hex(WHITE)).done("M, Mike")),
    ("signal_n", "N, November", "signal maritime no negative", november),
    ("signal_o", "O, Oscar", "signal maritime man overboard", || square("O, Oscar", Coat::divided("per_bend", two(RED, YELLOW)))),
    ("signal_p", "P, Papa", "signal maritime blue peter sail", || field(BLUE).rect((3.33, 3.33), (6.67, 6.67), hex(WHITE)).done("P, Papa")),
    ("signal_q", "Q, Quebec", "signal maritime quarantine healthy", || square("Q, Quebec", solid(YELLOW))),
    ("signal_r", "R, Romeo", "signal maritime cross", || field(RED).cross((5.0, 5.0), 2.0, hex(YELLOW)).done("R, Romeo")),
    ("signal_s", "S, Sierra", "signal maritime astern", || field(WHITE).rect((2.0, 2.0), (8.0, 8.0), hex(BLUE)).done("S, Sierra")),
    ("signal_t", "T, Tango", "signal maritime trawling", || square("T, Tango", pales(&[(1.0, RED), (1.0, WHITE), (1.0, BLUE)]))),
    ("signal_u", "U, Uniform", "signal maritime danger", || square("U, Uniform", Coat::divided("quarterly", four(RED, WHITE, WHITE, RED)))),
    ("signal_v", "V, Victor", "signal maritime assistance", || field(WHITE).saltire(2.0, hex(RED)).done("V, Victor")),
    ("signal_w", "W, Whiskey", "signal maritime medical", || field(BLUE).rect((2.0, 2.0), (8.0, 8.0), hex(WHITE)).rect((4.0, 4.0), (6.0, 6.0), hex(RED)).done("W, Whiskey")),
    ("signal_x", "X, X-ray", "signal maritime wait", || field(WHITE).cross((5.0, 5.0), 2.0, hex(BLUE)).done("X, X-ray")),
    ("signal_y", "Y, Yankee", "signal maritime dragging anchor", || square("Y, Yankee", Coat::striped("bendy_sinister", 10, two(YELLOW, RED)))),
    ("signal_z", "Z, Zulu", "signal maritime tug", || square("Z, Zulu", Coat::divided("per_saltire", four(YELLOW, BLACK, BLUE, RED)))),
];

fn two(a: u32, b: u32) -> Vec<Fill> {
    vec![hex(a).into(), hex(b).into()]
}

fn four(a: u32, b: u32, c: u32, d: u32) -> Vec<Fill> {
    [a, b, c, d].map(|x| hex(x).into()).to_vec()
}

/// A square of ten units.
fn field(ink: u32) -> Cloth {
    Cloth::new(10.0, 10.0, solid(ink))
}

fn square(name: &str, coat: Coat) -> Document {
    Cloth::new(10.0, 10.0, coat).done(name)
}

fn tailed(coat: Coat, name: &str) -> Document {
    let mut d = Document::new(name, "swallowtail", coat);
    d.shape.ratio = 1.2;
    d
}

fn foxtrot() -> Document {
    field(WHITE).poly(&[(5.0, 0.0), (10.0, 5.0), (5.0, 10.0), (0.0, 5.0)], hex(RED)).done("F, Foxtrot")
}

fn november() -> Document {
    let mut coat = Coat::divided("chequy", two(BLUE, WHITE));
    coat.division.count = 4;
    square("N, November", coat)
}
