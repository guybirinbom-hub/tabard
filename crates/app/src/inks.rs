//! Choosing colours: the tinctures with their engraver's hatching, colours already in the design,
//! recent ones, a free mixer and an eyedropper.

use crate::several::is_metal;
use crate::theme::{self, tones};
use crate::{icons, widgets};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Id, Mesh, Painter, Popup, PopupCloseBehavior, Pos2, Rect, Response, RichText,
    Sense, Shape, Stroke, StrokeKind, Ui,
};
use tabard_core::externals::{self, Piece, Shown};
use tabard_core::style::{self, Colours, Sample};
use tabard_core::{charges, Achievement, ChargeGroup, Coat, CoatStep, CustomArt, Document, Figurine, Fill, Ink, LayerKind, Palette, Rgb, Style, Tincture};

/// What the pickers know about the design and about earlier choices. Lives in egui's memory so that
/// a colour button needs nothing but the ink it edits.
#[derive(Clone, Default)]
struct Desk {
    used: Vec<Ink>,
    recent: Vec<Ink>,
    /// What the open picker offers of these.
    offer: Option<Offer>,
    /// What lies underneath the thing being coloured, for the contrast note.
    ground: Option<Ink>,
    /// The style that the colours being chosen are for, if they are for the design.
    style: Option<Style>,
    /// They are for the field itself, which some styles colour and nothing else.
    of_field: bool,
    /// The button waiting for the eyedropper, and what it brought back.
    probe: Option<Id>,
    /// With the number of the pass it was found in, so that it does not turn up much later.
    found: Option<(Id, Ink, u64)>,
    /// The design cannot be clicked, so no colour can be taken from it.
    covered: bool,
}

/// The colours in use and the recent ones, as they were when a picker opened. They change with every
/// colour that is tried, and rows that come and go would push the mixer away from the pointer.
#[derive(Clone)]
struct Offer {
    picker: Id,
    since: u64,
    seen: u64,
    used: Vec<Ink>,
    recent: Vec<Ink>,
}

fn offer(ui: &Ui) -> (Vec<Ink>, Vec<Ink>) {
    let (picker, now) = (ui.scope_id(), ui.ctx().cumulative_frame_nr());
    desk(ui.ctx(), |d| {
        let open = d.offer.take().filter(|o| o.picker == picker && o.seen + 1 >= now);
        let since = open.as_ref().map_or(now, |o| o.since);
        // What the design uses is only looked up once a picker is open.
        let offer = match open.filter(|_| now > since + 2) {
            Some(o) => Offer { seen: now, ..o },
            None => Offer { picker, since, seen: now, used: d.used.clone(), recent: d.recent.iter().filter(|i| !d.used.contains(i)).copied().collect() },
        };
        let lists = (offer.used.clone(), offer.recent.clone());
        d.offer = Some(offer);
        lists
    })
}

fn desk<T>(ctx: &egui::Context, f: impl FnOnce(&mut Desk) -> T) -> T {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default::<Desk>(Id::unique("ink desk"))))
}

/// Tells the pickers which colours the design uses. Call once per frame.
pub fn refresh(ctx: &egui::Context, doc: &Document) {
    // Only an open picker shows them.
    if Popup::is_any_open(ctx) {
        let used = used(doc);
        desk(ctx, |d| d.used = used);
    }
}

/// Runs `add` with the contrast of chosen colours judged against `ground`.
pub fn on_ground<T>(ui: &mut Ui, ground: Option<Ink>, add: impl FnOnce(&mut Ui) -> T) -> T {
    let before = desk(ui.ctx(), |d| std::mem::replace(&mut d.ground, ground));
    let out = add(ui);
    desk(ui.ctx(), |d| d.ground = before);
    out
}

/// Runs `add` with colours shown as `style` draws them too, where that is something else. None for
/// colours that no style changes.
pub fn in_style<T>(ui: &mut Ui, style: Option<&Style>, add: impl FnOnce(&mut Ui) -> T) -> T {
    let style = style.filter(|s| style::colours(&s.kind) != Colours::Shown).cloned();
    let before = desk(ui.ctx(), |d| std::mem::replace(&mut d.style, style));
    let out = add(ui);
    desk(ui.ctx(), |d| d.style = before);
    out
}

/// Runs `add` with chosen colours taken as those of the field, if `field`.
pub fn of_field<T>(ui: &mut Ui, field: bool, add: impl FnOnce(&mut Ui) -> T) -> T {
    let before = desk(ui.ctx(), |d| std::mem::replace(&mut d.of_field, field));
    let out = add(ui);
    desk(ui.ctx(), |d| d.of_field = before);
    out
}

/// Whether the coat at the end of `path` is the field as far as styles are concerned that colour
/// only that: the design itself and its quarters, but not a small shield lying on it.
pub fn is_field(path: &[CoatStep]) -> bool {
    path.iter().all(|s| matches!(s, CoatStep::Part(_)))
}

