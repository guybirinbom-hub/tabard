//! A small builder for SVG filter graphs.
//!
//! Lengths are given in thousandths of the field's unit and scaled by `u`, so an effect looks the
//! same on a big field, on a small nested quarter and at every output resolution. Everything runs
//! in sRGB, which is also what makes browsers and resvg agree.

use crate::color::Rgb;
use crate::svg::num;
use kurbo::Rect;
use std::fmt;

/// An input of a filter primitive.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum In {
    Source,
    Alpha,
    Step(u32),
}

impl fmt::Display for In {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            In::Source => f.write_str("SourceGraphic"),
            In::Alpha => f.write_str("SourceAlpha"),
            In::Step(i) => write!(f, "s{i}"),
        }
    }
}

/// Direction the light comes from: upper left, the convention of heraldic art.
const AZIMUTH: f64 = 235.0;

pub struct Fx {
    body: String,
    steps: u32,
    seed: u32,
    u: f64,
}

impl Fx {
    /// `u` is the size of one thousandth of the field in user units.
    pub fn new(u: f64, seed: u32) -> Fx {
        Fx { body: String::new(), steps: 0, seed: seed % 997, u }
    }

    /// The `<filter>` element. The last step added is its result.
    pub fn finish(self, id: &str, area: Rect) -> String {
        format!(
            "<filter id=\"{id}\" filterUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" \
             color-interpolation-filters=\"sRGB\">{}</filter>",
            num(area.x0), num(area.y0), num(area.width()), num(area.height()), self.body
        )
    }

    fn step(&mut self, tag: &str, attrs: String, inner: &str) -> In {
        self.steps += 1;
        let r = In::Step(self.steps);
        self.body.push_str(&format!("<{tag} {attrs} result=\"{r}\""));
        if inner.is_empty() {
            self.body.push_str("/>");
        } else {
            self.body.push_str(&format!(">{inner}</{tag}>"));
        }
        r
    }

    pub fn blur(&mut self, a: In, by: f64) -> In {
        self.blur_xy(a, by, by)
    }

    pub fn blur_xy(&mut self, a: In, x: f64, y: f64) -> In {
        let (x, y) = (num(x * self.u), num(y * self.u));
        self.step("feGaussianBlur", format!("in=\"{a}\" stdDeviation=\"{x} {y}\""), "")
    }

    pub fn offset(&mut self, a: In, dx: f64, dy: f64) -> In {
        let (dx, dy) = (num(dx * self.u), num(dy * self.u));
        self.step("feOffset", format!("in=\"{a}\" dx=\"{dx}\" dy=\"{dy}\""), "")
    }

    pub fn grow(&mut self, a: In, by: f64) -> In {
        self.step("feMorphology", format!("in=\"{a}\" operator=\"dilate\" radius=\"{}\"", num(by * self.u)), "")
    }

    pub fn shrink(&mut self, a: In, by: f64) -> In {
        self.step("feMorphology", format!("in=\"{a}\" operator=\"erode\" radius=\"{}\"", num(by * self.u)), "")
    }

    /// `op`: `in`, `out`, `atop`, `over`, `xor`.
    pub fn comp(&mut self, op: &str, a: In, b: In) -> In {
        self.step("feComposite", format!("in=\"{a}\" in2=\"{b}\" operator=\"{op}\""), "")
    }

    /// `k1·a·b + k2·a + k3·b + k4` on premultiplied colour.
    pub fn arith(&mut self, a: In, b: In, k: [f64; 4]) -> In {
        let k = k.map(num);
        self.step(
            "feComposite",
            format!(
                "in=\"{a}\" in2=\"{b}\" operator=\"arithmetic\" k1=\"{}\" k2=\"{}\" k3=\"{}\" k4=\"{}\"",
                k[0], k[1], k[2], k[3]
            ),
            "",
        )
    }

    pub fn blend(&mut self, mode: &str, top: In, below: In) -> In {
        self.step("feBlend", format!("in=\"{top}\" in2=\"{below}\" mode=\"{mode}\""), "")
    }

    /// Bottom to top.
    pub fn merge(&mut self, layers: &[In]) -> In {
        let nodes: String = layers.iter().map(|l| format!("<feMergeNode in=\"{l}\"/>")).collect();
        self.step("feMerge", String::new(), &nodes)
    }

    /// Smooth noise; `fx`, `fy` are cycles per thousandth of the field.
    pub fn noise(&mut self, fx: f64, fy: f64, octaves: u32) -> In {
        self.turbulence("fractalNoise", fx, fy, octaves)
    }

