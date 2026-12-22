use super::*;
use crate::{externals, lines, text};

fn recipe(theme: &str, complexity: f64) -> Recipe {
    Recipe { theme: theme.into(), complexity, strict: true, ..Default::default() }
}

/// Every id in the tables has to exist, or a theme silently loses part of its vocabulary.
#[test]
fn tables_name_real_things() {
    let palettes: Vec<String> = palettes::all().into_iter().map(|p| p.name).collect();
    let behind = |s: &str| s.split_once(':').is_some_and(|(k, c)| find(externals::BEHINDS, k).is_some() && charges::get(c).is_some());
    let is = |list: &'static [Info]| move |s: &str| find(list, s).is_some();
    let charge = |s: &str| charges::get(s).is_some();
    let named = |s: &str| palettes.iter().any(|p| p == s);
    let mut bad = vec![];
    let mut test = |theme: &str, what: &str, list: Vec<(f64, &str)>, ok: &dyn Fn(&str) -> bool| {
        bad.extend(list.iter().filter(|w| !ok(w.1) || w.0 <= 0.0).map(|w| format!("{theme} {what}: {}", w.1)));
    };
    for t in themes::ALL {
        let (id, r) = (t.info.id, &t.regalia);
        test(id, "shape", themes::words(t.shapes), &is(shapes::ALL));
        test(id, "scheme", themes::words(t.schemes), &|s| schemes::get(s).is_some());
        test(id, "charge", themes::words(t.charges), &charge);
        test(id, "small", themes::words(t.small), &charge);
        test(id, "livery", themes::words(t.liveries), &|s| tint::parse(s).is_some());
        test(id, "palette", phrases(t.palettes), &named);
        test(id, "style", themes::words(t.styles), &is(style::ALL));
        test(id, "line", themes::words(t.lines), &is(lines::ALL));
        test(id, "font", themes::words(t.fonts), &is(text::FONTS));
        test(id, "helm", themes::words(r.helms), &is(externals::HELMS));
        test(id, "mantling", themes::words(r.mantlings), &is(externals::MANTLINGS));
        test(id, "crown", themes::words(r.crowns), &is(externals::CROWNS));
        test(id, "supporter", themes::words(r.supporters), &|s| externals::supporter_ids().contains(&s));
        test(id, "ground", themes::words(r.grounds), &is(externals::COMPARTMENTS));
        test(id, "scroll", themes::words(r.scrolls), &is(externals::SCROLLS));
        test(id, "surround", themes::words(r.between), &is(externals::CREST_SURROUNDS));
        test(id, "wreath", themes::words(r.wreaths), &is(externals::WREATHS));
        test(id, "behind", themes::words(r.behind), &behind);
        test(id, "collar", themes::words(r.collars), &is(externals::COLLARS));
        test(id, "pavilion", themes::words(r.pavilions), &is(externals::PAVILIONS));
        test(id, "finial", themes::words(r.finials), &is(externals::FINIALS));
    }
    for m in themes::MOODS {
        let id = m.info.id;
        test(id, "charge", themes::words(m.charges), &charge);
        test(id, "group", m.groups.split(',').filter(|g| !g.is_empty()).map(|g| (1.0, g.trim())).collect(), &|g| charges::groups().iter().any(|x| *x == g));
        test(id, "ink", themes::words(m.inks), &|s| Ink::parse(s).is_some());
        test(id, "palette", phrases(m.palettes), &named);
        test(id, "style", themes::words(m.styles), &is(style::ALL));
        test(id, "line", themes::words(m.lines), &is(lines::ALL));
    }
    for realm in [Realm::Arms, Realm::Flag, Realm::Badge] {
        test("usual", "scheme", themes::words(themes::usual_schemes(realm)), &|s| schemes::get(s).is_some());
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(THEMES.len() >= 24);
}

#[test]
fn the_same_seed_gives_the_same_design() {
    for t in THEMES {
        let r = Recipe { achievement: true, ..recipe(t.id, 0.6) };
        assert_eq!(generate(&r, 7).to_json(), generate(&r, 7).to_json(), "{}", t.id);
    }
    let r = recipe("", 0.5);
    let distinct: std::collections::HashSet<String> = (0..60).map(|i| generate(&r, i).to_json()).collect();
    assert!(distinct.len() > 57, "{}", distinct.len());
}

fn faults(doc: &Document) -> Vec<String> {
    lint::check(doc).into_iter().filter(|f| f.severity == lint::Severity::Warning).map(|f| f.title).collect()
}

/// Things that do not stand out from what they lie on.
fn clashes(doc: &Document) -> usize {
    lint::check(doc).iter().filter(|f| f.severity == lint::Severity::Warning && ["tincture", "faint"].contains(&f.rule)).count()
}

#[test]
fn designs_keep_to_the_rule() {
    let mut poor = vec![];
    for t in THEMES {
        for seed in 0..12 {
            let doc = generate(&recipe(t.id, seed as f64 / 11.0), seed);
            let f = faults(&doc);
            if !f.is_empty() {
                poor.push(format!("{} {seed}: {}", t.id, f.join("; ")));
            }
        }
    }
    // A handful may have a harmless remark; hardly any should.
    assert!(poor.len() * 50 < THEMES.len() * 12, "{} poor designs\n{}", poor.len(), poor.join("\n"));
}

#[test]
fn many_seeds_without_panic() {
    let moods = ["", "fierce", "modern", "gone"];
    let shapes = ["", "flags", "nepal", "seals", "no such shape", "vesica", "banners"];
    for seed in 0..2000u64 {
        let i = seed as usize;
        let r = Recipe {
            theme: if i % 40 < THEMES.len() { THEMES[i % 40].id.into() } else { "nowhere".into() },
            complexity: [0.0, 0.5, 1.0, f64::NAN, -3.0][i % 5],
            strict: i % 2 == 0,
            achievement: i % 3 == 0,
            mood: moods[i % 4].into(),
            shape: shapes[i % 7].into(),
            colours: if i % 6 == 5 { vec!["#808080".into(), "#818181".into()] } else { vec![] },
            ..Default::default()
        };
        attempt_at(&r, seed);
    }
}

#[test]
fn wishes_come_true() {
    for seed in 0..60 {
        let wish = Recipe {
            colours: vec!["azure".into(), "or".into()],
            charge: "lion_rampant".into(),
            shape: "flags".into(),
            style: "woodcut".into(),
            ..recipe("", (seed % 5) as f64 / 4.0)
        };
        let doc = generate(&wish, seed);
        assert_eq!(group_of(&doc.shape.kind), "Flags");
        assert_eq!(doc.style.kind, "woodcut");
        assert!(serde_json::to_string(&doc.coat).unwrap().contains("lion_rampant"), "{seed}");
        doc.coat.visit(&mut |c| {
            for i in c.parts.iter().flat_map(|p| p.fill.inks()) {
                assert!(wish.colours.contains(&i), "{seed} {i:?}");
            }
        });
    }
}

#[test]
fn settings_matter() {
    let layers = |c: f64| -> usize {
        THEMES.iter().flat_map(|t| (0..6).map(move |s| (t.id, s))).map(|(t, s)| {
            let mut n = 0;
            generate(&recipe(t, c), s).coat.visit(&mut |c| n += c.layers.len());
            n
        }).sum()
    };
    let (plain, rich) = (layers(0.0), layers(1.0));
    assert!(rich as f64 > plain as f64 * 1.45, "{plain} {rich}");

    let (mut dressed, mut bold) = (0, 0);
    for seed in 0..80 {
        let r = Recipe { achievement: true, ..recipe("medieval_knight", 0.5) };
        dressed += (generate(&r, seed).achievement != Achievement::default()) as usize;
        let free = generate(&Recipe { strict: false, ..recipe("", 0.5) }, seed);
        bold += (free.coat != generate(&recipe("", 0.5), seed).coat) as usize;
        assert_eq!(generate(&recipe("", 0.5), seed).achievement, Achievement::default());
        assert!(!lint::check(&free).iter().any(|f| f.rule == "faint" && f.severity == lint::Severity::Warning), "{seed} {:?}", faults(&free));
    }
    assert_eq!(dressed, 80);
    assert!(bold > 25, "{bold}");
}

#[test]
fn variations_differ_and_stay_sound() {
    let mut same = 0;
    for (i, t) in THEMES.iter().enumerate() {
        let doc = generate(&Recipe { achievement: i % 2 == 0, ..recipe(t.id, 0.5) }, 3);
        for seed in 0..5 {
            let amount = seed as f64 / 4.0;
            let v = vary(&doc, seed, amount);
            assert_eq!(v, vary(&doc, seed, amount));
            assert!(clashes(&v) <= clashes(&doc), "{} {seed}: {:?}", t.id, faults(&v));
            same += (v.coat == doc.coat && v.shape == doc.shape && v.style == doc.style && v.achievement == doc.achievement) as usize;
            let c = recolour(&doc, seed);
            assert_eq!(c.coat.layers.len(), doc.coat.layers.len());
            assert!(clashes(&c) <= clashes(&doc), "{} {seed}", t.id);
        }
    }
    assert!(same < 4, "{same} variations changed nothing");
    // Designs that are hard to vary must not break it.
    vary(&Document::default(), 1, f64::NAN);
    let odd = Document { coat: Coat::divided("no such", vec![]).with(Layer::charge("nothing", "or")), ..Default::default() };
    vary(&odd, 1, 1.0);
}

#[test]
fn hardly_any_charge_is_lost_in_the_design() {
    let (mut all, mut small) = (0, 0);
    for t in THEMES {
        for seed in 0..6 {
            let doc = generate(&Recipe { theme: t.id.into(), strict: true, complexity: 0.7, ..Default::default() }, seed);
            all += 1;
            small += usize::from(specks(&doc) > 0);
        }
    }
    assert!(small * 50 < all, "{small} of {all}");
}
