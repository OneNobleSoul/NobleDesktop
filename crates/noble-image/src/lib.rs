//! Pictures of the mood boards: what a file is, cutting out the subject and enlarging it. And pictures of
//! the screen in the size that is needed. Everything happens on this PC.

mod cutout;
mod enlarge;
mod grid;
mod screen;

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::imageops::{self, FilterType};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, Rgba, RgbaImage};

pub use screen::{bmp, plain_png, scale_for_reading, small_png};

#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("this is not a picture that can be read")]
    Unknown,
    #[error("the picture is too large")]
    TooLarge,
    #[error("the picture is already too large to be enlarged")]
    LargeEnough,
    #[error("there is no subject to be found in the picture")]
    NoSubject,
    #[error("the picture cannot be processed: {0}")]
    Failed(String),
}

pub type Result<T> = std::result::Result<T, ImageError>;

/// Longest side of a picture that is accepted.
pub const MAX_SIDE: u32 = 16_384;

/// Most pixels of a picture that is decoded, about 250 MB in memory.
pub const MAX_PIXELS: u64 = 64_000_000;

/// Most pixels of a picture that is cut out. Larger ones are made smaller first, because the PNG
/// would get too large for a board.
const MAX_CUTOUT: u64 = 16_000_000;

/// Most pixels of an enlarged picture.
const MAX_ENLARGED: u64 = 50_000_000;

/// Above this a photo as PNG would be too large for a board.
const MAX_OPAQUE_PNG: u64 = 16_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info {
    /// File extension without a dot. It follows the content, not the name.
    pub extension: &'static str,
    /// Size as it is shown, see [`decode`].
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
    let mut decoder = reader.into_decoder().map_err(|_| ImageError::Unknown)?;
    let (mut width, mut height) = decoder.dimensions();
    if decoder.orientation().is_ok_and(is_on_its_side) {
        (width, height) = (height, width);
    }
    if width == 0 || height == 0 {
        return Err(ImageError::Unknown);
    }
    if width.max(height) > MAX_SIDE {
        return Err(ImageError::TooLarge);
    }
    Ok(Info { extension, width, height })
}

fn is_on_its_side(orientation: Orientation) -> bool {
    use Orientation::{Rotate270, Rotate270FlipH, Rotate90, Rotate90FlipH};
    matches!(orientation, Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH)
}

/// Decodes a picture the way browsers show it: photos of phones are stored lying on their side.
pub fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    decode_with_profile(bytes).map(|(picture, _)| picture)
}

/// Also returns the colour profile, without which photos of many phones would look pale.
fn decode_with_profile(bytes: &[u8]) -> Result<(DynamicImage, Option<Vec<u8>>)> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ImageError::Unknown)?
        .into_decoder()
        .map_err(|_| ImageError::Unknown)?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(ImageError::TooLarge);
    }
    let orientation = decoder.orientation().map_err(failed)?;
    let profile = decoder.icc_profile().ok().flatten();
    let mut picture = DynamicImage::from_decoder(decoder).map_err(failed)?;
    picture.apply_orientation(orientation);
    // Everything becomes RGB here, so a profile for printing or for shades of grey no longer fits.
    Ok((picture, profile.filter(|p| p.get(16..20) == Some(b"RGB "))))
}

fn failed(error: image::ImageError) -> ImageError {
    ImageError::Failed(error.to_string())
}

/// The same picture as PNG, which is what other programs understand on the clipboard.
pub fn to_png(bytes: &[u8]) -> Result<Vec<u8>> {
    if probe(bytes)?.extension == "png" {
        return Ok(bytes.to_vec());
    }
    let mut png = Cursor::new(Vec::new());
    decode(bytes)?
        .to_rgba8()
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|error| ImageError::Failed(error.to_string()))?;
    Ok(png.into_inner())
}

