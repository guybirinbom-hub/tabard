//! Variations on a design that keep what makes it recognisable.

use super::fit::{fraction, half, settle, Room};
use super::maker::{aspect, companions};
use super::themes;
use crate::color::{Ink, Rgb, Tincture, TinctureClass};
use crate::geom::Geom;
use crate::lint::{self, Severity};
use crate::model::*;
use crate::util::{Info, Rng};
use crate::{charges, divisions, externals, ordinaries, shapes, style};

/// Tries before a variation with more faults than the original is given up.
const TRIES: u64 = 10;

/// With more layers than this, looking for room again and again would take too long: only the
/// colours change, and are checked less.
const MANY: usize = 100;

fn layers(doc: &Document) -> usize {
    let mut n = 0;
    doc.coat.visit(&mut |c| n += c.layers.len());
    n
}

/// A relative of a design. `amount` runs from 0, one small change, to 1, a bold reworking.
pub fn vary(doc: &Document, seed: u64, amount: f64) -> Document {
    let amount = if amount.is_finite() { amount.clamp(0.0, 1.0) } else { 0.4 };
    let base = warnings(doc);
    for attempt in 0..if layers(doc) > MANY { 0 } else { TRIES } {
        let mut out = doc.clone();
        out.assign_ids();
        let mut rng = Rng::new(seed ^ (attempt << 40) ^ 0x7661_7279);
        let changed = rework(&mut out, &mut rng, amount);
        if changed && differs(doc, &out) && warnings(&out) <= base {
            return out;
        }
    }
    recolour(doc, seed)
}

/// The same design in other colours: light stays light, dark stays dark.
pub fn recolour(doc: &Document, seed: u64) -> Document {
    let base = warnings(doc);
    let mut best: Option<(usize, Document)> = None;
    for attempt in 0..if layers(doc) > MANY { 3 } else { 3 * TRIES } {
        let mut out = doc.clone();
        let mut rng = Rng::new(seed ^ (attempt << 40) ^ 0x6875_6573);
        if !exchange(&mut out, &mut rng) || !differs(doc, &out) {
            continue;
        }
        let faults = warnings(&out);
        if faults <= base {
            return out;
        }
        if best.as_ref().is_none_or(|b| faults < b.0) {
            best = Some((faults, out));
        }
    }
    best.map_or_else(|| doc.clone(), |b| b.1)
}

fn differs(a: &Document, b: &Document) -> bool {
    a.coat != b.coat || a.shape != b.shape || a.style != b.style || a.achievement != b.achievement
}

fn warnings(doc: &Document) -> usize {
    lint::check(doc).iter().filter(|f| f.severity == Severity::Warning).count()
}

// ---- Colours ----

/// Every ink that belongs to the arms, on the field and around it. Furs, natural colours, metalwork
/// and paper keep theirs.
fn each_ink(doc: &mut Document, f: &mut dyn FnMut(&mut Ink)) {
    doc.coat.visit_mut(&mut |c| {
        c.parts.iter_mut().filter(|p| p.coat.is_none()).for_each(|p| fill_inks(&mut p.fill, f));
        for l in &mut c.layers {
            match &mut l.kind {
                LayerKind::Ordinary(o) => {
                    fill_inks(&mut o.fill, f);
                    f(&mut o.edge.ink);
                }
                LayerKind::Charges(g) => {
                    fill_inks(&mut g.fill, f);
                    f(&mut g.outline.ink);
                }
                LayerKind::Text(t) => {
                    f(&mut t.ink);
                    f(&mut t.outline.ink);
                }
                LayerKind::Inset(i) => f(&mut i.edge.ink),
                LayerKind::Drawing(d) => {
                    d.fill.iter_mut().for_each(|x| fill_inks(x, f));
                    f(&mut d.stroke.ink);
                }
            }
        }
    });
    let a = &mut doc.achievement;
    if let Some(h) = &mut a.helm {
        f(&mut h.torse_inks.0);
        f(&mut h.torse_inks.1);
    }
    if let Some(m) = &mut a.mantling {
        fill_inks(&mut m.outer, f);
        fill_inks(&mut m.lining, f);
    }
    if let Some(c) = &mut a.crest {
        fill_inks(&mut c.figure.fill, f);
        c.between_fill.iter_mut().for_each(|x| fill_inks(x, f));
    }
    if let Some(s) = &mut a.supporters {
        s.dexter.iter_mut().chain(&mut s.sinister).for_each(|x| fill_inks(&mut x.fill, f));
    }
    if let Some(p) = &mut a.pavilion {
        fill_inks(&mut p.outer, f);
    }
    a.motto.iter_mut().chain(&mut a.slogan).for_each(|m| f(&mut m.back));
}