/// Whether a colour can be seen in a style, on the field or on what lies on it. Where it cannot, none
/// is to be chosen either: one would change the design without noticing.
pub fn shows(kind: &str, field: bool) -> bool {
    style::colours(kind).can_be_seen(field)
}

/// Why no colour can be chosen here now, if that is so.
pub fn locked(ctx: &egui::Context) -> Option<String> {
    let (style, field) = desk(ctx, |d| (d.style.clone(), d.of_field));
    style.filter(|s| !shows(&s.kind, field)).and_then(|s| why_locked(&s.kind))
}

/// The same in words for a style, whatever the colour is for.
pub fn why_locked(kind: &str) -> Option<String> {
    let name = crate::styles::library::style_name(kind);
    fate(kind).map(|f| format!("{f} Colours cannot be changed in {name}. They are kept for other styles."))
}

/// What the style makes of colours, where that may surprise.
pub fn fate(kind: &str) -> Option<String> {
    let name = crate::styles::library::style_name(kind);
    Some(match style::colours(kind) {
        Colours::Shown => return None,
        Colours::Lines => format!("{name} prints in one ink. It shows colours only as lines."),
        Colours::Own => format!("{name} has its own colours. Yours do not show."),
        Colours::Glow => format!("{name} keeps surfaces dark. Your colours show in the glowing lines."),
        Colours::Field => format!("{name} colours only the field. Everything on it is printed in one ink."),
        Colours::Bare => format!("{name} shows no colours, only the lines."),
    })
}

/// [`fate`] as a note with a way to another style. True if that was clicked.
pub fn note_fate(ui: &mut Ui, kind: &str, link: bool) -> bool {
    let Some(text) = fate(kind) else { return false };
    let more = match style::colours(kind) {
        Colours::Glow => "Other styles show them everywhere.",
        Colours::Field => "Other colours are locked, and kept for other styles.",
        _ => "They are locked, and kept for other styles.",
    };
    let t = tones(ui);
    egui::Frame::new().fill(t.sunken).corner_radius(6.0).inner_margin(egui::Margin::symmetric(10, 7)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.add(egui::Label::new(RichText::new(format!("{text} {more}")).size(14.0)).wrap());
        link && ui.link("Choose another style").clicked()
    })
    .inner
}

fn remember(ctx: &egui::Context, ink: Ink) {
    desk(ctx, |d| {
        d.recent.retain(|i| *i != ink);
        d.recent.insert(0, ink);
        d.recent.truncate(8);
    });
}

// ---- Eyedropper ----

pub fn is_probing(ctx: &egui::Context) -> bool {
    desk(ctx, |d| d.probe.is_some())
}

/// Tells the pickers whether something lies over the design. Picking from it ends then. Call once per frame.
pub fn cover(ctx: &egui::Context, covered: bool) {
    desk(ctx, |d| d.covered = covered);
    if covered {
        finish_probe(ctx, None);
    }
}

/// Ends picking from the canvas, with or without a result.
pub fn finish_probe(ctx: &egui::Context, ink: Option<Ink>) {
    let now = ctx.cumulative_pass_nr();
    desk(ctx, |d| {
        if let Some(id) = d.probe.take() {
            d.found = ink.map(|i| (id, i, now));
        }
    });
}

// ---- Colours of a design ----

pub type Assets = std::collections::BTreeMap<String, CustomArt>;

fn is_natural(charge: &str, proper: bool) -> bool {
    proper && charges::get(charge).is_some_and(|c| c.proper)
}

/// Whether something is imported artwork that keeps its own colours.
pub fn has_own(charge: &str, assets: &Assets) -> bool {
    charge.strip_prefix("custom:").and_then(|k| assets.get(k)).is_some_and(|a| !a.tintable)
}

/// Whether the fill of a charge is to be seen, rather than colours it has from elsewhere.
pub fn shows_fill(g: &ChargeGroup, assets: &Assets) -> bool {
    !is_natural(&g.charge, g.proper) && !g.counterchanged && !(g.detail && has_own(&g.charge, assets))
}

/// Which further colours of a charge are to be seen. It may have kept some from the one before it.
fn shows_more(charge: &str, detail: bool, assets: &Assets) -> [bool; 2] {
    let known = charges::get(charge).map_or(if has_own(charge, assets) { 1 } else { 3 }, |c| c.colors);
    [detail && known > 1, detail && known > 2]
}

