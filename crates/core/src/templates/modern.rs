//! Crests, seals, patches, signs and marks with lettering, all for invented bodies.

use super::Row;
use crate::model::*;
use crate::Ink;

pub const LIST: &[Row] = &[
    ("club_northgate", "Northgate United", "football soccer club crest stripes", northgate),
    ("club_harbour", "Harbour City FC", "football soccer club crest anchor", harbour),
    ("club_montaluz", "Real Montaluz", "football soccer club crest crown monogram", montaluz),
    ("club_ravens", "Redwater Ravens", "football rugby club crest bird", ravens),
    ("club_wolves", "Nordheim Wolves", "ice hockey club crest sport", wolves),
    ("club_rowing", "Saint Aldric Rowing Club", "oars boat club crest", rowing),
    ("club_cycling", "Col d'Or Cycling", "bicycle velo club mountain", cycling),
    ("club_chess", "The Rook Society", "chess club", chess),
    ("seal_university", "University of Elmsworth", "college seal academic book", university),
    ("seal_sciences", "Institute of Natural Sciences", "research seal academic atom", sciences),
    ("seal_law", "Inn of Justice", "law court scales seal wax", law),
    ("seal_music", "Conservatory of Saint Cecilia", "music lyre school seal", music),
    ("city_ravensmouth", "City Seal of Ravensmouth", "town bridge river municipal", city),
    ("city_fire", "Fire and Rescue", "firefighter axes emergency department", fire),
    ("city_sheriff", "County Sheriff", "police star badge law", sheriff),
    ("city_ranger", "Park Ranger", "forest national park arrowhead", ranger),
    ("patch_mission", "Aurora IV mission", "space rocket mission patch astronaut", mission),
    ("patch_squadron", "Night Owls Squadron", "air force military patch owl", squadron),
    ("patch_submarine", "Submarine Narwhal", "navy military dolphins patch", submarine),
    ("patch_mountain", "Mountain Rescue", "alpine rescue team patch", mountain_rescue),
    ("patch_polar", "Polar Expedition", "arctic antarctic research patch compass", polar),
    ("scout_oakwood", "Oakwood Scouts", "scout troop acorn badge", oakwood),
    ("scout_campfire", "Campfire badge", "scout merit badge fire", || merit("Campfire badge", "gules", "fire", "or")),
    ("scout_navigator", "Navigator badge", "scout merit badge compass", || merit("Navigator badge", "azure", "compass_rose", "argent")),
    ("scout_naturalist", "Naturalist badge", "scout merit badge leaf", || merit("Naturalist badge", "vert", "butterfly", "or")),
    ("guild_smiths", "Guild of Smiths", "anvil hammer craft trade sign", smiths),
    ("guild_bakers", "Guild of Bakers", "pretzel wheat craft bread sign", bakers),
    ("tavern_hind", "The White Hart", "pub tavern inn sign stag", white_hart),
    ("tavern_swan", "The Black Swan", "pub tavern inn sign bird", black_swan),
    ("tavern_keys", "The Crossed Keys", "pub tavern inn sign", crossed_keys),
    ("mark_brewery", "Copper Kettle Brewery", "beer hops label company", brewery),
    ("mark_coffee", "Meridian Coffee", "roasters stamp company label", coffee),
    ("mark_railway", "Great Western Vale Railway", "train locomotive company", railway),
    ("mark_bakery", "Honeycomb and Daughters", "bee honey shop company", honey),
    ("mark_motors", "Falcon Motor Company", "car wings badge company", motors),
    ("mark_barber", "Fig and Razor", "barber scissors shop company", barber),
    ("mark_diner", "Moonlight Diner", "neon sign restaurant", diner),
];

/// A round design has its edge at 0.5; lettering stands on this radius.
const BASELINE: f64 = 0.38;

fn hex(rgb: u32) -> Ink {
    super::build::hex(rgb)
}

fn disc(radius: f64, ink: impl Into<Ink>) -> Layer {
    Layer::ordinary("sun_disc", ink.into()).ord(|o| o.size = radius / 0.3)
}

fn charge(id: &str, ink: impl Into<Ink>, x: f64, y: f64, size: f64) -> Layer {
    Layer::charge(id, ink.into()).at(x, y, size)
}

fn second(l: Layer, ink: impl Into<Ink>) -> Layer {
    let ink = ink.into();
    l.grp(|g| g.second = Some(ink))
}

