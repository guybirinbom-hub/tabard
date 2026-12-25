//! Ctrl+K: finds tools, commands, styles, shapes, charges and designs by name.

use crate::app::App;
use crate::commands::{self, Action};
use crate::panels::{self, around, Tool};
use crate::studio::Selection;
use crate::theme::{self, tones};
use crate::widgets::search_field;
use crate::icons;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Key, Modifiers, Rect, Sense, TextureHandle, Ui};
use std::hash::{Hash, Hasher};
use std::sync::LazyLock;
use tabard_core::externals::{self, Piece};
use tabard_core::{charges, divisions, ordinaries, shapes, style, templates, text, Coat, Document, Fill, Layer, Shape};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Goal {
    Do(Action),
    Tool(Tool),
    Piece(Piece),
    Set(&'static str),
    Style(&'static str),
    Shape(&'static str),
    Division(&'static str),
    Ordinary(&'static str),
    Charge(&'static str),
    Font(&'static str),
    /// Index into the templates.
    Design(usize),
    /// Index into the palettes.
    Palette(usize),
}

struct Entry {
    goal: Goal,
    icon: &'static str,
    name: String,
    /// What kind of thing it is, shown on the right.
    kind: &'static str,
    /// Lower case, for searching.
    title: String,
    words: String,
}

impl Entry {
    fn new(goal: Goal, icon: &'static str, kind: &'static str, name: &str, words: &str) -> Entry {
        let title = name.to_lowercase();
        let words = format!("{title} {} {}", kind.to_lowercase(), words.to_lowercase());
        Entry { goal, icon, name: name.trim_end_matches('…').into(), kind, title, words }
    }

    /// Lower is better; none when it does not match.
    fn rank(&self, query: &[&str]) -> Option<usize> {
        if !query.iter().all(|w| self.words.contains(w)) {
            return None;
        }
        let first = query.first()?;
        let starts = |text: &str| text.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(first));
        let closeness = if self.title == query.join(" ") {
            0
        } else if self.title.split(' ').next() == Some(first) {
            1
        } else if self.title.starts_with(first) {
            2
        } else if starts(&self.title) {
            3
        } else if self.title.contains(first) {
            4
        } else if starts(&self.words) {
            5
        } else {
            6
        };
        // Whoever types "eagle" wants the bird rather than the font Eagle Lake.
        let kind = match self.goal {
            Goal::Charge(_) => 0,
            Goal::Font(_) => 500,
            _ => 250,
        };
        Some(closeness * 1000 + kind + self.title.len())
    }
}

static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let mut v = vec![];
    for (tool, icon, name) in panels::TOOLS {
        v.push(Entry::new(Goal::Tool(*tool), icon, "Tool", name, ""));
    }
    for c in commands::ALL.iter().filter(|c| c.action != Action::Find && commands::exists(c.action)) {
        v.push(Entry::new(Goal::Do(c.action), c.icon, "Command", c.name, ""));
    }
    for p in Piece::ALL {
        v.push(Entry::new(Goal::Piece(p), icons::CROWN, "Around the arms", around::piece_name(p), &format!("{p:?}")));
    }
    for i in externals::SETS {
        v.push(Entry::new(Goal::Set(i.id), icons::SEAL, "Ready-made set", i.name, i.group));
    }
    type Make = fn(&'static str) -> Goal;
    let registries: [(&[tabard_core::Info], &str, &str, Make); 4] = [
        (style::ALL, icons::PAINT_BRUSH, "Style", Goal::Style),
        (shapes::ALL, icons::SHIELD, "Shape", Goal::Shape),
        (divisions::ALL, icons::DROP_HALF, "Field", Goal::Division),
        (ordinaries::ALL, icons::FLAG_BANNER, "Band", Goal::Ordinary),
    ];
    for (list, icon, kind, goal) in registries {
        v.extend(list.iter().map(|i| {
            let about = if kind == "Style" { style::describe(i.id) } else { "" };
            Entry::new(goal(i.id), icon, kind, i.name, &format!("{} {} {about}", i.group, i.id.replace('_', " ")))
        }));
    }
    for (i, p) in crate::widgets::all_palettes().iter().enumerate() {
        v.push(Entry::new(Goal::Palette(i), icons::PALETTE, "Palette", &p.name, "colours"));
    }
    for (i, t) in templates::all().iter().enumerate() {
        v.push(Entry::new(Goal::Design(i), icons::SQUARES_FOUR, "Design", t.name, t.group));
    }
    for f in text::FONTS {
        v.push(Entry::new(Goal::Font(f.id), icons::TEXT_AA, "Font", f.name, &format!("lettering {} {}", f.group, text::keywords(f.id))));
    }
    for c in charges::all() {
        v.push(Entry::new(Goal::Charge(&c.id), icons::BIRD, "Charge", &c.name, &format!("{} {}", c.group, c.tags)));
    }
    v
});

const MOST: usize = 60;

/// Best matches first; tools and commands when nothing is asked for.
fn search(query: &str) -> Vec<&'static Entry> {
    let query = query.to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    if words.is_empty() {
        return ENTRIES.iter().filter(|e| matches!(e.goal, Goal::Tool(_) | Goal::Do(_))).collect();
    }
    let mut hits: Vec<_> = ENTRIES.iter().filter_map(|e| e.rank(&words).map(|r| (r, e))).collect();
    hits.sort_by_key(|(r, _)| *r);
    hits.into_iter().take(MOST).map(|(_, e)| e).collect()
}

pub struct State {
    query: String,
    hits: Vec<&'static Entry>,
    at: usize,
    /// Tells pictures of the user's design apart from those of other states of it.
    key: u64,
}

impl State {
    pub fn new(doc: &Document) -> State {
        let mut h = std::hash::DefaultHasher::new();
        doc.to_json().hash(&mut h);
        State { query: String::new(), hits: search(""), at: 0, key: h.finish() }
    }
}

const ROW: f32 = 44.0;

/// True when the finder should close.
pub fn window(app: &mut App, ui: &mut Ui, s: &mut State) -> bool {
    ui.set_width(520.0_f32.min(ui.ctx().content_rect().width() - 60.0));
    let (up, down, enter) = ui.input_mut(|i| {
        let mut key = |k| i.consume_key(Modifiers::NONE, k);
        (key(Key::ArrowUp), key(Key::ArrowDown), key(Key::Enter))
    });
    let field = search_field(&mut s.query, "Lion, wreath, gilded, undo…")
        .font(FontId::proportional(19.0))
        .desired_width(f32::INFINITY)
        .margin(egui::Margin::symmetric(12, 10));
    let field = ui.add(field);
    field.request_focus();
    if field.changed() {
        s.hits = search(&s.query);
        s.at = 0;
    }
    let last = s.hits.len().saturating_sub(1);
    if down {
        s.at = if s.at >= last { 0 } else { s.at + 1 };
    }
    if up {
        s.at = if s.at == 0 { last } else { s.at - 1 };
    }
    let mut chosen = s.hits.get(s.at).filter(|_| enter).map(|e| e.goal);
    // This window is not counted among those in the way while it is drawn.
    let possible = |app: &App, goal: Goal| match goal {
        Goal::Do(a) => commands::enabled(app, a),
        Goal::Palette(_) => crate::inks::shows(&app.studio.doc.style.kind, true),
        _ => true,
    };
    ui.add_space(4.0);
    if s.hits.is_empty() {
        ui.add_space(14.0);
        ui.vertical_centered(|ui| ui.weak(format!("Nothing is called “{}”.", s.query.trim())));
        ui.add_space(14.0);
    }
    let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
    let room = (ui.ctx().content_rect().height() - 220.0).clamp(ROW * 3.0, ROW * 9.0);
    // The window remembers how low it was with fewer matches; the list may grow again.
    egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for i in 0..s.hits.len() {
            let e = s.hits[i];
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
            if resp.hovered() && moved {
                s.at = i;
            }
            if i == s.at && (up || down) {
                resp.scroll_to_me(None);
            }
            if resp.clicked() {
                chosen = Some(e.goal);
            }
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, i == s.at, &e.name));
            if ui.is_rect_visible(rect) {
                let tex = picture(app, e.goal, s.key);
                row(ui, rect, e, i == s.at, possible(app, e.goal), tex);
            }
        }
    });
    // What cannot be done now says so in its row, and the window stays.
    if let Some(goal) = chosen.filter(|g| possible(app, *g)) {
        // Commands may open another window, which then replaces this one.
        go(app, ui.ctx(), goal);
        return true;
    }
    false
}

