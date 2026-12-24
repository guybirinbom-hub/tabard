//! Typing a blazon and seeing it drawn.

use super::ink;
use crate::app::App;
use crate::fingerprint;
use crate::theme::tones;
use crate::widgets::{icon_button, primary};
use crate::icons;
use eframe::egui::{self, pos2, text::CCursor, text::CCursorRange, vec2, Align, Id, Key, Modifiers, Rect, RichText, Sense, TextureHandle, Ui};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::mpsc::{channel, Receiver};
use tabard_core::blazon::{self, Note, NoteKind, Parsed, Word, WordKind};
use tabard_core::Document;

/// Seconds of quiet after a key stroke before the picture is drawn anew.
const PAUSE: f64 = 0.35;
const HINT: &str = "Azure, a bend Or between two mullets Argent";

type Answer = Result<Parsed, String>;

#[derive(Default)]
pub struct State {
    text: String,
    /// The text that `words` belong to.
    read: String,
    words: Vec<Word>,
    /// When the text last changed; until it is drawn.
    touched: Option<f64>,
    /// What the answer was made for besides the text: a design with only its shape and artwork.
    base: Option<Document>,
    answer: Option<Answer>,
    /// Laying out a coat can take a few frames, so it is done elsewhere.
    pending: Option<Receiver<Answer>>,
    /// Name of the sketch of the current answer.
    sketch: String,
    /// The last sketch that was finished, shown while the next one is being drawn.
    shown: Option<TextureHandle>,
    /// Where the next word from the glossary goes, in characters.
    cursor: Option<usize>,
    reveal: bool,
}

impl State {
    pub fn set(&mut self, text: String) {
        self.text = text;
        self.cursor = None;
        self.touched = Some(0.0);
        self.reveal = true;
    }

    pub fn is(&self, text: &str) -> bool {
        self.text == text
    }

    /// Puts a word where the cursor was. `apart`: it is a thing of its own, so a comma goes before.
    pub fn insert(&mut self, word: &str, apart: bool) {
        let at = self.cursor.unwrap_or(usize::MAX).min(self.text.chars().count());
        let byte = self.text.char_indices().nth(at).map_or(self.text.len(), |c| c.0);
        let (before, after) = self.text.split_at(byte);
        let (head, tail) = (before.trim_end(), after.trim_start());
        // After "on", "between" or a comma the sentence goes on without another one.
        let open = head.is_empty() || head.ends_with([',', ';', ':', '(', '.']) || ["on", "between", "and", "with", "within"].iter().any(|w| head.to_lowercase().split(' ').next_back() == Some(w));
        let glue = if head.is_empty() { "" } else if apart && !open { ", " } else { " " };
        let front = format!("{head}{glue}{word}");
        let gap = if tail.starts_with([',', ';', '.', ')']) { "" } else { " " };
        // Behind the space, ready for the next word.
        self.cursor = Some(front.chars().count() + gap.len());
        self.text = format!("{front}{gap}{tail}");
        self.touched = Some(0.0);
    }

    /// Puts another field under everything that lies on it: what is said up to the first comma, or up to
    /// the "with" of everyday sentences such as "a blue shield with a gold lion". The crest and whatever
    /// else is around the shield stay as they are.
    pub fn set_field(&mut self, field: &str) {
        let arms = blazon::arms_in(&self.text);
        // Some divisions have either in their own name, such as "quarterly with an escutcheon".
        let words = blazon::words_of(&self.text);
        let is_apart = |i: usize| !words.iter().any(|w| w.kind == WordKind::Division && w.at.contains(&i));
        // "Gules, Argent and Azure" are the colours of one field.
        let in_list = |i: usize| {
            let next = words.iter().find(|w| w.at.start > i).filter(|w| w.kind == WordKind::Tincture && self.text[i + 1..w.at.start].trim().is_empty());
            next.is_some_and(|w| self.text[w.at.end..].trim_start().starts_with([',', '&']) || self.text[w.at.end..].trim_start().starts_with("and "))
        };
        let comma = self.text.match_indices([',', ';']).map(|m| m.0).find(|i| arms.contains(i) && is_apart(*i) && !in_list(*i));
        let with = self.text.to_ascii_lowercase().match_indices(" with ").map(|m| m.0).find(|i| arms.contains(i) && is_apart(i + 1));
        let rest = match (comma, with) {
            (c, Some(w)) if c.is_none_or(|c| w < c) => {
                // "Strewn with gold stars" stays together: without the first word it is a single star.
                let head = &self.text[..w];
                let start = head.rfind(' ').map_or(0, |i| i + 1);
                let strewn = ["strewn", "powdered", "semy", "semé", "seme", "semee"].contains(&head[start..].to_lowercase().as_str());
                format!(", {}", self.text[if strewn { start } else { w + " with ".len() }..].trim_start())
            }
            (Some(c), _) => self.text[c..].to_string(),
            _ if arms.end == 0 && !self.text.is_empty() => format!(". {}", self.text),
            _ => self.text[arms.end..].to_string(),
        };
        let front = format!("{}{field}", &self.text[..arms.start]);
        self.text = format!("{front}{rest}");
        self.cursor = Some(front.chars().count());
        self.touched = Some(0.0);
    }

