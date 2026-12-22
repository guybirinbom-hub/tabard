//! The vocabulary: one table per registry, shared by the reader, the writer, the plain-English
//! description and the glossary, so that they cannot disagree.

use crate::color::{Ink, Rgb, Tincture};
use std::collections::HashMap;
use std::sync::OnceLock;

/// How one id of a registry is spoken of.
#[derive(Debug)]
pub struct Term {
    pub id: &'static str,
    /// Blazon, singular and plural. An empty plural marks words that take no article or number.
    pub one: &'static str,
    pub many: &'static str,
    /// Other spellings and synonyms understood when reading, separated by `|`.
    pub also: &'static str,
    /// Everyday words; `*` becomes an "s" in the plural.
    pub plain: &'static str,
}

const fn t(id: &'static str, one: &'static str, many: &'static str, also: &'static str, plain: &'static str) -> Term {
    Term { id, one, many, also, plain }
}

/// Words that take no number.
const fn w(id: &'static str, one: &'static str, also: &'static str, plain: &'static str) -> Term {
    t(id, one, "", also, plain)
}

impl Term {
    pub fn plain(&self, many: bool) -> String {
        self.plain.replace('*', if many { "s" } else { "" })
    }
}

pub fn term(list: &'static [Term], id: &str) -> Option<&'static Term> {
    list.iter().find(|t| t.id == id)
}

pub const ORDINARIES: &[Term] = &[
    t("fess", "fess", "fesses", "fesse|faess|horizontal band|horizontal stripe", "broad horizontal band* across the middle"),
    t("pale", "pale", "pales", "vertical band|vertical stripe", "broad upright band* down the middle"),
    t("bend", "bend", "bends", "bend dexter|diagonal band|diagonal stripe", "broad diagonal band* from the top left to the bottom right"),
    t("bend_sinister", "bend sinister", "bends sinister", "sinister bend", "broad diagonal band* from the top right to the bottom left"),
    t("chevron", "chevron", "chevrons", "cheveron|chevern|cheuron", "band* bent into an upturned V"),
    t("chevron_inverted", "chevron reversed", "chevrons reversed", "chevron inverted|inverted chevron|reversed chevron", "band* bent into a V"),
    t("cross", "cross", "crosses", "plain cross|cross throughout", "cross reaching all four edges"),
    t("saltire", "saltire", "saltires", "saltier|sautoir|saint andrew cross|st andrew cross|diagonal cross", "diagonal cross reaching the corners"),
    t("chief", "chief", "chiefs", "chef|cheif", "broad band* along the top"),
    t("base", "base", "bases", "plain base", "band* along the bottom"),
    t("pall", "pall", "palls", "pairle", "Y-shaped band*"),
    t("pall_reversed", "pall reversed", "palls reversed", "pall inverted|pairle reversed", "upside-down Y-shaped band*"),
    t("pile", "pile", "piles", "", "wedge* pointing down from the top"),
    t("pile_reversed", "pile reversed", "piles reversed", "pile issuant from base|pile inverted", "wedge* rising to a point from the bottom"),
    t("pile_dexter", "pile issuant from dexter", "piles issuant from dexter", "pile from dexter|pile couched", "wedge* pointing in from the left"),
    t("pile_sinister", "pile issuant from sinister", "piles issuant from sinister", "pile from sinister", "wedge* pointing in from the right"),
    t("bar", "bar", "bars", "", "horizontal bar*"),
    t("barrulet", "barrulet", "barrulets", "barulet", "narrow horizontal stripe*"),
    t("bars_gemel", "bar gemel", "bars gemel", "bar gemelle|gemel bar", "pair* of thin horizontal stripes"),
    t("pallet", "pallet", "pallets", "palet", "upright stripe*"),
    t("endorse", "endorse", "endorses", "", "narrow upright stripe*"),
    t("bendlet", "bendlet", "bendlets", "bendelet", "diagonal stripe* from the top left"),
    t("bendlet_sinister", "bendlet sinister", "bendlets sinister", "sinister bendlet", "diagonal stripe* from the top right"),
    t("ribbon", "riband", "ribands", "ribbon|cotise", "thin diagonal stripe* from the top left"),
    t("baton", "baton", "batons", "baston|bend couped at the ends", "short diagonal bar* that stops before the edges"),
    t("baton_sinister", "baton sinister", "batons sinister", "sinister baton|baston sinister", "short diagonal bar* leaning the other way"),
    t("chevronel", "chevronel", "chevronels", "chevronnel", "narrow upturned V*"),
    t("fillet_cross", "fillet cross", "fillet crosses", "cross fillet", "thin cross reaching all four edges"),
    t("fillet_saltire", "fillet saltire", "fillet saltires", "saltire fillet", "thin diagonal cross"),
    t("bordure", "bordure", "bordures", "border|bordur", "border* all round the edge"),
    t("orle", "orle", "orles", "inner border", "narrow frame* set in from the edge"),
    t("tressure", "tressure", "tressures", "double tressure|plain tressure", "thin double frame* set in from the edge"),
    t("tressure_flory", "double tressure flory counter-flory", "double tressures flory counter-flory",
        "tressure flory counter flory|double tressure flory counterflory|tressure flory|royal tressure|double tressure flory|double tressure fleury counter fleury",
        "thin double frame* sprouting fleurs-de-lis inwards and outwards"),
    t("canton", "canton", "cantons", "", "square* in the top left corner"),
    t("canton_sinister", "canton sinister", "cantons sinister", "sinister canton", "square* in the top right corner"),
    t("quarter", "quarter", "quarters", "", "large square* filling the top left quarter"),
    t("gyron", "gyron", "gyrons", "giron", "triangle* between the top left corner and the middle"),
    t("gyron_sinister", "gyron sinister", "gyrons sinister", "sinister gyron", "triangle* between the top right corner and the middle"),
    w("flaunches", "flaunches", "two flaunches|pair of flaunches|flanches|two flanches|flanks", "curved segments cut from the left and right edges"),
    w("flasques", "flasques", "two flasques|pair of flasques", "shallow curved segments at the left and right edges"),
    w("gussets", "gussets", "two gussets|pair of gussets|gores|two gores", "angled strips down both sides"),
    t("escutcheon", "inescutcheon", "inescutcheons", "escutcheon|escutcheon of pretence|inescutcheon of pretence|escocheon|small shield|shield", "small shield* in the middle"),
    t("fret", "fret", "frets", "", "lattice knot* of two bars woven through a diamond"),
    w("fretty", "fretty", "fretté|frettée", "a woven lattice of diagonal bars"),
    t("label", "label", "labels", "file|lambel", "bar* across the top with hanging tabs"),
    t("fess_couped", "fess couped", "fesses couped", "fess humetty|bar couped", "short horizontal bar* that stops before the edges"),
    t("pale_couped", "pale couped", "pales couped", "pale humetty", "short upright bar* that stops before the edges"),
    t("bend_couped", "bend couped", "bends couped", "bend humetty", "short broad diagonal bar*"),
    t("chevron_couped", "chevron couped", "chevrons couped", "chevron humetty", "upturned V* that stops before the edges"),
    t("cross_couped", "cross couped", "crosses couped", "cross humetty|greek cross|swiss cross", "cross that stops before the edges"),
    t("saltire_couped", "saltire couped", "saltires couped", "saltire humetty|saltorel", "diagonal cross that stops before the corners"),
    t("shakefork", "shakefork", "shakeforks", "", "Y-shaped fork* that stops before the edges"),
    t("cross_formy", "cross formy throughout", "crosses formy throughout", "cross paty throughout|cross pattee throughout|cross formee throughout", "cross with flaring arms reaching the edges"),
    t("cross_pointed", "cross urdy", "crosses urdy", "cross urdee|cross pointed throughout", "cross with pointed ends"),
    t("cross_nowy", "cross nowy", "crosses nowy", "", "cross with a round boss at its centre"),
    t("cross_quadrate", "cross quadrate", "crosses quadrate", "cross nowy quadrate", "cross with a square boss at its centre"),
    t("cross_quarter_pierced", "cross quarter-pierced", "crosses quarter-pierced", "", "cross with a square cut out of its centre"),
    t("cross_parted", "cross triple-parted and fretted", "crosses triple-parted and fretted", "cross parted and fretty|cross triparted and fretty|cross parted and fretted", "cross woven from thin strips"),
    t("saltire_parted", "saltire triple-parted and fretted", "saltires triple-parted and fretted", "saltire parted and fretty|saltire parted and fretted", "diagonal cross woven from thin strips"),
    t("chevron_throughout", "chevron throughout", "chevrons throughout", "chevron enhanced to the chief", "tall upturned V* touching the top"),
    t("chevron_couched", "chevron couched from dexter", "chevrons couched from dexter", "chevron couched|chevron from dexter|chevron palewise", "sideways V* pointing right"),
    t("pall_couched", "pall couched", "palls couched", "pall from dexter|pall fesswise", "sideways Y-shaped band*"),
    t("chief_triangular", "chief triangular", "chiefs triangular", "triangular chief", "triangle* hanging from the top"),
    t("chief_enarched", "chief enarched", "chiefs enarched", "chief arched|arched chief", "band* along the top with a curved lower edge"),
    t("chief_pale", "chief-pale", "chief-pales", "", "T-shaped band*"),
    t("base_arched", "champagne", "champagnes", "base enarched|arched base", "low arch* along the bottom"),
    t("point", "point in base", "points in base", "point|point entee|base ente en point|pile in base", "small spire* rising from the bottom"),
    t("nordic_cross", "Nordic cross", "Nordic crosses", "scandinavian cross", "cross with its upright moved towards the pole"),
    t("st_george_cross", "Saint George's cross", "Saint George's crosses", "st george cross|cross of st george|cross of saint george|saint george cross|narrow cross", "cross reaching all four edges"),
    t("st_patrick_saltire", "Saint Patrick's saltire", "Saint Patrick's saltires", "st patrick saltire|saint patrick saltire", "thin pinwheel diagonal cross"),
    t("hoist_triangle", "triangle issuant from the hoist", "triangles issuant from the hoist", "hoist triangle|triangle at the hoist|triangle from the hoist", "triangle* based on the pole side"),
    t("hoist_band", "band at the hoist", "bands at the hoist", "hoist band|pale at the hoist", "upright band* along the pole side"),
    t("fly_band", "band at the fly", "bands at the fly", "fly band|pale at the fly", "upright band* along the outer edge"),
    t("canadian_pale", "Canadian pale", "Canadian pales", "", "wide upright band* taking up half the width"),
    t("corner_triangle", "triangle in the upper hoist", "triangles in the upper hoist", "corner triangle", "triangle* in the top left corner"),
    w("corner_triangles", "four corner triangles", "triangles in the corners|four triangles in the corners", "a triangle in each corner"),
    w("corner_cantons", "four corner squares", "squares in the corners|four corner cantons", "a square in each corner"),
    t("sun_disc", "disc", "discs", "sun disc|disk", "large round disc*"),
    t("half_disc", "demi-disc issuant from base", "demi-discs issuant from base", "half disc|rising disc", "half disc* rising from the bottom"),
    t("ring", "ring", "rings", "", "large ring*"),
    t("central_lozenge", "lozenge throughout", "lozenges throughout", "central lozenge", "large diamond* reaching the edges"),
    t("wave_band", "flowing band", "flowing bands", "wave band", "band* flowing across like a ribbon"),
    t("mount", "mount in base", "mounts in base", "mount|hill|grassy mount|hillock", "low hill* along the bottom"),
    t("trimount", "trimount in base", "trimounts in base", "trimount|mount of three coupeaux|triple mount|dreiberg", "hill* with three rounded tops"),
    w("hills", "rolling hills in base", "rolling hills|hills in base|hills", "rolling hills along the bottom"),
    w("mountains", "mountains in base", "mountains|mountain range", "mountains along the bottom"),
    w("water", "water in base", "water|base of water|sea in base|the sea|sea", "water filling the bottom"),
    w("waves", "waves in base", "waves of the sea in base", "wavy stripes along the bottom"),
];

/// `one` is followed by the colours.
pub const DIVISIONS: &[Term] = &[
    w("plain", "plain", "", "one colour all over"),
    w("per_pale", "per pale", "party per pale|parted per pale|party palewise|vertically divided|split vertically|party|parted|palewise", "split down the middle"),
    w("per_fess", "per fess", "party per fess|parted per fess|party fesswise|per fesse|party per fesse|horizontally divided|split horizontally|coupe", "split across the middle"),
    w("per_bend", "per bend", "party per bend|parted per bend|party bendwise|tranche", "split diagonally from the top left"),
    w("per_bend_sinister", "per bend sinister", "party per bend sinister|parted per bend sinister|taille", "split diagonally from the top right"),
    w("per_chevron", "per chevron", "party per chevron|parted per chevron", "split by an upturned V"),
    w("per_chevron_inverted", "per chevron inverted", "per chevron reversed|party per chevron inverted|party per chevron reversed", "split by a V"),
    w("quarterly", "quarterly", "per cross|party per cross|quartered|quarterly of four|party quarterly", "divided into four quarters"),
    w("per_saltire", "per saltire", "party per saltire|parted per saltire|party saltirewise|quarterly per saltire", "divided into four triangles by its diagonals"),
    w("per_pile", "per pile", "party per pile", "split by a wedge from the top"),
    w("tierced_per_pale", "tierced per pale", "tierced in pale|tierced palewise|per pale of three", "three upright stripes"),
    w("tierced_per_fess", "tierced per fess", "tierced in fess|tierced fesswise|tierced per fesse|per fess of three|tierced", "three horizontal stripes"),
    w("tierced_per_bend", "tierced per bend", "tierced in bend|tierced bendwise", "three diagonal stripes from the top left"),
    w("tierced_per_bend_sinister", "tierced per bend sinister", "tierced in bend sinister", "three diagonal stripes from the top right"),
    w("per_pall", "per pall", "tierced in pairle|tierced per pall|party per pall", "split in three by a Y"),
    w("per_pall_reversed", "per pall reversed", "tierced per pall reversed|per pall inverted|tierced in pairle reversed", "split in three by an upside-down Y"),
    w("per_pall_couched", "per pall couched", "per pall from the hoist|per pall fesswise", "split in three by a sideways Y"),
    w("per_fess_chief_per_pale", "per fess, the chief per pale", "per fess the chief per pale", "split across the middle with the top half split again"),
    w("per_fess_base_per_pale", "per fess, the base per pale", "per fess the base per pale", "split across the middle with the bottom half split again"),
    w("per_pale_dexter_per_fess", "per pale, the dexter per fess", "per pale the dexter per fess", "split down the middle with the left half split again"),
    w("per_pale_sinister_per_fess", "per pale, the sinister per fess", "per pale the sinister per fess", "split down the middle with the right half split again"),
    w("per_pale_and_chief", "per pale beneath a chief", "per pale and a chief", "split down the middle below a band along the top"),
    w("chape", "chapé", "chape|chappe|per chevron throughout|party per chevron throughout", "a tall tent shape reaching the top"),
    w("mantele", "mantelé", "mantele|chape ploye|mantled", "a tent shape with curved sides"),
    w("chausse", "chaussé", "chausse", "a V shape reaching the bottom"),
    w("chausse_ploye", "chaussé ployé", "chausse ploye", "a V shape with curved sides"),
    w("vetu", "vêtu", "vetu|vested", "a large diamond touching every edge"),
    w("embrasse", "embrassé", "embrasse|per pile from dexter", "a wedge pointing right"),
    w("ente_en_point", "enté en point", "ente en point", "a small spire at the bottom"),
    w("per_chevron_ploye", "per chevron ployé", "per chevron ploye|party per chevron ploye", "split by a curved upturned V"),
    w("barry", "barry", "barré|burely|burelle|horizontal stripes|horizontally striped|striped horizontally|barruly", "horizontal stripes"),
    w("paly", "paly", "palé|vertical stripes|vertically striped|striped vertically|pallety", "upright stripes"),
    w("bendy", "bendy", "bendé|diagonal stripes|diagonally striped", "diagonal stripes from the top left"),
    w("bendy_sinister", "bendy sinister", "barré sinister", "diagonal stripes from the top right"),
    w("chevronny", "chevronny", "chevronelly|chevronné", "stripes shaped like upturned Vs"),
    w("chevronny_inverted", "chevronny inverted", "chevronny reversed", "stripes shaped like Vs"),
    w("chevronny_couched", "chevronny couched", "chevronny from the hoist", "stripes shaped like sideways Vs"),
    w("pily", "pily", "", "narrow wedges side by side"),
    w("barry_per_pale", "barry per pale counterchanged", "barry counterchanged per pale", "horizontal stripes that swap colours down the middle"),
    w("paly_per_fess", "paly per fess counterchanged", "paly counterchanged per fess", "upright stripes that swap colours across the middle"),
    w("barry_flowing", "barry flowing", "flowing stripes", "stripes flowing across like ribbons"),
    w("chequy", "chequy", "checky|checquy|chequey|chequered|checkered|checked|echiqueté|chequerwise", "a chequerboard"),
    w("lozengy", "lozengy", "lozengey|losengé|diamond pattern", "a net of diamonds"),
    w("fusily", "fusily", "fusilly|fusillé", "a net of tall narrow diamonds"),
    w("fusily_bendy", "fusily in bend", "fusily bendy|lozengy bendy|lozengy in bend|bendy fusily|fusily bendwise", "a net of slanting diamonds"),
    w("barry_bendy", "barry-bendy", "barry bendy", "slanting checks"),
    w("paly_bendy", "paly-bendy", "paly bendy", "upright slanting checks"),
    w("triangly", "barry indented", "triangly|barry indented the one in the other|triangled", "rows of triangles"),
    w("gyronny", "gyronny", "gironny|gyronné|gyrony", "wedges meeting in the middle"),
    w("gyronny_arrondi", "gyronny arrondi", "gyronny curved", "curved wedges swirling from the middle"),
    w("sunburst", "sunburst", "rayed field|field of rays", "rays from the middle"),
    w("sunrise", "sunrise", "sunrise over a base", "rays rising over a band"),
    w("corner_rays", "rays issuant from dexter base", "corner rays|rays from the corner", "rays from one corner"),
    w("rings", "ringed", "concentric rings", "rings one inside the other"),
    w("frames", "concentric frames", "framed", "frames one inside the other"),
    w("lozenges", "concentric lozenges", "", "diamonds one inside the other"),
    w("quarterly_of_six", "quarterly of six", "", "divided into six quarters"),
    w("quarterly_of_eight", "quarterly of eight", "", "divided into eight quarters"),
    w("quarterly_of_nine", "quarterly of nine", "", "divided into nine quarters"),
    w("quarterly_of_twelve", "quarterly of twelve", "", "divided into twelve quarters"),
    w("quarterly_with_heart", "quarterly with an escutcheon", "", "divided into four quarters with a small shield in the middle"),
    w("quarterly_ente_en_point", "quarterly, enté en point", "quarterly ente en point", "divided into four quarters with a small spire at the bottom"),
    w("hoist_triangle", "with a triangle at the hoist", "", "a triangle on the pole side"),
    w("hoist_triangle_stripes", "striped with a triangle at the hoist", "", "stripes with a triangle on the pole side"),
    w("hoist_band_stripes", "striped with a band at the hoist", "", "stripes with a band on the pole side"),
    w("canton_stripes", "striped with a canton", "canton and stripes", "stripes with a square in the top corner"),
    w("sash", "sash", "", "a diagonal band from the top left between two colours"),
    w("sash_sinister", "sash sinister", "", "a diagonal band from the top right between two colours"),
    w("per_pale_arrondi", "per pale arrondi", "per pale arrondy", "split down the middle by a sweeping curve"),
    w("per_fess_arrondi", "per fess arrondi", "per fess arrondy", "split across the middle by a sweeping curve"),
    w("per_bend_arrondi", "per bend arrondi", "per bend arrondy", "split diagonally by a sweeping curve"),
];

/// Edges; `plain` completes "with … edges".
pub const LINES: &[Term] = &[
    w("plain", "plain", "", "straight"),
    w("wavy", "wavy", "undy|undée|unde|ondé", "wavy"),
    w("wavy_crested", "wavy crested", "crested wavy", "breaking-wave"),
    w("engrailed", "engrailed", "ingrailed|engr|engrelé", "scalloped"),
    w("invected", "invected", "invecked|canellé", "outward-scalloped"),
    w("nebuly", "nebuly", "nebulé|nebulée|nébulé", "cloud-shaped"),
    w("rayonny", "rayonny", "rayonné|radiant|rayonnant", "flame-shaped"),
    w("thorny", "thorny", "", "thorny"),
    w("indented", "indented", "danché|dentelé", "zigzag"),
    w("dancetty", "dancetty", "dancettee|dancetté|dancy|daunce", "large zigzag"),
    w("raguly", "raguly", "ragged|ragulé", "slanting stub"),
    w("dovetailed", "dovetailed", "dovetail", "dovetail"),
    w("potenty", "potenty", "", "T-shaped"),
    w("urdy", "urdy", "champagné", "pointed-paling"),
    w("meander", "meandered", "meander|greek key", "Greek-key"),
    w("embattled", "embattled", "battled|crenellated|crenelated|crenelly|crenelé|embatteled", "battlemented"),
    w("counter_embattled", "counter-embattled", "embattled counter embattled", "battlemented on both sides"),
    w("bretessed", "bretessed", "bretessé", "matching battlemented"),
    w("embattled_grady", "embattled grady", "grady|battled grady|battled embattled", "stepped-battlement"),
    w("embattled_arrondi", "embattled arrondi", "", "round-topped battlement"),
    w("embattled_ghibelline", "embattled ghibelline", "embattled in the ghibelline manner", "swallowtail-battlement"),
    w("stepped", "stepped", "per degrees", "single-step"),
    w("escartelly", "escartelly", "escartelée|escartelé", "single-notch"),
    w("nowy", "nowy", "", "single-bulge"),
    w("angled", "angled", "", "single-kink"),
    w("bevilled", "bevilled", "beviled|bevelled", "lightning"),
    w("arched", "arched", "enarched|archy", "arched"),
    w("double_arched", "double arched", "double enarched", "double-arched"),
    w("trefly", "trefly", "treflé", "clover-set"),
    w("flory_counter_flory", "flory counter-flory", "flory counterflory|fleury counter fleury|floretty", "fleur-de-lis-set"),
    w("dancetty_floretty", "dancetty floretty", "dancetty florettee|dancetty flory", "zigzag with flowers"),
    w("fir_twig", "fir-twigged", "fir twigged|fir twig|sapiné", "fir-twig"),
    w("fir_tree", "fir-tree-topped", "sapinage|fir tree topped", "fir-tree"),
    w("erable", "érablé", "erable|maple leaf edged", "maple-leaf"),
];

/// How a pattern combines its two colours in words.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Join {
    /// "Ermine": the word alone when the colours are the usual ones, otherwise like `Over`.
    Fur(&'static str),
    /// "Azure billety Or"
    Over,
    /// "Vairy Or and Gules"; the word alone when the colours are the usual ones.
    Vair(&'static str),
    /// "Papelonny Or and Gules"
    Both,
}

pub struct Pattern {
    pub term: Term,
    pub join: Join,
}

const fn p(join: Join, term: Term) -> Pattern {
    Pattern { term, join }
}

pub const PATTERNS: &[Pattern] = &[
    p(Join::Fur("ermined"), w("ermine", "ermine", "erm|ermin", "ermine fur, white with black tails")),
    p(Join::Fur("ermined"), w("ermines", "ermines", "counter ermine|contre hermine", "black fur with white tails")),
    p(Join::Fur("ermined"), w("erminois", "erminois", "", "gold fur with black tails")),
    p(Join::Fur("ermined"), w("pean", "pean", "", "black fur with gold tails")),
    p(Join::Over, w("ermine_dotted", "ermined with three spots", "", "ermine tails with round spots")),
    p(Join::Over, w("ermine_breton", "ermined in the Breton manner", "ermine breton", "Breton ermine tails")),
    p(Join::Over, w("ermine_early", "ermined in the early manner", "", "early ermine tails")),
    p(Join::Over, w("ermine_plain", "strewn with ermine tails", "", "plain ermine tails")),
    p(Join::Vair("vairy"), w("vair", "vair", "vaire", "vair, squirrel fur drawn as blue and white bells")),
    p(Join::Vair("counter-vairy"), w("counter_vair", "counter-vair", "countervair", "rows of bells set base to base")),
    p(Join::Vair("vairy in pale"), w("vair_en_pale", "vair in pale", "", "bells stacked in columns")),
    p(Join::Vair("vairy in point"), w("vair_en_point", "vair in point", "vair en point", "staggered rows of bells")),
    p(Join::Vair("vairy ancient"), w("vair_ancien", "vair ancient", "vair ancien", "wavy rows of bells")),
    p(Join::Both, w("vair_curved", "curved vair", "", "round bells")),
    p(Join::Vair("potenty"), w("potent", "potent", "", "rows of T-shapes")),
    p(Join::Vair("counter-potenty"), w("counter_potent", "counter-potent", "counterpotent", "rows of T-shapes set base to base")),
    p(Join::Vair("potenty in pale"), w("potent_en_pale", "potent in pale", "", "T-shapes stacked in columns")),
    p(Join::Vair("potenty in point"), w("potent_en_point", "potent in point", "", "staggered rows of T-shapes")),
    p(Join::Both, w("papelonny", "papelonny", "papellony|papelonné", "overlapping butterfly scales")),
    p(Join::Both, w("plumete", "plumeté", "plumete|plumetty|feathered", "overlapping feathers")),
    p(Join::Both, w("scaly", "scaly", "escalé", "overlapping scales")),
    p(Join::Both, w("kursch", "kürsch", "kursch", "shaggy fur")),
    p(Join::Over, w("masoned", "masoned", "", "brickwork joints")),
    p(Join::Over, w("fretty", "fretty", "", "a woven lattice")),
    p(Join::Over, w("trellis", "trellised and cloué", "treillissé|trellised|latticed", "a nailed trellis")),
    p(Join::Both, w("honeycombed", "honeycombed", "", "a honeycomb")),
    p(Join::Over, w("diaper", "diapered", "", "an ogee damask")),
    p(Join::Over, w("damask", "damasked", "", "a pomegranate damask")),
    p(Join::Over, w("damask_palmette", "damasked with palmettes", "", "a palmette damask")),
    p(Join::Over, w("diaper_scroll", "diapered with scrolling vines", "", "scrolling vines")),
    p(Join::Over, w("diaper_vine", "diapered with trailing holly", "", "trailing holly")),
    p(Join::Over, w("diaper_rosette", "diapered with roses in lozenges", "", "roses in a lattice")),
    p(Join::Over, w("diaper_fleur", "diapered with lilies in lozenges", "", "lilies in a lattice")),
    p(Join::Over, w("diaper_tracery", "diapered with tracery", "", "Gothic tracery")),
    p(Join::Over, w("diaper_star", "diapered with stars and crosses", "", "stars and crosses")),
    p(Join::Over, w("semy_de_lis", "semy-de-lis", "semé de lis|semy of fleur de lis|powdered with fleur de lis|fleuretty", "scattered fleurs-de-lis")),
    p(Join::Over, w("crusily", "crusily", "semy of cross crosslet|semy of crosslet|crusilly|crusillé|semy of cross|crusuly", "scattered little crosses")),
    p(Join::Over, w("crusily_fitchy", "crusily fitchy", "crusilly fitchy|crusily fitched|semy of cross crosslet fitchy", "scattered little pointed crosses")),
    p(Join::Over, w("billety", "billety", "billetty|semy of billet|billetté", "scattered little oblongs")),
    p(Join::Over, w("goutty", "goutty", "gutty|goutté|gutté|semy of goutte|semy of drop", "scattered drops")),
    p(Join::Over, w("estoilly", "semy of estoiles", "estoilly", "scattered wavy stars")),
    p(Join::Over, w("mullety", "semy of mullets", "mullety|semy of star|estencely|starry", "scattered stars")),
    p(Join::Over, w("trefly", "semy of trefoils", "trefoily", "scattered clover leaves")),
    p(Join::Over, w("roses", "semy of roses", "", "scattered roses")),
    p(Join::Over, w("hearts", "semy of hearts", "", "scattered hearts")),
    p(Join::Over, w("bezanty", "semy of roundels", "roundelly", "scattered discs")),
    p(Join::Over, w("annulety", "semy of annulets", "annulety", "scattered rings")),
    p(Join::Over, w("oak_leaves", "semy of oak leaves", "", "scattered oak leaves")),
    p(Join::Over, w("bees", "semy of bees", "", "scattered bees")),
    p(Join::Both, w("tartan", "tartan", "plaid", "a tartan")),
    p(Join::Both, w("tartan_hunting", "hunting tartan", "", "a hunting tartan")),
    p(Join::Both, w("gingham", "gingham", "", "a gingham check")),
    p(Join::Both, w("houndstooth", "houndstooth", "", "a houndstooth check")),
    p(Join::Both, w("herringbone", "herringbone", "", "a herringbone weave")),
    p(Join::Both, w("argyle", "argyle", "", "an argyle check")),
    p(Join::Both, w("basket", "basket-woven", "basket weave", "a basket weave")),
    p(Join::Both, w("carbon", "carbon-woven", "carbon fibre", "a carbon weave")),
    p(Join::Both, w("checks", "chequy", "", "little checks")),
    p(Join::Both, w("lozenges", "lozengy", "fusily", "little diamonds")),
    p(Join::Both, w("zigzag", "chevronny", "", "zigzag stripes")),
    p(Join::Both, w("diagonal_stripes", "bendy", "", "diagonal stripes")),
    p(Join::Both, w("ticking", "ticked", "ticking", "ticking stripes")),
    p(Join::Both, w("pinstripes", "pinstriped", "pinstripes", "pinstripes")),
    p(Join::Both, w("seigaiha", "seigaiha", "", "Japanese waves")),
    p(Join::Both, w("asanoha", "asanoha", "", "a hemp-leaf lattice")),
    p(Join::Both, w("shippo", "shippo", "", "linked circles")),
    p(Join::Both, w("moorish_star", "Moorish-tiled", "", "Moorish star tiles")),
    p(Join::Both, w("zellige", "zellige-tiled", "zellige", "Moorish tilework")),
    p(Join::Both, w("greek_key", "Greek-key patterned", "", "a Greek key pattern")),
    p(Join::Both, w("celtic_rings", "Celtic-interlaced", "", "Celtic interlace")),
    p(Join::Both, w("celtic_knot", "Celtic-plaited", "", "a Celtic plait")),
    p(Join::Both, w("triangles", "patterned with triangles", "", "small triangles")),
    p(Join::Both, w("hexagons", "patterned with hexagons", "", "small hexagons")),
    p(Join::Both, w("cubes", "patterned with cubes", "", "tumbling blocks")),
    p(Join::Both, w("halftone", "halftoned", "", "halftone dots")),
    p(Join::Over, w("polka", "dotted", "", "small dots")),
    p(Join::Both, w("fans", "patterned with fans", "", "small fans")),
    p(Join::Both, w("brick", "brickwork", "", "brickwork")),
    p(Join::Both, w("wood", "wood-grained", "", "wood grain")),
    p(Join::Both, w("camouflage", "camouflaged", "camouflage", "camouflage")),
    p(Join::Both, w("damascus", "damascened", "", "watered steel")),
];

pub fn pattern(id: &str) -> Option<&'static Pattern> {
    PATTERNS.iter().find(|p| p.term.id == id)
}

pub const ARRANGEMENTS: &[Term] = &[
    w("single", "", "", "in the middle"),
    w("in_pale", "in pale", "palewise in pale|one above the other|one above another|one over the other", "one above the other"),
    w("in_fess", "in fess", "in fesse|side by side|in a row", "side by side"),
    w("in_bend", "in bend", "", "along a falling diagonal"),
    w("in_bend_sinister", "in bend sinister", "", "along a rising diagonal"),
    w("in_chief", "ranged in chief", "", "in a row along the top"),
    w("in_base", "ranged in base", "", "in a row along the bottom"),
    w("column_pairs", "in two columns", "in two pallets|in 2 columns", "in two columns"),
    w("rows", "in rows", "", "in rows"),
    w("in_chevron", "in chevron", "chevronwise", "in an upturned V"),
    w("in_chevron_inverted", "in chevron inverted", "in chevron reversed", "in a V"),
    w("in_cross", "in cross", "crosswise", "in a cross"),
    w("in_saltire", "in saltire", "saltirewise|saltireways", "in a diagonal cross"),
    w("in_pall", "in pall", "in pairle", "in a Y"),
    w("in_pile", "in pile", "pilewise", "in a wedge"),
    w("in_orle", "in orle", "around the edge", "around the edge"),
    w("semy", "semy", "", "scattered all over"),
    w("respectant", "respectant", "combatant|combattant|facing each other|affronted|confronty|supporting", "facing each other"),
    w("addorsed", "addorsed", "adorsed|endorsed|back to back", "back to back"),
    w("flanking", "in the flanks", "flanking|in flanks", "one at each side"),
    w("corners", "in the corners", "in each corner", "in the corners"),
    w("circle", "in annulo", "in a circle|in a ring|encircled", "in a circle"),
    w("star_field", "in staggered rows", "", "in staggered rows"),
    w("arc", "in arc", "arched in arc|in an arc", "in an arc"),
    w("triangle", "in triangle", "in a triangle", "in a triangle"),
    w("grid", "in a grid", "", "in a grid"),
    w("scatter", "scattered", "without number|sans nombre", "scattered about"),
    w("spiral", "in a spiral", "", "in a spiral"),
    w("sunburst", "radiating", "like rays", "pointing outwards like rays"),
];

/// Where something sits: blazon for arms, for flags, other spellings, plain words.
pub struct Spot {
    pub id: &'static str,
    pub arms: &'static str,
    pub flag: &'static str,
    pub also: &'static str,
    pub plain: &'static str,
}

const fn s(id: &'static str, arms: &'static str, flag: &'static str, also: &'static str, plain: &'static str) -> Spot {
    Spot { id, arms, flag, also, plain }
}

pub const SPOTS: &[Spot] = &[
    s("chief", "in chief", "in chief", "in the chief|at the top|above|in the honour point", "at the top"),
    s("base", "in base", "in base", "in the base|at the bottom|below|in nombril point", "at the bottom"),
    s("dexter", "in dexter flank", "at the hoist", "in the dexter flank|to dexter|on the dexter side|towards the hoist|in the hoist|in the dexter", "on the left"),
    s("sinister", "in sinister flank", "at the fly", "in the sinister flank|on the sinister side|in the fly|towards the fly|in the sinister", "on the right"),
    s("dexter_chief", "in dexter chief", "in the upper hoist", "in the dexter chief|in dexter chief point|in the dexter chief point|in the canton|in the dexter canton|in the first quarter|in chief dexter", "in the top left"),
    s("sinister_chief", "in sinister chief", "in the upper fly", "in the sinister chief|in sinister chief point|in the sinister chief point|in the sinister canton|in the second quarter|in chief sinister", "in the top right"),
    s("dexter_base", "in dexter base", "in the lower hoist", "in the dexter base|in dexter base point|in the third quarter|in base dexter", "in the bottom left"),
    s("sinister_base", "in sinister base", "in the lower fly", "in the sinister base|in sinister base point|in the fourth quarter|in base sinister", "in the bottom right"),
];

pub fn spot(id: &str) -> &'static Spot {
    SPOTS.iter().find(|s| s.id == id).unwrap_or(&SPOTS[0])
}

