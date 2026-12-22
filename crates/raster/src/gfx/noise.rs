//! Procedural noise. Deterministic on every platform.

fn mix32(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}

fn bits(x: i32, y: i32, seed: u32) -> u32 {
    mix32((x as u32).wrapping_mul(0x9e37_79b1) ^ mix32((y as u32).wrapping_add(seed.wrapping_mul(0x85eb_ca77))))
}

/// Random value 0..1 for a lattice point.
pub fn hash(x: i32, y: i32, seed: u32) -> f32 { (bits(x, y, seed) >> 8) as f32 / (1u32 << 24) as f32 }

/// Gradient noise, roughly -1..1.
pub fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy, tx, ty) = (fx as i32, fy as i32, x - fx, y - fy);
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let g = |dx: i32, dy: i32| {
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        const DIRS: [(f32, f32); 8] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (D, D), (-D, D), (D, -D), (-D, -D)];
        let d = DIRS[(bits(ix.wrapping_add(dx), iy.wrapping_add(dy), seed) >> 13) as usize & 7];
        d.0 * (tx - dx as f32) + d.1 * (ty - dy as f32)
    };
    let (u, v) = (fade(tx), fade(ty));
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * u;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * u;
    (a + (b - a) * v) * 1.5
}

/// Fractal noise, roughly -1..1.
pub fn fbm(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut total, mut f) = (0.0, 1.0, 0.0, 1.0);
    for i in 0..octaves {
        // Offsets keep the lattices of the octaves from lining up at the origin.
        let o = i as f32 * 17.31;
        sum += amp * noise(x * f + o, y * f - o, seed.wrapping_add(i));
        total += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / total
}

/// Distances to the nearest and second nearest cell point, and a random number for the cell.
pub fn cells(x: f32, y: f32, seed: u32) -> (f32, f32, f32) {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
    for cy in iy - 1..=iy + 1 {
        for cx in ix - 1..=ix + 1 {
            let px = cx as f32 + 0.1 + 0.8 * hash(cx, cy, seed);
            let py = cy as f32 + 0.1 + 0.8 * hash(cx, cy, seed ^ 0x5bd1);
            let d = (px - x).hypot(py - y);
            if d < a {
                (b, a, id) = (a, d, hash(cx, cy, seed ^ 0x77));
            } else if d < b {
                b = d;
            }
        }
    }
    (a, b, id)
}
