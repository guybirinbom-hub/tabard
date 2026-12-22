//! What the second and third colours of each charge paint: "Claws" and "Tongue" on a lion, "Blade"
//! and "Hilt" on an arm holding a sword.

use tabard_core::charges::{self, ChargeInfo};

const CLAWS: [&str; 2] = ["Claws", "Tongue"];
const HOOVES: [&str; 2] = ["Hooves", "Tongue"];
const HORNS: [&str; 2] = ["Horns and hooves", "Tongue"];
const HILT: [&str; 2] = ["Hilt", "Pommel"];
const SHAFT: [&str; 2] = ["Shaft", "Trim"];
const LIMBS: [&str; 2] = ["Beak and legs", "Tongue"];

/// Names by the start of the charge id; the longest start that fits wins.
const BY_ID: &[(&str, [&str; 2])] = &[
    ("agnus_dei", ["Hooves", "Banner"]),
    ("angel", ["Wings", "Skin"]),
    ("apple", ["Stalk", "Leaf"]),
    ("arbalest", ["Bow and trigger", "Bolt"]),
    ("archer", ["Clothing", "Boots"]),
    ("arm_embowed", ["Blade", "Hilt"]),
    ("arrow", ["Head", "Feathers"]),
    ("arrows_sheaf", ["Heads", "Feathers"]),
    ("axe", SHAFT),
    ("badger", CLAWS),
    ("banner", ["Pole", "Trim"]),
    ("basilisk", ["Comb and legs", "Tongue"]),
    ("bee", ["Wings", "Stripes"]),
    ("bell", ["Clapper", "Trim"]),
    ("boar_head", ["Tusks", "Tongue"]),
    ("boar_rampant", ["Hooves", "Tongue"]),
    ("boat", ["Pennant", "Trim"]),
    ("bow_with", ["Heads", "Feathers"]),
    ("bucket", ["Hoops and handle", "Trim"]),
    ("bugle_horn", ["Bands and string", "Trim"]),
    ("bull_head", ["Horns", "Trim"]),
    ("bull_passant", HORNS),
    ("butterfly", ["Wing edges", "Wings"]),
    ("caduceus", ["Snakes", "Staff"]),
    ("camel", HOOVES),
    ("cannon", ["Carriage", "Trim"]),
    ("caravel", ["Sails", "Pennants"]),
    ("castle", ["Door and windows", "Trim"]),
    ("castle_twin", ["Shields", "Gate"]),
    ("cavalier", ["Horse", "Shield and harness"]),
    ("centaur", ["Arrow", "Bow"]),
    ("chalice", ["Knop", "Trim"]),
    ("church", ["Door and windows", "Roof"]),
    ("closed_book", ["Pages", "Clasps"]),
    ("cock", ["Beak and legs", "Comb and wattles"]),
    ("cossack", ["Sash and cap", "Weapons"]),
    ("cow", ["Horns and hooves", "Udder"]),
    ("crocodile", CLAWS),
    ("crown", ["Jewels", "Cap"]),
    ("crown_royal", ["Jewels", "Cap"]),
    ("dolphin", ["Fins", "Trim"]),
    ("donkey_head", ["Tongue", "Trim"]),
    ("dragon", ["Belly and claws", "Tongue"]),
    ("dragonfly", ["Wings", "Trim"]),
    ("drakkar", ["Sail", "Shields and pennant"]),
    ("drum", ["Shell", "Sticks"]),
    ("elephant", ["Tusks", "Trim"]),
    ("fan", ["Ribs", "Trim"]),
    ("fasces", ["Axe", "Straps"]),
    ("fly", ["Wings", "Eyes"]),
    ("garb", ["Band", "Trim"]),
    ("goat", HORNS),
    ("grape_bunch", ["Leaf", "Stalk"]),
    ("grape_bunch_2", ["Stalk", "Leaf"]),
    ("grenade", ["Flames", "Trim"]),
    ("griffin", ["Beak and claws", "Tongue"]),
    ("harp", ["Strings", "Trim"]),
    ("hatchet", SHAFT),
    ("head", ["Hair", "Wreath"]),
    ("hedgehog", ["Claws", "Spines"]),
    ("helmet_corinthian", ["Crest holder", "Crest"]),
    ("hermit", ["Beard", "Staff"]),
    ("hind", HOOVES),
    ("horse", HOOVES),
    ("horse_rampant", ["Hooves", "Mane and tail"]),
    ("hourglass", ["Glass", "Sand"]),
    ("hunting_horn", ["Bands", "Trim"]),
    ("ladybird", ["Head and spots", "Eyes"]),
    ("lamb", HOOVES),
    ("lance_with_banner", ["Banner", "Point"]),
    ("laurel_wreath", ["Ribbon", "Trim"]),
    ("lighthouse", ["Door and windows", "Lamp"]),
    ("lion_head", ["Tongue", "Trim"]),
    ("lochaber_axe", SHAFT),
    ("lute", ["Strings", "Trim"]),
    ("lymphad", ["Sail", "Pennants"]),
    ("mace", ["Shaft and studs", "Trim"]),
    ("mallet", SHAFT),
    ("marten", ["Claws", "Belly"]),
    ("mastiff", ["Claws and collar", "Tongue"]),
    ("mitre", ["Panels", "Lining"]),
    ("oak", ["Trunk and roots", "Acorns"]),
    ("octopus", ["Suckers", "Trim"]),
    ("open_book", ["Cover", "Clasp"]),
    ("orb", ["Jewels", "Globe"]),
    ("palm_tree", ["Trunk and roots", "Fruit"]),
    ("peacock", ["Beak and legs", "Breast"]),
    ("pear", ["Leaves and stalk", "Trim"]),
    ("pegasus", ["Hooves", "Mane and tail"]),
    ("pine_tree", ["Trunk", "Trim"]),
    ("plough", ["Blades", "Trim"]),
    ("portcullis", ["Studs", "Trim"]),
    ("rabbit", CLAWS),
    ("ram_head", ["Horns", "Tongue"]),
    ("ram_passant", HORNS),
    ("rat", ["Tail and claws", "Tongue"]),
    ("rhinoceros", ["Horn and hooves", "Tongue"]),
    ("rose", ["Seeds", "Sepals"]),
    ("sagittarius", ["Hooves", "Bow and arrow"]),
    ("saw", ["Handles", "Trim"]),
    ("scales", ["Pans", "Trim"]),
    ("scroll", ["Ribbon", "Trim"]),
    ("scythe", SHAFT),
    ("seahorse", ["Hooves", "Tongue"]),
    ("serpent", ["Belly", "Tongue"]),
    ("shield", ["Border", "Trim"]),
    ("sickle", ["Handle", "Trim"]),
    ("snail", ["Shell", "Trim"]),
    ("snake", ["Belly", "Tongue"]),
    ("spear", ["Head", "Trim"]),
    ("squid", ["Tentacles", "Trim"]),
    ("stag_head", ["Antlers", "Trim"]),
    ("stag_lodged", ["Antlers", "Hooves"]),
    ("stag_passant", ["Antlers and hooves", "Tongue"]),
    ("stirrup", ["Iron", "Trim"]),
    ("swan_erased", ["Beak", "Tongue"]),
    ("tower", ["Door and windows", "Trim"]),
    ("trowel", ["Handle", "Trim"]),
    ("unicorn", ["Horn and hooves", "Mane and tail"]),
    ("wasp", ["Wings", "Stripes"]),
    ("wheat_stalk", ["Leaves", "Trim"]),
    ("windmill", ["Frame", "Sails"]),
    ("wing_sword", ["Blade", "Hilt"]),
    ("wolf_head", ["Tongue", "Trim"]),
    ("wyvern", ["Belly and claws", "Tongue"]),
];