    fn update(&mut self, ui: &Ui, doc: &Document) {
        if self.read != self.text {
            self.read = self.text.clone();
            self.words = blazon::words_of(&self.text);
        }
        if self.base.as_ref().is_none_or(|b| b.shape != doc.shape || b.assets != doc.assets) {
            self.base = Some(base(doc));
            self.touched.get_or_insert(0.0);
        }
        let now = ui.input(|i| i.time);
        if let Some(t) = self.touched {
            if now >= t + PAUSE {
                self.touched = None;
                self.start(ui.ctx(), doc);
            } else {
                ui.ctx().request_repaint_after_secs((t + PAUSE - now) as f32 + 0.01);
            }
        }
        if let Some(a) = self.pending.as_ref().and_then(|p| p.try_recv().ok()) {
            self.pending = None;
            let mut h = DefaultHasher::new();
            // The answer rather than the text, as it may be one to older words.
            format!("{a:?} {:?}", doc.shape).hash(&mut h);
            doc.assets.iter().for_each(|(k, a)| (k, a.body.as_ptr() as usize).hash(&mut h));
            self.sketch = format!("blazon:{:x}", h.finish());
            self.answer = Some(a);
        }
    }

    fn start(&mut self, ctx: &egui::Context, doc: &Document) {
        if self.text.trim().is_empty() {
            (self.answer, self.pending, self.shown) = (None, None, None);
            return;
        }
        let (send, receive) = channel();
        self.pending = Some(receive);
        let (ctx, text, doc) = (ctx.clone(), self.text.clone(), base(doc));
        let work = move || {
            // The text may have been overtaken by a newer one, then nobody listens.
            let _ = send.send(blazon::parse_for(&text, &doc));
            ctx.request_repaint();
        };
        #[cfg(target_arch = "wasm32")]
        work();
        #[cfg(not(target_arch = "wasm32"))]
        if let Err(e) = std::thread::Builder::new().name("blazon".into()).spawn(work) {
            log::error!("cannot read the blazon: {e}");
        }
    }
}

fn base(doc: &Document) -> Document {
    Document { shape: doc.shape.clone(), assets: doc.assets.clone(), ..Default::default() }
}

/// The current design with its arms, and what the blazon says is around them, replaced.
fn drawn(doc: &Document, p: &Parsed) -> Document {
    let mut d = Document { coat: p.coat.clone(), ..doc.clone() };
    p.outside.apply(&mut d.achievement);
    d
}

pub fn show(app: &mut App, ui: &mut Ui) {
    app.panels.blazon.editor.update(ui, &app.studio.doc);
    ui.add_space(4.0);
    super::titled(ui, "Draw from words", |ui| {
        let s = &mut app.panels.blazon.editor;
        if !s.text.is_empty() && icon_button(ui, icons::X, "Start again").clicked() {
            s.set(String::new());
        }
    });
    field(app, ui);
    if app.panels.blazon.editor.text.trim().is_empty() {
        ui.weak("Name the colour of the field first, then what lies on it. Everyday words work too: “a blue shield with a gold lion”.");
        return;
    }
    ui.horizontal_top(|ui| {
        sketch(app, ui);
        ui.vertical(|ui| verdict(app, ui));
    });
    notes(app, ui);
}

fn field(app: &mut App, ui: &mut Ui) {
    // Before the text field takes the key for a new line.
    let enter = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter));
    egui::ScrollArea::vertical().id_salt("blazon editor").max_height(200.0).show(ui, |ui| page(app, ui));
    let s = &app.panels.blazon.editor;
    if !s.text.is_empty() {
        ink::legend(ui);
    }
    if enter && !s.text.trim().is_empty() {
        apply(app, ui.ctx());
    }
}

