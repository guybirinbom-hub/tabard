//! Flags of states, provinces and regions.

use super::build::*;
use super::national::union_jack;
use super::Row;
use crate::model::*;

const WHITE: u32 = 0xffffff;
const OLD_BLUE: u32 = 0x002868;
const OLD_RED: u32 = 0xbf0a30;

pub const LIST: &[Row] = &[
    ("region_alabama", "Alabama", "usa state saltire", || Cloth::new(6.0, 4.0, solid(WHITE)).saltire(0.68, hex(0xb10021)).done("Alabama")),
    ("region_alaska", "Alaska", "usa state big dipper stars", alaska),
    ("region_arizona", "Arizona", "usa state sunset rays star copper", arizona),
    ("region_basque", "Basque Country", "spain euskadi ikurrina", basque),
    ("region_catalonia", "Catalonia", "spain senyera stripes", catalonia),
    ("region_colorado", "Colorado", "usa state c", colorado),
    ("region_cornwall", "Cornwall", "england st piran cross", || Cloth::new(5.0, 3.0, solid(0x000000)).cross((2.5, 1.5), 0.6, hex(WHITE)).done("Cornwall")),
    ("region_flanders", "Flanders", "belgium lion vlaanderen", flanders),
    ("region_hawaii", "Hawaii", "usa state union jack stripes", hawaii),
    ("region_maryland", "Maryland", "usa state calvert crossland counterchanged", maryland),
    ("region_new_mexico", "New Mexico", "usa state zia sun", new_mexico),
    ("region_nova_scotia", "Nova Scotia", "canada saltire lion", nova_scotia),
    ("region_ohio", "Ohio", "usa state burgee stars", ohio),
    ("region_quebec", "Quebec", "canada fleur-de-lis cross", quebec),
    ("region_south_carolina", "South Carolina", "usa state palmetto crescent", south_carolina),
    ("region_tennessee", "Tennessee", "usa state three stars", tennessee),
    ("region_texas", "Texas", "usa state lone star republic", texas),
    ("region_washington_dc", "Washington, D.C.", "usa district stars bars", washington_dc),
];

fn alaska() -> Document {
    let gold = hex(0xffb612);
    let dipper = [(229.0, 396.0), (396.0, 458.0), (479.0, 547.0), (563.0, 640.0), (813.0, 729.0), (552.0, 771.0), (740.0, 833.0)];
    let sky = Cloth::new(1416.0, 1000.0, solid(0x0f204b)).star(star5(52.0), (1158.0, 182.0), 0.0, gold);
    dipper.iter().fold(sky, |c, &p| c.star(star5(31.0), p, 0.0, gold)).done("Alaska")
}

fn arizona() -> Document {
    let mut c = Cloth::new(576.0, 384.0, fesses(&[(1.0, OLD_RED), (1.0, OLD_BLUE)]));
    for side in [1.0, -1.0] {
        for ray in [[(288.0, -147.0), (288.0, -67.0)], [(139.0, -192.0), (222.0, -192.0)], [(27.0, -192.0), (75.0, -192.0)]] {
            let at = |(x, y): (f64, f64)| (288.0 + side * x, 192.0 + y);
            c = c.poly(&[at(ray[0]), at(ray[1]), (288.0, 192.0)], hex(0xfed700));
        }
    }
    c.star(star5(106.0), (288.0, 202.0), 0.0, hex(0xce5c17)).done("Arizona")
}

fn basque() -> Document {
    Cloth::new(50.0, 28.0, solid(0xd52b1e))
        .saltire(4.3, hex(0x009b48))
        .cross((25.0, 14.0), 4.3, hex(WHITE))
        .done("Basque Country")
}

fn catalonia() -> Document {
    let coat = Coat::striped("barry", 9, vec![hex(0xfcdd09).into(), hex(0xda121a).into()]);
    Cloth::new(3.0, 2.0, coat).done("Catalonia")
}

fn colorado() -> Document {
    // The letter's opening is cut by lines from a point left of the middle of the disc.
    let mut c = arc((760.0, 600.0), 400.0, 112.0, 428.0);
    c.push((760.0, 600.0));
    Cloth::new(1800.0, 1200.0, fesses(&[(1.0, OLD_BLUE), (1.0, WHITE), (1.0, OLD_BLUE)]))
        .poly(&c, hex(OLD_RED))
        .disc((760.0, 600.0), 200.0, hex(0xffd700))
        .done("Colorado")
}

fn flanders() -> Document {
    Cloth::new(3.0, 2.0, solid(0xffe600))
        .charge("lion_rampant", (1.5, 1.0), 1.82, hex(0x101010), |g| (g.second, g.third) = (Some(hex(0xd8171b)), Some(hex(0xd8171b))))
        .done("Flanders")
}

fn hawaii() -> Document {
    let coat = Coat::striped("barry", 8, [WHITE, 0xc8102e, 0x012169].map(|c| hex(c).into()).to_vec());
    Cloth::new(48.0, 24.0, coat).inset((0.0, 0.0), (21.0, 12.0), union_jack(0x012169)).done("Hawaii")
}

fn maryland() -> Document {
    let calvert = || {
        Coat::striped("paly", 6, vec![hex(0xeaaa00).into(), hex(0x000000).into()])
            .with(Layer::ordinary("bend", hex(0)).ord(|o| {
                o.counterchanged = true;
                o.size = 1.2;
            }))
    };
    let crossland = || {
        Coat::divided("quarterly", [WHITE, 0x9d2235, 0x9d2235, WHITE].map(|c| hex(c).into()).to_vec())
            .with(Layer::charge("cross_bottony", hex(0)).at(0.5, 0.5, 0.92).grp(|g| {
                g.counterchanged = true;
                g.transform.stretch = 1.5;
            }))
    };
    Cloth::new(36.0, 24.0, solid(WHITE))
        .inset((0.0, 0.0), (18.0, 12.0), calvert())
        .inset((18.0, 0.0), (36.0, 12.0), crossland())
        .inset((0.0, 12.0), (18.0, 24.0), crossland())
        .inset((18.0, 12.0), (36.0, 24.0), calvert())
        .done("Maryland")
}

