//! What each theme is made of.
//!
//! The tables are word lists: `"lion_rampant*3 eagle"` picks the lion three times out of four.
//! Liveries are three inks: field, figure, companion. The figure shows up on both others, so every
//! layout can put figures on the field and on the companion.

use crate::util::{Info, Rng};

/// What kind of object a theme makes; decides which layouts can stand in for each other when a
/// different shape is asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Realm {
    Arms,
    Flag,
    Badge,
}

/// Where names come from; see [`super::words`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Naming {
    House,
    Kingdom,
    County,
    Clan,
    German,
    French,
    Italian,
    Polish,
    Spanish,
    Nordic,
    Eastern,
    Mon,
    Nation,
    Revolution,
    African,
    Island,
    Space,
    Fleet,
    Football,
    University,
    Military,
    Naval,
    Guild,
    Tavern,
    Elven,
    Dwarven,
    Orcish,
    Dark,
    Wizard,
    Pirate,
    Druid,
    Corporate,
    Sports,
    Scout,
    Wine,
    Abbey,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tongue {
    Latin,
    English,
    Either,
}

pub struct Theme {
    pub info: Info,
    pub about: &'static str,
    pub realm: Realm,
    pub shapes: &'static str,
    /// Layouts from [`super::schemes`].
    pub schemes: &'static str,
    /// Principal charges.
    pub charges: &'static str,
    /// Small companions; empty = chosen to suit the principal charge.
    pub small: &'static str,
    pub liveries: &'static str,
    /// Separated by commas, because names have spaces.
    pub palettes: &'static str,
    pub styles: &'static str,
    /// Lines of partition besides plain.
    pub lines: &'static str,
    pub fonts: &'static str,
    pub naming: Naming,
    /// Topics of the mottoes that suit.
    pub mottoes: &'static str,
    pub tongue: Tongue,
    pub regalia: Regalia,
}

/// What can stand around the field; an empty list leaves the thing out.
pub struct Regalia {
    pub helms: &'static str,
    pub mantlings: &'static str,
    pub crowns: &'static str,
    /// The crown rests on the field, without a helm.
    pub crown_only: bool,
    pub supporters: &'static str,
    pub grounds: &'static str,
    pub scrolls: &'static str,
    /// What the crest stands between.
    pub between: &'static str,
    pub wreaths: &'static str,
    /// `kind:charge`
    pub behind: &'static str,
    pub collars: &'static str,
    pub pavilions: &'static str,
    /// Pole tops, for flags.
    pub finials: &'static str,
}

const CLASSIC: &str = "azure/or/gules*4 gules/or/azure*4 gules/argent/azure*4 azure/argent/gules*4 sable/or/gules*3 \
    sable/argent/gules*3 argent/gules/or*3 argent/azure/or*2 or/gules/argent*2 or/azure/argent*2 or/sable/argent*3 \
    vert/or/gules*2 vert/argent/gules*2 argent/sable/or*3 argent/vert/or purpure/or/azure purpure/argent/sable \
    gules/or/sable*2 azure/or/sable argent/azure/or or/vert/argent";

const PLAIN_ARMS: &str = "lone*3 triple*3 party*2 countered*2 bare_ordinary*2 striped*2 between*4 charged*4 chief*4 bordered*3 \
    pile flaunches chevron_field*2 semy*2 canton crossed scene quarterly*3 impaled grand*3 heart*2 stacked*2";

const PLAIN_FLAG: &str = "tribar*3 tribar_charged*3 pales*3 pales_charged*2 bicolour nordic cross canton_flag*2 triangle*2 disc rays \
    saltire diagonal stripes band*2 serrated lone_flag*2 lozenge star_ring border wave pall hoist*2";

const PLAIN_BADGE: &str = "ring*5 scene_ring*3 topped*2 plain_ring*2 rosette";

const ARMS_REGALIA: Regalia = Regalia {
    helms: "barred_profile*2 tilting*2 close_helm",
    mantlings: "acanthus*3 baroque*2 slashed ribbons",
    crowns: "crest_coronet",
    crown_only: false,
    supporters: "lion_rampant*3 griffin_rampant*2 unicorn_rampant horse_rampant stag_passant wolf_rampant greyhound_rampant*2 eagle bear_rampant",
    grounds: "grassy_mound*3 flowers rocky_mount bar",
    scrolls: "classic*3 double_fold*2 baroque banderole wave",
    between: "wings*2 horns ostrich_plumes",
    wreaths: "",
    behind: "",
    collars: "",
    pavilions: "",
    finials: "spear*3 spade crown ball",
};

const FLAG_REGALIA: Regalia = Regalia {
    helms: "",
    mantlings: "",
    crowns: "",
    crown_only: true,
    supporters: "",
    grounds: "",
    scrolls: "",
    between: "",
    wreaths: "",
    behind: "",
    collars: "",
    pavilions: "",
    finials: "spear*3 spade ball eagle star",
};

const BADGE_REGALIA: Regalia = Regalia {
    scrolls: "classic*3 swallow*2 arc_down banderole",
    wreaths: "laurel*3 oak laurel_and_oak",
    ..FLAG_REGALIA
};

const ARMS: Theme = Theme {
    info: Info::new("", "", ""),
    about: "",
    realm: Realm::Arms,
    shapes: "heater*5 heater_long french_old*2 swiss gothic spanish",
    schemes: PLAIN_ARMS,
    charges: "lion_rampant*4 lion_passant eagle*2 griffin_rampant boar_head_erased stag_head_caboshed wolf_rampant castle fleur_de_lis",
    small: "",
    liveries: CLASSIC,
    palettes: "Classic*4, Medieval pigments, Royal velvet, British heralds",
    styles: "armorial*8 illuminated heraldic_print",
    lines: "engrailed*3 wavy*2 embattled*2 indented*2 invected dancetty nebuly raguly",
    fonts: "cinzel*3 im_fell cormorant_sc",
    naming: Naming::House,
    mottoes: "war loyal hope",
    tongue: Tongue::Latin,
    regalia: ARMS_REGALIA,
};

const FLAG: Theme = Theme {
    realm: Realm::Flag,
    shapes: "flag",
    schemes: PLAIN_FLAG,
    charges: "mullet*4 sun_rays crescent eagle lion_rampant",
    small: "mullet",
    liveries: "azure/argent/gules*4 gules/argent/azure*3 vert/or/gules*3 azure/or/gules*2 gules/or/vert*2 vert/argent/gules*2 \
        sable/or/gules*2 gules/argent/sable azure/or/vert argent/gules/or*2 argent/azure/celeste*2 argent/vert/or navy/or/gules \
        teal/or/navy celeste/argent/azure*2 sanguine/argent/navy or/azure/argent",
    palettes: "Classic*3, Modern flags*2, Bauhaus, British heralds, Pan-Slavic",
    styles: "armorial*9 flat",
    lines: "wavy indented",
    fonts: "cinzel plain",
    naming: Naming::Nation,
    mottoes: "free hope land",
    tongue: Tongue::Either,
    regalia: FLAG_REGALIA,
    ..ARMS
};

const BADGE: Theme = Theme {
    realm: Realm::Badge,
    shapes: "circle*6 scalloped_seal rosette",
    schemes: PLAIN_BADGE,
    regalia: BADGE_REGALIA,
    ..ARMS
};

macro_rules! themes {
    ($($base:ident $id:literal, $name:literal, $group:literal, $about:literal { $($field:ident: $value:expr),* $(,)? })*) => {
        pub const ALL: &[Theme] = &[$(Theme { info: Info::new($id, $name, $group), about: $about, $($field: $value,)* ..$base }),*];
        pub const INFOS: &[Info] = &[$(Info::new($id, $name, $group)),*];
    };
}

