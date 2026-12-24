//! Preferences: what they are, how they are kept, and the window to change them in.

use crate::app::App;
use crate::theme::{self, tones, Tones};
use crate::widgets::{dialog_width, heading, primary, row};
use crate::icons;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, ThemePreference, Ui};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    System,
    Workshop,
    Vellum,
}

/// Colour around the design.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Desk {
    #[default]
    Theme,
    Linen,
    Slate,
    Black,
    White,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub scale: f32,
    pub desk: Desk,
    pub checkerboard: bool,
    pub snap: bool,
    pub grid: bool,
    /// Reduced motion.
    pub still: bool,
    /// Seconds between safety copies.
    pub safety: u32,
    /// Write changes to the design's own file along with the safety copy.
    pub save_file: bool,
    pub tour_done: bool,
    /// Files opened or saved last, newest first.
    pub recent: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: Theme::System,
            scale: 1.0,
            desk: Desk::Theme,
            checkerboard: false,
            snap: true,
            grid: false,
            still: false,
            safety: 15,
            save_file: false,
            tour_done: false,
            recent: vec![],
        }
    }
}

const RECENT: usize = 10;
const SCALES: [(f32, &str); 6] = [(0.85, "85 %"), (1.0, "100 %"), (1.15, "115 %"), (1.3, "130 %"), (1.5, "150 %"), (1.75, "175 %")];

impl Settings {
    /// Reads stored settings; anything odd falls back to the default.
    pub fn load(json: Option<String>) -> Settings {
        let mut s: Settings = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        s.scale = if s.scale.is_finite() { s.scale.clamp(0.6, 2.5) } else { 1.0 };
        s.safety = s.safety.clamp(5, 3600);
        s.recent.truncate(RECENT);
        s
    }

    pub fn save(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Takes in what another window has stored since `base` was: whatever was not changed here.
    pub fn merge(&mut self, base: &Settings, theirs: Settings) {
        let recent = crate::merge::lists(&base.recent, &self.recent, &theirs.recent, |path| path);
        let value = |s: &Settings| serde_json::to_value(s).unwrap_or_default();
        let (base, ours, mut all) = (value(base), value(self), value(&theirs));
        for (name, v) in ours.as_object().into_iter().flatten().filter(|(name, v)| base.get(name) != Some(v)) {
            all[name] = v.clone();
        }
        *self = serde_json::from_value(all).unwrap_or(theirs);
        self.recent = recent;
        self.recent.truncate(RECENT);
    }

    pub fn apply(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.theme {
            Theme::System => ThemePreference::System,
            Theme::Workshop => ThemePreference::Dark,
            Theme::Vellum => ThemePreference::Light,
        });
        ctx.set_zoom_factor(self.scale);
        let time = if self.still { 0.0 } else { 0.12 };
        ctx.all_styles_mut(|s| {
            s.animation_time = time;
            s.scroll_animation = if time > 0.0 { Default::default() } else { egui::style::ScrollAnimation::none() };
        });
    }

    pub fn flip_theme(&mut self, ctx: &egui::Context) {
        self.theme = if ctx.global_style().visuals.dark_mode { Theme::Vellum } else { Theme::Workshop };
        self.apply(ctx);
    }

    pub fn desk(&self, t: Tones) -> Color32 {
        match self.desk {
            Desk::Theme => t.desk,
            Desk::Linen => Color32::from_rgb(0xcf, 0xc6, 0xb4),
            Desk::Slate => Color32::from_rgb(0x4d, 0x53, 0x59),
            Desk::Black => Color32::from_rgb(0x08, 0x07, 0x07),
            Desk::White => Color32::WHITE,
        }
    }

    pub fn note_recent(&mut self, path: &std::path::Path) {
        let path = path.to_string_lossy().into_owned();
        self.recent.retain(|p| *p != path);
        self.recent.insert(0, path);
        self.recent.truncate(RECENT);
    }
}

/// The settings window's content. True when it should close.
pub fn window(app: &mut App, ui: &mut Ui) -> bool {
    dialog_width(ui, 460.0);
    heading(ui, "Settings");
    let before = app.settings.clone();
    let s = &mut app.settings;
    // In a low window the choices scroll and the buttons stay.
    let room = ui.ctx().content_rect().height() - 170.0;
    egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room).show(ui, |ui| choices(ui, s));
    ui.add_space(10.0);
    let mut close = false;
    ui.horizontal(|ui| {
        close = primary(ui, "Done").clicked();
        if ui.add(egui::Button::new("Back to the defaults").min_size(vec2(0.0, 32.0))).clicked() {
            *s = Settings { recent: std::mem::take(&mut s.recent), tour_done: true, ..Default::default() };
        }
    });
    if *s != before {
        s.apply(ui.ctx());
        (app.canvas.snap, app.canvas.grid) = (s.snap, s.grid);
        app.show_transparency = s.checkerboard;
    }
    close
}