/// Removes the background and returns a PNG of the same size, or a smaller one for huge photos.
pub fn cutout(bytes: &[u8]) -> Result<Vec<u8>> {
    let (picture, profile) = decode_with_profile(bytes)?;
    let mut picture = picture.into_rgba8();
    let pixels = picture.width() as f64 * picture.height() as f64;
    if pixels > MAX_CUTOUT as f64 {
        picture = shrink(picture, (MAX_CUTOUT as f64 / pixels).sqrt());
    }
    let mut png = Vec::new();
    encode(PngEncoder::new(&mut png), cutout::cutout(picture)?.into(), profile)?;
    Ok(png)
}

/// Returns a picture with twice the width and height, or a little less if the file would have more
/// than `limit` bytes. Large photos become a JPEG, which is what they were most of the time,
/// everything else a PNG.
pub fn enlarge(bytes: &[u8], limit: usize) -> Result<Vec<u8>> {
    let info = probe(bytes)?;
    let pixels = u64::from(info.width) * u64::from(info.height) * 4;
    if info.width.max(info.height) > MAX_SIDE / 2 || pixels > MAX_ENLARGED {
        return Err(ImageError::LargeEnough);
    }
    let (picture, profile) = decode_with_profile(bytes)?;
    let mut picture = picture.into_rgba8();
    let opaque = picture.pixels().all(|p| p[3] == 255);
    loop {
        let result = DynamicImage::from(enlarge::enlarge(&picture));
        let mut file = Vec::new();
        if !opaque {
            encode(PngEncoder::new(&mut file), result, profile.clone())?;
        } else if info.extension == "jpg" || pixels > MAX_OPAQUE_PNG {
            encode(
                JpegEncoder::new_with_quality(&mut file, 93),
                result.into_rgb8().into(),
                profile.clone(),
            )?;
        } else {
            encode(PngEncoder::new(&mut file), result.into_rgb8().into(), profile.clone())?;
        }
        if file.len() <= limit {
            return Ok(file);
        }
        if picture.width().min(picture.height()) < 2 {
            return Err(ImageError::TooLarge);
        }
        // Small pictures have more detail in each pixel, so the size does not fall as fast.
        picture = shrink(picture, (limit as f64 / file.len() as f64).sqrt() * 0.95);
    }
}

/// Makes a picture smaller. Colours count as much as they are visible, or those of invisible pixels
/// would show at the edges.
fn shrink(mut picture: RgbaImage, scale: f64) -> RgbaImage {
    let side = |v: u32| ((f64::from(v) * scale) as u32).max(1);
    for Rgba([r, g, b, a]) in picture.pixels_mut() {
        for colour in [r, g, b] {
            *colour = ((u16::from(*colour) * u16::from(*a) + 127) / 255) as u8;
        }
    }
    let mut small = imageops::resize(&picture, side(picture.width()), side(picture.height()), FilterType::CatmullRom);
    for Rgba([r, g, b, a]) in small.pixels_mut() {
        let a = u16::from(*a).max(1);
        for colour in [r, g, b] {
            *colour = ((u16::from(*colour) * 255 + a / 2) / a).min(255) as u8;
        }
    }
    small
}

