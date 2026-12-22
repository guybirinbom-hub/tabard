//! The table of styles.

use super::effects::*;
use super::kinds::{Kind, LineArt, LineColor, BASE};
use super::paint::{self, Paint};
use super::{shading, tint};
use crate::color::Rgb;
use crate::util::Info;

const fn lines(color: LineColor, width: f64, swell: f64) -> LineArt {
    LineArt { color, width, swell, divisions: true }
}

const fn relative(width: f64, swell: f64) -> LineArt {
    lines(LineColor::Relative, width, swell)
}

const fn ink(color: u32, width: f64, swell: f64) -> LineArt {
    lines(LineColor::Fixed(color), width, swell)
}

/// Stamp pad ink.
const STAMP: Rgb = Rgb::hex(0x1c3378);

/// Struck, cast or carved in one material; styles set the colours and surface.
const SOLID: Kind = Kind {
    charge: Paint::Sheen(0.8, 0.8),
    line: relative(2.8, 0.3),
    reach: 40.0,
    rim: ("moulding", "moulding"),
    moulded: true,
    bleed: 14.0,
    ..BASE
};

/// Drawn by hand on paper.
const DRAWN: Kind = Kind { rim: ("line", "line"), reach: 24.0, bleed: 14.0, ..BASE };

pub const KINDS: &[Kind] = &[
    Kind {
        info: Info::new("armorial", "Armorial", "Heraldic"),
        about: "Damask fields, gilded charges in low relief and a moulded gilt rim; flags become sewn cloth.",
        tone: pigment,
        field: Paint::Tile(paint::diaper),
        charge: Paint::Sheen(1.0, 0.9),
        line: relative(2.6, 0.0),
        layer: Some(gilded),
        reach: 40.0,
        over: armorial_light,
        cloth_over: cloth_light,
        seam: Some(shading::stitched_seam),
        rim: ("moulding", "hem"),
        moulded: true,
        bleed: 14.0,
        ..BASE
    },
    Kind {
        info: Info::new("heraldic_print", "Armorial print", "Heraldic"),
        about: "Rich flat inks with fine tone-on-tone lines on good paper, like a plate in a book of arms.",
        tone: printed,
        charge: Paint::Sheen(0.35, 0.3),
        line: relative(3.0, 0.3),
        over: faint_paper,
        cloth_over: faint_paper,
        rim: ("rule", "line"),
        ..BASE
    },
    Kind {
        info: Info::new("flat", "Flat colour", "Heraldic"),
        about: "Pure shapes and calm colour without outlines; strength softens the palette.",
        tone: softened,
        line: LineArt { divisions: false, ..relative(2.2, 0.0) },
        rim: ("none", "none"),
        ..BASE
    },
    Kind {
        info: Info::new("bold_outline", "Bold outline", "Heraldic"),
        about: "Heavy dark contours around clear colours; reads well from far away and at small sizes.",
        line: ink(0x1a1512, 7.5, 0.55),
        rim: ("thick", "line"),
        ..BASE
    },
    Kind {
        info: Info::new("fine_line", "Fine line", "Heraldic"),
        about: "Light washes of colour under hairline drawing.",
        tone: washed,
        line: relative(1.9, 0.45),
        rim: ("double_line", "line"),
        ..BASE
    },
    Kind {
        info: Info::new("illuminated", "Illuminated manuscript", "Heraldic"),
        about: "Lapis and vermilion with white-vine scrolls, raised gold leaf, on vellum.",
        tone: medieval,
        field: Paint::Tile(paint::illumination),
        charge: Paint::Sheen(1.2, 0.5),
        line: ink(0x3a1a10, 2.8, 0.2),
        layer: Some(leaf),
        reach: 20.0,
        over: illuminated_light,
        cloth_over: illuminated_light,
        rim: ("moulding", "beaded"),
        moulded: true,
        page: Some(0xefe2c4),
        page_art: old_page,
        bleed: 14.0,
        ..BASE
    },
    Kind {
        info: Info::new("monochrome", "Monochrome ink", "Heraldic"),
        about: "One black ink and its tints on ivory paper; strength sets the contrast.",
        tone: monochrome,
        line: lines(LineColor::Of(against), 3.2, 0.3),
        rim: ("rule", "line"),
        ..BASE
    },
    Kind {
        info: Info::new("line_drawing", "Line drawing", "Heraldic"),
        about: "Only the drawing, no colour: for seals, letterheads and colouring in.",
        tone: |_, _| Rgb::hex(0xfbf8f1),
        line: lines(LineColor::Of(|_, _| Rgb::hex(0x231d18)), 4.6, 0.6),
        rim: ("line", "line"),
        bare: true,
        ..BASE
    },
    Kind {
        info: Info::new("engraving", "Engraving", "Print"),
        about: "Copperplate hatching that stands for the tinctures: dots for gold, upright lines for red, level lines for blue.",
        tone: |c, _| if is_black(c) { Rgb::hex(0xdcd4c2) } else { Rgb::hex(0xf7f1e3) },
        field: Paint::Tile(paint::hatch),
        charge: Paint::Tile(paint::hatch),
        line: lines(LineColor::Of(|_, _| Rgb::hex(0x1d1a1c)), 3.4, 0.25),
        layer: Some(cleared),
        reach: 10.0,
        over: faint_paper,
        cloth_over: faint_paper,
        rim: ("rule", "rule"),
        page: Some(0xf4ecd9),
        page_art: old_page,
        ..BASE
    },
    Kind {
        info: Info::new("tinted_engraving", "Hand-coloured engraving", "Print"),
        about: "Hatched copperplate, coloured by hand in thin washes.",
        tone: hand_tinted,
        field: Paint::Tile(paint::tinted_hatch),
        charge: Paint::Tile(paint::tinted_hatch),
        line: ink(0x2b211d, 3.0, 0.25),
        layer: Some(cleared),
        reach: 10.0,
        over: plate_tone,
        cloth_over: plate_tone,
        rim: ("rule", "rule"),
        page: Some(0xf1e6cd),
        page_art: old_page,
        ..BASE
    },
    Kind {
        info: Info::new("woodcut", "Woodcut", "Print"),
        about: "Knife-cut black and cream with swelling gouge marks and a rough impression.",
        tone: |c, _| Rgb::hex(if tint::grey(c) < 0.5 { 0x1e1814 } else { 0xf0e6d0 }),
        field: Paint::Tile(paint::gouged),
        charge: Paint::Tile(paint::gouged),
        line: lines(LineColor::Of(|c, _| Rgb::hex(if tint::grey(c) < 0.5 { 0xf0e6d0 } else { 0x1e1814 })), 5.4, 0.3),
        layer: Some(cleared),
        reach: 10.0,
        coat: Some(hand_printed),
        rim: ("thick", "thick"),
        page: Some(0xeadfc6),
        page_art: old_page,
        loose: Some(hand_printed),
        ..BASE
    },
    Kind {
        info: Info::new("etching", "Etching", "Print"),
        about: "Trembling sepia lines, cross-hatched darker for darker colours, with plate tone.",
        tone: |_, _| Rgb::hex(0xf3e8d2),
        field: Paint::Tile(paint::cross_shading),
        charge: Paint::Tile(paint::cross_shading),
        line: lines(LineColor::Of(|_, _| Rgb::hex(0x41281a)), 3.4, 0.25),
        layer: Some(cleared),
        reach: 10.0,
        coat: Some(etched),
        over: plate_tone,
        cloth_over: plate_tone,
        rim: ("line", "line"),
        page: Some(0xf0e4cc),
        page_art: old_page,
        ..BASE
    },
    Kind {
        info: Info::new("bookplate", "Victorian bookplate", "Print"),
        about: "Two inks, bottle green and old rose, over fine diapering inside a ruled border.",
        tone: two_inks,
        field: Paint::Tile(paint::diaper),
        charge: Paint::Tile(paint::hatch_fine),
        line: ink(0x1f3028, 3.0, 0.2),
        layer: Some(cleared),
        reach: 10.0,
        over: faint_paper,
        cloth_over: faint_paper,
        rim: ("triple_line", "rule"),
        page: Some(0xf6efdd),
        page_art: old_page,
        ..BASE
    },
    Kind {
        info: Info::new("parchment", "Aged parchment", "Print"),
        about: "Browned inks on worn, stained vellum with a torn edge.",
        tone: faded,
        line: ink(0x3f2412, 3.4, 0.2),
        coat: Some(deckled),
        over: aged,
        cloth_over: aged,
        rim: ("none", "none"),
        bleed: 34.0,
        loose: Some(rubbed),
        ..BASE
    },
    Kind {
        info: Info::new("risograph", "Risograph", "Print"),
        about: "Three grainy soy inks printed slightly out of register.",
        tone: lively,
        line: LineArt { divisions: false, ..relative(3.0, 0.0) },
        whole: Some(riso),
        rim: ("none", "none"),
        page: Some(0xf5eee0),
        bleed: 18.0,
        ..BASE
    },
    Kind {
        info: Info::new("travel_poster", "Travel poster", "Print"),
        about: "Silkscreen flats in sunset colours with long cut shadows and an airbrushed sky.",
        tone: sunset,
        line: LineArt { divisions: false, ..relative(2.4, 0.0) },
        layer: Some(long_shadow),
        reach: 24.0,
        over: poster_light,
        cloth_over: poster_light,
        rim: ("thick", "thick"),
        ..BASE
    },
    Kind {
        info: Info::new("rubber_stamp", "Rubber stamp", "Print"),
        about: "A single blue-black ink, patchy where the rubber missed the paper.",
        tone: |c, _| if tint::grey(c) < 0.5 { STAMP } else { Rgb::WHITE },
        line: lines(LineColor::Of(|c, _| if tint::grey(c) < 0.5 { Rgb::WHITE } else { STAMP }), 5.0, 0.0),
        layer: Some(stamp_gap),
        reach: 12.0,
        whole: Some(stamped),
        rim: ("rule", "rule"),
        page: Some(0xf6f1e4),
        page_art: faint_paper,
        ..BASE
    },
    Kind {
        info: Info::new("stained_glass", "Stained glass", "Materials"),
        about: "Leaded panes with daylight behind them.",
        tone: jewel,
        field: Paint::Tile(paint::quarries),
        charge: Paint::Sheen(0.5, 0.5),
        line: ink(0x17161a, 4.4, 0.2),
        layer: Some(leaded),
        reach: 20.0,
        over: daylight,
        cloth_over: daylight,
        seam: Some(lead_seam),
        seam_always: true,
        rim: ("lead", "lead"),
        moulded: true,
        bleed: 12.0,
        ..BASE
    },
    Kind {
        info: Info::new("enamel", "Cloisonné enamel", "Materials"),
        about: "Glassy colours poured between gold wires.",
        tone: enamelled,
        field: Paint::Tile(paint::wired),
        charge: Paint::Sheen(0.7, 0.5),
        line: ink(0xb9832c, 3.0, 0.2),
        layer: Some(cloisonne),
        reach: 16.0,
        over: enamel_light,
        cloth_over: enamel_light,
        seam: Some(gold_seam),
        seam_always: true,
        rim: ("moulding", "moulding"),
        moulded: true,
        bleed: 12.0,
        ..BASE
    },
    Kind {
        info: Info::new("gold", "Gold", "Materials"),
        about: "Everything struck in gold: burnished charges on dark chased ground.",
        tone: |c, _| tint::ramp(&[0x2c1605, 0x70430f, 0xb87d20, 0xe3b24c, 0xfae39c], tint::grey(c)),
        field: Paint::Tile(paint::chased),
        layer: Some(foiled),
        over: foil_light,
        cloth_over: foil_light,
        ..SOLID
    },
    Kind {
        info: Info::new("silver", "Silver", "Materials"),
        about: "Bright silver relief over a blackened, chased ground.",
        tone: |c, _| tint::ramp(&[0x1b1a1c, 0x4d4b4e, 0x908e8e, 0xcac7c2, 0xf8f5ee], tint::grey(c)),
        field: Paint::Tile(paint::chased),
        layer: Some(polished),
        over: silver_light,
        cloth_over: silver_light,
        ..SOLID
    },
    Kind {
        info: Info::new("steel", "Brushed steel", "Materials"),
        about: "Cool brushed plates that keep a breath of the original colours.",
        tone: |c, k| tint::ramp(&[0x12161a, 0x38424b, 0x74808a, 0xb2bdc5, 0xedf2f5], tint::grey(c)).mix(c, 0.34 - 0.2 * k),
        layer: Some(polished),
        over: steel_light,
        cloth_over: steel_light,
        ..SOLID
    },
    Kind {
        info: Info::new("bronze", "Bronze plaque", "Materials"),
        about: "Cast bronze on a stippled ground, with verdigris in the hollows.",
        tone: |c, _| tint::ramp(&[0x1e1209, 0x4b2c14, 0x7f4d23, 0xb67f40, 0xe5b877], tint::grey(c)),
        field: Paint::Tile(paint::stippled),
        layer: Some(cast_bronze),
        over: patina,
        cloth_over: patina,
        ..SOLID
    },
    Kind {
        info: Info::new("wax_seal", "Wax seal", "Materials"),
        about: "Pressed into a pool of red sealing wax.",
        tone: |c, _| tint::ramp(&[0x6e0f13, 0x94191b, 0xa82222, 0xb92e2b, 0xc83c35], tint::grey(c)),
        layer: Some(wax_pressed),
        coat: Some(wax),
        over: wax_light,
        cloth_over: wax_light,
        rim: ("none", "none"),
        bleed: 90.0,
        ..SOLID
    },
    Kind {
        info: Info::new("stone", "Carved stone", "Materials"),
        about: "Weathered limestone, cut deep under raking light.",
        tone: |c, k| tint::ramp(&[0x47433b, 0x736c5e, 0x9d9583, 0xcbc3af, 0xebe4d5], tint::grey(c)).mix(c, 0.16 * (1.0 - k)),
        charge: Paint::Sheen(0.4, 0.4),
        layer: Some(carved_stone),
        over: stone_light,
        cloth_over: stone_light,
        ..SOLID
    },
    Kind {
        info: Info::new("wood", "Carved wood", "Materials"),
        about: "Oak, walnut and lime wood, carved and oiled.",
        tone: |c, k| tint::ramp(&[0x2b160a, 0x5c3418, 0x8c582b, 0xb98345, 0xdcb277], tint::grey(c)).mix(c, 0.14 * (1.0 - k)),
        charge: Paint::Sheen(0.5, 0.5),
        layer: Some(carved_wood),
        over: wood_light,
        cloth_over: wood_light,
        ..SOLID
    },
    Kind {
        info: Info::new("leather", "Tooled leather", "Materials"),
        about: "Saddle leather, embossed, dyed and stitched along the edge.",
        tone: |c, k| tint::ramp(&[0x28120a, 0x552811, 0x7d421f, 0xa76634, 0xcf9656], tint::grey(c)).mix(c, 0.22 * (1.0 - k)),
        charge: Paint::Sheen(0.4, 0.4),
        layer: Some(tooled),
        over: leather_light,
        cloth_over: leather_light,
        rim: ("stitched", "stitched"),
        ..SOLID
    },
    Kind {
        info: Info::new("patch", "Embroidered patch", "Materials"),
        about: "Twill ground, satin-stitched charges and a merrowed edge.",
        tone: pigment,
        field: Paint::Tile(paint::threads),
        charge: Paint::Tile(paint::threads),
        line: relative(3.4, 0.2),
        layer: Some(embroidered),
        reach: 40.0,
        over: patch_light,
        cloth_over: patch_light,
        seam: Some(shading::stitched_seam),
        seam_always: true,
        rim: ("merrowed", "merrowed"),
        moulded: true,
        bleed: 14.0,
        ..BASE
    },
    Kind {
        info: Info::new("tapestry", "Tapestry", "Materials"),
        about: "Woven in faded wool, with stepped outlines and ribbed wefts.",
        tone: |c, k| softened(pigment(c, k), 0.35).mix(Rgb::hex(0x9a7a4c), 0.05 + 0.1 * k),
        field: Paint::Tile(paint::diaper),
        line: relative(4.4, 0.0),
        coat: Some(woven),
        over: wool,
        cloth_over: wool,
        rim: ("hem", "hem"),
        moulded: true,
        loose: Some(woven),
        ..BASE
    },
    Kind {
        info: Info::new("mosaic", "Mosaic", "Materials"),
        about: "Uneven glass tesserae bedded in mortar.",
        tone: pigment,
        line: relative(3.4, 0.0),
        layer: Some(grouted),
        reach: 10.0,
        over: tesserae,
        cloth_over: tesserae,
        seam: Some(grout_seam),
        seam_always: true,
        rim: ("moulding", "moulding"),
        moulded: true,
        bleed: 12.0,
        ..BASE
    },
    Kind {
        info: Info::new("glass", "Coloured glass", "Materials"),
        about: "Thick polished glass with bright edges and tinted shadows.",
        tone: jewel,
        charge: Paint::Sheen(0.5, 0.6),
        line: relative(2.4, 0.0),
        layer: Some(glassy),
        reach: 40.0,
        over: glass_light,
        cloth_over: glass_light,
        rim: ("moulding", "moulding"),
        moulded: true,
        bleed: 14.0,
        ..BASE
    },
    Kind {
        info: Info::new("delft", "Blue and white tile", "Materials"),
        about: "Cobalt brushwork sinking into a white tin glaze.",
        tone: |c, _| tint::ramp(&[0x142a72, 0x2e55ad, 0x9db8e2, 0xeaf0f6, 0xfcfcf8], tint::grey(c)),
        field: Paint::Tile(paint::diaper),
        charge: Paint::Sheen(0.0, 0.9),
        line: ink(0x142862, 3.6, 0.2),
        coat: Some(cobalt),
        over: glazed,
        cloth_over: glazed,
        rim: ("rule", "rule"),
        loose: Some(cobalt),
        ..BASE
    },
    Kind {
        info: Info::new("cameo", "Jasperware cameo", "Materials"),
        about: "White biscuit figures in soft relief on Wedgwood blue.",
        tone: |c, _| tint::ramp(&[0x2f4c78, 0x4c70a0, 0x86a6c6, 0xe6ebe9, 0xfaf8f1], tint::grey(c)),
        charge: Paint::Flat,
        line: relative(2.2, 0.0),
        layer: Some(cameo),
        over: cameo_light,
        cloth_over: cameo_light,
        rim: ("beaded", "beaded"),
        ..SOLID
    },
    Kind {
        info: Info::new("watercolour", "Watercolour", "Painted"),
        about: "Pooled washes with dark edges, blooms and granulation on cold-pressed paper.",
        tone: diluted,
        line: relative(2.0, 0.0),
        layer: Some(wash),
        coat: Some(loose_edge),
        over: cold_press,
        cloth_over: cold_press,
        rim: ("none", "none"),
        page: Some(0xfbf8f0),
        page_art: faint_paper,
        bleed: 30.0,
        ..DRAWN
    },
    Kind {
        info: Info::new("oil", "Oil paint", "Painted"),
        about: "Thick impasto dragged across canvas.",
        tone: |c, k| pigment(c, 0.4 + 0.5 * k),
        charge: Paint::Sheen(0.8, 0.8),
        line: relative(4.0, 0.0),
        coat: Some(impasto),
        over: canvas_light,
        cloth_over: canvas_light,
        rim: ("picture", "picture"),
        moulded: true,
        loose: Some(impasto),
        ..DRAWN
    },
    Kind {
        info: Info::new("ink_wash", "Ink wash", "Painted"),
        about: "Diluted black ink in broad brush washes.",
        tone: |c, k| tint::ramp(&[0x1b1d22, 0x555860, 0x9c9d9f, 0xddd9d0, 0xf6f2e8], contrast(tint::grey(c), 0.7 + 0.5 * k)),
        line: ink(0x17181c, 3.4, 0.3),
        layer: Some(wash),
        coat: Some(loose_edge),
        over: cold_press,
        cloth_over: cold_press,
        rim: ("none", "none"),
        page: Some(0xf8f4ea),
        page_art: faint_paper,
        bleed: 30.0,
        ..DRAWN
    },
    Kind {
        info: Info::new("pencil", "Pencil sketch", "Painted"),
        about: "Graphite lines gone over twice, shaded in slanting strokes.",
        tone: |c, k| tint::ramp(&[0x37383d, 0x6c6d72, 0xa4a4a5, 0xdcdad5, 0xf7f3ea], contrast(tint::grey(c), 0.6 + 0.6 * k)),
        line: ink(0x37383d, 3.2, 0.3),
        coat: Some(sketched),
        over: pencil_paper,
        cloth_over: pencil_paper,
        page: Some(0xf7f3ea),
        page_art: faint_paper,
        loose: Some(rubbed),
        ..DRAWN
    },
    Kind {
        info: Info::new("crayon", "Coloured pencil", "Painted"),
        about: "Waxy colour laid down in strokes, with the paper showing through.",
        tone: |c, _| lively(c, 0.5),
        line: relative(3.6, 0.3),
        coat: Some(sketched),
        over: waxy,
        cloth_over: waxy,
        page: Some(0xfbf6ea),
        page_art: faint_paper,
        loose: Some(rubbed),
        ..DRAWN
    },
    Kind {
        info: Info::new("chalk", "Chalk on slate", "Painted"),
        about: "Dusty chalk on a half-wiped blackboard.",
        tone: chalky,
        line: lines(LineColor::Of(chalk_line), 4.2, 0.3),
        coat: Some(chalked),
        over: board_gaps,
        cloth_over: board_gaps,
        page: Some(0x25302b),
        page_art: slate,
        rim: ("rule", "rule"),
        loose: Some(dusty),
        ..DRAWN
    },
    Kind {
        info: Info::new("charcoal", "Charcoal", "Painted"),
        about: "Soft black, smudged by hand and heightened with white, on toned paper.",
        tone: |c, k| tint::ramp(&[0x1f1b19, 0x453e3a, 0x9a9187, 0xd8d0c2, 0xf0e9dc], contrast(tint::grey(c), 0.7 + 0.5 * k)),
        line: lines(LineColor::Of(|c, _| Rgb::hex(if tint::grey(c) < 0.42 { 0xf4eee2 } else { 0x181412 })), 5.0, 0.3),
        coat: Some(smudged),
        over: charcoal_grain,
        cloth_over: charcoal_grain,
        page: Some(0xeee7da),
        page_art: faint_paper,
        rim: ("rule", "rule"),
        loose: Some(dusty),
        ..DRAWN
    },
    Kind {
        info: Info::new("neon", "Neon sign", "Modern"),
        about: "Glowing glass tubes on a night wall.",
        tone: |c, _| Rgb::hex(0x0d0b17).mix(c, 0.13),
        line: lines(LineColor::Of(|c, _| tube(c)), 4.6, 0.2),
        layer: Some(tubes),
        reach: 20.0,
        coat: Some(bloom),
        over: night_wall,
        cloth_over: night_wall,
        rim: ("neon", "neon"),
        page: Some(0x0a0911),
        page_art: night_wall,
        bare: true,
        bleed: 30.0,
        loose: Some(bloom),
        ..BASE
    },
    Kind {
        info: Info::new("blueprint", "Blueprint", "Modern"),
        about: "White construction lines on cyanotype paper with a drafting grid.",
        tone: |c, k| tint::ramp(&[0x123c74, 0x1b4f90, 0x2560a6, 0x3673b8], tint::grey(c)).mix(Rgb::hex(0x174884), 0.6 - 0.4 * k),
        line: lines(LineColor::Of(|_, _| Rgb::hex(0xdfeeff)), 4.0, 0.3),
        coat: Some(drafted),
        rim: ("double_line", "double_line"),
        page: Some(0x174884),
        page_art: drafting_grid,
        bare: true,
        bleed: 30.0,
        ..BASE
    },
    Kind {
        info: Info::new("hologram", "Hologram", "Modern"),
        about: "Projected light: cyan bloom, hexagon mesh and scan lines.",
        tone: |c, k| tint::ramp(&[0x051019, 0x0a3044, 0x0f5f76, 0x2596a8, 0x7cd3da], tint::grey(c)).mix(c, 0.26 - 0.2 * k),
        line: lines(LineColor::Of(|_, _| Rgb::hex(0xb9f8ff)), 3.4, 0.2),
        coat: Some(projected),
        over: projection,
        cloth_over: projection,
        rim: ("double_line", "double_line"),
        page: Some(0x050a11),
        bleed: 24.0,
        loose: Some(projected),
        ..BASE
    },
    Kind {
        info: Info::new("stealth", "Stealth badge", "Modern"),
        about: "Low-key matt black and gunmetal with only a trace of colour.",
        tone: |c, k| tint::ramp(&[0x101113, 0x222529, 0x3c4147, 0x737a82, 0xaeb4ba], tint::grey(c)).mix(c, 0.32 - 0.24 * k),
        layer: Some(stealth),
        over: stealth_light,
        cloth_over: stealth_light,
        ..SOLID
    },
    Kind {
        info: Info::new("paper_cut", "Paper cut", "Modern"),
        about: "Sheets of coloured paper stacked with soft shadows between them.",
        tone: softened,
        line: relative(2.0, 0.0),
        layer: Some(paper_layer),
        reach: 60.0,
        over: paper_light,
        cloth_over: paper_light,
        rim: ("none", "none"),
        bleed: 8.0,
        ..BASE
    },
    Kind {
        info: Info::new("comic", "Comic book", "Playful"),
        about: "Black ink, solid drop shadows and halftone dots.",
        tone: lively,
        line: ink(0x14110f, 5.5, 0.2),
        layer: Some(inked),
        reach: 24.0,
        over: comic_dots,
        cloth_over: comic_dots,
        rim: ("thick", "thick"),
        ..BASE
    },
    Kind {
        info: Info::new("pop_art", "Pop art", "Playful"),
        about: "Loud inks, Ben-Day dots and white registration gaps.",
        tone: loud,
        field: Paint::Tile(paint::ben_day),
        line: ink(0x101014, 5.0, 0.2),
        layer: Some(pop_halo),
        reach: 30.0,
        rim: ("thick", "thick"),
        ..BASE
    },
    Kind {
        info: Info::new("sticker", "Die-cut sticker", "Playful"),
        about: "Thick white border, a soft shadow and a hint of gloss.",
        tone: lively,
        line: relative(3.4, 0.0),
        whole: Some(die_cut),
        over: sticker_light,
        cloth_over: sticker_light,
        rim: ("line", "line"),
        bleed: 84.0,
        ..BASE
    },
    Kind {
        info: Info::new("clay", "Modelling clay", "Playful"),
        about: "Plump, matt shapes pressed together by hand.",
        tone: |c, _| softened(lively(c, 0.4), 0.55),
        line: relative(4.0, 0.0),
        layer: Some(putty),
        reach: 50.0,
        over: putty_light,
        cloth_over: putty_light,
        rim: ("rope", "rope"),
        moulded: true,
        bleed: 14.0,
        ..BASE
    },
];

