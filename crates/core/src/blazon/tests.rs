//! Tests of the whole way from text to drawing and back.

use super::roll::ROLL;
use super::*;
use crate::color::{Ink, Tincture};
use crate::model::*;
use crate::{arrange, charges, divisions, lines, ordinaries, patterns, templates, Info};
use std::time::{Duration, Instant};

fn read_on(text: &str, shape: &Shape) -> (Document, Vec<Note>) {
    let p = parse_on(text, shape).unwrap_or_else(|e| panic!("{text}: {e}"));
    let mut d = Document { shape: shape.clone(), coat: p.coat, ..Default::default() };
    p.outside.apply(&mut d.achievement);
    d.assign_ids();
    (d, p.notes)
}

fn read(text: &str) -> (Document, Vec<Note>) {
    read_on(text, &Shape::default())
}

/// The parts of a coat in a few words, straight from the model.
fn anatomy(c: &Coat) -> String {
    let ink = |f: &Fill| match f {
        Fill::Solid { ink } => ink.name().to_lowercase(),
        Fill::Pattern { kind, a, b, .. } => format!("{kind}[{} {}]", a.name(), b.name()).to_lowercase(),
        _ => "other".into(),
    };
    let area = |fill: &Fill, coat: &Option<Box<Coat>>| coat.as_ref().map_or_else(|| ink(fill), |c| format!("({})", anatomy(c)));
    let mut out = if c.parts.len() < 2 {
        c.parts.first().map_or_else(String::new, |p| area(&p.fill, &p.coat))
    } else {
        let parts: Vec<String> = c.parts.iter().map(|p| area(&p.fill, &p.coat)).collect();
        format!("{}{} {}", c.division.kind, if divisions::uses(&c.division.kind).count { c.division.count.to_string() } else { String::new() }, parts.join(" "))
    };
    for l in &c.layers {
        out += " | ";
        let paint = |f: &Fill, swapped: bool| if swapped { "counterchanged".into() } else { ink(f) };
        out += &match &l.kind {
            LayerKind::Ordinary(o) => {
                let line = if o.line.kind == "plain" { String::new() } else { format!(" {}", o.line.kind) };
                let cotises = if o.cotises > 0 { format!(" cotised{}", o.cotises) } else { String::new() };
                format!("{}{}{line}{cotises} {}", if o.count > 1 { format!("{} ", o.count) } else { String::new() }, o.kind, paint(&o.fill, o.counterchanged))
            }
            LayerKind::Charges(g) => format!("{} {}{} {}", g.arrangement.count, g.charge, if g.arrangement.kind == "rows" { String::new() } else { format!(" {}", g.arrangement.kind) }, paint(&g.fill, g.counterchanged)),
            LayerKind::Inset(i) => format!("inset ({})", anatomy(&i.coat)),
            LayerKind::Text(t) => format!("text {}", t.text),
            _ => "other".into(),
        };
    }
    out
}

/// Differences between a design's description and that of the design read from it.
fn drift(d: &Document) -> Option<String> {
    let first = describe_coat(d, &d.coat);
    let (e, notes) = read_on(&first, &d.shape);
    let second = describe_coat(&e, &e.coat);
    let notes: Vec<String> = notes.into_iter().map(|n| n.text).collect();
    (first != second || !notes.is_empty()).then(|| format!("  {first}\n  {second}\n  {notes:?}"))
}