fn many(id: &str, ink: impl Into<Ink>, kind: &str, count: u32, item: f64) -> Layer {
    Layer::charge(id, ink.into()).grp(|g| {
        g.arrangement = Arrangement::of(kind, count);
        g.arrangement.item = item;
    })
}

fn text(s: &str, font: &str, ink: impl Into<Ink>, x: f64, y: f64, cap: f64) -> Layer {
    Layer::text(s, ink.into()).at(x, y, cap).txt(|t| {
        t.font = font.into();
        t.tracking = 0.04;
    })
}

fn bent(l: Layer, path: &str, bend: f64) -> Layer {
    l.txt(|t| {
        t.path = path.into();
        t.bend = bend;
    })
}

fn tracked(l: Layer, em: f64) -> Layer {
    l.txt(|t| t.tracking = em)
}

/// Lettering round the upper or lower half of a circle.
fn around(s: &str, font: &str, ink: impl Into<Ink>, cap: f64, side: &str) -> Layer {
    // Different capitals stay centred in the ring.
    let radius = BASELINE + (0.066 - cap) / 2.0;
    tracked(bent(text(s, font, ink, 0.5, 0.5, cap), side, radius), 0.1)
}

struct Ring<'a> {
    band: Ink,
    line: Ink,
    middle: Ink,
    letters: Ink,
    font: &'a str,
    cap: f64,
}

impl Ring<'_> {
    /// A lettered band round an empty middle.
    fn coat(&self, top: &str, bottom: &str) -> Coat {
        let mut c = Coat::plain(self.band).with(disc(0.345, self.line)).with(disc(0.333, self.middle));
        c = c.with(around(top, self.font, self.letters, self.cap, "circle_top"));
        if !bottom.is_empty() {
            c = c.with(around(bottom, self.font, self.letters, self.cap, "circle_bottom"));
        }
        c
    }

    /// Small stars between the two lines of lettering.
    fn starred(&self, coat: Coat) -> Coat {
        [0.088, 0.912].iter().fold(coat, |c, &x| c.with(charge("star", self.letters, x, 0.5, 0.045)))
    }
}

fn styled(name: &str, shape: &str, style: &str, coat: Coat) -> Document {
    let mut d = Document::new(name, shape, coat);
    d.style.kind = style.into();
    d
}

fn ink(s: &str) -> Ink {
    s.into()
}

// ---- Clubs ----

fn northgate() -> Document {
    let (red, cream) = (hex(0xb5202c), hex(0xf6f0e2));
    let coat = Coat::striped("paly", 7, vec![red.into(), cream.into()])
        .with(Layer::ordinary("chief", hex(0x16181d)).ord(|o| o.size = 1.24))
        .with(tracked(text("NORTHGATE", "oswald", cream, 0.5, 0.115, 0.1), 0.06))
        .with(text("UNITED", "oswald", hex(0xd9a441), 0.5, 0.232, 0.062).txt(|t| t.tracking = 0.35))
        .with(charge("roundel", hex(0x16181d), 0.5, 0.6, 0.45))
        .with(second(charge("football", cream, 0.5, 0.6, 0.375), hex(0x16181d)))
        .with(text("1894", "oswald", hex(0x16181d), 0.5, 0.895, 0.046));
    styled("Northgate United", "heater", "armorial", coat)
}

fn harbour() -> Document {
    let ring = Ring { band: hex(0x0e2a4d), line: hex(0xe9c46a), middle: hex(0x7fc4dd), letters: hex(0xf6f0e2), font: "bebas_neue", cap: 0.085 };
    let coat = ring
        .starred(ring.coat("HARBOUR CITY", "EST. 1902"))
        .with(charge("anchor", hex(0x0e2a4d), 0.5, 0.485, 0.5))
        .with(charge("roundel", hex(0x0e2a4d), 0.5, 0.535, 0.262))
        .with(second(charge("football", hex(0xf6f0e2), 0.5, 0.535, 0.24), hex(0x0e2a4d)));
    styled("Harbour City FC", "circle", "enamel", coat)
}

