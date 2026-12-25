//! The design adviser: a quiet badge in the status bar that opens a list of remarks.

use crate::app::App;
use crate::theme::{self, tones};
use crate::widgets::heading;
use crate::{icons, inks, studio::Selection};
use eframe::egui::{self, vec2, Popup, PopupCloseBehavior, RichText, Sense, Ui};
use tabard_core::lint::{self, Finding, Severity};

#[derive(Default)]
pub struct State {
    /// Version of the design that `findings` are about.
    checked: Option<u64>,
    findings: Vec<Finding>,
    /// Key of the finding that shows more than its buttons.
    unfolded: Option<(String, More)>,
}

#[derive(Clone, Copy, PartialEq)]
enum More {
    Why,
    Ignore,
}

/// Findings the user does not want to see again, kept between sessions.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Ignored {
    findings: Vec<String>,
    rules: Vec<String>,
}

/// More would only slow down the start.
const MOST_IGNORED: usize = 400;

impl Ignored {
    fn id() -> egui::Id {
        egui::Id::unique("ignored advice")
    }

    fn load(ui: &Ui) -> Ignored {
        ui.data_mut(|d| d.get_persisted(Self::id())).unwrap_or_default()
    }

    fn store(mut self, ui: &Ui) {
        let extra = self.findings.len().saturating_sub(MOST_IGNORED);
        self.findings.drain(..extra);
        ui.data_mut(|d| d.insert_persisted(Self::id(), self));
    }

    fn hides(&self, f: &Finding) -> bool {
        self.rules.iter().any(|r| r == f.rule) || self.findings.contains(&f.key())
    }
}

enum Act {
    Select(u64),
    Fix(usize),
    Ignore(String),
    Mute(&'static str),
    Restore,
}

fn refresh(app: &mut App, ui: &Ui) {
    let s = &mut app.panels.advice;
    let version = Some(app.thumbs.design());
    // While something is dragged or typed, advice about every step on the way would only flicker.
    let busy = ui.input(|i| i.pointer.any_down()) || app.thumbs.is_design_changing();
    if s.checked.is_none() || (!busy && s.checked != version) {
        s.findings = lint::check(&app.studio.doc);
        // Advice about colours is of no use where they neither show nor can be changed.
        let kind = &app.studio.doc.style.kind;
        s.findings.retain(|f| !f.is_about_colour() || inks::shows(kind, f.layer.is_none() && inks::is_field(&f.coat)));
        s.checked = version;
    }
}

/// The badge at the right end of the status bar.
pub fn badge(app: &mut App, ui: &mut Ui) {
    refresh(app, ui);
    let ignored = Ignored::load(ui);
    let (hidden, shown): (Vec<_>, Vec<_>) = (0..app.panels.advice.findings.len()).partition(|i| ignored.hides(&app.panels.advice.findings[*i]));
    let serious = shown.iter().any(|i| app.panels.advice.findings[*i].severity == Severity::Warning);
    let t = tones(ui);
    let (icon, text, ink) = match shown.len() {
        0 => (icons::CHECK_CIRCLE, String::new(), t.weak),
        n => (icons::LIGHTBULB, n.to_string(), if serious { t.accent.lerp_to_gamma(t.text, 0.3) } else { t.weak }),
    };
    let label = match shown.len() {
        0 => "Design advice: nothing to improve".to_string(),
        1 => "One piece of design advice".to_string(),
        n => format!("{n} pieces of design advice"),
    };
    let button = egui::Button::new(RichText::new(format!("{icon} {text}")).size(15.0).color(ink)).frame_when_inactive(false).min_size(vec2(34.0, 22.0));
    let r = ui.add(button);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    let r = r.on_hover_text(label);

    let mut act = None;
    let layout = egui::Layout::top_down(egui::Align::Min);
    Popup::menu(&r).layout(layout).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(348.0);
        heading(ui, "Advice");
        if shown.is_empty() {
            ui.label(if hidden.is_empty() {
                "Nothing to improve. The colours contrast, everything can be seen and is where it should be."
            } else {
                "Nothing else to mention."
            });
        }
        let s = &mut app.panels.advice;
        egui::ScrollArea::vertical().max_height((ui.ctx().content_rect().height() - 220.0).clamp(160.0, 460.0)).show(ui, |ui| {
            for i in &shown {
                if let Some(a) = entry(ui, &s.findings[*i], *i, &mut s.unfolded, app.studio.selection) {
                    act = Some(a);
                }
            }
        });
        if !hidden.is_empty() {
            ui.separator();
            ui.horizontal(|ui| {
                ui.weak(if hidden.len() == 1 { "1 remark ignored".into() } else { format!("{} remarks ignored", hidden.len()) });
                if ui.link("Show again").clicked() {
                    act = Some(Act::Restore);
                }
            });
        }
        ui.add_space(4.0);
    });
    if let Some(a) = act {
        perform(app, ui, a, ignored);
    }
}

