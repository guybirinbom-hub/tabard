use super::*;
use crate::color::Tincture;
use crate::model::{Coat, Document, Layer, LayerKind, Motto, Part, TextItem};
use crate::render::{render, RenderOptions};
use std::collections::HashSet;

/// Metals and colours, a divided field, an ordinary, a charge and a small nested shield.
fn sample(shape: &str) -> Document {
    let mut coat = Coat::divided("per_pale", vec!["azure".into(), "or".into()]);
    coat.parts.push(Part { coat: Some(Box::new(Coat::plain("sable"))), ..Part::default() });
    let coat = coat
        .with(Layer::ordinary("chief", "argent"))
        .with(Layer::charge("mullet", "gules").at(0.5, 0.6, 0.4))
        .with(Layer::inset("heater", Coat::plain("vert")).at(0.3, 0.3, 0.2));
    let mut d = Document::new("t", shape, coat);
    d.assign_ids();
    d
}

fn svg(d: &Document) -> String {
    render(d, &RenderOptions::default()).svg
}

fn check(d: &Document, what: &str) {
    let out = svg(d);
    for bad in ["NaN", "inf", "\"\"\""] {
        assert!(!out.contains(bad), "{what} produced {bad}");
    }
    // Every reference points at something that exists.
    for r in out.split("url(#").skip(1) {
        let id = r.split(')').next().unwrap();
        assert!(out.contains(&format!("id=\"{id}\"")), "{what}: {id} is missing");
    }
}

fn with(d: &Document, f: impl FnOnce(&mut Style)) -> Document {
    let mut d = d.clone();
    f(&mut d.style);
    d
}

#[test]
fn registries_are_well_formed() {
    for (list, least) in [(ALL, 36), (SHADINGS, 14), (TEXTURES, 14), (FRAMES, 24)] {
        assert!(list.len() >= least);
        let ids: HashSet<_> = list.iter().map(|i| i.id).collect();
        assert_eq!(ids.len(), list.len(), "duplicate id");
        for i in list {
            assert!(i.id.chars().all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit()), "{}", i.id);
            assert!(!i.name.is_empty() && !i.group.is_empty());
        }
    }
    assert_eq!(ALL[0].id, Style::default().kind);
    let texts: HashSet<_> = ALL.iter().map(|i| describe(i.id)).collect();
    assert_eq!(texts.len(), ALL.len(), "every style needs a description of its own");
}

#[test]
fn anything_goes() {
    let shield = sample("heater");
    let flag = sample("flag");
    let wild = [0.0, -3.0, 1e9, f64::NAN, f64::INFINITY];
    for (n, i) in ALL.iter().enumerate() {
        for (m, &v) in wild.iter().enumerate() {
            let d = with(if (n + m) % 2 == 0 { &shield } else { &flag }, |s| {
                s.kind = i.id.into();
                (s.amount, s.outline, s.shadow) = (v, v, v);
                s.seed = u32::MAX;
            });
            check(&d, &format!("{} {v}", i.id));
        }
    }
    for i in SHADINGS {
        for v in wild {
            check(&with(&shield, |s| (s.shading, s.shading_amount) = (i.id.into(), v)), i.id);
        }
    }
    for i in TEXTURES {
        for v in wild {
            check(&with(&flag, |s| (s.texture, s.texture_amount) = (i.id.into(), v)), i.id);
        }
    }
    check(&with(&shield, |s| s.kind = "no_such_style".into()), "unknown style");
    check(&with(&shield, |s| s.frame = "no_such_frame".into()), "unknown frame");
}

#[test]
fn frames_fit_every_kind_of_outline() {
    for shape in ["heater", "flag", "roundel", "lozenge", "pennant", "swallowtail"] {
        let d = sample(shape);
        for i in FRAMES {
            check(&with(&d, |s| s.frame = i.id.into()), i.id);
        }
    }
}

#[test]
fn view_has_room_for_frames() {
    let d = sample("heater");
    let bare = render(&with(&d, |s| s.frame = "none".into()), &RenderOptions::default());
    let rays = render(&with(&d, |s| s.frame = "sunrays".into()), &RenderOptions::default());
    assert!(rays.view.width() > bare.view.width() + 0.1 * rays.field.width());
    assert_eq!(rays.field, bare.field);
}

#[test]
fn amount_changes_every_style() {
    let d = sample("heater");
    for i in ALL {
        let at = |v| svg(&with(&d, |s| (s.kind, s.amount) = (i.id.into(), v)));
        assert_ne!(at(0.1), at(0.9), "{}", i.id);
    }
}

#[test]
fn drafts_avoid_expensive_filters() {
    let opts = RenderOptions { draft: true, ..Default::default() };
    for i in ALL {
        let out = render(&with(&sample("flag"), |s| s.kind = i.id.into()), &opts).svg;
        assert!(!out.contains("feTurbulence") && !out.contains("Lighting"), "{}", i.id);
    }
}

#[test]
fn seeds_change_textures() {
    let d = with(&sample("heater"), |s| s.texture = "cracks".into());
    assert_ne!(svg(&d), svg(&with(&d, |s| s.seed += 1)));
    assert_eq!(svg(&d), svg(&d));
}

#[test]
fn custom_colours_are_hatched_like_the_closest_tincture() {
    let near = |c| tint::nearest(Ink::Custom(Rgb::hex(c)), Rgb::hex(c));
    assert_eq!(near(0xd01818), Tincture::Gules);
    assert_eq!(near(0x1838a8), Tincture::Azure);
    assert_eq!(near(0x1c7a34), Tincture::Vert);
    assert_eq!(near(0xfafafa), Tincture::Argent);
    assert_eq!(near(0x080808), Tincture::Sable);
    assert_eq!(near(0xf0c020), Tincture::Or);
}

