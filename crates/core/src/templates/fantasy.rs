//! Realms, orders and fleets that never were.

use super::Row;
use crate::model::*;
use crate::Ink;

pub const LIST: &[Row] = &[
    ("fantasy_dragonreach", "Dragonreach", "kingdom dragon red scale throne", dragonreach),
    ("fantasy_sylvanthir", "Elven Court of Sylvanthir", "elf forest tree leaves", sylvanthir),
    ("fantasy_moon_elves", "Moon Elves of Ithrandel", "elf night crescent silver", moon_elves),
    ("fantasy_kharadum", "Dwarven Hold of Kharadum", "dwarf anvil hammer mountain steel", kharadum),
    ("fantasy_runestone", "The Rune Stone", "viking norse runes runic futhark raven odin memorial", runestone),
    ("fantasy_grashnak", "Grashnak Horde", "orc skull axes warband", grashnak),
    ("fantasy_winterhold", "Wardens of the North", "wolf snow winter kingdom", winterhold),
    ("fantasy_drowned", "The Drowned Court", "kraken octopus sea deep", drowned),
    ("fantasy_phoenix", "Phoenix Dynasty", "fire bird empire rebirth", phoenix),
    ("fantasy_necropolis", "Throne of Bones", "undead skeleton lich necromancer death", necropolis),
    ("fantasy_silver_stag", "Order of the Silver Stag", "knights forest order", silver_stag),
    ("fantasy_burning_blade", "Order of the Burning Blade", "paladin flame sword knights", burning_blade),
    ("fantasy_circle", "The Arcane Circle", "mage wizard magic eye sigil", arcane),
    ("fantasy_thieves", "Thieves' Guild", "rogue dagger key shadow", thieves),
    ("fantasy_alchemists", "Alchemists' College", "potion flask serpent guild", alchemists),
    ("fantasy_adventurers", "Dungeon Company", "adventurers d20 dice party role-playing", adventurers),
    ("fantasy_spider", "House of the Spider", "dark elf drow web poison", spider),
    ("fantasy_bearclaw", "Bearclaw Clan", "barbarian paw tribe", bearclaw),
    ("fantasy_centaurs", "Centaurs of the Plain", "bow herd tribe", centaurs),
    ("fantasy_minotaur", "Minotaur Legion", "bull labyrinth standard army", minotaur),
    ("fantasy_wyvern", "Wyvern Riders", "banner flying cavalry", wyvern),
    ("fantasy_airship", "Airship Guild", "steampunk zeppelin gear bronze", airship),
    ("fantasy_compact", "Terran Compact Fleet", "starfleet space science fiction federation", compact),
    ("fantasy_hegemony", "Orion Hegemony", "starfleet empire space science fiction", hegemony),
    ("fantasy_mars", "Free Mars Colony", "space settler red planet science fiction", mars),
    ("fantasy_corsairs", "Void Corsairs", "space pirates skull neon", corsairs),
    ("fantasy_vampires", "House Nocturne", "vampire bat rose gothic blood", nocturne),
    ("fantasy_pegasus", "Skyward Isles", "pegasus cloud kingdom", skyward),
    ("fantasy_sun_temple", "Temple of the Sun", "aztec desert pyramid priests", sun_temple),
];

