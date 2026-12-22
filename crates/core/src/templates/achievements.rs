//! Full achievements of invented families, cities and realms.

use super::Row;
use crate::model::*;
use crate::Ink;

pub const LIST: &[Row] = &[
    ("grand_valdoria", "Kingdom of Valdoria", "royal crown pavilion unicorn lion supporters garter king", valdoria),
    ("grand_ashcombe", "House of Ashcombe", "knight helm wings lion family", ashcombe),
    ("grand_merenne", "Duchy of Merenne", "duke mantle griffins eagle", merenne),
    ("grand_port_selwyn", "City of Port Selwyn", "harbour ship seahorses naval town", port_selwyn),
    ("grand_adlersberg", "Baron von Adlersberg", "german tilting helm horns eagle family", adlersberg),
    ("grand_strathallen", "Clan Strathallen", "scottish stag thistle slogan chief", strathallen),
    ("grand_aurelio", "Cardinal Aurelio", "church galero hat tassels cross", aurelio),
    ("grand_winfrid", "Abbey of Saint Winfrid", "church mitre crosier abbot lamb", winfrid),
    ("grand_rosmere", "Countess of Rosmere", "lady lozenge roses greyhound", rosmere),
    ("grand_astramar", "Principality of Astramar", "prince pavilion angels stars", astramar),
    ("grand_karsk", "Marshal Karsk", "army maces eagles castle baton", karsk),
    ("grand_penhallow", "Admiral Penhallow", "navy anchors oval ship", penhallow),
    ("grand_san_celio", "Republic of San Celio", "sun laurel oak liberty nation", san_celio),
    ("grand_hrafn", "Jarl Hrafn", "viking raven norse dragon ship", hrafn),
    ("grand_falkenrath", "House Falkenrath", "medieval great helm boar", falkenrath),
    ("grand_pavone", "House of Pavone", "italian peacock feathers renaissance", pavone),
    ("grand_highmoor", "University of Highmoor", "college book owls learning", highmoor),
    ("grand_tsurugi", "House Tsurugi", "japanese kabuto samurai crane", tsurugi),
    ("grand_orsova", "Empire of Orsova", "imperial double-headed eagle tsar pavilion", orsova),
    ("grand_whitlock", "Ex libris Whitlock", "bookplate engraving library stag", whitlock),
];

fn some(s: &str) -> Option<Ink> {
    Some(s.into())
}

fn fig(id: &str, ink: &str) -> Figurine {
    Figurine::new(id, ink)
}

fn charge(id: &str, ink: &str, x: f64, y: f64, size: f64) -> Layer {
    Layer::charge(id, ink).at(x, y, size)
}

fn row(id: &str, ink: &str, kind: &str, count: u32, item: f64) -> Layer {
    Layer::charge(id, ink).grp(|g| {
        g.arrangement = Arrangement::of(kind, count);
        g.arrangement.item = item;
    })
}

fn band(kind: &str, ink: &str, size: f64) -> Layer {
    Layer::ordinary(kind, ink).ord(|o| o.size = size)
}

fn motto(text: &str, kind: &str, scroll: &str, back: &str) -> Option<Motto> {
    let ink = if scroll == "argent" || scroll == "or" { "sable" } else { "argent" };
    Some(Motto { text: text.into(), kind: kind.into(), scroll: scroll.into(), back: back.into(), ink: ink.into(), ..Default::default() })
}

fn helm(kind: &str, torse: (&str, &str)) -> Option<Helm> {
    Some(Helm { kind: kind.into(), torse_inks: (torse.0.into(), torse.1.into()), ..Default::default() })
}

fn mantling(kind: &str, outer: &str, lining: &str) -> Option<Mantling> {
    Some(Mantling { kind: kind.into(), outer: outer.into(), lining: lining.into(), ..Default::default() })
}

fn crest(figure: Figurine, between: &str, fill: &str) -> Option<Crest> {
    let between_fill = (!fill.is_empty()).then(|| fill.into());
    Some(Crest { figure, between: between.into(), between_fill })
}

fn crown(kind: &str, cap: &str) -> Option<Crown> {
    Some(Crown { kind: kind.into(), cap: cap.into(), ..Default::default() })
}

fn pair(dexter: Figurine, sinister: Figurine) -> Option<Supporters> {
    Some(Supporters { dexter: Some(dexter), sinister: Some(sinister) })
}

