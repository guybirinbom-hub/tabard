//! SVG to pixels and files: PNG, JPEG, WebP, GIF, ICO, ICNS, PDF, plus mockups and animation.
//!
//! Everything works in memory and compiles to `wasm32-unknown-unknown`.

pub mod animation;
mod color;
mod encode;
pub mod export;
mod gfx;
mod image;
pub mod mockup;
mod paint;
mod painter;
pub mod pdf;
mod pixel;
mod quant;
pub mod sheet;
mod svg;
mod threads;
pub mod wind;
pub mod zip;

pub use animation::{to_gif, wave, wave_frames, GifOptions, WaveOptions};
pub use color::{dominant_colors, simulate, to_grey, Swatch, VISIONS};
pub use encode::{to_icns, to_icns_with, to_ico, to_ico_with, JpegOptions, PngOptions};
pub use export::{Format, Look, Page};
pub use image::Image;
pub use mockup::{mockup, MockupOptions, MOCKUPS};
pub use pdf::{to_pdf, PageSize, PdfOptions};
pub use painter::Painter;
pub use pixel::{icon, icon_set, pixelate, placed, ICON_SIZES};
pub use svg::{rasterize, rasterize_fit, Svg};

/// Largest side accepted for any raster output.
pub const MAX_SIDE: u32 = 16384;
