//! Recognises charges by their words.

use super::words::key;
use crate::charges;
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

/// Words that describe how a charge stands or is cut. They may come in any order after the noun,
/// and a missing one does not make it another charge.
const ATTITUDES: &[&str] = &[
    "rampant", "passant", "guardant", "regardant", "statant", "sejant", "couchant", "dormant", "salient", "courant", "segreant",
    "displayed", "erased", "couped", "caboshed", "naiant", "hauriant", "urinant", "embowed", "volant", "rising", "close", "lodged",
    "trippant", "erect", "nowed", "slipped", "stringed", "eradicated", "affronty", "gaze", "at", "elevated", "expanded", "inverted",
    "vigilant", "proud", "demi", "fourchee", "fourchy", "crowned", "collared", "winged", "belled", "jessed", "stalked", "leaved", "fructed", "queued", "queue",
    "tailed", "coward", "forked", "double", "single", "triple", "towered", "turreted", "coupé", "issuant", "naissant", "clad", "armoured",
    "vambraced", "habited", "sinister", "dexter", "open", "closed", "clasped", "bound", "fitchy", "in", "his", "her", "its", "pride", "piety",
];

/// Other names, with the charge they are drawn as.
const ALIASES: &[(&str, &str)] = &[
    ("small flame", "small_fire"), ("castle twin towered", "castle_twin_towered"), ("castle double towered", "castle_twin_towered"),
    ("tower triple towered", "castle"),
    ("lion", "lion_rampant"), ("leopard", "lion_passant_guardant"), ("lioncel", "lion_rampant"), ("lioncel rampant", "lion_rampant"),
    ("leopard rampant", "lion_rampant"), ("leopard face", "lion_head_caboshed"), ("leopard head", "lion_head_caboshed"),
    ("lion head", "lion_head_erased"), ("lion head couped", "lion_head_erased"), ("lion couchant", "lion_sejant"), ("eagle", "eagle"),
    ("eaglet", "eagle"), ("alerion", "eagle"), ("eagle double headed", "eagle_two_heads"), ("double headed eagle displayed", "eagle_two_heads"),
    ("eagle with two head", "eagle_two_heads"), ("two headed eagle", "eagle_two_heads"), ("imperial eagle", "eagle_two_heads"),
    ("merlette", "martlet"), ("merlion", "martlet"), ("footless swallow", "martlet"), ("bird", "swallow"), ("star", "mullet"), ("star of five point", "mullet"), ("etoile", "estoile"), ("estoyle", "estoile"),
    ("plain star", "star"), ("spur rowel", "mullet"), ("rowel", "mullet"), ("crosslet", "cross_crosslet"), ("cross", "cross_couped"), ("plain cross", "cross_couped"),
    ("cross pattee", "cross_paty"), ("cross paty fitchy", "cross_fitchy"), ("cross crosslet fitchy", "cross_crosslet"), ("greek cross", "cross_couped"),
    ("cross humetty", "cross_couped"), ("saltorel", "saltire"), ("saltire", "saltire"), ("cross flory", "cross_fleury"), ("cross botony", "cross_bottony"),
    ("wheatsheaf", "garb"), ("wheat sheaf", "garb"), ("sheaf of wheat", "garb"), ("sheaf", "garb"), ("flower de luce", "fleur_de_lis"), ("lily", "fleur_de_lis"),
    ("flower de lis", "fleur_de_lis"), ("fleur de luce", "fleur_de_lis"), ("fleur lis", "fleur_de_lis"), ("lis", "fleur_de_lis"), ("scallop shell", "escallop"), ("shell", "escallop"),
    ("cockle", "escallop"), ("rose", "rose"), ("tudor rose", "heraldic_rose"), ("heraldic rose", "rose"), ("castle", "castle"), ("castle of three tower", "castle"),
    ("castle with three tower", "castle"), ("sun", "sun"), ("sun in splendour", "sun"), ("moon", "crescent"), ("half moon", "crescent"), ("crescent moon", "crescent"), ("disc", "roundel"),
    ("circle", "roundel"), ("ball", "roundel"), ("roundle", "roundel"), ("ring", "annulet"), ("diamond", "lozenge"), ("spindle", "fusil"), ("fusil conjoined", "fusil"),
    ("lozenge conjoined", "lozenge"), ("drop", "goutte"), ("gutte", "goutte"), ("gout", "goutte"), ("human heart", "heart"), ("body heart", "heart"), ("shield", "escutcheon"), ("inescutcheon", "escutcheon"),
    ("escocheon", "escutcheon"), ("small shield", "escutcheon"), ("oak", "oak"), ("oak tree", "oak"), ("fir tree", "pine_tree"), ("fir", "pine_tree"), ("fish", "salmon"), ("luce", "pike"), ("lucy", "pike"),
    ("barbel", "salmon"), ("trout", "salmon"), ("herring", "salmon"), ("dolphin", "dolphin"), ("whale", "whale_tail"), ("ship", "lymphad"), ("galley", "lymphad"), ("boat", "boat"), ("longship", "drakkar"),
    ("book", "open_book"), ("open book", "open_book"), ("horse", "horse_passant"), ("stag", "stag_passant"), ("hart", "stag_passant"), ("buck", "stag_passant"), ("deer", "stag_passant"), ("hind", "hind_statant"),
    ("stag trippant", "stag_passant"), ("hart trippant", "stag_passant"), ("buck trippant", "stag_passant"), ("stag lodged", "stag_lodged_regardant"), ("stag at gaze", "stag_passant"),
    ("stag head", "stag_head_caboshed"), ("buck head", "stag_head_caboshed"), ("hart head", "stag_head_caboshed"), ("buck head caboshed", "stag_head_caboshed"), ("bull head", "bull_head_caboshed"), ("ox head", "bull_head_caboshed"),
    ("bull", "bull_passant"), ("ox", "bull_passant"), ("cow", "cow_statant"), ("ram", "ram_passant"), ("goat", "goat"), ("boar", "boar_rampant"), ("wild boar", "boar_rampant"), ("boar passant", "boar_rampant"),
    ("boar head", "boar_head_erased"), ("boar head couped", "boar_head_erased"), ("bear", "bear_rampant"), ("wolf", "wolf_rampant"), ("wolf head", "wolf_head_erased"), ("horse head", "horse_head_couped"),
    ("ram head", "ram_head_erased"), ("dog", "talbot_passant"), ("hound", "greyhound_courant"), ("greyhound", "greyhound_courant"), ("talbot", "talbot_passant"), ("cat", "cat_passant_guardant"), ("hare", "rabbit_sejant"), ("rabbit", "rabbit_sejant"),
    ("coney", "rabbit_sejant"), ("squirrel", "squirrel"), ("dragon", "dragon_passant"), ("griffin", "griffin_rampant"), ("griffin rampant", "griffin_rampant"), ("unicorn", "unicorn_rampant"), ("serpent", "snake"),
    ("snake", "snake"), ("biscione", "snake"), ("adder", "serpent"), ("crow", "raven"), ("corbie", "raven"), ("chough", "chough"), ("becket", "chough"), ("rook", "raven"), ("cormorant", "raven"), ("falcon", "falcon"), ("hawk", "falcon"), ("rooster", "cock"), ("moorcock", "cock"),
    ("crane", "heron"), ("pelican", "stork"), ("pelican in her piety", "stork"), ("phoenix", "eagle"), ("swan head", "swan_erased"), ("pheon", "arrowhead"), ("arrowhead", "arrowhead"), ("arrow", "arrow"), ("lance", "spear"), ("tilting spear", "spear"),
    ("axe", "axe"), ("battle axe", "axe"), ("poleaxe", "axe"), ("scimitar", "sabre"), ("seax", "falchion"), ("hammer", "claw_hammer"), ("hunting horn", "hunting_horn"), ("horn", "bugle_horn"), ("bugle", "bugle_horn"), ("bugle horn", "bugle_horn"),
    ("fetlock", "fetterlock"), ("shacklebolt", "fetterlock"), ("padlock", "padlock"), ("portcullis", "portcullis"), ("bridge", "bridge"), ("chess rook", "chess_rook"), ("tower", "tower"), ("column", "column"), ("pillar", "column"), ("mill rind", "millrind"), ("millrind", "millrind"),
    ("fer de moline", "millrind"), ("millrine", "millrind"), ("katherine wheel", "catherine_wheel"), ("cartwheel", "wheel"), ("wheel", "wheel"), ("crown", "crown"), ("coronet", "crown_royal"), ("hand", "hand"), ("dexter hand", "hand"), ("sinister hand", "hand"), ("hand appaumy", "hand"),
    ("dexter hand appaumy", "hand"), ("arm", "arm_embowed_vambraced"), ("dexter arm embowed", "arm_embowed_vambraced"), ("arm embowed", "arm_embowed_vambraced"), ("shinbone", "bone"), ("shin bone", "bone"), ("thighbone", "bone"), ("human skull", "skull_human"),
    ("flame", "flame"), ("fire", "flame"), ("beacon", "torch"), ("lamp", "old_lantern"), ("holy lamb", "agnus_dei"), ("agnus dei", "agnus_dei"),
    ("trefoil", "trefoil"), ("clover leaf", "trefoil"), ("clover", "trefoil"), ("fraise", "cinquefoil"), ("strawberry flower", "cinquefoil"), ("cinqfoil", "cinquefoil"), ("sixfoil", "sexfoil"), ("rainbow", "waves"), ("gear", "gear"), ("cogwheel", "gear"),
    ("ermine spot", "ermine_spot"), ("ermine tail", "ermine_spot"), ("star of david", "hexagram"), ("pentacle", "pentagram"), ("triskelion", "triskele"), ("wool pack", "bucket"), ("manche", "maunch"), ("sleeve", "maunch"), ("bouget", "water_bouget"), ("water budget", "water_bouget"), ("carbuncle", "escarbuncle"), ("caltrap", "caltrop"), ("galtrap", "caltrop"), ("pomegranate", "pomegranate"), ("bee", "bee"), ("church bell", "bell"), ("knot", "bowen_knot"), ("bowen knot", "bowen_knot"),
    ("helmet", "helmet"), ("esquire helmet", "helmet"), ("esquire helm", "helmet"), ("knight helmet", "helmet"), ("barred helmet", "helmet"), ("crossed key", "key"), ("bishop mitre", "mitre"), ("crozier", "crosier"), ("mountain", "peaks"), ("thunderbolt", "lightning"), ("lightning bolt", "lightning"), ("crancelin", "crancelin"), ("crown of rue", "crancelin"), ("quill pen", "quill"), ("chain", "chain"),
    ("pair of scissor", "scissors"), ("scissor", "scissors"), ("shear", "scissors"), ("pair of manacle", "manacles"), ("manacle", "manacles"), ("card spade", "spade_suit"), ("saracen head", "head_wreathed"), ("moor head", "head_wreathed"), ("savage head", "head_wreathed"), ("maiden head", "head"), ("card club", "club_suit"),
];