/// Visits every colour of a coat and the coats inside it; with `seen` only those that show.
pub fn visit_coat(coat: &mut Coat, seen: Option<&Assets>, f: &mut dyn FnMut(&mut Ink)) {
    let shown = if seen.is_some() { crate::several::parts_shown(coat) } else { usize::MAX };
    let mut fill = |fill: &mut Fill| fill.inks_mut().into_iter().for_each(&mut *f);
    coat.parts.iter_mut().take(shown).filter(|p| p.coat.is_none()).for_each(|p| fill(&mut p.fill));
    for l in coat.layers.iter_mut().filter(|l| l.visible || seen.is_none()) {
        let mut stroke = |s: &mut tabard_core::Stroke| {
            if s.width > 0.0 {
                f(&mut s.ink);
            }
        };
        match &mut l.kind {
            LayerKind::Ordinary(o) => {
                stroke(&mut o.edge);
                if !o.counterchanged || seen.is_none() {
                    o.fill.inks_mut().into_iter().for_each(&mut *f);
                }
            }
            LayerKind::Charges(g) => {
                stroke(&mut g.outline);
                if seen.is_none_or(|a| shows_fill(g, a)) {
                    g.fill.inks_mut().into_iter().for_each(&mut *f);
                }
                let more = seen.map_or([true; 2], |a| shows_more(&g.charge, g.detail, a));
                [&mut g.second, &mut g.third].into_iter().zip(more).filter(|m| m.1).filter_map(|m| m.0.as_mut()).for_each(&mut *f);
            }
            LayerKind::Text(t) => {
                stroke(&mut t.outline);
                f(&mut t.ink);
            }
            LayerKind::Inset(i) => {
                stroke(&mut i.edge);
                visit_coat(&mut i.coat, seen, f);
            }
            LayerKind::Drawing(d) => {
                stroke(&mut d.stroke);
                d.fill.iter_mut().flat_map(|x| x.inks_mut()).for_each(&mut *f);
            }
        }
    }
    coat.parts.iter_mut().take(shown).filter_map(|p| p.coat.as_mut()).for_each(|c| visit_coat(c, seen, f));
}

/// The same for what is around the shield.
fn visit_achievement(a: &mut Achievement, seen: Option<&Assets>, f: &mut dyn FnMut(&mut Ink)) {
    let all = seen.is_none();
    let shown = |piece, kind: &str| if all { Shown { second: true, third: true } } else { externals::shown(piece, kind) };
    let mut figure = |g: &mut Figurine| {
        if seen.is_none_or(|a| !is_natural(&g.charge, g.proper) && !has_own(&g.charge, a)) {
            g.fill.inks_mut().into_iter().for_each(&mut *f);
        }
        let more = seen.map_or([true; 2], |a| shows_more(&g.charge, true, a));
        [&mut g.second, &mut g.third].into_iter().zip(more).filter(|m| m.1).filter_map(|m| m.0.as_mut()).for_each(&mut *f);
    };
    if let Some(s) = &mut a.supporters {
        s.dexter.iter_mut().chain(&mut s.sinister).for_each(&mut figure);
    }
    if let Some(b) = &mut a.behind {
        figure(&mut b.figure);
    }
    if let Some(c) = &mut a.crest {
        figure(&mut c.figure);
        if all || !c.between.is_empty() {
            c.between_fill.iter_mut().flat_map(Fill::inks_mut).for_each(&mut *f);
        }
    }
    if let Some(h) = &mut a.helm {
        if all || h.kind != "royal" {
            [&mut h.metal, &mut h.trim].into_iter().for_each(&mut *f);
        }
        if all || h.torse {
            [&mut h.torse_inks.0, &mut h.torse_inks.1].into_iter().for_each(&mut *f);
        }
    }
    if let Some(m) = &mut a.mantling {
        m.outer.inks_mut().into_iter().chain(m.lining.inks_mut()).for_each(&mut *f);
    }
    if let Some(c) = &mut a.crown {
        let shown = shown(Piece::Crown, &c.kind);
        // A hat has nothing but its cloth.
        let metal = all || !c.kind.starts_with("galero");
        [(&mut c.metal, metal), (&mut c.cap, shown.second), (&mut c.gems, shown.third)].into_iter().filter(|i| i.1).for_each(|i| f(i.0));
    }
    for m in a.motto.iter_mut().chain(&mut a.slogan) {
        f(&mut m.scroll);
        if all || m.kind != "strap" {
            f(&mut m.back);
        }
        f(&mut m.ink);
    }
    if let Some(c) = &mut a.compartment {
        c.fill.inks_mut().into_iter().for_each(&mut *f);
        if shown(Piece::Compartment, &c.kind).second {
            f(&mut c.second);
        }
    }
    if let Some(p) = &mut a.pavilion {
        p.outer.inks_mut().into_iter().chain(p.lining.inks_mut()).for_each(&mut *f);
        f(&mut p.trim);
    }
    if let Some(w) = &mut a.wreath {
        w.fill.inks_mut().into_iter().for_each(&mut *f);
        f(&mut w.second);
    }
    if let Some(c) = &mut a.collar {
        f(&mut c.metal);
        if shown(Piece::Collar, &c.kind).second || !c.badge.is_empty() {
            f(&mut c.enamel);
        }
    }
    if let Some(h) = &mut a.hardware {
        let pole = h.pole != "none";
        if all || pole {
            [&mut h.pole_ink, &mut h.finial_ink].into_iter().for_each(&mut *f);
        }
        if all || h.fringe || (h.cords && pole) {
            f(&mut h.fringe_ink);
        }
    }
}

