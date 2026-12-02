use std::fmt;

use crate::image::{MAX_SCALE, Rect};

/// Why an image could not be scaled, cropped or encoded.
#[derive(Debug)]
pub enum ImageError {
    BadScale { scale: u32 },
    CropOutside { rect: Rect, width: u32, height: u32 },
    Png(String),
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImageError::BadScale { scale } => {
                write!(f, "scale {scale} is outside 1-{MAX_SCALE}")
            }
            ImageError::CropOutside {
                rect,
                width,
                height,
            } => write!(
                f,
                "crop x={} y={} w={} h={} is empty or outside the {width}x{height} image",
                rect.x, rect.y, rect.width, rect.height
            ),
            ImageError::Png(err) => write!(f, "PNG encoding failed: {err}"),
        }
    }
}

impl std::error::Error for ImageError {}