fn ground(kind: &str, fill: &str, second: &str) -> Option<Compartment> {
    Some(Compartment { kind: kind.into(), fill: fill.into(), second: second.into() })
}

fn behind(kind: &str, figure: Figurine) -> Option<Behind> {
    Some(Behind { kind: kind.into(), figure })
}

fn collar(kind: &str, enamel: &str, badge: &str) -> Option<Collar> {
    Some(Collar { kind: kind.into(), enamel: enamel.into(), badge: badge.into(), ..Default::default() })
}

fn robe(kind: &str, outer: &str, lining: Fill) -> Option<Pavilion> {
    Some(Pavilion { kind: kind.into(), outer: outer.into(), lining, ..Default::default() })
}

fn ermine() -> Fill {
    Fill::pattern("ermine", "argent", "sable")
}

fn grand(name: &str, shape: &str, coat: Coat, achievement: Achievement) -> Document {
    let mut d = Document::new(name, shape, coat);
    d.achievement = achievement;
    d
}

fn quarters(coats: [Coat; 4]) -> Coat {
    let mut c = Coat::divided("quarterly", vec!["argent".into(); 4]);
    c.parts = coats.into_iter().map(|q| Part { fill: "argent".into(), coat: Some(Box::new(q)) }).collect();
    c
}

fn valdoria() -> Document {
    let lion = || Coat::plain("gules").with(charge("lion_rampant", "or", 0.5, 0.5, 0.84));
    let lilies = || Coat::plain("azure").with(row("fleur_de_lis", "or", "rows", 3, 1.0).grp(|g| g.arrangement.rows = vec![2, 1]).at(0.5, 0.48, 0.8));
    let heart = Coat::plain("argent").with(charge("cross_moline", "gules", 0.5, 0.48, 0.74));
    let coat = quarters([lion(), lilies(), lilies(), lion()]).with(Layer::inset("heater", heart).at(0.5, 0.48, 0.34));
    grand("Kingdom of Valdoria", "french_modern", coat, Achievement {
        crown: crown("royal", "gules"),
        supporters: pair(fig("lion_rampant", "or"), fig("unicorn_rampant", "argent")),
        compartment: ground("flowers", "vert", "gules"),
        motto: motto("NON NOBIS SED REGNO", "classic", "argent", "azure"),
        collar: Some(Collar { kind: "garter".into(), text: "FIDES ANTE OMNIA".into(), badge: String::new(), ..Default::default() }),
        pavilion: robe("pavilion", "gules", ermine()),
        ..Default::default()
    })
}

fn ashcombe() -> Document {
    let coat = Coat::divided("per_pale", vec!["azure".into(), "gules".into()])
        .with(charge("lion_rampant", "or", 0.5, 0.56, 0.72))
        .with(Layer::ordinary("chief", "or").ord(|o| o.line = Line { kind: "indented".into(), ..Default::default() }))
        .with(row("rose", "gules", "in_chief", 3, 0.72));
    grand("House of Ashcombe", "heater", coat, Achievement {
        helm: helm("barred", ("or", "azure")),
        mantling: mantling("acanthus", "azure", "or"),
        crest: crest(fig("lion_rampant", "or"), "wings", "azure"),
        motto: motto("DARE AND ENDURE", "classic", "argent", "azure"),
        ..Default::default()
    })
}

fn merenne() -> Document {
    let coat = Coat::plain("vert")
        .with(Layer::ordinary("bordure", "or").ord(|o| o.line = Line { kind: "engrailed".into(), ..Default::default() }))
        .with(charge("eagle", "or", 0.5, 0.48, 0.72));
    grand("Duchy of Merenne", "spanish", coat, Achievement {
        crown: crown("duke", "gules"),
        supporters: pair(fig("griffin_rampant", "or"), fig("griffin_rampant", "argent")),
        compartment: ground("ironwork", "or", "vert"),
        motto: motto("SEMPER ALTIUS", "banderole", "argent", "vert"),
        collar: collar("roses", "gules", "cross_maltese"),
        pavilion: robe("mantle", "vert", ermine()),
        ..Default::default()
    })
}