/// Colours that can be seen, most frequent first.
pub fn used(doc: &Document) -> Vec<Ink> {
    let mut seen: Vec<(Ink, usize)> = vec![];
    let mut note = |i: &mut Ink| match seen.iter_mut().find(|s| s.0 == *i) {
        Some(s) => s.1 += 1,
        None => seen.push((*i, 1)),
    };
    visit_coat(&mut doc.coat.clone(), Some(&doc.assets), &mut note);
    visit_achievement(&mut doc.achievement.clone(), Some(&doc.assets), &mut note);
    seen.sort_by_key(|s| std::cmp::Reverse(s.1));
    seen.into_iter().map(|s| s.0).collect()
}

/// Colours of the field itself, also in its quarters.
pub fn used_on_field(doc: &Document) -> Vec<Ink> {
    fn collect(coat: &Coat, to: &mut Vec<Ink>) {
        for p in coat.parts.iter().take(crate::several::parts_shown(coat)) {
            match &p.coat {
                Some(c) => collect(c, to),
                None => to.extend(p.fill.inks()),
            }
        }
    }
    let mut v = vec![];
    collect(&doc.coat, &mut v);
    v
}

/// Replaces a colour everywhere in the design, also where it does not show now.
pub fn replace(doc: &mut Document, from: Ink, to: Ink) {
    let mut f = |i: &mut Ink| {
        if *i == from {
            *i = to;
        }
    };
    visit_coat(&mut doc.coat, None, &mut f);
    visit_achievement(&mut doc.achievement, None, &mut f);
}

// ---- Drawing swatches ----

/// Lines an engraver uses for a tincture: angles in degrees (0 = level) and whether it is dotted.
fn hatching(t: Tincture) -> (&'static [f32], bool) {
    match t {
        Tincture::Or => (&[], true),
        Tincture::Gules => (&[90.0], false),
        Tincture::Azure => (&[0.0], false),
        Tincture::Vert => (&[45.0], false),
        Tincture::Purpure => (&[-45.0], false),
        Tincture::Sable => (&[0.0, 90.0], false),
        Tincture::Tenne => (&[-45.0, 0.0], false),
        Tincture::Sanguine => (&[45.0, -45.0], false),
        Tincture::Murrey => (&[45.0, 90.0], false),
        _ => (&[], false),
    }
}

fn hatch(p: &Painter, r: Rect, t: Tincture, ink: Color32) {
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    let (angles, dots) = hatching(t);
    let stroke = Stroke::new(0.9, ink);
    let reach = r.width() + r.height();
    for a in angles {
        let dir = egui::Vec2::angled(a.to_radians());
        let n = (reach / 3.4) as i32;
        for i in -n..=n {
            let c = r.center() + dir.rot90() * (i as f32 * 3.4);
            p.line_segment([c - dir * reach, c + dir * reach], stroke);
        }
    }
    if dots {
        let mut y = r.min.y + 2.5;
        let mut shift = 0.0;
        while y < r.max.y {
            let mut x = r.min.x + 2.0 + shift;
            while x < r.max.x {
                p.circle_filled(pos2(x, y), 0.75, ink);
                x += 5.0;
            }
            y += 3.6;
            shift = 2.5 - shift;
        }
    }
}

/// Black or white, whichever reads better on a colour.
pub fn mark_on(c: Rgb) -> Color32 {
    if c.luminance() > 0.3 { Color32::from_black_alpha(200) } else { Color32::from_white_alpha(230) }
}

pub fn swatch(p: &Painter, r: Rect, c: Rgb, outline: Stroke) {
    p.rect(r, 5.0, widgets::color(c), outline, StrokeKind::Inside);
}

/// What `sample` tells, in a small area.
fn paint_sample(p: &Painter, r: Rect, s: &Sample) {
    match s {
        Sample::Flat(c) => {
            p.rect_filled(r, 0.0, widgets::color(*c));
        }
        Sample::Lines { angles, dots, weight, ink, paper } => {
            p.rect_filled(r, 0.0, widgets::color(*paper));
            const GAP: f32 = 4.0;
            let (p, ink) = (p.with_clip_rect(r.intersect(p.clip_rect())), widgets::color(*ink));
            let reach = r.width() + r.height();
            for a in angles {
                let dir = egui::Vec2::angled((*a as f32).to_radians());
                let n = (reach / GAP) as i32;
                for i in -n..=n {
                    let c = r.center() + dir.rot90() * (i as f32 * GAP);
                    p.line_segment([c - dir * reach, c + dir * reach], Stroke::new(GAP * *weight as f32, ink));
                }
            }
            let mut spot = r.min + vec2(2.5, 3.0);
            while *dots && spot.y < r.max.y {
                while spot.x < r.max.x {
                    p.circle_filled(spot, 1.0, ink);
                    spot.x += 5.0;
                }
                spot = pos2(if spot.x - r.max.x > 2.5 { r.min.x + 2.5 } else { r.min.x + 5.0 }, spot.y + 4.0);
            }
        }
    }
}

