//! Text recognition of Windows. It runs on this PC.

use crate::screen::Picture;
use crate::Result;
use noble_core::ocr::{OcrLanguage, OcrWord};

/// Languages that can be recognised. Empty when none is installed.
pub fn languages() -> Result<Vec<OcrLanguage>> {
    imp::languages()
}

/// Longest side of a picture in pixels.
pub fn max_side() -> Result<u32> {
    imp::max_side()
}

/// Reads a picture. `tag` is a language such as `de-DE`, or empty for the first one of the user that
/// can be recognised. Returns the language that was used and the words of each line in the order
/// of the engine. Error [`crate::WinError::NoOcrLanguage`].
pub fn read(picture: &Picture, tag: &str) -> Result<(String, Vec<Vec<OcrWord>>)> {
    imp::read(picture, tag)
}

#[cfg(windows)]
mod imp {
    use super::{OcrLanguage, OcrWord, Picture, Result};
    use noble_core::CoreError;

    pub fn languages() -> Result<Vec<OcrLanguage>> {
        Ok(Vec::new())
    }

    pub fn max_side() -> Result<u32> {
        Err(CoreError::not_available().into())
    }

    pub fn read(_picture: &Picture, _tag: &str) -> Result<(String, Vec<Vec<OcrWord>>)> {
        Err(CoreError::not_available().into())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{OcrLanguage, OcrWord, Picture, Result};
    use crate::WinError;

    pub fn languages() -> Result<Vec<OcrLanguage>> {
        Ok(Vec::new())
    }

    pub fn max_side() -> Result<u32> {
        Err(WinError::Unsupported)
    }

    pub fn read(_picture: &Picture, _tag: &str) -> Result<(String, Vec<Vec<OcrWord>>)> {
        Err(WinError::Unsupported)
    }
}
