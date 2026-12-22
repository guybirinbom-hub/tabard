//! Finds out what a coat shows: which charges are on, between or above what, and where the rest
//! stand. Works from the drawn positions, so designs arranged by hand are described too.

use super::ast::*;
use super::{compose, drawn};
use super::write::EACH;
use crate::geom::{boolean, polygon, BoolOp, Geom};
use crate::model::*;
use crate::render::{quad_of, Place as Spotted};
use crate::{arrange, charges, divisions, ordinaries, shapes};
use kurbo::{BezPath, Point, Shape as _};

/// Deeper nesting is described by its field only, like the renderer, which does not draw it.
const MAX_DEPTH: usize = 6;

pub fn arms(doc: &Document, coat: &Coat, geom: &Geom) -> Arms {
    look(doc, coat, geom, 0)
}

fn look(doc: &Document, coat: &Coat, geom: &Geom, depth: usize) -> Arms {
    let regions = divisions::regions(&coat.division, geom);
    let part = |i: usize| -> Arms {
        let p = coat.parts.get(i).cloned().unwrap_or_default();
        match p.coat {
            Some(c) if depth < MAX_DEPTH => {
                let region = regions.iter().find(|r| coat.part_index(r.index, r.slot, regions.len()) == i);
                let path = region.map_or_else(|| geom.path.clone(), |r| boolean(&r.path, &geom.path, BoolOp::Intersect));
                let inner = if path.elements().is_empty() || regions.len() == 1 { geom.clone() } else { Geom::new(path, None) };
                look(doc, &c, &inner, depth + 1)
            }
            _ => Arms::plain(p.fill),
        }
    };
    let mut out = if regions.len() == 1 {
        part(0)
    } else {
        // Parts beyond the number of regions are never seen.
        let shown = coat.parts.len().clamp(1, regions.len());
        let mut parts: Vec<Arms> = (0..shown).map(part).collect();
        // The first quarter again in the fourth goes without saying.
        if coat.division.kind == "quarterly" && parts.len() == 4 && parts[0].is_plain() && parts[1].is_plain() && parts[0] == parts[3] && parts[1] == parts[2] {
            parts.truncate(2);
        }
        Arms { division: coat.division.clone(), parts, ..Default::default() }
    };
    let mut seen: Vec<Seen> = vec![];
    match simplify(&mut out) {
        Some(item) if item.ordinary().is_some() => {
            let outline = item.ordinary().map_or_else(BezPath::new, |o| ordinaries::outline(o, geom));
            seen.push(Seen { item, outline, host: None, centers: vec![], size: 0.0 });
        }
        other => out.items.extend(other),
    }
    // Alone in a quarter, a group stands where that has room, which is rarely its middle.
    let alone = depth > 0 && coat.layers.iter().filter(|l| l.visible).count() == 1;
    let crowded = alone || coat.layers.iter().filter(|l| l.visible).any(crowds);
    let layers: Vec<&Layer> = coat.layers.iter().filter(|l| l.visible && l.opacity > 0.05).collect();
    let mut i = 0;
    while i < layers.len() {
        if let Some((s, n)) = flanking(doc, &layers[i..], geom, &seen) {
            seen.push(s);
            i += n;
            continue;
        }
        if let Some(s) = place(doc, layers[i], geom, &seen, crowded, depth) {
            match seen.last_mut().and_then(|below| cotised(below, &s).or_else(|| fimbriated(below, &s))) {
                Some(both) => *seen.last_mut().expect("just looked at") = both,
                None => seen.push(s),
            }
        }
        i += 1;
    }
    out.items.extend(assemble(shields(seen)));
    sort(&mut out.items);
    gather(&mut out.items);
    pair_up(&mut out.items);
    gather(&mut out.items);
    out
}

