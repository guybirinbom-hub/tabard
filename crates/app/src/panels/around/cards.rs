//! One card per piece: a picture, a switch, and the options when it is open.

use super::figure::{self, fill, likely, Site};
use super::parts::{self, caption, check, inks, stage};
use super::{face_of, Face, State};
use crate::app::App;
use crate::theme::{self, tones};
use crate::widgets::{self, slider, Kit};
use crate::{icons, inks, studio::name_in};
use eframe::egui::{self, pos2, vec2, Align2, FontId, Frame, Margin, Popup, PopupCloseBehavior, Rect, Sense, Stroke, TextureHandle, Ui};
use tabard_core::externals::{self as ext, Livery, Piece};
use tabard_core::*;

const PICTURE: f32 = 46.0;

pub fn card(app: &mut App, state: &mut State, ui: &mut Ui, face: &Face) {
    let t = tones(ui);
    let piece = face.piece;
    let on = piece.is_on(&app.studio.doc.achievement);
    let open = on && state.open == Some(piece);
    let line = if open { t.weak } else { t.line };
    let fill = if on { t.raised.lerp_to_gamma(t.panel, 0.45) } else { t.panel };
    let r = Frame::new().fill(fill).stroke(Stroke::new(1.0, line)).corner_radius(8.0).inner_margin(Margin::same(7)).show(ui, |ui| {
        ui.push_id(("card", face.name), |ui| {
            header(app, state, ui, face, on, open);
            if open {
                ui.add_space(4.0);
                options(app, state, ui, piece);
            }
        });
    });
    if open && std::mem::take(&mut state.reveal) {
        r.response.scroll_to_me(Some(egui::Align::Min));
    }
}

/// Picture, name and switch. The whole line opens the card, or puts the piece on first.
fn header(app: &mut App, state: &mut State, ui: &mut Ui, face: &Face, on: bool, open: bool) {
    let t = tones(ui);
    let piece = face.piece;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), PICTURE), Sense::click());
    let pic = Rect::from_min_size(rect.min, vec2(PICTURE, PICTURE));
    ui.painter().rect_filled(pic, 6.0, t.sunken);
    if ui.is_rect_visible(rect) {
        if let Some(tex) = own_picture(app, ui, piece) {
            let s = tex.resolution_vec2();
            let s = s * ((PICTURE - 6.0) / s.max_elem());
            let k = if on || resp.hovered() { 1.0 } else { 0.6 };
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(tex.id(), Rect::from_center_size(pic.center(), s), uv, egui::Color32::WHITE.gamma_multiply(k));
        }
    }
    if resp.has_focus() || resp.hovered() {
        ui.painter().rect_stroke(rect.expand(3.0), 7.0, Stroke::new(1.0, t.weak), egui::StrokeKind::Inside);
    }
    let x = pic.max.x + 10.0;
    let room = rect.max.x - x - 44.0;
    let line = |y: f32, text: &str, font: FontId, ink| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room);
        let g = ui.fonts_mut(|f| f.layout_job(job));
        ui.painter().galley(pos2(x, y - g.size().y / 2.0), g, ink);
    };
    let sub = if on { kind_name(&app.studio.doc.achievement, piece) } else { face.about.into() };
    line(rect.center().y - 10.0, face.name, theme::bold(15.5), t.text);
    line(rect.center().y + 10.0, &sub, FontId::proportional(13.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, format!("{}: {sub}", face.name)));

    let place = Rect::from_center_size(pos2(rect.max.x - 19.0, rect.center().y), vec2(34.0, 20.0));
    let toggled = parts::switch(&mut ui.new_child(egui::UiBuilder::new().max_rect(place)), on, face.name).clicked();
    if toggled && on {
        piece.remove(&mut app.studio.doc.achievement);
    } else if toggled || (resp.clicked() && !on) {
        piece.add(&mut app.studio.doc);
        state.open = Some(piece);
        state.typing = if super::is_scroll(piece) { 2 } else { 0 };
    } else if resp.clicked() {
        state.open = (!open).then_some(piece);
    }
    if !on {
        resp.on_hover_text(format!("{}. Click to add it.", face.about));
    }
}