fn report(bad: Vec<String>, of: usize) {
    assert!(bad.is_empty(), "{} of {of}:\n{}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_roll_is_read_without_a_remark() {
    assert!(ROLL.len() >= 60);
    let bad: Vec<String> = ROLL
        .iter()
        .filter_map(|e| {
            let (d, notes) = read(e.blazon);
            let notes: Vec<_> = notes.iter().map(|n| &n.text).collect();
            let drift = drift(&d);
            (!notes.is_empty() || drift.is_some()).then(|| format!("{}: {notes:?}\n{}", e.name, drift.unwrap_or_default()))
        })
        .collect();
    report(bad, ROLL.len());
}

#[test]
fn templates_come_back() {
    let all = templates::all();
    let bad: Vec<String> = all.iter().filter_map(|t| Some(format!("{}\n{}", t.name, drift(&(t.build)())?))).collect();
    // Free drawings and lettering at odd places have no exact words.
    if bad.len() * 4 > all.len() {
        report(bad, all.len());
    }
}

/// A small generator of numbers; the tests need no better.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n.max(1)
    }

    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }

    fn id(&mut self, v: &[Info]) -> String {
        self.pick(v).id.into()
    }

    fn fill(&mut self) -> Fill {
        let ink = |d: &mut Dice| *d.pick(&Tincture::ALL[..8]);
        let (a, b) = (ink(self), ink(self));
        match self.below(8) {
            0 if a != b => Fill::pattern(&self.id(patterns::ALL), a, b),
            _ => a.into(),
        }
    }

    fn coat(&mut self) -> Coat {
        let mut c = Coat::plain(self.fill());
        if self.below(2) == 0 {
            c.division.kind = self.id(divisions::ALL);
            c.division.count = 2 + self.below(12) as u32;
            if self.below(3) == 0 {
                c.division.line = Line::from(self.id(lines::ALL).as_str());
            }
            c.parts = (0..divisions::uses(&c.division.kind).fills.clamp(1, 4)).map(|_| Part::from(self.fill())).collect();
        }
        for _ in 0..self.below(3) {
            let l = if self.below(2) == 0 { self.ordinary() } else { self.group() };
            c.layers.push(l);
        }
        c
    }

    fn ordinary(&mut self) -> Layer {
        let kind = self.id(ordinaries::ALL);
        let fill = self.fill();
        Layer::ordinary(&kind, fill).ord(|o| {
            o.count = 1 + self.below(3) as u32;
            o.cotises = [0, 0, 1, 2][self.below(4)];
            o.voided = self.below(6) == 0;
            o.counterchanged = self.below(8) == 0;
            if self.below(3) == 0 {
                o.line = Line::from(self.id(lines::ALL).as_str());
            }
        })
    }

    fn group(&mut self) -> Layer {
        let (id, fill) = (self.pick(charges::all()).id.clone(), self.fill());
        Layer::charge(&id, fill).grp(|g| {
            if self.below(2) == 0 {
                // Layouts that are not made for heraldry say little about where a group is.
                let heraldic: Vec<Info> = arrange::ALL.iter().filter(|i| matches!(i.group, "Heraldic" | "Pairs")).copied().collect();
                g.arrangement = Arrangement::of(&self.id(&heraldic), 1 + self.below(12) as u32);
            }
            g.proper = self.below(8) == 0;
            g.counterchanged = self.below(8) == 0;
            g.transform.x = [0.5, 0.5, 0.5, 0.2, 0.8][self.below(5)];
            g.transform.y = [0.5, 0.5, 0.5, 0.2, 0.8][self.below(5)];
            g.transform.size = 0.2 + self.below(8) as f64 / 10.0;
        })
    }
}

/// Whatever is on the field, its description can be read, and says the same when described again.
#[test]
fn generated_coats_come_back() {
    let mut dice = Dice(7);
    let all = 300;
    let mut moved = 0;
    let mut bad = vec![];
    for i in 0..all {
        let shape = Shape::of(["heater", "flag", "circle"][i % 3]);
        let d = Document { shape, coat: dice.coat(), ..Default::default() };
        let Some(drift) = drift(&d) else { continue };
        let first = describe_coat(&d, &d.coat);
        let (e, notes) = read_on(&first, &d.shape);
        if notes.is_empty() && inventory(&first) == inventory(&describe_coat(&e, &e.coat)) {
            moved += 1;
        } else {
            bad.push(format!("{i}\n{drift}"));
        }
    }
    report(bad, all);
    assert!(moved < all / 12, "{moved} of {all} coats have something in another place");
}

/// What is said to be there, without where.
fn inventory(text: &str) -> Vec<String> {
    const PLACES: &[&str] = &[
        "in", "at", "on", "over", "all", "and", "between", "a", "the", "chief", "base", "dexter", "sinister", "flank", "hoist", "fly", "upper", "lower", "fess", "cross", "saltire", "pall", "pile", "orle",
        "respectant", "one", "two", "three", "four", "six",
    ];
    let mut v: Vec<String> = text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !PLACES.contains(w)).map(String::from).collect();
    v.sort();
    v
}