/// The text field itself.
fn page(app: &mut App, ui: &mut Ui) {
    let s = &mut app.panels.blazon.editor;
    let (words, read) = (&s.words, &s.read);
    let mut layouter = |ui: &Ui, text: &dyn egui::TextBuffer, width: f32| {
        // For the one frame before new text is read, its words are not known.
        let words = if text.as_str() == read { &words[..] } else { keep(read, text.as_str(), words) };
        ink::layout(ui, text.as_str(), words, 17.0, width)
    };
    let out = egui::TextEdit::multiline(&mut s.text)
        .id(Id::unique("blazon editor"))
        .hint_text(RichText::new(HINT).size(17.0))
        .desired_width(f32::INFINITY)
        .desired_rows(3)
        .margin(vec2(10.0, 8.0))
        .layouter(&mut layouter)
        .show(ui);
    if out.response.changed() {
        s.touched = Some(ui.input(|i| i.time));
    }
    if let Some(r) = out.cursor_range {
        s.cursor = Some(r.primary.index.0);
    }
    if std::mem::take(&mut s.reveal) {
        out.response.scroll_to_me(Some(Align::Min));
    }
    if s.read == s.text {
        ink::underline(ui, &out.galley, out.galley_pos, &s.text, &s.words);
        ink::explain(ui, &mut app.thumbs, &out.response, &out.galley, out.galley_pos, &s.text, &s.words);
    }
}

/// The words in front of the first change.
fn keep<'a>(old: &str, new: &str, words: &'a [Word]) -> &'a [Word] {
    let same = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
    &words[..words.iter().take_while(|w| w.at.end < same).count()]
}

/// The coat as it would look, in the style of the current design.
fn sketch(app: &mut App, ui: &mut Ui) {
    let size = 128.0;
    let t = tones(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, t.sunken);
    let s = &mut app.panels.blazon.editor;
    if let Some(Ok(p)) = &s.answer {
        let doc = &app.studio.doc;
        let version = fingerprint::of(&(app.thumbs.design(), &s.sketch));
        if let Some(tex) = app.thumbs.live("blazon sketch", version, 256, || {
            let mut d = drawn(doc, p);
            d.background = Default::default();
            d.background.margin = 0.03;
            d
        }) {
            s.shown = Some(tex);
        }
    }
    if let Some(tex) = &s.shown {
        let k = tex.resolution_vec2();
        let k = k * ((size - 12.0) / k.max_elem());
        let old = !matches!(s.answer, Some(Ok(_)));
        let tint = if old { egui::Color32::from_white_alpha(90) } else { egui::Color32::WHITE };
        ui.painter().image(tex.id(), Rect::from_center_size(rect.center(), k), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
    }
    resp.on_hover_text("How your words will look");
}

fn verdict(app: &mut App, ui: &mut Ui) {
    let s = &app.panels.blazon.editor;
    let t = tones(ui);
    let (icon, tint, text) = match &s.answer {
        None => (icons::PEN_NIB, t.weak, "Reading…".to_string()),
        Some(Err(e)) => (icons::WARNING, ink::warning(ui), e.clone()),
        Some(Ok(p)) => match p.notes.len() {
            0 => (icons::CHECK, t.text, "Every word was understood.".into()),
            1 => (icons::LIGHTBULB, t.text, "Drawn, with one remark below.".into()),
            n => (icons::LIGHTBULB, t.text, format!("Drawn, with {n} remarks below.")),
        },
    };
    remark(ui, icon, tint, &text);
    ui.add_space(4.0);
    let ready = matches!(s.answer, Some(Ok(_)));
    let hit = ui.add_enabled_ui(ready, |ui| primary(ui, "Draw it").on_hover_text("Put these arms into your design (Ctrl+Enter)")).inner.clicked();
    if hit {
        apply(app, ui.ctx());
    }
}

fn apply(app: &mut App, ctx: &egui::Context) {
    let s = &app.panels.blazon.editor;
    // Whatever was typed last counts, even if its sketch is not ready.
    let answer = match (&s.answer, s.touched.is_some() || s.pending.is_some()) {
        (Some(a), false) => a.clone(),
        _ => blazon::parse_for(&s.text, &app.studio.doc),
    };
    match answer {
        Ok(p) => {
            app.studio.replace(drawn(&app.studio.doc, &p));
            app.say(ctx, "Drawn. Undo brings back what was there.");
        }
        Err(e) => app.complain(ctx, e),
    }
}

/// An icon with a text that wraps beside it.
fn remark(ui: &mut Ui, icon: &str, tint: egui::Color32, text: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(icon).font(crate::theme::icon(17.0)).color(tint));
        ui.add(egui::Label::new(text).wrap());
    });
}

