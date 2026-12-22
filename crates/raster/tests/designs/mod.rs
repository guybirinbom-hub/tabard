//! Designs that between them use every style, frame, shading and texture, for comparing pictures.
#![allow(dead_code)]

use serde_json::{json, Value};
use tabard_core::{import, random, style, templates, Coat, Document, Layer, LayerKind, Rng, TextItem};

pub fn template(id: &str) -> Document {
    let mut d = templates::all().iter().find(|t| t.id == id).map(|t| (t.build)()).unwrap_or_else(|| panic!("no template {id}"));
    d.assign_ids();
    d
}

/// Artwork of the user's own: strokes, holes and a gradient.
pub const OWN_ART: &str = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 80'>\
    <defs><linearGradient id='g'><stop offset='0' stop-color='#a01020'/><stop offset='1' stop-color='#e0c040'/></linearGradient></defs>\
    <path d='M10 70C20 10 60 0 90 40L60 75Z' fill='url(#g)'/><path d='M30 50h30v15h-30z M35 55h10v5h-10z' fill='#205090' fill-rule='evenodd'/>\
    <circle cx='70' cy='30' r='9' fill='none' stroke='#101010' stroke-width='3'/></svg>";

pub fn all() -> Vec<(String, Document)> {
    let mut out: Vec<(String, Document)> = vec![];
    // Flags are many and much alike.
    for t in templates::all().iter().enumerate().filter(|(i, t)| i % 7 == 0 || !["National flags", "Regions", "Signal flags"].contains(&t.group)).map(|t| t.1) {
        out.push((t.id.into(), template(t.id)));
    }
    // Every style on a flag, a shield, a seal and full arms in turn, at every strength.
    const BASES: &[&str] = &["grand_ashcombe", "blank_flag", "arms_england", "blank_seal", "club_harbour", "flag_brazil", "grand_valdoria"];
    for (i, s) in style::ALL.iter().enumerate() {
        for by in [0, 3] {
            let base = BASES[(i + by) % BASES.len()];
            let mut d = template(base);
            d.style.kind = s.id.into();
            d.style.amount = [0.5, 0.2, 0.9][(i + by) % 3];
            d.style.shadow = [0.0, 0.6][(i / 2 + by) % 2];
            out.push((format!("{}_{base}", s.id), d));
        }
    }
    let n = style::FRAMES.len().max(style::SHADINGS.len()).max(style::TEXTURES.len());
    for i in 0..n {
        let mut d = template(["blank_shield", "arms_england", "blank_flag"][i % 3]);
        d.style.frame = style::FRAMES[i % style::FRAMES.len()].id.into();
        d.style.shading = style::SHADINGS[i % style::SHADINGS.len()].id.into();
        d.style.texture = style::TEXTURES[i % style::TEXTURES.len()].id.into();
        out.push((format!("dressed_{i}"), d));
    }
    for seed in 0..40 {
        out.push((format!("random_{seed}"), random::generate(&random::Recipe::default(), seed)));
    }
    out.push(("own".into(), own()));
    out
}

/// Things templates seldom use: imported artwork, turned insets, faint and shadowed layers.
pub fn own() -> Document {
    let mut d = Document::new("Own", "heater", Coat::plain("azure"));
    d.assets.insert("mark".into(), import::svg("mark", OWN_ART).unwrap());
    let mut inset = Layer::inset("heater", Coat::plain("or").with(Layer::charge("custom:mark", "gules")));
    if let LayerKind::Inset(i) = &mut inset.kind {
        i.transform.rotate = 17.0;
        i.transform.size = 0.4;
        i.transform.x = 0.3;
    }
    let mut mark = Layer::charge("custom:mark", "or");
    if let LayerKind::Charges(g) = &mut mark.kind {
        g.proper = true;
        g.transform.size = 0.5;
        g.transform.x = 0.66;
        g.transform.rotate = -20.0;
    }
    mark.shadow = 0.7;
    let mut lion = Layer::charge("lion_rampant", "argent");
    lion.opacity = 0.45;
    let text = Layer::new(LayerKind::Text(TextItem { text: "OWN ARMS".into(), ..Default::default() }));
    d.coat.layers = vec![lion, inset, mark, text];
    d.style.shadow = 0.5;
    d.assign_ids();
    d
}

/// Changes something somewhere in a design. Works on the stored form, so that everything that can
/// be stored is changed at some time, also what does not exist yet. `others` lend their words,
/// colours and whole parts.
pub fn edit(d: &mut Document, others: &[Document], rng: &mut Rng) {
    for _ in 0..50 {
        let mut stored = serde_json::to_value(&*d).unwrap();
        let other = serde_json::to_value(&others[rng.below(others.len())]).unwrap();
        let mut places = vec![];
        // Half of all changes are to the coat, and lists of points are not worth more than a word.
        find(if rng.chance(0.5) { "/coat" } else { "" }, &stored, &mut places);
        let at = places.swap_remove(rng.below(places.len()));
        let Some(value) = stored.pointer_mut(&at) else { continue };
        match value {
            Value::Bool(b) => *b = !*b,
            Value::Number(n) if n.is_f64() => *value = json!(n.as_f64().unwrap() * rng.range(0.7, 1.3) + rng.range(-0.05, 0.05)),
            Value::Number(n) => *value = json!((n.as_i64().unwrap() + rng.below(5) as i64 - 2).max(0)),
            Value::Array(list) if !list.is_empty() && rng.chance(0.7) => {
                let (i, j) = (rng.below(list.len()), rng.below(list.len()));
                match rng.below(3) {
                    0 => list.swap(i, j),
                    1 => drop(list.remove(i)),
                    _ => list.push(list[i].clone()),
                }
            }
            _ => {
                // The same thing in another design, or anything of the same name there.
                let name = at.rsplit('/').next().unwrap();
                let mut same = vec![];
                find("", &other, &mut same);
                same.retain(|p| p.rsplit('/').next() == Some(name));
                let from = if other.pointer(&at).is_some() { at.clone() } else if same.is_empty() { continue } else { same.swap_remove(rng.below(same.len())) };
                *value = other.pointer(&from).unwrap().clone();
            }
        }
        if let Ok(changed) = serde_json::from_value::<Document>(stored) {
            if serde_json::to_value(&changed).unwrap() != serde_json::to_value(&*d).unwrap() {
                *d = changed;
                return;
            }
        }
    }
}

/// Where everything is in a stored design.
fn find(at: &str, whole: &Value, out: &mut Vec<String>) {
    let Some(v) = whole.pointer(at) else { return };
    out.push(at.into());
    match v {
        Value::Object(m) => m.keys().filter(|k| !matches!(k.as_str(), "assets" | "notes" | "version")).for_each(|k| find(&format!("{at}/{k}"), whole, out)),
        Value::Array(l) if !l.iter().all(Value::is_array) => (0..l.len()).for_each(|i| find(&format!("{at}/{i}"), whole, out)),
        _ => {}
    }
}
