//! Flags of the past, of orders and of the sea.

use super::build::*;
use super::national::union_jack;
use super::Row;
use crate::model::*;

const WHITE: u32 = 0xffffff;
const NAVY: u32 = 0x012169;
const RED: u32 = 0xc8102e;

pub const LIST: &[Row] = &[
    ("old_betsy_ross", "Betsy Ross flag", "usa 1777 thirteen stars colonies", betsy_ross),
    ("old_grand_union", "Grand Union flag", "usa 1775 continental colours", grand_union),
    ("old_star_spangled", "Star-Spangled Banner", "usa 1814 fort mchenry fifteen stars", star_spangled),
    ("old_union_flag", "Union Flag of 1606", "britain king's colours scotland england", || Cloth::new(5.0, 3.0, first_union()).done("Union Flag of 1606")),
    ("old_red_ensign", "Red Ensign", "britain merchant navy maritime ship", || ensign("Red Ensign", 0xc8102e)),
    ("old_blue_ensign", "Blue Ensign", "britain maritime ship", || ensign("Blue Ensign", NAVY)),
    ("old_white_ensign", "White Ensign", "britain royal navy maritime ship", white_ensign),
    ("old_burgundy", "Cross of Burgundy", "spain empire tercios ragged saltire", burgundy),
    ("old_christ", "Order of Christ", "portugal caravel discoveries cross", order_of_christ),
    ("old_france", "Royal banner of France", "fleur-de-lis bourbon valois", france),
    ("old_oriflamme", "Oriflamme", "france saint denis battle standard", oriflamme),
    ("old_jerusalem", "Kingdom of Jerusalem", "crusader cross", jerusalem),
    ("old_hospitaller", "Knights Hospitaller", "malta st john order cross", hospitaller),
    ("old_templar", "Templar war banner", "beauseant order knights", templar),
    ("old_empire", "Imperial banner", "holy roman empire eagle germany", || beast("Imperial banner", (1.2, 1.0), 0xffce00, "eagle", 0x151515)),
    ("old_byzantium", "Double-headed eagle of Byzantium", "palaiologos empire constantinople", || beast("Double-headed eagle of Byzantium", (1.2, 1.0), 0xf0b323, "eagle_two_heads", 0x151515)),
    ("old_scotland", "Lion Rampant of Scotland", "royal banner tressure", scotland),
    ("old_kalmar", "Kalmar Union", "nordic cross denmark sweden norway", || Cloth::new(16.0, 11.0, solid(0xf5c400)).nordic(6.0, 2.0, hex(0xc8202f)).done("Kalmar Union")),
    ("old_dannebrog", "Danish naval ensign", "splitflag orlogsflag swallowtail denmark", dannebrog),
    ("old_sweden", "Swedish naval ensign", "three-tailed orlogsflagga sweden", swedish_ensign),
    ("old_lubeck", "Hanseatic Lubeck", "hansa trade ship pennant", lubeck),
    ("old_hamburg", "Hanseatic Hamburg", "hansa castle trade", || beast("Hanseatic Hamburg", (3.0, 2.0), 0xda121a, "castle", WHITE)),
    ("old_zurich", "Zurich war banner", "schwenkel swiss", zurich),
    ("old_kandy", "Kingdom of Kandy", "sri lanka ceylon lion", kandy),
    ("old_st_andrew", "St Andrew's ensign", "russia imperial navy 1712 saltire", || Cloth::new(3.0, 2.0, solid(WHITE)).saltire(0.2, hex(0x0a4ba3)).done("St Andrew's ensign")),
    ("old_jolly_roger", "Jolly Roger", "pirate skull crossbones black", jolly_roger),
    ("old_calico_jack", "Calico Jack's flag", "pirate rackham skull swords black", calico_jack),
    ("old_blackbeard", "Pirate captain's flag", "skull hourglass heart death pirate", pirate_captain),
    ("old_rainbow", "Rainbow flag", "pride 1979 gilbert baker lgbt", rainbow),
    ("old_chequered", "Chequered flag", "racing finish motorsport", chequered),
];

fn first_union() -> Coat {
    Cloth::new(5.0, 3.0, solid(0x1a4a9c))
        .saltire(0.52, hex(WHITE))
        .cross((2.5, 1.5), 0.8, hex(WHITE))
        .cross((2.5, 1.5), 0.6, hex(RED))
        .coat()
}

fn colonies(n: u32) -> Coat {
    Coat::striped("barry", n, vec![hex(0xb31942).into(), hex(WHITE).into()])
}

