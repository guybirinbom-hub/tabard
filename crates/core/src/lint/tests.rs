use super::*;

fn flag(coat: Coat) -> Document {
    let mut d = Document::flag("Test", 1.5, coat);
    d.assign_ids();
    d
}

fn shield(coat: Coat) -> Document {
    let mut d = Document::new("Test", "heater", coat);
    d.assign_ids();
    d
}

fn rules(d: &Document) -> Vec<&'static str> {
    check(d).iter().map(|f| f.rule).collect()
}

/// The finding of one rule, after making sure that its repair removes it.
fn mended(d: &Document, rule: &str) -> Document {
    let found = check(d);
    let f = found.iter().find(|f| f.rule == rule).unwrap_or_else(|| panic!("{rule} not found in {:?}", rules(d)));
    let mut out = d.clone();
    assert!(apply(&mut out, f.fix.as_ref().unwrap_or_else(|| panic!("{rule} has no fix"))), "{rule}");
    let left: Vec<_> = check(&out).into_iter().filter(|x| x.rule == rule && x.layer == f.layer).collect();
    assert!(left.is_empty(), "{rule} still there: {left:?}");
    out
}

fn lion(ink: &str) -> Layer {
    Layer::charge("lion_rampant", ink).at(0.5, 0.5, 0.8)
}

#[test]
fn good_arms_need_no_advice() {
    let good = [
        Coat::plain("azure").with(lion("or")),
        Coat::plain("gules").with(Layer::ordinary("fess", "argent")).with(Layer::charge("mullet", "gules").at(0.5, 0.47, 0.2)),
        // Party of a metal and a colour carries both.
        Coat::divided("per_pale", vec!["or".into(), "azure".into()]).with(lion("gules")),
        // Furs count as either.
        Coat::plain(Fill::pattern("ermine", "argent", "sable")).with(Layer::ordinary("bend", "gules")),
        Coat::plain(Fill::pattern("vair", "argent", "azure")).with(Layer::ordinary("fess", "gules")),
        // A white edge holds red apart from blue.
        Coat::plain("azure").with(Layer::ordinary("cross", "gules").ord(|o| o.edge = Stroke { ink: "argent".into(), width: 0.02 })),
        Coat::divided("per_pale", vec!["or".into(), "azure".into()]).with(lion("or").grp(|g| g.counterchanged = true)),
        Coat::plain("vert").with(Layer::charge("oak", "vert").at(0.5, 0.5, 0.8).grp(|g| g.proper = true)),
    ];
    for (i, c) in good.into_iter().enumerate() {
        let d = shield(c);
        let bad: Vec<_> = check(&d).into_iter().filter(|f| f.severity == Severity::Warning).collect();
        assert!(bad.is_empty(), "{i}: {bad:?}");
    }
}

#[test]
fn rule_of_tincture_and_its_exceptions() {
    let d = shield(Coat::plain("azure").with(lion("gules")));
    let f = &check(&d)[0];
    assert_eq!((f.rule, f.severity, f.layer), ("tincture", Severity::Warning, Some(d.coat.layers[0].id)));
    assert!(f.title.contains("red on blue"), "{}", f.title);
    mended(&d, "tincture");
    mended(&shield(Coat::plain("or").with(lion("argent"))), "tincture");
    // Chiefs and borders are only mentioned.
    let d = shield(Coat::plain("azure").with(Layer::ordinary("chief", "gules")).with(Layer::charge("mullet", "or").at(0.5, 0.6, 0.4)));
    assert_eq!(check(&d).iter().map(|f| (f.rule, f.severity)).collect::<Vec<_>>(), [("tincture", Severity::Info)]);
    // A charge on an ordinary is judged against the ordinary, not the field.
    let d = shield(Coat::plain("azure").with(Layer::ordinary("fess", "or").ord(|o| o.size = 1.5)).with(Layer::charge("mullet", "azure").at(0.5, 0.46, 0.25)));
    assert_eq!(rules(&d), Vec::<&str>::new());
}

#[test]
fn custom_colours_are_judged_by_brightness() {
    assert!(rules(&shield(Coat::plain("#203040").with(lion("#304050")))).contains(&"faint"));
    assert!(rules(&shield(Coat::plain("#203040").with(lion("#f0e0a0")))).is_empty());
    mended(&shield(Coat::plain("#203040").with(lion("#304050"))), "faint");
}