/// "Gules (red)", or the hex code of a free colour.
pub fn describe(ink: Ink) -> String {
    match ink {
        Ink::T(t) => {
            let (name, plain) = (t.name(), t.plain());
            if name.eq_ignore_ascii_case(plain) { name.into() } else { format!("{name} ({plain})") }
        }
        Ink::Custom(c) => c.css(),
    }
}

/// Small clickable swatch. Grey ring when it is the current one.
pub fn chip(ui: &mut Ui, palette: &Palette, ink: Ink, size: egui::Vec2, current: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let t = tones(ui);
    let c = palette.resolve(ink);
    let line = if current || resp.hovered() { Stroke::new(1.5, t.text) } else { Stroke::new(1.0, t.line) };
    swatch(ui.painter(), rect, c, line);
    if current {
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icons::CHECK, theme::icon(15.0), mark_on(c));
    }
    let name = describe(ink);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ColorWell, true, current, &name));
    resp.on_hover_text(name)
}

/// A classic tincture: colour, name, everyday word and hatching.
fn tincture_tile(ui: &mut Ui, palette: &Palette, tin: Tincture, current: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(66.0, 60.0), Sense::click());
    let t = tones(ui);
    let c = palette.get(tin);
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), 36.0));
    let p = ui.painter();
    let line = if current { Stroke::new(2.0, t.accent) } else if resp.hovered() { Stroke::new(1.5, t.text) } else { Stroke::new(1.0, t.line) };
    swatch(p, top, c, line);
    let patch = Rect::from_min_max(pos2(top.max.x - 19.0, top.max.y - 17.0), top.max - vec2(3.0, 3.0));
    p.rect_filled(patch, 2.0, Color32::from_rgb(0xf3, 0xec, 0xdd));
    // In a style that shows something else than the colour, that.
    let raw = palette.get(tin);
    let sample = desk(ui.ctx(), |d| d.style.clone()).and_then(|s| style::sample(&s, tin.into(), raw));
    let square = if sample.is_some() { "what this style makes of it" } else { "how engravers draw it" };
    match sample {
        Some(s) => paint_sample(p, patch.shrink(1.0), &s),
        None => hatch(p, patch.shrink(1.0), tin, Color32::from_rgb(0x3a, 0x2e, 0x26)),
    }
    if current {
        p.text(top.left_center() + vec2(12.0, 0.0), Align2::CENTER_CENTER, icons::CHECK, theme::icon(16.0), mark_on(c));
    }
    p.text(pos2(rect.min.x + 1.0, top.max.y + 7.0), Align2::LEFT_CENTER, tin.name(), theme::bold(13.0), t.text);
    p.text(pos2(rect.min.x + 1.0, top.max.y + 19.0), Align2::LEFT_CENTER, tin.plain(), FontId::proportional(12.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ColorWell, true, current, tin.name()));
    resp.on_hover_text(format!("{} ({}). The small square shows {square}.", tin.name(), tin.plain()))
}

// ---- The picker ----

/// Stands where a colour could be chosen in another style.
fn padlock(ui: &mut Ui, width: f32, why: &str) {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let t = tones(ui);
    ui.painter().rect(rect, 5.0, t.sunken, Stroke::new(1.0, t.line), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icons::LOCK_SIMPLE, theme::icon(14.0), t.weak);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColorWell, false, "Colour, locked"));
    resp.on_hover_text(why);
}

/// Swatch that opens the colour picker. True when the ink changed.
pub fn button(ui: &mut Ui, palette: &Palette, ink: &mut Ink) -> bool {
    button_of(ui, palette, ink, 46.0)
}

/// [`button`] of another width.
pub fn button_of(ui: &mut Ui, palette: &Palette, ink: &mut Ink, width: f32) -> bool {
    if let Some(why) = locked(ui.ctx()) {
        padlock(ui, width, &why);
        return false;
    }
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 26.0), Sense::click());
    let t = tones(ui);
    let c = palette.resolve(*ink);
    let line = Stroke::new(1.0, if resp.hovered() { t.text } else { t.line });
    let style = desk(ui.ctx(), |d| d.style.clone());
    swatch(ui.painter(), rect, c, line);
    if let Some(s) = style.as_ref().and_then(|s| style::sample(s, *ink, c)) {
        // The right half is what becomes of it.
        let half = Rect::from_min_max(pos2(rect.center().x, rect.min.y + 1.0), rect.max - vec2(1.0, 1.0));
        paint_sample(ui.painter(), half, &s);
        ui.painter().rect_stroke(rect, 5.0, line, StrokeKind::Inside);
    }
    let name = describe(*ink);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColorWell, true, &name));
    let tip = match style.as_ref().and_then(|s| fate(&s.kind)) {
        Some(f) => format!("{name}. {f}"),
        None => name,
    };
    attach(ui, &resp.on_hover_text(tip), palette, ink)
}

