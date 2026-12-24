//! Look of the application itself: a quiet workshop that leaves the colour to the design.

use eframe::egui::{
    self, epaint::Shadow, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak, Margin, Stroke,
    TextStyle, Theme,
};
use egui::theme::{DefaultStyle, StyleProvider};
use egui::widget_style::{CheckboxStyle, StyleArgs, WidgetState};
use std::sync::Arc;

/// Colours used by custom-painted parts of the interface.
#[derive(Clone, Copy)]
pub struct Tones {
    /// Around the design.
    pub desk: Color32,
    pub panel: Color32,
    /// Wells: text fields, thumbnail backgrounds.
    pub sunken: Color32,
    pub raised: Color32,
    pub line: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    /// Fine ornamental lines, and rings around what has the keyboard's attention.
    pub gilt: Color32,
}

pub const WORKSHOP: Tones = Tones {
    desk: Color32::from_rgb(0x15, 0x12, 0x11),
    panel: Color32::from_rgb(0x22, 0x1e, 0x1c),
    sunken: Color32::from_rgb(0x19, 0x16, 0x14),
    raised: Color32::from_rgb(0x32, 0x2c, 0x29),
    line: Color32::from_rgb(0x40, 0x38, 0x34),
    text: Color32::from_rgb(0xec, 0xe3, 0xd4),
    weak: Color32::from_rgb(0xa9, 0x9c, 0x8c),
    accent: Color32::from_rgb(0xb2, 0x3a, 0x2a),
    on_accent: Color32::from_rgb(0xff, 0xf6, 0xe8),
    gilt: Color32::from_rgb(0xc2, 0x98, 0x4a),
};

pub const VELLUM: Tones = Tones {
    desk: Color32::from_rgb(0xd9, 0xcf, 0xbd),
    panel: Color32::from_rgb(0xf4, 0xee, 0xe2),
    sunken: Color32::from_rgb(0xff, 0xfb, 0xf3),
    raised: Color32::from_rgb(0xe7, 0xdd, 0xcb),
    line: Color32::from_rgb(0xcd, 0xc0, 0xaa),
    text: Color32::from_rgb(0x2a, 0x21, 0x1b),
    weak: Color32::from_rgb(0x68, 0x5b, 0x4d),
    accent: Color32::from_rgb(0x9c, 0x2b, 0x22),
    on_accent: Color32::from_rgb(0xff, 0xf8, 0xec),
    gilt: Color32::from_rgb(0x9a, 0x74, 0x2c),
};

pub fn tones(ui: &egui::Ui) -> Tones {
    if ui.visuals().dark_mode { WORKSHOP } else { VELLUM }
}

/// Small capitals, for headings.
pub fn heading(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("caps".into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn icon(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    for (theme, t) in [(Theme::Dark, WORKSHOP), (Theme::Light, VELLUM)] {
        ctx.style_mut_of(theme, |s| style(s, t));
    }
    ctx.replace_widget_theme::<CheckboxStyle>(TickBox);
}

/// Tick boxes are empty wells until ticked; filled ones would look ticked already.
struct TickBox;

impl StyleProvider<CheckboxStyle> for TickBox {
    fn style(&mut self, args: &StyleArgs<'_>) -> CheckboxStyle {
        let mut s: CheckboxStyle = DefaultStyle.style(args);
        let t = if args.style.visuals.dark_mode { WORKSHOP } else { VELLUM };
        s.atom_layout.text_style.color = t.text;
        s.checkbox_frame.fill = t.sunken;
        let line = if args.state == WidgetState::Inactive { t.weak } else { t.text };
        s.checkbox_frame.stroke = Stroke::new(1.0, line);
        s.check_stroke = Stroke::new(2.0, t.text);
        s
    }
}

fn fonts() -> FontDefinitions {
    let mut f = FontDefinitions::default();
    // `down`: the letters sit high in their lines; this puts them in the middle of a button.
    let mut add = |name: &str, down: f32, data: &'static [u8]| {
        let tweak = FontTweak { y_offset_factor: down, ..Default::default() };
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(data).tweak(tweak)));
    };
    const ICONS: &[u8] = include_bytes!("../assets/icons.ttf");
    add("body", 0.08, include_bytes!("../assets/AlegreyaSans-Medium.ttf"));
    add("bold", 0.08, include_bytes!("../assets/AlegreyaSans-Bold.ttf"));
    add("caps", 0.0, include_bytes!("../assets/AlegreyaSC-Medium.ttf"));
    add("icons", 0.0, ICONS);
    // Beside words they stand on the same middle line.
    add("icons in text", 0.2, ICONS);
    // Runes, Hebrew, crosses and so on, so that text fields show what is typed.
    let scripts = tabard_core::text::reading_files();
    scripts.iter().filter(|s| !s.1.is_empty()).for_each(|(id, data)| add(id, 0.0, data));
    let fallback = f.families[&FontFamily::Proportional].clone();
    let chain = |first: &str| {
        let mut v = vec![first.to_string(), "icons in text".into()];
        v.extend(scripts.iter().filter(|s| !s.1.is_empty()).map(|s| s.0.to_string()));
        v.extend(fallback.iter().cloned());
        v
    };
    f.families.insert(FontFamily::Name("bold".into()), chain("bold"));
    f.families.insert(FontFamily::Name("caps".into()), chain("caps"));
    f.families.insert(FontFamily::Name("icons".into()), vec!["icons".into(), "body".into()]);
    f.families.insert(FontFamily::Proportional, chain("body"));
    f
}