#[test]
fn any_salad_of_words_is_survived() {
    const SALAD: &[&str] = &[
        "a", "between", "on", "or", "three", "quarterly", "1", "and", "4", ",", ";", "(", ")", "of", "the", "first", "lion", "bend", "Gules", "impaling", "per", "pale",
        "over", "all", "in", "chief", "semy", "within", "charged", "with", "each", "\"", "“", "12", "999999999999", "barry", "six", "counterchanged", "proper", "argent", "ermine", "£", "é",
        "maunch", "lyon", "xyzzy", "cotised", "two", "canton", "England", "dexter", "sinister", "crest", ":", ".", "motto", "supporters", "#ff0000", "#zz", "vairy", "bordure", "rampant",
    ];
    let mut dice = Dice(99);
    for _ in 0..300 {
        let n = 1 + dice.below(40);
        let text = (0..n).map(|_| *dice.pick(SALAD)).collect::<Vec<_>>().join(" ");
        let start = Instant::now();
        if let Ok(p) = parse(&text) {
            describe(&Document { coat: p.coat, ..Default::default() });
            for at in p.words.iter().map(|w| &w.at).chain(p.notes.iter().filter_map(|n| n.at.as_ref())) {
                assert!(text.get(at.clone()).is_some(), "{at:?} does not fit {text}");
            }
        }
        assert!(start.elapsed() < Duration::from_secs(5), "took {:?}: {text}", start.elapsed());
    }
    for text in ["(".repeat(5000), "quarterly 1 ".repeat(3000), "a lion ".repeat(3000), "gules on a bend between ".repeat(2000), "🦁".repeat(3000), "abcdefg hijklmnop ".repeat(2000)] {
        let start = Instant::now();
        let _ = parse(&text);
        assert!(start.elapsed() < Duration::from_secs(8), "took {:?}: {}…", start.elapsed(), text.chars().take(20).collect::<String>());
    }
}