themes! {
    ARMS "medieval_knight", "Medieval knight", "Heraldry", "Bold, few colours, made to be known across a field" {
        shapes: "heater*6 heater_long*2 heater_straight*2 bouche norman",
        schemes: "lone*4 triple*4 bare_ordinary*4 striped*3 countered*3 party*2 between*4 charged*3 chief*3 bordered*3 canton semy*2 \
            pile flaunches chevron_field stacked*2 crossed quarterly impaled heart",
        charges: "lion_rampant*6 lion_passant_guardant*2 eagle*3 boar_head_erased*2 wolf_rampant griffin_rampant*2 cross_moline cross_paty \
            fleur_de_lis*2 escallop*2 stag_head_caboshed bull_head_caboshed bear_rampant dragon_rampant arm_embowed_vambraced_holding_sword \
             raven cinquefoil crescent martlet*2 maunch water_bouget fetterlock chough escarbuncle",
        palettes: "Classic*4, Medieval pigments*2, Illuminated manuscript",
        styles: "armorial*9 illuminated*2 parchment",
        lines: "engrailed*4 indented*3 embattled*2 wavy dancetty*2 invected raguly",
        naming: Naming::House,
        regalia: Regalia { helms: "great_helm*4 bascinet*2 barred_profile", mantlings: "cape*3 slashed*2 acanthus", crowns: "", supporters: "", scrolls: "parchment*2 classic straight", ..ARMS_REGALIA },
    }

    ARMS "royal_house", "Royal house", "Heraldry", "Quarters, crowns and supporters for a dynasty" {
        shapes: "french_modern*3 heater*3 english*2 baroque spanish*2 renaissance",
        schemes: "quarterly*7 heart*4 lone*3 bordered*4 grand*2 semy*4 stacked*2 impaled charged between chief*2",
        charges: "lion_rampant*5 eagle*3 eagle_two_heads*2 lion_passant_guardant*3 griffin_rampant fleur_de_lis*3 dragon_passant unicorn_rampant harp castle",
        small: "fleur_de_lis*4 crown*2 rose*2 mullet cross_paty",
        liveries: "azure/or/gules*6 gules/or/azure*6 purpure/or/gules*2 or/gules/argent*2 gules/argent/azure*2 argent/gules/or*2 or/azure/argent sable/or/gules",
        palettes: "Royal velvet*3, Classic*3, British heralds, French armorial",
        lines: "engrailed*2 embattled",
        naming: Naming::Kingdom,
        mottoes: "loyal law faith crown",
        regalia: Regalia { helms: "royal*3", mantlings: "baroque*2 acanthus*3", crowns: "royal*2 st_edward*2 imperial tudor spanish",
            grounds: "flowers*2 grassy_mound*2 ironwork bar", collars: "garter*2 fleur_de_lis firesteels", pavilions: "mantle*3 pavilion", ..ARMS_REGALIA },
    }

    ARMS "scottish_clan", "Scottish clan", "Heraldry", "Lions within the tressure, thistles, tartan, a war cry" {
        shapes: "heater*4 targe*2 french_modern round",
        schemes: "tressured*6 lone*4 bordered*3 quarterly*3 between*3 chief*3 stacked triple*3 countered bare_ordinary galley*2 charged",
        charges: "lion_scottish*4 lion_rampant*3 stag_head_caboshed*4 boar_head_erased*4 lymphad*3 thistle*3 eagle*2 raven arm_embowed_holding_sabre wolf_head_erased",
        small: "thistle*3 mullet*3 crescent*2 cinquefoil*2 boar_head_erased",
        liveries: "or/gules/argent*5 azure/argent/gules*5 argent/azure/or*3 gules/argent/azure*2 azure/or/gules*3 or/sable/argent argent/sable/or*2 vert/argent/gules argent/gules/or*2",
        palettes: "Classic*4, Earthy, Winter, British heralds",
        lines: "engrailed*4 indented wavy raguly",
        naming: Naming::Clan,
        mottoes: "war loyal beast",
        tongue: Tongue::Either,
        regalia: Regalia { helms: "tilting*2 close_helm*2", supporters: "stag_passant*3 unicorn_rampant*3 horse_rampant greyhound_rampant wolf_rampant lion_rampant", grounds: "grassy_mound*2 rocky_mount*3 flowers",
            behind: "saltire:sword*2", wreaths: "thistle", ..ARMS_REGALIA },
    }

    ARMS "polish_herb", "Polish herb", "Heraldry", "One house mark shared by a hundred families" {
        shapes: "polish*6 swiss french_modern",
        schemes: "mark*7 lone*4 crossed*3 triple countered charged",
        charges: "horseshoe*4 arrow*3 crescent*3 cross_paty*2 sword*2 anchor axe*2 key boar_head_erased bull_head_caboshed*2 mounted_knight*2 eagle ram_passant stag_passant lion_rampant*2 rose garb",
        small: "cross_paty*4 mullet*3 crescent*2 arrow roundel",
        liveries: "gules/argent/azure*8 azure/argent/gules*5 azure/or/gules*4 gules/or/azure*3 or/sable/argent argent/gules/or",
        palettes: "Classic*4, Faded antique, Medieval pigments",
        lines: "embattled wavy",
        naming: Naming::Polish,
        mottoes: "war loyal faith free",
        regalia: Regalia { helms: "barred*3 barred_profile*2", mantlings: "baroque*3 acanthus*2", crowns: "crest_coronet*3 ancient", between: "ostrich_plumes*3 wings", supporters: "", ..ARMS_REGALIA },
    }

    ARMS "spanish_realm", "Spanish realm", "Heraldry", "Castles, lions, wide borders of charges" {
        shapes: "spanish*6 portuguese*3 oval",
        schemes: "bordered*8 quarterly*5 party*3 lone*3 heart*3 striped*3 scene*2 between chief impaled triple",
        charges: "castle*5 lion_rampant*5 eagle*3 wolf_passant*3 tree*3 tower*2 cross_santiago*2 bull_passant oak sword chain_ring escallop",
        small: "castle*3 saltire*4 fleur_de_lis*2 escallop*2 mullet cross_couped roundel",
        liveries: "gules/or/azure*7 or/gules/argent*3 argent/purpure/or*2 azure/or/gules*3 vert/or/gules*2 argent/gules/or*2 gules/argent/vert*2 or/sable/argent",
        palettes: "Classic*4, Desert, Medieval pigments",
        lines: "embattled engrailed",
        naming: Naming::Spanish,
        mottoes: "faith war crown sea",
        regalia: Regalia { helms: "barred_profile*3", crowns: "spanish*3 marquess ancient", supporters: "lion_rampant*2 griffin_rampant", collars: "escallops chain firesteels", ..ARMS_REGALIA },
    }

    BADGE "japanese_mon", "Japanese mon", "Heraldry", "One plant or bird, one colour, perfectly round" {
        shapes: "circle*10 banner*2 square",
        schemes: "mon_wheel*8 mon_lone*5 mon_ring*4",
        charges: "ginkgo_leaf*3 fan*3 chrysanthemum*3 cinquefoil*3 butterfly*2 bamboo*2 swallow shuriken arrowhead*2 lozenge*2 dragonfly turtle lotus*2 standing_heron \
            clover*2 flying_raven mascle*2 roundel katana torii maple_leaf_canadian*2 oak_leaf*2 vine_leaf escallop",
        small: "roundel ginkgo_leaf mascle",
        liveries: "sable/argent/gules*5 argent/sable/gules*5 azure/argent/gules*4 gules/argent/sable*3 navy/argent/gules*3 purpure/argent/sable*2 vert/argent/sable argent/gules/sable*2 navy/or/gules sable/or/gules",
        palettes: "Japanese dyes*6, Classic",
        styles: "armorial*5 flat*3 paper_cut*2 ink_wash heraldic_print",
        lines: "",
        fonts: "plain",
        naming: Naming::Mon,
        mottoes: "peace flower",
        tongue: Tongue::English,
        regalia: Regalia { helms: "kabuto", scrolls: "", wreaths: "", ..BADGE_REGALIA },
    }

    ARMS "english_county", "English county", "Civic", "Waves, roses and wheatsheaves under a mural crown" {
        shapes: "heater*3 english*3 french_modern",
        schemes: "chief*4 stacked*4 between*3 charged*4 grand*4 waves*4 chevron_field*2 bordered*2 party*2 quarterly triple scene*2",
        charges: "rose*3 garb*3 lion_passant_guardant*2 stag_passant*2 oak*2 castle*2 ram_passant swan*2 lymphad*2 sword horse_passant*2 crosier bridge ships_wheel",
        small: "rose*4 garb*2 escallop*2 martlet*2 acorn trefoil mullet crown",
        liveries: "azure/or/gules*3 vert/or/gules*4 gules/or/vert*3 azure/argent/gules*2 vert/argent/gules*2 or/azure/argent or/vert/argent*2 argent/gules/or*2 argent/azure/or",
        palettes: "British heralds*4, Classic*3, Arts and crafts",
        lines: "wavy*5 embattled*4 engrailed*2 invected",
        naming: Naming::County,
        mottoes: "land work law city",
        tongue: Tongue::Either,
        regalia: Regalia { helms: "close_helm*3", crowns: "mural*4", supporters: "lion_rampant*2 stag_passant*2 horse_rampant*2 bull_passant*2 heron greyhound_rampant*2 talbot_sejant swan",
            grounds: "grassy_mound*4 flowers*3 waves", between: "wings ostrich_plumes", ..ARMS_REGALIA },
    }

    ARMS "german_city", "German free city", "Civic", "Eagles, keys and gates, cut clean" {
        shapes: "french_old*4 german*3 heater*2 renaissance",
        schemes: "lone*4 scene*5 party*4 impaled*2 countered*3 stacked*3 bare_ordinary*2 striped*2 chief*2 crossed*3 charged between chevron_field",
        charges: "eagle*5 castle_twin_towered*3 castle*3 tower*2 key*2 bear_rampant*3 lion_rampant*2 wolf_rampant*2 wheel*2 linden_leaf boar_rampant bull_head_caboshed cross_paty horse_rampant griffin_rampant monk",
        small: "mullet*2 linden_leaf*2 key*2 rose*2 roundel wheel",
        liveries: "or/sable/argent*6 argent/gules/or*4 gules/argent/azure*5 argent/sable/or*2 sable/or/gules*3 azure/or/gules*2 azure/argent/gules*2 or/gules/argent or/azure/argent",
        palettes: "German blazonry*4, Classic*3, Swiss cantons",
        styles: "armorial*8 heraldic_print*2 woodcut",
        lines: "embattled*3 indented*3 wavy*2 fir_twig dovetailed",
        fonts: "unifraktur_cook*3 grenze_gotisch germania_one",
        naming: Naming::German,
        mottoes: "city trade law",
        regalia: Regalia { helms: "barred*3 tilting*3", mantlings: "acanthus*3 slashed", crowns: "mural*4 german_noble", between: "horns*3 wings*3 bull_horns", supporters: "lion_rampant*3 griffin_rampant*3 eagle bear_rampant", grounds: "ironwork*2 bar castle_wall", ..ARMS_REGALIA },
    }

    ARMS "french_commune", "French commune", "Civic", "A chief of lilies, a river, vines and wheat" {
        shapes: "french_modern*7 french_old*2",
        schemes: "chief*6 stacked*3 scene*4 waves*3 grand*3 party*3 quarterly*2 semy*3 between*3 crossed charged*2 triple lone",
        charges: "tower*2 castle*2 lion_rampant*2 cock*2 grape_bunch*2 oak*2 bridge*2 key*2 lamb cross_occitan church stag_passant wolf_passant garb lymphad salmon eagle fleur_de_lis",
        small: "fleur_de_lis*7 mullet*2 crescent*2 garb roundel grape_bunch",
        liveries: "azure/or/gules*7 gules/or/azure*3 gules/argent/azure*3 azure/argent/gules*3 vert/argent/azure*2 vert/or/gules argent/azure/or or/azure/argent argent/gules/or",
        palettes: "French armorial*4, Classic*3",
        lines: "wavy*4 embattled*2 engrailed dancetty",
        naming: Naming::French,
        mottoes: "land city peace drink",
        regalia: Regalia { helms: "", crowns: "mural*4", crown_only: true, supporters: "", wreaths: "laurel_and_oak*3 vine*2 wheat*2 oak", ..ARMS_REGALIA },
    }

    ARMS "italian_comune", "Italian comune", "Civic", "Crosses and towers inside laurel and oak" {
        shapes: "italian*3 french_modern*3 oval*2 renaissance baroque",
        schemes: "party*4 lone*4 scene*4 bare_ordinary*2 striped*2 stacked*3 impaled*2 chief*3 charged*2 crossed bordered",
        charges: "tower*3 castle*2 lion_rampant*3 eagle*3 dragon_passant*2 cross_paty griffin_rampant*2 horse_salient wolf_statant*2 olive tree*2 bull_passant sun_in_glory*2 rose",
        small: "mullet*4 rose*2 fleur_de_lis*3 roundel crescent",
        liveries: "gules/argent/azure*5 azure/or/gules*4 argent/gules/or*5 gules/or/azure*3 vert/argent/gules*2 azure/argent/gules*2 or/sable/argent or/azure/argent",
        palettes: "Italian stemmi*4, Classic*3",
        lines: "embattled_ghibelline*3 embattled*2 wavy indented",
        naming: Naming::Italian,
        mottoes: "city faith free",
        regalia: Regalia { helms: "", crowns: "mural*4", crown_only: true, supporters: "", wreaths: "laurel_and_oak*5 olive", scrolls: "banderole*2 classic", ..ARMS_REGALIA },
    }

    FLAG "nordic", "Nordic", "Flags", "Off-centre crosses and northern beasts" {
        shapes: "flag*5 swallowtail_tongue nordic_tongue swallowtail",
        schemes: "nordic*12 nordic_canton*3 lone_flag*2 bicolour wave*2 quarters",
        charges: "lion_rampant*2 raven*2 bear_passant ram_passant falcon drakkar*2 dragon_ship snowflake triskele",
        liveries: "azure/or/argent*3 gules/argent/azure*4 azure/argent/gules*4 argent/azure/or*2 vert/argent/gules vert/or/gules gules/or/vert navy/argent/gules*2 \
            argent/vert/sable celeste/argent/azure teal/argent/gules gules/argent/sable or/gules/argent",
        palettes: "Nordic flags*5, Classic, Winter*2",
        naming: Naming::Nordic,
        mottoes: "sea land free",
        regalia: Regalia { finials: "ball*3 spear spade", ..FLAG_REGALIA },
    }

    FLAG "national", "National flag", "Flags", "Simple enough to draw from memory" {
        shapes: "flag",
        schemes: "tribar_charged*3 pales_charged*2 canton_flag*3 triangle*3 disc*3 rays*2 saltire diagonal*2 stripes*3 band*3 serrated lone_flag*3 lozenge*2 border wave pall*2 hoist*3 cross nordic quarters",
        charges: "mullet*6 sun_rays*3 crescent*2 star_and_crescent*2 eagle*2 sun_with_face palm_tree cedar maple_leaf_canadian dragon_druk lion_rampant torch garb",
    }

    FLAG "tricolour", "Tricolour", "Flags", "Three bands: the hardest flag to get right" {
        schemes: "tribar*8 pales*8 tribar_charged*3 pales_charged*3 band*2 diagonal hoist",
        charges: "mullet*3 eagle*2 sun_rays*2 crown garb harp cedar lion_rampant crescent",
        liveries: "azure/argent/gules*4 vert/argent/gules*3 gules/argent/vert*2 gules/or/vert*2 vert/or/gules*3 sable/or/gules*2 vert/argent/orange*2 azure/or/gules*2 \
            gules/argent/azure*2 sable/argent/gules navy/argent/gules azure/argent/orange teal/argent/orange purpure/argent/vert argent/gules/sable or/azure/argent gules/argent/sable",
        palettes: "Classic*3, Modern flags*2, Bauhaus*2, Pan-Slavic*2, Nordic flags",
    }

    FLAG "revolution", "Revolutionary flag", "Flags", "Rays, stars, tools and torches" {
        schemes: "rays*4 lone_flag*5 canton_flag*3 triangle*3 diagonal*4 bicolour*3 band*2 disc*2 serrated corner_rays*3 lozenge",
        charges: "raised_fist*4 mullet*6 gear_hammer*3 torch*4 sickle*2 breaking_chain*2 lightning sun_rays*3 crossed_axes pitchfork wheat star flame*2",
        liveries: "gules/or/sable*7 sable/gules/or gules/argent/sable*4 sable/argent/gules*3 sable/or/gules*3 vert/or/gules*2 gules/or/vert azure/or/gules",
        palettes: "Wartime poster*4, Bauhaus*3, Classic*2",
        styles: "armorial*6 travel_poster*2 risograph*2 flat",
        naming: Naming::Revolution,
        mottoes: "free fire work",
        tongue: Tongue::Either,
    }

    FLAG "african_union", "African union colours", "Flags", "Green, gold, red and black with a clear emblem" {
        schemes: "tribar*2 tribar_charged*4 pales*2 pales_charged*4 triangle*5 band*4 diagonal*3 disc*2 hoist*3 rays canton_flag stripes",
        charges: "mullet*7 round_shield*2 lion_rampant*2 eagle*2 sun_rays*3 baobab*2 crescent*2 djembe elephant*2 torch spear africa",
        small: "mullet*6 crescent spear",
        liveries: "vert/or/gules*8 gules/or/vert*6 sable/or/gules*3 vert/or/sable*4 sable/or/vert*3 azure/or/gules*2 vert/argent/gules sable/argent/gules teal/or/gules",
        palettes: "Pan-African*6, Classic*2, Modern flags",
        naming: Naming::African,
        mottoes: "free land peace work",
    }

    FLAG "island", "Island state", "Flags", "Sun, palms and a bright sea" {
        schemes: "scene_flag*4 waves_flag*5 canton_flag*2 triangle*2 disc*4 rays*3 diagonal*4 lone_flag*3 wave*3 stripes band*2 star_ring*2 hoist*2",
        charges: "palm_tree*4 leaning_palm*2 sun_rays*4 escallop*2 sea_turtle*3 caravel*2 mullet*3 dolphin*2 bird_of_paradise*2 seagull leaping_dolphin*2 starfish*2 nautilus_shell crescent manta_ray",
        small: "mullet*5 escallop",
        liveries: "azure/or/celeste*4 celeste/or/azure celeste/argent/azure*4 teal/or/navy*4 azure/argent/teal*3 navy/or/teal*3 teal/argent/orange*3 azure/or/vert*2 vert/or/azure*2 gules/or/azure navy/argent/celeste",
        palettes: "Ocean*4, Classic*2, Modern flags*2",
        naming: Naming::Island,
        mottoes: "sea peace land hope",
        tongue: Tongue::Either,
    }

    BADGE "orthodox", "Eastern orthodox", "Faith", "Icons, crosses and double eagles on old gold" {
        shapes: "circle*3 octofoil*2 quatrefoil_barbed*2 arch oval banner_ogee*2 gonfalon",
        schemes: "ring*5 plain_ring*5 rosette*2 iconic*5",
        charges: "cross_orthodox*5 cross_patriarchal*3 eagle_two_heads*4 onion_domed_cathedral*2 angel*2 cross_bottony*2 chalice open_book dove_displayed*2",
        small: "cross_couped*3 mullet*2 cross_fitchy",
        liveries: "gules/or/azure*4 purpure/or/gules*4 azure/or/gules*4 sable/or/gules*2 or/gules/azure*2 sanguine/or/navy*2 vert/or/gules",
        palettes: "Byzantine court*6, Illuminated manuscript*2, Royal velvet",
        styles: "armorial*6 illuminated*3 mosaic*2 gold",
        fonts: "ruslan*3 cinzel metamorphous",
        naming: Naming::Eastern,
        mottoes: "faith light peace",
        regalia: Regalia { scrolls: "parchment*2 banderole*2 classic", wreaths: "olive*2 palm vine", ..BADGE_REGALIA },
    }

    ARMS "abbey", "Abbey and bishopric", "Faith", "Crosiers, keys and the lamb" {
        shapes: "vesica*2 heater*3 french_modern*2 oval*2 gothic*2",
        schemes: "crossed*5 lone*3 impaled*3 chief*3 party*2 between*3 bare_ordinary*2 semy*3 quarterly*2 charged*3 bordered*2 stacked*2",
        charges: "crosier*4 key*4 agnus_dei*3 cross_paty*2 cross_moline*2 chalice*3 mitre*2 dove*3 cross_patriarchal*2 eagle*2 angel escallop*3 bell*2 open_book*2 church cross_celtic sword heart",
        small: "escallop*3 fleur_de_lis*3 cross_couped*2 cross_crosslet*3 mullet*2 rose*2",
        liveries: "azure/or/gules*4 gules/argent/azure*3 azure/argent/gules*4 gules/or/azure*2 sable/argent/gules*2 purpure/or/gules*2 argent/gules/or*2 argent/sable/or*2 vert/or/gules or/gules/argent",
        palettes: "Illuminated manuscript*3, Classic*4, Stained glass, Limoges enamel",
        styles: "armorial*8 illuminated*2 stained_glass engraving",
        lines: "engrailed*2 wavy flory_counter_flory indented",
        fonts: "uncial_antiqua cinzel*2 im_fell",
        naming: Naming::Abbey,
        mottoes: "faith peace light",
        regalia: Regalia { helms: "", crowns: "mitre*3 galero_bishop*3 galero_archbishop galero_cardinal", crown_only: true, supporters: "", behind: "pale:crosier*3 pale:cross_patriarchal*2 saltire:key*2 saltire:crosier", ..ARMS_REGALIA },
    }

    BADGE "space_agency", "Space agency", "Space", "Orbits, planets and a mission name" {
        shapes: "circle*8 hexagon squircle triangle_down starship",
        schemes: "orbit*8 ring*5 scene_ring*2 topped topped",
        charges: "rocket*5 ringed_planet*4 satellite*2 comet*2 shooting_star*2 earth_america earth_africa*2 telescope eagle_soaring_sun ursa_major crescent atom*2 compass_rose*2",
        small: "mullet*8 star",
        liveries: "navy/argent/gules*6 sable/argent/azure*4 navy/or/azure*3 azure/argent/gules*4 navy/celeste/gules*2 purpure/argent/navy*2 sable/orange/navy*2 teal/argent/navy",
        palettes: "Modern flags*2, Classic*3, Winter, Ocean*2",
        styles: "armorial*4 patch*5 sticker*2 flat*2 enamel",
        fonts: "orbitron*2 michroma*3 audiowide jost*3 oswald",
        naming: Naming::Space,
        mottoes: "star hope learn",
        tongue: Tongue::Either,
    }

    BADGE "starfleet", "Starfleet", "Space", "Command insignia of a far future" {
        shapes: "starship*4 circle*2 hexagon*2 elven wings squircle",
        schemes: "insignia*8 orbit*4 topped*2 plain_ring*3 ring*2",
        charges: "arrowhead*4 mullet*2 ringed_planet*3 wing eagle_emblem*3 comet*2 compass_rose*3 atom sun_rays*2 griffin_symbol crescent star ouroboros*2",
        small: "mullet*5",
        liveries: "navy/argent/celeste*4 sable/or/gules*3 sable/celeste/navy*2 azure/argent/navy*3 purpure/or/navy*2 teal/argent/navy*2 gules/or/sable*2 cendree/navy/argent navy/or/teal*2",
        palettes: "Winter*2, Ocean*2, Synthwave, Classic*2, Neon cyber",
        styles: "armorial*3 steel*2 enamel*3 stealth*2 glass*2 hologram",
        fonts: "michroma*3 orbitron*3 audiowide",
        naming: Naming::Fleet,
        mottoes: "star war hope",
        tongue: Tongue::Either,
    }

    BADGE "cyberpunk", "Cyberpunk corporation", "Space", "Sharp marks for people who own the weather" {
        shapes: "hexagon*3 squircle*3 circle*2 octagon*2 hexagon_flat diamond starship",
        schemes: "insignia*4 plain_ring*5 split_mark*6 topped*2 orbit",
        charges: "impossible_triangle*3 lightning*3 all_seeing_eye*2 cobra*2 eagle_emblem*2 atom*2 molecule*2 honeycomb*2 infinity*3 omega*2 samurai_helmet*3 dragon_spiral*2 spiral spider*2 double_helix*3 triskele*2 crosshair wolf_head*2 lotus*2 knot_trefoil*2 radioactive",
        small: "roundel*2 delf triangle",
        liveries: "sable/celeste/purpure*3 navy/celeste/rose*3 sable/or/gules*2 sable/orange/navy*2 purpure/celeste/navy*3 sable/argent/gules*3 navy/argent/rose*2 gules/argent/sable*2 teal/argent/sable*2 sable/rose/navy*2",
        palettes: "Neon cyber*5, Synthwave*4, Vaporwave",
        styles: "neon*5 hologram*2 stealth*3 glass*2 armorial*3 flat*2 steel",
        lines: "",
        fonts: "orbitron*3 audiowide*2 michroma*2 bebas_neue",
        naming: Naming::Corporate,
        mottoes: "star trade dark",
        tongue: Tongue::English,
        regalia: Regalia { wreaths: "", scrolls: "straight*2 plaque*2 tablet", ..BADGE_REGALIA },
    }

    ARMS "football_club", "Football club", "Sport", "Stripes, a proud animal and the year" {
        realm: Realm::Badge,
        shapes: "swiss*2 heater*3 circle*3 french_old*2 american gothic police targe",
        schemes: "crest_top*8 ring*3 crest_stripes*7 crest_party*4",
        charges: "lion_rampant*3 football*4 eagle*3 cock*2 wolf_head*2 stag_head*2 anchor*2 tower*2 castle*2 bull_head_caboshed griffin_rampant*2 horse_salient fox flying_raven swan cannon tree dragon_welsh",
        small: "mullet*6 rose fleur_de_lis football*3",
        liveries: "gules/argent/sable*4 azure/argent/gules*4 azure/or/gules*2 gules/or/azure*2 sable/argent/gules*3 vert/argent/sable*3 azure/argent/sable gules/argent/navy*2 sable/or/gules*2 murrey/celeste/murrey celeste/navy/argent*2 purpure/argent/sable orange/sable/argent*2 sable/or/navy",
        palettes: "Modern flags*2, Classic*3, Bauhaus, High contrast",
        styles: "armorial*6 enamel*2 flat*2 patch sticker",
        lines: "",
        fonts: "oswald*3 bebas_neue*2 alfa_slab graduate anton*2",
        naming: Naming::Football,
        mottoes: "sport loyal",
        tongue: Tongue::Either,
        regalia: Regalia { crowns: "", ..BADGE_REGALIA },
    }

    BADGE "sports_team", "Sports team", "Sport", "A mascot, a number of stripes, a loud name" {
        shapes: "heater*2 american*2 pentagon circle*3 police*2 hexagon keystone interstate*2",
        schemes: "topped*8 ring*3 mascot*6",
        charges: "wolf_head*3 tiger_head*3 bear_head*3 bison*2 eagle_head*4 panther*2 ram_profile*3 cobra*2 pegasus bull_head_caboshed*2 dragon_head*2 fox lightning*2 flame*2 basketball_ball*2 american_football_ball*2 \
            hockey volleyball_ball saber_toothed_cat_head*2 badger*2 rooster beaver viking_helmet*2 spartan_helmet*3 horse_head_couped*2",
        small: "mullet*6 star*2",
        liveries: "navy/or/gules*4 gules/argent/sable*4 sable/orange/argent*3 navy/argent/gules*4 purpure/or/sable*3 teal/argent/sable*3 vert/or/sable*2 azure/argent/orange*2 sable/argent/gules*3 sable/or/purpure*2 murrey/or/sable*2 orange/navy/argent celeste/navy/gules",
        palettes: "Modern flags*2, Classic*3, High contrast*2, Bauhaus",
        styles: "armorial*3 patch*3 bold_outline*3 comic sticker*3 enamel",
        lines: "",
        fonts: "graduate*3 alfa_slab*2 anton*2 bebas_neue*2 oswald lobster",
        naming: Naming::Sports,
        mottoes: "sport beast",
        tongue: Tongue::English,
        regalia: Regalia { wreaths: "", scrolls: "swallow*3 arc_down*2", ..BADGE_REGALIA },
    }

    BADGE "scout_badge", "Scout badge", "Sport", "Mountains, tents and things to be good at" {
        shapes: "circle*7 hexagon*2 squircle*2 pentagon arch octagon",
        schemes: "scene_ring*7 plain_ring*4 ring*4 landscape*4",
        charges: "pine_tree*3 snowy_pine*3 tipi*3 air_balloon*2 compass_rose*3 peaks*3 fire*4 beaver*3 bear_passant*2 owl*2 old_lantern*2 fox*2 paw_print*2 paddles*3 bicycle*2 mushroom*2 bow_with_arrow*2 wood_cabin*3 salmon*2 butterfly*2 acorn*2 squirrel*2 frog*2 deer*2 shooting_star*2",
        small: "mullet*3 trefoil pine_tree*2",
        liveries: "vert/or/brunatre*4 teal/or/navy*3 orange/argent/vert*3 navy/or/vert*3 vert/argent/orange*3 azure/argent/orange*2 gules/argent/navy*2 brunatre/buff/vert*2 buff/vert/orange*2 celeste/navy/argent",
        palettes: "Forest*3, Autumn*3, Arts and crafts*2, Earthy, Classic",
        styles: "patch*7 armorial*4 travel_poster*2 sticker flat",
        fonts: "jost*2 oswald*2 alfa_slab yeseva rye",
        naming: Naming::Scout,
        mottoes: "tree land hope work",
        tongue: Tongue::English,
        regalia: Regalia { wreaths: "", scrolls: "swallow*2 arc_down classic", ..BADGE_REGALIA },
    }

    ARMS "university", "University", "Institutions", "Open book, old motto, a chief of learning" {
        shapes: "heater*4 french_modern*2 swiss tudor gothic english",
        schemes: "learned*7 chief*5 charged*4 between*4 grand*3 stacked*2 bordered*2 quarterly party*2 semy chevron_field*2",
        charges: "open_book*7 lion_passant_guardant*2 owl*4 torch*2 oak*2 quill sun_in_glory*2 lion_rampant*2 eagle key*2 armillary_sphere*2 cross_paty tower*2 stag_passant lamb",
        small: "mullet*4 estoile*2 fleur_de_lis*2 crown*2 escallop cross_crosslet rose key acorn",
        liveries: "azure/or/gules*3 azure/argent/gules*4 gules/or/azure*2 gules/argent/sable*4 vert/argent/or*2 navy/argent/gules*4 purpure/argent/gules*2 sanguine/argent/navy*3 navy/or/gules*3 sable/argent/gules vert/or/gules",
        palettes: "Classic*4, British heralds*2, Royal velvet*2",
        lines: "engrailed*3 embattled invected wavy",
        fonts: "cinzel*3 old_standard im_fell*2 eb_garamond*2",
        naming: Naming::University,
        mottoes: "learn light",
        regalia: Regalia { helms: "", crowns: "", supporters: "", wreaths: "laurel*3 oak", collars: "", scrolls: "classic*4 double_fold*2 straight parchment", ..ARMS_REGALIA },
    }

    ARMS "guild", "Guild and trade", "Institutions", "The tools of the craft, worn with pride" {
        shapes: "heater*3 swiss*2 renaissance*2 tudor*2 victorian",
        schemes: "between*7 crossed*6 charged*4 chief*5 triple*4 grand*3 chevron_field*3 stacked*2 lone*2 quarterly",
        charges: "compasses*3 mallet*2 anvil*3 shears*3 key*3 wheel*2 plough*2 scales*3 garb*2 bell*2 closed_book quill*2 barrel*3 pretzel*2 anchor horseshoe*3 trowel*2 axe*2 pincers*2 scissors*2 beehive*2 hourglass ladder barrel lute",
        small: "",
        liveries: "azure/or/gules*3 gules/argent/sable*3 sable/or/gules*3 vert/or/gules*2 azure/argent/gules*2 gules/or/azure*2 or/sable/gules argent/gules/or*2 argent/sable/or*2 brunatre/or/gules",
        palettes: "Medieval pigments*2, Classic*3, Arts and crafts*2, Victorian print",
        styles: "armorial*8 heraldic_print woodcut bookplate wood",
        lines: "engrailed*2 embattled wavy dancetty",
        naming: Naming::Guild,
        mottoes: "craft work trade",
        tongue: Tongue::Either,
        regalia: Regalia { helms: "close_helm*2 tilting", supporters: "lion_rampant griffin_rampant*2 horse_rampant bull_passant*2 stag_passant ram_passant", ..ARMS_REGALIA },
    }

    BADGE "military_patch", "Military patch", "Service", "Squadron patches with teeth" {
        shapes: "circle*5 police*2 heater*2 triangle_down hexagon squircle",
        schemes: "ring*4 scene_ring*3 topped*4 insignia*3 flash*4",
        charges: "eagle_head*3 tiger_head*3 wolf_head*3 saber_toothed_cat_head*2 dragon_head*2 skull*2 cobra*3 lightning*3 griffin_symbol*2 bear_head*2 wing_sword*4 scorpion*2 parachute flying_raven*2 mailed_fist*3 spartan_helmet*3 crossed_swords*2 trident",
        small: "mullet*6 lightning*3",
        liveries: "navy/or/gules*4 sable/or/gules*4 vert/buff/sable*3 azure/argent/gules*2 sable/argent/gules*4 gules/or/sable*3 navy/argent/orange*2 teal/argent/sable brunatre/buff/vert*2 navy/celeste/gules",
        palettes: "Wartime poster*3, Classic*3, Desert, Forest",
        styles: "armorial*4 patch*9 stealth",
        fonts: "black_ops*2 stardos_stencil*2 saira_stencil*2 oswald*2 graduate",
        naming: Naming::Military,
        mottoes: "war loyal beast",
        tongue: Tongue::Either,
        regalia: Regalia { wreaths: "laurel_and_oak*2 oak laurel", behind: "saltire:sword", ..BADGE_REGALIA },
    }

    BADGE "naval", "Naval", "Service", "Ship's badges inside a rope" {
        shapes: "circle*7 pentagon rounded_flag oval",
        schemes: "ring*5 roped*7 scene_ring*3",
        charges: "anchor*6 trident*3 dolphin*4 lymphad*2 caravel*4 ships_wheel*3 seahorse*3 lighthouse*2 sea_serpent*2 octopus*2 whale_tail*2 sword compass_rose*3 lion_rampant swan",
        small: "mullet*4 escallop*2 anchor",
        liveries: "navy/or/gules*5 azure/argent/gules*4 azure/or/gules*3 navy/argent/gules*3 argent/azure/or*2 teal/argent/navy*2 gules/or/navy celeste/navy/argent",
        palettes: "Ocean*3, Classic*4, British heralds*2",
        styles: "armorial*7 enamel*2 bronze patch",
        naming: Naming::Naval,
        mottoes: "sea war",
        tongue: Tongue::Either,
        regalia: Regalia { crowns: "naval", behind: "saltire:anchor*2 saltire:trident", ..BADGE_REGALIA },
    }

    BADGE "tavern", "Tavern sign", "Trade", "A painted board that creaks in the wind" {
        shapes: "banner tombstone*2 arch*3 oval*3 circle*3 plaque*2 square",
        schemes: "sign*12 ring*2 scene_ring",
        charges: "lion_rampant*4 stag_passant*4 swan*4 fox*3 horse_passant*3 boar_rampant*3 bear_rampant*2 dragon_passant*3 unicorn_rampant*2 cock*3 beer_stein*3 barrel*2 ram_passant*2 talbot_sejant*2 bull_passant*3 \
             caravel*2 anchor*2 crown*2 rose*2 bell*2 windmill griffin_passant*2 rabbit_sejant*2 raven*3 wheel wolf_howl*2 cauldron",
        small: "hops*2 mullet star",
        liveries: "vert/or/gules*4 sanguine/or/navy*4 navy/or/gules*4 brunatre/or/gules*2 sable/or/gules*3 or/gules/navy buff/sanguine/vert teal/argent/or*2 vert/argent/or*2 gules/argent/navy*2 buff/sable/gules",
        palettes: "Arts and crafts*3, Victorian print*3, Autumn*3, Art nouveau, Classic",
        styles: "armorial*8 wood*2 woodcut oil",
        fonts: "im_fell*3 almendra*2 rye alfa_slab playfair*2 yeseva*2 medieval_sharp",
        naming: Naming::Tavern,
        mottoes: "drink",
        tongue: Tongue::Either,
        regalia: Regalia { wreaths: "vine*3 wheat*2 oak", scrolls: "parchment*2 banderole*2 classic", ..BADGE_REGALIA },
    }

    BADGE "wine_label", "Wine label", "Trade", "Engraved lines, small capitals, a good year" {
        shapes: "label_bracket*3 plaque*3 arch*3 oval*2 stamp banner tombstone",
        schemes: "label*12",
        charges: "grape_bunch*5 castle*4 stag_passant*2 tower*2 vine_leaf*3 lion_rampant*2 palace*2 oak*2 swan cock*2 church*2 horse_passant*2 barrel*2 sun_in_glory*2 boar_rampant crown*2 windmill*2 olive bee key*2 amphora*2 rabbit_sejant",
        small: "fleur_de_lis*2 vine_leaf mullet roundel",
        liveries: "argent/sanguine/buff*5 argent/sable/buff*4 argent/navy/buff*2 buff/sable/argent*2 argent/vert/buff*3 sanguine/or/sable*2 sable/or/sanguine*2 argent/murrey/buff*3 navy/or/sable vert/or/sable",
        palettes: "Faded antique*2, Classic*3, Victorian print*2, Art nouveau*2",
        styles: "armorial*5 bookplate*4 tinted_engraving*3 etching heraldic_print*3 fine_line",
        lines: "",
        fonts: "playfair*3 eb_garamond*2 cormorant_sc*3 old_standard*2 cinzel*2 limelight great_vibes",
        naming: Naming::Wine,
        mottoes: "drink land",
        tongue: Tongue::Latin,
        regalia: Regalia { crowns: "", wreaths: "vine*4", scrolls: "", ..BADGE_REGALIA },
    }

    ARMS "elven", "Elven", "Fantasy", "Leaf, star and silver under tall trees" {
        shapes: "elven*7 vesica*2 kite gothic nguni",
        schemes: "lone*4 circled*7 charged stacked*3 bordered*3 mantled*5 semy*3 flaunches*2 countered*2 triple",
        charges: "tree*6 stag_passant*4 swan*3 crescent*4 estoile*4 triquetra*2 fern*2 deer_head*3 unicorn_rampant*2 oak_leaf*2 swallow*2 lotus harp*2 horse_salient jasmine*2 bow feather*2 moon_face",
        small: "estoile*3 linden_leaf*4 crescent*2 mullet*2 trefoil oak_leaf*2",
        liveries: "vert/argent/teal*5 teal/argent/navy*5 navy/argent/teal*4 argent/vert/or*3 purpure/argent/navy*2 vert/or/teal*3 celeste/navy/argent*2 azure/argent/purpure*2 argent/teal/or",
        palettes: "Forest*3, Winter*3, Art nouveau*3, Classic*2",
        styles: "armorial*6 enamel*2 illuminated*2 stained_glass silver",
        lines: "wavy*3 invected*2 nebuly*2 fir_twig nowy",
        fonts: "uncial_antiqua*2 metamorphous*2 cinzel_decorative*3 almendra",
        naming: Naming::Elven,
        mottoes: "star tree light peace",
        regalia: Regalia { helms: "", crowns: "elven*4", crown_only: true, supporters: "stag_passant*3 unicorn_rampant*3 swan*2 horse_salient", grounds: "flowers*3 grassy_mound*2", wreaths: "vine olive*2 laurel", scrolls: "wave*3 banderole*2 arc_down", ..ARMS_REGALIA },
    }

    ARMS "dwarven", "Dwarven", "Fantasy", "Hammer, anvil and gold cut into stone" {
        shapes: "dwarven*7 octagon*2 wedged*2 keystone hexagon",
        schemes: "lone*4 crossed*5 charged*3 chief*3 pile*2 chevron_field*3 bordered*3 bare_ordinary between*3 scene circled*2",
        charges: "anvil*4 thor_hammer*5 battle_axe*4 crossed_axes*2 peaks*3 tower*2 beer_stein*2 crown*2 gear bear_head*2 ram_profile*3 boar_head_erased*2 war_pick*3 claw_hammer keep*2 fire*2",
        small: "lozenge*3 mascle*2 anvil thor_hammer*2 mullet",
        liveries: "sable/or/gules*4 gules/or/sable*4 brunatre/or/sable*3 cendree/sable/or*2 navy/or/sable*3 sanguine/or/sable*3 teal/or/sable*2 vert/or/sable*2 sable/argent/gules*2 or/sable/gules",
        palettes: "Earthy*3, Medieval pigments*2, Classic*2, Autumn*2",
        styles: "armorial*7 bronze*2 stone*2 steel gold",
        lines: "embattled*4 potenty*2 dovetailed*2 embattled_grady*2 indented*2 bevilled",
        fonts: "cinzel_black*2 metamorphous*3 pirata_one carved*4",
        naming: Naming::Dwarven,
        mottoes: "craft war fire trade",
        regalia: Regalia { helms: "viking*2 kettle norman*2", mantlings: "slashed*2 cape*3", crowns: "vallary", between: "horns*2 bull_horns*3", supporters: "ram_passant*2 bear_rampant*3 boar_rampant*2", grounds: "rocky_mount*4 castle_wall ironwork", behind: "saltire:axe*3 saltire:mace", scrolls: "tablet*3 plaque*2 strap", ..ARMS_REGALIA },
    }

    ARMS "orc_warband", "Orc warband", "Fantasy", "Skulls, tusks and torn edges" {
        shapes: "orcish*7 pelta dragon_scale*2 round banner_dagged*2",
        schemes: "lone*7 crossed*6 party*4 rags*4 triple pile*2 bare_ordinary*2 countered*2 bordered",
        charges: "skull*4 skull_human*3 boar_head_erased*4 fist*3 mailed_fist*2 bull_head_caboshed*2 desert_skull*4 flail*3 battle_axe*4 wolf_head*3 raised_fist cow_horns*2 bat*2 scorpion*2 bone paw*2 spider*2",
        small: "bone*2 arrowhead*2 paw roundel mullet",
        liveries: "sanguine/argent/sable*4 sable/argent/sanguine*4 vert/argent/sable*3 brunatre/buff/sable*4 sable/orange/brunatre*2 gules/argent/sable*3 buff/sable/sanguine*2 buff/sanguine/sable*2 sable/buff/gules*3",
        palettes: "Earthy*4, Desert*2, Autumn*2, Wartime poster",
        styles: "armorial*7 leather*3 parchment*2 woodcut charcoal",
        lines: "thorny*4 raguly*4 indented*4 dancetty*2 rayonny*2",
        fonts: "new_rocker*3 pirata_one*2 metamorphous carved_rough*4",
        naming: Naming::Orcish,
        mottoes: "war beast dark fire",
        tongue: Tongue::English,
        regalia: Regalia { helms: "viking*2 kettle great_helm", mantlings: "slashed*3 feathered", crowns: "", between: "bull_horns*3 horns antlers flames", supporters: "wolf_rampant*3 boar_rampant*2 bear_rampant", grounds: "rocky_mount*3 desert*2", behind: "saltire:axe*2 saltire:mace*2 saltire:spear", scrolls: "parchment*3 strap*2", ..ARMS_REGALIA },
    }

    ARMS "necromancer", "Necromancer", "Fantasy", "Bone white on black, by moonlight" {
        shapes: "gothic*3 dragon_scale*2 kite*2 tombstone*2 heater_long*2 vesica",
        schemes: "lone*5 circled*6 party*2 charged*2 semy crossed*2 triple*2 mantled*3 pile*2 chevron_field*2 bordered countered*2",
        charges: "skull*5 skull_crossed_bones grim_reaper*3 raven*3 flying_raven*2 hourglass*4 skeleton*2 crescent*3 bat*2 moon_face*2 serpent*3 scythe*2 spider*3 ouroboros*2 pentagram*2 flying_bat*2 candle_holder eye_of_horus barn_owl skeleton_key",
        small: "bone*2 crescent*3 raven*2 skull*3 estoile*2 bat*2",
        liveries: "sable/argent/purpure*6 purpure/argent/sable*5 sable/argent/vert*3 sable/celeste/purpure*2 sable/buff/sanguine*3 murrey/argent/sable*3 navy/argent/sable*2 argent/sable/purpure*2 teal/argent/sable*2 sanguine/argent/sable*2",
        palettes: "Winter*2, Classic*3, Royal velvet*3, Faded antique",
        styles: "armorial*7 stealth*2 engraving silver woodcut*2 tinted_engraving",
        lines: "thorny*4 rayonny*2 wavy*2 indented nebuly*2",
        fonts: "unifraktur_cook*2 pirata_one*3 new_rocker grenze_gotisch*2",
        naming: Naming::Dark,
        mottoes: "dark",
        regalia: Regalia { helms: "great_helm*3 bascinet", mantlings: "slashed*3 feathered*2", crowns: "", between: "horns*2 wings*2 flames antlers", supporters: "skeleton*5 wolf_rampant wyvern*2", grounds: "rocky_mount*3 bar", behind: "saltire:key saltire:sword*2", scrolls: "parchment*3 banderole", wreaths: "", ..ARMS_REGALIA },
    }

    ARMS "wizard_school", "Wizard school", "Fantasy", "Four houses, one very old motto" {
        shapes: "tudor*2 renaissance*3 victorian*2 heater*3 gothic swiss",
        schemes: "quarterly*6 heart*4 circled*3 chief*4 charged*3 semy*4 learned*3 lone*2 party*2 between*2 stacked bordered*2",
        charges: "owl*4 griffin_rampant*3 serpent*3 badger_statant*2 raven*3 lion_rampant*3 open_book*3 cauldron*3 dragon_passant*3 unicorn_rampant*3 estoile*2 stag_passant*2 pegasus*2 key*2 hourglass*2 triquetra tower*2 pentagram basilisk crescent*2",
        small: "estoile*4 mullet*4 crescent*3 key*2 flame",
        liveries: "purpure/or/azure*4 azure/argent/gules*3 gules/or/azure*4 vert/argent/purpure*3 navy/or/purpure*4 azure/or/purpure*2 purpure/argent/teal*2 sanguine/or/navy*3 argent/purpure/or",
        palettes: "Royal velvet*3, Classic*3, Illuminated manuscript*2, Stained glass",
        styles: "armorial*7 illuminated*3 stained_glass*2 enamel",
        lines: "engrailed*2 nebuly*3 wavy*2 rayonny*2 indented embattled",
        fonts: "almendra*2 metamorphous*2 fondamento uncial_antiqua*2 cinzel_decorative",
        naming: Naming::Wizard,
        mottoes: "learn star dark light",
        regalia: Regalia { helms: "barred_profile tilting", crowns: "celestial*2 astral", supporters: "griffin_rampant*2 unicorn_rampant*2 dragon_rampant*3 owl*2 pegasus*2 wyvern", ..ARMS_REGALIA },
    }

    FLAG "pirate", "Pirate", "Fantasy", "Black flag, clear message" {
        shapes: "flag*6 swallowtail*2 pennant burgee pennon rounded_flag",
        schemes: "jolly*10 jolly_crossed*6 lone_flag*3",
        charges: "skull*7 skull_human*5 skull_crossed_bones*4 hourglass*2 skeleton*2 octopus*2 anchor*2 heart desert_skull flying_raven sea_serpent*2",
        small: "bone crossed_bones hourglass heart",
        liveries: "sable/argent/gules*9 gules/argent/sable*3 sable/or/gules sable/buff/gules*2 navy/argent/gules teal/argent/sable argent/sable/gules sanguine/argent/sable*2",
        palettes: "Classic*3, Faded antique*2, Wartime poster",
        styles: "armorial*9 woodcut parchment",
        fonts: "pirata_one",
        naming: Naming::Pirate,
        mottoes: "sea dark free",
        tongue: Tongue::Either,
        regalia: Regalia { finials: "spear*2 ball halberd", ..FLAG_REGALIA },
    }

    BADGE "druid", "Druid circle", "Fantasy", "Knots, antlers and standing stones" {
        shapes: "circle*7 round*2 quatrefoil nguni vesica",
        schemes: "circled_badge*7 plain_ring*4 scene_ring*3 rosette*3 ring",
        charges: "oak*4 tree*4 stag_head*4 triskele*4 triquetra*3 dolmen*3 wolf_howl*3 spiral*2 deer_head*3 raven*2 acorn*2 ouroboros*2 bowen_knot serpent*2 sun_with_face*2 crescent*2 fern mushroom*2 knot_quatrefoil*2 bear_passant",
        small: "oak_leaf*5 acorn*3 trefoil*2 spiral crescent sprig",
        liveries: "vert/or/brunatre*4 vert/argent/teal*4 brunatre/buff/vert*4 buff/vert/brunatre*3 teal/or/brunatre*2 argent/vert/or*2 navy/argent/vert*2 or/vert/argent",
        palettes: "Forest*4, Earthy*3, Autumn*2, Arts and crafts*2",
        styles: "armorial*5 wood*3 stone*2 bronze*2 leather",
        fonts: "uncial_antiqua*4 metamorphous",
        naming: Naming::Druid,
        mottoes: "tree land beast peace",
        regalia: Regalia { wreaths: "oak*4 holly*2 vine", scrolls: "parchment*2 wave*2 strap", ..BADGE_REGALIA },
    }
}