fn fill_inks(fill: &mut Fill, f: &mut dyn FnMut(&mut Ink)) {
    if matches!(fill, Fill::Pattern { kind, .. } if is_fur(kind)) {
        return;
    }
    fill.inks_mut().into_iter().for_each(f);
}

fn is_fur(kind: &str) -> bool {
    kind.starts_with("ermin") || kind.starts_with("counter_ermine") || kind == "pean" || kind.contains("vair") || kind.contains("potent")
}

/// Swaps the colours of the design for others of their kind, one for one.
fn exchange(doc: &mut Document, rng: &mut Rng) -> bool {
    let mut used: Vec<Ink> = vec![];
    // The colours that show on the field; ink of unused edges does not count.
    doc.coat.visit(&mut |c| {
        let layers = c.layers.iter().flat_map(shown_inks);
        used.extend(c.parts.iter().filter(|p| p.coat.is_none()).flat_map(|p| p.fill.inks()).chain(layers));
    });
    let mut seen = vec![];
    used.retain(|i| !seen.contains(i) && { seen.push(*i); true });
    let turn = rng.range(50.0, 310.0);
    let mut map: Vec<(Ink, Ink)> = vec![];
    for ink in &used {
        let new = match ink {
            Ink::Custom(c) => Ink::Custom(turned(*c, turn)),
            Ink::T(t) => {
                let taken: Vec<Ink> = map.iter().map(|m| m.1).collect();
                let v: Vec<(f64, Ink)> = kin(*t, rng).into_iter().filter(|w| !taken.contains(&w.1)).collect();
                if v.is_empty() { return false } else { *rng.weighted(&v) }
            }
        };
        map.push((*ink, new));
    }
    if map.iter().all(|(a, b)| a == b) {
        return false;
    }
    each_ink(doc, &mut |i| {
        if let Some(m) = map.iter().find(|m| m.0 == *i) {
            *i = m.1;
        }
    });
    true
}

fn shown_inks(l: &Layer) -> Vec<Ink> {
    match &l.kind {
        LayerKind::Ordinary(o) if !o.counterchanged => o.fill.inks(),
        LayerKind::Charges(g) if !g.counterchanged && !g.proper => g.fill.inks(),
        LayerKind::Text(t) => vec![t.ink],
        LayerKind::Drawing(d) => d.fill.iter().flat_map(|f| f.inks()).chain([d.stroke.ink]).collect(),
        _ => vec![],
    }
}

/// Tinctures that may stand in for one, itself being the least likely.
fn kin(t: Tincture, rng: &mut Rng) -> Vec<(f64, Ink)> {
    use Tincture::*;
    let list: &[(f64, Tincture)] = match t.class() {
        TinctureClass::Metal => &[(3.0, Or), (3.0, Argent)],
        TinctureClass::Rare if matches!(t, Celeste | Buff | Orange | Rose | Carnation | Copper | Cendree) => &[(2.0, Celeste), (2.0, Buff), (2.0, Orange), (1.0, Rose), (1.0, Or), (1.0, Argent)],
        _ => &[(4.0, Gules), (4.0, Azure), (3.0, Vert), (3.0, Sable), (2.0, Purpure), (1.0, Navy), (0.7, Murrey), (0.5, Teal)],
    };
    let keep = if rng.chance(0.3) { 1.0 } else { 0.15 };
    list.iter().map(|(w, x)| (if *x == t { w * keep } else { *w }, Ink::T(*x))).collect()
}

