//! Colour analysis and colour vision simulation.

use crate::gfx::{to_linear, to_srgb};
use crate::quant::Histogram;
use crate::Image;
use tabard_core::Info;

/// Kinds for [`simulate`].
pub const VISIONS: &[Info] = &[
    Info::new("protan", "Red-blind (protanopia)", "Colour vision"),
    Info::new("deutan", "Green-blind (deuteranopia)", "Colour vision"),
    Info::new("tritan", "Blue-blind (tritanopia)", "Colour vision"),
    Info::new("grey", "Greyscale", "Colour vision"),
];

/// Machado, Oliveira and Fernandes (2009), severity 1.0, for linear RGB.
const PROTAN: [[f32; 3]; 3] = [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]];
const DEUTAN: [[f32; 3]; 3] = [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]];
const TRITAN: [[f32; 3]; 3] = [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]];
const GREY: [[f32; 3]; 3] = [[0.2126, 0.7152, 0.0722]; 3];

/// How the picture looks to someone with a colour vision deficiency. Unknown kinds change nothing.
pub fn simulate(img: &Image, kind: &str) -> Image {
    let m = match kind {
        "protan" => PROTAN,
        "deutan" => DEUTAN,
        "tritan" => TRITAN,
        "grey" => GREY,
        _ => return img.clone(),
    };
    let lin: Vec<f32> = (0..=255).map(to_linear).collect();
    let srgb: Vec<u8> = (0..=4095).map(|i| (to_srgb(i as f32 / 4095.0) * 255.0).round() as u8).collect();
    let mut out = img.clone();
    for p in out.rgba.chunks_exact_mut(4) {
        let c = [lin[p[0] as usize], lin[p[1] as usize], lin[p[2] as usize]];
        for (d, row) in p.iter_mut().zip(m) {
            let v: f32 = row.iter().zip(c).map(|(k, c)| k * c).sum();
            *d = srgb[(v.clamp(0.0, 1.0) * 4095.0).round() as usize];
        }
    }
    out
}

/// The picture in shades of grey of the same brightness.
pub fn to_grey(img: &Image) -> Image { simulate(img, "grey") }

/// A colour and the share of the visible area it covers, 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swatch {
    pub rgb: [u8; 3],
    pub share: f32,
}

/// Up to `n` (at most 64) main colours, commonest first. Transparent parts do not count.
pub fn dominant_colors(img: &Image, n: usize) -> Vec<Swatch> {
    let mut h = Histogram::default();
    // Sampling keeps big pictures fast; 200k pixels are plenty for statistics.
    let step = (img.rgba.len() / 4 / 200_000).max(1);
    for p in img.pixels().step_by(step).filter(|p| p[3] >= 32) {
        h.add([p[0], p[1], p[2]], p[3] as f32 / 255.0);
    }
    h.palette(n.min(64)).into_iter().map(|(rgb, share)| Swatch { rgb, share }).collect()
}
