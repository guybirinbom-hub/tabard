//! Tabard's engine: a document model for flags, arms, seals and badges, and a renderer that turns
//! a document into self-contained SVG. No I/O and no platform dependencies.

pub mod arrange;
pub mod blazon;
pub mod charges;
pub mod color;
pub mod divisions;
pub mod draw;
pub mod externals;
pub mod fit;
pub mod geom;
pub mod import;
pub mod lines;
pub mod lint;
pub mod model;
pub mod motion;
pub mod ordinaries;
pub mod palettes;
pub mod patterns;
pub mod random;
pub mod render;
pub mod scene;
pub mod shapes;
pub mod style;
pub mod suggest;
pub mod svg;
pub mod templates;
pub mod text;
pub mod trace;
pub mod util;

pub use color::{Ink, Palette, Rgb, Tincture};
pub use geom::Geom;
pub use kurbo;
pub use model::*;
pub use render::{layout, render, Lift, RenderOptions, RenderOutput, Side};
pub use util::{Info, Rng};