/// Several small shields with the same arms are one group of them, as in the arms of Portugal.
fn shields(seen: Vec<Seen>) -> Vec<Seen> {
    let same = |a: &Seen, b: &Seen| match (&a.item.what, &b.item.what) {
        (What::Shield(i, x), What::Shield(j, y)) => i.shape == j.shape && x == y,
        _ => false,
    };
    let Some(first) = seen.iter().position(|s| matches!(s.item.what, What::Shield(..))) else { return seen };
    let n = seen[first..].iter().take_while(|s| same(&seen[first], s)).count();
    let What::Shield(_, arms) = &seen[first].item.what else { return seen };
    let on = match arms.items.as_slice() {
        [] => None,
        [i] if i.on.is_empty() && i.charges().is_some_and(|g| g.arrangement.kind != "semy") => Some(i.clone()),
        _ => return seen,
    };
    if n < 2 || !arms.parts.is_empty() || seen.iter().any(|s| s.host.is_some_and(|h| (first..first + n).contains(&h))) {
        return seen;
    }
    let centers: Vec<Point> = seen[first..first + n].iter().flat_map(|s| s.centers.clone()).collect();
    let arrangement = Arrangement { kind: figure_of(&centers).into(), count: n as u32, ..Default::default() };
    let mut item = Item::new(What::Charges(ChargeGroup { charge: "escutcheon".into(), fill: arms.fill.clone(), arrangement, ..Default::default() }));
    item.on.extend(on.map(|mut i| {
        if let What::Charges(g) = &mut i.what {
            g.arrangement = Arrangement { kind: EACH.into(), count: g.arrangement.count, ..Default::default() };
        }
        i.place = Place::Field;
        i
    }));
    let mut out = vec![];
    let mut item = Some(Seen { item, outline: BezPath::new(), host: None, centers, size: 0.0 });
    for (i, s) in seen.into_iter().enumerate() {
        if i == first {
            out.extend(item.take());
        } else if !(first..first + n).contains(&i) {
            let host = s.host.map(|h| if h > first { h + 1 - n } else { h });
            out.push(Seen { host, ..s });
        }
    }
    out
}

/// The layout that points placed by hand make up, or "" for none in particular.
fn figure_of(v: &[Point]) -> &'static str {
    let c = middle_extent(v);
    let b = v.iter().skip(1).fold(kurbo::Rect::from_points(v[0], v[0]), |r, p| r.union_pt(*p));
    let tiny = b.width().max(b.height()) * 0.06;
    let on = |p: &Point, x: bool| if x { (p.x - c.x).abs() < tiny } else { (p.y - c.y).abs() < tiny };
    match v.len() {
        2.. if v.iter().all(|p| on(p, false)) => "in_fess",
        2.. if v.iter().all(|p| on(p, true)) => "in_pale",
        5 if v.iter().all(|p| on(p, true) || on(p, false)) => "in_cross",
        5 if v.iter().filter(|p| on(p, true) || on(p, false)).count() == 1 => "in_saltire",
        _ => "",
    }
}

/// Counts alike figures in the same corner together, though they are separate groups.
fn gather(items: &mut Vec<Item>) {
    let mut i = 0;
    while i < items.len() {
        gather(&mut items[i].on);
        let alone = |k: usize| items[k].on.is_empty() && items.get(k + 1).is_none_or(|x| x.place != Place::Between);
        let more = (i + 1..items.len()).filter(|k| alone(i) && alone(*k)).find_map(|k| together(&items[i], &items[k]).map(|w| (k, w)));
        match more {
            Some((k, what)) => {
                if matches!(what, What::Drawn(..)) {
                    items[i].place = Place::Field;
                }
                items[i].what = what;
                items.remove(k);
            }
            None => i += 1,
        }
    }
}

/// Two groups of the same thing in the same place as one.
fn together(a: &Item, b: &Item) -> Option<What> {
    if let (What::Drawn(n, f), What::Drawn(m, g)) = (&a.what, &b.what) {
        return (f == g).then(|| What::Drawn(n + m, f.clone()));
    }
    let (x, y) = (a.charges()?, b.charges()?);
    let set = |g: &ChargeGroup| matches!(g.arrangement.kind.as_str(), "semy" | super::write::CROSSED);
    let each = (x.arrangement.kind == EACH, y.arrangement.kind == EACH);
    if !alike(x, y) || set(x) || set(y) || each.0 != each.1 || a.place != b.place || matches!(a.place, Place::Between | Place::OverAll) {
        return None;
    }
    let kind = if each.0 { EACH } else { "" };
    Some(What::Charges(ChargeGroup { arrangement: Arrangement { kind: kind.into(), count: x.arrangement.count.max(1) + y.arrangement.count.max(1), ..Default::default() }, ..x.clone() }))
}