/// Spellings of the tinctures besides [`Tincture::name`] and [`Tincture::plain`].
pub const TINCTURES: &[(Tincture, &str)] = &[
    (Tincture::Or, "or|gold|golden|yellow|aur|ore|jaune"),
    (Tincture::Argent, "argent|ar|arg|argt|white|silver|silvery|blanc"),
    (Tincture::Gules, "gules|gu|gul|goules|gueules|geules|gulez|goulys|red|rouge"),
    (Tincture::Azure, "azure|az|azur|asure|azr|blue|bleu|b"),
    (Tincture::Vert, "vert|vt|green|sinople|verte"),
    (Tincture::Purpure, "purpure|purp|purpur|purple|pourpre|violet"),
    (Tincture::Sable, "sable|sa|sab|black|noir|sables"),
    (Tincture::Tenne, "tenne|tenny|tawny|tennie"),
    (Tincture::Sanguine, "sanguine|sanguin|blood red"),
    (Tincture::Murrey, "murrey|mulberry|murray"),
    (Tincture::Celeste, "bleu celeste|celeste|sky blue|light blue|bleu du ciel"),
    (Tincture::Cendree, "cendree|ash grey|ash gray|grey|gray|cendre"),
    (Tincture::Brunatre, "brunatre|brown"),
    (Tincture::Carnation, "carnation|flesh|flesh colour"),
    (Tincture::Orange, "orange"),
    (Tincture::Rose, "rose|pink"),
    (Tincture::Copper, "copper"),
    (Tincture::Buff, "buff"),
    (Tincture::Teal, "teal"),
    (Tincture::Navy, "navy|navy blue|dark blue"),
];