fn betsy_ross() -> Document {
    let (w, h) = (7.6, 70.0 / 13.0);
    let canton = Cloth::new(w, h, solid(0x0a3161)).stars_turned(star5(0.42), 13, (w / 2.0, h / 2.0), 2.02, hex(WHITE)).coat();
    Cloth::new(19.0, 10.0, colonies(13)).inset((0.0, 0.0), (w, h), canton).done("Betsy Ross flag")
}

fn grand_union() -> Document {
    let h = 70.0 / 13.0;
    Cloth::new(19.0, 10.0, colonies(13)).inset((0.0, 0.0), (h * 1.5, h), first_union()).done("Grand Union flag")
}

fn star_spangled() -> Document {
    // Five staggered lines of three stars; the canton stands on the eighth, white, stripe.
    let (w, h) = (8.0, 10.5 * 8.0 / 15.0);
    let mut canton = Cloth::new(w, h, solid(0x0a3161));
    for row in 0..5 {
        for col in 0..3 {
            let x = 1.05 + 2.36 * col as f64 + if row % 2 == 1 { 1.18 } else { 0.0 };
            canton = canton.star(star5(0.42), (x, h * (row as f64 + 0.85) / 5.6), 0.0, hex(WHITE));
        }
    }
    Cloth::new(16.0, 10.5, colonies(15)).inset((0.0, 0.0), (w, h), canton.coat()).done("Star-Spangled Banner")
}

fn ensign(name: &str, field: u32) -> Document {
    Cloth::new(60.0, 30.0, solid(field)).inset((0.0, 0.0), (30.0, 15.0), union_jack(NAVY)).done(name)
}

fn white_ensign() -> Document {
    // The canton fills the quarter up to the cross.
    Cloth::new(60.0, 30.0, solid(WHITE))
        .cross((30.0, 15.0), 4.0, hex(RED))
        .inset((0.0, 0.0), (28.0, 13.0), union_jack(NAVY))
        .done("White Ensign")
}

fn burgundy() -> Document {
    Cloth::new(3.0, 2.0, solid(0xfaf6ea))
        .with(Layer::ordinary("saltire", hex(0xb8122a)).ord(|o| {
            o.size = 0.62;
            o.line = Line { kind: "raguly".into(), scale: 1.25, depth: 1.3 };
        }))
        .done("Cross of Burgundy")
}

fn order_of_christ() -> Document {
    Cloth::new(3.0, 2.0, solid(WHITE))
        .charge("cross_formy", (1.5, 1.0), 1.7, hex(0xc4122f), |_| ())
        .charge("cross_couped", (1.5, 1.0), 1.18, hex(WHITE), |g| g.params.inner = Some(0.16))
        .done("Order of Christ")
}

fn france() -> Document {
    Cloth::new(1.0, 1.0, Coat::plain(Fill::pattern("semy_de_lis", hex(0x1b3c8c), hex(0xf2c230)))).done("Royal banner of France")
}

fn oriflamme() -> Document {
    let coat = Coat::plain(Fill::pattern("estoilly", hex(0xb3161c), hex(0xf0b72f)));
    let mut d = Document::new("Oriflamme", "oriflamme", coat);
    d.achievement.hardware = Some(Hardware { pole: "side".into(), finial: "spear".into(), ..Default::default() });
    d
}

fn jerusalem() -> Document {
    Cloth::new(1.2, 1.0, solid(0xf6f1e3))
        .charge("cross_jerusalem", (0.6, 0.5), 0.8, hex(0xe0ab2f), |_| ())
        .done("Kingdom of Jerusalem")
}

fn hospitaller() -> Document {
    Cloth::new(1.4, 1.0, solid(0xb5141d))
        .charge("cross_maltese", (0.7, 0.5), 0.78, hex(0xf8f4ea), |_| ())
        .done("Knights Hospitaller")
}

fn templar() -> Document {
    let coat = Coat::striped("per_fess", 2, vec!["sable".into(), "argent".into()])
        .with(Layer::charge("cross_paty", "gules").at(0.5, 0.605, 0.32));
    let mut d = Document::new("Templar war banner", "gonfalon", coat);
    d.achievement.hardware = Some(Hardware { pole: "crossbar".into(), finial: "cross".into(), cords: true, ..Default::default() });
    d
}

/// One large figure on a plain field.
fn beast(name: &str, (w, h): (f64, f64), field: u32, charge: &str, ink: u32) -> Document {
    Cloth::new(w, h, solid(field)).charge(charge, (w / 2.0, h / 2.0), 0.88 * h, hex(ink), |_| ()).done(name)
}

