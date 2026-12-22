//! Finding charges by words.

use super::{all, ChargeInfo};
use std::collections::HashSet;
use std::sync::OnceLock;

/// Order of the groups in pickers.
const GROUPS: &[&str] = &[
    "Lions", "Beasts", "Birds", "Mythical", "Sea life", "Insects and reptiles", "Heads and limbs", "People",
    "Crosses", "Faith", "Stars and sky", "Geometric", "Knots", "Flowers", "Trees and plants", "Land and weather",
    "Crowns and regalia", "Weapons", "Armour", "Buildings", "Ships", "Vehicles", "Tools", "Household", "Music",
    "Science", "Sport and games", "Ribbons and flags",
];

pub fn group_rank(group: &str) -> usize {
    GROUPS.iter().position(|g| *g == group).unwrap_or(GROUPS.len())
}

/// Phrases and words people use, and what to look for instead. `@` names a group. The left side
/// may be several words; the right side is alternatives.
const SYNONYMS: &[(&str, &str)] = &[
    ("king of beasts", "lion @Lions"),
    ("king of the beasts", "lion @Lions"),
    ("king of the jungle", "lion @Lions"),
    ("big cat", "lion leopard tiger panther @Lions"),
    ("animal", "@Beasts @Lions @Birds"),
    ("beast", "@Beasts @Lions @Mythical"),
    ("bird", "@Birds"),
    ("fish", "fish @Sea_life"),
    ("sea", "@Sea_life @Ships anchor wave"),
    ("ocean", "@Sea_life @Ships"),
    ("insect", "bee butterfly @Insects_and_reptiles"),
    ("bug", "beetle bee @Insects_and_reptiles"),
    ("reptile", "snake lizard @Insects_and_reptiles"),
    ("snake", "snake serpent"),
    ("monster", "@Mythical"),
    ("mythical", "@Mythical"),
    ("fantasy", "@Mythical"),
    ("legend", "@Mythical"),
    ("creature", "@Mythical @Beasts"),
    ("flower", "@Flowers"),
    ("plant", "@Trees_and_plants @Flowers"),
    ("tree", "tree oak @Trees_and_plants"),
    ("leaf", "leaf leaves"),
    ("fruit", "apple grapes cherry pear pomegranate"),
    ("food", "wheat bread apple grapes cheese"),
    ("grain", "wheat garb"),
    ("weapon", "@Weapons"),
    ("gun", "gun rifle pistol cannon musket"),
    ("blade", "sword dagger knife sabre"),
    ("armor", "@Armour"),
    ("armour", "@Armour"),
    ("helmet", "helmet helm"),
    ("knight", "knight helm lance"),
    ("war", "@Weapons @Armour"),
    ("building", "@Buildings"),
    ("house", "house cabin @Buildings"),
    ("home", "house cabin"),
    ("fortress", "castle tower"),
    ("religion", "@Faith @Crosses"),
    ("religious", "@Faith @Crosses"),
    ("holy", "@Faith @Crosses"),
    ("christian", "@Crosses fish"),
    ("christ", "@Crosses lamb"),
    ("jewish", "hexagram menorah"),
    ("islam", "crescent"),
    ("muslim", "crescent"),
    ("buddhist", "lotus wheel dharma"),
    ("celtic", "triquetra triskele harp shamrock knot"),
    ("viking", "drakkar valknut axe raven thor"),
    ("norse", "valknut raven thor drakkar"),
    ("irish", "harp shamrock"),
    ("scottish", "thistle saltire"),
    ("welsh", "dragon"),
    ("english", "lion rose"),
    ("french", "fleur"),
    ("german", "eagle"),
    ("russian", "eagle"),
    ("japanese", "chrysanthemum katana torii"),
    ("canadian", "maple"),
    ("american", "eagle"),
    ("star", "mullet star estoile @Stars_and_sky"),
    ("sky", "@Stars_and_sky"),
    ("space", "rocket planet @Stars_and_sky"),
    ("moon", "crescent moon"),
    ("weather", "cloud lightning snowflake sun"),
    ("thunder", "lightning thunderbolt"),
    ("fire", "flame fire torch"),
    ("water", "wave fountain drop"),
    ("ship", "@Ships"),
    ("boat", "@Ships"),
    ("sailing", "@Ships anchor"),
    ("navy", "anchor trident @Ships"),
    ("car", "@Vehicles"),
    ("vehicle", "@Vehicles"),
    ("aeroplane", "plane"),
    ("airplane", "plane"),
    ("aircraft", "plane helicopter"),
    ("train", "locomotive"),
    ("transport", "@Vehicles @Ships"),
    ("tool", "@Tools"),
    ("work", "@Tools"),
    ("engineer", "gear cog wrench"),
    ("engineering", "gear cog wrench"),
    ("cog", "gear"),
    ("music", "@Music"),
    ("instrument", "@Music"),
    ("song", "lyre note @Music"),
    ("sport", "@Sport_and_games"),
    ("game", "@Sport_and_games"),
    ("football", "ball"),
    ("soccer", "ball"),
    ("science", "@Science"),
    ("knowledge", "book owl torch lamp"),
    ("wisdom", "owl book"),
    ("education", "book torch owl quill"),
    ("school", "book torch owl quill"),
    ("learning", "book torch owl lamp"),
    ("university", "book torch owl"),
    ("medicine", "asclepius caduceus"),
    ("medical", "asclepius caduceus"),
    ("doctor", "asclepius caduceus"),
    ("health", "asclepius caduceus heart"),
    ("justice", "scales sword"),
    ("law", "scales sword"),
    ("trade", "caduceus scales"),
    ("love", "heart rose"),
    ("peace", "dove olive"),
    ("death", "skull"),
    ("dead", "skull"),
    ("pirate", "skull cutlass"),
    ("luck", "clover horseshoe"),
    ("time", "hourglass clock"),
    ("royal", "crown sceptre orb @Crowns_and_regalia"),
    ("king", "crown lion @Crowns_and_regalia"),
    ("queen", "crown rose @Crowns_and_regalia"),
    ("crown", "crown @Crowns_and_regalia"),
    ("strength", "lion bear bull oak"),
    ("speed", "horse stag wing"),
    ("freedom", "eagle broken"),
    ("farm", "wheat plough cow sheep"),
    ("farming", "wheat plough sickle"),
    ("agriculture", "wheat plough sickle"),
    ("mining", "pickaxe hammer"),
    ("miner", "pickaxe hammer"),
    ("winter", "snowflake"),
    ("banner", "@Ribbons_and_flags"),
    ("ribbon", "@Ribbons_and_flags"),
    ("scroll", "scroll parchment @Ribbons_and_flags"),
    ("person", "@People"),
    ("people", "@People"),
    ("man", "man @People"),
    ("woman", "woman @People"),
    ("body", "@Heads_and_limbs"),
    ("arm", "arm hand @Heads_and_limbs"),
    ("head", "head @Heads_and_limbs"),
    ("dog", "dog hound talbot"),
    ("cat", "cat lion"),
    ("pony", "horse"),
    ("deer", "stag deer hind"),
    ("cow", "bull cow ox"),
    ("pig", "boar pig"),
    ("bunny", "rabbit hare"),
    ("lily", "fleur lily"),
    ("compass", "compass"),
    ("map", "map globe"),
    ("world", "globe earth"),
    ("circle", "roundel annulet"),
    ("ring", "annulet ring"),
    ("diamond", "lozenge gem"),
    ("square", "billet"),
    ("ball", "roundel ball"),
    ("shape", "@Geometric"),
    ("mullet", "mullet star"),
    ("celestial", "@Stars_and_sky"),
];

