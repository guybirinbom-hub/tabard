//! Repairs that take one click.

use crate::color::Ink;
use crate::model::*;

/// A repair with the words for its button.
#[derive(Clone, Debug, PartialEq)]
pub struct Fix {
    pub label: String,
    pub change: Change,
}

impl Fix {
    pub fn new(label: &str, change: Change) -> Fix {
        Fix { label: label.into(), change }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Ink { layer: u64, ink: Ink },
    Edge { layer: u64, ink: Ink, width: f64 },
    PartInk { coat: Vec<CoatStep>, part: usize, ink: Ink },
    Place { layer: u64, x: f64, y: f64, size: f64 },
    Scale { layer: u64, by: f64 },
    /// Size of each copy in an arrangement.
    Item { layer: u64, by: f64 },
    Count { layer: u64, count: u32 },
    Turn { layer: u64 },
    Turned { layer: u64, degrees: f64 },
    Font { layer: u64, font: String },
    /// Takes characters out of a text.
    Without { layer: u64, chars: Vec<char> },
    Show { layer: u64 },
    ToFront { layer: u64 },
    Delete { layer: u64 },
    ScrollWithout { motto: bool, chars: Vec<char> },
    NoScroll { motto: bool },
}

/// Carries out a repair. False when the design has changed so that it no longer applies.
pub fn apply(doc: &mut Document, fix: &Fix) -> bool {
    change(doc, &fix.change).is_some()
}

fn change(doc: &mut Document, c: &Change) -> Option<()> {
    match c {
        Change::Ink { layer, ink } => paint(doc.find_layer_mut(*layer)?, *ink),
        Change::Edge { layer, ink, width } => edge(doc.find_layer_mut(*layer)?, Stroke { ink: *ink, width: *width }),
        Change::PartInk { coat, part, ink } => doc.coat_at_mut(coat)?.parts.get_mut(*part)?.fill = (*ink).into(),
        Change::Place { layer, x, y, size } => {
            let t = doc.find_layer_mut(*layer)?.transform_mut()?;
            (t.x, t.y, t.size) = (*x, *y, *size);
        }
        Change::Scale { layer, by } => doc.find_layer_mut(*layer)?.transform_mut()?.size *= by,
        Change::Item { layer, by } => group(doc, *layer)?.arrangement.item *= by,
        Change::Count { layer, count } => {
            let a = &mut group(doc, *layer)?.arrangement;
            a.count = *count;
            a.rows.clear();
        }
        Change::Turn { layer } => {
            let t = doc.find_layer_mut(*layer)?.transform_mut()?;
            t.flip_x = !t.flip_x;
        }
        Change::Turned { layer, degrees } => doc.find_layer_mut(*layer)?.transform_mut()?.rotate = *degrees,
        Change::Font { layer, font } => match &mut doc.find_layer_mut(*layer)?.kind {
            LayerKind::Text(t) => t.font = font.clone(),
            _ => return None,
        },
        Change::Without { layer, chars } => match &mut doc.find_layer_mut(*layer)?.kind {
            LayerKind::Text(t) => t.text = without(&t.text, chars),
            _ => return None,
        },
        Change::Show { layer } => {
            let l = doc.find_layer_mut(*layer)?;
            l.visible = true;
            l.opacity = if l.opacity < 0.04 { 1.0 } else { l.opacity };
        }
        Change::ToFront { layer } => {
            let l = take(doc, *layer)?;
            l.0.layers.push(l.1);
        }
        Change::Delete { layer } => {
            take(doc, *layer)?;
        }
        Change::ScrollWithout { motto, chars } => {
            let m = scroll(doc, *motto).as_mut()?;
            m.text = without(&m.text, chars);
        }
        Change::NoScroll { motto } => *scroll(doc, *motto) = None,
    }
    Some(())
}

/// A text without some characters, and without the gap they would leave.
pub fn without(text: &str, chars: &[char]) -> String {
    let line = |l: &str| l.split(' ').map(|w| w.replace(chars, "")).collect::<Vec<_>>();
    let kept = |l: &str| l.split(' ').zip(line(l)).filter(|(old, new)| old.is_empty() || !new.is_empty()).map(|p| p.1).collect::<Vec<_>>().join(" ");
    text.split('\n').map(kept).collect::<Vec<_>>().join("\n")
}

fn scroll(doc: &mut Document, motto: bool) -> &mut Option<Motto> {
    if motto { &mut doc.achievement.motto } else { &mut doc.achievement.slogan }
}

fn group(doc: &mut Document, layer: u64) -> Option<&mut ChargeGroup> {
    match &mut doc.find_layer_mut(layer)?.kind {
        LayerKind::Charges(g) => Some(g),
        _ => None,
    }
}

/// Removes a layer, giving it and the coat it was in.
fn take(doc: &mut Document, id: u64) -> Option<(&mut Coat, Layer)> {
    let (path, _) = doc.find_layer(id)?;
    let coat = doc.coat_at_mut(&path)?;
    let i = coat.layers.iter().position(|l| l.id == id)?;
    let l = coat.layers.remove(i);
    Some((coat, l))
}

fn paint(l: &mut Layer, ink: Ink) {
    match &mut l.kind {
        LayerKind::Ordinary(o) => o.fill = ink.into(),
        LayerKind::Charges(g) => g.fill = ink.into(),
        LayerKind::Text(t) => t.ink = ink,
        LayerKind::Drawing(d) if d.fill.is_none() => d.stroke.ink = ink,
        LayerKind::Drawing(d) => d.fill = Some(ink.into()),
        LayerKind::Inset(_) => {}
    }
}

fn edge(l: &mut Layer, s: Stroke) {
    match &mut l.kind {
        LayerKind::Ordinary(o) => o.edge = s,
        LayerKind::Charges(g) => g.outline = s,
        LayerKind::Text(t) => t.outline = s,
        LayerKind::Inset(i) => i.edge = s,
        LayerKind::Drawing(d) => d.stroke = s,
    }
}