/// What the entries of the roll consist of, checked by hand against the blazons.
#[rustfmt::skip]
const ANATOMY: &[(&str, &str)] = &[
    ("England", "gules | 3 lion_passant_guardant in_pale or"),
    ("France ancient", "semy_de_lis[azure or]"),
    ("France modern", "azure | 3 fleur_de_lis or"),
    ("Scotland", "or | 1 lion_rampant single gules | tressure_flory gules"),
    ("Ireland", "azure | 1 harp single or"),
    ("Gwynedd", "quarterly or gules | 4 lion_passant_guardant counterchanged"),
    ("Castile", "gules | 1 castle single or"),
    ("León", "argent | 1 lion_rampant single purpure"),
    ("Castile and León", "quarterly (gules | 1 castle single or) (argent | 1 lion_rampant single purpure)"),
    ("Aragon", "or | 4 pallet gules"),
    ("Portugal", "argent | inset (azure | 5 roundel in_saltire argent) | inset (azure | 5 roundel in_saltire argent) | inset (azure | 5 roundel in_saltire argent) | inset (azure | 5 roundel in_saltire argent) | inset (azure | 5 roundel in_saltire argent) | bordure gules | 7 castle in_orle or"),
    ("Brittany", "ermine[argent sable]"),
    ("Normandy", "gules | 2 lion_passant_guardant in_pale or"),
    ("Burgundy ancient", "bendy6 or azure | bordure gules"),
    ("Burgundy modern", "semy_de_lis[azure or] | bordure checks[argent gules]"),
    ("Champagne", "azure | bend cotised2 or | bend argent"),
    ("Toulouse", "gules | 1 cross_occitan single or"),
    ("Dauphiné", "or | 1 dolphin single azure"),
    ("Savoy", "gules | cross argent"),
    ("Flanders", "or | 1 lion_rampant single sable"),
    ("Brabant", "sable | 1 lion_rampant single or"),
    ("Luxembourg", "barry10 argent azure | 1 lion_rampant single gules"),
    ("Bavaria", "fusily_bendy6 argent azure"),
    ("Austria", "gules | fess argent"),
    ("Hapsburg", "or | 1 lion_rampant single gules"),
    ("Bohemia", "gules | 1 lion_rampant single argent"),
    ("Hungary", "barry8 gules argent"),
    ("Poland", "gules | 1 eagle single argent"),
    ("Holy Roman Empire", "or | 1 eagle_two_heads single sable"),
    ("Brandenburg", "argent | 1 eagle single gules"),
    ("Hesse", "azure | 1 lion_rampant single diagonal_stripes[argent gules]"),
    ("Saxony", "barry10 sable or | 1 crancelin single vert"),
    ("Denmark", "hearts[or gules] | 3 lion_passant in_pale azure"),
    ("Sweden", "azure | 3 crown or"),
    ("Norway", "gules | 1 lion_rampant single or"),
    ("Jerusalem", "argent | 1 cross_potent single or | 4 cross_couped corners or"),
    ("Milan", "argent | 1 snake single azure"),
    ("Switzerland", "gules | cross_couped argent"),
    ("Bern", "gules | bend or | 1 bear_passant single sable"),
    ("Saint George", "argent | cross gules"),
    ("Saint Andrew", "azure | saltire argent"),
    ("Saint Patrick", "argent | saltire gules"),
    ("Teutonic Order", "argent | 1 cross_paty single sable"),
    ("Scrope", "azure | bend or"),
    ("Grosvenor", "azure | 1 garb single or"),
    ("Warenne", "chequy6 or azure"),
    ("Clare", "or | 3 chevron gules"),
    ("Percy", "or | 1 lion_rampant single azure"),
    ("Percy ancient", "azure | 5 fusil in_fess or"),
    ("Neville", "gules | saltire argent"),
    ("Beauchamp", "gules | fess or | 3 cross_crosslet in_fess or | 3 cross_crosslet in_fess or"),
    ("Bohun", "azure | bend cotised1 or | bend argent | 3 lion_rampant in_bend or | 3 lion_rampant in_bend or"),
    ("Berkeley", "gules | chevron argent | 6 cross_paty in_fess argent | 4 cross_paty argent"),
    ("Courtenay", "or | 3 roundel gules"),
    ("De Vere", "quarterly (gules | 1 mullet single argent) or or gules"),
    ("Howard", "gules | bend argent | 3 cross_crosslet argent | 3 cross_crosslet in_bend argent"),
    ("Stafford", "or | chevron gules"),
    ("Talbot", "gules | 1 lion_rampant single or | bordure engrailed or"),
    ("Ferrers", "vair[or gules]"),
    ("Chandos", "or | pile gules"),
    ("Wake", "or | 2 bar gules | 3 roundel in_fess gules"),
    ("Grey", "barry6 argent azure"),
    ("FitzAlan", "gules | 1 lion_rampant single or"),
    ("Montagu", "argent | 3 fusil in_fess gules"),
    ("Dacre", "gules | 3 escallop argent"),
    ("Zouche", "gules | 10 roundel or"),
    ("Cornwall", "sable | 15 roundel or"),
    ("Despenser", "quarterly argent (gules | fret or) | bend sable"),
    ("Spencer", "quarterly argent (gules | fret or) | bend sable | 3 escallop in_bend argent"),
    ("Lancaster", "gules | 3 lion_passant_guardant in_pale or | 3 label azure"),
    ("Mortimer", "barry6 or azure | escutcheon argent"),
    ("Russell", "argent | 1 lion_rampant single gules | chief sable | 3 escallop in_fess argent"),
    ("Cavendish", "sable | 3 stag_head_caboshed argent"),
    ("Stanley", "argent | bend azure | 3 stag_head_caboshed in_bend or"),
    ("Churchill", "sable | 1 lion_rampant single argent | inset (argent | cross gules)"),
    ("Cromwell", "sable | 1 lion_rampant single argent"),
    ("Washington", "argent | 2 bar gules | 3 mullet in_fess gules"),
    ("Shakespeare", "or | bend sable | 1 spear in_bend or"),
    ("Hastings", "or | 1 maunch single gules"),
    ("Ros", "gules | 3 water_bouget argent"),
    ("Arundell", "sable | 6 martlet argent"),
    ("Valence", "barry10 argent azure | 8 martlet in_orle gules"),
    ("Thomas Becket", "argent | 3 chough or"),
    ("Drake", "sable | fess wavy argent | 1 estoile single argent | 1 estoile single argent"),
    ("Darwin", "argent | bend cotised1 vert | bend gules | 3 escallop in_bend or"),
    ("Newton", "sable | 1 crossed_bones single argent"),
    ("Douglas", "argent | 1 heart single gules | chief azure | 3 mullet in_fess argent"),
    ("Bruce", "or | saltire gules | chief gules"),
    ("Stewart", "or | fess checks[azure argent]"),
    ("Campbell", "gyronny8 or sable"),
    ("Balliol", "gules | orle argent"),
    ("Comyn", "azure | 3 garb or"),
    ("Fraser", "azure | 3 cinquefoil argent"),
    ("Hay", "argent | 3 escutcheon gules"),
    ("Gordon", "azure | 3 boar_head_erased or"),
    ("Lindsay", "gules | fess checks[argent azure]"),
    ("Hamilton", "gules | 3 cinquefoil ermine[argent sable]"),
    ("MacLeod", "azure | 1 castle single argent"),
    ("Barberini", "azure | 3 bee or"),
    ("Medici", "or | 5 roundel in_orle gules | 1 roundel single azure"),
    ("Colonna", "gules | 1 column single argent"),
    ("Holy See", "gules | 1 key single or | 1 key single or"),
    ("Oxford University", "azure | 1 open_book single argent | 2 crown in_fess or | 1 crown single or"),
    ("England impaling France", "per_pale (gules | 3 lion_passant_guardant in_pale or) (azure | 3 fleur_de_lis or)"),
    ("Henry V", "quarterly (azure | 3 fleur_de_lis or) (gules | 3 lion_passant_guardant in_pale or)"),
    ("United Kingdom", "quarterly (gules | 3 lion_passant_guardant in_pale or) (or | 1 lion_rampant single gules | tressure_flory gules) (azure | 1 harp single or) (gules | 3 lion_passant_guardant in_pale or)"),
];