/// One on the left and one on the right are "two in fess".
fn pair_up(items: &mut Vec<Item>) {
    const PAIRS: [(&str, &str, &str, Place); 4] = [
        ("dexter", "sinister", "in_fess", Place::Field), ("chief", "base", "in_pale", Place::Field),
        ("dexter_chief", "sinister_chief", "", Place::Spot("chief")), ("dexter_base", "sinister_base", "", Place::Spot("base")),
    ];
    // With a main figure in the middle, "two in fess" would not say that they stand beside it.
    let alone = |v: &[Item], i: usize, k: usize| v.iter().enumerate().all(|(n, x)| n == i || n == k || !matches!(x.what, What::Charges(_)) || x.place != Place::Field);
    for (from, to, kind, place) in PAIRS {
        let at = |s: &str| items.iter().position(|i| i.place == Place::Spot(if s == from { from } else { to }) && i.on.is_empty() && i.charges().is_some_and(|g| g.arrangement.count <= 1));
        let (Some(i), Some(k)) = (at(from), at(to)) else { continue };
        let same = items[i].charges().zip(items[k].charges()).is_some_and(|(a, b)| alike(a, b));
        if !same || place == Place::Field && !alone(items, i, k) {
            continue;
        }
        if let What::Charges(g) = &mut items[i].what {
            g.arrangement = Arrangement { kind: kind.into(), count: 2, ..Default::default() };
        }
        items[i].place = place;
        items.remove(k);
    }
}

/// Whether two groups differ only in where and how large they are.
fn alike(a: &ChargeGroup, b: &ChargeGroup) -> bool {
    // A slight turn does not count.
    let rotate = if super::write::bearing(a) == super::write::bearing(b) { a.transform.rotate } else { b.transform.rotate };
    let turned = Transform { x: a.transform.x, y: a.transform.y, size: a.transform.size, rotate, ..b.transform };
    ChargeGroup { transform: turned, arrangement: a.arrangement.clone(), ..b.clone() } == *a
}

/// Flag layouts are easier to say as a simpler field with something on it.
fn simplify(a: &mut Arms) -> Option<Item> {
    let (kind, over, first): (&str, &str, bool) = match a.division.kind.as_str() {
        "canton_stripes" => ("barry", "canton", true),
        "hoist_triangle_stripes" => ("barry", "hoist_triangle", true),
        "hoist_band_stripes" => ("barry", "hoist_band", true),
        "hoist_triangle" => ("plain", "hoist_triangle", true),
        "per_pale_and_chief" => ("per_pale", "chief", true),
        "ente_en_point" => ("plain", "point", false),
        "quarterly_with_heart" => ("quarterly", "escutcheon", false),
        "quarterly_ente_en_point" => ("quarterly", "point", false),
        "sash" => ("per_bend", "bendlet", false),
        "sash_sinister" => ("per_bend_sinister", "bendlet_sinister", false),
        _ => return None,
    };
    let regions = divisions::uses(&a.division.kind).regions.unwrap_or(0);
    let taken = if over.starts_with("bendlet") { 1 } else if first { 0 } else { a.parts.len() - 1 };
    // With fewer colours than areas the special area shares one of them; say it as it is.
    if a.parts.len() < 2 || (regions >= 5 && a.parts.len() < 5) || (over.starts_with("bendlet") && a.parts.len() < 3) {
        return None;
    }
    let part = a.parts.remove(taken);
    let what = if part.is_plain() {
        What::Ordinary(Ordinary { kind: over.into(), fill: part.fill, ..Default::default() })
    } else {
        let inset = Inset { shape: Shape::of(if over == "escutcheon" { "heater" } else { "flag" }), ..Default::default() };
        What::Shield(inset, part)
    };
    let mut item = Item::new(what);
    if matches!(item.what, What::Shield(..)) && over != "escutcheon" {
        item.place = Place::Spot(if over == "point" { "base" } else if over == "canton" { "dexter_chief" } else { "dexter" });
    }
    if kind == "plain" {
        let rest = a.parts.remove(0);
        *a = rest;
    } else {
        a.division.kind = kind.into();
    }
    Some(item)
}

