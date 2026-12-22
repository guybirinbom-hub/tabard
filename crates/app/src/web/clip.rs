//! Layers as text on the system clipboard, to carry them between designs in different tabs.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tabard_core::{CustomArt, Document, Layer};

#[derive(Serialize, Deserialize)]
struct Clip {
    tabard_layer: Layer,
    /// Imported artwork the layer refers to.
    #[serde(default)]
    assets: BTreeMap<String, CustomArt>,
}

fn reference(key: &str) -> String {
    format!("\"custom:{key}\"")
}

pub fn pack(layer: &Layer, doc: &Document) -> String {
    let text = serde_json::to_string(layer).unwrap_or_default();
    let used = doc.assets.iter().filter(|(k, _)| text.contains(&reference(k)));
    let clip = Clip { tabard_layer: layer.clone(), assets: used.map(|(k, a)| (k.clone(), a.clone())).collect() };
    serde_json::to_string(&clip).unwrap_or_default()
}

/// Reads a layer from the clipboard's text and stores its artwork in `doc`, under a new name where
/// another picture has taken the old one.
pub fn unpack(text: &str, doc: &mut Document) -> Option<Layer> {
    if !text.trim_start().starts_with("{\"tabard_layer\"") {
        return None;
    }
    let clip: Clip = serde_json::from_str(text).ok()?;
    let mut layer = serde_json::to_string(&clip.tabard_layer).ok()?;
    // Longer names first, so that a new name is never mistaken for one still to be replaced.
    for (key, art) in clip.assets.into_iter().rev() {
        let mut free = key.clone();
        for i in 1.. {
            if doc.assets.get(&free).is_none_or(|a| *a == art) {
                break;
            }
            free = format!("{key}_{i}");
        }
        layer = layer.replace(&reference(&key), &reference(&free));
        doc.assets.insert(free, art);
    }
    serde_json::from_str(&layer).ok()
}

/// What to call pasted text that is a drawing or a whole design.
pub fn file_name(text: &str) -> Option<&'static str> {
    let start = text.trim_start();
    if start.starts_with("<svg") || (start.starts_with("<?xml") && start.contains("<svg")) {
        return Some("pasted.svg");
    }
    let is_design = start.starts_with('{') && start.contains("\"coat\"") && Document::from_json(text).is_ok();
    is_design.then_some("pasted.tabard")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn art(name: &str) -> CustomArt {
        CustomArt { name: name.into(), ..Default::default() }
    }

    #[test]
    fn a_layer_travels_with_its_artwork() {
        let mut from = Document::default();
        from.assets.insert("art1".into(), art("ship"));
        from.assets.insert("art2".into(), art("not used"));
        let text = pack(&Layer::charge("custom:art1", "or"), &from);

        let mut to = Document::default();
        to.assets.insert("art1".into(), art("tower"));
        let layer = unpack(&text, &mut to).unwrap();
        assert!(serde_json::to_string(&layer).unwrap().contains("custom:art1_1"));
        assert_eq!(to.assets["art1_1"].name, "ship");
        assert_eq!(to.assets["art1"].name, "tower");
        // Pasting again needs no second copy.
        unpack(&text, &mut to).unwrap();
        assert_eq!(to.assets.len(), 2);
    }

    #[test]
    fn other_text_is_told_apart() {
        assert!(unpack("hello", &mut Document::default()).is_none());
        assert!(unpack("{\"tabard_layer\": 7}", &mut Document::default()).is_none());
        assert_eq!(file_name("  <svg xmlns=''/>"), Some("pasted.svg"));
        assert_eq!(file_name(&Document::default().to_json()), Some("pasted.tabard"));
        assert_eq!(file_name("{\"a\": 1}"), None);
        assert_eq!(file_name("Azure, a bend or"), None);
    }
}