fn new_mexico() -> Document {
    let red = hex(OLD_RED);
    let mut c = Cloth::new(1200.0, 800.0, solid(0xffd700));
    for (long, off) in [(165.8, 38.28), (199.9, 12.75), (199.9, -12.75), (165.8, -38.28)] {
        c = c
            .stroke(&[(600.0 - long, 400.0 + off), (600.0 + long, 400.0 + off)], false, 17.0, red)
            .stroke(&[(600.0 + off, 400.0 - long), (600.0 + off, 400.0 + long)], false, 17.0, red);
    }
    c.disc((600.0, 400.0), 69.6, red).disc((600.0, 400.0), 59.0, hex(0xffd700)).done("New Mexico")
}

fn nova_scotia() -> Document {
    let arms = Coat::plain(hex(0xf6d04d))
        .with(Layer::ordinary("tressure_flory", hex(0xc60c30)))
        .with(Layer::charge("lion_scottish", hex(0xc60c30)).at(0.5, 0.46, 0.68));
    let mut shield = Inset { shape: Shape::of("heater"), coat: Box::new(arms), ..Default::default() };
    shield.transform.size = 0.56;
    shield.transform.y = 0.5;
    Cloth::new(2.0, 1.0, solid(WHITE))
        .saltire(0.2, hex(0x0047ba))
        .with(Layer::new(LayerKind::Inset(shield)))
        .done("Nova Scotia")
}

fn ohio() -> Document {
    let red = 0xc1133d;
    let hub = (4.944, 8.0);
    let c = Cloth::new(26.0, 16.0, solid(WHITE))
        .poly(&[(0.0, 0.0), (26.0, 3.0), (26.0, 5.0154), (0.0, 2.0154)], hex(red))
        .poly(&[(0.0, 16.0), (26.0, 13.0), (26.0, 10.9846), (0.0, 13.9846)], hex(red))
        .fess((7.0, 9.0), hex(red))
        .triangle(16.0, hex(0x001c5a))
        .disc(hub, 3.0, hex(WHITE))
        .disc(hub, 2.0, hex(red));
    // Seventeen stars around the O, measured clockwise from the fly with their distance.
    let half = [(63.43, 3.944), (92.58, 3.944), (121.72, 3.944), (112.07, 5.944), (131.37, 5.944), (150.86, 3.944)];
    let stars = half.iter().flat_map(|&(a, r)| [(a, r), (-a, r)]).chain([(180.0, 3.944), (0.0, 3.944), (0.0, 7.944), (9.65, 5.944), (-9.65, 5.944)]);
    let mut d = stars
        .fold(c, |c, (a, r)| {
            let (s, k) = f64::to_radians(a).sin_cos();
            c.star(star5(0.625), (hub.0 + r * k, hub.1 + r * s), 90.0 + a, hex(WHITE))
        })
        .done("Ohio");
    d.shape = Shape { ratio: 1.625, ..Shape::of("ohio_burgee") };
    d
}

fn quebec() -> Document {
    let c = Cloth::new(96.0, 64.0, solid(0x003da5)).cross((48.0, 32.0), 16.0, hex(WHITE));
    [(20.0, 12.0), (76.0, 12.0), (20.0, 52.0), (76.0, 52.0)]
        .iter()
        .fold(c, |c, &p| c.charge("fleur_de_lis", p, 16.0, hex(WHITE), |_| ()))
        .done("Quebec")
}

fn south_carolina() -> Document {
    Cloth::new(750.0, 500.0, solid(0x003366))
        .charge("palmetto", (378.0, 262.0), 355.0, hex(WHITE), |_| ())
        .poly(&crescent((118.0, 114.0), 75.0, (136.0, 98.0), 58.0), hex(WHITE))
        .done("South Carolina")
}

fn tennessee() -> Document {
    let hub = (111.0, 72.0);
    let c = Cloth::new(240.0, 144.0, pales(&[(222.0, 0xcc0000), (3.0, WHITE), (15.0, 0x002d65)]))
        .disc(hub, 39.0, hex(WHITE))
        .disc(hub, 36.0, hex(0x002d65));
    [18.0f64, 138.0, 258.0]
        .iter()
        .fold(c, |c, &turn| {
            let (s, k) = turn.to_radians().sin_cos();
            c.star(star5(17.0), (hub.0 - 18.5 * s, hub.1 + 18.5 * k), turn, hex(WHITE))
        })
        .done("Tennessee")
}

fn texas() -> Document {
    Cloth::new(1080.0, 720.0, fesses(&[(1.0, WHITE), (1.0, OLD_RED)]))
        .rect((0.0, 0.0), (360.0, 720.0), hex(OLD_BLUE))
        .star(star5(135.0), (180.0, 360.0), 0.0, hex(WHITE))
        .done("Texas")
}

fn washington_dc() -> Document {
    let red = 0xe81b39;
    let bands = [(3.0, WHITE), (2.0, red), (1.0, WHITE), (2.0, red), (2.0, WHITE)];
    let c = Cloth::new(800.0, 400.0, fesses(&bands));
    [200.0, 400.0, 600.0].iter().fold(c, |c, &x| c.star(star5(40.0), (x, 60.0), 0.0, hex(red))).done("Washington, D.C.")
}