/// The piece as it is in the design, or as it would be.
fn own_picture(app: &mut App, ui: &Ui, piece: Piece) -> Option<TextureHandle> {
    let salt = format!("card{piece:?}");
    let version = app.thumbs.design();
    if piece == Piece::Hardware {
        return app.thumbs.live(&salt, version, 100, || {
            let mut d = by_itself(&app.studio.doc, piece);
            on_flag(&mut d, ext::livery(&app.studio.doc));
            d
        });
    }
    let mut kit = Kit { thumbs: &mut app.thumbs, palette: Default::default() };
    parts::alone(&mut kit, &salt, version, (PICTURE * 1.3 * ui.pixels_per_point()) as u32, piece, || by_itself(&app.studio.doc, piece))
}

fn by_itself(doc: &Document, piece: Piece) -> Document {
    let mut d = stage(&doc.palette, |a| *a = doc.achievement.clone());
    d.assets = doc.assets.clone();
    piece.add(&mut d);
    for other in Piece::ALL {
        // Cloth hangs from the helm.
        if other != piece && !(piece == Piece::Mantling && other == Piece::Helm) {
            other.remove(&mut d.achievement);
        }
    }
    if let Some(p) = &mut d.achievement.pavilion {
        p.crown = false;
    }
    if let Some(s) = &mut d.achievement.supporters {
        // One of them is large enough to recognise.
        if s.dexter.is_some() {
            s.sinister = None;
        }
    }
    d
}

/// Poles make no sense without a flag.
fn on_flag(d: &mut Document, livery: Livery) {
    d.shape = Shape { ratio: 1.3, ..Shape::of("flag") };
    d.coat = Coat::divided("per_fess", vec![livery.colour.into(), livery.metal.into()]);
}

/// What a piece is at the moment, for its card.
fn kind_name(a: &Achievement, piece: Piece) -> String {
    let charge = |id: &str| charges::get(id).map_or("Your artwork".to_string(), |c| c.name.clone());
    let quoted = |m: &Motto| if m.text.trim().is_empty() { "No words yet".into() } else { format!("“{}”", m.text.trim()) };
    let found = match piece {
        Piece::Slogan => a.slogan.as_ref().map(quoted),
        Piece::Motto => a.motto.as_ref().map(quoted),
        Piece::Crest => a.crest.as_ref().map(|c| charge(&c.figure.charge)),
        Piece::Crown => a.crown.as_ref().map(|c| name_in(ext::CROWNS, &c.kind)),
        Piece::Helm => a.helm.as_ref().map(|c| name_in(ext::HELMS, &c.kind)),
        Piece::Mantling => a.mantling.as_ref().map(|c| name_in(ext::MANTLINGS, &c.kind)),
        Piece::Wreath => a.wreath.as_ref().map(|c| name_in(ext::WREATHS, &c.kind)),
        Piece::Collar => a.collar.as_ref().map(|c| name_in(ext::COLLARS, &c.kind)),
        Piece::Compartment => a.compartment.as_ref().map(|c| name_in(ext::COMPARTMENTS, &c.kind)),
        Piece::Pavilion => a.pavilion.as_ref().map(|c| name_in(ext::PAVILIONS, &c.kind)),
        Piece::Hardware => a.hardware.as_ref().map(|c| name_in(ext::POLES, &c.pole)),
        Piece::Behind => a.behind.as_ref().map(|c| match has_figures(&c.kind) {
            true => format!("{}: {}", charge(&c.figure.charge), name_in(ext::BEHINDS, &c.kind).to_lowercase()),
            false => name_in(ext::BEHINDS, &c.kind),
        }),
        Piece::Supporters => a.supporters.as_ref().map(|s| match (&s.dexter, &s.sinister) {
            (Some(l), Some(r)) if l.charge == r.charge => format!("{}, on both sides", charge(&l.charge)),
            (Some(l), Some(r)) => format!("{} and {}", charge(&l.charge), charge(&r.charge).to_lowercase()),
            (Some(f), None) | (None, Some(f)) => charge(&f.charge),
            _ => "Nobody yet".into(),
        }),
    };
    found.unwrap_or_default()
}