fn montaluz() -> Document {
    let coat = Coat::plain(hex(0xf7f2e6))
        .with(Layer::ordinary("bend", hex(0x4b2a86)).ord(|o| o.size = 1.0))
        .with(text("RM", "cinzel_black", hex(0xd9a441), 0.5, 0.5, 0.29).txt(|t| {
            t.tracking = -0.06;
            t.outline = Stroke { ink: hex(0x2a1650), width: 0.018 };
        }));
    let mut d = styled("Real Montaluz", "circle", "armorial", coat);
    d.achievement.crown = Some(Crown { kind: "royal".into(), cap: hex(0x4b2a86), ..Default::default() });
    d.achievement.motto = Some(Motto { text: "REAL MONTALUZ".into(), back: hex(0x4b2a86), ..Default::default() });
    d
}

fn ravens() -> Document {
    let (night, ice, fire) = (hex(0x15161a), hex(0xeef1f2), hex(0xc8102e));
    let coat = Coat::divided("per_bend_sinister", vec![fire.into(), hex(0x8f0d20).into()])
        .with(second(charge("raven", night, 0.5, 0.37, 0.7), ice))
        .with(Layer::ordinary("base", night).ord(|o| o.size = 1.0))
        .with(text("RAVENS", "anton", ice, 0.5, 0.775, 0.125))
        .with(tracked(text("REDWATER", "oswald", fire, 0.5, 0.885, 0.045), 0.2));
    styled("Redwater Ravens", "american", "bold_outline", coat)
}

fn wolves() -> Document {
    let (deep, ice, mid) = (hex(0x10233f), hex(0xeaf4fa), hex(0x4f9fce));
    let coat = Coat::plain(deep)
        .with(charge("roundel", mid, 0.5, 0.4, 0.62))
        .with(charge("wolf_head", ice, 0.5, 0.4, 0.52))
        .with(text("WOLVES", "graduate", ice, 0.5, 0.74, 0.13))
        .with(tracked(text("NORDHEIM", "graduate", mid, 0.5, 0.86, 0.05), 0.24));
    styled("Nordheim Wolves", "hexagon", "sticker", coat)
}

fn rowing() -> Document {
    let coat = Coat::divided("per_fess", vec![hex(0x1d5c4d).into(), ink("argent").into()])
        .with(Layer::ordinary("waves", hex(0x1d5c4d)).ord(|o| o.size = 0.8))
        .with(charge("paddles", "buff", 0.5, 0.42, 0.66));
    let mut d = styled("Saint Aldric Rowing Club", "english", "heraldic_print", coat);
    d.achievement.motto = Some(Motto { text: "SAINT ALDRIC ROWING CLUB".into(), back: hex(0x1d5c4d), ..Default::default() });
    d
}

fn cycling() -> Document {
    let coat = Coat::plain(hex(0xf0b429))
        .with(charge("peaks", hex(0x24445c), 0.5, 0.38, 0.56))
        .with(Layer::ordinary("fess", hex(0xb83a2b)).ord(|o| (o.size, o.offset) = (1.3, (0.0, 0.18))))
        .with(charge("bicycle", hex(0xf8efd8), 0.5, 0.68, 0.5))
        .with(tracked(bent(text("COL D'OR", "limelight", hex(0x24445c), 0.5, 0.5, 0.09), "circle_top", 0.345), 0.08));
    styled("Col d'Or Cycling", "circle", "travel_poster", coat)
}

fn chess() -> Document {
    let mut coat = Coat::divided("chequy", vec![hex(0x2b2320).into(), hex(0xe8dcc0).into()]);
    coat.division.count = 6;
    let coat = coat
        .with(disc(0.31, hex(0xc99a3b)))
        .with(disc(0.295, hex(0x2b2320)))
        .with(charge("chess_rook", hex(0xe8dcc0), 0.5, 0.47, 0.4));
    let mut d = styled("The Rook Society", "square", "armorial", coat);
    d.shape = Shape::of("octagon");
    d.achievement.motto = Some(Motto { text: "THE ROOK SOCIETY".into(), kind: "plaque".into(), scroll: hex(0xc99a3b), ..Default::default() });
    d
}

// ---- Seals ----

fn university() -> Document {
    let ring = Ring { band: ink("murrey"), line: ink("or"), middle: ink("argent"), letters: ink("or"), font: "cinzel", cap: 0.052 };
    let arms = Coat::plain("murrey")
        .with(Layer::ordinary("chief", "or").ord(|o| o.size = 0.9))
        .with(many("oak_leaf", "murrey", "in_chief", 3, 0.72))
        .with(second(charge("open_book", "argent", 0.5, 0.62, 0.62), "or"));
    let coat = ring
        .coat("UNIVERSITY OF ELMSWORTH", "MDCCLXII")
        .with(Layer::inset("heater", arms).at(0.5, 0.5, 0.46));
    styled("University of Elmsworth", "circle", "armorial", coat)
}