/// A layer that has been looked at.
struct Seen {
    item: Item,
    outline: BezPath,
    /// Index of the thing it is drawn on or placed around.
    host: Option<usize>,
    centers: Vec<Point>,
    /// Size of the largest copy of a charge.
    size: f64,
}

/// A band over a cotised one of another colour is one band with cotises of that colour.
fn cotised(below: &Seen, above: &Seen) -> Option<Seen> {
    let (a, b) = (below.item.ordinary()?, above.item.ordinary()?);
    if a.cotises == 0 || b.cotises > 0 || *a != (Ordinary { cotises: a.cotises, fill: a.fill.clone(), ..b.clone() }) {
        return None;
    }
    let mut item = Item::new(What::Ordinary(Ordinary { cotises: a.cotises, ..b.clone() }));
    item.cotises = Some(a.fill.clone());
    item.place = below.item.place;
    Some(Seen { item, outline: below.outline.clone(), host: None, centers: vec![], size: 0.0 })
}

/// A band over a wider one of its kind is one band with a coloured edge.
fn fimbriated(below: &Seen, above: &Seen) -> Option<Seen> {
    let (a, b) = (below.item.ordinary()?, above.item.ordinary()?);
    let (Fill::Solid { ink }, true) = (&a.fill, a.fill != b.fill) else { return None };
    let (wide, narrow) = (below.outline.area().abs(), above.outline.area().abs());
    let plain = |o: &Ordinary| o.count <= 1 && !o.voided && !o.counterchanged && o.cotises == 0;
    if !CENTRAL.contains(&a.kind.as_str()) || !plain(a) || !plain(b) || a.line != b.line || a.kind != b.kind || a.offset != b.offset || narrow > wide * 0.98 {
        return None;
    }
    if narrow < wide * 0.45 {
        // Too narrow for that: a band on a band.
        let mut item = below.item.clone();
        item.on.push(Item::new(What::Ordinary(b.clone())));
        return Some(Seen { item, outline: below.outline.clone(), host: None, centers: vec![], size: 0.0 });
    }
    if a.edge.width > 0.0 || b.edge.width > 0.0 {
        return None;
    }
    let mut item = Item::new(What::Ordinary(Ordinary { edge: Stroke { ink: *ink, width: 0.022 }, ..b.clone() }));
    item.place = below.item.place;
    Some(Seen { item, outline: above.outline.clone(), host: None, centers: vec![], size: 0.0 })
}

/// Several groups of the same charge that together surround a band are one group around it.
fn flanking(doc: &Document, layers: &[&Layer], geom: &Geom, seen: &[Seen]) -> Option<(Seen, usize)> {
    let LayerKind::Charges(first) = &layers.first()?.kind else { return None };
    let same = |l: &&&Layer| matches!(&l.kind, LayerKind::Charges(g) if g.arrangement.kind != "semy" && alike(first, g));
    if seen.is_empty() {
        return None;
    }
    // More would take too long to try, and nobody lays out as many one by one.
    let mut groups: Vec<Seen> = layers.iter().take(24).take_while(same).filter_map(|l| if let LayerKind::Charges(g) = &l.kind { Some(spread(doc, g, geom)) } else { None }).collect();
    (2..=groups.len()).rev().find_map(|n| {
        let mut all = Seen {
            item: groups[0].item.clone(),
            outline: BezPath::new(),
            host: None,
            centers: groups[..n].iter().flat_map(|g| g.centers.iter().copied()).collect(),
            size: groups[..n].iter().map(|g| g.size).fold(0.0, f64::max),
        };
        let (host, place) = relation(&all, seen, geom)?;
        if place != Place::Between {
            return None;
        }
        all.outline = groups.drain(..n).flat_map(|g| g.outline).collect();
        if let What::Charges(g) = &mut all.item.what {
            g.arrangement = Arrangement { kind: String::new(), count: all.centers.len() as u32, ..Default::default() };
        }
        all.item.place = place;
        all.host = Some(host);
        Some((all, n))
    })
}