fn style(s: &mut egui::Style, t: Tones) {
    for (k, size) in [
        (TextStyle::Small, 12.5),
        (TextStyle::Body, 15.0),
        (TextStyle::Button, 15.0),
        (TextStyle::Monospace, 13.0),
    ] {
        if let Some(f) = s.text_styles.get_mut(&k) {
            f.size = size;
        }
    }
    s.text_styles.insert(TextStyle::Heading, heading(19.0));

    let sp = &mut s.spacing;
    sp.item_spacing = egui::vec2(8.0, 7.0);
    sp.button_padding = egui::vec2(10.0, 5.0);
    sp.interact_size = egui::vec2(36.0, 26.0);
    sp.slider_rail_height = 4.0;
    sp.slider_width = 130.0;
    sp.menu_margin = Margin::same(8);
    sp.window_margin = Margin::same(16);
    // Room for the bar is kept free whether it shows or not. If it took room only when needed, pictures
    // as wide as the panel would shrink with it, fit without it, grow again, and so on for ever.
    let bar = egui::style::ScrollStyle::thin();
    let room = Margin { right: bar.floating_allocated_width as i8, ..Margin::ZERO };
    sp.scroll = egui::style::ScrollStyle { floating_allocated_width: 0.0, content_margin: room, ..bar };

    let v = &mut s.visuals;
    v.override_text_color = None;
    v.weak_text_color = Some(t.weak);
    v.panel_fill = t.panel;
    v.window_fill = t.panel;
    v.window_stroke = Stroke::new(1.0, t.line);
    v.extreme_bg_color = t.sunken;
    v.faint_bg_color = t.panel.lerp_to_gamma(t.raised, 0.5);
    v.hyperlink_color = t.accent.lerp_to_gamma(t.text, 0.25);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_shadow = Shadow { offset: [0, 10], blur: 32, spread: 0, color: Color32::from_black_alpha(110) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 20, spread: 0, color: Color32::from_black_alpha(90) };
    v.selection.bg_fill = t.accent;
    v.selection.stroke = Stroke::new(1.0, t.on_accent);
    v.slider_trailing_fill = true;
    v.indent_has_left_vline = false;
    let r = CornerRadius::same(6);
    let w = &mut v.widgets;
    for (state, bg, line, text) in [
        (&mut w.noninteractive, t.panel, t.line, t.text),
        (&mut w.inactive, t.raised, Color32::TRANSPARENT, t.text),
        (&mut w.hovered, t.raised.lerp_to_gamma(t.text, 0.12), t.line, t.text),
        (&mut w.active, t.accent, t.accent, t.on_accent),
        (&mut w.open, t.raised.lerp_to_gamma(t.text, 0.08), t.line, t.text),
    ] {
        state.bg_fill = bg;
        state.weak_bg_fill = bg;
        state.bg_stroke = Stroke::new(1.0, line);
        state.fg_stroke = Stroke::new(1.0, text);
        state.corner_radius = r;
        state.expansion = 0.0;
    }
    // Tick boxes and slider rails must stand out from the panel; buttons need not.
    w.inactive.bg_fill = t.raised.lerp_to_gamma(t.weak, 0.45);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Contrast ratio as WCAG defines it.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let light = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b() + 0.05
        };
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn text_is_readable_in_both_themes() {
        for (name, t) in [("workshop", WORKSHOP), ("vellum", VELLUM)] {
            for (what, ink, ground, least) in [
                ("text on panel", t.text, t.panel, 4.5),
                ("text on wells", t.text, t.sunken, 4.5),
                ("text on buttons", t.text, t.raised, 4.5),
                ("weak on panel", t.weak, t.panel, 4.5),
                ("weak on wells", t.weak, t.sunken, 4.5),
                ("weak on hovered", t.weak, t.raised, 4.5),
                ("on accent", t.on_accent, t.accent, 4.5),
                ("focus ring", t.gilt, t.panel, 3.0),
                ("focus ring on wells", t.gilt, t.sunken, 3.0),
            ] {
                let c = contrast(ink, ground);
                assert!(c >= least, "{name}: {what} has only {c:.2}");
            }
        }
    }
}