fn scotland() -> Document {
    Cloth::new(5.0, 4.0, solid(0xfcd116))
        .with(Layer::ordinary("tressure_flory", hex(0xc8102e)))
        .charge("lion_scottish", (2.5, 1.98), 2.45, hex(0xc8102e), |g| (g.second, g.third) = (Some(hex(0x0a3a8c)), Some(hex(0x0a3a8c))))
        .done("Lion Rampant of Scotland")
}

/// Cuts tails into a flag that is finished otherwise.
fn tailed(mut d: Document, shape: &str) -> Document {
    d.shape.kind = shape.into();
    d
}

fn dannebrog() -> Document {
    let d = Cloth::new(107.0, 56.0, solid(0xa51526)).nordic(28.0, 8.0, hex(WHITE)).done("Danish naval ensign");
    tailed(d, "splittail")
}

fn swedish_ensign() -> Document {
    let d = Cloth::new(20.0, 10.0, solid(0x006aa7)).nordic(6.0, 2.0, hex(0xfecc02)).done("Swedish naval ensign");
    tailed(d, "nordic_tongue")
}

fn lubeck() -> Document {
    tailed(fesses_flag("Hanseatic Lubeck", 2.4, &[WHITE, 0xd2141e]), "pennon")
}

fn fesses_flag(name: &str, ratio: f64, stripes: &[u32]) -> Document {
    let list: Vec<_> = stripes.iter().map(|&s| (1.0, s)).collect();
    Cloth::new(ratio, 1.0, fesses(&list)).done(name)
}

fn zurich() -> Document {
    let coat = Coat::divided("per_bend", vec![hex(WHITE).into(), hex(0x1565ad).into()]);
    Document::new("Zurich war banner", "schwenkel", coat)
}

fn kandy() -> Document {
    let corner = |x: f64, y: f64| Layer::charge("lotus", hex(0xf2b632)).at(x, y, 0.13);
    Cloth::new(3.0, 2.0, solid(0x8d153a))
        .with(Layer::ordinary("bordure", hex(0xf2b632)).ord(|o| o.size = 0.4))
        .charge("lion_kandy", (1.5, 1.0), 1.5, hex(0xf2b632), |_| ())
        .with(corner(0.13, 0.19))
        .with(corner(0.87, 0.19))
        .with(corner(0.13, 0.81))
        .with(corner(0.87, 0.81))
        .done("Kingdom of Kandy")
}

const PITCH: u32 = 0x131113;
const BONE: u32 = 0xf4eddc;

fn jolly_roger() -> Document {
    Cloth::new(3.0, 2.0, solid(PITCH))
        .charge("crossed_bones", (1.5, 1.3), 1.25, hex(BONE), |_| ())
        .charge("skull", (1.5, 0.72), 1.0, hex(BONE), |_| ())
        .done("Jolly Roger")
}

fn calico_jack() -> Document {
    Cloth::new(3.0, 2.0, solid(PITCH))
        .charge("crossed_sabres", (1.5, 1.42), 1.05, hex(BONE), |_| ())
        .charge("skull", (1.5, 0.62), 0.9, hex(BONE), |_| ())
        .done("Calico Jack's flag")
}

fn pirate_captain() -> Document {
    Cloth::new(3.0, 2.0, solid(PITCH))
        .charge("hourglass", (0.68, 1.0), 1.0, hex(BONE), |g| g.second = Some(hex(0xb3161c)))
        .charge("skull", (1.5, 0.95), 1.15, hex(BONE), |_| ())
        .charge("heart", (2.32, 0.82), 0.52, hex(0xb3161c), |_| ())
        .poly(&[(2.32, 1.14), (2.4, 1.32), (2.32, 1.42), (2.24, 1.32)], hex(0xb3161c))
        .poly(&[(2.32, 1.48), (2.37, 1.59), (2.32, 1.65), (2.27, 1.59)], hex(0xb3161c))
        .done("Pirate captain's flag")
}

fn rainbow() -> Document {
    fesses_flag("Rainbow flag", 1.6, &[0xe40303, 0xff8c00, 0xffed00, 0x008026, 0x004dff, 0x750787])
}

fn chequered() -> Document {
    let mut coat = Coat::divided("chequy", vec![hex(0x141414).into(), hex(WHITE).into()]);
    coat.division.count = 8;
    Cloth::new(4.0, 3.0, coat).done("Chequered flag")
}