/// Whether the arrangement behind the shield uses a charge, rather than flags of its own.
fn has_figures(behind: &str) -> bool {
    !matches!(behind, "flags" | "spears")
}

fn options(app: &mut App, state: &mut State, ui: &mut Ui, piece: Piece) {
    let livery = ext::livery(&app.studio.doc);
    let is_flag = shapes::ALL.iter().any(|i| i.id == app.studio.doc.shape.kind && matches!(i.group, "Flags" | "Banners"));
    let assets = app.studio.doc.assets.clone();
    let mut kit = Kit { thumbs: &mut app.thumbs, palette: app.studio.doc.palette.clone() };
    let kit = &mut kit;
    let a = &mut app.studio.doc.achievement;
    let site = |ids| Site { livery, assets: &assets, ids };
    match piece {
        Piece::Helm => helm(ui, kit, a, livery),
        Piece::Mantling => mantling(ui, kit, a, livery),
        Piece::Crown => crown(ui, kit, a),
        Piece::Crest => {
            let ids = ext::crest_ids();
            crest(ui, kit, a, &site(&ids));
        }
        Piece::Supporters => {
            let ids = ext::supporter_ids();
            supporters(ui, kit, a, &site(&ids), state);
        }
        Piece::Compartment => compartment(ui, kit, a),
        Piece::Motto | Piece::Slogan => motto(ui, kit, a, piece, livery, state),
        Piece::Pavilion => pavilion(ui, kit, a, livery),
        Piece::Behind => behind(ui, kit, a, &site(ext::behind_ids())),
        Piece::Wreath => wreath(ui, kit, a),
        Piece::Collar => collar(ui, kit, a, &site(BADGES)),
        Piece::Hardware => hardware(ui, kit, a, livery, is_flag),
    }
}

/// Tiles for the kinds of a piece. `put` changes the kind in an achievement that has nothing but
/// this piece.
fn kinds(
    ui: &mut Ui,
    kit: &mut Kit,
    piece: Piece,
    list: &[Info],
    current: &str,
    now: Achievement,
    put: &dyn Fn(&mut Achievement, &str),
) -> Option<String> {
    let salt = format!("kind{piece:?}");
    let base = stage(&kit.palette, |a| *a = now);
    let picture = |kit: &mut Kit, i: &Info| {
        parts::alone(kit, &format!("{salt}:{}", i.id), kit.thumbs.design(), 160, piece, || {
            let mut d = base.clone();
            put(&mut d.achievement, i.id);
            d
        })
    };
    parts::tiles(ui, kit, &salt, list, current, 3, 6, &picture)
}

fn helm(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, livery: Livery) {
    let Some(h) = &mut a.helm else { return };
    let now = Achievement { helm: Some(Helm { torse: false, scale: 1.0, ..h.clone() }), ..Default::default() };
    if let Some(id) = kinds(ui, kit, Piece::Helm, ext::HELMS, &h.kind, now, &|a, id| a.helm.iter_mut().for_each(|h| h.kind = id.into())) {
        h.kind = id;
    }
    if h.kind != "royal" {
        inks(ui, &kit.palette, "Metal", &mut h.metal, &[Helm::default().metal, "or".into(), "argent".into(), "tenne".into(), "sable".into()]);
        inks(ui, &kit.palette, "Trim", &mut h.trim, &["or".into(), "argent".into(), "sable".into(), livery.colour]);
    }
    slider(ui, "Size", &mut h.scale, 0.5..=1.6, 1.0);
    if ext::is_turned(&h.kind) {
        check(ui, "Face the other way", &mut h.flip);
    }
    check(ui, "Twisted wreath on top (torse)", &mut h.torse);
    if h.torse {
        inks(ui, &kit.palette, "Wreath", &mut h.torse_inks.0, &[livery.metal, "or".into(), "argent".into()]);
        inks(ui, &kit.palette, "and", &mut h.torse_inks.1, &[livery.colour, "gules".into(), "azure".into(), "vert".into(), "sable".into()]);
    }
}