/// Names for free colours. None of them is also a name of a tincture, so that reading a
/// description gives back a free colour.
const COLOURS: &[(&str, u32)] = &[
    ("scarlet", 0xd22b2b), ("crimson", 0xb01030), ("vermilion", 0xe34a2c), ("dark red", 0x7a1010), ("maroon", 0x5a1520),
    ("salmon", 0xf0907a), ("hot pink", 0xe83e8c), ("pale pink", 0xf6cdd6), ("magenta", 0xc2187a), ("plum", 0x702850),
    ("bright purple", 0x8a35d0), ("lavender", 0xb9a5dc), ("indigo", 0x3a2a85), ("royal blue", 0x2350b8), ("bright blue", 0x1f78e0),
    ("cobalt", 0x0b4ea2), ("steel blue", 0x5a7fa6), ("pale blue", 0xbfdcee), ("turquoise", 0x2fb8b0), ("cyan", 0x38c8e8),
    ("midnight blue", 0x10163a), ("bright green", 0x28a745), ("emerald", 0x00803b), ("dark green", 0x173a22), ("olive", 0x6e7030),
    ("lime", 0xa4d233), ("sage", 0x9bb08a), ("pale green", 0xc6e4c0), ("lemon", 0xf7e24a), ("bright yellow", 0xffcd00),
    ("mustard", 0xb8902a), ("cream", 0xf8efd0), ("ivory", 0xfaf6ea), ("pure white", 0xffffff), ("amber", 0xf59f1a),
    ("bright orange", 0xf77f00), ("rust", 0xa5482a), ("chestnut", 0x7a4526), ("dark brown", 0x3a2418), ("tan", 0xc49a6c),
    ("sand", 0xe0cda0), ("pale grey", 0xd5d5d2), ("mid grey", 0x9c9c9c), ("dark grey", 0x4a4a4c), ("charcoal", 0x2e2f33),
    ("pure black", 0x000000), ("pure black", 0x24211f), ("slate", 0x5c6670),
];