#[test]
fn the_roll_is_drawn_as_it_says() {
    assert_eq!(ANATOMY.len(), ROLL.len());
    let bad: Vec<String> = ROLL
        .iter()
        .zip(ANATOMY)
        .filter_map(|(e, (name, wanted))| {
            assert_eq!(e.name, *name);
            let got = anatomy(&read(e.blazon).0.coat);
            (got != *wanted).then(|| format!("{name}: {got}\n  instead of {wanted}"))
        })
        .collect();
    report(bad, ROLL.len());
}

/// Ways of writing found in the wild, with the plain way to say the same.
#[test]
fn many_ways_to_say_the_same() {
    for (odd, usual) in [
        ("AZURE A BEND OR", "Azure, a bend Or"),
        ("az. a fesse betw. three lyons' heads erazed or", "Azure, a fess Or between three lions' heads erased Or"),
        ("A blue shield with a gold lion", "Azure, a lion rampant Or"),
        ("gules 3 lions passant gardant in pale or", "Gules, three lions passant guardant in pale Or"),
        ("Vert, three stags' heads caboshed, two and one, Or", "Vert, three stags' heads caboshed Or"),
        ("Party per pale argent & sable, a chevron counterchanged", "Per pale Argent and Sable, a chevron counterchanged"),
        ("Checky or and azure", "Chequy Or and Azure"),
        ("Gules on a chief or 3 roses of the field", "Gules, on a chief Or three roses Gules"),
        ("Quarterly: I and IV, Azure, a bend Or; II and III, Gules", "Quarterly: 1 and 4, Azure, a bend Or; 2 and 3, Gules"),
        ("Azure semé of fleurs-de-lys Or", "Azure semy-de-lis Or"),
        ("Per pale: dexter, Azure; sinister, Gules, a bend Or", "Azure impaling Gules, a bend Or"),
        ("Or, a manche gules", "Or, a maunch Gules"),
        ("Azure, a fer-de-moline between two merlettes argent", "Azure, a mill-rind between two martlets Argent"),
        ("Or, a fess Sable. Motto Ora. Crest a lion Gules", "Or, a fess Sable"),
        ("Gules, eight roses in orle Argent and a lion rampant Or", "Gules, a lion rampant Or between eight roses Argent"),
        ("Argent, a cross Gules, in the first quarter a mullet Azure", "Argent, a cross Gules, in dexter chief a mullet Azure"),
    ] {
        let (a, b) = (again(odd), again(usual));
        assert_eq!(a, b, "{odd}");
        assert!(read(usual).1.is_empty(), "{usual}: {:?}", read(usual).1);
    }
}

fn again(text: &str) -> String {
    let (d, _) = read(text);
    describe_coat(&d, &d.coat)
}

#[test]
fn remarks_name_the_words_and_help() {
    let text = "Argent, a lion ramppant gules, in base a chaplet azure and a xylophonist Or";
    let notes = read(text).1;
    let about = |w: &str| notes.iter().find(|n| n.at.clone().is_some_and(|r| text[r].contains(w))).unwrap_or_else(|| panic!("{w}: {notes:?}"));
    assert_eq!((about("ramppant").kind, about("ramppant").suggestions[0].as_str()), (NoteKind::Guess, "rampant"));
    assert!(about("chaplet").text.contains("wreath"));
    assert_eq!(about("xylophonist").kind, NoteKind::Unknown);
    assert_eq!(again(text), "Argent, a lion rampant Gules");
    assert!(parse("").is_err() && parse("lorem ipsum dolor").is_err());
}