fn hex(rgb: u32) -> Ink {
    super::build::hex(rgb)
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

fn band(kind: &str, ink: impl Into<Ink>, size: f64) -> Layer {
    Layer::ordinary(kind, ink.into()).ord(|o| o.size = size)
}

fn lined(l: Layer, line: &str) -> Layer {
    l.ord(|o| o.line.kind = line.into())
}

fn text(s: &str, font: &str, ink: impl Into<Ink>, x: f64, y: f64, cap: f64) -> Layer {
    Layer::text(s, ink.into()).at(x, y, cap).txt(|t| t.font = font.into())
}

fn round(s: &str, font: &str, ink: impl Into<Ink>, cap: f64, side: &str, radius: f64) -> Layer {
    text(s, font, ink, 0.5, 0.5, cap).txt(|t| {
        t.path = side.into();
        t.bend = radius;
        t.tracking = 0.1;
    })
}

fn styled(name: &str, shape: &str, style: &str, coat: Coat) -> Document {
    let mut d = Document::new(name, shape, coat);
    d.style.kind = style.into();
    d
}

fn motto(text: &str, font: &str, kind: &str, scroll: Ink, back: Ink, ink: Ink) -> Option<Motto> {
    Some(Motto { text: text.into(), font: font.into(), kind: kind.into(), scroll, back, ink, ..Default::default() })
}

/// Weapons crossed behind the shield.
fn crossed(mut d: Document, id: &str, ink: &str) -> Document {
    d.achievement.behind = Some(Behind { kind: "saltire".into(), figure: Figurine::new(id, ink) });
    d
}

/// A banner on its crossbar.
fn hung(mut d: Document, finial: &str) -> Document {
    d.achievement.hardware =
        Some(Hardware { pole: "crossbar".into(), finial: finial.into(), cords: true, fringe: true, ..Default::default() });
    d
}

fn dragonreach() -> Document {
    let coat = Coat::plain(Fill::pattern("scaly", "sable", hex(0x3a1414)))
        .with(second(charge("dragon_rampant", "gules", 0.5, 0.49, 0.88), "or"));
    let mut d = styled("Dragonreach", "dragon_scale", "armorial", coat);
    d.achievement = Achievement {
        crown: Some(Crown { kind: "ancient".into(), gems: "gules".into(), ..Default::default() }),
        behind: Some(Behind { kind: "saltire".into(), figure: Figurine::new("flamberge", "argent") }),
        motto: motto("WE KEEP THE FLAME", "metamorphous", "banderole", "sable".into(), "gules".into(), "or".into()),
        ..Default::default()
    };
    d
}

fn sylvanthir() -> Document {
    let leaf = hex(0xdfe7c2);
    let coat = Coat::plain(hex(0x1f4a37))
        .with(charge("tree", leaf, 0.5, 0.48, 0.82));
    let mut d = styled("Elven Court of Sylvanthir", "elven", "armorial", coat);
    d.achievement = Achievement {
        crown: Some(Crown { kind: "elven".into(), metal: "argent".into(), gems: "vert".into(), ..Default::default() }),
        supporters: Some(Supporters {
            dexter: Some(Figurine::new("stag_passant", "argent")),
            sinister: Some(Figurine::new("unicorn_rampant", "argent")),
        }),
        compartment: Some(Compartment { kind: "flowers".into(), fill: "vert".into(), second: "argent".into() }),
        motto: motto("Under Leaf and Star", "uncial_antiqua", "wave", "argent".into(), "vert".into(), hex(0x1f4a37)),
        ..Default::default()
    };
    d
}

fn moon_elves() -> Document {
    let silver = hex(0xdfe6f2);
    let coat = Coat::plain(hex(0x2b3f9c))
        .with(charge("crescent", silver, 0.5, 0.5, 0.66))
        .with(charge("star", silver, 0.5, 0.38, 0.17))
        .with(charge("star", silver, 0.28, 0.17, 0.06))
        .with(charge("star", silver, 0.72, 0.17, 0.06))
        .with(charge("star", silver, 0.5, 0.1, 0.05));
    styled("Moon Elves of Ithrandel", "vesica", "stained_glass", coat)
}

fn kharadum() -> Document {
    let coat = Coat::plain(hex(0x3b4048))
        .with(lined(band("chief", hex(0xb98a3a), 0.95), "embattled"))
        .with(many("mullet", hex(0x23262b), "in_chief", 3, 0.6))
        .with(charge("anvil", hex(0xd7dce2), 0.5, 0.74, 0.42))
        .with(charge("thor_hammer", hex(0xb98a3a), 0.5, 0.46, 0.34));
    let mut d = styled("Dwarven Hold of Kharadum", "dwarven", "steel", coat);
    d.achievement.motto = motto("STONE REMEMBERS", "metamorphous", "plaque", hex(0xb98a3a), "sable".into(), "sable".into());
    d
}

fn runestone() -> Document {
    let coat = Coat::plain("argent")
        .with(round("ulf raised this stone for his brother harald who went west ", "futhark", "gules", 0.1, "circle_full", 0.36).txt(|t| (t.tracking, t.between) = (0.04, "᛫".into())))
        .with(charge("drakkar", "gules", 0.5, 0.5, 0.46));
    styled("The Rune Stone", "round", "stone", coat)
}

fn grashnak() -> Document {
    let (bone, blood) = (hex(0xe4d6b4), hex(0x8c1c13));
    let coat = Coat::plain(hex(0x3f3a2a))
        .with(lined(band("pile", blood, 1.2), "indented"))
        .with(second(charge("skull", bone, 0.5, 0.44, 0.5), "sable"));
    crossed(styled("Grashnak Horde", "orcish", "leather", coat), "battle_axe", "cendree")
}

fn winterhold() -> Document {
    let coat = Coat::divided("per_chevron", vec![hex(0xdfe9ef).into(), hex(0x2f4c68).into()])
        .with(many("snowflake", hex(0x2f4c68), "in_chief", 2, 1.0).at(0.5, 0.5, 1.0))
        .with(charge("wolf_howl", hex(0xdfe9ef), 0.5, 0.67, 0.4));
    let mut d = styled("Wardens of the North", "kite", "armorial", coat);
    d.achievement = Achievement {
        helm: Some(Helm { kind: "norman".into(), torse_inks: ("argent".into(), "azure".into()), ..Default::default() }),
        mantling: Some(Mantling { kind: "cape".into(), outer: hex(0x2f4c68).into(), lining: Fill::pattern("ermine_plain", "argent", "sable"), ..Default::default() }),
        crest: Some(Crest { figure: Figurine::new("wolf_head_erased", "argent"), between: "antlers".into(), between_fill: None }),
        motto: motto("WE HOLD THE LONG NIGHT", "almendra", "strap", hex(0x2f4c68), "sable".into(), "argent".into()),
        ..Default::default()
    };
    d
}

fn drowned() -> Document {
    let (deep, foam) = (hex(0x0f3b45), hex(0xbfe0d6));
    let mut sea = Coat::divided("per_fess", vec![hex(0x9ec7c0).into(), deep.into()]);
    sea.division.line.kind = "wavy".into();
    let coat = sea
        .with(second(charge("octopus", hex(0x7b2f4e), 0.5, 0.54, 0.8), foam))
        .with(charge("crown_royal", "or", 0.5, 0.15, 0.24));
    crossed(styled("The Drowned Court", "renaissance", "armorial", coat), "trident", "or")
}

fn phoenix() -> Document {
    let coat = Coat::plain(Fill::Gradient { a: hex(0x7c1018), b: hex(0xe08a1e), angle: 90.0, radial: false })
        .with(second(charge("eagle", "or", 0.5, 0.36, 0.84), "gules"))
        .with(second(charge("fire", hex(0xf6c445), 0.5, 0.68, 0.4), "gules"));
    hung(styled("Phoenix Dynasty", "banner_swallowtail", "armorial", coat), "spear")
}

fn necropolis() -> Document {
    let bone = hex(0xe9e0c6);
    let coat = Coat::plain("sable")
        .with(lined(band("bordure", bone, 0.8), "thorny"))
        .with(second(charge("skull", bone, 0.5, 0.5, 0.52), "sable"))
        .with(second(charge("crown", "or", 0.5, 0.2, 0.4), hex(0x4aa564)));
    let mut d = crossed(styled("Throne of Bones", "gothic", "armorial", coat), "scythe", "cendree");
    d.achievement.motto = motto("Even Kings Kneel", "grenze_gotisch", "parchment", bone, "sable".into(), "sable".into());
    d
}

fn silver_stag() -> Document {
    let coat = Coat::plain("vert").with(charge("stag_head", "argent", 0.5, 0.5, 0.7));
    let mut d = styled("Order of the Silver Stag", "circle", "armorial", coat);
    d.achievement.wreath = Some(Wreath { kind: "oak".into(), second: "or".into(), ..Default::default() });
    d.achievement.collar = Some(Collar { kind: "chain".into(), badge: "acorn".into(), metal: "argent".into(), enamel: "or".into(), ..Default::default() });
    d
}

fn burning_blade() -> Document {
    let coat = Coat::striped("per_pale", 2, vec!["argent".into(), "gules".into()])
        .with(second(charge("small_fire", "or", 0.5, 0.42, 0.72), "gules"))
        .with(second(charge("sword", "argent", 0.5, 0.48, 0.86), "or"));
    let mut d = styled("Order of the Burning Blade", "heater_long", "illuminated", coat);
    d.achievement.motto = motto("Light Through Steel", "almendra", "double_fold", "argent".into(), "gules".into(), "sable".into());
    d
}

fn arcane() -> Document {
    let glow = hex(0xe6c675);
    let coat = Coat::plain(hex(0x2a1d4f))
        .with(charge("annulet", glow, 0.5, 0.5, 0.92).grp(|g| g.params.inner = Some(0.96)))
        .with(charge("annulet", glow, 0.5, 0.5, 0.7).grp(|g| g.params.inner = Some(0.96)))
        .with(round("SAPIENTIA * POTENTIA * SILENTIUM *", "cinzel_decorative", glow, 0.05, "circle_full", 0.38))
        .with(charge("heptagram", glow, 0.5, 0.5, 0.68))
        .with(charge("roundel", hex(0x2a1d4f), 0.5, 0.5, 0.27))
        .with(charge("all_seeing_eye", glow, 0.5, 0.49, 0.22));
    styled("The Arcane Circle", "circle", "armorial", coat)
}

fn thieves() -> Document {
    let coat = Coat::divided("per_pale", vec![hex(0x26242b).into(), hex(0x3c3946).into()])
        .with(charge("skeleton_key", hex(0xc9a35a), 0.5, 0.42, 0.6).grp(|g| g.transform.flip_x = true))
        .with(charge("stiletto", "argent", 0.5, 0.42, 0.6))
        .with(many("roundel", hex(0xc9a35a), "in_base", 3, 0.5));
    styled("Thieves' Guild", "targe", "ink_wash", coat)
}

fn alchemists() -> Document {
    let coat = Coat::plain(hex(0x2f6b5e))
        .with(charge("ouroboros", "or", 0.5, 0.48, 0.8))
        .with(second(charge("round_bottom_flask", "argent", 0.5, 0.47, 0.4), hex(0xc23b6b)));
    let mut d = styled("Alchemists' College", "cartouche", "illuminated", coat);
    d.achievement.motto = motto("SOLVE ET COAGULA", "im_fell", "classic", "argent".into(), hex(0x2f6b5e), "sable".into());
    d
}

fn adventurers() -> Document {
    let coat = Coat::divided("quarterly", vec!["gules".into(), "azure".into(), "vert".into(), "purpure".into()])
        .with(charge("crossed_swords", "argent", 0.24, 0.24, 0.32))
        .with(charge("spread_book", "argent", 0.76, 0.24, 0.32))
        .with(charge("bow_with_arrow", "argent", 0.28, 0.66, 0.32))
        .with(charge("lit_candelabra", "argent", 0.72, 0.66, 0.3))
        .with(charge("roundel", "sable", 0.5, 0.47, 0.36))
        .with(charge("die_d20", "or", 0.5, 0.47, 0.29));
    let mut d = styled("Dungeon Company", "heater", "armorial", coat);
    d.achievement.motto = motto("ROLL FOR IT", "medieval_sharp", "parchment", "argent".into(), "gules".into(), "sable".into());
    d
}

fn spider() -> Document {
    let coat = Coat::plain(hex(0x231a33))
        .with(charge("spider_web", hex(0x8d7bb5), 0.5, 0.45, 0.96))
        .with(charge("long_spider", hex(0xd8d2e6), 0.5, 0.5, 0.5));
    let mut d = styled("House of the Spider", "lozenge", "armorial", coat);
    d.achievement.crown = Some(Crown { kind: "astral".into(), metal: "argent".into(), cap: "purpure".into(), gems: "purpure".into(), ..Default::default() });
    d
}

fn bearclaw() -> Document {
    let coat = Coat::plain(hex(0x6e3b1f)).with(charge("paw", hex(0xf0dfb8), 0.5, 0.5, 0.62));
    crossed(styled("Bearclaw Clan", "round", "wood", coat), "spear", "buff")
}

fn centaurs() -> Document {
    let coat = Coat::plain(hex(0xc98f3c))
        .with(band("base", hex(0x5d7a3a), 0.8))
        .with(second(charge("sagittarius", hex(0x4a2917), 0.5, 0.45, 0.82), "argent"));
    let mut d = styled("Centaurs of the Plain", "guidon", "armorial", coat);
    d.achievement.hardware = Some(Hardware { pole: "side".into(), finial: "spear".into(), ..Default::default() });
    d
}

fn minotaur() -> Document {
    let coat = Coat::plain("sanguine")
        .with(lined(band("bordure", "or", 0.55), "plain"))
        .with(second(charge("bull_head_caboshed", "sable", 0.5, 0.36, 0.7), "or"))
        .with(text("LEG VII", "cinzel_black", "or", 0.5, 0.68, 0.115));
    hung(styled("Minotaur Legion", "banner", "armorial", coat), "eagle")
}

fn wyvern() -> Document {
    let coat = Coat::striped("per_pale", 2, vec!["azure".into(), "argent".into()])
        .with(second(charge("wyvern_with_wings_displayed", "vert", 0.5, 0.4, 0.92), "or"));
    hung(styled("Wyvern Riders", "banner_pointed", "armorial", coat), "crescent")
}

fn airship() -> Document {
    let (brass, dark) = (hex(0xc8963e), hex(0x3a2a1c));
    let coat = Coat::plain(brass)
        .with(band("sun_disc", dark, 0.98))
        .with(charge("zeppelin", brass, 0.5, 0.49, 0.46))
        .with(round("AIRSHIP GUILD", "limelight", dark, 0.056, "circle_top", 0.323))
        .with(round("LIGHTER THAN AIR", "limelight", dark, 0.044, "circle_bottom", 0.329));
    styled("Airship Guild", "gear", "bronze", coat)
}

fn compact() -> Document {
    let (blue, white, gold) = (hex(0x15346b), hex(0xeaf1f7), hex(0xf0b43c));
    let coat = Coat::plain(blue)
        .with(charge("ringed_planet", white, 0.5, 0.52, 0.62))
        .with(charge("star", gold, 0.5, 0.17, 0.12))
        .with(charge("star", gold, 0.36, 0.23, 0.06))
        .with(charge("star", gold, 0.64, 0.23, 0.06));
    let mut d = styled("Terran Compact Fleet", "starship", "armorial", coat);
    d.achievement.wreath = Some(Wreath { kind: "laurel".into(), fill: gold.into(), second: gold, ..Default::default() });
    d.achievement.motto = motto("TERRAN COMPACT FLEET", "orbitron", "plaque", blue, gold, white);
    d
}

fn hegemony() -> Document {
    let glow = hex(0x5fd4ff);
    let coat = Coat::plain(hex(0x0a1220))
        .with(charge("eagle_emblem", glow, 0.5, 0.46, 0.62))
        .with(charge("star", glow, 0.5, 0.1, 0.07))
        .with(charge("star", glow, 0.38, 0.12, 0.045))
        .with(charge("star", glow, 0.62, 0.12, 0.045));
    styled("Orion Hegemony", "hexagon_flat", "hologram", coat)
}

fn mars() -> Document {
    let (rust, sand, pale) = (hex(0xb2452a), hex(0xe9b27a), hex(0xf9ead6));
    let coat = Coat::plain(sand)
        .with(charge("roundel", pale, 0.66, 0.28, 0.24))
        .with(charge("peaks", rust, 0.44, 0.54, 0.98))
        .with(band("base", hex(0x7a2a1c), 1.35))
        .with(charge("rocket", pale, 0.24, 0.24, 0.22).grp(|g| g.transform.rotate = -90.0))
        .with(text("FREE MARS", "bebas_neue", pale, 0.5, 0.82, 0.14));
    styled("Free Mars Colony", "square", "travel_poster", coat)
}

fn corsairs() -> Document {
    let coat = Coat::plain(hex(0x0d0b16))
        .with(charge("skull_crossed_bones", hex(0x39ffb6), 0.5, 0.48, 0.6))
        .with(charge("annulet", hex(0xff3fa4), 0.5, 0.48, 0.98).grp(|g| {
            g.transform.stretch = 0.34;
            g.transform.rotate = 72.0;
            g.params.inner = Some(0.94);
        }));
    styled("Void Corsairs", "american", "neon", coat)
}

fn nocturne() -> Document {
    let coat = Coat::divided("per_chevron_inverted", vec!["sable".into(), hex(0x7a0f1f).into()])
        .with(charge("bat", "argent", 0.5, 0.22, 0.6))
        .with(charge("rose", hex(0xb5172b), 0.5, 0.64, 0.34));
    let mut d = styled("House Nocturne", "baroque", "armorial", coat);
    d.achievement = Achievement {
        crown: Some(Crown { kind: "french_count".into(), metal: "argent".into(), cap: "sable".into(), gems: "gules".into(), ..Default::default() }),
        pavilion: Some(Pavilion { kind: "cloak".into(), outer: "sable".into(), lining: hex(0x7a0f1f).into(), trim: "argent".into(), crown: false }),
        motto: motto("Until Dawn", "manufacturing_consent", "baroque", "argent".into(), "gules".into(), "sable".into()),
        ..Default::default()
    };
    d
}

fn skyward() -> Document {
    let coat = Coat::plain("celeste")
        .with(lined(band("base", "argent", 0.9), "nebuly"))
        .with(second(charge("pegasus", "argent", 0.5, 0.46, 0.84), "or"));
    let mut d = styled("Skyward Isles", "oval", "delft", coat);
    d.shape.ratio = 0.85;
    d
}

fn sun_temple() -> Document {
    let (turquoise, gold) = (hex(0x1d7a78), hex(0xe6a62e));
    let coat = Coat::plain(turquoise)
        .with(charge("sun_with_face", gold, 0.5, 0.29, 0.42))
        .with(charge("step_pyramid", hex(0xe8d5a8), 0.5, 0.69, 0.6));
    let mut d = styled("Temple of the Sun", "square", "mosaic", coat);
    d.style.frame = "greek_key".into();
    d
}
