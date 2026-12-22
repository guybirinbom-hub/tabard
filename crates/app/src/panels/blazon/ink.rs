//! Blazon in colours: every word in the ink of what it means, tinctures with a swatch beneath.

use crate::preview::Thumbs;
use crate::theme::{self, tones, Tones};
use crate::widgets::color;
use eframe::egui::{self, pos2, text::CCursor, text::LayoutJob, vec2, Color32, FontId, Galley, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextFormat, Ui};
use std::sync::Arc;
use tabard_core::blazon::{glossary, Word, WordKind};
use tabard_core::{palettes, Document};

/// Colours of the kinds of words, on dark and on light.
const KINDS: &[(&str, &[WordKind], u32, u32)] = &[
    ("field", &[WordKind::Division, WordKind::Line], 0xc3a2dc, 0x74469a),
    ("bands", &[WordKind::Ordinary], 0xe0a94e, 0x935d08),
    ("charges", &[WordKind::Charge, WordKind::Arms], 0x86c39a, 0x2c7044),
];

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn ink_of(ui: &Ui, w: &Word, t: &Tones) -> Color32 {
    if let Some(ink) = w.ink {
        return legible(color(palettes::all()[0].resolve(ink)), t);
    }
    let dark = ui.visuals().dark_mode;
    let kind = KINDS.iter().find(|k| k.1.contains(&w.kind)).map(|k| hex(if dark { k.2 } else { k.3 }));
    kind.unwrap_or(match w.kind {
        WordKind::Unknown => warning(ui),
        _ => t.text,
    })
}

pub fn warning(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode { hex(0xf0806a) } else { hex(0xb3261a) }
}