fn row(ui: &Ui, rect: Rect, e: &Entry, on: bool, possible: bool, tex: Option<TextureHandle>) {
    let t = tones(ui);
    let ink = if possible { t.text } else { t.weak };
    let p = ui.painter();
    if on {
        p.rect_filled(rect, 6.0, t.raised);
        p.rect_filled(Rect::from_min_size(rect.min + vec2(0.0, 8.0), vec2(3.0, ROW - 16.0)), 1.5, t.accent);
    }
    let pic = Rect::from_center_size(pos2(rect.min.x + 30.0, rect.center().y), vec2(38.0, 38.0));
    match tex {
        Some(tex) => {
            let s = tex.resolution_vec2();
            p.image(tex.id(), Rect::from_center_size(pic.center(), s * (38.0 / s.max_elem())), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            p.text(pic.center(), Align2::CENTER_CENTER, e.icon, theme::icon(21.0), if on { ink } else { t.weak });
        }
    }
    let keys = match e.goal {
        _ if !possible => Some("Not possible now".into()),
        Goal::Do(a) => commands::get(a).keys.map(|k| commands::keys_text(ui.ctx(), &k)),
        _ => None,
    };
    let right = p.text(rect.right_center() - vec2(12.0, 0.0), Align2::RIGHT_CENTER, keys.as_deref().unwrap_or(e.kind), FontId::proportional(13.5), t.weak);
    let mut job = egui::text::LayoutJob::simple_singleline(e.name.clone(), FontId::proportional(16.0), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(right.min.x - pic.max.x - 24.0);
    let g = ui.fonts_mut(|f| f.layout_job(job));
    p.galley(pos2(pic.max.x + 12.0, rect.center().y - g.size().y / 2.0), g, ink);
}

/// Things made to be looked at are shown; the rest has icons.
fn picture(app: &mut App, goal: Goal, key: u64) -> Option<TextureHandle> {
    let (name, make): (String, Box<dyn FnOnce() -> Document + '_>) = match goal {
        Goal::Charge(id) => (format!("charge:{id}"), Box::new(move || charge(id))),
        Goal::Design(i) => (format!("design:{i}"), Box::new(move || (templates::all()[i].build)())),
        Goal::Shape(id) => (format!("shape:{id}"), Box::new(move || Document::new(id, id, Coat::divided("per_pale", vec!["gules".into(), "or".into()])))),
        Goal::Division(id) => (format!("division:{id}"), Box::new(move || Document::new(id, "heater", Coat::divided(id, vec!["azure".into(), "argent".into()])))),
        Goal::Ordinary(id) => (format!("ordinary:{id}"), Box::new(move || Document::new(id, "heater", Coat::plain("azure").with(Layer::ordinary(id, "or"))))),
        Goal::Font(id) => (format!("font:{id}"), Box::new(move || lettering(id))),
        Goal::Style(_) | Goal::Set(_) => {
            let doc = &app.studio.doc;
            let make = move || {
                let mut d = Document { background: Default::default(), ..doc.clone() };
                match goal {
                    Goal::Style(id) => d.style.kind = id.into(),
                    Goal::Set(id) => externals::apply_set(&mut d, id),
                    _ => {}
                }
                d
            };
            (format!("{goal:?}:{key:x}"), Box::new(make))
        }
        _ => return None,
    };
    app.thumbs.get(&format!("find:{name}"), 96, make)
}

fn charge(id: &str) -> Document {
    let mut d = Document::new(id, "square", Coat::plain(Fill::from("azure")).with(Layer::charge(id, "or").at(0.5, 0.5, 0.86)));
    d.style.frame = "none".into();
    d.background.margin = 0.0;
    d
}

/// The first letters of what shows a font best.
fn lettering(font: &str) -> Document {
    let words: String = text::specimen(font).chars().filter(|c| c.is_alphabetic()).take(2).collect();
    let wide = text::measure(&Default::default(), &words, font, 100.0, 0.0);
    let size = (0.8 * wide.cap / wide.ink.width().max(1.0)).min(0.6);
    let mut d = Document::new(font, "square", Coat::plain(Fill::from("azure")).with(Layer::text(&words, "or").at(0.5, 0.5, size).txt(|t| t.font = font.into())));
    d.style.frame = "none".into();
    d.background.margin = 0.0;
    d
}

fn go(app: &mut App, ctx: &egui::Context, goal: Goal) {
    if !matches!(goal, Goal::Do(_)) {
        app.uncover();
    }
    match goal {
        Goal::Do(a) => commands::run(app, ctx, a),
        Goal::Tool(t) => app.show_tool(t),
        Goal::Piece(p) => around::edit(app, p),
        Goal::Set(id) => {
            externals::apply_set(&mut app.studio.doc, id);
            app.canvas.fit();
        }
        Goal::Style(id) => app.studio.doc.style.kind = id.into(),
        Goal::Shape(id) => {
            app.studio.doc.shape = Shape::of(id);
            app.canvas.fit();
        }
        Goal::Division(id) => {
            let coat = app.studio.coat();
            // The one it has already keeps its widths.
            if coat.division.kind != id || coat.parts.len() < divisions::uses(id).fills {
                app.studio.divide(id);
            }
            if !matches!(app.studio.selection, Selection::Part(i) if i < app.studio.coat().parts.len()) {
                app.studio.selection = Selection::Part(0);
            }
            app.show_tool(Tool::Field);
        }
        Goal::Ordinary(id) => panels::add(app, Layer::ordinary(id, "or")),
        Goal::Charge(id) => crate::library::place_charge(app, id, &Default::default(), None),
        Goal::Font(id) => panels::marks::use_font(app, id),
        Goal::Design(i) => {
            app.styles.close_views();
            // Your version of it is another design, even if it has the same name.
            app.swap((templates::all()[i].build)(), None);
            app.canvas.fit();
        }
        Goal::Palette(i) => app.studio.doc.palette = crate::widgets::all_palettes()[i].clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(query: &str) -> Goal {
        search(query)[0].goal
    }

    #[test]
    fn the_obvious_comes_first() {
        assert_eq!(first("undo"), Goal::Do(Action::Undo));
        assert_eq!(first("Charges"), Goal::Tool(Tool::Charges));
        assert_eq!(first("knight"), Goal::Set("knight"));
        assert!(matches!(first("lion rampant"), Goal::Charge(_)));
        for q in ["eagle", "lion", "sword", "dragon", "rose", "tower", "wolf"] {
            assert!(matches!(first(q), Goal::Charge(_)), "{q}: {:?}", first(q));
        }
        assert!(["runic", "runes"].iter().all(|q| matches!(first(q), Goal::Font(_))));
        assert!(["rune", "viking letters", "gothic"].iter().all(|q| search(q).iter().any(|e| matches!(e.goal, Goal::Font(_)))));
        assert!(["wreath", "gilded", "swiss shield"].iter().all(|q| !search(q).is_empty()), "what the interface suggests is found");
        assert!(search("no such thing at all").is_empty());
        assert!(search("a").len() <= MOST);
    }
}
