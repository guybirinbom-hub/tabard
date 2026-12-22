//! Built-in palettes.

use crate::color::{Palette, Rgb, Tincture};

/// Name and main colours: or, argent, gules, azure, vert, purpure, sable, orange, bleu celeste.
/// The remaining tinctures are mixed from these, see [`complete`].
type Row = (&'static str, [u32; 9]);

const ROWS: &[Row] = &[
    // Historical pigments and techniques
    ("Medieval pigments", [0xdcb24c, 0xece2c8, 0xa5341f, 0x2d5679, 0x3d6b4a, 0x67365a, 0x29221f, 0xc0692b, 0x86a9b5]),
    ("Illuminated manuscript", [0xd9aa3c, 0xf1e6c8, 0xae301d, 0x27357f, 0x276550, 0x76305f, 0x2b1d16, 0xcf742a, 0x8fb4c9]),
    ("Limoges enamel", [0xdfb040, 0xf0eee4, 0xa51d28, 0x1c4a96, 0x1b6f51, 0x5f2a70, 0x181a24, 0xce6420, 0x69a6d2]),
    ("Stained glass", [0xe6aa24, 0xe8ede0, 0xa01024, 0x143688, 0x106644, 0x581f76, 0x15121a, 0xd5621c, 0x5f9fce]),
    ("Byzantine court", [0xd9a62e, 0xf2e7cf, 0x9c1f25, 0x1f3c7a, 0x2a6251, 0x5e1f52, 0x1f1518, 0xc4602a, 0x82a9bd]),
    ("Royal velvet", [0xd9ab3f, 0xf0e6d4, 0x7d1230, 0x1f2f6b, 0x1e4f42, 0x4b1f5c, 0x17131c, 0xb9582a, 0x7f9cc4]),
    ("Faded antique", [0xcbaa66, 0xe8dfc9, 0x8c473c, 0x4a6079, 0x51654b, 0x694e62, 0x39322f, 0xb0744a, 0x9bb0b8]),
    ("Victorian print", [0xd0a03a, 0xefe4c9, 0x8e2420, 0x26456b, 0x365c3e, 0x5e2f4f, 0x211a18, 0xb95f28, 0x86a3b0]),
    ("Sepia", [0xd2ab6f, 0xf2e6cd, 0x87452c, 0x4c3a31, 0x755831, 0x61302a, 0x20150f, 0xa8683a, 0xb09c84]),
    // National heraldic manners
    ("Armorial wiki", [0xe9bb3f, 0xf5f3ec, 0xb6232b, 0x2b4f9e, 0x2e7846, 0x6d3a7c, 0x1f1c1d, 0xd4722a, 0x7fb2dc]),
    ("British heralds", [0xdcae33, 0xf3f0e6, 0xb01c2e, 0x1d4289, 0x2a6b3c, 0x64306b, 0x1c1a1b, 0xd06a20, 0x78aad4]),
    ("German blazonry", [0xe9b92f, 0xf4f2ea, 0xb3271e, 0x2a5790, 0x36713a, 0x6c3a70, 0x201e1e, 0xcf6c1f, 0x7ba9cf]),
    ("French armorial", [0xd8b04a, 0xf0ece0, 0x9c1f2e, 0x2b3f8c, 0x2f6a4a, 0x6d2f63, 0x1d1b20, 0xc4642c, 0x86a8d0]),
    ("Swiss cantons", [0xf0b626, 0xfbf8f0, 0xc4241f, 0x2a5da3, 0x2d7a3e, 0x6b3c80, 0x191819, 0xdc7420, 0x7db4e0]),
    ("Italian stemmi", [0xddb045, 0xf6f0e0, 0xaa2a24, 0x2f5f9b, 0x2c6f49, 0x71376a, 0x221d1c, 0xcb6a2c, 0x8dbada]),
    // Flags
    ("Modern flags", [0xffcd00, 0xffffff, 0xd21034, 0x0b4ea2, 0x00803b, 0x6b2c91, 0x111111, 0xf77f00, 0x5bb5e8]),
    ("Nordic flags", [0xf2c12e, 0xf6f6f2, 0xb8232f, 0x1f4e8c, 0x2a6a57, 0x5d3a72, 0x17181c, 0xd96c2b, 0x79aed2]),
    ("Pan-African", [0xf0b323, 0xf4efe2, 0xb3202a, 0x234b7a, 0x1b7441, 0x642f62, 0x141414, 0xd8691f, 0x6fa8c8]),
    ("Pan-Slavic", [0xe8b63a, 0xf7f5f0, 0xc01f2f, 0x1c4c9c, 0x2a6d45, 0x65356f, 0x18171a, 0xd56a28, 0x74a7da]),
    ("Pan-Arab", [0xdcae3e, 0xf5f1e6, 0xa61e2a, 0x2a4f7c, 0x1b6a43, 0x5f2f5c, 0x151414, 0xc8622a, 0x82abc4]),
    // Print and design movements
    ("Art nouveau", [0xd3a94f, 0xf1e8cf, 0x973a2d, 0x2c5b6a, 0x4d6739, 0x6b4062, 0x2a2a24, 0xc0693a, 0x8fb5b0]),
    ("Arts and crafts", [0xcfa548, 0xefe6cf, 0x933a2c, 0x2c4f63, 0x4a633a, 0x5f3850, 0x24221d, 0xb7632f, 0x8aa7ad]),
    ("Bauhaus", [0xe8b021, 0xf2ead8, 0xbc3822, 0x1f4e87, 0x376a4b, 0x5e3d66, 0x1b1a19, 0xdc7022, 0x7fa9bf]),
    ("Wartime poster", [0xdba738, 0xebdfc0, 0xac3623, 0x2d4a5f, 0x4a5c37, 0x5f3a4a, 0x23201e, 0xc96a2a, 0x8aa5a5]),
    ("Japanese dyes", [0xdca63e, 0xf5f0e1, 0xb0332a, 0x233f66, 0x3d684d, 0x5b3a66, 0x1f1c1c, 0xcf6a35, 0x8cb0b8]),
    // Landscapes and seasons
    ("Earthy", [0xcb9d49, 0xeadfc8, 0x8a3b28, 0x3c5662, 0x4f5d34, 0x5c3a48, 0x2b2420, 0xb0622f, 0x92a8a4]),
    ("Winter", [0xd8bf78, 0xf4f7f9, 0x8c2a3c, 0x2a4d78, 0x2d625f, 0x544577, 0x1e2733, 0xb96f4a, 0x9cc0d8]),
    ("Autumn", [0xdd9f33, 0xf1e4c8, 0x9e2f1c, 0x3a5064, 0x576128, 0x6a2c40, 0x2a1c16, 0xc8621f, 0x97adad]),
    ("Desert", [0xe0ae5c, 0xf3e6cf, 0xa84529, 0x386a7b, 0x616a3d, 0x784558, 0x35261f, 0xcc7038, 0x93b7b7]),
    ("Ocean", [0xe2c27a, 0xeef5f3, 0xb84a3a, 0x145074, 0x1c706a, 0x3f4583, 0x0f2230, 0xd47a48, 0x7cbfd0]),
    ("Forest", [0xcfa544, 0xebe6d2, 0x8a2e22, 0x34576a, 0x24503a, 0x523050, 0x18211b, 0xb05f2a, 0x8fb0a8]),
    // Moods
    ("Pastel", [0xf3dc9a, 0xfcf8f0, 0xc56c76, 0x6c8dbf, 0x68997a, 0x9276b2, 0x57505f, 0xe39c72, 0xa9cbe2]),
    ("Candy", [0xfad05c, 0xfff6f8, 0xd8406a, 0x3a79c4, 0x2d8b63, 0x9552b8, 0x3a2340, 0xf28a4a, 0x8ccdf0]),
    ("Neon cyber", [0xffd84a, 0xe8fbff, 0xe8265f, 0x2456d6, 0x0d8f74, 0x8a35e0, 0x0c0f1d, 0xff7a2f, 0x3fd0f0]),
    ("Synthwave", [0xffb84d, 0xfbe8ff, 0xd22c63, 0x3438b8, 0x137d7c, 0x7f2ad0, 0x160b2e, 0xff7043, 0x5cc8e8]),
    ("Vaporwave", [0xffd9a6, 0xfff2fa, 0xd9468a, 0x3c66cc, 0x238f86, 0x8c50d0, 0x2a1a4a, 0xff9a76, 0x8fe0ec]),
    // For particular needs
    ("Monochrome", [0xcfcfcf, 0xf6f6f6, 0x595959, 0x383838, 0x6b6b6b, 0x484848, 0x141414, 0x8c8c8c, 0xb0b0b0]),
    ("High contrast", [0xffd400, 0xffffff, 0xb00018, 0x00308f, 0x005c2e, 0x5c007a, 0x000000, 0xe86000, 0x5cc0ff]),
    ("Colour-blind safe", [0xf0dc48, 0xf9f7f2, 0xc25200, 0x0a5f96, 0x007f5e, 0x8f4672, 0x111111, 0xe69f00, 0x56b4e9]),
];

/// Ready-made palettes; the first is the default.
pub fn all() -> Vec<Palette> {
    let classic = Palette { name: "Classic".into(), ..Default::default() };
    std::iter::once(classic).chain(ROWS.iter().map(complete)).collect()
}

/// Mixes the uncommon tinctures from the main ones, so that every palette stays of a piece.
fn complete((name, main): &Row) -> Palette {
    use Tincture::*;
    let [or, argent, gules, azure, vert, purpure, sable, orange, celeste] = main.map(Rgb::hex);
    let mixed = [
        (Or, or),
        (Argent, argent),
        (Gules, gules),
        (Azure, azure),
        (Vert, vert),
        (Purpure, purpure),
        (Sable, sable),
        (Orange, orange),
        (Celeste, celeste),
        (Tenne, orange.mix(sable, 0.24)),
        (Sanguine, gules.mix(sable, 0.34)),
        (Murrey, gules.mix(purpure, 0.55).mix(sable, 0.12)),
        (Cendree, argent.mix(sable, 0.48)),
        (Brunatre, orange.mix(sable, 0.6)),
        (Carnation, argent.mix(orange, 0.36)),
        (Rose, gules.mix(argent, 0.46)),
        (Copper, orange.mix(or, 0.2).mix(sable, 0.16)),
        (Buff, or.mix(argent, 0.42).mix(sable, 0.07)),
        (Teal, azure.mix(vert, 0.52)),
        (Navy, azure.mix(sable, 0.6)),
    ];
    let mut p = Palette { name: (*name).into(), ..Default::default() };
    for (t, c) in mixed {
        p.set(t, c);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use Tincture::*;

    const COLOURS: [Tincture; 5] = [Gules, Azure, Vert, Purpure, Sable];

    #[test]
    fn metals_stand_out_from_colours() {
        for p in all() {
            for metal in [Or, Argent] {
                for colour in COLOURS {
                    let c = p.get(metal).contrast(p.get(colour));
                    let least = if p.name == "Pastel" { 2.2 } else { 2.7 };
                    assert!(c >= least, "{}: {metal:?} on {colour:?} has contrast {c:.2}", p.name);
                }
            }
            assert!(p.get(Argent).luminance() > p.get(Or).luminance(), "{}", p.name);
        }
    }

    #[test]
    fn tinctures_can_be_told_apart() {
        let apart = |a: Rgb, b: Rgb| {
            let d = |x: u8, y: u8| (x as f64 - y as f64).powi(2);
            (d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)).sqrt()
        };
        for p in all() {
            for (i, a) in COLOURS.iter().enumerate() {
                for b in &COLOURS[i + 1..] {
                    let d = apart(p.get(*a), p.get(*b));
                    assert!(d > 24.0, "{}: {a:?} and {b:?} are {d:.0} apart", p.name);
                }
            }
        }
    }

    #[test]
    fn complete_and_uniquely_named() {
        let v = all();
        assert!(v.len() >= 35 && v[0].name == "Classic");
        let names: std::collections::HashSet<_> = v.iter().map(|p| p.name.clone()).collect();
        assert_eq!(names.len(), v.len());
        assert!(v[1..].iter().all(|p| p.colors.len() == Tincture::ALL.len()));
    }
}