fn place(doc: &Document, l: &Layer, geom: &Geom, seen: &[Seen], crowded: bool, depth: usize) -> Option<Seen> {
    match &l.kind {
        LayerKind::Ordinary(o) => {
            let outline = ordinaries::outline(o, geom);
            let mut item = Item::new(What::Ordinary(o.clone()));
            let central = CENTRAL.contains(&o.kind.as_str());
            if central && seen.iter().any(|s| covers(&s.outline, &outline, s, geom)) {
                item.place = Place::OverAll;
            }
            Some(Seen { item, outline, host: None, centers: vec![], size: 0.0 })
        }
        LayerKind::Charges(g) => Some(group(doc, g, geom, seen, crowded)),
        LayerKind::Inset(i) => {
            let base = shapes::geom(&i.shape);
            let t = &i.transform;
            let quad = quad_of(&spotted(t, geom), base.rect.width() / base.rect.height().max(1e-9));
            let inner = if depth < MAX_DEPTH { look(doc, &i.coat, &base, depth + 1) } else { Arms::default() };
            let mut item = Item::new(What::Shield(i.clone(), inner));
            let c = geom.at(t.x, t.y);
            let over = seen.iter().any(|s| s.item.charges().is_some_and(|g| g.arrangement.count <= 1) && s.outline.winding(c) != 0);
            item.place = spot_of(c, c, geom, 0.12).unwrap_or(if over { Place::OverAll } else { Place::Field });
            Some(Seen { item, outline: polygon(&quad), host: None, centers: vec![c], size: 0.0 })
        }
        LayerKind::Text(t) => {
            let c = geom.at(t.transform.x, t.transform.y);
            let mut item = Item::new(What::Text(t.clone()));
            item.place = spot_of(c, c, geom, 0.16).unwrap_or(Place::Field);
            Some(Seen { item, outline: BezPath::new(), host: None, centers: vec![c], size: 0.0 })
        }
        LayerKind::Drawing(d) => {
            if let Some(kind) = drawn::known(d, &l.name, geom) {
                return place(doc, &Layer::new(kind), geom, seen, crowded, depth);
            }
            let fill = d.fill.clone().unwrap_or_else(|| d.stroke.ink.into());
            Some(Seen { item: Item::new(What::Drawn(1, fill)), outline: BezPath::new(), host: None, centers: vec![], size: 0.0 })
        }
    }
}

fn spotted(t: &Transform, geom: &Geom) -> Spotted {
    let ok = |v: f64, or: f64| if v.is_finite() { v } else { or };
    Spotted {
        center: geom.at(ok(t.x, 0.5), ok(t.y, 0.5)),
        size: ok(t.size, 0.5).clamp(0.01, 4.0) * geom.unit,
        stretch: 1.0,
        rotate: 0.0,
        flip_x: false,
        flip_y: false,
    }
}

/// Whether a band laid over something hides the middle of it.
fn covers(below: &BezPath, band: &BezPath, s: &Seen, geom: &Geom) -> bool {
    let on = |p: &Point| band.winding(*p) != 0;
    match &s.item.what {
        // Crossing bands: some point is on both.
        What::Ordinary(o) => {
            let r = geom.rect;
            let cell = r.width().max(r.height()) / compose::CELLS as f64;
            let (w, h) = ((r.width() / cell) as usize, (r.height() / cell) as usize);
            let cells = |p| compose::covered(p, r.origin(), cell, w, h);
            CENTRAL.contains(&o.kind.as_str()) && cells(below).into_iter().zip(cells(band)).any(|(a, b)| a && b)
        }
        _ => s.centers.iter().any(on),
    }
}

/// A group with where its copies are, before asking what they stand on or around.
fn spread(doc: &Document, g: &ChargeGroup, geom: &Geom) -> Seen {
    let aspect = charges::aspect(doc, &g.charge, &g.params);
    let places = arrange::places(&g.arrangement, &g.transform, geom, aspect);
    let centers: Vec<Point> = places.iter().map(|p| p.center).collect();
    let mut outline = BezPath::new();
    for p in &places {
        outline.extend(compose::silhouette(&g.charge, p, aspect).iter());
    }
    let mut g = g.clone();
    if g.arrangement.kind != "semy" {
        g.arrangement.count = places.len().max(1) as u32;
        if g.arrangement.kind == "rows" {
            g.arrangement.rows = rows_of(&centers, geom);
        }
    }
    let size = places.iter().map(|p| p.size).fold(0.0, f64::max);
    Seen { item: Item::new(What::Charges(g)), outline, host: None, centers, size }
}