/// Pairs that the library has as one crossed figure.
pub const CROSSED: &[(&str, &str)] = &[("sword", "crossed_swords"), ("axe", "crossed_axes"), ("sabre", "sabres_crossed"), ("bone", "crossed_bones")];

#[derive(Debug, Clone)]
pub struct Hit {
    pub id: &'static str,
    /// Words used.
    pub len: usize,
    /// Positions (from the first word) of descriptions the art does not show.
    pub unused: Vec<usize>,
}

struct Catalogue {
    exact: HashMap<String, &'static str>,
    /// Charges by noun, each with its attitudes.
    nouns: HashMap<String, Vec<(BTreeSet<String>, &'static str)>>,
    tags: HashMap<String, &'static str>,
    longest: usize,
}

fn attitude(w: &str) -> bool {
    ATTITUDES.contains(&w)
}

fn catalogue() -> &'static Catalogue {
    static C: OnceLock<Catalogue> = OnceLock::new();
    C.get_or_init(|| {
        let mut c = Catalogue { exact: HashMap::new(), nouns: HashMap::new(), tags: HashMap::new(), longest: 1 };
        for (phrase, id) in ALIASES {
            // Checked by a test, so a renamed charge does not go unnoticed.
            if let Some(info) = charges::get(id) {
                c.exact.insert(key(phrase), &info.id);
            }
        }
        for info in charges::all() {
            let id = info.id.as_str();
            for phrase in [&info.blazon, &info.plural, &info.name] {
                c.exact.entry(key(phrase)).or_insert(id);
            }
            let blazon = key(&info.blazon);
            let (about, noun): (Vec<&str>, Vec<&str>) = blazon.split(' ').partition(|w| attitude(w));
            if !noun.is_empty() {
                c.nouns.entry(noun.join(" ")).or_default().push((about.iter().map(|w| w.to_string()).collect(), id));
            }
            for tag in info.tags.split_whitespace() {
                c.tags.entry(key(tag)).or_insert(id);
            }
        }
        c.exact.remove("");
        c.longest = c.exact.keys().map(|k| k.split(' ').count()).max().unwrap_or(1).min(9);
        c
    })
}

