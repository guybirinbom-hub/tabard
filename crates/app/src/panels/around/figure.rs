//! Choosing and colouring a charge used outside the shield.

use super::parts;
use crate::fingerprint;
use crate::theme::tones;
use crate::widgets::{self, slider, Kit};
use crate::{icons, inks, theme};
use eframe::egui::{self, vec2, Popup, PopupCloseBehavior, Rect, TextureHandle, Ui};
use std::collections::BTreeMap;
use tabard_core::externals::{Livery, Piece};
use tabard_core::{charges, patterns, Coat, Crest, CustomArt, Document, Figurine, Fill, Info, Ink};

/// What surrounds the figure being edited.
pub struct Site<'a> {
    pub livery: Livery,
    pub assets: &'a BTreeMap<String, CustomArt>,
    /// Charges that suit the place.
    pub ids: &'a [&'static str],
}

fn info(id: &str) -> Option<Info> {
    charges::get(id).map(|c| Info::new(&c.id, &c.name, &c.group))
}

/// The figure as it would look, on nothing.
fn picture(kit: &mut Kit, site: &Site, id: &str, like: &Figurine) -> Option<TextureHandle> {
    let palette = kit.palette.clone();
    // Two supporters can have different colours.
    let version = fingerprint::of(&(kit.thumbs.design(), &like.fill, like.second, like.third, like.demi, like.proper));
    parts::alone(kit, &format!("figure:{id}"), version, 150, Piece::Crest, || {
        let f = Figurine { charge: id.into(), scale: 1.0, flip: false, ..like.clone() };
        let mut d = parts::stage(&palette, |a| a.crest = Some(Crest { figure: f, ..Default::default() }));
        if id.starts_with("custom:") {
            d.assets = site.assets.clone();
        }
        d
    })
}

/// Everything about a figure. `salt` tells editors apart.
pub fn editor(ui: &mut Ui, kit: &mut Kit, site: &Site, salt: &str, f: &mut Figurine) {
    choose(ui, kit, site, salt, f);
    if salt == "behind" && tabard_core::externals::is_long(&f.charge) {
        long_colours(ui, kit, site, f);
    } else {
        colours(ui, kit, site, f);
    }
    slider(ui, "Size", &mut f.scale, 0.4..=1.8, 1.0);
    parts::check(ui, "Turn it round", &mut f.flip);
}

/// Which charge it is: a few that suit the place, or any at all.
pub fn choose(ui: &mut Ui, kit: &mut Kit, site: &Site, salt: &str, f: &mut Figurine) {
    let list: Vec<Info> = site.ids.iter().filter_map(|id| info(id)).collect();
    let like = f.clone();
    if !list.iter().any(|i| i.id == f.charge) {
        // Something from the full collection: show it, since the tiles below do not.
        let name = charges::get(&f.charge).map_or("Your artwork", |c| c.name.as_str());
        let tex = picture(kit, site, &f.charge, &like);
        parts::pick(ui, tex.as_ref(), name, vec2(84.0, parts::CAPTION), true);
    }
    if let Some(id) = parts::tiles(ui, kit, salt, &list, &f.charge, 3, 6, &|kit, i| picture(kit, site, i.id, &like)) {
        f.charge = id;
    }
    search_all(ui, kit, site, salt, f, &like);
}

/// Colours of a sword, key, mace… behind the shield. They are drawn anew there, never in natural colours.
fn long_colours(ui: &mut Ui, kit: &mut Kit, site: &Site, f: &mut Figurine) {
    // A mace is all velvet and trimmings.
    let mace = f.charge == "mace";
    if !mace {
        fill(ui, kit, "Colour", &mut f.fill, &likely(&site.livery));
    }
    let more = charges::get(&f.charge).map_or(1, |c| c.colors);
    if more > 1 || mace {
        widgets::row(ui, "Second", |ui| ui.push_id("second", |ui| widgets::optional_ink(ui, &kit.palette, &mut f.second, site.livery.colour)));
    }
    if more > 2 || mace {
        widgets::row(ui, if mace { "Velvet" } else { "Third" }, |ui| ui.push_id("third", |ui| widgets::optional_ink(ui, &kit.palette, &mut f.third, site.livery.metal)));
    }
}

