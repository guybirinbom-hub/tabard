//! What stands around the field: helm and crest, supporters, scroll, wreath, flagpole.

use super::maker::{class, Maker};
use super::themes::{self, pick, Realm};
use super::words::{self, Motto as Words};
use crate::color::{Ink, TinctureClass};
use crate::model::*;
use crate::{charges, externals, shapes, util};

pub fn dress(m: &mut Maker, shape: &Shape, topics: &[&str]) -> (Achievement, Option<Words>) {
    let group = util::find(shapes::ALL, &shape.kind).map_or("", |i| i.group);
    if group == "Flags" || group == "Banners" {
        return (Achievement { hardware: hardware(m, group == "Banners"), ..Default::default() }, None);
    }
    let r = &m.theme.regalia;
    let mut a = Achievement::default();
    if m.theme.realm == Realm::Arms && !r.crown_only && !r.helms.is_empty() {
        helmet(m, &mut a);
    } else {
        a.crown = pick(&mut m.rng, r.crowns).map(|k| crown(m, k));
    }
    let rich = m.complexity;
    if rich > 0.4 && !r.supporters.is_empty() {
        supporters(m, &mut a);
    }
    if rich > 0.25 && a.supporters.is_none() {
        // One thing round the field, never several.
        let options: Vec<(f64, u8)> = [(!r.wreaths.is_empty(), 3.0, 0), (!r.behind.is_empty(), 2.0, 1), (!r.collars.is_empty(), 1.0, 2)]
            .into_iter()
            .filter_map(|(on, w, k)| on.then_some((w, k)))
            .collect();
        if !options.is_empty() {
            match *m.rng.weighted(&options) {
                0 => a.wreath = pick(&mut m.rng, r.wreaths).map(|k| Wreath { kind: k.into(), ..Default::default() }),
                1 => a.behind = pick(&mut m.rng, r.behind).and_then(|k| k.split_once(':')).map(|(k, c)| Behind { kind: k.into(), figure: Figurine::new(c, "or") }),
                _ => a.collar = pick(&mut m.rng, r.collars).map(collar),
            }
        }
    } else if rich > 0.7 && m.rng.chance(0.4) {
        a.collar = pick(&mut m.rng, r.collars).map(collar);
    }
    if rich > 0.55 && m.rng.chance(0.45) {
        a.pavilion = pick(&mut m.rng, r.pavilions).map(|k| Pavilion { kind: k.into(), outer: dark(m).into(), crown: a.helm.is_none(), ..Default::default() });
    }
    let words = scroll(m, &mut a, topics);
    (a, words)
}

fn collar(kind: &str) -> Collar {
    Collar { kind: kind.into(), ..Default::default() }
}

/// Colour and metal of the arms, for cloth and its lining.
fn dark(m: &Maker) -> Ink {
    let i = m.ink;
    [i.field, i.other, i.figure].into_iter().find(|i| class(*i) != Some(TinctureClass::Metal)).unwrap_or("gules".into())
}

fn light(m: &Maker) -> Ink {
    let i = m.ink;
    [i.figure, i.field, i.other].into_iter().find(|i| class(*i) == Some(TinctureClass::Metal)).unwrap_or("argent".into())
}

fn crown(m: &Maker, kind: &str) -> Crown {
    let cap = if m.ink.field == Ink::from("gules") { "gules".into() } else { dark(m) };
    Crown { kind: kind.into(), cap: if kind.starts_with("galero") { "gules".into() } else { cap }, ..Default::default() }
}

