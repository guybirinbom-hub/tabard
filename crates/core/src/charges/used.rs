//! Which charges a design contains, for the list of credits.

use crate::model::{Document, LayerKind};

/// Ids of all charges to be seen on the field and around it, each once, in order of appearance.
pub fn used(doc: &Document) -> Vec<&str> {
    let mut ids: Vec<&str> = vec![];
    in_coat(&doc.coat, &mut ids);
    let a = &doc.achievement;
    let figures = [
        a.crest.as_ref().map(|c| &c.figure),
        a.supporters.as_ref().and_then(|s| s.dexter.as_ref()),
        a.supporters.as_ref().and_then(|s| s.sinister.as_ref()),
        a.behind.as_ref().map(|b| &b.figure),
    ];
    ids.extend(figures.into_iter().flatten().map(|f| f.charge.as_str()));
    ids.extend(a.collar.as_ref().map(|c| c.badge.as_str()));
    if let Some(h) = &a.hardware {
        ids.push(match h.finial.as_str() {
            "eagle" => "eagle",
            "lion" => "lion_sejant",
            _ => "",
        });
    }
    let mut seen = std::collections::HashSet::new();
    ids.retain(|id| !id.is_empty() && seen.insert(*id));
    ids
}

fn in_coat<'a>(coat: &'a crate::model::Coat, ids: &mut Vec<&'a str>) {
    for p in &coat.parts {
        if let Some(c) = &p.coat {
            in_coat(c, ids);
        }
    }
    for l in coat.layers.iter().filter(|l| l.visible) {
        match &l.kind {
            LayerKind::Charges(g) => ids.push(&g.charge),
            LayerKind::Inset(i) => in_coat(&i.coat, ids),
            _ => {}
        }
    }
}

/// Attribution lines for everything in some designs, with what the user wrote about imported
/// artwork; empty when nobody has to be named.
pub fn credits_of(docs: &[&Document]) -> Vec<String> {
    let mut ids: Vec<&str> = docs.iter().flat_map(|d| used(d)).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut lines = super::credits(ids);
    for d in docs {
        for art in used(d).into_iter().filter_map(|id| d.assets.get(id.strip_prefix("custom:")?)) {
            let line = format!("{}: {}", art.name, art.credit);
            if !art.credit.trim().is_empty() && !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    lines
}

/// Names of charges whose licence does not allow commercial use.
pub fn non_commercial(doc: &Document) -> Vec<&'static str> {
    used(doc).into_iter().filter_map(super::get).filter(|c| !c.commercial).map(|c| c.name.as_str()).collect()
}

/// Names of charges whose licence asks for the same terms on what is made from them.
pub fn share_alike(doc: &Document) -> Vec<&'static str> {
    used(doc).into_iter().filter_map(super::get).filter(|c| c.shares_alike()).map(|c| c.name.as_str()).collect()
}