fn sciences() -> Document {
    let ring = Ring { band: hex(0x1b4f5c), line: hex(0xd9b45b), middle: hex(0x1b4f5c), letters: hex(0xf2e6c4), font: "marcellus", cap: 0.052 };
    let coat = ring
        .coat("INSTITUTE OF NATURAL SCIENCES", "OBSERVE AND MEASURE")
        .with(charge("atom", hex(0xf2e6c4), 0.5, 0.5, 0.56));
    styled("Institute of Natural Sciences", "circle", "engraving", coat)
}

fn law() -> Document {
    let ring = Ring { band: ink("gules"), line: ink("or"), middle: ink("gules"), letters: ink("or"), font: "cinzel", cap: 0.062 };
    let coat = ring
        .coat("SIGILLUM CURIAE", "INN OF JUSTICE")
        .with(charge("sword", "or", 0.5, 0.5, 0.56))
        .with(charge("scales", "or", 0.5, 0.49, 0.44));
    styled("Inn of Justice", "circle", "wax_seal", coat)
}

fn music() -> Document {
    let coat = Coat::plain(hex(0x2d2a55))
        .with(charge("lyre", hex(0xe4c06a), 0.5, 0.4, 0.42))
        .with(charge("wreath_laurel", hex(0xe4c06a), 0.5, 0.42, 0.68))
        .with(text("CONSERVATORY", "forum", hex(0xf2e8d2), 0.5, 0.76, 0.06))
        .with(text("OF SAINT CECILIA", "forum", hex(0xf2e8d2), 0.5, 0.835, 0.04));
    let mut d = styled("Conservatory of Saint Cecilia", "ellipse", "cameo", coat);
    d.shape.ratio = 0.8;
    d
}

// ---- City ----

fn city() -> Document {
    let ring = Ring { band: ink("azure"), line: ink("argent"), middle: ink("celeste"), letters: ink("argent"), font: "cormorant_sc", cap: 0.055 };
    let coat = ring
        .coat("CITY OF RAVENSMOUTH", "SINCE 1788")
        .with(second(charge("sun_rays", "or", 0.5, 0.33, 0.2), "or"))
        .with(charge("bridge", "argent", 0.5, 0.5, 0.52))
        .with(charge("waves", "azure", 0.5, 0.7, 0.4));
    let mut d = styled("City Seal of Ravensmouth", "circle", "armorial", coat);
    d.achievement.crown = Some(Crown { kind: "mural".into(), ..Default::default() });
    d
}

fn fire() -> Document {
    let coat = Coat::plain("gules")
        .with(disc(0.25, "or"))
        .with(disc(0.236, "sable"))
        .with(second(charge("crossed_axes", "argent", 0.5, 0.5, 0.3), "or"))
        .with(second(charge("flame", "or", 0.5, 0.47, 0.2), "gules"))
        .with(text("FIRE", "graduate", "argent", 0.5, 0.125, 0.085))
        .with(text("RESCUE", "graduate", "argent", 0.5, 0.875, 0.062))
        .with(charge("ladder", "or", 0.13, 0.5, 0.22))
        .with(charge("bugle_horn", "or", 0.87, 0.5, 0.17));
    styled("Fire and Rescue", "cross_badge", "enamel", coat)
}

fn sheriff() -> Document {
    let gold = hex(0xd6a437);
    let coat = Coat::plain(gold)
        .with(disc(0.235, hex(0x1d2b4a)))
        .with(disc(0.225, gold))
        .with(disc(0.15, hex(0x1d2b4a)))
        .with(charge("eagle_emblem", gold, 0.5, 0.5, 0.22))
        .with(bent(text("COUNTY", "graduate", hex(0x1d2b4a), 0.5, 0.5, 0.045), "circle_top", 0.165))
        .with(bent(text("SHERIFF", "graduate", hex(0x1d2b4a), 0.5, 0.5, 0.045), "circle_bottom", 0.165));
    styled("County Sheriff", "sheriff", "gold", coat)
}

