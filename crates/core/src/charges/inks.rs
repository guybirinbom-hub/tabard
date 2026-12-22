//! Turning a [`Look`] into concrete paints.

use super::{Look, Role};
use crate::color::{Ink, Rgb, Tincture, TinctureClass};
use crate::render::Ctx;
use crate::style;

/// Line width of the plain look, in units of a top-level field; other styles are relative to it.
const PLAIN_LINE: f64 = 4.0;

/// What a charge usually looks like.
#[derive(Default)]
pub struct Habit<'a> {
    pub natural: &'a [Rgb],
    pub suggested: [&'a str; 2],
}

pub struct Inks {
    pub main: String,
    second: String,
    third: String,
    white: String,
    lines: [Rgb; 3],
    light: Rgb,
    /// Multiplies the line widths of the art.
    pub weight: f64,
    fixed: Vec<(Rgb, Rgb)>,
}

impl Inks {
    /// `unit`: the field's unit measured in art coordinates.
    pub fn new(ctx: &mut Ctx, look: &Look, group: &str, habit: &Habit, unit: f64) -> Inks {
        let own = |i: usize| habit.natural.get(i).filter(|_| look.proper).map(|&c| Ink::Custom(c));
        let main_ink = own(0).unwrap_or(look.fill.main_ink());
        let (mut auto2, mut auto3) = companions(ctx, main_ink, group);
        auto2 = suggestion(ctx, main_ink, habit.suggested[0]).unwrap_or(auto2);
        auto3 = suggestion(ctx, main_ink, habit.suggested[1]).unwrap_or(auto3);
        let second = look.second.or(own(1)).unwrap_or(auto2);
        let third = look.third.or(own(2)).unwrap_or(auto3);
        let main = match own(0) {
            Some(i) => ctx.ink(i, unit),
            None => ctx.paint(look.fill, unit),
        };
        let lines = [main_ink, second, third].map(|i| line_for(ctx, i));
        Inks {
            main,
            second: ctx.ink(second, unit),
            third: ctx.ink(third, unit),
            white: ctx.ink(Ink::T(Tincture::Argent), unit),
            light: style::tone(ctx, main_ink).mix(Rgb::hex(0xfff3d6), 0.75),
            weight: (ctx.line().1 / PLAIN_LINE).clamp(0.0, 6.0),
            lines,
            fixed: vec![],
        }
    }

    pub fn key(&self) -> String {
        format!("{}:{}:{}:{:?}:{}", self.main, self.second, self.third, self.lines, self.weight)
    }

    /// Fill, and colour of the line around it.
    pub fn paint(&self, r: Role) -> (String, Rgb) {
        let main = self.lines[0];
        match r {
            Role::None => ("none".into(), main),
            Role::Main => (self.main.clone(), main),
            Role::Second => (self.second.clone(), self.lines[1]),
            Role::Third => (self.third.clone(), self.lines[2]),
            Role::Line | Role::Shade => (main.css(), main),
            Role::White => (self.white.clone(), main),
            Role::Light => (self.light.css(), main),
            Role::Fixed(c) => (self.fixed.iter().find(|f| f.0 == c).map_or(c, |f| f.1).css(), main),
        }
    }

    /// Strength of translucent planes.
    pub fn alpha(&self, r: Role) -> f64 {
        match r {
            Role::Light => 0.55,
            Role::Shade => 0.4,
            _ => 1.0,
        }
    }
}

/// Colour of engraved lines on an ink: a deep relative of it, or a lighter one on black.
fn line_for(ctx: &Ctx, ink: Ink) -> Rgb {
    let c = style::tone(ctx, ink);
    if c.luminance() < 0.03 {
        c.mix(Rgb::hex(0xd8c8a8), 0.42)
    } else {
        c.mix(Rgb::hex(0x1c0b05), if c.luminance() > 0.3 { 0.78 } else { 0.68 })
    }
}

fn is_gold(c: Rgb) -> bool {
    c.luminance() > 0.35 && c.to_hsl().1 > 0.3
}

/// Default colour named by a charge: a tincture, `metal` (Or, or gules on gold) or `dark` (sable,
/// or gold on dark things). Falls back to metal when it would vanish against the main colour.
fn suggestion(ctx: &Ctx, main: Ink, name: &str) -> Option<Ink> {
    let c = ctx.rgb(main);
    let metal = Ink::T(if is_gold(c) { Tincture::Gules } else { Tincture::Or });
    let ink = match name {
        "" => return None,
        "metal" => metal,
        "dark" => Ink::T(Tincture::Sable),
        t => Ink::T(Tincture::from_id(t)?),
    };
    let r = ctx.rgb(ink);
    let near = [(c.0, r.0), (c.1, r.1), (c.2, r.2)].iter().map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() < 90;
    Some(if near { metal } else { ink })
}

/// Second and third colours when none are chosen, following heraldic habit: beasts are armed and
/// langued gules unless they are gules themselves, birds are armed Or, objects mix metal and colour.
fn companions(ctx: &Ctx, main: Ink, group: &str) -> (Ink, Ink) {
    let t = |t: Tincture| Ink::T(t);
    let rgb = ctx.rgb(main);
    let (hue, sat, _) = rgb.to_hsl();
    let red = match main {
        Ink::T(t) => matches!(t, Tincture::Gules | Tincture::Sanguine | Tincture::Murrey | Tincture::Tenne | Tincture::Orange),
        Ink::Custom(_) => sat > 0.35 && !(25.0..330.0).contains(&hue) && rgb.luminance() < 0.35,
    };
    let metal = match main {
        Ink::T(t) => t.class() == TinctureClass::Metal || rgb.luminance() > 0.45,
        Ink::Custom(_) => rgb.luminance() > 0.35,
    };
    let gold = is_gold(rgb);
    let langued = if red { Tincture::Azure } else { Tincture::Gules };
    match group {
        "Birds" => (t(if gold { Tincture::Gules } else { Tincture::Or }), t(langued)),
        "Lions" | "Beasts" | "Mythical" | "Heads and limbs" | "Insects and reptiles" | "Sea life" => (t(langued), t(langued)),
        "Trees and plants" | "Flowers" if gold => (t(Tincture::Vert), t(Tincture::Gules)),
        "Trees and plants" | "Flowers" => (t(Tincture::Or), t(if red { Tincture::Vert } else { Tincture::Argent })),
        _ if gold => (t(Tincture::Gules), t(Tincture::Argent)),
        _ if metal => (t(Tincture::Or), t(Tincture::Gules)),
        _ => (t(Tincture::Or), t(Tincture::Argent)),
    }
}