/// A plain name for any colour.
pub fn colour_name(c: Rgb) -> &'static str {
    let far = |v: u32| {
        // Weighted distance that follows the eye better than plain RGB.
        let o = Rgb::hex(v);
        let mean = (c.0 as f64 + o.0 as f64) / 2.0 / 256.0;
        let d = |a: u8, b: u8| (a as f64 - b as f64).powi(2);
        (2.0 + mean) * d(c.0, o.0) + 4.0 * d(c.1, o.1) + (3.0 - mean) * d(c.2, o.2)
    };
    COLOURS.iter().min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map_or("grey", |x| x.0)
}

/// Blazon word for an ink: "Azure", "crimson".
pub fn ink_name(i: Ink) -> String {
    match i {
        Ink::T(t) => t.name().into(),
        Ink::Custom(c) => colour_name(c).into(),
    }
}

/// Everyday word for an ink: "blue", "crimson".
pub fn ink_plain(i: Ink) -> &'static str {
    match i {
        Ink::T(t) => t.plain(),
        Ink::Custom(c) => colour_name(c).trim_start_matches("pure "),
    }
}

const NUMBERS: [&str; 21] = [
    "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen",
    "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
];
const TENS: [(&str, u32); 8] = [
    ("twenty", 20), ("thirty", 30), ("forty", 40), ("fifty", 50), ("sixty", 60), ("seventy", 70), ("eighty", 80), ("ninety", 90),
];