#[test]
fn nested_coats_are_checked_too() {
    let mut c = Coat::divided("quarterly", vec!["gules".into(), "argent".into()]);
    c.parts[0].coat = Some(Box::new(Coat::plain("azure").with(lion("sable"))));
    let d = shield(c.with(Layer::inset("heater", Coat::plain("or").with(lion("argent")))));
    let paths: Vec<_> = check(&d).into_iter().filter(|f| f.rule == "tincture").map(|f| f.coat).collect();
    assert_eq!(paths.len(), 2, "{paths:?}");
    assert!(paths.contains(&vec![CoatStep::Part(0)]));
    mended(&d, "tincture");
}

#[test]
fn flags_are_to_be_read_from_afar() {
    let coat = Coat::plain("azure")
        .with(Layer::text("NATION", "or").at(0.5, 0.8, 0.1))
        .with(Layer::charge("eagle", "argent").at(0.3, 0.4, 0.04))
        .with(lion("or").grp(|g| g.transform.flip_x = true));
    let d = flag(coat.clone());
    for rule in ["text_on_flag", "small", "facing"] {
        mended(&d, rule);
    }
    let on_shield = rules(&shield(coat));
    assert!(!on_shield.contains(&"text_on_flag") && !on_shield.contains(&"facing"), "{on_shield:?}");
    let rainbow = ["gules", "orange", "or", "vert", "azure", "purpure"].map(Fill::from).to_vec();
    assert!(rules(&flag(Coat::striped("barry", 6, rainbow))).contains(&"many_colours"));
}

#[test]
fn slips_of_the_hand() {
    let lost = |l: Layer| shield(Coat::plain("azure").with(l));
    mended(&lost(lion("or").at(1.6, 0.5, 0.3)), "cut_off");
    mended(&lost(lion("or").at(0.9, 0.5, 0.6)), "cut_off");
    mended(&lost(lion("or").at(0.512, 0.4, 0.6)), "off_centre");
    mended(&lost(lion("or").grp(|g| g.transform.rotate = 1.2)), "tilted");
    mended(&lost(Layer::text("  ", "or")), "empty_text");
    mended(&lost(Layer::charge("custom:gone", "or")), "missing_art");
    assert!(rules(&lost(Layer::text("A漢", "or").txt(|t| t.font = "cinzel".into()))).contains(&"glyphs"));
    mended(&lost(Layer::text("A漢 b", "or")), "glyphs");
    assert!(!rules(&lost(Layer::text("Hello, world! 1066", "or").txt(|t| t.font = "futhark".into()))).contains(&"glyphs"));
    assert_eq!(without("one 😀 two\n😀three  four", &['😀']), "one two\nthree  four");
    mended(&lost(Layer::charge("mullet", "or").at(0.5, 0.5, 0.6).grp(|g| g.arrangement = Arrangement::of("flanking", 3))), "count");
    let mut hidden = lost(lion("or"));
    hidden.coat.layers[0].visible = false;
    mended(&hidden, "hidden");
    let covered = shield(Coat::plain("azure").with(Layer::charge("mullet", "or").at(0.5, 0.15, 0.1)).with(Layer::ordinary("chief", "argent")));
    mended(&covered, "covered");
    mended(&shield(Coat::plain("azure").with(lion("or")).with(lion("or"))), "double");
    let mut motto = lost(lion("or"));
    motto.achievement.motto = Some(Motto { text: " ".into(), ..Default::default() });
    let done = mended(&motto, "empty_text");
    assert!(done.achievement.motto.is_none());
}

#[test]
fn colour_blindness() {
    let d = shield(Coat::divided("per_pale", vec!["#a03a2a".into(), "#50702a".into()]));
    assert!(rules(&d).contains(&"colour_blind"), "{:?}", rules(&d));
    assert!(!rules(&shield(Coat::divided("per_pale", vec!["azure".into(), "or".into()]))).contains(&"colour_blind"));
}

