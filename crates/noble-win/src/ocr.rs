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
/// can be recognised. That one is also taken when the other one is not installed any more. Returns the
/// language that was used and the words of each line in the order of the engine. Error
/// [`crate::WinError::NoOcrLanguage`].
pub fn read(picture: &Picture, tag: &str) -> Result<(String, Vec<Vec<OcrWord>>)> {
    imp::read(picture, tag)
}

#[cfg(windows)]
mod imp {
    use super::{OcrLanguage, OcrWord, Picture, Result};
    use crate::WinError;
    use windows::core::{Error, HSTRING};
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::{OcrEngine, OcrLine};
    use windows::Storage::Streams::DataWriter;

    fn failed(error: Error) -> WinError {
        WinError::api("OcrEngine")(error)
    }

    pub fn languages() -> Result<Vec<OcrLanguage>> {
        let installed = OcrEngine::AvailableRecognizerLanguages().map_err(failed)?;
        let describe = |language: Language| -> windows::core::Result<_> {
            Ok(OcrLanguage {
                tag: language.LanguageTag()?.to_string(),
                name: language.DisplayName()?.to_string(),
            })
        };
        installed
            .into_iter()
            .map(describe)
            .collect::<windows::core::Result<_>>()
            .map_err(failed)
    }

    pub fn max_side() -> Result<u32> {
        OcrEngine::MaxImageDimension().map_err(failed)
    }

    pub fn read(picture: &Picture, tag: &str) -> Result<(String, Vec<Vec<OcrWord>>)> {
        let engine = engine(tag)?;
        let result = || {
            let writer = DataWriter::new()?;
            writer.WriteBytes(&picture.bgra)?;
            let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
                &writer.DetachBuffer()?,
                BitmapPixelFormat::Bgra8,
                picture.width as i32,
                picture.height as i32,
                BitmapAlphaMode::Ignore,
            )?;
            let lines = engine.RecognizeAsync(&bitmap)?.join()?.Lines()?;
            let lines = lines.into_iter().map(|line| words(&line)).collect::<windows::core::Result<_>>()?;
            Ok((engine.RecognizerLanguage()?.LanguageTag()?.to_string(), lines))
        };
        result().map_err(failed)
    }

    fn words(line: &OcrLine) -> windows::core::Result<Vec<OcrWord>> {
        let describe = |word: windows::Media::Ocr::OcrWord| {
            let place = word.BoundingRect()?;
            Ok(OcrWord {
                text: word.Text()?.to_string(),
                x: place.X,
                y: place.Y,
                w: place.Width,
                h: place.Height,
            })
        };
        line.Words()?.into_iter().map(describe).collect()
    }

    /// Windows reports an engine it cannot make as an error without a code.
    fn engine(tag: &str) -> Result<OcrEngine> {
        let of = |language: Language| OcrEngine::TryCreateFromLanguage(&language).ok();
        let wanted = || Language::CreateLanguage(&HSTRING::from(tag)).ok().and_then(of);
        let installed = OcrEngine::AvailableRecognizerLanguages().map_err(failed)?;
        (!tag.is_empty())
            .then(wanted)
            .flatten()
            .or_else(|| OcrEngine::TryCreateFromUserProfileLanguages().ok())
            .or_else(|| installed.into_iter().find_map(of))
            .ok_or(WinError::NoOcrLanguage)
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
