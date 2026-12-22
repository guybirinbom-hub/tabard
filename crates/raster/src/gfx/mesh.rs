//! Textured quad meshes with depth buffer and anti-aliasing. Cloth, poles, mugs and rings.

use super::{Buf, Px, V3};

/// Samples per pixel along each axis.
const SS: usize = 3;
const BAND: usize = 48;

#[derive(Clone, Copy, Debug, Default)]
struct Vert {
    /// Pixels; z grows towards the viewer.
    pos: V3,
    n: V3,
    uv: (f32, f32),
}

/// A bent sheet of (nu × nv) quads.
#[derive(Clone, Debug)]
pub struct Grid {
    nu: usize,
    nv: usize,
    verts: Vec<Vert>,
}

/// What a shader gets to know about one sample.
#[derive(Clone, Copy, Debug)]
pub struct Frag {
    pub u: f32,
    pub v: f32,
    /// Unit normal, turned towards the viewer.
    pub n: V3,
    pub pos: V3,
    /// False when the back of the sheet is seen.
    pub front: bool,
}

impl Grid {
    /// Builds a sheet from a surface function over (u, v) in 0..1, in pixels with y down.
    pub fn new(nu: usize, nv: usize, f: impl Fn(f32, f32) -> V3) -> Grid {
        let (nu, nv) = (nu.clamp(1, 2000), nv.clamp(1, 2000));
        let mut verts = Vec::with_capacity((nu + 1) * (nv + 1));
        for j in 0..=nv {
            for i in 0..=nu {
                let uv = (i as f32 / nu as f32, j as f32 / nv as f32);
                verts.push(Vert { pos: f(uv.0, uv.1), n: V3(0.0, 0.0, 1.0), uv });
            }
        }
        let mut g = Grid { nu, nv, verts };
        g.compute_normals(&f);
        g
    }

    fn compute_normals(&mut self, f: &impl Fn(f32, f32) -> V3) {
        let (eu, ev) = (0.25 / self.nu as f32, 0.25 / self.nv as f32);
        for v in &mut self.verts {
            let (u, w) = v.uv;
            let du = f(u + eu, w) - f(u - eu, w);
            let dv = f(u, w + ev) - f(u, w - ev);
            let n = du.cross(dv);
            v.n = if n.len() > 1e-9 { n.norm() } else { V3(0.0, 0.0, 1.0) };
        }
    }

    /// Moves the vertices (camera projection) while keeping the normals.
    pub fn project(mut self, f: impl Fn(V3) -> V3) -> Grid {
        self.verts.iter_mut().for_each(|v| v.pos = f(v.pos));
        self
    }

    /// Turns the normals into camera space.
    pub fn turn(mut self, f: impl Fn(V3) -> V3) -> Grid {
        self.verts.iter_mut().for_each(|v| v.n = f(v.n).norm());
        self
    }
}

/// Renders sheets into a transparent w × h picture. `shade` gets the index of the sheet; samples it
/// returns with alpha under a half do not hide what lies behind them.
pub fn draw(w: usize, h: usize, sheets: &[Grid], shade: impl Fn(usize, &Frag) -> Px) -> Buf {
    let mut out = Buf::new(w, h);
    let (sw, scale) = (w * SS, SS as f32);
    let mut color = vec![Px::default(); sw * BAND * SS];
    let mut depth = vec![f32::NEG_INFINITY; color.len()];
    for top in (0..h).step_by(BAND) {
        let rows = BAND.min(h - top);
        color.fill(Px::default());
        depth.fill(f32::NEG_INFINITY);
        let (y0, y1) = ((top * SS) as i64, ((top + rows) * SS) as i64);
        for (id, g) in sheets.iter().enumerate() {
            for j in 0..g.nv {
                for i in 0..g.nu {
                    let k = j * (g.nu + 1) + i;
                    let q = [&g.verts[k], &g.verts[k + 1], &g.verts[k + g.nu + 2], &g.verts[k + g.nu + 1]];
                    let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.pos.1), b.max(v.pos.1)));
                    if (hi * scale) < y0 as f32 || (lo * scale) > y1 as f32 {
                        continue;
                    }
                    for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                        triangle(t, scale, (sw as i64, y0, y1), |i, z, f| {
                            if z > depth[i] {
                                let p = shade(id, f);
                                if p.a() >= 0.5 {
                                    depth[i] = z;
                                    color[i] = p.over(color[i]);
                                } else if p.a() > 0.0 {
                                    color[i] = p.over(color[i]);
                                }
                            }
                        });
                    }
                }
            }
        }
        let k = 1.0 / (SS * SS) as f32;
        for y in 0..rows * SS {
            for x in 0..sw {
                let d = &mut out.px[(top + y / SS) * w + x / SS];
                *d = *d + color[y * sw + x] * k;
            }
        }
    }
    out
}

/// Visits the samples covered by a triangle, clipped to rows y0..y1 of a buffer starting at y0.
fn triangle(t: [&Vert; 3], scale: f32, (w, y0, y1): (i64, i64, i64), mut put: impl FnMut(usize, f32, &Frag)) {
    let p = t.map(|v| (v.pos.0 * scale, v.pos.1 * scale));
    if p.iter().any(|q| !(q.0.abs() < 1e6 && q.1.abs() < 1e6)) {
        return;
    }
    let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
    if area.abs() < 1e-6 {
        return;
    }
    let bounds = |a: f32, b: f32, c: f32| (a.min(b).min(c).floor() as i64, a.max(b).max(c).ceil() as i64);
    let (xa, xb) = bounds(p[0].0, p[1].0, p[2].0);
    let (ya, yb) = bounds(p[0].1, p[1].1, p[2].1);
    let inv = 1.0 / area;
    for y in ya.max(y0)..yb.min(y1) {
        for x in xa.max(0)..xb.min(w) {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let e = |a: (f32, f32), b: (f32, f32)| ((b.0 - a.0) * (fy - a.1) - (b.1 - a.1) * (fx - a.0)) * inv;
            let k = [e(p[1], p[2]), e(p[2], p[0]), e(p[0], p[1])];
            // A hair of overlap closes the seams between neighbours.
            if k.iter().any(|v| *v < -1e-4) {
                continue;
            }
            let mut n = t[0].n * k[0] + t[1].n * k[1] + t[2].n * k[2];
            let front = n.2 >= 0.0;
            if !front {
                n = -n;
            }
            let pos = t[0].pos * k[0] + t[1].pos * k[1] + t[2].pos * k[2];
            let f = Frag {
                u: t[0].uv.0 * k[0] + t[1].uv.0 * k[1] + t[2].uv.0 * k[2],
                v: t[0].uv.1 * k[0] + t[1].uv.1 * k[1] + t[2].uv.1 * k[2],
                n: n.norm(),
                pos,
                front,
            };
            put(((y - y0) * w + x) as usize, pos.2, &f);
        }
    }
}