/// Whether a charge has the colours of nature.
pub fn natural(ui: &mut Ui, on: &mut bool) {
    let why = locked(ui.ctx());
    ui.add_enabled(why.is_none(), egui::Checkbox::new(on, "Natural colours (proper)")).on_disabled_hover_text(why.unwrap_or_default());
}

/// Opens the colour picker when `resp` is clicked. True when the ink changed.
pub fn attach(ui: &mut Ui, resp: &Response, palette: &Palette, ink: &mut Ink) -> bool {
    let id = resp.id;
    let now = ui.ctx().cumulative_pass_nr();
    let found = desk(ui.ctx(), |d| d.found.take_if(|(to, ..)| *to == id)).filter(|f| now - f.2 <= 5);
    let mut changed = false;
    if let Some((_, i, _)) = found {
        *ink = i;
        remember(ui.ctx(), i);
        changed = true;
    }
    changed | Popup::menu(resp)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| picker(ui, palette, ink, Some(id)))
        .is_some_and(|r| r.inner)
}

/// The full picker. `probe`: id that receives the result of the eyedropper.
pub fn picker(ui: &mut Ui, palette: &Palette, ink: &mut Ink, probe: Option<Id>) -> bool {
    let start = *ink;
    ui.set_width(282.0);
    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
    if let Some(s) = desk(ui.ctx(), |d| d.style.clone()) {
        note_fate(ui, &s.kind, false);
    }
    let (classic, rest) = Tincture::ALL.split_at(8);
    for row in classic.chunks(4) {
        ui.horizontal(|ui| {
            for t in row {
                if tincture_tile(ui, palette, *t, *ink == Ink::T(*t)).clicked() {
                    *ink = Ink::T(*t);
                }
            }
        });
    }
    let rest: Vec<Ink> = rest.iter().map(|t| Ink::T(*t)).collect();
    chips(ui, palette, "Rarer tinctures", &rest, ink);
    let ground = desk(ui.ctx(), |d| d.ground);
    let (used, recent) = offer(ui);
    chips(ui, palette, "In this design", &used, ink);
    chips(ui, palette, "Recent", &recent, ink);
    if *ink != start {
        remember(ui.ctx(), *ink);
    }
    ui.separator();
    // Whatever is above it, what is being dragged or typed in stays the same thing.
    let id = ui.scope_id().with("mixer");
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| mixer(ui, palette, ink, probe));
    if let Some(g) = ground {
        verdict(ui, palette, *ink, g);
    }
    *ink != start
}

fn chips(ui: &mut Ui, palette: &Palette, title: &str, list: &[Ink], ink: &mut Ink) {
    if list.is_empty() {
        return;
    }
    ui.label(RichText::new(title).size(12.5).color(tones(ui).weak));
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(282.0);
        for i in list.iter().take(16) {
            if chip(ui, palette, *i, vec2(30.0, 24.0), *i == *ink).clicked() {
                *ink = *i;
            }
        }
    });
}

