//! gbcli's pixel text, the part with no I/O and no PNG: a `.pixels` file
//! (`format gbcli-pixels 1`) draws an image with a legend of characters, in
//! rows, or in 8x8 tiles placed by a map; this crate parses it and writes
//! it canonically. It depends on nothing but `std`, so it builds for a web
//! target. `gbcli-pixels` adds PNG and previews and re-exports all of this.
//!
//! The format is specified in project/2026-11-08-pixel-text-design.md and
//! taught by `gbcli help pixels`; [`EXAMPLE`] is a complete file in it.

mod error;
mod example;
mod model;
mod name;
mod text;

pub use error::{LayoutError, ParseError, PixelsError, PngError};
pub use example::EXAMPLE;
pub use model::{CLEAR, DMG, Palettes, Picture, Raster, Rgb, Rgba, Symbol, TILE, Value};
pub use name::{DMG_SUFFIX, extension_of, frame_size, is_text_name, size_word};
pub use text::{EXTENSION, FORMAT_LINE, Layout, MAX_SIDE, MAX_TEXT_SIDE, parse_text, to_text};