/// Words that say nothing about the thing itself.
const FILLER: &[&str] = &["a", "an", "the", "of", "with", "and", "in", "on", "to", "for", "some", "his", "its"];

/// Searchable words of a charge with their weight.
struct Entry {
    info: &'static ChargeInfo,
    name: String,
    words: Vec<(String, u32)>,
}

fn index() -> &'static [Entry] {
    static INDEX: OnceLock<Vec<Entry>> = OnceLock::new();
    INDEX.get_or_init(|| {
        all()
            .iter()
            .map(|c| {
                let name = normal(&c.name);
                let fields = [(name.clone(), 60), (normal(&c.id.replace('_', " ")), 50), (normal(&c.plural), 40), (normal(&c.tags), 30), (normal(&c.group), 15)];
                let mut words: Vec<(String, u32)> = vec![];
                for (text, weight) in &fields {
                    for w in text.split(' ').filter(|w| !w.is_empty() && !FILLER.contains(w)) {
                        if !words.iter().any(|x| x.0 == w) {
                            words.push((w.to_string(), *weight));
                        }
                    }
                }
                Entry { info: c, name, words }
            })
            .collect()
    })
}

/// One thing asked for: any of these words or groups will do.
struct Term {
    /// Word and how much a match counts, in percent.
    words: Vec<(String, u32)>,
    /// Groups, with what belonging to them is worth.
    groups: Vec<(String, u32)>,
}