fn mixer(ui: &mut Ui, palette: &Palette, ink: &mut Ink, probe: Option<Id>) {
    let c = palette.resolve(*ink);
    let open_id = ui.scope_id().with("mix");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(matches!(ink, Ink::Custom(_)));
    ui.horizontal(|ui| {
        ui.weak("Hex");
        if let Some(c) = hex_field(ui, c) {
            *ink = Ink::Custom(c);
        }
        widgets::toggle(ui, &mut open, icons::SLIDERS_HORIZONTAL, "Mix a colour of your own");
        if let Some(id) = probe.filter(|_| !desk(ui.ctx(), |d| d.covered)) {
            if widgets::icon_button(ui, icons::EYEDROPPER, "Take a colour from the design").clicked() {
                desk(ui.ctx(), |d| d.probe = Some(id));
                ui.close();
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(open_id, open));
    if open {
        if let Some(c) = hsv_field(ui, c) {
            *ink = Ink::Custom(c);
        }
    }
}

fn hex_field(ui: &mut Ui, c: Rgb) -> Option<Rgb> {
    let id = ui.scope_id().with("hex");
    let mut hex = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| c.css());
    let r = ui.add(egui::TextEdit::singleline(&mut hex).desired_width(86.0));
    let parsed = Rgb::parse(&hex);
    if r.has_focus() && parsed.is_none() {
        ui.painter().rect_stroke(r.rect, 5.0, Stroke::new(1.0, tones(ui).accent), StrokeKind::Outside);
    }
    let typing = r.has_focus(); // Asking inside `data_mut` would lock up.
    ui.data_mut(|d| {
        if typing {
            d.insert_temp(id, hex);
        } else {
            d.remove::<String>(id);
        }
    });
    if r.changed() { parsed } else { None }
}

/// Hue, saturation, value: 0..1 each.
type Hsv = [f32; 3];

fn to_hsv(c: Rgb) -> Hsv {
    let [r, g, b] = [c.0, c.1, c.2].map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d <= 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0, if max > 0.0 { d / max } else { 0.0 }, max]
}

fn from_hsv([h, s, v]: Hsv) -> Rgb {
    let f = |n: f32| {
        let k = (n + h * 6.0).rem_euclid(6.0);
        let x = v - v * s * k.min(4.0 - k).clamp(0.0, 1.0);
        (x * 255.0).round() as u8
    };
    Rgb(f(5.0), f(3.0), f(1.0))
}

/// Square of saturation and brightness over a strip of hues.
fn hsv_field(ui: &mut Ui, c: Rgb) -> Option<Rgb> {
    // Greys and black have no hue of their own, so the handle's place is remembered.
    let id = ui.scope_id().with("hsv");
    let mut hsv = ui.data(|d| d.get_temp::<Hsv>(id)).filter(|h| from_hsv(*h) == c).unwrap_or_else(|| to_hsv(c));
    let width = 282.0;
    let square = strip(ui, vec2(width, 120.0), (24, 12), &mut |x, y| from_hsv([hsv[0], x, 1.0 - y]));
    let hues = strip(ui, vec2(width, 16.0), (36, 1), &mut |x, _| from_hsv([x, 1.0, 1.0]));
    let mut changed = false;
    if let Some((x, y)) = grabbed(&square) {
        (hsv[1], hsv[2]) = (x, 1.0 - y);
        changed = true;
    }
    if let Some((x, _)) = grabbed(&hues) {
        hsv[0] = x.min(0.9999);
        changed = true;
    }
    let p = ui.painter();
    let ring = |at: Pos2, r: f32, c: Rgb| {
        p.circle(at, r, widgets::color(c), Stroke::new(2.0, Color32::WHITE));
        p.circle_stroke(at, r + 1.5, Stroke::new(1.0, Color32::from_black_alpha(140)));
    };
    let at = |r: Rect, x: f32, y: f32| r.min + vec2(x * r.width(), y * r.height());
    ring(at(square.rect, hsv[1], 1.0 - hsv[2]), 6.0, from_hsv(hsv));
    ring(at(hues.rect, hsv[0], 0.5), 7.0, from_hsv([hsv[0], 1.0, 1.0]));
    let new = from_hsv(hsv);
    ui.data_mut(|d| d.insert_temp(id, hsv));
    if square.drag_stopped() || hues.drag_stopped() {
        remember(ui.ctx(), Ink::Custom(new));
    }
    (changed && new != c).then_some(new)
}

fn grabbed(r: &Response) -> Option<(f32, f32)> {
    let p = r.interact_pointer_pos()?;
    let q = (p - r.rect.min) / r.rect.size();
    Some((q.x.clamp(0.0, 1.0), q.y.clamp(0.0, 1.0)))
}

/// Area filled with colours that change smoothly over both axes (0..1).
fn strip(ui: &mut Ui, size: egui::Vec2, (nx, ny): (u32, u32), color: &mut dyn FnMut(f32, f32) -> Rgb) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let mut m = Mesh::default();
    for j in 0..=ny {
        for i in 0..=nx {
            let (x, y) = (i as f32 / nx as f32, j as f32 / ny as f32);
            m.colored_vertex(rect.min + vec2(x * rect.width(), y * rect.height()), widgets::color(color(x, y)));
            if i < nx && j < ny {
                let a = j * (nx + 1) + i;
                m.add_triangle(a, a + 1, a + nx + 1);
                m.add_triangle(a + 1, a + nx + 1, a + nx + 2);
            }
        }
    }
    ui.painter().add(Shape::mesh(m));
    ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, tones(ui).line), StrokeKind::Outside);
    resp
}

/// Whether two colours tell apart, and what the rule of tincture says. `None` = all is well.
pub fn clash(palette: &Palette, ink: Ink, ground: Ink) -> Option<String> {
    let ratio = palette.resolve(ink).contrast(palette.resolve(ground));
    let under = describe(ground);
    let advice = if is_metal(ground) { "Try red, blue, green, purple or black." } else { "Try gold or white." };
    if ink == ground {
        return Some(format!("The same as the {under} beneath it, so it will not show."));
    }
    if ratio < 1.6 {
        return Some(format!("Hard to see on {under}. {advice}"));
    }
    let classic = |i: Ink| matches!(i, Ink::T(t) if matches!(t.class(), tabard_core::color::TinctureClass::Metal | tabard_core::color::TinctureClass::Colour));
    if classic(ink) && classic(ground) && is_metal(ink) == is_metal(ground) {
        let what = if is_metal(ink) { "Metal on metal" } else { "Colour on colour" };
        return Some(format!("{what}: heralds avoid it because it reads badly from afar. {advice}"));
    }
    None
}

