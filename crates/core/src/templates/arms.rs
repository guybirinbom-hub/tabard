//! Coats that were really carried, after their medieval blazon.

use super::Row;
use crate::model::*;

pub const LIST: &[Row] = &[
    ("arms_england", "England", "plantagenet three lions leopards richard lionheart", || arms("England", "heater", england())),
    ("arms_france", "France", "capet royal fleur-de-lis semy", || arms("France", "heater", Coat::plain(Fill::pattern("semy_de_lis", "azure", "or")))),
    ("arms_france_modern", "France modern", "valois bourbon three fleurs-de-lis", || arms("France modern", "french_old", france())),
    ("arms_edward_iii", "Edward III of England", "quartered hundred years war lions fleur-de-lis", edward_iii),
    ("arms_scotland", "Scotland", "lion rampant tressure stewart", scotland),
    ("arms_ireland", "Ireland", "harp", || arms("Ireland", "tudor", Coat::plain("azure").with(charge("harp", "or", 0.8).grp(|g| g.second = Some("argent".into()))))),
    ("arms_castile_leon", "Castile and Leon", "spain castle lion quarterly", castile_leon),
    ("arms_aragon", "Aragon", "catalonia pallets barcelona spain", || arms("Aragon", "spanish", Coat::plain("or").with(Layer::ordinary("pale", "gules").ord(|o| (o.count, o.size) = (4, 1.0))))),
    ("arms_portugal", "Portugal", "quinas castles escutcheons", portugal),
    ("arms_jerusalem", "Kingdom of Jerusalem", "crusader cross potent", || arms("Kingdom of Jerusalem", "heater", Coat::plain("argent").with(charge("cross_jerusalem", "or", 0.8)))),
    ("arms_empire", "Holy Roman Emperor", "double-headed eagle germany", || arms("Holy Roman Emperor", "german", Coat::plain("or").with(charge("eagle_two_heads", "sable", 0.92).grp(|g| g.second = Some("gules".into()))))),
    ("arms_german_king", "King of the Romans", "eagle germany", || arms("King of the Romans", "heater", Coat::plain("or").with(charge("eagle", "sable", 0.9).grp(|g| g.second = Some("gules".into()))))),
    ("arms_brandenburg", "Brandenburg", "margrave red eagle germany", || arms("Brandenburg", "german", Coat::plain("argent").with(charge("eagle", "gules", 0.9)))),
    ("arms_austria", "Austria", "babenberg fess duke", || arms("Austria", "heater", Coat::plain("gules").with(Layer::ordinary("fess", "argent")))),
    ("arms_bavaria", "Bavaria", "wittelsbach lozenges fusils bendwise", bavaria),
    ("arms_saxony", "Saxony", "wettin crancelin barry", saxony),
    ("arms_sweden", "Sweden", "three crowns tre kronor", || three("Sweden", "swiss", "azure", "crown", "or", 0.8)),
    ("arms_denmark", "Denmark", "three lions hearts", denmark),
    ("arms_burgundy", "Burgundy ancient", "duchy bendy bordure", burgundy),
    ("arms_brittany", "Brittany", "ermine duchy montfort", || arms("Brittany", "french_old", Coat::plain(Fill::pattern("ermine", "argent", "sable")))),
    ("arms_flanders", "Flanders", "count lion", || lion("Flanders", "or", "sable")),
    ("arms_toulouse", "Toulouse", "occitan cross languedoc raymond", || arms("Toulouse", "heater", Coat::plain("gules").with(charge("cross_occitan", "or", 0.86)))),
    ("arms_coucy", "Coucy", "vair barry enguerrand", coucy),
    ("arms_lusignan", "Lusignan", "cyprus barry lion", lusignan),
    ("arms_medici", "Medici", "florence balls palle roundels bank", medici),
    ("arms_savoy", "Savoy", "cross italy", || arms("Savoy", "italian", Coat::plain("gules").with(Layer::ordinary("cross", "argent")))),
    ("arms_bern", "Bern", "bear swiss canton canting", bern),
    ("arms_cornwall", "Duchy of Cornwall", "fifteen bezants", cornwall),
    ("arms_black_prince", "The Black Prince", "shield for peace ostrich feathers ich dien", black_prince),
    ("arms_marshal", "William Marshal", "earl pembroke lion per pale", marshal),
    ("arms_percy", "Percy", "northumberland earl lion", || lion("Percy", "or", "azure")),
    ("arms_beauchamp", "Beauchamp of Warwick", "earl fess crosses crosslet", beauchamp),
    ("arms_bohun", "Bohun", "earl hereford bend cotised lioncels", bohun),
    ("arms_clare", "Clare", "earl gloucester chevronels", clare),
    ("arms_vere", "De Vere", "earl oxford mullet quarterly", vere),
    ("arms_warenne", "Warenne", "earl surrey chequy", || arms("Warenne", "heater", Coat::divided("chequy", vec!["or".into(), "azure".into()]))),
    ("arms_neville", "Neville", "saltire kingmaker", || arms("Neville", "heater", Coat::plain("gules").with(Layer::ordinary("saltire", "argent")))),
    ("arms_bruce", "Bruce of Annandale", "scotland robert saltire chief", bruce),
    ("arms_douglas", "Douglas", "scotland heart mullets chief", douglas),
    ("arms_stewart", "Stewart", "scotland fess chequy", stewart),
    ("arms_campbell", "Campbell", "scotland gyronny argyll", campbell),
];