/// Charges for a query in plain words, best first. Understands synonyms, everyday ideas ("bird",
/// "king of beasts", "medicine") and small typing errors. Every word has to match, but when nothing
/// has them all, charges with most of them are given. An empty query gives everything.
pub fn search(query: &str) -> Vec<&'static ChargeInfo> {
    let q = normal(query);
    let words: Vec<&str> = q.split_whitespace().filter(|w| !FILLER.contains(w)).collect();
    if words.is_empty() {
        return if q.is_empty() { all().iter().collect() } else { vec![] };
    }
    let terms = terms(&q, &words);
    let hits = ranked(&q, &terms);
    if !hits.is_empty() || words.len() < 3 {
        return hits;
    }
    (0..terms.len())
        .map(|skip| {
            let most: Vec<&Term> = terms.iter().enumerate().filter(|(i, _)| *i != skip).map(|(_, t)| t).collect();
            ranked(&q, &most)
        })
        .find(|h| !h.is_empty() && h.len() < 40)
        .unwrap_or_default()
}

fn ranked<T: std::borrow::Borrow<Term>>(q: &str, terms: &[T]) -> Vec<&'static ChargeInfo> {
    let mut hits: Vec<(u32, &'static ChargeInfo)> =
        index().iter().filter_map(|e| score(e, q, terms).map(|s| (s, e.info))).collect();
    // Stable, so equals stay in catalogue order.
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    // Next to real lions, a stallion is no answer to "lion".
    let best = hits.first().map_or(0, |h| h.0);
    hits.retain(|h| h.0 * 5 >= best);
    hits.into_iter().map(|h| h.1).collect()
}

/// Splits a query into terms, taking known phrases as a whole and mending misspelt words.
fn terms(q: &str, words: &[&str]) -> Vec<Term> {
    let plain = words.join(" ");
    for (phrase, instead) in SYNONYMS.iter().filter(|s| s.0.contains(' ')) {
        if q == *phrase || plain == normal(phrase) {
            return vec![with_synonym(None, instead)];
        }
    }
    words
        .iter()
        .map(|w| {
            let known = synonym(w).or_else(|| (!occurs(w)).then(|| synonym(&stem(w))).flatten());
            if let Some(instead) = known {
                return with_synonym(Some(w), instead);
            }
            if occurs(w) {
                return Term { words: vec![(w.to_string(), 100)], groups: vec![] };
            }
            let near = corrections(w);
            match near.iter().find_map(|n| synonym(n)) {
                Some(instead) if near.len() < 4 => with_synonym(near.first().map(String::as_str), instead),
                _ => Term { words: near.into_iter().map(|n| (n, 70)).collect(), groups: vec![] },
            }
        })
        .collect()
}

fn synonym(word: &str) -> Option<&'static str> {
    let s = stem(word);
    SYNONYMS.iter().find(|x| x.0 == word || x.0 == s).map(|x| x.1)
}

fn with_synonym(word: Option<&str>, instead: &str) -> Term {
    let mut t = Term { words: word.map(|w| (w.to_string(), 100)).into_iter().collect(), groups: vec![] };
    for (i, alt) in instead.split(' ').enumerate() {
        match alt.strip_prefix('@') {
            // "bird" means the birds; for "king" the regalia come after the crowns.
            Some(g) => t.groups.push((g.replace('_', " "), if i == 0 { 50 } else { 24 })),
            None if t.words.iter().any(|w| w.0 == alt) => {}
            None => t.words.push((alt.to_string(), 90u32.saturating_sub(i as u32 * 6))),
        }
    }
    t
}