fn verdict(ui: &mut Ui, palette: &Palette, ink: Ink, ground: Ink) {
    let t = tones(ui);
    let (icon, color, text) = match clash(palette, ink, ground) {
        Some(text) => (icons::WARNING, t.accent.lerp_to_gamma(t.text, 0.3), text),
        None => (icons::SEAL_CHECK, t.weak, format!("Stands out well on {}.", describe(ground))),
    };
    ui.horizontal_top(|ui| {
        // Room for the longest, as a popup at the foot of the window grows upwards.
        ui.set_min_height(52.0);
        ui.label(RichText::new(icon).font(theme::icon(17.0)).color(color));
        ui.add(egui::Label::new(RichText::new(text).size(13.0).color(color)).wrap());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::Layer;

    #[test]
    fn hsv_round_trips() {
        for c in [0x000000, 0xffffff, 0x96211d, 0x24407c, 0x2b5f3a, 0xd9a640, 0x808080, 0xff00ff] {
            let c = Rgb::hex(c);
            let d = from_hsv(to_hsv(c));
            assert!(c.0.abs_diff(d.0) < 2 && c.1.abs_diff(d.1) < 2 && c.2.abs_diff(d.2) < 2, "{c} became {d}");
        }
    }

    #[test]
    fn colours_are_found_and_replaced_everywhere() {
        let inner = Coat::plain("or").with(Layer::charge("mullet", "gules"));
        let mut doc = Document::new("t", "heater", Coat::plain("azure").with(Layer::inset("heater", inner)));
        assert_eq!(used(&doc).len(), 3);
        replace(&mut doc, "gules".into(), "vert".into());
        assert!(used(&doc).contains(&"vert".into()) && !used(&doc).contains(&"gules".into()));
    }

    #[test]
    fn colours_in_use_are_those_that_show() {
        let two: Vec<Fill> = vec!["azure".into(), "or".into(), "vert".into()];
        let of = |coat: Coat| used(&Document::new("t", "heater", coat));
        assert_eq!(of(Coat { division: Default::default(), ..Coat::divided("per_pale", two.clone()) }), ["azure".into()]);
        assert_eq!(of(Coat::divided("per_pale", two.clone())).len(), 2);
        assert_eq!(of(Coat::divided("barry", two.clone())).len(), 3);
        let field = || Coat::divided("per_pale", two[..2].to_vec());
        assert_eq!(of(field().with(Layer::ordinary("fess", "gules").ord(|o| o.counterchanged = true))).len(), 2);
        assert_eq!(of(field().with(Layer::charge("oak", "gules").grp(|g| g.proper = true))).len(), 2);
        // Without natural colours there is nothing else to show.
        let bare = &charges::all().iter().find(|c| !c.proper).unwrap().id;
        assert_eq!(of(field().with(Layer::charge(bare, "gules").grp(|g| g.proper = true))).len(), 3);
        // Nor does it show a second colour that it kept from another charge.
        let one = &charges::all().iter().find(|c| c.colors < 2).unwrap().id;
        assert_eq!(of(field().with(Layer::charge(one, "gules").grp(|g| g.second = Some("sable".into())))).len(), 3);
    }

    /// Whatever changes the picture is listed, and all of it can be replaced.
    #[test]
    fn colours_around_the_shield_are_found_where_they_show() {
        let mark = Ink::Custom(Rgb::hex(0x12ab56));
        let mut base = Document::new("t", "heater", Coat::plain("azure"));
        for p in Piece::ALL {
            p.add(&mut base);
        }
        let mut all = vec![];
        let mut count = 0;
        visit_achievement(&mut base.achievement.clone(), None, &mut |i| all.push(*i));
        for (n, was) in all.iter().enumerate() {
            let mut doc = base.clone();
            count = 0;
            visit_achievement(&mut doc.achievement, None, &mut |i| {
                if count == n {
                    *i = mark;
                }
                count += 1;
            });
            let differs = tabard_core::render(&doc, &Default::default()).svg != tabard_core::render(&base, &Default::default()).svg;
            assert!(!differs || used(&doc).contains(&mark), "{n} shows");
            replace(&mut doc, mark, *was);
            assert!(doc.achievement == base.achievement, "{n} is not replaced");
        }
        assert!(count > 20, "{count}");
    }

    #[test]
    fn the_rule_of_tincture() {
        let p = Palette::default();
        assert!(clash(&p, "or".into(), "azure".into()).is_none());
        assert!(clash(&p, "or".into(), "argent".into()).is_some());
        assert!(clash(&p, "gules".into(), "azure".into()).is_some());
        assert!(clash(&p, "gules".into(), "gules".into()).unwrap().contains("same"));
    }
}
