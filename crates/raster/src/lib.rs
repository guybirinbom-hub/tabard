//! SVG to pixels and files: PNG, JPEG, WebP, GIF, ICO, ICNS, PDF, plus mockups and animation.
//!
//! Everything works in memory and compiles to `wasm32-unknown-unknown`.

pub mod animation;
mod color;
mod encode;
mod gfx;
mod image;
pub mod mockup;
pub mod pdf;
mod pixel;
mod quant;
mod svg;

pub use animation::{to_gif, wave, wave_frames, GifOptions, WaveOptions};
pub use color::{dominant_colors, simulate, to_grey, Swatch, VISIONS};
pub use encode::{to_icns, to_ico, JpegOptions, PngOptions};
pub use image::Image;
pub use mockup::{mockup, MockupOptions, MOCKUPS};
pub use pdf::{to_pdf, PageSize, PdfOptions};
pub use pixel::{icon_set, pixelate, ICON_SIZES};
pub use svg::{rasterize, rasterize_fit, Svg};

/// Largest side accepted for any raster output.
pub const MAX_SIDE: u32 = 16384;