fn arms(name: &str, shape: &str, coat: Coat) -> Document {
    Document::new(name, shape, coat)
}

fn charge(id: &str, ink: &str, size: f64) -> Layer {
    Layer::charge(id, ink).at(0.5, 0.47, size)
}

/// Several of a charge in an arrangement, `item` scaling the copies.
fn many(id: &str, ink: &str, kind: &str, count: u32, item: f64) -> Layer {
    Layer::charge(id, ink).grp(|g| {
        g.arrangement = Arrangement::of(kind, count);
        g.arrangement.item = item;
    })
}

fn rows(layer: Layer, rows: &[u32]) -> Layer {
    layer.grp(|g| g.arrangement.rows = rows.to_vec())
}

/// Three of a charge, two above one.
fn three(name: &str, shape: &str, field: &str, id: &str, ink: &str, size: f64) -> Document {
    let l = rows(many(id, ink, "rows", 3, 1.0), &[2, 1]);
    arms(name, shape, Coat::plain(field).with(l.at(0.5, 0.46, size)))
}

fn lion(name: &str, field: &str, ink: &str) -> Document {
    arms(name, "heater", Coat::plain(field).with(charge("lion_rampant", ink, 0.92)))
}

fn england() -> Coat {
    let lions = many("lion_passant_guardant", "or", "in_pale", 3, 1.0).at(0.5, 0.46, 0.95);
    Coat::plain("gules").with(lions.grp(|g| (g.second, g.third) = (Some("azure".into()), Some("azure".into()))))
}

fn france() -> Coat {
    Coat::plain("azure").with(rows(many("fleur_de_lis", "or", "rows", 3, 1.0), &[2, 1]).at(0.5, 0.46, 0.84))
}

fn quarterly(a: Coat, b: Coat) -> Coat {
    let part = |c: &Coat| Part { fill: "argent".into(), coat: Some(Box::new(c.clone())) };
    let mut c = Coat::divided("quarterly", vec!["argent".into(); 4]);
    c.parts = vec![part(&a), part(&b), part(&b), part(&a)];
    c
}

fn edward_iii() -> Document {
    let semy = Coat::plain(Fill::Pattern { kind: "semy_de_lis".into(), a: "azure".into(), b: "or".into(), scale: 0.8, angle: 0.0 });
    // The curve of the shield leaves less room in the lower quarter.
    let lions = |x, y, size| Coat::plain("gules").with(many("lion_passant_guardant", "or", "in_pale", 3, 1.0).at(x, y, size));
    let mut coat = quarterly(semy, lions(0.48, 0.58, 0.72));
    coat.parts[2].coat = Some(Box::new(lions(0.66, 0.4, 0.92)));
    arms("Edward III of England", "heater", coat)
}