/// Turns the hue, keeping lightness and strength.
fn turned(c: Rgb, degrees: f64) -> Rgb {
    let [r, g, b] = [c.0, c.1, c.2].map(|v| v as f64 / 255.0);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    let h = if d < 1e-6 {
        return c;
    } else if hi == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if hi == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    let h = (h + degrees / 60.0).rem_euclid(6.0);
    let x = d * (1.0 - (h % 2.0 - 1.0).abs());
    let v = match h as u32 {
        0 => [d, x, 0.0],
        1 => [x, d, 0.0],
        2 => [0.0, d, x],
        3 => [0.0, x, d],
        4 => [x, 0.0, d],
        _ => [d, 0.0, x],
    };
    let [r, g, b] = v.map(|v| ((v + lo) * 255.0).round().clamp(0.0, 255.0) as u8);
    Rgb(r, g, b)
}

// ---- Shapes ----

struct Op {
    weight: f64,
    /// Smallest amount of change at which it is allowed.
    from: f64,
    /// Leaves places alone, so it is fine for seals with lettering round a middle.
    gentle: bool,
    run: fn(&mut Document, &mut Rng) -> bool,
}

const fn op(weight: f64, from: f64, gentle: bool, run: fn(&mut Document, &mut Rng) -> bool) -> Op {
    Op { weight, from, gentle, run }
}

const OPS: &[Op] = &[
    op(3.0, 0.0, true, exchange),
    op(4.0, 0.0, true, principal),
    op(2.5, 0.0, true, companion),
    op(2.0, 0.0, false, partition),
    op(2.0, 0.0, false, line),
    op(2.0, 0.0, false, number),
    op(2.5, 0.0, false, ordinary),
    op(1.5, 0.1, false, border),
    op(1.0, 0.2, false, top),
    op(1.0, 0.2, true, dressing),
    op(1.5, 0.55, false, outline),
    op(1.0, 0.45, true, manner),
];

fn rework(doc: &mut Document, rng: &mut Rng, amount: f64) -> bool {
    let mut lettered = false;
    doc.coat.visit(&mut |c| lettered |= c.layers.iter().any(|l| matches!(l.kind, LayerKind::Text(_))));
    let mut pool: Vec<(f64, &Op)> = OPS.iter().filter(|o| o.from <= amount && (o.gentle || !lettered)).map(|o| (o.weight, o)).collect();
    let wanted = 1 + (amount * 3.0).round() as usize;
    let mut done = 0;
    while done < wanted && !pool.is_empty() {
        let i = *rng.weighted(&pool.iter().enumerate().map(|(i, o)| (o.0, i)).collect::<Vec<_>>());
        let (_, op) = pool.swap_remove(i);
        done += (op.run)(doc, rng) as usize;
    }
    done > 0
}