pub fn number(n: u32) -> String {
    if let Some(w) = NUMBERS.get(n as usize) {
        return (*w).into();
    }
    match TENS.iter().rev().find(|(_, v)| *v <= n) {
        Some((w, v)) if n == *v => (*w).into(),
        Some((w, v)) if n < 100 => format!("{w}-{}", NUMBERS[(n - v) as usize]),
        _ => n.to_string(),
    }
}

/// Value of one number word or digits.
pub fn read_number(w: &str) -> Option<u32> {
    if let Some(i) = NUMBERS.iter().skip(1).position(|n| *n == w) {
        return Some(i as u32 + 1);
    }
    match w {
        "dozen" => Some(12),
        "sevin" => Some(7),
        _ => TENS.iter().find(|(t, _)| *t == w).map(|x| x.1).or_else(|| w.parse().ok().filter(|n| *n < 1000)),
    }
}

const ORDINALS: [&str; 12] =
    ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
const ROMAN: [&str; 12] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii"];

/// "first", "1st", "i": the number of a quarter or of a colour already named. Digits alone are
/// left to the caller, who can tell "1 and 4" from "4 lions".
pub fn read_ordinal(w: &str) -> Option<u32> {
    let place = |l: &[&str]| l.iter().position(|o| *o == w).map(|i| i as u32 + 1);
    let short = || ["st", "nd", "rd", "th", "d"].iter().find_map(|e| w.strip_suffix(e)?.parse().ok());
    place(&ORDINALS).or_else(|| place(&ROMAN)).or_else(short).filter(|n| (1..=99).contains(n))
}