fn scotland() -> Document {
    let lion = charge("lion_scottish", "gules", 0.66).grp(|g| (g.second, g.third) = (Some("azure".into()), Some("azure".into())));
    arms("Scotland", "heater", Coat::plain("or").with(Layer::ordinary("tressure_flory", "gules")).with(lion))
}

fn castile_leon() -> Document {
    let castile = Coat::plain("gules").with(Layer::charge("castle", "or").at(0.5, 0.5, 0.78).grp(|g| g.second = Some("azure".into())));
    let leon = Coat::plain("argent").with(Layer::charge("lion_rampant", "purpure").at(0.5, 0.5, 0.82));
    arms("Castile and Leon", "spanish", quarterly(castile, leon))
}

fn portugal() -> Document {
    let quina = Coat::plain("azure").with(rows(many("roundel", "argent", "rows", 5, 0.8), &[2, 1, 2]).at(0.5, 0.45, 0.8));
    let mut coat = Coat::plain("argent");
    for (x, y) in [(0.5, 0.28), (0.31, 0.47), (0.5, 0.47), (0.69, 0.47), (0.5, 0.67)] {
        coat = coat.with(Layer::inset("spanish", quina.clone()).at(x, y, 0.2));
    }
    let border = Layer::ordinary("bordure", "gules").ord(|o| o.size = 1.35);
    coat = coat.with(border);
    for (x, y) in [(0.155, 0.125), (0.5, 0.105), (0.845, 0.125), (0.115, 0.46), (0.885, 0.46), (0.25, 0.835), (0.75, 0.835)] {
        coat = coat.with(Layer::charge("castle", "or").at(x, y, 0.135));
    }
    arms("Portugal", "spanish", coat)
}

fn bavaria() -> Document {
    arms("Bavaria", "heater", Coat::divided("fusily_bendy", vec!["argent".into(), "azure".into()]))
}

fn saxony() -> Document {
    let barry = Coat::striped("barry", 10, vec!["sable".into(), "or".into()]);
    arms("Saxony", "german", barry.with(Layer::charge("crancelin", "vert").at(0.52, 0.46, 1.45).grp(|g| g.transform.rotate = 41.0)))
}

fn denmark() -> Document {
    let hearts = Fill::Pattern { kind: "hearts".into(), a: "or".into(), b: "gules".into(), scale: 0.8, angle: 0.0 };
    let lions = many("lion_passant", "azure", "in_pale", 3, 1.0).at(0.5, 0.46, 0.93);
    arms("Denmark", "heater", Coat::plain(hearts).with(lions.grp(|g| (g.second, g.third) = (Some("gules".into()), Some("gules".into())))))
}

fn burgundy() -> Document {
    let bendy = Coat::striped("bendy", 6, vec!["or".into(), "azure".into()]);
    arms("Burgundy ancient", "french_old", bendy.with(Layer::ordinary("bordure", "gules")))
}

fn coucy() -> Document {
    let vair = Fill::Pattern { kind: "vair".into(), a: "azure".into(), b: "argent".into(), scale: 0.84, angle: 0.0 };
    arms("Coucy", "heater", Coat::striped("barry", 6, vec![vair, "gules".into()]))
}

fn lusignan() -> Document {
    let barry = Coat::striped("barry", 10, vec!["argent".into(), "azure".into()]);
    arms("Lusignan", "heater", barry.with(charge("lion_rampant", "gules", 0.9).grp(|g| g.second = Some("or".into()))))
}

fn medici() -> Document {
    let mut coat = Coat::plain("or");
    for (x, y) in [(0.24, 0.36), (0.76, 0.36), (0.3, 0.62), (0.7, 0.62), (0.5, 0.81)] {
        coat = coat.with(Layer::charge("roundel", "gules").at(x, y, 0.2));
    }
    let coat = coat
        .with(Layer::charge("roundel", "azure").at(0.5, 0.2, 0.27))
        .with(rows(many("fleur_de_lis", "or", "rows", 3, 1.0), &[2, 1]).at(0.5, 0.205, 0.19));
    arms("Medici", "italian", coat)
}