/// Something else from the same group of a registry.
fn sibling(rng: &mut Rng, list: &'static [Info], id: &str, ok: impl Fn(&str) -> bool) -> Option<&'static str> {
    let group = list.iter().find(|i| i.id == id)?.group;
    let v: Vec<&str> = list.iter().filter(|i| i.group == group && i.id != id && ok(i.id)).map(|i| i.id).collect();
    (!v.is_empty()).then(|| *rng.pick(&v))
}

/// Charges in the order of their importance: the largest first.
fn by_size(doc: &Document) -> Vec<String> {
    let mut v: Vec<(f64, String)> = vec![];
    doc.coat.visit(&mut |c| {
        for l in &c.layers {
            if let LayerKind::Charges(g) = &l.kind {
                let size = if g.arrangement.kind == "single" { g.transform.size } else { 0.3 * g.transform.size };
                match v.iter_mut().find(|x| x.1 == g.charge) {
                    Some(x) => x.0 = x.0.max(size),
                    None => v.push((size, g.charge.clone())),
                }
            }
        }
    });
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.into_iter().map(|x| x.1).filter(|c| charges::get(c).is_some()).collect()
}

/// Another charge of the same family and build.
fn relative(rng: &mut Rng, id: &str) -> Option<String> {
    let c = charges::get(id)?;
    let own = aspect(id);
    let near = |k: f64| -> Vec<&str> {
        charges::all().iter().filter(|o| o.group == c.group && o.id != c.id).filter(|o| (aspect(&o.id) / own).ln().abs() < k).map(|o| o.id.as_str()).collect()
    };
    // Prefer the closest kin: another posture of the same beast, another kind of the same cross.
    let word = |s: &str| s.split('_').next().unwrap_or(s).to_string();
    let close: Vec<&str> = near(0.5).into_iter().filter(|o| word(o) == word(id) || charges::get(o).is_some_and(|o| o.tags.split([' ', ',']).any(|t| t.len() > 3 && c.tags.contains(t)))).collect();
    let v = if close.len() > 2 && rng.chance(0.5) { close } else { near(0.45) };
    (!v.is_empty()).then(|| rng.pick(&v).to_string())
}

fn replace_charge(doc: &mut Document, old: &str, new: &str) {
    let k = {
        let (a, b) = (half(aspect(old), 1.0), half(aspect(new), 1.0));
        (a.x / b.x).min(a.y / b.y).clamp(0.5, 1.5)
    };
    doc.coat.visit_mut(&mut |c| {
        for l in &mut c.layers {
            let named = l.name.is_empty();
            if let LayerKind::Charges(g) = &mut l.kind {
                if g.charge == old {
                    g.charge = new.into();
                    g.params = ChargeParams::default();
                    if g.arrangement.kind == "single" { g.transform.size *= k } else { g.arrangement.item *= k.min(1.0) }
                    if !named {
                        l.name.clear();
                    }
                }
            }
        }
    });
    let a = &mut doc.achievement;
    if let Some(c) = &mut a.crest {
        if c.figure.charge == old {
            c.figure.charge = new.into();
        }
    }
    if let Some(s) = &mut a.supporters {
        for f in s.dexter.iter_mut().chain(&mut s.sinister).filter(|f| f.charge == old) {
            if externals::supporter_ids().contains(&new) {
                f.charge = new.into();
            }
        }
    }
}

fn principal(doc: &mut Document, rng: &mut Rng) -> bool {
    let Some(old) = by_size(doc).into_iter().next() else { return false };
    let Some(new) = relative(rng, &old) else { return false };
    replace_charge(doc, &old, &new);
    true
}

fn companion(doc: &mut Document, rng: &mut Rng) -> bool {
    let all = by_size(doc);
    let (Some(main), Some(old)) = (all.first(), all.get(1)) else { return false };
    let v: Vec<_> = themes::words(companions(main)).into_iter().filter(|w| w.1 != old && w.1 != main).collect();
    if v.is_empty() {
        return false;
    }
    replace_charge(doc, old, rng.weighted(&v));
    true
}

fn partition(doc: &mut Document, rng: &mut Rng) -> bool {
    let now = divisions::uses(&doc.coat.division.kind);
    // Charges that sit in one part of the field would lose their place.
    let central = doc.coat.layers.iter().filter_map(|l| l.transform()).all(|t| (t.x - 0.5).abs() < 0.05 && (t.y - 0.5).abs() < 0.12);
    if doc.coat.division.kind == "plain" || !central || doc.coat.parts.iter().any(|p| p.coat.is_some()) {
        return false;
    }
    let same = |k: &str| !["plain", "per_pile", "rings", "frames", "lozenges", "sunrise", "corner_rays"].contains(&k) && {
        let u = divisions::uses(k);
        u.fills == now.fills && u.count == now.count && u.regions.is_some() == now.regions.is_some()
    };
    let Some(new) = sibling(rng, divisions::ALL, &doc.coat.division.kind.clone(), same) else { return false };
    let d = &mut doc.coat.division;
    d.kind = new.into();
    d.weights.clear();
    d.offset = 0.0;
    if !divisions::uses(new).line {
        d.line = Line::default();
    }
    true
}

const LINES: &str = "plain*3 wavy*3 engrailed*3 invected*2 indented*2 embattled*3 raguly dancetty nebuly dovetailed potenty";

/// Ordinaries that are commonly drawn with ornamental edges.
const LINED: &[&str] = &["fess", "pale", "bend", "bend_sinister", "chevron", "cross", "saltire", "chief", "base", "pall", "bordure", "orle", "pile", "hoist_band"];

fn line(doc: &mut Document, rng: &mut Rng) -> bool {
    let v = themes::words(LINES);
    let new = *rng.weighted(&v);
    let d = &mut doc.coat.division;
    let mut hosts: Vec<&mut Line> = vec![];
    if d.kind != "plain" && divisions::uses(&d.kind).line && !divisions::uses(&d.kind).count {
        hosts.push(&mut d.line);
    }
    for l in &mut doc.coat.layers {
        if let LayerKind::Ordinary(o) = &mut l.kind {
            if LINED.contains(&o.kind.as_str()) && o.count < 2 {
                hosts.push(&mut o.line);
            }
        }
    }
    if hosts.is_empty() {
        return false;
    }
    let i = rng.below(hosts.len());
    if hosts[i].kind == new {
        return false;
    }
    *hosts[i] = new.into();
    refit(doc);
    true
}

/// Another number or order of a group of charges, or three instead of one.
fn number(doc: &mut Document, rng: &mut Rng) -> bool {
    let geom = shapes::geom(&doc.shape);
    let groups: Vec<usize> = doc.coat.layers.iter().enumerate().filter(|(_, l)| matches!(&l.kind, LayerKind::Charges(g) if g.transform.rotate == 0.0)).map(|x| x.0).collect();
    if groups.is_empty() || doc.coat.parts.iter().any(|p| p.coat.is_some()) {
        return false;
    }
    let i = *rng.pick(&groups);
    let alone = groups.len() == 1;
    let room = home(&doc.coat, &geom, i);
    let LayerKind::Charges(g) = &mut doc.coat.layers[i].kind else { return false };
    let a = aspect(&g.charge);
    let options: &[(&str, u32)] = match g.arrangement.kind.as_str() {
        "single" if !alone || a > 1.4 => return false,
        "single" => &[("rows", 3), ("in_fess", 2), ("in_pale", 2), ("rows", 6)],
        "circle" => &[("circle", 5), ("circle", 7), ("circle", 8), ("circle", 12)],
        "in_fess" | "in_bend" | "in_pale" => {
            g.arrangement.count = match g.arrangement.count { 3 => 2, 2 => 3, n => n.saturating_add(1) };
            let c = fraction(&geom, room.center);
            (g.transform.x, g.transform.y, g.transform.size) = (c.0, c.1, 0.7);
            return settle(g, &geom, &room, a) > 0.05;
        }
        "rows" => &[("rows", 6), ("in_pale", 3), ("in_fess", 3), ("single", 1), ("in_bend", 3)],
        _ => return false,
    };
    let (kind, n) = *rng.pick(options);
    if kind == g.arrangement.kind && n == g.arrangement.count {
        return false;
    }
    if kind == "single" {
        let (x, y, size) = room.best(&geom, half(a, 1.0), false);
        g.arrangement = Arrangement::default();
        (g.transform.x, g.transform.y, g.transform.size) = (x, y, size.min(0.9));
        return size > 0.15;
    }
    let c = fraction(&geom, geom.center);
    g.arrangement = Arrangement { rows: match (kind, n) { ("rows", 3) => vec![2, 1], ("rows", 6) => vec![3, 2, 1], _ => vec![] }, ..Arrangement::of(kind, n) };
    (g.transform.x, g.transform.y, g.transform.size) = (c.0, c.1, 0.7);
    settle(g, &geom, &room, a) > 0.06
}

/// Whether two ordinaries can take each other's place.
const FAMILIES: &[&[&str]] = &[
    &["fess", "bend", "chevron", "pale", "bend_sinister"],
    &["cross", "saltire", "pall", "cross_formy"],
    &["chief", "base", "chief_enarched"],
    &["bordure", "orle", "tressure"],
    &["nordic_cross", "st_george_cross", "saltire"],
    &["hoist_triangle", "hoist_band"],
    &["bar", "bendlet", "pallet", "chevronel"],
    &["mount", "hills", "trimount", "water"],
];

fn ordinary(doc: &mut Document, rng: &mut Rng) -> bool {
    let list: Vec<(usize, &[&str])> = doc.coat.layers.iter().enumerate().filter_map(|(i, l)| match &l.kind {
        LayerKind::Ordinary(o) => FAMILIES.iter().find(|f| f.contains(&o.kind.as_str())).map(|f| (i, *f)),
        _ => None,
    }).collect();
    if list.is_empty() {
        return false;
    }
    let (i, family) = *rng.pick(&list);
    let geom = shapes::geom(&doc.shape);
    let homes: Vec<Option<bool>> = (0..doc.coat.layers.len()).map(|k| lies_on(&doc.coat, &geom, i, k)).collect();
    // Rows of charges on a bend do not fit on a pale; single ones do.
    let loaded = homes.iter().zip(&doc.coat.layers).any(|(h, l)| *h == Some(true) && matches!(&l.kind, LayerKind::Charges(g) if g.arrangement.kind != "single"));
    let LayerKind::Ordinary(o) = &mut doc.coat.layers[i].kind else { return false };
    let v: Vec<&&str> = family.iter().filter(|k| **k != o.kind).collect();
    if loaded || v.is_empty() {
        return false;
    }
    o.kind = rng.pick(&v).to_string();
    o.offset = (0.0, 0.0);
    if !ordinaries::supports(&o.kind).line {
        o.line = Line::default();
    }
    refit(doc);
    true
}

/// Whether layer `k` is a charge lying on the ordinary `i`; `None` if it is no charge.
fn lies_on(coat: &Coat, geom: &Geom, i: usize, k: usize) -> Option<bool> {
    let LayerKind::Charges(g) = &coat.layers[k].kind else { return None };
    let LayerKind::Ordinary(o) = &coat.layers[i].kind else { return Some(false) };
    if k < i {
        return Some(false);
    }
    let path = ordinaries::outline(o, geom);
    let places = crate::arrange::places(&g.arrangement, &g.transform, geom, aspect(&g.charge));
    Some(places.iter().take(3).all(|p| kurbo::Shape::winding(&path, p.center) != 0))
}

/// The room a charge has: the ordinary it lies on, or what all ordinaries leave.
fn home(coat: &Coat, geom: &Geom, k: usize) -> Room {
    match (0..k).rev().find(|i| lies_on(coat, geom, *i, k) == Some(true)) {
        Some(i) => Room::on(geom, &coat.layers[i]),
        None => Room::free(geom, coat),
    }
}

/// Puts charges right after the ordinaries or the outline have changed. Those that still fit stay.
fn refit(doc: &mut Document) {
    let geom = shapes::geom(&doc.shape);
    for k in 0..doc.coat.layers.len() {
        if !matches!(doc.coat.layers[k].kind, LayerKind::Charges(_)) {
            continue;
        }
        let room = home(&doc.coat, &geom, k);
        let LayerKind::Charges(g) = &mut doc.coat.layers[k].kind else { continue };
        let a = aspect(&g.charge);
        if g.transform.rotate != 0.0 {
            continue;
        }
        if g.arrangement.kind != "single" {
            let old = g.clone();
            g.transform.size = 0.7;
            if settle(g, &geom, &room, a) < 0.05 {
                *g = old;
            }
            continue;
        }
        let h = half(a, g.transform.stretch.clamp(0.1, 10.0));
        let here = room.fits(geom.at(g.transform.x, g.transform.y), h) / geom.unit;
        if here >= g.transform.size * 0.92 {
            continue;
        }
        let (x, y, size) = room.best(&geom, h, false);
        if size > 0.05 {
            (g.transform.x, g.transform.y) = (x, y);
            g.transform.size = size.min(g.transform.size * 1.15);
        }
    }
}

/// The ink that a border or chief should have: that of the main figure.
fn figure_ink(doc: &Document) -> Option<Ink> {
    let under: Vec<Ink> = doc.coat.parts.iter().flat_map(|p| p.fill.inks()).collect();
    doc.coat.layers.iter().flat_map(shown_inks).find(|i| under.iter().all(|u| lint::clash(&doc.palette, *i, *u).is_none()))
}

const BORDERS: &[&str] = &["bordure", "orle", "tressure", "tressure_flory"];

fn has(doc: &Document, kinds: &[&str]) -> Option<usize> {
    doc.coat.layers.iter().position(|l| matches!(&l.kind, LayerKind::Ordinary(o) if kinds.contains(&o.kind.as_str())))
}

fn border(doc: &mut Document, rng: &mut Rng) -> bool {
    if let Some(i) = has(doc, BORDERS) {
        let geom = shapes::geom(&doc.shape);
        if (0..doc.coat.layers.len()).any(|k| lies_on(&doc.coat, &geom, i, k) == Some(true)) {
            return false;
        }
        doc.coat.layers.remove(i);
        return true;
    }
    let Some(ink) = figure_ink(doc) else { return false };
    if doc.coat.layers.iter().any(|l| matches!(&l.kind, LayerKind::Ordinary(_))) {
        return false;
    }
    let l = Layer::ordinary(rng.pick(&["bordure", "bordure", "orle"]), ink);
    doc.coat.layers.insert(0, l);
    refit(doc);
    true
}

fn top(doc: &mut Document, _: &mut Rng) -> bool {
    let shield = crate::util::find(shapes::ALL, &doc.shape.kind).is_some_and(|i| i.group == "Shields");
    if !shield || doc.coat.layers.iter().any(|l| !matches!(l.kind, LayerKind::Charges(_))) {
        return false;
    }
    let Some(ink) = figure_ink(doc) else { return false };
    doc.coat.layers.insert(0, Layer::ordinary("chief", ink).ord(|o| o.size = 0.85));
    refit(doc);
    true
}

/// Other supporters, helm cloth or crown of the same kind.
fn dressing(doc: &mut Document, rng: &mut Rng) -> bool {
    let a = &mut doc.achievement;
    let mut done = false;
    if let Some(s) = &mut a.supporters {
        for f in s.dexter.iter_mut().chain(&mut s.sinister) {
            let group = charges::get(&f.charge).map(|c| c.group.as_str());
            let v: Vec<&str> = externals::supporter_ids().into_iter().filter(|i| charges::get(i).map(|c| c.group.as_str()) == group && *i != f.charge).collect();
            if !v.is_empty() {
                f.charge = rng.pick(&v).to_string();
                done = true;
            }
        }
    }
    if let Some(m) = &mut a.mantling {
        if let Some(k) = sibling(rng, externals::MANTLINGS, &m.kind.clone(), |_| true) {
            m.kind = k.into();
            done = true;
        }
    }
    if let Some(w) = &mut a.wreath {
        if let Some(k) = sibling(rng, externals::WREATHS, &w.kind.clone(), |_| true) {
            w.kind = k.into();
            done = true;
        }
    }
    done
}

/// Another field shape of the same sort.
fn outline(doc: &mut Document, rng: &mut Rng) -> bool {
    let now = shapes::geom(&doc.shape);
    let ratio = now.rect.width() / now.rect.height();
    let near = |k: &str| {
        let g = shapes::geom(&Shape::of(k));
        (g.rect.width() / g.rect.height() / ratio).ln().abs() < 0.25
    };
    let Some(new) = sibling(rng, shapes::ALL, &doc.shape.kind.clone(), near) else { return false };
    doc.shape = Shape { ratio: doc.shape.ratio, ..Shape::of(new) };
    refit(doc);
    true
}

/// Another way of drawing from the same group of styles.
fn manner(doc: &mut Document, rng: &mut Rng) -> bool {
    let Some(new) = sibling(rng, style::ALL, &doc.style.kind.clone(), |_| true) else { return false };
    doc.style.kind = new.into();
    true
}