fn group(doc: &Document, g: &ChargeGroup, geom: &Geom, seen: &[Seen], crowded: bool) -> Seen {
    let mut out = spread(doc, g, geom);
    if g.arrangement.kind == "semy" || out.centers.is_empty() {
        return out;
    }
    if let Some(i) = seen.iter().rposition(|s| s.item.charges().is_some_and(|h| on_each(g, h))) {
        out.host = Some(i);
        if let What::Charges(g) = &mut out.item.what {
            g.arrangement = Arrangement::of(EACH, 1);
        }
        return out;
    }
    if let Some((i, place)) = relation(&out, seen, geom) {
        out.host = Some(i);
        if place != Place::Field {
            out.item.place = place;
        }
        return out;
    }
    let framed = seen.iter().any(|s| s.item.is(super::write::FRAMES));
    let mid = middle(&out.centers);
    // Something else may have pushed the main figure off the middle without a word about it.
    let limit = match (out.centers.len(), crowded) {
        (_, true) => 0.24,
        // A frame leaves a little less room at the foot.
        _ if framed => 0.18,
        (1, false) => 0.14,
        _ => 0.15,
    };
    out.item.place = spot_of(mid, middle_extent(&out.centers), geom, limit).unwrap_or(Place::Field);
    out
}

/// Whether every copy of a group carries one of another.
fn on_each(g: &ChargeGroup, host: &ChargeGroup) -> bool {
    let (a, b) = (&g.arrangement, &host.arrangement);
    let near = |x: f64, y: f64| (x - y).abs() < 0.01;
    b.count > 1 && a.kind == b.kind && a.count == b.count && a.rows == b.rows && a.item < b.item * 0.9
        && near(g.transform.x, host.transform.x) && near(g.transform.y, host.transform.y) && near(g.transform.size, host.transform.size) && near(a.spread, b.spread)
}

/// Things that push the rest of the field's contents aside.
fn crowds(l: &Layer) -> bool {
    const EDGES: &[&str] = &["chief", "base", "chief_triangular", "chief_enarched", "base_arched", "label", "canton", "canton_sinister", "quarter", "hoist_triangle", "hoist_band"];
    match &l.kind {
        LayerKind::Ordinary(o) => EDGES.contains(&o.kind.as_str()) || GROUND.contains(&o.kind.as_str()),
        LayerKind::Inset(i) => i.transform.y > 0.7 || i.transform.y < 0.35 && (i.transform.x - 0.5).abs() > 0.15,
        _ => false,
    }
}

/// How a group relates to what is already there: on it, around it or across it.
fn relation(s: &Seen, seen: &[Seen], geom: &Geom) -> Option<(usize, Place)> {
    for (i, below) in seen.iter().enumerate().rev() {
        let single = below.item.charges().is_some_and(|g| g.arrangement.count <= 1);
        let band = below.item.ordinary();
        if below.item.is(GROUND) || !(single || band.is_some() || matches!(below.item.what, What::Shield(..))) {
            continue;
        }
        let central = band.is_some_and(|o| CENTRAL.contains(&o.kind.as_str()));
        let n = s.centers.iter().filter(|p| below.outline.winding(**p) != 0).count();
        if n * 5 >= s.centers.len() * 4 {
            // Much larger than what it is on: laid across it.
            let room = if single { below.size * 0.5 } else { s.centers.iter().map(|c| thickness(&below.outline, *c, geom)).fold(f64::MAX, f64::min) };
            let small = band.is_some() || single && s.size < below.size * 0.7;
            if small && s.across() <= room * 1.6 {
                return Some((i, Place::Field));
            }
            if central || band.is_none() {
                return Some((i, Place::OverAll));
            }
            continue;
        }
        let pivot = central || (band.is_none() && below.item.place == Place::Field);
        // What stands around a figure on a band is on the band too, or it surrounds the band.
        let astray = below.host.is_some_and(|h| s.centers.iter().any(|p| seen[h].outline.winding(*p) == 0));
        // Two above a chevron are in chief, though its point rises between them.
        let under = |p: &Point| (1..60).any(|k| below.outline.winding(Point::new(p.x, p.y + (geom.rect.y0 - p.y) * k as f64 / 60.0)) != 0);
        let above = band.is_some_and(|o| o.kind.starts_with("chevron") && o.kind != "chevron_inverted") && !s.centers.iter().any(under);
        if pivot && !above && !astray && n == 0 && s.centers.len() > 1 && splits(&below.outline, &s.centers) {
            return Some((i, Place::Between));
        }
    }
    None
}