fn helmet(m: &mut Maker, a: &mut Achievement) {
    let r = &m.theme.regalia;
    let (cloth, lining) = (dark(m), light(m));
    a.helm = pick(&mut m.rng, r.helms).map(|k| Helm { kind: k.into(), torse_inks: (lining, cloth), ..Default::default() });
    a.mantling = pick(&mut m.rng, r.mantlings).map(|k| Mantling { kind: k.into(), outer: cloth.into(), lining: lining.into(), scale: 1.0 });
    if !r.crowns.is_empty() && m.rng.chance(if m.theme.info.id == "royal_house" { 1.0 } else { 0.35 }) {
        a.crown = pick(&mut m.rng, r.crowns).map(|k| crown(m, k));
        if let Some(h) = &mut a.helm {
            h.torse = false;
        }
    }
    // Under a great crown there is no room for a crest.
    if m.theme.info.id == "royal_house" {
        return;
    }
    let figure = crest_figure(m);
    let slim = m.aspect(&figure) < 1.3;
    let between = if slim && m.rng.chance(0.15 + 0.3 * m.complexity) { pick(&mut m.rng, m.theme.regalia.between).unwrap_or("") } else { "" };
    let mut f = Figurine::new(&figure, if between.is_empty() { m.ink.figure } else { light(m) });
    f.scale = if between.is_empty() { 1.0 } else { 0.85 };
    a.crest = Some(Crest { figure: f, between: between.into(), between_fill: Some(cloth.into()) });
}

/// The principal charge again, or a relative of it that stands well on a helm.
fn crest_figure(m: &mut Maker) -> String {
    let good = externals::crest_ids();
    let main = m.main.as_str();
    if good.contains(&main) && m.rng.chance(0.6) {
        return main.into();
    }
    let group = charges::get(main).map_or("", |c| c.group.as_str());
    let kin: Vec<&str> = good.into_iter().filter(|id| charges::get(id).is_some_and(|c| c.group == group) && m.aspect(id) < 1.6).collect();
    if !kin.is_empty() {
        return m.rng.pick(&kin).to_string();
    }
    if m.aspect(main) < 1.5 { main.into() } else { "lion_sejant".into() }
}

fn supporters(m: &mut Maker, a: &mut Achievement) {
    let r = &m.theme.regalia;
    let Some(one) = pick(&mut m.rng, r.supporters) else { return };
    let two = if m.rng.chance(0.6) { one } else { pick(&mut m.rng, r.supporters).unwrap_or(one) };
    let (first, second) = if one == two || m.rng.chance(0.5) { (light(m), light(m)) } else { (light(m), dark(m)) };
    a.supporters = Some(Supporters { dexter: Some(Figurine::new(one, first)), sinister: Some(Figurine::new(two, second)) });
    a.compartment = pick(&mut m.rng, r.grounds).map(|k| Compartment { kind: k.into(), ..Default::default() });
}

fn scroll(m: &mut Maker, a: &mut Achievement, topics: &[&str]) -> Option<Words> {
    let kind = pick(&mut m.rng, m.theme.regalia.scrolls)?;
    let group = charges::get(&m.main).map_or("", |c| c.group.as_str());
    let mut about = topics.to_vec();
    about.extend(m.theme.mottoes.split_whitespace());
    // What the charge stands for counts twice as much as the theme's general mood.
    let own: Vec<&str> = words::topics(group).iter().copied().filter(|t| about.contains(t)).collect();
    if !own.is_empty() && m.rng.chance(0.6) {
        about = own;
    }
    let words = words::motto(&mut m.rng, &about, m.theme.tongue);
    let font = m.readable(&words.text);
    let text = m.motto_case(&words.text);
    let scroll = Motto { text, font, kind: kind.into(), back: dark(m), ..Default::default() };
    if m.theme.info.id == "scottish_clan" {
        // The war cry flies above the crest.
        a.slogan = Some(scroll);
    } else {
        a.motto = Some(scroll);
    }
    Some(words)
}

fn hardware(m: &mut Maker, hanging: bool) -> Option<Hardware> {
    let list = if m.theme.regalia.finials.is_empty() { themes::FINIALS } else { m.theme.regalia.finials };
    let finial = pick(&mut m.rng, list)?;
    Some(Hardware {
        pole: if hanging { "crossbar" } else { "side" }.into(),
        finial: finial.into(),
        fringe: m.complexity > 0.45,
        fringe_ink: light(m),
        cords: m.complexity > 0.65,
        ..Default::default()
    })
}