fn port_selwyn() -> Document {
    let coat = Coat::plain("azure")
        .with(charge("caravel", "argent", 0.5, 0.42, 0.74).grp(|g| g.second = some("or")))
        .with(Layer::ordinary("waves", "argent").ord(|o| o.size = 0.8));
    grand("City of Port Selwyn", "english", coat, Achievement {
        crown: crown("naval", "gules"),
        supporters: pair(fig("seahorse", "argent"), fig("seahorse", "argent")),
        compartment: ground("waves", "azure", "argent"),
        motto: motto("BY WIND AND TIDE", "swallow", "argent", "gules"),
        ..Default::default()
    })
}

fn adlersberg() -> Document {
    let coat = Coat::divided("per_fess", vec!["or".into(), "sable".into()])
        .with(Layer::charge("eagle", "sable").at(0.5, 0.47, 0.86).grp(|g| {
            g.counterchanged = true;
            g.second = some("gules");
        }));
    grand("Baron von Adlersberg", "german", coat, Achievement {
        helm: helm("tilting", ("or", "sable")),
        mantling: mantling("acanthus", "sable", "or"),
        crest: crest(fig("eagle", "sable"), "horns", "or"),
        motto: motto("TREU UND FEST", "arc_up", "argent", "sable"),
        ..Default::default()
    })
}

fn strathallen() -> Document {
    let coat = Coat::plain("or")
        .with(charge("stag_head_caboshed", "gules", 0.5, 0.58, 0.56))
        .with(Layer::ordinary("chief", Fill::pattern("tartan", "vert", "azure")))
        .with(Layer::ordinary("tressure", "vert").ord(|o| o.size = 0.6));
    grand("Clan Strathallen", "heater", coat, Achievement {
        helm: helm("barred_profile", ("or", "vert")),
        mantling: mantling("acanthus", "vert", "or"),
        crest: crest(fig("stag_lodged_regardant", "brunatre"), "laurel", ""),
        supporters: pair(fig("stag_passant", "brunatre"), fig("horse_rampant", "argent")),
        compartment: ground("flowers", "vert", "purpure"),
        slogan: motto("CREAG AN FHITHICH", "classic", "argent", "vert"),
        ..Default::default()
    })
}

fn aurelio() -> Document {
    let coat = Coat::divided("per_fess", vec!["azure".into(), "argent".into()])
        .with(charge("sun", "or", 0.5, 0.26, 0.36))
        .with(charge("cross_patonce", "gules", 0.5, 0.69, 0.38));
    grand("Cardinal Aurelio", "italian", coat, Achievement {
        crown: crown("galero_cardinal", "gules"),
        behind: behind("pale", fig("cross_patriarchal", "or")),
        motto: motto("LUX IN TENEBRIS", "banderole", "argent", "gules"),
        ..Default::default()
    })
}

fn winfrid() -> Document {
    let coat = Coat::plain("azure")
        .with(charge("agnus_dei", "argent", 0.5, 0.44, 0.72).grp(|g| g.second = some("or")))
        .with(band("base", "vert", 0.7));
    let mut d = grand("Abbey of Saint Winfrid", "gothic", coat, Achievement {
        crown: crown("mitre", "argent"),
        behind: behind("pale", fig("crosier", "or")),
        motto: motto("PAX ET LABOR", "parchment", "argent", "gules"),
        wreath: Some(Wreath { kind: "olive".into(), ..Default::default() }),
        ..Default::default()
    });
    d.style.kind = "illuminated".into();
    d
}

fn rosmere() -> Document {
    let coat = Coat::plain("argent")
        .with(band("saltire", "vert", 0.5))
        .with(row("rose", "gules", "in_cross", 5, 0.8).at(0.5, 0.5, 0.8));
    grand("Countess of Rosmere", "lozenge", coat, Achievement {
        crown: crown("earl", "gules"),
        supporters: pair(fig("greyhound_rampant", "argent"), fig("greyhound_rampant", "argent")),
        compartment: ground("flowers", "vert", "gules"),
        motto: motto("GRACE UNBROKEN", "wave", "argent", "rose"),
        collar: collar("ribbon", "azure", ""),
        ..Default::default()
    })
}