impl Seen {
    /// Shorter side of a copy: what decides whether it fits on a band.
    fn across(&self) -> f64 {
        let aspect = self.item.charges().map_or(1.0, |g| charges::aspect(&Document::default(), &g.charge, &g.params));
        self.size * aspect.min(1.0 / aspect.max(1e-6))
    }
}

/// Whether some line between two copies crosses the outline.
fn splits(outline: &BezPath, centers: &[Point]) -> bool {
    let crossed = |a: &Point, b: &Point| (1..24).any(|k| outline.winding(a.lerp(*b, k as f64 / 24.0)) != 0);
    let few = &centers[..centers.len().min(24)];
    few.iter().enumerate().any(|(i, a)| few[i + 1..].iter().any(|b| crossed(a, b)))
}

/// Smallest width of an outline through a point inside it.
fn thickness(outline: &BezPath, p: Point, geom: &Geom) -> f64 {
    let step = geom.unit / 60.0;
    let reach = |a: f64| {
        let dir = kurbo::Vec2::from_angle(a);
        (1..120).take_while(|i| outline.winding(p + dir * (*i as f64 * step)) != 0).count() as f64 * step
    };
    (0..8).map(|i| i as f64 * std::f64::consts::PI / 8.0).map(|a| reach(a) + reach(a + std::f64::consts::PI)).fold(f64::MAX, f64::min).max(step)
}

fn middle(v: &[Point]) -> Point {
    let sum = v.iter().fold(kurbo::Vec2::ZERO, |a, p| a + p.to_vec2());
    (sum / v.len().max(1) as f64).to_point()
}

/// The copy nearest to the centre in each direction would move a group; a spot needs all copies
/// on its side, so this returns the box centre, which outliers pull back.
fn middle_extent(v: &[Point]) -> Point {
    let b = v.iter().skip(1).fold(kurbo::Rect::from_points(v[0], v[0]), |r, p| r.union_pt(*p));
    b.center()
}

/// Named position of something away from the middle; `None` when it is near enough to it.
fn spot_of(mean: Point, extent: Point, geom: &Geom, limit: f64) -> Option<Place> {
    let f = |v: f64, lo: f64, mid: f64, hi: f64| if v < mid { (v - mid) / (mid - lo).max(1e-9) } else { (v - mid) / (hi - mid).max(1e-9) } * 0.5;
    let r = geom.rect;
    let at = |p: Point| (f(p.x, r.x0, geom.center.x, r.x1), f(p.y, r.y0, geom.center.y, r.y1));
    let ((ax, ay), (bx, by)) = (at(mean), at(extent));
    let side = |a: f64, b: f64, low: &'static str, high: &'static str| {
        if a < -limit && b < -limit { low } else if a > limit && b > limit { high } else { "" }
    };
    let (x, y) = (side(ax, bx, "dexter", "sinister"), side(ay, by, "chief", "base"));
    let id = match (x, y) {
        ("", "") => return None,
        ("", y) => y,
        (x, "") => x,
        ("dexter", "chief") => "dexter_chief",
        ("sinister", "chief") => "sinister_chief",
        ("dexter", _) => "dexter_base",
        _ => "sinister_base",
    };
    Some(Place::Spot(id))
}

/// Copies per row, counted from where they stand.
fn rows_of(centers: &[Point], geom: &Geom) -> Vec<u32> {
    let mut ys: Vec<f64> = centers.iter().map(|p| p.y).collect();
    ys.sort_by(f64::total_cmp);
    let mut rows = vec![];
    let mut last = f64::MIN;
    for y in ys {
        if y - last > geom.unit * 0.02 {
            rows.push(0);
        }
        last = y;
        *rows.last_mut().expect("pushed for the first") += 1;
    }
    rows
}