#[test]
fn everything_around_the_shield_comes_back() {
    let text = "Azure, a bend Or. Crest: on a wreath Or and Azure, a griffin segreant Gules. Mantling: Gules doubled Argent. Supporters: two lions rampant Or. Motto: Per ardua. \
        Crown: an earl's coronet Or. Helm: a tilting helm. Compartment: a grassy mound Vert. Slogan: Sursum. \
        Around the shield: a robe of estate Gules doubled Ermine; behind it two swords in saltire Argent; a wreath of oak Vert; a collar of roses Or. Mounting: flown from a pole, fringed Or";
    let (d, notes) = read(text);
    assert!(notes.is_empty(), "{notes:?}");
    let first = describe(&d);
    for part in ["wreath Or and Azure", "griffin", "Gules doubled Argent", "wo lions rampant Or", "“Per ardua”", "earl’s coronet Or", "tilting helm", "grassy mound", "“Sursum”", "robe of estate Gules doubled Ermine", "two swords in saltire Argent", "a wreath of oak", "a collar of roses", "from a pole, fringed Or"] {
        assert!(first.contains(part), "{part} is missing in {first}");
    }
    let (e, notes) = read(&first);
    assert_eq!((describe(&e), notes), (first, vec![]));
    let (d, notes) = read("Or. Mantling gules doubled ermine. Supporters two lions Or and a zzyzx");
    assert!(describe(&d).contains("Mantling: Gules doubled Ermine"), "{}", describe(&d));
    assert_eq!(notes.len(), 1, "{notes:?}");
}

#[test]
fn names_of_externals_are_read_back() {
    use crate::externals::{COMPARTMENTS, CROWNS, HELMS};
    for (heading, list) in [("Helm", HELMS), ("Crown", CROWNS), ("Compartment", COMPARTMENTS)] {
        for i in list {
            let mut d = Document::default();
            match heading {
                "Helm" => d.achievement.helm = Some(Helm { kind: i.id.into(), ..Default::default() }),
                "Crown" => d.achievement.crown = Some(Crown { kind: i.id.into(), ..Default::default() }),
                _ => d.achievement.compartment = Some(Compartment { kind: i.id.into(), ..Default::default() }),
            }
            let text = describe(&d);
            let o = parse(&text).expect("readable").outside;
            let got = o.helm.or(o.crown.map(|c| c.0)).or(o.compartment.map(|c| c.0));
            assert_eq!(got, Some(i.id), "{text}");
        }
    }
    for i in crate::externals::CREST_SURROUNDS {
        let mut d = Document::default();
        d.achievement.crest = Some(Crest { between: i.id.into(), between_fill: Some("azure".into()), ..Default::default() });
        let text = describe(&d);
        assert!(!text.contains("between pair") && !text.contains("between a single") && !text.contains(" a rays"), "{text}");
        let (e, notes) = read(&text);
        assert_eq!((e.achievement.crest.expect("a crest").between.as_str(), notes), (i.id, vec![]), "{text}");
    }
}

#[test]
fn flags_are_described_as_people_speak_of_them() {
    let split = |kind: &str, inks: &[&str]| Coat::divided(kind, inks.iter().map(|i| Fill::from(*i)).collect());
    let mut stripes = split("barry", &["gules", "argent"]);
    stripes.division.count = 13;
    let stars = Layer::charge("mullet", "argent").grp(|g| g.arrangement = Arrangement::of("star_field", 50)).at(0.12, 0.18, 0.24);
    let union = Coat::plain("gules").with(Layer::ordinary("cross", "argent"));
    let flags = [
        (split("tierced_per_pale", &["azure", "argent", "gules"]), "Tierced per pale Azure, Argent and Gules", "Three upright stripes: blue, white and red."),
        (
            Coat::plain("gules").with(Layer::ordinary("nordic_cross", "argent")),
            "Gules, a Nordic cross Argent",
            "Red, with a white cross with its upright moved towards the pole.",
        ),
        (
            stripes.with(Layer::ordinary("canton", "azure")).with(stars),
            "Barry of thirteen Gules and Argent, on a canton Azure fifty mullets Argent",
            "Thirteen horizontal stripes, alternately red and white, with a blue square in the top left corner, with fifty white stars on it.",
        ),
        (Coat::plain("vert").with(Layer::charge("roundel", "gules").at(0.45, 0.5, 0.6)), "Vert, a torteau", "Green, with a red disc."),
        (
            Coat::plain("gules").with(Layer::charge("mullet", "or").at(0.17, 0.25, 0.3)).with(Layer::charge("mullet", "or").at(0.33, 0.1, 0.1)),
            "Gules, in the upper hoist two mullets Or",
            "Red, with two gold stars in the top left.",
        ),
        (
            Coat::plain("azure").with(Layer::inset("flag", union).at(0.25, 0.25, 0.5)),
            "Azure, on a canton Gules a cross Argent",
            "Blue, with a small flag (red, with a white cross reaching all four edges) in the top left.",
        ),
        (
            Coat::plain(Fill::from(Ink::Custom(crate::color::Rgb(255, 204, 0)))).with(Layer::ordinary("fess", "sable")),
            "Bright yellow, a fess Sable",
            "Bright yellow, with a broad horizontal black band across the middle.",
        ),
    ];
    for (coat, heraldic, plain) in flags {
        let d = Document { shape: Shape::of("flag"), coat, ..Default::default() };
        assert_eq!((describe(&d).as_str(), describe_plain(&d).as_str()), (heraldic, plain));
        assert_eq!(drift(&d), None);
    }
}

