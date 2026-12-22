//! Lighting: one warm key light from the upper left in a soft studio.

use serde::{Deserialize, Serialize};
use super::{hex, mix, smooth, V3};

/// Surface description for [`lit`].
#[derive(Clone, Copy, Debug)]
pub struct Mat {
    pub albedo: V3,
    /// 0 = mirror, 1 = chalk.
    pub rough: f32,
    /// Strength of the reflective coat: 0 = matt cloth, 1 = lacquer.
    pub gloss: f32,
}

impl Mat {
    pub fn matt(albedo: V3) -> Mat { Mat { albedo, rough: 1.0, gloss: 0.0 } }
    pub fn new(albedo: V3, rough: f32, gloss: f32) -> Mat { Mat { albedo, rough, gloss } }
}

/// Direction towards the key light. y points down, z towards the viewer.
pub fn key() -> V3 { V3(-0.46, -0.62, 0.64) }

/// Diffuse light on a surface, 1.0 when it faces the viewer.
pub fn diffuse(n: V3) -> f32 {
    let l = key();
    let k = (n.dot(l) * 0.85 + 0.15).max(0.0) / (l.2 * 0.85 + 0.15);
    // Light bounced from above and from the surroundings.
    let sky = 0.5 - 0.5 * n.1;
    0.62 * k + 0.24 * (0.5 + sky) + 0.14 * n.2.max(0.0)
}

/// Light arriving from direction `r`: big soft window upper left, strip light right, dark floor.
pub fn studio(r: V3, rough: f32) -> V3 {
    let s = 0.06 + rough * 0.55;
    let up = -r.1;
    let mut c = hex(0x3a332c).lerp(hex(0xd9d6cf), smooth(-0.55 - s, 0.75 + s, up));
    // Dark band at the horizon gives metal its contrast.
    c = c * (1.0 - 0.60 * (1.0 - smooth(0.0, 0.26 + s, (up + 0.42).abs())));
    let window = r.dot(V3(-0.50, -0.62, 0.60));
    c = c + hex(0xfff3df) * (2.4 * smooth(0.90 - s, 0.955 + s * 0.3, window) / (1.0 + 2.2 * rough));
    let strip = smooth(0.62 - s, 0.72 + s, r.0) * smooth(0.95 + s, 0.80 - s, r.0);
    c + hex(0xdfe8ff) * (0.55 * strip * smooth(-0.9, 0.2, up) / (1.0 + 2.0 * rough))
}

/// Normal as seen from a point of the picture: eye and lamps are near, so even a flat sheet of
/// metal shows a sweep of light. `x`, `y` are fractions of the picture.
pub fn seen_from(n: V3, x: f32, y: f32) -> V3 {
    (n + V3((x - 0.5) * 0.42, (y - 0.5) * 0.42, 0.0)).norm()
}

pub fn reflect(n: V3) -> V3 { V3(2.0 * n.2 * n.0, 2.0 * n.2 * n.1, 2.0 * n.2 * n.2 - 1.0) }

/// Dielectric surface seen straight on.
pub fn lit(m: Mat, n: V3) -> V3 {
    let base = m.albedo * diffuse(n);
    if m.gloss <= 0.0 {
        return base;
    }
    let fresnel = 0.045 + 0.955 * (1.0 - n.2.clamp(0.0, 1.0)).powi(5);
    let env = studio(reflect(n), m.rough);
    // Reflections of a flat, viewer-facing surface would only wash out the picture.
    base + env * (m.gloss * (fresnel + 0.10 * smooth(0.02, 0.35, 1.0 - n.2)))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Metal {
    #[default]
    Gold,
    Silver,
    Bronze,
    Copper,
}

impl Metal {
    pub const ALL: [(Metal, &str); 4] = [(Metal::Gold, "Gold"), (Metal::Silver, "Silver"), (Metal::Bronze, "Bronze"), (Metal::Copper, "Copper")];

    /// Reflectance head on.
    pub fn tint(self) -> V3 {
        match self {
            Metal::Gold => V3(1.06, 0.68, 0.22),
            Metal::Silver => V3(0.93, 0.91, 0.87),
            Metal::Bronze => V3(0.68, 0.40, 0.18),
            Metal::Copper => V3(0.95, 0.48, 0.30),
        }
    }

    /// Typical colour, for a swatch.
    pub fn color(self) -> [u8; 3] {
        let t = self.tint();
        [t.0, t.1, t.2].map(|c| (super::to_srgb((c * 0.62).min(1.0)) * 255.0).round() as u8)
    }

    /// Colour deep in the creases.
    pub fn patina(self) -> V3 {
        match self {
            Metal::Gold => hex(0x3d2408),
            Metal::Silver => hex(0x23211f),
            Metal::Bronze => hex(0x1f1509),
            Metal::Copper => hex(0x2b120a),
        }
    }

    pub fn shade(self, n: V3, rough: f32) -> V3 {
        let r = reflect(n);
        let f = (1.0 - n.2.clamp(0.0, 1.0)).powi(5);
        let tint = self.tint().lerp(V3(1.0, 1.0, 1.0), f * 0.6);
        // A rough metal also behaves a little like paint of its own colour.
        let env = studio(r, rough);
        let flat = V3(1.0, 1.0, 1.0) * (diffuse(n) * 0.62);
        tint * env.lerp(flat, mix(0.12, 0.6, rough))
    }
}
