//! A roll of arms: real, well-known coats. They serve as examples to try, as names that can be
//! used inside a blazon ("Quarterly France and England"), and as the reader's test bed.

/// One entry of the roll.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub name: &'static str,
    pub blazon: &'static str,
    /// Can stand for the coat in a blazon.
    pub quotable: bool,
}

const fn e(name: &'static str, blazon: &'static str) -> Entry {
    Entry { name, blazon, quotable: false }
}

const fn q(name: &'static str, blazon: &'static str) -> Entry {
    Entry { name, blazon, quotable: true }
}

pub const ROLL: &[Entry] = &[
    // Kingdoms and lands
    q("England", "Gules, three lions passant guardant in pale Or armed and langued Azure"),
    q("France ancient", "Azure, semé-de-lis Or"),
    q("France modern", "Azure, three fleurs-de-lis Or"),
    q("Scotland", "Or, a lion rampant within a double tressure flory counter-flory Gules"),
    q("Ireland", "Azure, a harp Or stringed Argent"),
    q("Gwynedd", "Quarterly Or and Gules, four lions passant guardant counterchanged"),
    q("Castile", "Gules, a castle triple-towered Or ported Azure"),
    q("León", "Argent, a lion rampant Purpure"),
    e("Castile and León", "Quarterly, first and fourth Gules, a castle Or; second and third Argent, a lion rampant Purpure"),
    q("Aragon", "Or, four pallets Gules"),
    q("Portugal", "Argent, five escutcheons in cross Azure each charged with five plates; a bordure Gules charged with seven castles Or"),
    q("Brittany", "Ermine"),
    q("Normandy", "Gules, two lions passant guardant in pale Or"),
    q("Burgundy ancient", "Bendy of six Or and Azure, a bordure Gules"),
    q("Burgundy modern", "Azure semé-de-lis Or, a bordure compony Argent and Gules"),
    q("Champagne", "Azure, a bend Argent double cotised Or"),
    q("Toulouse", "Gules, a cross of Toulouse Or"),
    q("Dauphiné", "Or, a dolphin embowed Azure"),
    q("Savoy", "Gules, a cross Argent"),
    q("Flanders", "Or, a lion rampant Sable armed and langued Gules"),
    q("Brabant", "Sable, a lion rampant Or"),
    q("Luxembourg", "Barry of ten Argent and Azure, a lion rampant Gules"),
    q("Bavaria", "Fusily bendwise Argent and Azure"),
    q("Austria", "Gules, a fess Argent"),
    q("Hapsburg", "Or, a lion rampant Gules armed and langued Azure"),
    q("Bohemia", "Gules, a lion rampant Argent armed and langued Or"),
    q("Hungary", "Barry of eight Gules and Argent"),
    q("Poland", "Gules, an eagle displayed Argent armed Or"),
    q("Holy Roman Empire", "Or, a double-headed eagle Sable armed Gules"),
    q("Brandenburg", "Argent, an eagle displayed Gules armed Or"),
    q("Hesse", "Azure, a lion rampant barry Argent and Gules"),
    q("Saxony", "Barry of ten Sable and Or, a crancelin in bend Vert"),
    q("Denmark", "Or, semy of hearts Gules, three lions passant in pale Azure"),
    q("Sweden", "Azure, three crowns Or"),
    q("Norway", "Gules, a lion rampant Or"),
    q("Jerusalem", "Argent, a cross potent between four crosses couped Or"),
    q("Milan", "Argent, a serpent Azure"),
    e("Switzerland", "Gules, a cross couped Argent"),
    e("Bern", "Gules, on a bend Or a bear passant Sable"),
    q("Saint George", "Argent, a cross Gules"),
    q("Saint Andrew", "Azure, a saltire Argent"),
    q("Saint Patrick", "Argent, a saltire Gules"),
    e("Teutonic Order", "Argent, a cross paty Sable"),
    // English houses
    e("Scrope", "Azure, a bend Or"),
    e("Grosvenor", "Azure, a garb Or"),
    e("Warenne", "Chequy Or and Azure"),
    e("Clare", "Or, three chevrons Gules"),
    e("Percy", "Or, a lion rampant Azure"),
    e("Percy ancient", "Azure, five fusils in fess Or"),
    e("Neville", "Gules, a saltire Argent"),
    e("Beauchamp", "Gules, a fess between six cross crosslets Or"),
    e("Bohun", "Azure, a bend Argent cotised Or between six lions rampant Or"),
    e("Berkeley", "Gules, a chevron between ten crosses paty Argent"),
    e("Courtenay", "Or, three torteaux"),
    e("De Vere", "Quarterly Gules and Or, in the first quarter a mullet Argent"),
    e("Howard", "Gules, a bend between six cross crosslets Argent"),
    e("Stafford", "Or, a chevron Gules"),
    e("Talbot", "Gules, a lion rampant within a bordure engrailed Or"),
    e("Ferrers", "Vairy Or and Gules"),
    e("Chandos", "Or, a pile Gules"),
    e("Wake", "Or, two bars Gules, in chief three torteaux"),
    e("Grey", "Barry of six Argent and Azure"),
    e("FitzAlan", "Gules, a lion rampant Or armed and langued Azure"),
    e("Montagu", "Argent, three fusils in fess Gules"),
    e("Dacre", "Gules, three escallops Argent"),
    e("Zouche", "Gules, ten bezants, four, three, two and one"),
    e("Cornwall", "Sable, fifteen bezants"),
    e("Despenser", "Quarterly Argent and Gules, in the second and third quarters a fret Or, over all a bend Sable"),
    e("Spencer", "Quarterly Argent and Gules, in the second and third quarters a fret Or, over all on a bend Sable three escallops Argent"),
    e("Lancaster", "Gules, three lions passant guardant in pale Or, a label of three points Azure"),
    e("Mortimer", "Barry of six Or and Azure, an inescutcheon Argent"),
    e("Russell", "Argent, a lion rampant Gules, on a chief Sable three escallops of the field"),
    e("Cavendish", "Sable, three stags' heads caboshed Argent"),
    e("Stanley", "Argent, on a bend Azure three stags' heads caboshed Or"),
    e("Churchill", "Sable, a lion rampant Argent, on a canton Argent a cross Gules"),
    e("Cromwell", "Sable, a lion rampant Argent"),
    e("Washington", "Argent, two bars Gules, in chief three mullets of the second"),
    e("Shakespeare", "Or, on a bend Sable a spear of the field"),
    e("Hastings", "Or, a maunch Gules"),
    e("Ros", "Gules, three water bougets Argent"),
    e("Arundell", "Sable, six martlets Argent, three, two and one"),
    e("Valence", "Barry of ten Argent and Azure, eight martlets in orle Gules"),
    e("Thomas Becket", "Argent, three Cornish choughs proper"),
    e("Drake", "Sable, a fess wavy between two estoiles Argent"),
    e("Darwin", "Argent, on a bend Gules cotised Vert three escallops Or"),
    e("Newton", "Sable, two bones in saltire Argent"),
    // Scottish houses
    e("Douglas", "Argent, a heart Gules, on a chief Azure three mullets of the field"),
    e("Bruce", "Or, a saltire and a chief Gules"),
    e("Stewart", "Or, a fess chequy Azure and Argent"),
    e("Campbell", "Gyronny of eight Or and Sable"),
    e("Balliol", "Gules, an orle Argent"),
    e("Comyn", "Azure, three garbs Or"),
    e("Fraser", "Azure, three cinquefoils Argent"),
    e("Hay", "Argent, three escutcheons Gules"),
    e("Gordon", "Azure, three boars' heads erased Or"),
    e("Lindsay", "Gules, a fess chequy Argent and Azure"),
    e("Hamilton", "Gules, three cinquefoils Ermine"),
    e("MacLeod", "Azure, a castle triple-towered Argent"),
    // Elsewhere
    e("Barberini", "Azure, three bees Or"),
    e("Medici", "Or, five torteaux in orle, in chief a hurt"),
    e("Colonna", "Gules, a column Argent"),
    e("Holy See", "Gules, two keys in saltire Or"),
    e("Oxford University", "Azure, an open book Argent between three crowns Or"),
    e("England impaling France", "England impaling France modern"),
    e("Henry V", "Quarterly France modern and England"),
    e("United Kingdom", "Quarterly, 1 and 4 England; 2 Scotland; 3 Ireland"),
];

/// Blazon of named arms, for a key made by [`super::words::key`].
pub fn quoted(key: &str) -> Option<&'static Entry> {
    let alias = match key {
        "france" => "france modern",
        "leon" => "leon",
        "habsburg" => "hapsburg",
        "bretagne" => "brittany",
        "visconti" => "milan",
        "bourgogne" => "burgundy ancient",
        k => k,
    };
    ROLL.iter().filter(|e| e.quotable).find(|e| super::words::key(e.name) == alias)
}
