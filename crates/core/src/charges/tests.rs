use super::*;
use crate::model::{Coat, CustomArt, Document, Layer, Stroke};
use crate::render::{render, RenderOptions};
use kurbo::Point;
use std::collections::HashSet;

const ODD: [f64; 6] = [0.0, -1.0, 1e9, 1e-9, f64::NAN, f64::INFINITY];

fn rendered(id: &str, edit: impl FnOnce(&mut crate::model::ChargeGroup)) -> String {
    let layer = Layer::charge(id, "or").grp(edit);
    render(&Document::new("t", "heater", Coat::plain("azure").with(layer)), &RenderOptions::default()).svg
}

fn assert_clean(svg: &str, what: &str) {
    assert!(!svg.contains("NaN") && !svg.contains("inf"), "{what}: not a number in the output");
}

#[test]
fn catalogue_is_consistent() {
    let mut ids = HashSet::new();
    for c in all() {
        assert!(ids.insert(&c.id), "duplicate id {}", c.id);
        assert!(c.id.chars().all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '_'), "{}", c.id);
        assert!(!c.name.is_empty() && !c.blazon.is_empty() && !c.plural.is_empty() && !c.author.is_empty(), "{}", c.id);
        assert!(search::group_rank(&c.group) < 99, "{}: unknown group {}", c.id, c.group);
        assert!((1..=3).contains(&c.colors), "{}", c.id);
        assert_eq!(c.commercial, !c.license.contains("NC"), "{}: {}", c.id, c.license);
        assert!(!c.license.is_empty() && c.license != "Unknown", "{}: no licence", c.id);
        assert!(!c.source.is_empty() || c.license == "own work", "{}: no source", c.id);
    }
    for id in ["sword", "cross_maltese", "mullet", "lion_rampant", "eagle", "crescent", "fleur_de_lis", "rose", "castle"] {
        assert!(get(id).is_some(), "{id} is missing");
    }
}

#[test]
fn search_finds_the_obvious_first() {
    let first = |q: &str| search(q)[0].id.clone();
    assert_eq!(first("lion rampant"), "lion_rampant");
    assert_eq!(first("star of david"), "hexagram");
    assert_eq!(first("Maltese"), "cross_maltese");
    assert!(search("eagles").iter().any(|c| c.id == "eagle"));
    assert!(search("no such thing at all").is_empty());
}

#[test]
fn search_understands_plain_words_and_typos() {
    let top = |q: &str, n: usize| -> Vec<String> { search(q).iter().take(n).map(|c| c.name.to_lowercase()).collect() };
    let groups = |q: &str| -> Vec<&str> { search(q).iter().take(10).map(|c| c.group.as_str()).collect() };
    assert!(groups("bird").iter().all(|g| *g == "Birds"), "{:?}", top("bird", 10));
    assert!(top("king of beasts", 5).iter().all(|n| n.contains("lion")), "{:?}", top("king of beasts", 5));
    assert!(top("lyon rampant", 1)[0].contains("lion"), "{:?}", top("lyon rampant", 3));
    assert!(top("egale", 3).iter().any(|n| n.contains("eagle")), "{:?}", top("egale", 5));
    assert!(top("swrod", 3).iter().all(|n| n.contains("sword")), "{:?}", top("swrod", 5));
    assert!(top("unicron", 1)[0].contains("unicorn"), "{:?}", top("unicron", 5));
    assert!(search("the lion").len() == search("lion").len() && search("lions").len() >= 9);
    for idea in ["animals", "medicine", "music", "learning", "pirate", "flowers", "weapons", "boats", "royal", "peace", "a tree", "viking"] {
        assert!(!search(idea).is_empty(), "nothing for {idea}");
    }
    assert!(search("the of").is_empty() && search("xqzzwv").is_empty());
}

#[test]
fn credits_cover_everything_in_a_design() {
    let mut doc = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("lion_rampant", "or")).with(Layer::charge("lion_rampant", "or")).with(Layer::inset("heater", Coat::plain("or").with(Layer::charge("eagle", "sable")))));
    doc.achievement.crest = Some(Default::default());
    doc.achievement.behind = Some(Default::default());
    doc.achievement.hardware = Some(crate::model::Hardware { finial: "lion".into(), ..Default::default() });
    let mut hidden = Layer::charge("wyvern", "or");
    hidden.visible = false;
    doc.coat.layers.push(hidden);
    assert_eq!(used(&doc), ["lion_rampant", "eagle", "sword", "lion_sejant"]);
    let library = credits_of(&[&doc]);
    assert!(!library.is_empty());
    // Imported artwork counts once it is used, and bears what the user wrote about it.
    let art = CustomArt { name: "Otter".into(), credit: "Ann, CC BY 4.0".into(), ..Default::default() };
    doc.assets.insert("art1".into(), art);
    assert_eq!(credits_of(&[&doc]), library);
    doc.coat.layers.push(Layer::charge("custom:art1", "or"));
    assert_eq!(credits_of(&[&doc, &doc]), [&library[..], &["Otter: Ann, CC BY 4.0".to_string()]].concat());
}

#[test]
fn every_charge_is_in_the_list_of_credits() {
    let list = include_str!("../../../../docs/CREDITS.md");
    let art: Vec<_> = all().iter().filter(|c| c.source.starts_with("http")).collect();
    for c in &art {
        assert!(list.contains(&format!("[{}](<{}>)", c.id, c.source)), "{} is not in CREDITS.md", c.id);
    }
    assert_eq!(list.matches("](<").count(), art.len());
    // What Tabard has drawn itself needs no credit.
    assert!(credits(["plaice", "mullet"]).is_empty());
}