fn bern() -> Document {
    let bear = Layer::charge("bear_passant", "sable").at(0.5, 0.48, 0.66).grp(|g| {
        g.transform.rotate = 38.0;
        g.second = Some("gules".into());
        g.third = Some("gules".into());
    });
    let bend = Layer::ordinary("bend", "or").ord(|o| o.size = 1.75);
    arms("Bern", "swiss", Coat::plain("gules").with(bend).with(bear))
}

fn cornwall() -> Document {
    let bezants = rows(many("roundel", "or", "rows", 15, 1.0), &[5, 4, 3, 2, 1]).at(0.5, 0.48, 0.88);
    arms("Duchy of Cornwall", "heater", Coat::plain("sable").with(bezants))
}

fn black_prince() -> Document {
    let feathers = rows(many("feather", "argent", "rows", 3, 0.95).grp(|g| g.arrangement.spread = 1.7), &[2, 1]).at(0.5, 0.48, 0.78);
    arms("The Black Prince", "heater", Coat::plain("sable").with(feathers))
}

fn marshal() -> Document {
    let field = Coat::divided("per_pale", vec!["or".into(), "vert".into()]);
    arms("William Marshal", "heater_long", field.with(charge("lion_rampant", "gules", 0.94)))
}

fn beauchamp() -> Document {
    let coat = Coat::plain("gules")
        .with(Layer::ordinary("fess", "or").ord(|o| o.size = 0.8))
        .with(many("cross_crosslet", "or", "in_fess", 3, 1.0).at(0.5, 0.19, 0.84))
        .with(rows(many("cross_crosslet", "or", "rows", 3, 1.0), &[2, 1]).at(0.5, 0.74, 0.44));
    arms("Beauchamp of Warwick", "heater", coat)
}

fn bohun() -> Document {
    // The gold cotises belong to a bend that the silver one covers.
    let bend = |ink: &str, cotises| Layer::ordinary("bend", ink).ord(|o| (o.size, o.cotises) = (0.62, cotises));
    let mut coat = Coat::plain("azure").with(bend("or", 1)).with(bend("argent", 0));
    for (x, y) in [(0.52, 0.13), (0.82, 0.15), (0.83, 0.42), (0.15, 0.43), (0.25, 0.66), (0.47, 0.82)] {
        coat = coat.with(Layer::charge("lion_rampant", "or").at(x, y, 0.23));
    }
    arms("Bohun", "heater", coat)
}

fn clare() -> Document {
    let chevronels = Layer::ordinary("chevronel", "gules").ord(|o| {
        o.count = 3;
        o.size = 1.35;
    });
    arms("Clare", "heater", Coat::plain("or").with(chevronels))
}

fn vere() -> Document {
    let field = Coat::divided("quarterly", vec!["gules".into(), "or".into(), "or".into(), "gules".into()]);
    arms("De Vere", "heater", field.with(Layer::charge("mullet", "argent").at(0.26, 0.24, 0.28)))
}

fn bruce() -> Document {
    let coat = Coat::plain("or").with(Layer::ordinary("saltire", "gules")).with(Layer::ordinary("chief", "gules"));
    arms("Bruce of Annandale", "heater", coat)
}

fn douglas() -> Document {
    let coat = Coat::plain("argent")
        .with(Layer::charge("heart", "gules").at(0.5, 0.58, 0.42))
        .with(Layer::ordinary("chief", "azure").ord(|o| o.size = 1.15))
        .with(many("mullet", "argent", "in_chief", 3, 0.74));
    arms("Douglas", "heater", coat)
}

fn stewart() -> Document {
    let checks = Fill::pattern("checks", "azure", "argent");
    arms("Stewart", "heater", Coat::plain("or").with(Layer::ordinary("fess", checks)))
}

fn campbell() -> Document {
    arms("Campbell", "heater", Coat::striped("gyronny", 8, vec!["or".into(), "sable".into()]))
}