fn astramar() -> Document {
    let coat = Coat::plain("purpure")
        .with(charge("crescent", "argent", 0.5, 0.62, 0.42))
        .with(row("estoile", "or", "arc", 5, 1.0).at(0.5, 0.36, 0.72));
    grand("Principality of Astramar", "renaissance", coat, Achievement {
        crown: crown("prince", "purpure"),
        supporters: pair(fig("angel", "argent"), fig("angel", "argent")),
        compartment: ground("cloud", "argent", "celeste"),
        motto: motto("SIDERA SEQUOR", "swallow", "argent", "purpure"),
        pavilion: robe("pavilion", "azure", Fill::from("or")),
        collar: collar("chain", "azure", "star"),
        ..Default::default()
    })
}

fn karsk() -> Document {
    let coat = Coat::plain("gules")
        .with(Layer::ordinary("fess", "argent").ord(|o| o.line = Line { kind: "embattled".into(), ..Default::default() }))
        .with(row("sword", "argent", "in_fess", 1, 1.0).at(0.5, 0.48, 0.8).grp(|g| g.second = some("or")));
    grand("Marshal Karsk", "polish", coat, Achievement {
        crown: crown("marquess", "sable"),
        behind: behind("saltire", fig("mace", "or")),
        collar: collar("firesteels", "gules", "cross_paty"),
        supporters: pair(fig("eagle", "sable"), fig("eagle", "sable")),
        compartment: ground("castle_wall", "cendree", "sable"),
        motto: motto("STAND LIKE STONE", "baroque", "argent", "gules"),
        ..Default::default()
    })
}

fn penhallow() -> Document {
    let coat = Coat::plain("azure")
        .with(Layer::ordinary("chief", "argent").ord(|o| o.line = Line { kind: "wavy".into(), ..Default::default() }))
        .with(charge("lymphad", "or", 0.5, 0.62, 0.62).grp(|g| g.second = some("argent")))
        .with(row("cross_paty", "gules", "in_chief", 3, 0.5));
    let mut d = grand("Admiral Penhallow", "oval", coat, Achievement {
        crown: crown("naval", "azure"),
        behind: behind("saltire", fig("anchor", "or")),
        motto: motto("PER MARE PER TERRAM", "classic", "argent", "azure"),
        collar: collar("ribbon", "gules", "cross_maltese"),
        ..Default::default()
    });
    d.shape.ratio = 0.82;
    d
}

fn san_celio() -> Document {
    let coat = Coat::plain("celeste")
        .with(charge("peaks", "argent", 0.5, 0.62, 0.9))
        .with(charge("sun", "or", 0.5, 0.27, 0.36))
        .with(band("waves", "azure", 1.0));
    grand("Republic of San Celio", "swiss", coat, Achievement {
        crown: crown("phrygian", "gules"),
        wreath: Some(Wreath { kind: "laurel_and_oak".into(), ..Default::default() }),
        behind: behind("flags", fig("sun", "azure")),
        motto: motto("LIBERTAS ET CONCORDIA", "strap", "azure", "gules"),
        ..Default::default()
    })
}

fn hrafn() -> Document {
    let coat = Coat::striped("gyronny", 8, vec!["gules".into(), "sable".into()])
        .with(charge("dragon_ship", "or", 0.5, 0.5, 0.72));
    grand("Jarl Hrafn", "round", coat, Achievement {
        helm: helm("viking", ("gules", "sable")),
        mantling: mantling("cape", "gules", "sable"),
        crest: crest(fig("raven", "sable"), "bull_horns", "argent"),
        supporters: pair(fig("wolf_rampant", "cendree"), fig("bear_rampant", "brunatre")),
        compartment: ground("snow", "argent", "celeste"),
        motto: motto("NO TIDE TURNS US", "strap", "brunatre", "sable").map(|m| Motto { font: "carved".into(), ..m }),
        ..Default::default()
    })
}

fn falkenrath() -> Document {
    let coat = Coat::plain("or").with(charge("boar_rampant", "sable", 0.5, 0.48, 0.84).grp(|g| g.second = some("gules")));
    grand("House Falkenrath", "heater_long", coat, Achievement {
        helm: helm("great_helm", ("sable", "or")),
        mantling: mantling("slashed", "sable", "or"),
        crest: crest(fig("boar_head_erased", "sable"), "ostrich_plumes", "or"),
        motto: motto("Never Yielding", "straight", "argent", "sable").map(|m| Motto { font: "unifraktur_cook".into(), ..m }),
        ..Default::default()
    })
}