fn ranger() -> Document {
    let (forest, sand) = (hex(0x23452f), hex(0xf1e3bd));
    let coat = Coat::plain(hex(0xd98c3a))
        .with(charge("roundel", hex(0xf6d27a), 0.68, 0.3, 0.2))
        .with(charge("peaks", hex(0x4d6f8c), 0.5, 0.4, 0.94))
        .with(Layer::ordinary("base", forest).ord(|o| o.size = 1.7))
        .with(charge("pine_tree", forest, 0.24, 0.46, 0.36))
        .with(charge("pine_tree", forest, 0.4, 0.5, 0.28))
        .with(charge("bison", sand, 0.66, 0.58, 0.26))
        .with(text("PARK", "rye", sand, 0.5, 0.8, 0.075))
        .with(text("RANGER", "rye", sand, 0.5, 0.89, 0.05));
    styled("Park Ranger", "arch", "patch", coat)
}

// ---- Patches ----

fn mission() -> Document {
    let (space, white) = (hex(0x0d1738), hex(0xf4f4f0));
    let ring = Ring { band: hex(0xc2382e), line: white, middle: space, letters: white, font: "michroma", cap: 0.05 };
    let coat = ring
        .coat("AURORA IV", "VEGA SOTO LIND")
        .with(charge("roundel", hex(0x3a86c8), 0.5, 0.67, 0.29))
        .with(charge("annulet", hex(0xf2b134), 0.5, 0.5, 0.5).grp(|g| {
            g.transform.stretch = 0.42;
            g.transform.rotate = 58.0;
            g.params.inner = Some(0.93);
        }))
        .with(second(charge("rocket", white, 0.5, 0.47, 0.44), hex(0xc2382e)).grp(|g| g.transform.rotate = -90.0));
    let sky = [(0.3, 0.36, 0.05), (0.38, 0.25, 0.03), (0.25, 0.52, 0.03), (0.72, 0.6, 0.045), (0.75, 0.42, 0.03), (0.52, 0.22, 0.04), (0.3, 0.66, 0.035)];
    let coat = sky.iter().fold(coat, |c, &(x, y, size)| c.with(charge("star", white, x, y, size)));
    styled("Aurora IV mission", "circle", "patch", coat)
}

fn squadron() -> Document {
    let (night, moon, steel) = (hex(0x1a2233), hex(0xf0d48a), hex(0xc9d3dc));
    let coat = Coat::plain(night)
        .with(charge("roundel", moon, 0.5, 0.45, 0.46))
        .with(second(charge("owl_displayed", steel, 0.5, 0.46, 0.64), moon))
        .with(Layer::ordinary("chief", hex(0x7d1f2b)).ord(|o| o.size = 0.78))
        .with(text("404 SQUADRON", "saira_stencil", steel, 0.5, 0.115, 0.068))
        .with(text("NIGHT OWLS", "saira_stencil", moon, 0.5, 0.73, 0.062));
    styled("Night Owls Squadron", "heater", "patch", coat)
}

fn submarine() -> Document {
    let gold = hex(0xd9ad4f);
    let ring = Ring { band: hex(0x11263f), line: gold, middle: hex(0x1f6b7a), letters: gold, font: "saira_stencil", cap: 0.058 };
    let coat = ring
        .coat("SUBMARINE NARWHAL", "SILENT BELOW")
        .with(charge("trident", gold, 0.5, 0.5, 0.58))
        .with(second(charge("dolphin", hex(0xdfe8ea), 0.35, 0.5, 0.26), gold))
        .with(second(charge("dolphin", hex(0xdfe8ea), 0.65, 0.5, 0.26).grp(|g| g.transform.flip_x = true), gold));
    styled("Submarine Narwhal", "circle", "bronze", coat)
}

fn mountain_rescue() -> Document {
    let coat = Coat::plain(hex(0xf2f4f4))
        .with(Layer::ordinary("bordure", hex(0xd0342c)).ord(|o| o.size = 0.7))
        .with(charge("peaks", hex(0x2f4b66), 0.5, 0.42, 0.66))
        .with(charge("cross_couped", hex(0xd0342c), 0.5, 0.26, 0.17))
        .with(text("MOUNTAIN", "oswald", hex(0x2f4b66), 0.5, 0.645, 0.078))
        .with(text("RESCUE", "oswald", hex(0xd0342c), 0.5, 0.75, 0.07));
    styled("Mountain Rescue", "police", "patch", coat)
}

