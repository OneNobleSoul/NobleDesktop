//! Pictures of the mood boards: what a file is, cutting out the subject and enlarging it.
//! Everything happens on this PC.

use std::io::Cursor;

use image::{ImageFormat, ImageReader};

#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("this is not a picture that can be read")]
    Unknown,
    #[error("the picture is too large")]
    TooLarge,
    #[error("the picture cannot be processed: {0}")]
    Failed(String),
}

pub type Result<T> = std::result::Result<T, ImageError>;

/// Longest side of a picture that is accepted.
pub const MAX_SIDE: u32 = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info {
    /// File extension without a dot. It follows the content, not the name.
    pub extension: &'static str,
    pub width: u32,
    pub height: u32,
}

/// Looks only at the header of a picture.
pub fn probe(bytes: &[u8]) -> Result<Info> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ImageError::Unknown)?;
    let extension = match reader.format() {
        Some(ImageFormat::Png) => "png",
        Some(ImageFormat::Jpeg) => "jpg",
        Some(ImageFormat::WebP) => "webp",
        Some(ImageFormat::Gif) => "gif",
        Some(ImageFormat::Bmp) => "bmp",
        _ => return Err(ImageError::Unknown),
    };
    let (width, height) = reader.into_dimensions().map_err(|_| ImageError::Unknown)?;
    if width == 0 || height == 0 {
        return Err(ImageError::Unknown);
    }
    if width.max(height) > MAX_SIDE {
        return Err(ImageError::TooLarge);
    }
    Ok(Info { extension, width, height })
}

/// Removes the background and returns a PNG of the same size.
pub fn cutout(_bytes: &[u8]) -> Result<Vec<u8>> {
    Err(ImageError::Failed("not ready".into()))
}

/// Returns a PNG with twice the width and height.
pub fn enlarge(_bytes: &[u8]) -> Result<Vec<u8>> {
    Err(ImageError::Failed("not ready".into()))
}