fn encode(mut encoder: impl ImageEncoder, picture: DynamicImage, profile: Option<Vec<u8>>) -> Result<()> {
    if let Some(profile) = profile {
        // PNG and JPEG both can carry one.
        let _ = encoder.set_icc_profile(profile);
    }
    picture.write_with_encoder(encoder).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbImage;

    fn encoded(format: ImageFormat) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        RgbImage::from_pixel(6, 4, image::Rgb([200, 40, 40]))
            .write_to(&mut bytes, format)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn other_formats_become_png() {
        for format in [ImageFormat::Jpeg, ImageFormat::Bmp, ImageFormat::Gif, ImageFormat::WebP] {
            let png = to_png(&encoded(format)).unwrap();
            let info = probe(&png).unwrap();
            assert_eq!((info.extension, info.width, info.height), ("png", 6, 4), "{format:?}");
        }
        let png = encoded(ImageFormat::Png);
        assert_eq!(to_png(&png).unwrap(), png);
        assert!(to_png(b"<svg></svg>").is_err());
        assert!(to_png(&encoded(ImageFormat::Jpeg)[..40]).is_err());
    }

    #[test]
    fn photos_are_turned_the_way_the_camera_was_held() {
        let jpeg = encoded(ImageFormat::Jpeg);
        // An EXIF block that says "turn by 90 degrees", behind the first two bytes of the file.
        let exif = b"\xFF\xE1\x00\x22Exif\0\0MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let turned = [&jpeg[..2], exif, &jpeg[2..]].concat();
        let (info, picture) = (probe(&turned).unwrap(), decode(&turned).unwrap());
        assert_eq!((info.width, info.height), (4, 6));
        assert_eq!((picture.width(), picture.height()), (4, 6));
    }

    #[test]
    fn enlarging_keeps_the_kind_of_file_and_the_colour_profile() {
        let mut profile = vec![0; 128];
        profile[16..20].copy_from_slice(b"RGB ");
        let mut bytes = Vec::new();
        let picture = DynamicImage::from(RgbImage::from_pixel(6, 4, image::Rgb([200, 40, 40])));
        encode(PngEncoder::new(&mut bytes), picture, Some(profile.clone())).unwrap();
        let large = enlarge(&bytes, usize::MAX).unwrap();
        let info = probe(&large).unwrap();
        assert_eq!((info.extension, info.width, info.height), ("png", 12, 8));
        assert_eq!(decode_with_profile(&large).unwrap().1, Some(profile));
        let jpeg = probe(&enlarge(&encoded(ImageFormat::Jpeg), usize::MAX).unwrap()).unwrap();
        assert_eq!((jpeg.extension, jpeg.width), ("jpg", 12));
    }

    /// A disc of noise, which does not compress, with bright green that nobody sees around it.
    fn noisy_disc() -> RgbaImage {
        let mut random = 1u32;
        RgbaImage::from_fn(200, 160, |x, y| {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let [red, blue, ..] = random.to_be_bytes();
            match (x as i32 - 100).pow(2) + (y as i32 - 80).pow(2) {
                0..5000 => Rgba([red, 0, blue, 255]),
                _ => Rgba([0, 255, 0, 0]),
            }
        })
    }

    #[test]
    fn an_enlarged_picture_always_fits() {
        let mut png = Vec::new();
        encode(PngEncoder::new(&mut png), noisy_disc().into(), None).unwrap();
        let whole = enlarge(&png, usize::MAX).unwrap();
        assert_eq!(enlarge(&png, whole.len()).unwrap(), whole);
        for part in [2, 5] {
            let limit = whole.len() / part;
            let file = enlarge(&png, limit).unwrap();
            assert!(file.len() <= limit && file.len() > limit / 2, "{} of {limit}", file.len());
            let picture = decode(&file).unwrap().into_rgba8();
            assert_eq!(probe(&file).unwrap().extension, "png");
            assert!(picture.pixels().all(|p| p[3] == 0 || p[1] == 0), "no green shines through");
        }
        assert!(matches!(enlarge(&png, 1), Err(ImageError::TooLarge)));
    }

    #[test]
    fn huge_pictures_are_refused_before_they_are_decoded() {
        // The header of a bitmap is enough, there are no pixels behind it.
        let header = |width: u32, height: u32| {
            let mut bytes = b"BM\0\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0".to_vec();
            bytes.extend(width.to_le_bytes());
            bytes.extend(height.to_le_bytes());
            bytes.extend([1, 0, 24, 0]);
            bytes.resize(54, 0);
            bytes
        };
        assert!(matches!(probe(&header(20_000, 10)), Err(ImageError::TooLarge)));
        assert!(matches!(cutout(&header(12_000, 12_000)), Err(ImageError::TooLarge)));
        assert!(matches!(enlarge(&header(4_000, 4_000), usize::MAX), Err(ImageError::LargeEnough)));
        assert!(matches!(enlarge(&header(9_000, 10), usize::MAX), Err(ImageError::LargeEnough)));
        assert!(matches!(enlarge(b"no picture", usize::MAX), Err(ImageError::Unknown)));
        assert!(cutout(&header(40, 40)).is_err(), "the pixels are missing");
    }
}
