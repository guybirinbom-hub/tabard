//! Whole achievements in one go: what usually surrounds the arms of a knight, a city, a bishop…

use super::pieces::{livery, main_figure, Livery};
use super::{compartment_inks, crown_inks};
use crate::model::*;
use crate::util::Info;

pub const SETS: &[Info] = &[
    Info::new("knight", "Knight", "Rank"),
    Info::new("baron", "Baron", "Rank"),
    Info::new("duke", "Duke", "Rank"),
    Info::new("king", "King", "Rank"),
    Info::new("bishop", "Bishop", "Church"),
    Info::new("cardinal", "Cardinal", "Church"),
    Info::new("pope", "Pope", "Church"),
    Info::new("city", "City", "Institution"),
    Info::new("university", "University", "Institution"),
    Info::new("regiment", "Regiment", "Institution"),
    Info::new("naval", "Naval", "Institution"),
    Info::new("order", "Order of chivalry", "Institution"),
    Info::new("scottish", "Scottish", "Tradition"),
    Info::new("german", "German", "Tradition"),
    Info::new("medieval", "Medieval", "Tradition"),
    Info::new("norse", "Norse", "Tradition"),
    Info::new("fantasy", "Elven", "Tradition"),
    Info::new("flag_pole", "Flag on a pole", "Flag"),
    Info::new("gonfalon", "Processional banner", "Flag"),
    Info::new("table_flag", "Table flag", "Flag"),
];

/// Puts a set around the design. Mottoes, crest and supporters that are already there stay.
pub fn apply_set(doc: &mut Document, id: &str) {
    let livery = livery(doc);
    let echo = main_figure(doc);
    let old = std::mem::take(&mut doc.achievement);
    let kit = Kit { livery, crest: echo.crest };
    let mut a = kit.build(id);
    if let (Some(m), Some(old)) = (&mut a.motto, old.motto.as_ref().or(old.slogan.as_ref())) {
        m.text = old.text.clone();
    }
    if let (Some(m), Some(old)) = (&mut a.slogan, &old.slogan) {
        m.text = old.text.clone();
    }
    if a.crest.is_some() && old.crest.is_some() {
        a.crest = old.crest;
    }
    if a.supporters.is_some() && old.supporters.is_some() {
        a.supporters = old.supporters;
    }
    doc.achievement = a;
    if matches!(id, "flag_pole" | "gonfalon" | "table_flag") {
        let want = if id == "gonfalon" { "banner_swallowtail" } else { "flag" };
        let is_flag = crate::util::find(crate::shapes::ALL, &doc.shape.kind).is_some_and(|i| matches!(i.group, "Flags" | "Banners"));
        if !is_flag {
            doc.shape = Shape::of(want);
        }
    }
}

struct Kit {
    livery: Livery,
    crest: Figurine,
}

impl Kit {
    fn helm(&self, kind: &str) -> Option<Helm> {
        let torse_inks = (self.livery.metal, self.livery.colour);
        Some(Helm { kind: kind.into(), torse_inks, ..Default::default() })
    }

    fn royal_helm(&self) -> Option<Helm> {
        self.helm("royal").map(|h| Helm { metal: "or".into(), torse: false, ..h })
    }

    fn mantling(&self, kind: &str) -> Option<Mantling> {
        Some(self.livery.mantling(kind))
    }

    fn crest(&self) -> Option<Crest> {
        Some(Crest { figure: self.crest.clone(), ..Default::default() })
    }

    /// The arms' own figure between something.
    fn crest_between(&self, between: &str, fill: Option<Fill>) -> Option<Crest> {
        Some(Crest { figure: self.crest.clone(), between: between.into(), between_fill: fill })
    }

    fn motto(&self, text: &str, kind: &str) -> Option<Motto> {
        Some(Motto { text: text.into(), kind: kind.into(), back: self.livery.colour, ..Default::default() })
    }

    fn collar(&self, kind: &str, badge: &str) -> Option<Collar> {
        Some(Collar { kind: kind.into(), enamel: self.livery.colour, badge: badge.into(), ..Default::default() })
    }