fn mantling(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, livery: Livery) {
    let now = Achievement { helm: a.helm.clone(), mantling: a.mantling.clone(), ..Default::default() };
    let Some(m) = &mut a.mantling else { return };
    let put = |a: &mut Achievement, id: &str| a.mantling.iter_mut().for_each(|m| (m.kind, m.scale) = (id.into(), 1.0));
    if let Some(id) = kinds(ui, kit, Piece::Mantling, ext::MANTLINGS, &m.kind, now, &put) {
        m.kind = id;
    }
    let likely = likely(&livery);
    fill(ui, kit, "Outside", &mut m.outer, &likely);
    fill(ui, kit, "Lining", &mut m.lining, &likely);
    slider(ui, "Size", &mut m.scale, 0.5..=1.5, 1.0);
    if livery.is_worn_by(a) {
        ui.weak("In the colours of the arms, and changes with them.");
    } else if inks::locked(ui.ctx()).is_none() && ui.button(format!("{}  Use the colours of the arms", icons::SHIELD)).clicked() {
        livery.put_on(a);
    }
}

fn crown(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement) {
    let on_top = a.pavilion.as_ref().is_some_and(|p| p.crown && p.kind != "tent");
    let Some(c) = &mut a.crown else { return };
    let mine = (c.metal, c.cap, c.gems) != ext::crown_inks(&c.kind);
    // Tiles show each kind in its own colours unless the user has chosen some.
    let dress = move |c: &mut Crown, id: &str| {
        c.kind = id.into();
        if !mine {
            (c.metal, c.cap, c.gems) = ext::crown_inks(id);
        }
    };
    let now = Achievement { crown: Some(Crown { scale: 1.0, ..c.clone() }), ..Default::default() };
    if let Some(id) = kinds(ui, kit, Piece::Crown, ext::CROWNS, &c.kind, now, &|a, id| a.crown.iter_mut().for_each(|c| dress(c, id))) {
        dress(c, &id);
    }
    let shown = ext::shown(Piece::Crown, &c.kind);
    let hat = c.kind.starts_with("galero");
    if !hat {
        inks(ui, &kit.palette, "Metal", &mut c.metal, &["or".into(), "argent".into(), "cendree".into(), "tenne".into()]);
    }
    if shown.second {
        inks(ui, &kit.palette, if hat { "Hat" } else { "Cap" }, &mut c.cap, &["gules".into(), "purpure".into(), "azure".into(), "vert".into(), "sable".into(), "argent".into()]);
    }
    if shown.third {
        inks(ui, &kit.palette, "Gems", &mut c.gems, &["azure".into(), "gules".into(), "vert".into(), "argent".into(), "purpure".into()]);
    }
    if !on_top || hat {
        slider(ui, "Size", &mut c.scale, 0.5..=1.8, 1.0);
    } else {
        ui.weak("The pavilion hangs from this crown. Turn that off under Pavilion to bring it back down.");
    }
}

fn crest(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, site: &Site) {
    let Some(c) = &mut a.crest else { return };
    figure::editor(ui, kit, site, "crest", &mut c.figure);
    caption(ui, "Between");
    let list: Vec<Info> = std::iter::once(Info::new("", "Nothing", "")).chain(ext::CREST_SURROUNDS.iter().copied()).collect();
    let now = Achievement { crest: Some(Crest { figure: Figurine { scale: 1.0, ..c.figure.clone() }, ..c.clone() }), ..Default::default() };
    if let Some(id) = kinds(ui, kit, Piece::Crest, &list, &c.between, now, &|a, id| a.crest.iter_mut().for_each(|c| c.between = id.into())) {
        c.between = id;
        c.between_fill = None;
    }
    if c.between.is_empty() {
        return;
    }
    let mut own = c.between_fill.is_some();
    if check(ui, "Choose the colour of these", &mut own) {
        c.between_fill = own.then(|| site.livery.colour.into());
    }
    if let Some(f) = &mut c.between_fill {
        fill(ui, kit, "Colour", f, &likely(&site.livery));
    }
}