/// Names for the rest of a group.
const BY_GROUP: &[(&str, [&str; 2])] = &[
    ("Lions", CLAWS),
    ("Beasts", CLAWS),
    ("Birds", LIMBS),
    ("Mythical", CLAWS),
    ("Sea life", ["Fins", "Trim"]),
    ("Insects and reptiles", ["Wings", "Markings"]),
    ("Heads and limbs", ["Horns or hair", "Tongue"]),
    ("Weapons", HILT),
    ("Tools", ["Handle", "Trim"]),
    ("Flowers", ["Centre", "Leaves"]),
    ("Trees and plants", ["Trunk or stalk", "Fruit"]),
    ("Buildings", ["Door and windows", "Roof"]),
    ("Ships", ["Sails", "Pennants"]),
    ("Crowns and regalia", ["Jewels", "Cap"]),
];

/// Names of the second and third colour, each `None` when the art has no such part.
pub fn part_names(charge: &str) -> [Option<&'static str>; 2] {
    let Some(info) = charges::get(charge) else { return [None, None] };
    let [second, third] = names(info);
    [(info.colors >= 2).then_some(second), (info.colors >= 3).then_some(third)]
}

fn names(info: &ChargeInfo) -> [&'static str; 2] {
    let starts = |s: &str| info.id.strip_prefix(s).is_some_and(|rest| rest.is_empty() || rest.starts_with('_'));
    let own = BY_ID.iter().filter(|(s, _)| starts(s)).max_by_key(|(s, _)| s.len());
    let own = own.or_else(|| BY_ID.iter().filter(|(s, _)| s.contains('_') && info.id.starts_with(s)).max_by_key(|(s, _)| s.len()));
    own.map(|e| e.1)
        .or_else(|| BY_GROUP.iter().find(|(g, _)| *g == info.group).map(|e| e.1))
        .unwrap_or(["Details", "Trim"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beasts_have_claws_and_plain_things_nothing() {
        assert_eq!(part_names("lion_rampant"), [Some("Claws"), Some("Tongue")]);
        assert_eq!(part_names("eagle"), [Some("Beak and legs"), Some("Tongue")]);
        assert_eq!(part_names("sword"), [Some("Hilt"), None]);
        assert_eq!(part_names("castle_twin_towered")[0], Some("Shields"));
        assert_eq!(part_names("mullet"), [None, None]);
        assert_eq!(part_names("no such charge"), [None, None]);
    }

    #[test]
    fn the_table_names_real_charges() {
        for (start, _) in BY_ID {
            assert!(charges::all().iter().any(|c| c.id.starts_with(start)), "{start}");
        }
    }
}