pub fn article(next: &str) -> &'static str {
    match next.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u' | 'é') if !next.starts_with("uni") && !next.starts_with("Uni") => "an",
        Some('h') if next.starts_with("hour") => "an",
        _ => "a",
    }
}

// ---- Folding spellings together ----

/// Lower case without accents.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Old and foreign spellings of single words, applied to everything that is read.
const SPELLINGS: &[(&str, &str)] = &[
    ("lys", "lis"), ("lyon", "lion"), ("lyons", "lions"), ("lyoncel", "lioncel"), ("gardant", "guardant"), ("reguardant", "regardant"), ("regardent", "regardant"),
    ("cabossed", "caboshed"), ("cabosed", "caboshed"), ("cabochee", "caboshed"), ("molet", "mullet"), ("mollet", "mullet"),
    ("molets", "mullets"), ("mollets", "mullets"), ("mulet", "mullet"), ("mulets", "mullets"), ("egle", "eagle"), ("roses", "roses"),
    ("ramping", "rampant"), ("raumpant", "rampant"), ("botonny", "bottony"), ("botony", "bottony"), ("bottonee", "bottony"), ("botonnee", "bottony"),
    ("flory", "fleury"), ("florey", "fleury"), ("fleuretty", "fleury"), ("floree", "fleury"), ("fleuretee", "fleury"),
    ("patee", "paty"), ("pattee", "paty"), ("patty", "paty"), ("formee", "formy"), ("patence", "patonce"),
    ("fitchee", "fitchy"), ("fitche", "fitchy"), ("fitched", "fitchy"), ("moulin", "moline"), ("molyn", "moline"), ("pommee", "pommy"), ("pometty", "pommy"),
    ("fourchee", "fourchy"), ("gemels", "gemel"), ("gemelles", "gemel"), ("escalop", "escallop"), ("escallops", "escallops"), ("escalops", "escallops"),
    ("scallop", "escallop"), ("scallops", "escallops"), ("griffon", "griffin"), ("gryphon", "griffin"), ("griffons", "griffins"), ("gryphons", "griffins"),
    ("wyvern", "wyvern"), ("wivern", "wyvern"), ("splendor", "splendour"), ("charg'd", "charged"), ("chargd", "charged"), ("btw", "between"), ("bet", "between"),
    ("betw", "between"), ("&", "and"), ("+", "and"), ("et", "and"), ("semee", "semy"), ("seme", "semy"), ("powdered", "semy"), ("strewn", "semy"), ("poudre", "semy"),
    ("counterchangd", "counterchanged"), ("ctrchgd", "counterchanged"), ("saint", "st"), ("quarterley", "quarterly"), ("quaterly", "quarterly"),
    ("fesse", "fess"), ("fesses", "fesses"), ("erazed", "erased"), ("coupd", "couped"), ("cupped", "couped"), ("cotized", "cotised"), ("coticed", "cotised"),
    ("rampent", "rampant"), ("passent", "passant"), ("passt", "passant"), ("rampt", "rampant"), ("ramp", "rampant"), ("pass", "passant"), ("guard", "guardant"),
    ("ppr", "proper"), ("un", "a"), ("une", "a"), ("dor", "or"), ("dargent", "argent"), ("dazur", "azure"), ("eng", "engrailed"), ("engd", "engrailed"), ("ind", "indented"), ("chev", "chevron"), ("color", "colour"), ("colored", "coloured"),
];