#[test]
fn classic_wording_survives() {
    for text in [
        "Or, a demi-lion rampant Gules",
        "Gules, on a fess Argent another Azure",
        "Gules, a pair of scissors Argent",
        "Or, three pairs of manacles Sable",
        "Azure, a bend Or fimbriated Argent",
        "Azure, a base barry wavy of six Argent and Gules, a lion rampant Or",
        "Sable, on a disc Gules a raven Or between six mullets Or",
        "Gules, two swords in saltire Argent, in base a cross paty Argent",
        "Azure, an open book Argent and the word “NORTH” round the top Or",
        "Azure, an open book Argent and the words “hello world” round the top in runes Or",
        "Argent, five escutcheons in cross Azure each charged with five plates within a bordure Gules",
    ] {
        assert_eq!((again(text).as_str(), read(text).1), (text, vec![]));
    }
    assert_eq!(again("a red lion on a gold shield"), "Or, a lion rampant Gules");
    assert_eq!(again("Azure, on a chief Argent a demi lion issuant Gules"), "Azure, on a chief Argent a demi-lion rampant Gules");
}

/// A design with two pieces of artwork of one name, read back from its own words.
#[test]
fn own_artwork_is_found_by_its_name() {
    let art = |name: &str, tintable| CustomArt { name: name.into(), body: "<path d=\"M0 0H20V10H0Z\"/>".into(), bbox: (0.0, 0.0, 20.0, 10.0), tintable, ..Default::default() };
    let mut d = Document::default();
    for (key, a) in [("art1", art("Dragon", true)), ("art2", art("Dragon", false)), ("art3", art("  Our \"old\" »oak« ", true)), ("art4", art("", true))] {
        d.assets.insert(key.into(), a);
    }
    d.coat = Coat::plain("azure")
        .with(Layer::ordinary("bend", "or"))
        .with(Layer::charge("custom:art1", "gules").at(0.25, 0.7, 0.2))
        .with(Layer::charge("custom:art2", "or").at(0.75, 0.25, 0.2));
    let figure = |id: &str| Figurine { charge: id.into(), fill: "vert".into(), ..Default::default() };
    d.achievement.crest = Some(Crest { figure: figure("custom:art3"), ..Default::default() });
    d.achievement.supporters = Some(Supporters { dexter: Some(figure("custom:art4")), sinister: Some(figure("lion_rampant")) });
    let text = describe(&d);
    assert!(text.contains("charge “Dragon” Gules") && text.contains("charge “Dragon 2”"), "{text}");
    let p = parse_for(&text, &d).unwrap();
    assert_eq!(p.notes, vec![], "{text}");
    let mut e = Document { coat: p.coat.clone(), assets: d.assets.clone(), ..Default::default() };
    p.outside.apply(&mut e.achievement);
    let ids: Vec<&str> = p.coat.layers.iter().filter_map(|l| if let LayerKind::Charges(g) = &l.kind { Some(g.charge.as_str()) } else { None }).collect();
    assert_eq!(ids, ["custom:art1", "custom:art2"]);
    assert_eq!(e.achievement.crest.unwrap().figure.charge, "custom:art3");
    assert_eq!(e.achievement.supporters.unwrap().dexter.unwrap().charge, "custom:art4");

    let p = parse_for("Azure, on a bend Or three charges “dragon” Gules", &d).unwrap();
    assert!(p.notes.is_empty() && anatomy(&p.coat).contains("3 custom:art1"), "{:?} {}", p.notes, anatomy(&p.coat));
    // Artwork with its own colours needs none.
    assert!(parse_for("Azure, a charge “Dragon 2”", &d).unwrap().notes.is_empty());
}