fn supporters(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, site: &Site, state: &mut State) {
    let Some(s) = &mut a.supporters else { return };
    let mut apart = state.apart || s.dexter != s.sinister;
    if parts::choice(ui, &[(false, "Both alike"), (true, "Each different")], &mut apart) && !apart {
        let f = [&s.dexter, &s.sinister][state.side.min(1)].clone().or(s.dexter.clone()).or(s.sinister.clone());
        *s = Supporters { dexter: f.clone(), sinister: f };
    }
    state.apart = apart;
    if !apart {
        let mut f = s.dexter.clone().unwrap_or_default();
        figure::editor(ui, kit, site, "supporters", &mut f);
        *s = Supporters::pair(f);
        return;
    }
    parts::choice(ui, &[(0, "Left (dexter)"), (1, "Right (sinister)")], &mut state.side);
    let slot = if state.side == 0 { &mut s.dexter } else { &mut s.sinister };
    let mut there = slot.is_some();
    if check(ui, "Somebody stands here", &mut there) {
        *slot = there.then(Figurine::default);
    }
    if let Some(f) = slot {
        figure::editor(ui, kit, site, if state.side == 0 { "left supporter" } else { "right supporter" }, f);
    }
}

fn compartment(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement) {
    let Some(c) = &mut a.compartment else { return };
    let (first, second) = ext::compartment_inks(&c.kind);
    let mine = c.fill != first.into() || c.second != second;
    let dress = move |c: &mut Compartment, id: &str| {
        c.kind = id.into();
        if !mine {
            let (fill, second) = ext::compartment_inks(id);
            (c.fill, c.second) = (fill.into(), second);
        }
    };
    let now = Achievement { compartment: Some(c.clone()), ..Default::default() };
    if let Some(id) = wide_kinds(ui, kit, Piece::Compartment, ext::COMPARTMENTS, &c.kind, now, &|a, id| a.compartment.iter_mut().for_each(|c| dress(c, id))) {
        dress(c, &id);
    }
    fill(ui, kit, "Colour", &mut c.fill, &[first, "vert".into(), "cendree".into(), "or".into(), "azure".into(), "brunatre".into()]);
    if ext::shown(Piece::Compartment, &c.kind).second {
        inks(ui, &kit.palette, "Details", &mut c.second, &[second, "or".into(), "gules".into(), "argent".into(), "purpure".into(), "azure".into()]);
    }
}

fn motto(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, piece: Piece, livery: Livery, state: &mut State) {
    let above = piece == Piece::Slogan;
    let slot = if above { &mut a.slogan } else { &mut a.motto };
    let Some(m) = slot else { return };
    let id = ui.scope_id().with("words");
    crate::panels::marks::take_keyboard(ui, id, &m.text, &mut state.typing);
    let r = ui.add(egui::TextEdit::singleline(&mut m.text).id(id).hint_text(if text::writes(&m.font).is_some() { crate::panels::marks::hint(&m.font) } else { "Write a motto".into() }).desired_width(f32::INFINITY).font(FontId::proportional(16.0)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, face_of(piece).name));
    crate::panels::marks::written(ui, &m.text, &m.font, "");
    crate::panels::marks::undrawn(ui, &mut m.text, &m.font);
    caption(ui, "Scroll");
    let now = Achievement { motto: Some(Motto { scale: 1.0, ..m.clone() }), ..Default::default() };
    if let Some(id) = wide_kinds(ui, kit, piece, ext::SCROLLS, &m.kind, now, &|a, id| a.motto.iter_mut().for_each(|m| m.kind = id.into())) {
        m.kind = id;
    }
    font(ui, kit, m);
    inks(ui, &kit.palette, "Scroll", &mut m.scroll, &["argent".into(), "or".into(), livery.metal, livery.colour, "sable".into()]);
    if ext::shown(piece, &m.kind).second {
        inks(ui, &kit.palette, "Back", &mut m.back, &[livery.colour, "gules".into(), "azure".into(), "vert".into(), "or".into()]);
    }
    inks(ui, &kit.palette, "Letters", &mut m.ink, &["sable".into(), livery.colour, "gules".into(), "or".into(), "argent".into()]);
    slider(ui, "Size", &mut m.scale, 0.5..=2.0, 1.0);
    let (other, text, icon) = match above {
        false => (Piece::Slogan, "Move it above the arms", icons::ARROW_UP),
        true => (Piece::Motto, "Move it below the arms", icons::ARROW_DOWN),
    };
    if !other.is_on(a) && ui.button(format!("{icon}  {text}")).clicked() {
        std::mem::swap(&mut a.motto, &mut a.slogan);
        state.open = Some(other);
        state.reveal = true;
    }
}