const IRREGULAR: &[(&str, &str)] = &[
    ("wolves", "wolf"), ("leaves", "leaf"), ("sheaves", "sheaf"), ("calves", "calf"), ("men", "man"), ("women", "woman"), ("feet", "foot"),
    ("geese", "goose"), ("mice", "mouse"), ("oxen", "ox"), ("delves", "delf"), ("knives", "knife"), ("bowmen", "bowman"), ("gladii", "gladius"),
    ("caducei", "caduceus"), ("pegasi", "pegasus"), ("sagittarii", "sagittarius"), ("ouroboroi", "ouroboros"), ("discoboloi", "discobolus"),
    ("staves", "staff"), ("loaves", "loaf"), ("dice", "dice"), ("pikes", "pike"), ("axes", "axe"), ("horses", "horse"), ("roses", "rose"),
    ("houses", "house"), ("suns", "sun"), ("eyes", "eye"), ("hooves", "hoof"), ("pomeis", "pomme"), ("pomeys", "pomme"), ("torteaux", "torteau"),
    ("gules", "gules"), ("ermines", "ermines"), ("cutlasses", "cutlass"), ("octopuses", "octopus"), ("tortoises", "tortoise"), ("lozenges", "lozenge"),
    ("spheres", "sphere"), ("quills", "quill"), ("colosses", "colossus"), ("flaunches", "flaunches"), ("gussets", "gussets"), ("flasques", "flasques"),
];