/// The colour moved towards that of the text until it can be read on the page.
fn legible(c: Color32, t: &Tones) -> Color32 {
    let light = |c: Color32| {
        let f = |v: u8| (v as f32 / 255.0).powf(2.2);
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let page = light(t.sunken);
    let contrast = |c: Color32| {
        let l = light(c);
        (l.max(page) + 0.05) / (l.min(page) + 0.05)
    };
    (0..=10).map(|i| c.lerp_to_gamma(t.text, i as f32 / 10.0)).find(|c| contrast(*c) >= 3.8).unwrap_or(t.text)
}

/// Lays text out with its words in colours. `words` may be of a slightly older text.
pub fn layout(ui: &Ui, text: &str, words: &[Word], size: f32, width: f32) -> Arc<Galley> {
    let t = tones(ui);
    let mut job = LayoutJob { wrap: egui::text::TextWrapping::wrap_at_width(width), ..Default::default() };
    let mut add = |s: &str, c: Color32, strong: bool| {
        let font = if strong { theme::bold(size) } else { FontId::proportional(size) };
        job.append(s, 0.0, TextFormat { line_height: Some(size * 1.45), ..TextFormat::simple(font, c) });
    };
    let mut done = 0;
    for w in words {
        let (Some(before), Some(own)) = (text.get(done..w.at.start.max(done)), text.get(w.at.start.max(done)..w.at.end)) else { continue };
        add(before, t.text, false);
        add(own, ink_of(ui, w, &t), w.ink.is_some());
        done = w.at.end;
    }
    add(text.get(done..).unwrap_or_default(), t.text, false);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Swatches under tinctures, and waves under what was not understood.
pub fn underline(ui: &Ui, galley: &Galley, at: Pos2, text: &str, words: &[Word]) {
    let t = tones(ui);
    let p = ui.painter();
    for w in words {
        if w.ink.is_none() && w.kind != WordKind::Unknown {
            continue;
        }
        for r in places(galley, text, w) {
            let r = r.translate(at.to_vec2());
            let y = r.max.y - 3.5;
            if let Some(ink) = w.ink {
                let bar = Rect::from_min_max(pos2(r.min.x, y), pos2(r.max.x, y + 4.0));
                p.rect(bar, 1.5, color(palettes::all()[0].resolve(ink)), Stroke::new(0.7, t.weak), StrokeKind::Outside);
            } else {
                let n = (r.width() / 3.0) as usize;
                let wave = (0..=n).map(|i| pos2(r.min.x + 3.0 * i as f32, y + if i % 2 == 0 { 0.0 } else { 2.5 })).collect();
                p.line(wave, Stroke::new(1.3, warning(ui)));
            }
        }
    }
}

/// Where a word is within the galley; more than one place if it is broken over lines.
fn places(galley: &Galley, text: &str, w: &Word) -> Vec<Rect> {
    let chars = |to: usize| text.get(..to).map(|s| s.chars().count());
    let (Some(from), Some(to)) = (chars(w.at.start), chars(w.at.end)) else { return vec![] };
    let mut out: Vec<Rect> = vec![];
    for i in from..to {
        let mut c = CCursor::new(i);
        c.prefer_next_row = true;
        let (a, b) = (galley.pos_from_cursor(c), galley.pos_from_cursor(CCursor::new(i + 1)));
        match out.last_mut() {
            Some(r) if (r.min.y - a.min.y).abs() < 1.0 => r.max.x = b.max.x.max(r.max.x),
            _ => out.push(Rect::from_min_max(a.min, pos2(b.max.x.max(a.min.x), a.max.y))),
        }
    }
    out
}

/// Selectable text in colours that explains its words when pointed at.
pub fn label(ui: &mut Ui, thumbs: &mut Thumbs, text: &str, words: &[Word], size: f32) {
    let galley = layout(ui, text, words, size, ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley.clone(), tones(ui).text);
    underline(ui, &galley, rect.min, text, words);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    explain(ui, thumbs, &resp, &galley, rect.min, text, words);
}

/// Shows the meaning of the word under the pointer.
pub fn explain(ui: &Ui, thumbs: &mut Thumbs, resp: &Response, galley: &Galley, at: Pos2, text: &str, words: &[Word]) {
    let Some(pointer) = resp.hover_pos() else { return };
    let hit = words.iter().find(|w| places(galley, text, w).iter().any(|r| r.translate(at.to_vec2()).contains(pointer)));
    let Some((phrase, w)) = hit.and_then(|w| Some((text.get(w.at.clone())?, w))) else { return };
    if matches!(w.kind, WordKind::Joint | WordKind::Number | WordKind::Unknown) {
        return;
    }
    // Looking a word up is quick, but not for every frame that the pointer rests on it.
    let key = ui.scope_id().with(("meaning", phrase));
    let meaning = ui.data_mut(|d| d.get_temp_mut_or_insert_with(key, || Arc::new(glossary::explain(phrase))).clone());
    let Some(m) = meaning.as_ref() else { return };
    resp.clone().on_hover_ui_at_pointer(|ui| {
        ui.set_max_width(260.0);
        ui.horizontal(|ui| {
            if let Some(coat) = &m.picture {
                picture(ui, thumbs, &m.id, coat, 48.0);
            }
            ui.vertical(|ui| {
                ui.label(RichText::new(phrase).font(theme::bold(15.0)));
                ui.label(&m.plain);
            });
        });
    });
}

/// Small shield that shows a word of the glossary.
pub fn picture(ui: &mut Ui, thumbs: &mut Thumbs, id: &str, coat: &tabard_core::Coat, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let make = || {
        let mut d = Document { coat: coat.clone(), ..Default::default() };
        d.background.margin = 0.02;
        d
    };
    if let Some(tex) = thumbs.get(&format!("word:{id}"), 120, make) {
        let s = tex.resolution_vec2();
        let s = s * (size / s.max_elem());
        ui.painter().image(tex.id(), Rect::from_center_size(rect.center(), s), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// Which colour stands for what.
pub fn legend(ui: &mut Ui) {
    let dark = ui.visuals().dark_mode;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
        let mut one = |name: &str, c: Color32| ui.label(RichText::new(name).color(c).size(13.0));
        for (name, _, d, l) in KINDS {
            one(name, hex(if dark { *d } else { *l }));
        }
        let c = warning(ui);
        ui.label(RichText::new("not understood").color(c).size(13.0).underline());
    });
}