/// Like [`kinds`], for wide things: two to a row.
fn wide_kinds(
    ui: &mut Ui,
    kit: &mut Kit,
    piece: Piece,
    list: &[Info],
    current: &str,
    now: Achievement,
    put: &dyn Fn(&mut Achievement, &str),
) -> Option<String> {
    let base = stage(&kit.palette, |a| *a = now);
    let salt = format!("wide{piece:?}");
    // The pictures of both scrolls show them in the same place, but each its own words and colours.
    let piece = if piece == Piece::Slogan { Piece::Motto } else { piece };
    wide_grid(ui, list, current, 58.0, &mut |i| {
        parts::alone(kit, &format!("{salt}:{}", i.id), kit.thumbs.design(), 260, piece, || {
            let mut d = base.clone();
            put(&mut d.achievement, i.id);
            d
        })
    })
}

/// Two columns of low, wide pictures.
fn wide_grid(ui: &mut Ui, list: &[Info], current: &str, height: f32, picture: &mut dyn FnMut(&Info) -> Option<TextureHandle>) -> Option<String> {
    let t = tones(ui);
    let width = (ui.available_width() - 6.0) / 2.0;
    let mut chosen = None;
    for pair in list.chunks(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for i in pair {
                let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
                let on = i.id == current;
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, i.name));
                if ui.is_rect_visible(rect) {
                    let line = match on {
                        true => Stroke::new(2.0, t.accent),
                        false if resp.hovered() || resp.has_focus() => Stroke::new(1.0, t.weak),
                        false => Stroke::NONE,
                    };
                    let p = ui.painter();
                    p.rect(rect, 6.0, if resp.hovered() { t.raised } else { t.sunken }, line, egui::StrokeKind::Inside);
                    if let Some(tex) = picture(i) {
                        let s = tex.resolution_vec2();
                        let s = s * ((rect.width() - 14.0) / s.x).min((rect.height() - 22.0) / s.y);
                        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                        p.image(tex.id(), Rect::from_center_size(rect.center() - vec2(0.0, 7.0), s), uv, egui::Color32::WHITE);
                    }
                    let ink = if on { t.text } else { t.weak };
                    p.text(rect.center_bottom() - vec2(0.0, 3.0), Align2::CENTER_BOTTOM, i.name, FontId::proportional(12.5), ink);
                }
                if resp.clicked() {
                    chosen = Some(i.id.to_string());
                }
            }
        });
    }
    chosen
}