/// "lions" → "lion", "foxes" → "fox", "daisies" → "daisy".
fn stem(w: &str) -> String {
    if w.len() > 4 {
        if let Some(s) = w.strip_suffix("ies") {
            return format!("{s}y");
        }
        for end in ["ches", "shes", "xes", "sses"] {
            if w.ends_with(end) {
                return w[..w.len() - 2].to_string();
            }
        }
    }
    if w.len() > 3 && !w.ends_with("ss") { w.trim_end_matches('s').to_string() } else { w.to_string() }
}

fn occurs(w: &str) -> bool {
    let s = stem(w);
    vocabulary().iter().any(|v| v.starts_with(w) || v.starts_with(&s) || (s.chars().count() > 3 && v.contains(&s)))
}

fn vocabulary() -> &'static HashSet<String> {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| index().iter().flat_map(|e| e.words.iter().map(|w| w.0.clone())).collect())
}

/// Known words within one typing error of `w`, or two for long words.
fn corrections(w: &str) -> Vec<String> {
    let n = w.chars().count();
    let allowed = match n {
        0..=3 => return vec![],
        4..=6 => 1,
        _ => 2,
    };
    let known = vocabulary().iter().map(String::as_str).chain(SYNONYMS.iter().map(|s| s.0).filter(|s| !s.contains(' ')));
    let mut near: Vec<(usize, &str)> = known
        .filter(|v| v.chars().count().abs_diff(n) <= allowed && v.chars().count() > 3)
        .map(|v| (typos(w, v), v))
        .filter(|(d, _)| *d <= allowed)
        .collect();
    near.sort_unstable();
    near.dedup();
    let best = near.first().map_or(0, |n| n.0);
    near.into_iter().take_while(|n| n.0 == best).map(|n| n.1.to_string()).collect()
}

/// Wrong, missing, extra or swapped letters between two words. A different first letter counts
/// double, as people rarely miss that one.
fn typos(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    (0..=a.len()).for_each(|i| rows[i][0] = i);
    (0..=b.len()).for_each(|j| rows[0][j] = j);
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let same = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (rows[i - 1][j] + 1).min(rows[i][j - 1] + 1).min(rows[i - 1][j - 1] + same);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = v;
        }
    }
    rows[a.len()][b.len()] + usize::from(a.first() != b.first())
}

fn normal(s: &str) -> String {
    let folded: String = s
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'á' | 'à' | 'â' | 'ä' => 'a',
            'ó' | 'ô' | 'ö' => 'o',
            'ú' | 'û' | 'ü' => 'u',
            'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ç' => 'c',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn score<T: std::borrow::Borrow<Term>>(e: &Entry, query: &str, terms: &[T]) -> Option<u32> {
    let mut total = 0;
    for t in terms {
        let t = t.borrow();
        let in_words = t.words.iter().map(|(w, percent)| word_score(e, w) * percent / 100).max().unwrap_or(0);
        let in_group = t.groups.iter().find(|g| g.0 == e.info.group).map_or(0, |g| g.1);
        let best = in_words.max(in_group);
        if best == 0 {
            return None;
        }
        total += best;
    }
    if e.name == query {
        total += 100;
    } else if e.name.starts_with(query) {
        total += 40;
    }
    // Shorter names are the more basic charge.
    Some(total * 10 + 10u32.saturating_sub(e.name.split(' ').count() as u32))
}

fn word_score(e: &Entry, w: &str) -> u32 {
    let stem = stem(w);
    let len = stem.chars().count();
    e.words
        .iter()
        .map(|(t, weight)| match t.as_str() {
            t if t == w || t == stem => *weight,
            // "cat" is not a "catapult", so short beginnings count for little.
            t if t.starts_with(&stem) => weight * if len > 3 { 6 } else { 3 } / 10,
            t if len > 3 && t.contains(&stem) => weight * 3 / 10,
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}