/// What was guessed or not understood, with ways to mend it.
fn notes(app: &mut App, ui: &mut Ui) {
    let s = &mut app.panels.blazon.editor;
    let Some(Ok(p)) = &s.answer else { return };
    // Remarks speak of places in the text, so they are only good for the text they were made for.
    let current = s.touched.is_none() && s.pending.is_none();
    let mut change = None;
    for n in &p.notes {
        let (icon, tint) = match n.kind {
            NoteKind::Unknown => (icons::WARNING, ink::warning(ui)),
            NoteKind::Guess => (icons::QUESTION, tones(ui).weak),
            NoteKind::Missing => (icons::INFO, tones(ui).weak),
        };
        remark(ui, icon, tint, &n.text);
        if n.at.is_some() && !n.suggestions.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(23.0);
                ui.weak("Write");
                for word in &n.suggestions {
                    if ui.add_enabled(current, egui::Button::new(word.as_str()).small()).clicked() {
                        change = mended(&s.text, n, word);
                    }
                }
            });
        }
    }
    if let Some(text) = change {
        s.set(text);
        s.reveal = false;
    }
}

/// The text with the words that a note is about replaced.
fn mended(text: &str, n: &Note, by: &str) -> Option<String> {
    let at = n.at.clone()?;
    Some(format!("{}{by}{}", text.get(..at.start)?, text.get(at.end..)?))
}

/// Gives the field back its cursor after a word was put in from outside.
pub fn focus(ctx: &egui::Context, s: &State) {
    let id = Id::unique("blazon editor");
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let at = CCursor::new(s.cursor.unwrap_or(0));
    state.cursor.set_char_range(Some(CCursorRange::one(at)));
    state.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabard_core::blazon::glossary::Chapter;

    #[test]
    fn words_go_in_with_the_right_marks() {
        let mut s = State::default();
        for (word, apart, text) in [
            ("Azure", false, "Azure"),
            ("a bend Or", true, "Azure, a bend Or"),
            ("between", false, "Azure, a bend Or between"),
            ("a mullet Argent", true, "Azure, a bend Or between a mullet Argent"),
        ] {
            s.insert(word, apart);
            assert_eq!(s.text.trim_end(), text);
        }
        s.cursor = Some("Azure, a bend".len());
        s.insert("wavy", false);
        assert_eq!(s.text.trim_end(), "Azure, a bend wavy Or between a mullet Argent");
        s.set_field("Per pale Gules and Vert");
        assert_eq!(s.text.trim_end(), "Per pale Gules and Vert, a bend wavy Or between a mullet Argent");
    }

    #[test]
    fn another_field_keeps_what_everyday_sentences_put_on_it() {
        for (before, after) in [
            ("a blue shield with a gold lion", "Per pale, a gold lion"),
            ("A blue shield With a gold lion, a red chief", "Per pale, a gold lion, a red chief"),
            ("Azure, a lion with a sword", "Per pale, a lion with a sword"),
            ("a blue shield strewn with gold stars", "Per pale, strewn with gold stars"),
            ("a blue shield", "Per pale"),
        ] {
            let mut s = State::default();
            s.set(before.into());
            s.set_field("Per pale");
            assert_eq!(s.text, after);
        }
        for e in blazon::glossary::all().iter().filter(|e| e.chapter == Chapter::Divisions) {
            let mut s = State::default();
            s.set(format!("{}, a bend Or", e.insert));
            s.set_field("Per pale");
            assert_eq!(s.text, "Per pale, a bend Or", "{}", e.insert);
        }
        let around = "Helm: A barred helm. Crest: On a wreath Argent and Azure, a demi lion Or. Motto: “Semper, fidelis”.";
        for (before, after) in [
            (format!("Arms: Azure. {around}"), format!("Arms: Per pale. {around}")),
            (format!("Arms: Azure, a bend Or. {around}"), format!("Arms: Per pale, a bend Or. {around}")),
            (format!("a blue shield. {around}"), format!("Per pale. {around}")),
            (format!("a blue shield with a gold lion. {around}"), format!("Per pale, a gold lion. {around}")),
            (format!("{around} Arms: Or."), format!("{around} Arms: Per pale")),
            (around.into(), format!("Per pale. {around}")),
            ("Azure. Supporters: Dexter, a lion Or; sinister, a stag Gules.".into(), "Per pale. Supporters: Dexter, a lion Or; sinister, a stag Gules.".into()),
        ] {
            let mut s = State::default();
            s.set(before);
            s.set_field("Per pale");
            assert_eq!(s.text, after);
            s.insert("wavy", false);
            assert!(s.text.contains("Per pale wavy"), "{}", s.text);
        }
        let read = blazon::parse("Per pale Gules and Vert, strewn with gold stars").unwrap();
        assert!(read.notes.is_empty() && read.coat.layers.len() == 1, "{read:?}");
    }

    #[test]
    fn mending_replaces_only_the_words_meant() {
        let text = "Or, a lion ramppant Gules";
        let p = blazon::parse(text).unwrap();
        assert_eq!(mended(text, &p.notes[0], &p.notes[0].suggestions[0]).unwrap(), "Or, a lion rampant Gules");
    }
}