/// Opens a list of all lettering, set in the user's words.
fn font(ui: &mut Ui, kit: &mut Kit, m: &mut Motto) {
    widgets::row(ui, "Lettering", |ui| {
        let name = format!("{}  {}", name_in(text::FONTS, &m.font), icons::CARET_DOWN);
        let b = ui.add(egui::Button::new(name).truncate().min_size(vec2(ui.available_width(), 28.0)));
        Popup::menu(&b).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(380.0);
            let query = widgets::search_box(ui, "motto fonts");
            let words: String = m.text.trim().chars().take(16).collect();
            let list: Vec<Info> = text::FONTS.iter().filter(|i| text::font_matches(i, &query)).copied().collect();
            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                let hit = wide_grid(ui, &list, &m.font, 54.0, &mut |i| {
                    // Scripts without these letters show their own.
                    let own = words.is_empty() || !text::missing(&words, i.id).is_empty();
                    let words = if own { text::specimen(i.id) } else { &words };
                    kit.thumbs.get(&format!("lettering:{}:{words}", i.id), 220, || lettering(i.id, words))
                });
                if let Some(id) = hit {
                    m.font = id;
                    ui.close();
                }
            });
        });
    });
}

/// The first word is enough to judge a script, and wide ones have to fit.
fn lettering(font: &str, words: &str) -> Document {
    let word: String = words.split_whitespace().next().unwrap_or("Motto").chars().take(9).collect();
    let mut d = Document::flag("", 4.0, Coat::plain("argent").with(Layer::text(&word, "sable").at(0.5, 0.5, 0.46).txt(|t| t.font = font.into())));
    d.style = Style { kind: "flat".into(), frame: "none".into(), ..Default::default() };
    d.background.margin = 0.0;
    d
}

fn pavilion(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, livery: Livery) {
    let has_crown = a.crown.is_some();
    let Some(p) = &mut a.pavilion else { return };
    let now = Achievement { pavilion: Some(Pavilion { crown: false, ..p.clone() }), ..Default::default() };
    if let Some(id) = kinds(ui, kit, Piece::Pavilion, ext::PAVILIONS, &p.kind, now, &|a, id| a.pavilion.iter_mut().for_each(|p| p.kind = id.into())) {
        p.kind = id;
    }
    fill(ui, kit, "Outside", &mut p.outer, &likely(&livery));
    fill(ui, kit, "Lining", &mut p.lining, &["argent".into(), "or".into(), livery.metal, livery.colour]);
    inks(ui, &kit.palette, "Trim", &mut p.trim, &["or".into(), "argent".into(), livery.metal]);
    if p.kind != "tent" {
        check(ui, if has_crown { "Hang it from the crown" } else { "A crown on top" }, &mut p.crown);
    }
}

fn behind(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, site: &Site) {
    let Some(b) = &mut a.behind else { return };
    let now = Achievement { behind: Some(b.clone()), ..Default::default() };
    if let Some(id) = kinds(ui, kit, Piece::Behind, ext::BEHINDS, &b.kind, now, &|a, id| a.behind.iter_mut().for_each(|b| b.kind = id.into())) {
        b.kind = id;
    }
    if has_figures(&b.kind) {
        caption(ui, "What lies there");
        figure::editor(ui, kit, site, "behind", &mut b.figure);
    } else {
        fill(ui, kit, "Flags", &mut b.figure.fill, &likely(&site.livery));
        slider(ui, "Size", &mut b.figure.scale, 0.4..=1.5, 1.0);
    }
}

fn wreath(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement) {
    let Some(w) = &mut a.wreath else { return };
    let now = Achievement { wreath: Some(Wreath { scale: 1.0, ..w.clone() }), ..Default::default() };
    if let Some(id) = kinds(ui, kit, Piece::Wreath, ext::WREATHS, &w.kind, now, &|a, id| a.wreath.iter_mut().for_each(|w| w.kind = id.into())) {
        w.kind = id;
    }
    fill(ui, kit, "Leaves", &mut w.fill, &["vert".into(), "or".into(), "argent".into(), "tenne".into(), "sable".into()]);
    inks(ui, &kit.palette, "Ribbon", &mut w.second, &["or".into(), "gules".into(), "argent".into(), "azure".into(), "purpure".into()]);
    slider(ui, "Size", &mut w.scale, 0.5..=1.6, 1.0);
}

/// Charges that read well as a small enamelled badge.
const BADGES: &[&str] = &[
    "cross_maltese", "cross_paty", "cross_moline", "mullet", "estoile", "fleur_de_lis", "rose", "thistle", "eagle", "lion_rampant",
    "dove", "sun_in_glory", "crescent", "anchor", "garb", "escallop",
];