/// The charge named at the start of `words` (singular forms), if any.
pub fn find(words: &[&str]) -> Option<Hit> {
    let c = catalogue();
    let exact = (1..=words.len().min(c.longest)).rev().find_map(|n| {
        // The name must begin with a noun or a word that is part of a longer name.
        c.exact.get(&words[..n].join(" ")).map(|id| (*id, n))
    });
    let noun = (1..=words.len().min(c.longest)).rev().find_map(|n| c.nouns.get(&words[..n].join(" ")).map(|v| (v, n)));
    // "Inverted" turns the drawing, unless it is part of a name.
    let run = |from: usize| from + words[from..].iter().take_while(|w| attitude(w) && **w != "inverted" && !matches!(**w, "in" | "his" | "her" | "its" | "at")).count();
    if let Some((list, n)) = noun {
        let end = run(n);
        let about: Vec<&str> = words[n..end].to_vec();
        let named = exact.filter(|(_, len)| *len > n);
        let score = |(set, id): &(BTreeSet<String>, &'static str)| {
            let hits = about.iter().filter(|w| set.contains(**w)).count() as i32;
            let usual = exact.is_some_and(|e| e.0 == *id);
            (hits * 4 - set.len() as i32, usual)
        };
        let best = list.iter().max_by_key(|x| score(x))?;
        let hits = about.iter().filter(|w| best.0.contains(**w)).count();
        // A whole name in the catalogue beats a partial match on the noun.
        if hits > 0 && named.is_none_or(|(_, len)| hits + n >= len) {
            let unused = (n..end).filter(|i| !best.0.contains(words[*i])).collect();
            return Some(Hit { id: best.1, len: end, unused });
        }
    }
    let (id, n) = exact?;
    let end = run(n);
    Some(Hit { id, len: end, unused: (n..end).collect() })
}