// Colour treatments

fn hsl(c: Rgb, f: impl Fn(f64, f64, f64) -> (f64, f64, f64)) -> Rgb {
    let (h, s, l) = c.to_hsl();
    let (h, s, l) = f(h, s, l);
    Rgb::from_hsl(h, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn contrast(v: f64, by: f64) -> f64 {
    ((v - 0.45) * by + 0.45).clamp(0.0, 1.0)
}

fn is_black(c: Rgb) -> bool {
    tint::grey(c) < 0.16
}

/// White, grey, black and creams.
fn is_grey(c: Rgb) -> bool {
    tint::chroma(c) < 0.16
}

/// Takes the edge off colours no pigment could reach.
fn pigment(c: Rgb, k: f64) -> Rgb {
    hsl(c, |h, s, l| {
        let over = ((s - 0.72) / 0.28).max(0.0) * (1.0 - (2.0 * l - 1.0).abs());
        (h, s - 0.3 * k * over, l * (1.0 - 0.12 * k * over))
    })
}

fn printed(c: Rgb, k: f64) -> Rgb {
    pigment(c, 0.8).mix(Rgb::hex(0xf0dfba), 0.04 + 0.08 * k)
}

/// Calmer and a little lighter.
fn softened(c: Rgb, k: f64) -> Rgb {
    hsl(c, |h, s, l| (h, s * (1.0 - 0.3 * k), l + (0.6 - l) * 0.3 * k * (1.0 - (2.0 * l - 1.0).abs())))
}

fn washed(c: Rgb, k: f64) -> Rgb {
    c.mix(Rgb::hex(0xfaf5ea), 0.2 + 0.4 * k)
}

fn medieval(c: Rgb, k: f64) -> Rgb {
    let c = hsl(c, |h, s, l| (h, s * (1.0 + 0.1 * k), l * (1.0 + 0.1 * k)));
    if is_black(c) { Rgb::hex(0x231c22) } else { c }
}

fn monochrome(c: Rgb, k: f64) -> Rgb {
    tint::ramp(&[0x16120f, 0x3b332c, 0x847767, 0xd6cab4, 0xf7f0e0], contrast(tint::grey(c), 0.6 + 0.8 * k))
}

/// Paper lines on dark tints, ink lines on light ones.
fn against(c: Rgb, k: f64) -> Rgb {
    let t = monochrome(c, k);
    if tint::grey(t) < 0.42 { t.mix(Rgb::hex(0xf7f0e0), 0.62) } else { t.mix(Rgb::hex(0x16120f), 0.86) }
}

fn hand_tinted(c: Rgb, k: f64) -> Rgb {
    let thin = c.mix(Rgb::hex(0xf4e8cc), 0.52 - 0.34 * k);
    if is_black(c) { Rgb::hex(0xb9ad9b) } else { thin }
}

/// Reds and golds print in the warm ink, everything else in the cool one.
fn two_inks(c: Rgb, k: f64) -> Rgb {
    let (h, _, _) = c.to_hsl();
    let g = contrast(tint::grey(c), 0.8 + 0.4 * k);
    if !is_grey(c) && !(70.0..320.0).contains(&h) {
        tint::ramp(&[0x5e2420, 0x963b31, 0xc18f61, 0xead6a8, 0xf6efdd], g)
    } else {
        tint::ramp(&[0x1d3329, 0x3d5c4d, 0x7f9a88, 0xd3dcc8, 0xf6efdd], g)
    }
}

fn faded(c: Rgb, k: f64) -> Rgb {
    hsl(c, |h, s, l| (h, s * (0.95 - 0.3 * k), l)).mix(Rgb::hex(0xc9a468), 0.08 + 0.2 * k)
}

fn lively(c: Rgb, k: f64) -> Rgb {
    hsl(c, |h, s, l| {
        let mid = 1.0 - (2.0 * l - 1.0).abs();
        (h, if !is_grey(c) { s + (1.0 - s) * (0.2 + 0.3 * k) } else { s }, l + 0.12 * mid * (0.5 + k) * f64::from(l < 0.5))
    })
}

fn loud(c: Rgb, k: f64) -> Rgb {
    hsl(c, |h, s, l| {
        if is_grey(c) {
            return (h, s, if l > 0.5 { 0.98 } else { 0.07 });
        }
        (h, s + (0.96 - s) * (0.6 + 0.4 * k), l + (0.5 - l) * (0.5 + 0.4 * k))
    })
}

/// Teal nights and apricot light.
fn sunset(c: Rgb, k: f64) -> Rgb {
    let (h, _, l) = c.to_hsl();
    if is_grey(c) || is_black(c) {
        return tint::ramp(&[0x12303d, 0x3b5f68, 0xb5ab95, 0xf7ead0], l);
    }
    let warm = !(75.0..320.0).contains(&h);
    let aim = if warm { Rgb::from_hsl(18.0 + 0.45 * (h % 320.0), 0.7, 0.34 + 0.42 * l) } else { Rgb::from_hsl(0.6 * h + 78.0, 0.5, 0.12 + 0.75 * l) };
    c.mix(aim, 0.4 + 0.55 * k)
}

fn jewel(c: Rgb, k: f64) -> Rgb {
    if is_black(c) {
        return Rgb::hex(0x2b2833);
    }
    hsl(c, |h, s, l| if !is_grey(c) { (h, s + (1.0 - s) * (0.35 + 0.4 * k), l * 1.12 + 0.02) } else { (h, s, l * 0.94) })
}

fn enamelled(c: Rgb, k: f64) -> Rgb {
    hsl(c, |h, s, l| if !is_grey(c) && l < 0.5 { (h, s + (1.0 - s) * 0.35 * k, l * (1.06 - 0.12 * k)) } else { (h, s, l) })
}

fn diluted(c: Rgb, k: f64) -> Rgb {
    if is_black(c) { Rgb::hex(0x4a4a58) } else { hsl(c, |h, s, l| (h, s * 0.95, l)).mix(Rgb::hex(0xfdf9ef), 0.3 - 0.16 * k) }
}

/// Chalk is always lighter than the board; black stays board.
fn chalky(c: Rgb, k: f64) -> Rgb {
    if is_black(c) {
        return Rgb::hex(0x39443f);
    }
    hsl(c, |h, s, l| (h, s * (0.5 + 0.15 * k), 0.5 + 0.44 * l))
}

/// Paler than the fill, or left as bare board on white.
fn chalk_line(c: Rgb, k: f64) -> Rgb {
    let c = chalky(c, k);
    if c.luminance() > 0.75 { BOARD.mix(c, 0.3) } else { c.mix(Rgb::hex(0xfbfaf2), 0.7) }
}

/// Gas colours: as bright as a tube can be in any hue.
fn tube(c: Rgb) -> Rgb {
    let (h, _, l) = c.to_hsl();
    match is_grey(c) {
        true if l > 0.5 => Rgb::hex(0xe9f7ff),
        true => Rgb::hex(0x9a7bff),
        false => Rgb::from_hsl(h, 1.0, if (180.0..300.0).contains(&h) { 0.72 } else { 0.62 }),
    }
}
