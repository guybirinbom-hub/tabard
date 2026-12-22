//! Finding charges by words.

use super::{all, ChargeInfo};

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

/// Charges matching every word of the query, best first. An empty query gives everything.
pub fn search(query: &str) -> Vec<&'static ChargeInfo> {
    let q = normal(query);
    let words: Vec<&str> = q.split_whitespace().collect();
    if words.is_empty() {
        return all().iter().collect();
    }
    let mut hits: Vec<(u32, &'static ChargeInfo)> =
        all().iter().filter_map(|c| score(c, &q, &words).map(|s| (s, c))).collect();
    // Stable, so equals stay in catalogue order.
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    hits.into_iter().map(|h| h.1).collect()
}

fn normal(s: &str) -> String {
    let folded: String = s
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'é' | 'è' | 'ê' => 'e',
            'á' | 'à' | 'â' => 'a',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn score(c: &ChargeInfo, query: &str, words: &[&str]) -> Option<u32> {
    let name = normal(&c.name);
    let fields = [(name.clone(), 60), (normal(&c.id), 50), (normal(&c.plural), 40), (normal(&c.tags), 30), (normal(&c.group), 15)];
    let mut total = 0;
    for w in words {
        // Allow a plural or a slightly longer form of a word: "lions", "swords".
        let stem = if w.len() > 3 { w.trim_end_matches('s') } else { w };
        let best = fields
            .iter()
            .flat_map(|(text, weight)| {
                text.split(' ').map(move |t| match t {
                    t if t == *w || t == stem => *weight,
                    t if t.starts_with(stem) => weight * 6 / 10,
                    t if stem.len() > 2 && t.contains(stem) => weight * 3 / 10,
                    _ => 0,
                })
            })
            .max()
            .unwrap_or(0);
        if best == 0 {
            return None;
        }
        total += best;
    }
    if name == query {
        total += 100;
    } else if name.starts_with(query) {
        total += 40;
    }
    // Shorter names are the more basic charge.
    Some(total * 10 + 10u32.saturating_sub(name.split(' ').count() as u32))
}