fn pavone() -> Document {
    let coat = Coat::plain("teal")
        .with(charge("peacock_in_pride", "or", 0.5, 0.55, 0.78).grp(|g| g.second = some("azure")))
        .with(row("fleur_de_lis", "or", "in_chief", 3, 0.5));
    grand("House of Pavone", "italian", coat, Achievement {
        helm: helm("royal", ("or", "teal")),
        mantling: mantling("feathered", "teal", "or"),
        crown: crown("crest_coronet", "gules"),
        crest: crest(fig("peacock", "azure"), "peacock_feathers", ""),
        motto: motto("SPLENDOR SINE UMBRA", "wave", "argent", "teal"),
        ..Default::default()
    })
}

fn highmoor() -> Document {
    let coat = Coat::plain("murrey")
        .with(Layer::ordinary("chevron", "argent").ord(|o| (o.size, o.offset) = (0.66, (0.0, -0.05))))
        .with(charge("open_book", "argent", 0.5, 0.74, 0.32).grp(|g| g.second = some("or")))
        .with(charge("lit_candelabra", "or", 0.24, 0.24, 0.3))
        .with(charge("lit_candelabra", "or", 0.76, 0.24, 0.3));
    grand("University of Highmoor", "tudor", coat, Achievement {
        helm: helm("barred_profile", ("argent", "murrey")),
        mantling: mantling("ribbons", "murrey", "argent"),
        crest: crest(fig("owl", "argent"), "rays", "or"),
        supporters: pair(fig("griffin_rampant", "argent"), fig("horse_rampant", "sable")),
        compartment: ground("grassy_mound", "vert", "or"),
        motto: motto("ASK, READ, UNDERSTAND", "classic", "argent", "murrey"),
        ..Default::default()
    })
}

fn tsurugi() -> Document {
    let coat = Coat::plain(Fill::pattern("seigaiha", "azure", "navy")).with(charge("chrysanthemum", "or", 0.5, 0.5, 0.66));
    grand("House Tsurugi", "circle", coat, Achievement {
        helm: helm("kabuto", ("gules", "or")),
        mantling: mantling("tasselled", "gules", "or"),
        supporters: pair(fig("heron", "argent"), fig("heron", "argent")),
        compartment: ground("rocky_mount", "cendree", "vert"),
        behind: behind("saltire", fig("katana", "argent")),
        motto: motto("STILL WATER, SWIFT BLADE", "parchment", "argent", "gules"),
        ..Default::default()
    })
}

fn orsova() -> Document {
    let heart = Coat::plain("gules").with(charge("mounted_knight", "argent", 0.5, 0.48, 0.8));
    let coat = Coat::plain("or")
        .with(charge("eagle_two_heads", "sable", 0.5, 0.48, 0.9).grp(|g| g.second = some("gules")))
        .with(Layer::inset("heater", heart).at(0.5, 0.45, 0.32));
    grand("Empire of Orsova", "french_modern", coat, Achievement {
        crown: crown("imperial", "gules"),
        supporters: pair(fig("bear_rampant", "brunatre"), fig("griffin_rampant", "or")),
        compartment: ground("castle_wall", "cendree", "sable"),
        behind: behind("saltire", fig("sceptre", "or")),
        collar: collar("chain", "azure", "cross_paty"),
        pavilion: robe("pavilion", "sanguine", ermine()),
        motto: motto("UNDER ONE CROWN", "baroque", "or", "gules"),
        ..Default::default()
    })
}

fn whitlock() -> Document {
    let coat = Coat::plain("azure")
        .with(Layer::ordinary("chevron", "or").ord(|o| o.size = 0.8))
        .with(charge("stag_head", "argent", 0.5, 0.74, 0.34))
        .with(charge("closed_book", "argent", 0.23, 0.25, 0.26))
        .with(charge("closed_book", "argent", 0.77, 0.25, 0.26));
    let mut d = grand("Ex libris Whitlock", "baroque", coat, Achievement {
        helm: helm("barred", ("argent", "azure")),
        mantling: mantling("baroque", "azure", "argent"),
        crest: crest(fig("stag_passant", "argent"), "", ""),
        motto: motto("EX LIBRIS WHITLOCK", "baroque", "argent", "azure"),
        ..Default::default()
    });
    d.style.kind = "bookplate".into();
    d
}