#[test]
fn imported_art_takes_the_chosen_tints() {
    use crate::color::Rgb;
    use crate::model::Tint;
    let mut art = crate::import::svg("x", "<svg><path fill='#ff0000' d='M0 0H9V9H0z'/><path fill='#00ff00' d='M0 0H3V3H0z'/><path fill='#fe0101' d='M5 5H6V6z'/></svg>").unwrap();
    assert_eq!(crate::import::main_colors(&art, 4).len(), 2);
    art.tintable = true;
    art.tints = vec![(Rgb(255, 0, 0), Tint::Second), (Rgb(0, 255, 0), Tint::Own(Rgb(1, 2, 3)))];
    let mut doc = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("custom:a", "or").grp(|g| g.second = Some("vert".into()))));
    doc.style.kind = "flat".into();
    doc.assets.insert("a".into(), art);
    let svg = render(&doc, &RenderOptions::default()).svg;
    assert!(svg.contains("#010203") && !svg.contains("#fe0101"));
}

#[test]
fn every_charge_draws() {
    let doc = Document::default();
    let mut ctx = Ctx::new(&doc, RenderOptions::default());
    let fill = crate::model::Fill::from("gules");
    for c in all() {
        for detail in [true, false] {
            let look = Look { detail, ..Look::new(&c.id, &fill) };
            let place = Place { center: Point::new(1.0, 2.0), size: 100.0, stretch: 1.0, rotate: 5.0, flip_x: true, flip_y: false };
            let svg = draw(&mut ctx, &look, &place, 1000.0);
            assert!(svg.contains("<use") || svg.contains("<path"), "{} is empty", c.id);
            assert_clean(&svg, &c.id);
        }
        let a = aspect(&doc, &c.id, &ChargeParams::default());
        assert!((0.02..50.0).contains(&a), "{}: aspect {a}", c.id);
    }
}

#[test]
fn parametric_charges_survive_nonsense() {
    for p in parametric::all() {
        for (points, inner) in [0, 1, 2, 7, 12, u32::MAX].into_iter().zip(ODD) {
            let art = p.draw(&ChargeParams { points: Some(points), inner: Some(inner), pierced: Some(points % 2 == 0), demi: false });
            assert!(!art.shapes.is_empty() && art.bbox.width() > 1.0 && art.bbox.width() < 3000.0, "{}", p.id);
            art.shapes.iter().for_each(|s| assert_clean(&s.d, p.id));
        }
    }
}

#[test]
fn odd_documents_are_harmless() {
    for v in ODD {
        for id in ["lion_rampant", "heraldic_rose", "custom:gone", "", "<script>"] {
            let svg = rendered(id, |g| {
                g.outline = Stroke { ink: "gules".into(), width: v };
                g.transform.size = v;
                g.transform.rotate = v;
                g.transform.x = v;
                g.params.inner = Some(v);
            });
            assert_clean(&svg, id);
            assert!(!svg.contains("<script"));
        }
    }
}

#[test]
fn default_companions_follow_heraldic_habit() {
    let doc = Document::default();
    let mut ctx = Ctx::new(&doc, RenderOptions::default());
    let tongue = |ctx: &mut Ctx, main: &str| {
        let fill = crate::model::Fill::from(main);
        let looks = Look::new("lion_rampant", &fill);
        inks::Inks::new(ctx, &looks, "Lions", &Habit::default(), 1.0).paint(Role::Second).0
    };
    let (gules, azure) = (ctx.ink("gules".into(), 1.0), ctx.ink("azure".into(), 1.0));
    assert_eq!(tongue(&mut ctx, "or"), gules);
    assert_eq!(tongue(&mut ctx, "gules"), azure);
}

#[test]
fn a_demi_beast_is_the_upper_half() {
    let demi = ChargeParams { demi: true, ..Default::default() };
    let (whole, _) = outlines("lion_rampant", &Default::default()).unwrap();
    let (half, _) = outlines("lion_rampant", &demi).unwrap();
    assert!(half.height() < whole.height() * 0.65 && half.y1 < whole.y0 + whole.height() * 0.6, "{half:?} of {whole:?}");
    assert!(halves("eagle") && halves("griffin_rampant") && !halves("lion_head_erased") && !halves("sword"));
    assert_eq!(outlines("sword", &demi).unwrap().0, outlines("sword", &Default::default()).unwrap().0);
}

#[test]
fn imported_art_is_clipped_in_any_colours() {
    let source = "<svg><clipPath id='k'><path d='M0 0H50V50H0z'/></clipPath><path fill='#00ff00' d='M0 0H50V10H0z'/><g clip-path='url(#k)'><path fill='#ff0000' d='M0 0H900V50H0z'/></g></svg>";
    let mut art = crate::import::svg("x", source).unwrap();
    for (tintable, outline) in [(true, 0.0), (true, 0.02), (false, 0.0), (false, 0.02)] {
        art.tintable = tintable;
        let mut doc = Document::new("t", "heater", Coat::plain("azure").with(Layer::charge("custom:a", "or").grp(|g| g.outline = crate::Stroke { ink: "sable".into(), width: outline })));
        doc.style.kind = "flat".into();
        doc.assets.insert("a".into(), art.clone());
        let svg = render(&doc, &RenderOptions::default()).svg;
        let ids: Vec<&str> = svg.split("<clipPath id=\"").skip(1).filter_map(|s| s.split('"').next()).filter(|id| id.ends_with("c0")).collect();
        assert_eq!(ids.len(), 1, "{tintable} {outline}: {svg}");
        assert!(svg.contains(&format!("<g clip-path=\"url(#{})\"><path", ids[0])), "{tintable} {outline}: {svg}");
    }
}
