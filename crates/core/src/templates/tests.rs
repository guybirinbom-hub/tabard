use super::*;
use crate::model::*;
use crate::util::{find, Info};
use crate::*;
use std::collections::BTreeSet;

#[test]
fn list_is_complete_and_consistent() {
    let count = |g: &str| all().iter().filter(|t| t.group == g).count();
    for (group, least) in [(BLANK, 9), (ACHIEVEMENTS, 15), (ARMS, 25), (MODERN, 25), (FANTASY, 20), (NATIONAL, 60), (SIGNALS, 26)] {
        assert!(count(group) >= least, "{group}: {}", count(group));
    }
    assert_eq!(all().iter().map(|t| t.id).collect::<BTreeSet<_>>().len(), all().len(), "ids repeat");
    assert_eq!(all()[0].id, "blank_shield", "new documents start with the first design");
    for t in all() {
        assert!(GROUPS.contains(&t.group));
        assert_eq!((t.build)().name, t.name);
    }
}

#[test]
fn countries_are_in_alphabetical_order() {
    let names: Vec<_> = all().iter().filter(|t| t.group == NATIONAL).map(|t| t.name).collect();
    assert!(names.is_sorted(), "{names:?}");
}

/// Every id used by a design must exist: unknown ones are silently replaced when drawing.
#[test]
fn designs_use_known_parts() {
    for t in all() {
        let d = (t.build)();
        let known = |list: &[Info], id: &str| assert!(find(list, id).is_some(), "{}: {id}", t.id);
        let art = |id: &str| assert!(charges::get(id).is_some(), "{}: {id}", t.id);
        known(shapes::ALL, &d.shape.kind);
        known(style::ALL, &d.style.kind);
        d.coat.visit(&mut |c| {
            known(divisions::ALL, &c.division.kind);
            known(lines::ALL, &c.division.line.kind);
            for l in &c.layers {
                match &l.kind {
                    LayerKind::Ordinary(o) => {
                        known(ordinaries::ALL, &o.kind);
                        known(lines::ALL, &o.line.kind);
                    }
                    LayerKind::Charges(g) => {
                        art(&g.charge);
                        known(arrange::ALL, &g.arrangement.kind);
                    }
                    LayerKind::Text(x) => {
                        known(text::FONTS, &x.font);
                        known(text::PATHS, &x.path);
                    }
                    LayerKind::Inset(i) => known(shapes::ALL, &i.shape.kind),
                    LayerKind::Drawing(_) => {}
                }
            }
        });
        let a = &d.achievement;
        let figures = [
            a.crest.as_ref().map(|c| &c.figure),
            a.behind.as_ref().map(|b| &b.figure),
            a.supporters.as_ref().and_then(|s| s.dexter.as_ref()),
            a.supporters.as_ref().and_then(|s| s.sinister.as_ref()),
        ];
        figures.iter().flatten().for_each(|f| art(&f.charge));
        for m in [&a.motto, &a.slogan].into_iter().flatten() {
            known(text::FONTS, &m.font);
            known(externals::SCROLLS, &m.kind);
        }
        for (list, id) in [
            (externals::HELMS, a.helm.as_ref().map(|x| &x.kind)),
            (externals::MANTLINGS, a.mantling.as_ref().map(|x| &x.kind)),
            (externals::CROWNS, a.crown.as_ref().map(|x| &x.kind)),
            (externals::COMPARTMENTS, a.compartment.as_ref().map(|x| &x.kind)),
            (externals::PAVILIONS, a.pavilion.as_ref().map(|x| &x.kind)),
            (externals::BEHINDS, a.behind.as_ref().map(|x| &x.kind)),
            (externals::WREATHS, a.wreath.as_ref().map(|x| &x.kind)),
            (externals::COLLARS, a.collar.as_ref().map(|x| &x.kind)),
            (externals::POLES, a.hardware.as_ref().map(|x| &x.pole)),
            (externals::FINIALS, a.hardware.as_ref().map(|x| &x.finial)),
            (externals::CREST_SURROUNDS, a.crest.as_ref().map(|x| &x.between).filter(|b| !b.is_empty())),
        ] {
            if let Some(id) = id {
                known(list, id);
            }
        }
    }
}

#[test]
fn star_circles_keep_their_official_size() {
    let d = national::european_union();
    let LayerKind::Charges(g) = &d.coat.layers[0].kind else { panic!() };
    let geom = shapes::geom(&d.shape);
    let places = arrange::places(&g.arrangement, &g.transform, &geom, charges::aspect(&d, &g.charge, &g.params));
    assert_eq!(places.len(), 12);
    // A star in a circle of radius 1/18 of the hoist is 1.9021 radii wide.
    let width = 1.9021 / 18.0 * geom.unit;
    assert!(places.iter().all(|p| (p.size - width).abs() < 0.01 * width));
}

#[test]
fn a_design_of_every_group_renders() {
    for group in GROUPS {
        let t = all().iter().filter(|t| t.group == *group).nth(3).unwrap();
        assert!(render(&(t.build)(), &RenderOptions::default()).svg.len() > 500, "{}", t.id);
    }
}