fn collar(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, site: &Site) {
    let Some(c) = &mut a.collar else { return };
    let now = Achievement { collar: Some(c.clone()), ..Default::default() };
    if let Some(id) = kinds(ui, kit, Piece::Collar, ext::COLLARS, &c.kind, now, &|a, id| a.collar.iter_mut().for_each(|c| c.kind = id.into())) {
        c.kind = id;
    }
    let shown = ext::shown(Piece::Collar, &c.kind);
    if shown.third {
        ui.add(egui::TextEdit::singleline(&mut c.text).hint_text("Words on the garter").desired_width(f32::INFINITY));
    }
    // Of a plain ribbon only what hangs from it is of metal.
    if c.kind != "ribbon" || !c.badge.is_empty() {
        inks(ui, &kit.palette, "Metal", &mut c.metal, &["or".into(), "argent".into(), "cendree".into()]);
    }
    if shown.second || !c.badge.is_empty() {
        inks(ui, &kit.palette, "Enamel", &mut c.enamel, &[site.livery.colour, "azure".into(), "gules".into(), "vert".into(), "argent".into()]);
    }
    let mut hangs = !c.badge.is_empty();
    if check(ui, "A badge hangs from it", &mut hangs) {
        c.badge = if hangs { Collar::default().badge } else { String::new() };
    }
    if hangs {
        let mut f = Figurine { charge: c.badge.clone(), fill: c.enamel.into(), second: Some(c.metal), ..Default::default() };
        figure::choose(ui, kit, site, "badge", &mut f);
        c.badge = f.charge;
    }
}

fn hardware(ui: &mut Ui, kit: &mut Kit, a: &mut Achievement, livery: Livery, is_flag: bool) {
    let Some(h) = &mut a.hardware else { return };
    if !is_flag {
        ui.weak("Poles suit flags and banners best: choose one under Shape.");
    }
    let mut base = stage(&kit.palette, |a| a.hardware = Some(h.clone()));
    on_flag(&mut base, livery);
    let on_pole = |kit: &mut Kit, i: &Info| {
        kit.thumbs.live(&format!("pole:{}", i.id), kit.thumbs.design(), 160, || {
            let mut d = base.clone();
            d.achievement.hardware.iter_mut().for_each(|h| h.pole = i.id.into());
            d
        })
    };
    if let Some(id) = parts::tiles(ui, kit, "poles", ext::POLES, &h.pole, 4, 8, &on_pole) {
        h.pole = id;
    }
    if h.pole != "none" {
        caption(ui, "Finial, the top of the pole");
        let ink = h.finial_ink;
        let picture = |kit: &mut Kit, i: &Info| {
            let h = Hardware { pole: ext::STUB_POLE.into(), finial: i.id.into(), finial_ink: ink, cords: false, ..Default::default() };
            let mut d = stage(&kit.palette, |a| a.hardware = Some(h));
            d.shape = Shape::of("flag");
            parts::alone(kit, &format!("finial:{}", i.id), kit.thumbs.design(), 160, Piece::Hardware, || d)
        };
        if let Some(id) = parts::tiles(ui, kit, "finials", ext::FINIALS, &h.finial, 4, 8, &picture) {
            h.finial = id;
        }
        inks(ui, &kit.palette, "Pole", &mut h.pole_ink, &["brunatre".into(), "sable".into(), "argent".into(), "or".into(), "tenne".into()]);
        inks(ui, &kit.palette, "Metal", &mut h.finial_ink, &["or".into(), "argent".into(), "cendree".into(), "tenne".into()]);
        check(ui, "Cords and tassels", &mut h.cords);
    }
    check(ui, "Fringe around the cloth", &mut h.fringe);
    if h.fringe || (h.cords && h.pole != "none") {
        inks(ui, &kit.palette, "Thread", &mut h.fringe_ink, &["or".into(), "argent".into(), "gules".into(), "azure".into()]);
    }
}