fn polar() -> Document {
    let (ice, deep) = (hex(0xe8f2f6), hex(0x173a56));
    let coat = Coat::plain(deep)
        .with(second(charge("compass_rose", ice, 0.5, 0.5, 0.62), hex(0x6fb1cf)))
        .with(charge("bear_passant", hex(0xffffff), 0.5, 0.5, 0.5).grp(|g| g.outline = Stroke { ink: deep, width: 0.014 }))
        .with(tracked(bent(text("POLAR EXPEDITION", "jost", ice, 0.5, 0.5, 0.058), "circle_top", 0.4), 0.14))
        .with(tracked(bent(text("78 NORTH", "jost", ice, 0.5, 0.5, 0.058), "circle_bottom", 0.4), 0.14));
    styled("Polar Expedition", "circle", "patch", coat)
}

fn oakwood() -> Document {
    let (green, cream) = (hex(0x2f5d3a), hex(0xf3e7c4));
    let coat = Coat::plain(green)
        .with(charge("fleur_de_lis_slender", cream, 0.5, 0.45, 0.52))
        .with(second(charge("acorn", hex(0xd39a3c), 0.5, 0.43, 0.2), hex(0x7a4a22)))
        .with(bent(text("OAKWOOD", "graduate", cream, 0.5, 0.5, 0.07), "circle_top", 0.37))
        .with(bent(text("SCOUTS", "graduate", cream, 0.5, 0.5, 0.07), "circle_bottom", 0.37));
    styled("Oakwood Scouts", "circle", "patch", coat)
}

/// One symbol in a merrowed disc.
fn merit(name: &str, field: &str, id: &str, figure: &str) -> Document {
    let coat = Coat::plain(field)
        .with(disc(0.42, figure))
        .with(disc(0.4, field))
        .with(charge(id, figure, 0.5, 0.5, 0.6));
    styled(name, "circle", "patch", coat)
}

// ---- Guilds and taverns ----

fn smiths() -> Document {
    let coat = Coat::plain("sable")
        .with(Layer::ordinary("chevron", "argent").ord(|o| (o.size, o.offset) = (0.62, (0.0, 0.0))))
        .with(charge("claw_hammer", "argent", 0.25, 0.25, 0.32))
        .with(charge("pincers", "argent", 0.75, 0.25, 0.32))
        .with(charge("anvil", "or", 0.5, 0.74, 0.34));
    let mut d = styled("Guild of Smiths", "heater", "steel", coat);
    d.achievement.motto = Some(Motto { text: "GUILD OF SMITHS".into(), kind: "plaque".into(), ..Default::default() });
    d
}

fn bakers() -> Document {
    let coat = Coat::plain("gules")
        .with(second(charge("pretzel", "or", 0.5, 0.58, 0.48), "argent"))
        .with(charge("crown", "or", 0.5, 0.21, 0.24));
    let mut d = styled("Guild of Bakers", "circle", "armorial", coat);
    d.achievement.wreath = Some(Wreath { kind: "wheat".into(), fill: "or".into(), second: "or".into(), ..Default::default() });
    d.achievement.motto = Some(Motto { text: "GUILD OF BAKERS".into(), back: "gules".into(), ..Default::default() });
    d
}

/// A painted board: a picture above its name.
fn board(name: &str, shape: &str, style: &str, field: Ink, letters: Ink, figure: Layer, words: [&str; 2]) -> Document {
    let coat = Coat::plain(field)
        .with(figure)
        .with(text(words[0], "im_fell", letters, 0.5, 0.735, 0.05))
        .with(text(words[1], "almendra", letters, 0.5, 0.855, 0.105));
    let mut d = styled(name, shape, style, coat);
    d.shape.ratio = 0.78;
    d
}

fn white_hart() -> Document {
    let hart = second(charge("stag_lodged_regardant", "argent", 0.52, 0.39, 0.68), "or").grp(|g| g.third = Some("or".into()));
    board("The White Hart", "arch", "armorial", hex(0x24462f), ink("or"), hart, ["The", "White Hart"])
}

fn black_swan() -> Document {
    let swan = charge("swan_black", hex(0x1b1a1c), 0.5, 0.36, 0.62);
    board("The Black Swan", "tombstone", "wood", hex(0xe3cfa2), hex(0x2a1a10), swan, ["The", "Black Swan"])
}