    fn build(&self, id: &str) -> Achievement {
        let none = Achievement::default();
        let colour = Fill::from(self.livery.colour);
        match id {
            "knight" => Achievement {
                helm: self.helm("barred"),
                mantling: self.mantling("acanthus"),
                crest: self.crest(),
                motto: self.motto("FORTITER ET FIDELITER", "classic"),
                ..none
            },
            "baron" => Achievement {
                helm: self.helm("barred_profile"),
                crown: crown("baron"),
                mantling: self.mantling("acanthus"),
                crest: self.crest(),
                supporters: supporters("griffin_rampant", "griffin_rampant"),
                compartment: compartment("grassy_mound"),
                motto: self.motto("VIRTUTE ET LABORE", "classic"),
                ..none
            },
            "duke" => Achievement {
                crown: crown("duke"),
                supporters: supporters("lion_rampant", "lion_rampant"),
                compartment: compartment("bar"),
                pavilion: Some(Pavilion { outer: colour, ..Default::default() }),
                motto: self.motto("NOBLESSE OBLIGE", "classic"),
                ..none
            },
            "king" => Achievement {
                helm: self.royal_helm(),
                crown: crown("royal"),
                mantling: Some(Mantling { outer: "or".into(), lining: Fill::pattern("ermine", "argent", "sable"), ..Default::default() }),
                crest: Some(Crest { figure: Figurine::new("lion_passant_guardant", "or"), ..Default::default() }),
                supporters: Some(Supporters {
                    dexter: Some(Figurine::new("lion_rampant", "or")),
                    sinister: Some(Figurine { second: Some("or".into()), ..Figurine::new("unicorn_rampant", "argent") }),
                }),
                compartment: compartment("flowers"),
                collar: Some(Collar { kind: "garter".into(), text: "HONI SOIT QUI MAL Y PENSE".into(), badge: String::new(), ..Default::default() }),
                motto: self.motto("PRO REGE ET LEGE", "classic"),
                ..none
            },
            "bishop" => Achievement {
                crown: crown("galero_bishop"),
                behind: behind("pale", "cross_latin"),
                motto: self.motto("FIAT VOLUNTAS TUA", "arc_down"),
                ..none
            },
            "cardinal" => Achievement {
                crown: crown("galero_cardinal"),
                behind: behind("pale", "cross_patriarchal"),
                motto: self.motto("IN TE DOMINE SPERAVI", "arc_down"),
                ..none
            },
            "pope" => Achievement {
                crown: crown("papal_tiara"),
                behind: Some(Behind {
                    kind: "saltire".into(),
                    figure: Figurine { second: Some("argent".into()), ..Figurine::new("key", "or") },
                }),
                motto: self.motto("SERVUS SERVORUM DEI", "arc_down"),
                ..none
            },
            "city" => Achievement {
                crown: crown("mural"),
                supporters: supporters("lion_rampant", "lion_rampant"),
                compartment: compartment("castle_wall"),
                motto: self.motto("CONCORDIA CIVITATIS", "straight"),
                ..none
            },
            "university" => Achievement {
                crest: Some(Crest { figure: Figurine::new("open_book", "argent"), between: "rays".into(), between_fill: None }),
                wreath: Some(Wreath { kind: "laurel_and_oak".into(), ..Default::default() }),
                motto: self.motto("SAPIENTIA ET VERITAS", "swallow"),
                ..none
            },
            "regiment" => Achievement {
                crown: crown("royal"),
                behind: Some(Behind { kind: "spears".into(), figure: Figurine::new("sword", colour) }),
                wreath: Some(Wreath { kind: "laurel".into(), ..Default::default() }),
                motto: self.motto("SEMPER PARATUS", "double_fold"),
                ..none
            },
            "naval" => Achievement {
                crown: crown("naval"),
                supporters: supporters("seahorse", "seahorse"),
                behind: behind("saltire", "anchor"),
                compartment: compartment("waves"),
                motto: self.motto("PER MARE PER TERRAM", "wave"),
                ..none
            },
            "order" => Achievement {
                crown: crown("prince"),
                collar: self.collar("firesteels", "cross_maltese"),
                pavilion: Some(Pavilion { kind: "cloak".into(), outer: colour, ..Default::default() }),
                ..none
            },
            "scottish" => Achievement {
                helm: self.helm("close_helm"),
                mantling: self.mantling("slashed"),
                crest: self.crest(),
                supporters: supporters("unicorn_rampant", "stag_passant"),
                compartment: Some(Compartment { second: "purpure".into(), ..compartment("flowers").unwrap_or_default() }),
                slogan: self.motto("EVER READY", "arc_up"),
                ..none
            },
            "german" => Achievement {
                helm: self.helm("tilting"),
                mantling: self.mantling("baroque"),
                crown: crown("german_noble"),
                crest: self.crest_between("horns", Some(colour)),
                ..none
            },
            "medieval" => Achievement {
                helm: self.helm("great_helm"),
                mantling: self.mantling("cape"),
                crest: self.crest_between("wings", Some(colour)),
                ..none
            },
            "norse" => Achievement {
                helm: self.helm("viking"),
                mantling: self.mantling("feathered"),
                behind: behind("saltire", "axe"),
                compartment: compartment("rocky_mount"),
                ..none
            },
            "fantasy" => Achievement {
                crown: crown("elven"),
                supporters: supporters("stag_passant", "stag_passant"),
                wreath: Some(Wreath { kind: "vine".into(), second: "or".into(), ..Default::default() }),
                compartment: compartment("flowers"),
                motto: self.motto("NAMÁRIË", "banderole"),
                ..none
            },
            "flag_pole" => Achievement { hardware: Some(Hardware { cords: true, ..Default::default() }), ..none },
            "gonfalon" => Achievement {
                hardware: Some(Hardware { pole: "crossbar".into(), finial: "cross".into(), fringe: true, cords: true, ..Default::default() }),
                ..none
            },
            "table_flag" => Achievement {
                hardware: Some(Hardware { pole: "table_stand".into(), finial: "ball".into(), fringe: true, ..Default::default() }),
                ..none
            },
            _ => none,
        }
    }
}

fn crown(kind: &str) -> Option<Crown> {
    let (metal, cap, gems) = crown_inks(kind);
    Some(Crown { kind: kind.into(), metal, cap, gems, scale: 1.0 })
}

fn compartment(kind: &str) -> Option<Compartment> {
    let (fill, second) = compartment_inks(kind);
    Some(Compartment { kind: kind.into(), fill: fill.into(), second })
}

fn supporters(left: &str, right: &str) -> Option<Supporters> {
    let figure = |id: &str| Some(Figurine::new(id, if id == "unicorn_rampant" { "argent" } else { "or" }));
    Some(Supporters { dexter: figure(left), sinister: figure(right) })
}

fn behind(kind: &str, charge: &str) -> Option<Behind> {
    Some(Behind { kind: kind.into(), figure: Figurine::new(charge, "or") })
}