/// Whether two single charges are one pair laid across each other.
fn crossed(a: &Item, b: &Item) -> bool {
    let (Some(x), Some(y)) = (a.charges(), b.charges()) else { return false };
    let (s, t) = (&x.transform, &y.transform);
    let near = |u: f64, v: f64| (u - v).abs() < 0.02;
    let turned = |u: f64, v: f64| (28.0..62.0).contains(&u.rem_euclid(360.0)) && (u + v).rem_euclid(360.0).min(360.0 - (u + v).rem_euclid(360.0)) < 1.0;
    let same = ChargeGroup { transform: s.clone(), ..y.clone() } == *x || ChargeGroup { transform: Transform { flip_x: !s.flip_x, ..s.clone() }, ..y.clone() } == *x;
    same && x.arrangement.count == 1 && near(s.x, t.x) && near(s.y, t.y) && near(s.size, t.size) && (turned(s.rotate, t.rotate) || turned(t.rotate, s.rotate))
}

/// Hangs charges on what carries them, and joins groups that are two halves of one.
fn assemble(seen: Vec<Seen>) -> Vec<Item> {
    let mut slots: Vec<Option<Item>> = vec![];
    // Where each layer's item ended up: a top-level slot, unless it hangs on another.
    let mut home: Vec<usize> = vec![];
    let mut carried: Vec<bool> = vec![];
    for s in seen {
        if let Some(at) = slots.iter().position(|i| i.as_ref().is_some_and(|i| i.on.is_empty() && crossed(i, &s.item))) {
            if let Some(Item { what: What::Charges(g), .. }) = &mut slots[at] {
                g.arrangement = Arrangement::of(super::write::CROSSED, 2);
                g.transform = Transform::default();
                home.push(at);
                carried.push(false);
                continue;
            }
        }
        if let Some(h) = s.host {
            let root = home[h];
            if s.item.place == Place::Field {
                if let Some(i) = &mut slots[root] {
                    i.on.push(s.item);
                    home.push(root);
                    carried.push(true);
                    continue;
                }
            }
            // Around something that is itself on a band: on the band as well.
            if s.item.place == Place::Between && carried[h] {
                if let Some(i) = &mut slots[root] {
                    i.on.push(s.item);
                    home.push(root);
                    carried.push(true);
                    continue;
                }
            }
            // Items stay directly behind what they surround, so that "between" can be read off.
            if s.item.place == Place::Between {
                let at = root + 1 + slots[root + 1..].iter().take_while(|i| i.as_ref().is_some_and(|i| i.place == Place::Between)).count();
                if at == slots.len() {
                    home.push(at);
                    slots.push(Some(s.item));
                } else {
                    slots.insert(at, Some(s.item));
                    home.iter_mut().filter(|h| **h >= at).for_each(|h| *h += 1);
                    home.push(at);
                }
                carried.push(false);
                continue;
            }
        }
        home.push(slots.len());
        carried.push(false);
        slots.push(Some(s.item));
    }
    slots.into_iter().flatten().collect()
}

/// Order of mention: strewn charges, the main figures, chief and bordure, canton, label, and what
/// lies over everything. Things keep their order within a rank, and "between" stays with its host.
fn sort(items: &mut Vec<Item>) {
    let rank = |i: &Item| match (&i.what, i.place) {
        (_, Place::OverAll) => 5,
        (What::Charges(g), _) if g.arrangement.kind == "semy" => 0,
        (What::Ordinary(o), _) => match o.kind.as_str() {
            "chief" | "chief_triangular" | "chief_enarched" | "bordure" | "orle" | "tressure" | "tressure_flory" => 2,
            "canton" | "canton_sinister" | "quarter" => 3,
            "label" => 4,
            _ => 1,
        },
        (What::Text(_) | What::Drawn(..), _) => 6,
        _ => 1,
    };
    let mut groups: Vec<(i32, Vec<Item>)> = vec![];
    for i in items.drain(..) {
        match groups.last_mut() {
            Some((_, v)) if i.place == Place::Between => v.push(i),
            _ => groups.push((rank(&i), vec![i])),
        }
    }
    groups.sort_by_key(|g| g.0);
    items.extend(groups.into_iter().flat_map(|g| g.1));
}