#[test]
fn hatching_follows_petra_sancta() {
    let (white, black) = (Rgb::WHITE, Rgb::BLACK);
    let tile = |t| paint::hatching(white, black, t, 12.0, 2.0);
    assert!(tile(Tincture::Or).art.contains("circle"));
    assert!(tile(Tincture::Argent).art.is_empty());
    assert_eq!(tile(Tincture::Gules).turn, 90.0);
    assert_eq!(tile(Tincture::Azure).turn, 0.0);
    // Vert runs from dexter chief, purpure the other way; SVG turns clockwise.
    assert_eq!(tile(Tincture::Vert).turn, 45.0);
    assert_eq!(tile(Tincture::Purpure).turn, -45.0);
}

#[test]
fn hatching_reads_the_same_in_mirrored_arms() {
    let turned = |x: bool, y: bool| {
        let mut inset = Layer::inset("heater", Coat::plain("vert"));
        let t = inset.transform_mut().unwrap();
        (t.flip_x, t.flip_y) = (x, y);
        let mut d = Document::new("t", "heater", Coat::plain("argent").with(inset));
        d.style.kind = "engraving".into();
        svg(&d).contains("patternTransform=\"scale(-")
    };
    assert_eq!([turned(false, false), turned(true, false), turned(false, true), turned(true, true)], [false, true, true, false]);
}

#[test]
fn lines_stand_out_from_every_fill() {
    let mut d = sample("heater");
    let mut weak = vec![];
    for i in ALL {
        d.style.kind = i.id.into();
        let mut ctx = Ctx::new(&d, RenderOptions::default());
        ctx.plan = plan(&mut ctx, &shapes::geom(&d.shape));
        for t in ["or", "argent", "gules", "azure", "vert", "purpure", "sable"] {
            let ink = Ink::from(t);
            let (a, b) = (tone(&ctx, ink), line_for(&ctx, ink));
            let far = [(a.0, b.0), (a.1, b.1), (a.2, b.2)].iter().map(|(x, y)| x.abs_diff(*y) as u32).sum::<u32>();
            if far <= 45 {
                weak.push(format!("{} on {t}: {far}", i.id));
            }
        }
    }
    assert!(weak.is_empty(), "{weak:?}");
}

#[test]
fn a_chosen_background_beats_the_styles_own() {
    let mut d = with(&sample("heater"), |s| s.kind = "neon".into());
    assert!(svg(&d).contains("#0a0911"));
    d.background.fill = Some("gules".into());
    assert!(!svg(&d).contains("#0a0911"));
}

#[test]
fn hatching_opens_up_in_small_pictures() {
    let d = with(&sample("heater"), |s| s.kind = "engraving".into());
    let at = |pixels| render(&d, &RenderOptions { pixels, ..Default::default() }).svg;
    assert_ne!(at(120), at(1600));
    assert_eq!(at(0), svg(&d));
    for pixels in [1, u32::MAX] {
        let out = at(pixels);
        assert!(!out.contains("NaN") && !out.contains("inf"), "{pixels}");
    }
}

#[test]
fn prints_rule_the_tinctures_in_their_own_directions() {
    let first = |t| plate::petra_sancta(t).map(|r| r[0].0);
    assert_eq!(first(Tincture::Gules), Some(90.0));
    assert_eq!(first(Tincture::Azure), Some(0.0));
    assert_eq!(first(Tincture::Or), None);
    assert_ne!(first(Tincture::Vert), first(Tincture::Purpure));
}

#[test]
fn every_page_can_be_taken_away() {
    let mut d = with(&sample("heater"), |s| s.kind = "engraving".into());
    let bare = render(&d, &RenderOptions { background: false, ..Default::default() }).svg;
    assert_ne!(svg(&d), bare);
    d.background.transparent = true;
    assert_eq!(svg(&d), bare);
    d.background.fill = Some("gules".into());
    assert_eq!(svg(&d), bare);
}

#[test]
fn coarse_grids_spare_lettering() {
    let beside = |d: &Document| {
        let out = svg(d);
        let body = out.split("</defs>").nth(1).unwrap();
        let (mut depth, mut groups) = (0, 0);
        for tag in body.split('<') {
            if tag.starts_with("g ") || tag.starts_with("g>") {
                groups += (depth == 0) as usize;
                depth += 1;
            } else if tag.starts_with("/g>") {
                depth -= 1;
            }
        }
        groups
    };
    let mut d = with(&sample("heater"), |s| s.kind = "pixel".into());
    let bare = beside(&d);
    d.coat.layers.push(Layer::new(LayerKind::Text(TextItem { text: "ANNO".into(), ..Default::default() })));
    d.achievement.motto = Some(Motto { text: "DARE AND ENDURE".into(), ..Default::default() });
    assert_eq!(beside(&d), bare + 2);
}

#[test]
fn letters_in_an_ink_of_their_own_stand_out() {
    let (gold, sable, argent) = (Tincture::Or.default_rgb(), Tincture::Sable.default_rgb(), Tincture::Argent.default_rgb());
    let grounds = [(gold, Tincture::Gules.default_rgb()), (gold, Tincture::Azure.default_rgb()), (sable, argent)];
    // The plates and drawings leave their fields to the paper; the others have a tone for every colour.
    let solid = |k: &&super::kinds::Kind| !["line_drawing", "engraving", "woodcut", "etching"].contains(&k.info.id);
    for k in super::catalog::KINDS.iter().filter(solid) {
        let Some(ink) = k.type_ink else { continue };
        for (letters, field) in grounds {
            let by = ink(letters).contrast((k.tone)(field, 0.5));
            assert!(by > 2.6, "{}: {} on {} differ by only {by:.2}", k.info.id, letters.css(), field.css());
        }
    }
}