/// The charge that is tagged with a word.
pub fn tagged(word: &str) -> Option<&'static str> {
    if word.len() < 4 { None } else { catalogue().tags.get(word).copied() }
}

/// Edits between two words; anything above `limit` only says that there are more. Swapped neighbours count as one.
pub fn distance(a: &str, b: &str, limit: usize) -> usize {
    if a.chars().count().abs_diff(b.chars().count()) > limit {
        return limit + 1;
    }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut before: Vec<usize> = vec![0; b.len() + 1];
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for i in 0..a.len() {
        let mut row = vec![i + 1; b.len() + 1];
        for j in 0..b.len() {
            row[j + 1] = (last[j] + usize::from(a[i] != b[j])).min(last[j + 1] + 1).min(row[j] + 1);
            if i > 0 && j > 0 && a[i] == b[j - 1] && a[i - 1] == b[j] {
                row[j + 1] = row[j + 1].min(before[j - 1] + 1);
            }
        }
        // It only grows from here.
        if row.iter().all(|d| *d > limit) {
            return limit + 1;
        }
        (before, last) = (last, row);
    }
    last[b.len()]
}

/// Every word that means something in a blazon.
pub struct Vocabulary {
    /// Words to correct towards.
    words: BTreeSet<String>,
    /// Words that are understood but too unusual to assume somebody meant them.
    others: BTreeSet<String>,
}

impl Vocabulary {
    pub fn knows(&self, w: &str) -> bool {
        self.words.contains(w) || self.others.contains(w) || super::words::read_number(w).is_some() || super::words::read_ordinal(w).is_some()
    }