fn entry(ui: &mut Ui, f: &Finding, index: usize, unfolded: &mut Option<(String, More)>, selection: Selection) -> Option<Act> {
    let t = tones(ui);
    let mut act = None;
    let key = f.key();
    let selected = f.layer.is_some_and(|l| selection == Selection::Layer(l));
    let frame = egui::Frame::new().fill(if selected { t.raised } else { t.sunken }).corner_radius(7.0).inner_margin(egui::Margin::symmetric(10, 8));
    ui.push_id(&key, |ui| {
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let text = ui
                .scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal_top(|ui| {
                        let (icon, ink) = if f.severity == Severity::Warning { (icons::WARNING, t.accent) } else { (icons::LIGHTBULB, t.weak) };
                        ui.label(RichText::new(icon).font(theme::icon(17.0)).color(ink));
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(RichText::new(&f.title).font(theme::bold(15.0))).wrap().selectable(false));
                            ui.add(egui::Label::new(RichText::new(&f.detail).color(t.weak)).wrap().selectable(false));
                        });
                    });
                })
                .response;
            if let Some(layer) = f.layer {
                let r = ui.interact(text.rect, ui.scope_id().with("go"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Select: {}", f.title)));
                if r.on_hover_text("Click to select it").clicked() {
                    act = Some(Act::Select(layer));
                }
            }
            let more = unfolded.as_ref().filter(|u| u.0 == key).map(|u| u.1);
            if more == Some(More::Why) {
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(f.why).italics()).wrap());
            }
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().button_padding = vec2(9.0, 4.0);
                if let Some(fix) = &f.fix {
                    let b = egui::Button::new(RichText::new(&fix.label).font(theme::bold(14.0))).fill(t.panel).stroke(egui::Stroke::new(1.0, t.line)).min_size(vec2(0.0, 26.0));
                    if ui.add(b).on_hover_text("Fix it. Undo brings the old state back.").clicked() {
                        act = Some(Act::Fix(index));
                    }
                }
                for (what, text) in [(More::Why, "Why?"), (More::Ignore, "Ignore")] {
                    let on = more == Some(what);
                    if ui.add(egui::Button::new(text).selected(on).frame_when_inactive(false).min_size(vec2(0.0, 26.0))).clicked() {
                        *unfolded = (!on).then(|| (key.clone(), what));
                    }
                }
            });
            // egui keeps one menu open at a time, so this choice unfolds in place.
            if more == Some(More::Ignore) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().button_padding = vec2(9.0, 4.0);
                    if ui.button("Only this one").clicked() {
                        act = Some(Act::Ignore(key.clone()));
                    }
                    let kind = format!("Never mention “{}”", lint::rule_name(f.rule).to_lowercase());
                    if ui.add(egui::Button::new(kind).truncate()).clicked() {
                        act = Some(Act::Mute(f.rule));
                    }
                });
            }
        });
    });
    act
}

fn perform(app: &mut App, ui: &Ui, act: Act, mut ignored: Ignored) {
    match act {
        Act::Select(id) => app.studio.select_layer(id),
        Act::Fix(i) => {
            let Some(f) = app.panels.advice.findings.get(i).cloned() else { return };
            let Some(fix) = &f.fix else { return };
            if lint::apply(&mut app.studio.doc, fix) {
                if let Some(id) = f.layer {
                    app.studio.select_layer(id);
                }
            } else {
                app.say(ui.ctx(), "The design has changed. Look at the advice again.");
            }
        }
        Act::Ignore(key) => {
            ignored.findings.push(key);
            ignored.store(ui);
        }
        Act::Mute(rule) => {
            ignored.rules.push(rule.into());
            ignored.store(ui);
        }
        Act::Restore => {
            // Only what concerns this design; other ignored remarks stay ignored.
            let findings = &app.panels.advice.findings;
            ignored.rules.retain(|r| !findings.iter().any(|f| f.rule == r));
            ignored.findings.retain(|k| !findings.iter().any(|f| f.key() == *k));
            ignored.store(ui);
        }
    }
}
