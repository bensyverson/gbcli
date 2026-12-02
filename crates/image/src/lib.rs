//! An RGB image with labels, its geometry (crops, integer scaling, blits,
//! outlines) and its deterministic PNG bytes, with no emulator behind it so it
//! builds for a web target. `gbcli-view` re-exports it and draws core output
//! into it.

pub mod colors;
mod encode;
mod error;
mod image;

pub use error::ImageError;
pub use image::{DEFAULT_SCALE, Image, LabelKey, MAX_SCALE, Rect, crop_rows};