    /// Veined, creased noise.
    pub fn veins(&mut self, fx: f64, fy: f64, octaves: u32) -> In {
        self.turbulence("turbulence", fx, fy, octaves)
    }

    fn turbulence(&mut self, kind: &str, fx: f64, fy: f64, octaves: u32) -> In {
        self.seed += 1;
        // Frequencies are small numbers: `num` would round them away.
        let f = |v: f64| format!("{:.6}", v / self.u.max(1e-6));
        let attrs = format!(
            "type=\"{kind}\" baseFrequency=\"{} {}\" numOctaves=\"{octaves}\" seed=\"{}\"",
            f(fx), f(fy), self.seed
        );
        self.step("feTurbulence", attrs, "")
    }

    /// Rows are red, green, blue, alpha; columns red, green, blue, alpha, constant.
    pub fn matrix(&mut self, a: In, m: [[f64; 5]; 4]) -> In {
        let v: Vec<String> = m.iter().flatten().map(|v| num(*v)).collect();
        self.step("feColorMatrix", format!("in=\"{a}\" type=\"matrix\" values=\"{}\"", v.join(" ")), "")
    }

    /// Plain colour whose opacity is a weighted sum of the input's channels.
    pub fn stain(&mut self, a: In, c: Rgb, alpha: [f64; 5]) -> In {
        let k = |v: u8| [0.0, 0.0, 0.0, 0.0, v as f64 / 255.0];
        self.matrix(a, [k(c.0), k(c.1), k(c.2), alpha])
    }

    /// Steepens the alpha edge, which turns soft shapes back into crisp ones.
    pub fn harden(&mut self, a: In, slope: f64, intercept: f64) -> In {
        let f = format!("<feFuncA type=\"linear\" slope=\"{}\" intercept=\"{}\"/>", num(slope), num(intercept));
        self.step("feComponentTransfer", format!("in=\"{a}\""), &f)
    }

    /// Same tone curve for red, green and blue, as evenly spaced table values.
    pub fn curve(&mut self, a: In, kind: &str, values: &[f64]) -> In {
        let v = values.iter().map(|v| num(*v)).collect::<Vec<_>>().join(" ");
        let f: String =
            ["R", "G", "B"].iter().map(|c| format!("<feFunc{c} type=\"{kind}\" tableValues=\"{v}\"/>")).collect();
        self.step("feComponentTransfer", format!("in=\"{a}\""), &f)
    }

    /// Pushes pixels of `a` around by the red and green channels of `map`.
    pub fn displace(&mut self, a: In, map: In, by: f64) -> In {
        // Noise has uneven opacity; made opaque it pushes equally far in all directions.
        let mut keep = [[0.0; 5]; 4];
        (keep[0][0], keep[1][1], keep[2][2], keep[3][4]) = (1.0, 1.0, 1.0, 1.0);
        let map = self.matrix(map, keep);
        let by = 0.7 * by;
        let attrs = format!(
            "in=\"{a}\" in2=\"{map}\" scale=\"{}\" xChannelSelector=\"R\" yChannelSelector=\"G\"",
            num(by * self.u)
        );
        self.step("feDisplacementMap", attrs, "")
    }

    /// Noise without holes: its uneven opacity made solid.
    pub fn solid(&mut self, a: In) -> In {
        let r = [1.0, 0.0, 0.0, 0.0, 0.0];
        self.matrix(a, [r, r, r, [0.0, 0.0, 0.0, 0.0, 1.0]])
    }

    /// Grey picture of where each colour lies between `lo` (black) and `hi` (white) in brightness.
    pub fn between(&mut self, a: In, lo: Rgb, hi: Rgb) -> In {
        const W: [f64; 3] = [0.3, 0.59, 0.11];
        let lum = |c: Rgb| (W[0] * c.0 as f64 + W[1] * c.1 as f64 + W[2] * c.2 as f64) / 255.0;
        let k = 1.0 / (lum(hi) - lum(lo));
        let r = [W[0] * k, W[1] * k, W[2] * k, 0.0, -lum(lo) * k];
        self.matrix(a, [r, r, r, [0.0, 0.0, 0.0, 1.0, 0.0]])
    }

    /// Greys below one half become `lo`, the others `hi`, with a transition of 1 / `slope`.
    pub fn two_tone(&mut self, grey: In, lo: Rgb, hi: Rgb, slope: f64) -> In {
        let r = [slope, 0.0, 0.0, 0.0, 0.5 - 0.5 * slope];
        let hard = self.matrix(grey, [r, r, r, [0.0, 0.0, 0.0, 1.0, 0.0]]);
        let to = |a: u8, b: u8| [(b as f64 - a as f64) / 255.0, 0.0, 0.0, 0.0, a as f64 / 255.0];
        self.matrix(hard, [to(lo.0, hi.0), to(lo.1, hi.1), to(lo.2, hi.2), [0.0, 0.0, 0.0, 1.0, 0.0]])
    }