/// Singular of an already folded word. Only has to be consistent, not always right.
pub fn singular(w: &str) -> String {
    if let Some(x) = IRREGULAR.iter().find(|x| x.0 == w) {
        return x.1.into();
    }
    if let Some(stem) = w.strip_suffix("ies").filter(|s| s.len() > 1) {
        return format!("{stem}y");
    }
    for end in ["ches", "shes", "sses", "xes", "zes"] {
        if w.ends_with(end) {
            return w[..w.len() - 2].into();
        }
    }
    if w.len() > 3 && w.ends_with('s') && !["ss", "us", "is"].iter().any(|e| w.ends_with(e)) {
        return w[..w.len() - 1].into();
    }
    w.into()
}

/// One word as the reader sees it: folded, without apostrophes, in the usual spelling.
pub fn word(raw: &str) -> String {
    let w: String = fold(raw).chars().filter(|c| !matches!(c, '\'' | '’')).collect();
    SPELLINGS.iter().find(|s| s.0 == w).map_or(w, |s| s.1.into())
}

/// A phrase in the form used as a key: usual spelling, singular, hyphens as spaces.
pub fn key(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || matches!(c, '-' | ',' | '(' | ')'))
        .filter(|w| !w.is_empty())
        .map(|w| singular(&word(w)))
        .collect::<Vec<_>>()
        .join(" ")
}

pub type Index = HashMap<String, &'static str>;

fn index(list: impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)>) -> Index {
    let mut m = Index::new();
    for (id, one, many, also) in list {
        for phrase in [one, many].into_iter().chain(also.split('|')) {
            let k = key(phrase);
            if !k.is_empty() {
                // The first entry wins, so tables list the most usual meaning first.
                m.entry(k).or_insert(id);
            }
        }
    }
    m
}

macro_rules! indexes {
    ($($name:ident: $list:expr;)*) => {
        $(pub fn $name() -> &'static Index {
            static I: OnceLock<Index> = OnceLock::new();
            I.get_or_init(|| index($list))
        })*
    };
}

indexes! {
    ordinaries: ORDINARIES.iter().map(|t| (t.id, t.one, t.many, t.also));
    divisions: DIVISIONS.iter().filter(|t| t.id != "plain").map(|t| (t.id, t.one, t.many, t.also));
    lines: LINES.iter().filter(|t| t.id != "plain").map(|t| (t.id, t.one, t.many, t.also));
    patterns: PATTERNS.iter().map(|p| (p.term.id, p.term.one, p.term.many, p.term.also));
    vairy: PATTERNS.iter().filter_map(|p| match p.join { Join::Vair(w) => Some((p.term.id, w, "", "")), _ => None });
    arrangements: ARRANGEMENTS.iter().map(|t| (t.id, t.one, t.many, t.also));
    spots: SPOTS.iter().map(|s| (s.id, s.arms, s.flag, s.also));
    tinctures: TINCTURES.iter().map(|(t, also)| (t.id(), "", "", *also));
    colours: COLOURS.iter().map(|(n, _)| (*n, *n, "", ""));
}

pub fn colour(name: &str) -> Option<Rgb> {
    COLOURS.iter().find(|c| c.0 == name).map(|c| Rgb::hex(c.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{arrange, divisions, lines, ordinaries, patterns, Info};

    #[test]
    fn every_kind_has_words() {
        let check = |ids: Vec<&str>, list: &[Info], what: &str| {
            let missing: Vec<_> = list.iter().filter(|i| !ids.contains(&i.id)).map(|i| i.id).collect();
            assert!(missing.is_empty(), "{what} without words: {missing:?}");
            let gone: Vec<_> = ids.iter().filter(|i| !list.iter().any(|l| l.id == **i)).collect();
            assert!(gone.is_empty(), "words for unknown {what}: {gone:?}");
        };
        let ids = |l: &'static [Term]| l.iter().map(|t| t.id).collect::<Vec<_>>();
        check(ids(ORDINARIES), ordinaries::ALL, "ordinaries");
        check(ids(DIVISIONS), divisions::ALL, "divisions");
        check(ids(LINES), lines::ALL, "lines");
        check(ids(ARRANGEMENTS), arrange::ALL, "arrangements");
        check(PATTERNS.iter().map(|p| p.term.id).collect(), patterns::ALL, "patterns");
        assert_eq!(TINCTURES.len(), Tincture::ALL.len());
    }

    #[test]
    fn own_words_are_read_back() {
        for t in ORDINARIES {
            assert_eq!(ordinaries().get(&key(t.one)), Some(&t.id), "{}", t.one);
            assert!(t.many.is_empty() || key(t.many) == key(t.one), "{} / {}", t.many, t.one);
        }
        for t in LINES.iter().skip(1) {
            assert_eq!(lines().get(&key(t.one)), Some(&t.id), "{}", t.one);
        }
        for t in Tincture::ALL {
            assert_eq!(tinctures().get(&key(t.name())), Some(&t.id()), "{}", t.name());
            assert_eq!(tinctures().get(&key(t.plain())), Some(&t.id()), "{}", t.plain());
        }
        for (name, v) in COLOURS {
            assert_eq!(colour_name(Rgb::hex(*v)), *name);
            assert!(!tinctures().contains_key(&key(name)), "{name} is a tincture too");
        }
    }

    #[test]
    fn numbers_both_ways() {
        for n in 1..100 {
            let text = number(n);
            let total: u32 = text.split('-').filter_map(read_number).sum();
            assert_eq!(total, n, "{text}");
        }
        assert_eq!((read_ordinal("fourth"), read_ordinal("4th"), read_ordinal("iv"), read_ordinal("2nd")), (Some(4), Some(4), Some(4), Some(2)));
        assert_eq!(read_ordinal("7"), None);
    }

    #[test]
    fn singulars() {
        for (many, one) in [("crosses", "cross"), ("lions", "lion"), ("fleurs-de-lys", "fleur de lis"), ("lions' heads", "lion head"), ("Wolves", "wolf"), ("branches", "branch"), ("cross", "cross")] {
            assert_eq!(key(many), one);
        }
    }
}