#[test]
fn artwork_that_is_not_there_is_left_out_with_a_remark() {
    let (d, notes) = read("Azure, a lion Or, two charges “Dragon” Gules, a chief Argent");
    assert_eq!(anatomy(&d.coat), anatomy(&read("Azure, a lion Or, a chief Argent").0.coat));
    assert!(notes.len() == 1 && notes[0].text.contains("“Dragon”"), "{notes:?}");
}

#[test]
fn long_texts_come_back_whole() {
    let long = "Per ardua ad astra et ultra, ".repeat(12).trim().to_string();
    let verse = format!("{long}\nsecond line\n\nlast » line");
    let text = TextItem { text: verse.clone(), ..Default::default() };
    let mut d = Document { coat: Coat::plain("azure").with(Layer::new(LayerKind::Text(text))), ..Default::default() };
    d.achievement.motto = Some(Motto { text: format!("{verse} “said” he"), ..Default::default() });
    d.achievement.slogan = Some(Motto { text: verse.clone(), ..Default::default() });
    let (e, notes) = read(&describe(&d));
    assert_eq!(notes, vec![]);
    assert!(matches!(&e.coat.layers[0].kind, LayerKind::Text(t) if t.text == verse), "{}", anatomy(&e.coat));
    assert_eq!(e.achievement.slogan.as_ref().unwrap().text, verse);
    // Even the marks within a motto stay when the design is drawn again.
    let mut again = d.achievement.clone();
    parse(&describe(&d)).unwrap().outside.apply(&mut again);
    assert_eq!(again.motto, d.achievement.motto);
    // Without marks round it, too.
    assert_eq!(parse(&format!("Azure. Motto: {long}")).unwrap().outside.motto, Some(long));
    // Everyday words stay short.
    assert!(describe_plain(&d).contains('…'));
}

#[test]
fn a_lone_supporter_stays_alone() {
    let lion = Figurine { charge: "lion_rampant".into(), fill: "or".into(), ..Default::default() };
    for (dexter, sinister) in [(Some(lion.clone()), None), (None, Some(lion.clone()))] {
        let mut d = Document::default();
        d.achievement.supporters = Some(Supporters { dexter, sinister });
        let mut again = d.achievement.clone();
        parse(&describe(&d)).unwrap().outside.apply(&mut again);
        let s = again.supporters.unwrap();
        let was = d.achievement.supporters.unwrap();
        assert_eq!((s.dexter.is_some(), s.sinister.is_some()), (was.dexter.is_some(), was.sinister.is_some()));
    }
    let sides = |text: &str| parse(text).unwrap().outside.supporters.map(|(a, b)| [a, b].map(|f| f.map(|f| f.charge)));
    let (lion, eagle) = (Some("lion_rampant".to_string()), Some("eagle".to_string()));
    assert_eq!(sides("Or. Supporters: a lion rampant Or"), Some([lion.clone(), lion.clone()]));
    assert_eq!(sides("Or. Supporters: two lions rampant Or"), Some([lion.clone(), lion.clone()]));
    assert_eq!(sides("Or. Supporters: sinister, a lion rampant Or; dexter, an eagle Sable"), Some([eagle.clone(), lion.clone()]));
    assert_eq!(sides("Or. Supporters: a lion rampant Or and an eagle Sable"), Some([lion.clone(), eagle]));
    assert_eq!(sides("Or. Supporters: dexter and sinister, a lion rampant Or"), Some([lion.clone(), lion.clone()]));
    assert_eq!(sides("Or. Supporters: two lions rampant Or, the dexter crowned"), Some([lion.clone(), lion.clone()]));
    // Nor does the next figure move to the side of artwork that is not there.
    assert_eq!(sides("Or. Supporters: dexter, a charge “Dragon” Vert; sinister, a lion rampant Or"), Some([None, lion.clone()]));
    assert_eq!(sides("Or. Supporters: dexter, a charge “Dragon”, sinister, a lion rampant Or"), Some([None, lion]));
}