/// Flags and arms that everybody calls good are the measure: advice against them would be wrong.
#[test]
fn famous_designs_pass() {
    let bands = |kind: &str, inks: &[&str]| Coat::divided(kind, inks.iter().map(|i| Fill::from(*i)).collect());
    let ord = |kind: &str, ink: &str, size: f64| Layer::ordinary(kind, ink).ord(|o| o.size = size);
    let edged = |l: Layer, ink: &str| l.ord(|o| o.edge = Stroke { ink: ink.into(), width: 0.05 });
    let mut stars = Coat::striped("canton_stripes", 13, vec!["azure".into(), "gules".into(), "argent".into()]);
    stars.layers.push(Layer::charge("mullet", "argent").at(0.2, 0.27, 0.45).grp(|g| g.arrangement = Arrangement::of("star_field", 50)));
    let flags = [
        ("France", bands("tierced_per_pale", &["azure", "argent", "gules"])),
        ("Germany", bands("tierced_per_fess", &["sable", "gules", "or"])),
        ("Italy", bands("tierced_per_pale", &["vert", "argent", "gules"])),
        ("Ukraine", bands("per_fess", &["azure", "or"])),
        ("Denmark", Coat::plain("gules").with(ord("nordic_cross", "argent", 1.0))),
        ("Norway", Coat::plain("gules").with(edged(ord("nordic_cross", "azure", 0.8), "argent"))),
        ("Switzerland", Coat::plain("gules").with(Layer::charge("cross_couped", "argent").at(0.5, 0.5, 0.6))),
        ("Japan", Coat::plain("argent").with(ord("sun_disc", "gules", 1.0))),
        ("Bangladesh", Coat::plain("vert").with(ord("sun_disc", "gules", 1.0).ord(|o| o.offset.0 = -0.08))),
        ("Scotland", Coat::plain("azure").with(ord("saltire", "argent", 1.0))),
        ("Botswana", Coat::plain("celeste").with(edged(ord("fess", "sable", 0.7), "argent"))),
        ("United States", stars),
    ];
    let warned = |d: &Document| check(d).into_iter().filter(|f| f.severity == Severity::Warning).collect::<Vec<_>>();
    for (name, coat) in flags {
        let found = warned(&flag(coat));
        assert!(name == "Bangladesh" || found.is_empty(), "{name}: {found:?}");
    }
    let arms = [
        ("England", Coat::plain("gules").with(Layer::charge("lion_passant_guardant", "or").at(0.5, 0.45, 0.7).grp(|g| g.arrangement = Arrangement::of("in_pale", 3)))),
        ("Bohemia", Coat::plain("gules").with(lion("argent"))),
        ("Bavaria", Coat::striped("fusily_bendy", 7, vec!["argent".into(), "azure".into()])),
        ("Austria", Coat::plain("gules").with(ord("fess", "argent", 1.0))),
        ("Castile and Leon", bands("quarterly", &["gules", "argent"])),
        ("Scrope", Coat::plain("azure").with(ord("bend", "or", 1.0))),
    ];
    for (name, coat) in arms {
        let found = warned(&shield(coat));
        assert!(found.is_empty(), "{name}: {found:?}");
    }
}

#[test]
fn every_finding_explains_itself() {
    for r in RULES {
        assert!(!r.1.is_empty() && r.2.len() > 30);
        assert_eq!(rule_name(r.0), r.1);
    }
    let odd = shield(Coat::divided("nothing", vec![]).with(Layer::charge("nothing", "or").at(f64::NAN, 7.0, -3.0)).with(Layer::ordinary("nothing", "or")));
    check(&odd).iter().for_each(|f| assert!(!f.why.is_empty() && !f.title.is_empty()));
}

#[test]
fn keys_outlive_new_layer_numbers() {
    let mut a = shield(Coat::plain("azure").with(Layer::charge("lion_rampant", "gules")).with(Layer::charge("star", "gules").at(0.2, 0.2, 0.2)));
    a.assign_ids();
    let keys = |d: &Document| check(d).iter().map(Finding::key).collect::<Vec<_>>();
    let before = keys(&a);
    assert!(!before.is_empty() && before.iter().collect::<std::collections::HashSet<_>>().len() == before.len(), "{before:?}");
    a.coat.layers.iter_mut().for_each(|l| l.id += 40);
    assert_eq!(keys(&a), before);
    a.name = "Another".into();
    assert_ne!(keys(&a), before);
}

#[test]
fn far_away_things_do_no_harm() {
    let mut d = shield(Coat::plain("azure").with(Layer::ordinary("bend", "or")));
    let mut far = Drawing { figure: Figure::Path { points: vec![(0.0, -0.5), (0.4, 0.5), (-1e9, 1e300)], closed: true, smooth: true }, ..Drawing::default() };
    far.transform.stretch = -1e300;
    d.coat.layers.push(Layer::new(LayerKind::Drawing(far)));
    d.background.margin = f64::NAN;
    check(&d);
    let out = crate::render(&d, &crate::RenderOptions::default());
    assert!(out.view.width() > 900.0 && !out.svg.contains("NaN"));
}