fn crossed_keys() -> Document {
    let key = |flip: bool| {
        charge("key", "or", 0.5, 0.37, 0.78).grp(|g| {
            g.transform.flip_x = flip;
            g.transform.rotate = if flip { 45.0 } else { -45.0 };
        })
    };
    let field = Coat::plain(hex(0x7a1f1c))
        .with(key(false))
        .with(key(true))
        .with(text("The", "im_fell", "or", 0.5, 0.75, 0.045))
        .with(text("Crossed Keys", "almendra", "or", 0.5, 0.85, 0.068));
    styled("The Crossed Keys", "keystone", "oil", field)
}

// ---- Marks ----

fn brewery() -> Document {
    let (copper, cream, dark) = (hex(0xb5622a), hex(0xf4e6c8), hex(0x33201a));
    let coat = Coat::plain(cream)
        .with(Layer::ordinary("fess", dark).ord(|o| o.size = 0.92))
        .with(text("COPPER KETTLE", "alfa_slab", cream, 0.5, 0.5, 0.062))
        .with(charge("hops", hex(0x5d7a35), 0.5, 0.22, 0.26))
        .with(tracked(text("BREWERY", "oswald", copper, 0.5, 0.715, 0.07), 0.3))
        .with(text("SINCE 1871", "oswald", dark, 0.5, 0.82, 0.038));
    styled("Copper Kettle Brewery", "bottle_cap", "heraldic_print", coat)
}

fn coffee() -> Document {
    let ring = Ring { band: ink("sable"), line: ink("argent"), middle: ink("argent"), letters: ink("argent"), font: "alfa_slab", cap: 0.066 };
    let coat = ring
        .starred(ring.coat("MERIDIAN COFFEE", "SMALL BATCH"))
        .with(charge("coffee_beans", "sable", 0.5, 0.5, 0.4));
    styled("Meridian Coffee", "circle", "rubber_stamp", coat)
}

fn railway() -> Document {
    let gold = hex(0xd8a640);
    let ring = Ring { band: hex(0x1f4434), line: gold, middle: hex(0x7c2320), letters: gold, font: "playfair", cap: 0.054 };
    let coat = ring
        .starred(ring.coat("GREAT WESTERN VALE", "RAILWAY COMPANY"))
        .with(second(charge("steam_locomotive", gold, 0.5, 0.5, 0.5), hex(0x1f4434)));
    styled("Great Western Vale Railway", "circle", "armorial", coat)
}

fn honey() -> Document {
    let (honey, dark) = (hex(0xf2a93b), hex(0x3a2412));
    let coat = Coat::plain(honey)
        .with(second(charge("bee", dark, 0.5, 0.36, 0.42), hex(0xfff3d6)))
        .with(text("HONEYCOMB", "limelight", dark, 0.5, 0.66, 0.086))
        .with(text("& Daughters", "lobster", hex(0x8a4412), 0.5, 0.79, 0.075));
    styled("Honeycomb and Daughters", "hexagon", "risograph", coat)
}

fn motors() -> Document {
    let coat = Coat::plain(hex(0x8f1420))
        .with(text("FALCON", "michroma", "argent", 0.5, 0.45, 0.12));
    styled("Falcon Motor Company", "wings", "silver", coat)
}

fn barber() -> Document {
    let coat = Coat::plain(hex(0xf3ead6))
        .with(charge("scissors", hex(0x1d2a3a), 0.5, 0.36, 0.42))
        .with(text("FIG & RAZOR", "rye", hex(0xa8322a), 0.5, 0.68, 0.085))
        .with(tracked(text("BARBERS", "oswald", hex(0x1d2a3a), 0.5, 0.8, 0.045), 0.35));
    styled("Fig and Razor", "label_bracket", "woodcut", coat)
}

fn diner() -> Document {
    let coat = Coat::plain(hex(0x14101f))
        .with(charge("crescent", hex(0xffd45e), 0.5, 0.3, 0.36).grp(|g| g.transform.rotate = -60.0))
        .with(text("Moonlight", "lobster", hex(0xff4fa0), 0.5, 0.58, 0.17))
        .with(tracked(text("DINER", "audiowide", hex(0x4fe0ff), 0.5, 0.82, 0.095), 0.25));
    let mut d = styled("Moonlight Diner", "rounded_flag", "neon", coat);
    d.shape.ratio = 1.5;
    d
}
