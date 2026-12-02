//! gbcli's pixel text: images an agent can write and read. A `.pixels`
//! file (`format gbcli-pixels 1`) draws an image with a legend of
//! characters, in rows, or in 8x8 tiles placed by a map; this crate parses
//! it, writes it canonically, reads and writes PNG, and converts both ways
//! losslessly. The text half (no PNG) is `gbcli-pixeltext`, re-exported
//! here. It is to images what song text is to music.
//!
//! The format is specified in project/2026-11-08-pixel-text-design.md and
//! taught by `gbcli help pixels`; [`EXAMPLE`] is a complete file in it.

mod png;
mod preview;

pub use gbcli_pixeltext::{
    CLEAR, DMG, DMG_SUFFIX, EXAMPLE, EXTENSION, FORMAT_LINE, Layout, LayoutError, MAX_SIDE,
    MAX_TEXT_SIDE, Palettes, ParseError, Picture, PixelsError, PngError, Raster, Rgb, Rgba, Symbol,
    TILE, Value, extension_of, frame_size, is_text_name, parse_text, size_word, to_text,
};
pub use png::{MADE_SYMBOLS, decode_png, encode_png, from_raster, is_png};
pub use preview::{PREVIEW_SCALE, preview_png};

/// Which form an image file is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Png,
    Text,
}

impl Form {
    pub fn name(self) -> &'static str {
        match self {
            Form::Png => "png",
            Form::Text => "text",
        }
    }
}

/// An image file, read in whichever form it is.
#[derive(Clone, Debug)]
pub struct Loaded {
    pub form: Form,
    pub picture: Picture,
}

/// Reads `bytes` as a PNG when they start with its signature, and as pixel
/// text otherwise.
pub fn read(bytes: &[u8]) -> Result<Loaded, PixelsError> {
    if is_png(bytes) {
        let raster = decode_png(bytes)?;
        return Ok(Loaded {
            form: Form::Png,
            picture: from_raster(&raster)?,
        });
    }
    let text = std::str::from_utf8(bytes).map_err(|e| {
        let valid = &bytes[..e.valid_up_to()];
        let line = valid.iter().filter(|b| **b == b'\n').count() as u32 + 1;
        ParseError {
            line,
            column: 1,
            message: "this line is not UTF-8, so the file is neither a PNG nor pixel text".into(),
            remedy: format!("an image file is a PNG, or UTF-8 text starting with `{FORMAT_LINE}`"),
        }
    })?;
    Ok(Loaded {
        form: Form::Text,
        picture: parse_text(text)?,
    })
}