fn choices(ui: &mut Ui, s: &mut Settings) {
    themes(ui, s);
    ui.add_space(6.0);
    row(ui, "Size", |ui| ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (v, name) in SCALES {
            if ui.add(egui::Button::new(name).selected((s.scale - v).abs() < 0.01).min_size(vec2(0.0, 28.0))).clicked() {
                s.scale = v;
            }
        }
    }));
    row(ui, "Motion", |ui| ui.checkbox(&mut s.still, "Keep everything still, without animation"));

    heading(ui, "Canvas");
    row(ui, "Surround", |ui| desks(ui, s));
    row(ui, "", |ui| ui.checkbox(&mut s.checkerboard, "Checkerboard where the design is transparent"));
    row(ui, "Drawing aids", |ui| ui.checkbox(&mut s.snap, "Snap to guides"));
    row(ui, "", |ui| ui.checkbox(&mut s.grid, "Show the grid"));

    heading(ui, "Keeping your work");
    if cfg!(target_arch = "wasm32") {
        ui.weak("Every change is kept in this browser until you clear its data. Save the designs you care about as files. Older states are under File, Earlier versions.");
        return;
    }
    row(ui, "Safety copy", |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (v, name) in [(15, "15 seconds"), (60, "1 minute"), (300, "5 minutes")] {
            if ui.add(egui::Button::new(name).selected(s.safety == v).min_size(vec2(0.0, 28.0))).clicked() {
                s.safety = v;
            }
        }
    });
    row(ui, "", |ui| ui.checkbox(&mut s.save_file, "Also save to the design's own file, once it has one"));
    ui.add_space(2.0);
    ui.weak("Unsaved work comes back after a crash. Older states are under File, Earlier versions.");
}

/// Small pictures of the window in each theme.
fn themes(ui: &mut Ui, s: &mut Settings) {
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 16.0) / 3.0;
        let system = if ui.ctx().system_theme() == Some(egui::Theme::Light) { theme::VELLUM } else { theme::WORKSHOP };
        for (kind, name, t) in [(Theme::Workshop, "Workshop, dark", theme::WORKSHOP), (Theme::Vellum, "Vellum, light", theme::VELLUM), (Theme::System, "Like the system", system)] {
            let (rect, resp) = ui.allocate_exact_size(vec2(w, 96.0), Sense::click());
            let now = tones(ui);
            let on = s.theme == kind;
            let pic = Rect::from_min_size(rect.min, vec2(w, 74.0));
            miniature(ui, pic, t);
            let line = if on { Stroke::new(2.0, now.accent) } else if resp.hovered() || resp.has_focus() { Stroke::new(1.5, now.text) } else { Stroke::new(1.0, now.line) };
            ui.painter().rect_stroke(pic, 6.0, line, StrokeKind::Inside);
            ui.painter().text(rect.center_bottom(), Align2::CENTER_BOTTOM, name, FontId::proportional(13.5), if on { now.text } else { now.weak });
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
            if resp.clicked() {
                s.theme = kind;
            }
        }
    });
}

fn miniature(ui: &Ui, r: Rect, t: Tones) {
    let p = ui.painter();
    p.rect_filled(r, 6.0, t.desk);
    p.rect_filled(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 9.0)), egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, t.panel);
    p.rect_filled(Rect::from_min_max(pos2(r.min.x, r.min.y + 10.0), pos2(r.min.x + 34.0, r.max.y)), egui::CornerRadius { nw: 0, ne: 0, sw: 6, se: 0 }, t.panel);
    for i in 0..4 {
        let y = r.min.y + 18.0 + 13.0 * i as f32;
        p.rect_filled(Rect::from_min_size(pos2(r.min.x + 6.0, y), vec2(22.0, 8.0)), 2.0, if i == 1 { t.accent } else { t.raised });
    }
    let c = pos2(r.min.x + 34.0 + (r.width() - 34.0) / 2.0, r.center().y + 4.0);
    p.text(c, Align2::CENTER_CENTER, icons::SHIELD, theme::icon(36.0), t.weak);
}

fn desks(ui: &mut Ui, s: &mut Settings) {
    let t = tones(ui);
    for (desk, name) in [(Desk::Theme, "Like the theme"), (Desk::Linen, "Linen"), (Desk::Slate, "Slate"), (Desk::Black, "Black"), (Desk::White, "White")] {
        let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::click());
        let on = s.desk == desk;
        let line = if on { Stroke::new(2.5, t.accent) } else if resp.hovered() || resp.has_focus() { Stroke::new(1.5, t.text) } else { Stroke::new(1.0, t.weak) };
        ui.painter().circle(rect.center(), 12.0, Settings { desk, ..s.clone() }.desk(t), line);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
        if resp.on_hover_text(name).clicked() {
            s.desk = desk;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_settings_become_usable() {
        assert_eq!(Settings::load(Some("rubbish".into())), Settings::default());
        let s = Settings::load(Some(r#"{"scale": 1e30, "safety": 0, "unknown": 1}"#.into()));
        assert_eq!((s.scale, s.safety), (2.5, 5));
        assert_eq!(Settings::load(Some(s.save())), s);
    }

    #[test]
    fn recent_files_are_unique_and_newest_first() {
        let mut s = Settings::default();
        for i in 0..20 {
            s.note_recent(std::path::Path::new(&format!("/{i}")));
        }
        s.note_recent(std::path::Path::new("/15"));
        assert_eq!(s.recent.len(), RECENT);
        assert_eq!(&s.recent[..2], ["/15", "/19"]);
    }

    #[test]
    fn two_windows_change_different_settings() {
        let base = Settings { recent: vec!["/old".into()], ..Default::default() };
        let (mut a, mut b) = (base.clone(), base.clone());
        (a.scale, a.save_file) = (1.3, true);
        a.note_recent(std::path::Path::new("/a"));
        (b.grid, b.scale) = (true, 1.0);
        b.note_recent(std::path::Path::new("/b"));
        b.merge(&base, a.clone());
        assert_eq!((b.scale, b.save_file, b.grid), (1.3, true, true));
        assert_eq!(b.recent, ["/b", "/old", "/a"]);
        let stored = a.clone();
        a.merge(&stored, b.clone());
        assert_eq!(a, b);
    }
}