fn colours(ui: &mut Ui, kit: &mut Kit, site: &Site, f: &mut Figurine) {
    let about = charges::get(&f.charge);
    if charges::halves(&f.charge) {
        parts::check(ui, "Upper half only", &mut f.demi);
    }
    if about.is_some_and(|c| c.proper) {
        inks::natural(ui, &mut f.proper);
        if f.proper {
            return;
        }
    }
    if inks::has_own(&f.charge, site.assets) {
        ui.weak("This artwork keeps its own colours.");
        return;
    }
    let likely = likely(&site.livery);
    fill(ui, kit, "Colour", &mut f.fill, &likely);
    let more = about.map_or(1, |c| c.colors);
    if more > 1 {
        widgets::row(ui, "Second", |ui| ui.push_id("second", |ui| widgets::optional_ink(ui, &kit.palette, &mut f.second, site.livery.colour)));
    }
    if more > 2 {
        widgets::row(ui, "Third", |ui| ui.push_id("third", |ui| widgets::optional_ink(ui, &kit.palette, &mut f.third, site.livery.metal)));
    }
}

/// Livery first, then the colours that go with anything.
pub fn likely(l: &Livery) -> [Ink; 6] {
    [l.metal, l.colour, "or".into(), "argent".into(), "gules".into(), "sable".into()]
}

/// A colour with suggestions, or a fur or pattern.
pub fn fill(ui: &mut Ui, kit: &mut Kit, label: &str, fill: &mut Fill, likely: &[Ink]) {
    ui.push_id(label, |ui| match fill {
        Fill::Solid { ink } => {
            let mut fancy = false;
            ui.horizontal(|ui| {
                ui.scope(|ui| {
                    ui.set_max_width(ui.available_width() - 34.0);
                    parts::inks(ui, &kit.palette, label, ink, likely);
                });
                fancy = widgets::icon_button_if(ui, icons::CHECKERBOARD, "Use a fur or pattern", true).clicked();
            });
            if fancy {
                let ink = *ink;
                *fill = if ink == "argent".into() { Fill::pattern("ermine", ink, "sable") } else { Fill::pattern("vair", "argent", ink) };
            }
        }
        Fill::Pattern { kind, a, b, scale, .. } => {
            let mut plain = false;
            widgets::row(ui, label, |ui| {
                ui.push_id("a", |ui| widgets::ink_button(ui, &kit.palette, a));
                ui.push_id("b", |ui| widgets::ink_button(ui, &kit.palette, b));
                plain = widgets::icon_button_if(ui, icons::X, "Back to a plain colour", true).clicked();
            });
            let (a, b) = (*a, *b);
            let before = plain_of(kind, a, b);
            widgets::kind_picker(ui, kit, "Pattern", patterns::ALL, kind, &|id| Document::new(id, "square", Coat::plain(Fill::pattern(id, a, b))));
            slider(ui, "Scale", scale, 0.3..=3.0, 1.0);
            if plain {
                *fill = before.into();
            }
        }
        Fill::Gradient { .. } => {
            widgets::fill_editor(ui, kit, label, fill);
        }
    });
}

/// The colour that a pattern goes back to. Those made here have the chosen one on a white ground, except
/// for ermine, which is white itself.
fn plain_of(kind: &str, a: Ink, b: Ink) -> Ink {
    if a == "argent".into() && kind != "ermine" { b } else { a }
}

/// Button that opens the whole collection with a search field.
fn search_all(ui: &mut Ui, kit: &mut Kit, site: &Site, salt: &str, f: &mut Figurine, like: &Figurine) {
    let text = format!("{}  Any of {} charges…", icons::MAGNIFYING_GLASS, charges::all().len());
    let b = ui.add(egui::Button::new(text).min_size(vec2(ui.available_width(), 28.0)));
    Popup::menu(&b).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(380.0);
        let query = widgets::search_box(ui, salt);
        let mut hits: Vec<(String, &str)> = if query.trim().is_empty() {
            site.assets.keys().map(|k| (format!("custom:{k}"), "Your artwork")).collect()
        } else {
            vec![]
        };
        hits.extend(charges::search(&query).into_iter().map(|c| (c.id.clone(), c.name.as_str())));
        if hits.is_empty() {
            ui.label("No charge has that name. Try a plainer word, such as “bird” or “tool”.");
        }
        const COLS: usize = 4;
        let size = (ui.available_width() + 6.0) / COLS as f32 - 6.0;
        let row = size + parts::CAPTION;
        egui::ScrollArea::vertical().max_height(400.0).show_rows(ui, row, hits.len().div_ceil(COLS), |ui, rows| {
            for r in rows {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (id, name) in hits.iter().skip(r * COLS).take(COLS) {
                        let seen = ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, vec2(size, size)));
                        let tex = if seen { picture(kit, site, id, like) } else { None };
                        if parts::pick(ui, tex.as_ref(), name, vec2(size - 1.0, parts::CAPTION), *id == f.charge).clicked() {
                            f.charge = id.clone();
                            ui.close();
                        }
                    }
                });
            }
        });
        ui.label(egui::RichText::new(format!("{} found", hits.len())).font(theme::bold(12.5)).color(tones(ui).weak));
    });
}