    /// User units per thousandth of the field.
    pub fn unit(&self) -> f64 {
        self.u
    }

    /// Small opaque squares of side `dot` in the middle of cells of side `cell`, all over.
    pub fn lattice(&mut self, cell: f64, dot: f64) -> In {
        let (cell, dot) = (cell * self.u, dot * self.u);
        let at = (cell - dot) / 2.0;
        // `num` rounds to what is enough for shapes, but errors add up over many cells.
        let f = |v: f64| format!("{v:.5}");
        let spot = self.step(
            "feFlood",
            format!("x=\"{0}\" y=\"{0}\" width=\"{1}\" height=\"{1}\" flood-color=\"#000\"", f(at), f(dot)),
            "",
        );
        // Not feOffset: the older resvg inside svg2pdf ignores the region of that one.
        let one = self.step("feMerge", format!("x=\"0\" y=\"0\" width=\"{0}\" height=\"{0}\"", f(cell)), &format!("<feMergeNode in=\"{spot}\"/>"));
        self.step("feTile", format!("in=\"{one}\""), "")
    }

    fn light(elevation: f64) -> String {
        format!("<feDistantLight azimuth=\"{AZIMUTH}\" elevation=\"{}\"/>", num(elevation))
    }

    /// Lit surface with `height`'s alpha as height map. Flat areas come out as `sin(elevation)`.
    pub fn diffuse(&mut self, height: In, depth: f64, elevation: f64, c: Rgb) -> In {
        let attrs = format!(
            "in=\"{height}\" surfaceScale=\"{}\" diffuseConstant=\"1\" lighting-color=\"{}\"",
            num(depth * self.u), c.css()
        );
        self.step("feDiffuseLighting", attrs, &Fx::light(elevation))
    }

    /// Adds highlights of a shiny surface to `src`. Flat areas are left alone.
    pub fn shine(&mut self, src: In, height: In, depth: f64, exponent: f64, by: f64, c: Rgb) -> In {
        const EL: f64 = 48.0;
        let attrs = format!(
            "in=\"{height}\" surfaceScale=\"{}\" specularConstant=\"1\" specularExponent=\"{}\" lighting-color=\"{}\"",
            num(depth * self.u), num(exponent), c.css()
        );
        let light = self.step("feSpecularLighting", attrs, &Fx::light(EL));
        // What a flat surface reflects: the half vector leans half as far as the light.
        let flat = ((90.0 - EL) / 2.0).to_radians().cos().powf(exponent);
        self.arith(src, light, [0.0, 1.0, by, -by * flat])
    }

    // Recipes shared by many styles.

    /// Height map from the art: its silhouette, with dark ink lines cut `carve` (0..1) deep.
    pub fn height(&mut self, carve: f64, soft: f64) -> In {
        let c = carve;
        let k = |v: f64| v * c;
        let cut = self.stain(In::Source, Rgb::BLACK, [k(0.35), k(0.5), k(0.15), 1.0 - c, 0.0]);
        self.blur(cut, soft)
    }

    /// Shades `src` by the slope of `height`. Flat areas keep their exact colour, so nothing gets
    /// washed out or muddy; `strength` 1 is the full effect.
    pub fn relief(&mut self, src: In, height: In, depth: f64, strength: f64) -> In {
        const EL: f64 = 50.0;
        let lit = self.diffuse(height, depth, EL, Rgb::hex(0xffffff));
        let flat = EL.to_radians().sin();
        self.arith(src, lit, [strength / flat, 1.0 - strength, 0.0, 0.0])
    }

    /// A shadow of `a`'s shape: spread, softness, offset.
    pub fn shadow(&mut self, a: In, soft: f64, dx: f64, dy: f64, c: Rgb, opacity: f64) -> In {
        let b = self.blur(a, soft);
        let o = self.offset(b, dx, dy);
        self.stain(o, c, [0.0, 0.0, 0.0, opacity, 0.0])
    }

    /// Darker and lighter specks in equal parts, so the average colour does not change.
    pub fn specks(&mut self, noise: In, dark: Rgb, light: Rgb, strength: f64) -> In {
        let s = strength * 2.0;
        let d = self.stain(noise, dark, [s, 0.0, 0.0, 0.0, -s * 0.5]);
        let l = self.stain(noise, light, [-s, 0.0, 0.0, 0.0, s * 0.5]);
        self.merge(&[d, l])
    }
}