    /// The word that a misspelt one stands for, if one is near enough.
    pub fn nearest(&self, w: &str) -> Option<&str> {
        // Two letters may only be wrong in a word long enough to be recognised without them.
        let limit = if w.chars().count() < 7 { 1 } else { 2 };
        let first = w.chars().next();
        self.words
            .iter()
            .filter(|k| k.len() > 2)
            .map(|k| (distance(w, k, limit), k.chars().next() != first, k))
            .filter(|x| x.0 <= if x.1 { 1 } else { limit })
            .min()
            .map(|x| x.2.as_str())
    }
}

pub fn vocabulary() -> &'static Vocabulary {
    static V: OnceLock<Vocabulary> = OnceLock::new();
    V.get_or_init(|| {
        use super::words as w;
        let c = catalogue();
        let split = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let lists = [w::ordinaries(), w::divisions(), w::lines(), w::patterns(), w::vairy(), w::arrangements(), w::spots(), w::tinctures(), w::colours()];
        let mut words: BTreeSet<String> = lists.iter().flat_map(|l| l.keys()).chain(c.exact.keys()).flat_map(|k| split(k)).collect();
        words.extend(ATTITUDES.iter().map(|s| s.to_string()));
        words.extend(super::read::OWN_WORDS.iter().flat_map(|l| l.iter()).map(|s| s.to_string()));
        words.extend(super::write::ROUNDELS.iter().map(|r| key(r.1)));
        let mut others: BTreeSet<String> = c.tags.keys().flat_map(|k| split(k)).collect();
        others.extend(super::read::ABSENT.iter().flat_map(|a| split(a.0)));
        others.extend(super::roll::ROLL.iter().filter(|e| e.quotable).flat_map(|e| split(&key(e.name))));
        Vocabulary { words, others }
    })
}

/// Names of charges closest in spelling to a phrase, nearest first, with their distance.
pub fn nearest(phrase: &str, limit: usize) -> Vec<(usize, &'static str, &'static str)> {
    let words = phrase.split(' ').count();
    let mut v: Vec<(usize, &str, &str)> = catalogue()
        .exact
        .iter()
        .filter(|(k, _)| k.split(' ').count() == words)
        .map(|(k, id)| (distance(phrase, k, limit), k.as_str(), *id))
        .filter(|x| x.0 <= limit)
        .collect();
    v.sort();
    v.dedup_by_key(|x| x.2);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> Option<(&'static str, usize)> {
        let k = key(s);
        find(&k.split(' ').collect::<Vec<_>>()).map(|h| (h.id, h.len))
    }

    #[test]
    fn aliases_exist() {
        let gone: Vec<_> = ALIASES.iter().chain(CROSSED).filter(|(_, id)| charges::get(id).is_none()).collect();
        assert!(gone.is_empty(), "{gone:?}");
    }

    #[test]
    fn every_charge_is_found_by_its_own_phrase() {
        // Plain names that go to the most usual drawing instead.
        const SHARED: &[&str] = &["ram head", "rabbit", "flame", "castle"];
        let mut wrong = vec![];
        for c in charges::all() {
            for phrase in [&c.blazon, &c.plural] {
                let want = key(phrase);
                let hit = id(phrase);
                // Two charges may share a phrase; then either will do.
                let same = |h: &str| h == c.id || key(&charges::get(h).unwrap().blazon) == key(&c.blazon) || SHARED.contains(&want.as_str());
                if !hit.is_some_and(|(h, n)| n == want.split(' ').count() && same(h)) {
                    wrong.push((phrase.clone(), hit));
                }
            }
        }
        assert!(wrong.is_empty(), "{} of them: {:?}", wrong.len(), &wrong[..wrong.len().min(30)]);
    }

    #[test]
    fn attitudes_in_any_order() {
        assert_eq!(id("lions guardant passant or"), Some(("lion_passant_guardant", 3)));
        assert_eq!(id("lion"), Some(("lion_rampant", 1)));
        let words = ["lion", "rampant", "regardant"];
        assert_eq!(find(&words).unwrap().unused, [2]);
    }

    #[test]
    fn distances() {
        assert_eq!((distance("lion", "lyon", 3), distance("mullet", "mulet", 3), distance("a", "abcdef", 2)), (1, 1, 3));
        assert_eq!(distance("gulse", "gules", 2), 1);
    }
}