pub const FINIALS: &str = FLAG_REGALIA.finials;

/// Layouts for a shape the theme does not normally use.
pub fn usual_schemes(realm: Realm) -> &'static str {
    match realm {
        Realm::Arms => PLAIN_ARMS,
        Realm::Flag => PLAIN_FLAG,
        Realm::Badge => PLAIN_BADGE,
    }
}

/// What a mood prefers. Preferences weigh in; they never exclude the theme's own things.
pub struct Mood {
    pub info: Info,
    /// Groups of the charge library, separated by commas.
    pub groups: &'static str,
    pub charges: &'static str,
    pub inks: &'static str,
    pub palettes: &'static str,
    pub styles: &'static str,
    pub lines: &'static str,
    pub mottoes: &'static str,
}

const fn mood(id: &'static str, name: &'static str, groups: &'static str, charges: &'static str) -> Mood {
    Mood { info: Info::new(id, name, "Moods"), groups, charges, inks: "", palettes: "", styles: "", lines: "", mottoes: "" }
}

pub const MOODS: &[Mood] = &[
    Mood { inks: "azure or purpure sanguine", palettes: "Royal velvet, Classic", styles: "armorial*4 gold illuminated", lines: "engrailed", mottoes: "loyal law crown",
        ..mood("noble", "Noble", "Lions, Crowns and regalia", "lion_rampant*2 eagle crown fleur_de_lis griffin_rampant") },
    Mood { inks: "gules sable or orange", palettes: "Classic, Wartime poster, Autumn", styles: "armorial*3 steel leather", lines: "indented*2 thorny rayonny embattled", mottoes: "war fire beast",
        ..mood("fierce", "Fierce", "Weapons, Lions, Mythical", "wolf_rampant*2 dragon_rampant*2 boar_rampant bear_rampant battle_axe lightning tiger_head") },
    Mood { inks: "vert celeste argent buff teal", palettes: "Forest, Art nouveau, Pastel, Arts and crafts", styles: "armorial*3 watercolour fine_line", lines: "wavy*2 invected nebuly", mottoes: "peace land tree flower",
        ..mood("gentle", "Gentle", "Flowers, Trees and plants, Birds", "dove*2 rose oak swan swallow lotus hind_statant butterfly") },
    Mood { inks: "sable purpure navy argent sanguine murrey", palettes: "Winter, Royal velvet, Faded antique", styles: "armorial*3 engraving stealth etching", lines: "wavy nebuly thorny", mottoes: "dark hope faith",
        ..mood("sombre", "Sombre", "", "raven*2 skull crescent hourglass barn_owl serpent moon_face") },
    Mood { inks: "or orange gules celeste rose azure", palettes: "Modern flags, Candy, Bauhaus, Swiss cantons", styles: "armorial*3 flat travel_poster pop_art", lines: "wavy", mottoes: "sport drink hope flower",
        ..mood("joyful", "Joyful", "Flowers, Music", "sun_rays*2 cock rose dolphin butterfly bird_of_paradise lyre daisy") },
    Mood { inks: "or azure gules argent purpure", palettes: "Illuminated manuscript, Byzantine court, Stained glass", styles: "armorial*3 illuminated stained_glass mosaic", lines: "engrailed", mottoes: "faith light peace",
        ..mood("sacred", "Sacred", "Crosses, Faith", "cross_paty dove*2 agnus_dei escallop chalice angel cross_patonce") },
    Mood { inks: "buff brunatre sanguine tenne sable", palettes: "Faded antique, Medieval pigments, Sepia, Earthy", styles: "parchment*2 armorial*2 stone woodcut tapestry bronze", lines: "indented dancetty engrailed", mottoes: "war faith land",
        ..mood("ancient", "Ancient", "", "eagle lion_passant tower triskele wolf_statant serpent sun_with_face bull_head_caboshed greek_temple") },
    Mood { inks: "navy argent orange teal cendree celeste", palettes: "Bauhaus, Modern flags, High contrast", styles: "flat*3 armorial*2 paper_cut bold_outline", lines: "", mottoes: "star learn work",
        ..mood("modern", "Modern", "Geometric, Science", "atom lightning compass_rose arrowhead infinity wind_turbine knot_trefoil") },
    Mood { inks: "purpure teal navy celeste argent murrey", palettes: "Synthwave, Winter, Royal velvet, Vaporwave", styles: "armorial*3 stained_glass enamel illuminated", lines: "nebuly*2 rayonny wavy", mottoes: "star dark light learn",
        ..mood("mysterious", "Mysterious", "Stars and sky, Knots, Mythical", "moon_face*2 estoile ouroboros all_seeing_eye triquetra owl serpent unicorn_rampant") },
];

pub const MOOD_INFOS: &[Info] = &{
    let mut out = [Info::new("", "", ""); MOODS.len()];
    let mut i = 0;
    while i < MOODS.len() {
        out[i] = MOODS[i].info;
        i += 1;
    }
    out
};

/// Words of a table with their weights.
pub fn words(list: &'static str) -> Vec<(f64, &'static str)> {
    weighted(list.split_whitespace())
}

/// The same for lists separated by commas.
pub fn phrases(list: &'static str) -> Vec<(f64, &'static str)> {
    weighted(list.split(',').map(str::trim).filter(|s| !s.is_empty()))
}

fn weighted(items: impl Iterator<Item = &'static str>) -> Vec<(f64, &'static str)> {
    items
        .map(|w| match w.split_once('*') {
            Some((w, n)) => (n.parse().unwrap_or(1.0), w),
            None => (1.0, w),
        })
        .collect()
}

pub fn pick(rng: &mut Rng, list: &'static str) -> Option<&'static str> {
    let v = words(list);
    (!v.is_empty()).then(|| *rng.weighted(&v))
}
