//! Pictures of the screen, as Windows has them: blue, green, red and an unused byte for every pixel.

use image::codecs::png::PngEncoder;
use image::imageops::{self, FilterType};
use image::{Rgb, RgbImage, RgbaImage};

use crate::{encode, ImageError, Result};

/// Text recognition finds nothing in a picture that is narrower or lower.
const MIN_SIDE: u32 = 64;

/// Changes the size by `factor` and returns width, height and pixels. A low or narrow picture gets a border
/// in the colour of its first pixel, which is the background in most cases.
pub fn scale_for_reading(width: u32, height: u32, bgra: Vec<u8>, factor: f64) -> Result<(u32, u32, Vec<u8>)> {
    // Nothing here looks at the colours, so their order does not matter.
    let picture = raw(width, height, bgra)?;
    let side = |v: u32| ((f64::from(v) * factor) as u32).max(1);
    let (width, height) = (side(width), side(height));
    let scaled = if (width, height) == picture.dimensions() {
        picture
    } else {
        imageops::resize(&picture, width, height, FilterType::CatmullRom)
    };
    if width.min(height) >= MIN_SIDE {
        return Ok((width, height, scaled.into_raw()));
    }
    let (full_width, full_height) = (width.max(MIN_SIDE), height.max(MIN_SIDE));
    let mut framed = RgbaImage::from_pixel(full_width, full_height, *scaled.get_pixel(0, 0));
    let middle = |full: u32, side: u32| i64::from((full - side) / 2);
    imageops::replace(&mut framed, &scaled, middle(full_width, width), middle(full_height, height));
    Ok((full_width, full_height, framed.into_raw()))
}

/// A PNG of at most `max_width` pixels with its width and height.
pub fn small_png(width: u32, height: u32, bgra: Vec<u8>, max_width: u32) -> Result<(u32, u32, Vec<u8>)> {
    let mut picture = raw(width, height, bgra)?;
    if width > max_width {
        let height = (u64::from(height) * u64::from(max_width) / u64::from(width)).max(1) as u32;
        picture = imageops::resize(&picture, max_width, height, FilterType::CatmullRom);
    }
    let (width, height) = picture.dimensions();
    let colours = RgbImage::from_fn(width, height, |x, y| {
        let [blue, green, red, _] = picture.get_pixel(x, y).0;
        Rgb([red, green, blue])
    });
    let mut png = Vec::new();
    encode(PngEncoder::new(&mut png), colours.into(), None)?;
    Ok((width, height, png))
}

fn raw(width: u32, height: u32, bgra: Vec<u8>) -> Result<RgbaImage> {
    let picture = RgbaImage::from_raw(width, height, bgra).filter(|_| width > 0 && height > 0);
    picture.ok_or_else(|| ImageError::Failed("its size is wrong".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAPER: [u8; 4] = [250, 240, 230, 255];
    const INK: [u8; 4] = [10, 20, 30, 255];

    /// Paper with a stripe of ink at the right edge.
    fn note(width: u32, height: u32) -> Vec<u8> {
        let pixel = |index: u32| if index % width + 1 == width { INK } else { PAPER };
        (0..width * height).flat_map(pixel).collect()
    }

    #[test]
    fn small_pictures_get_a_border_in_their_own_colour() {
        let (width, height, pixels) = scale_for_reading(100, 20, note(100, 20), 1.0).unwrap();
        assert_eq!((width, height, pixels.len()), (100, 64, 100 * 64 * 4));
        let at = |x: usize, y: usize| &pixels[(y * 100 + x) * 4..][..4];
        assert_eq!(at(99, 0), PAPER, "the border");
        assert_eq!((at(0, 32), at(99, 32)), (&PAPER[..], &INK[..]), "the picture in its middle");
        let (width, height, _) = scale_for_reading(8, 8, note(8, 8), 2.0).unwrap();
        assert_eq!((width, height), (64, 64));
    }

    #[test]
    fn size_follows_the_factor() {
        let size = |factor| scale_for_reading(200, 100, note(200, 100), factor).map(|(w, h, pixels)| (w, h, pixels.len()));
        assert_eq!(size(2.0).unwrap(), (400, 200, 400 * 200 * 4));
        assert_eq!(size(1.0).unwrap(), (200, 100, 200 * 100 * 4));
        assert_eq!(size(0.75).unwrap(), (150, 75, 150 * 75 * 4));
    }

    #[test]
    fn a_png_has_the_right_colours_and_is_never_enlarged() {
        let (width, height, png) = small_png(200, 100, note(200, 100), 100).unwrap();
        assert_eq!((width, height), (100, 50));
        let picture = crate::decode(&png).unwrap().into_rgba8();
        assert_eq!(picture.dimensions(), (100, 50));
        assert_eq!(picture.get_pixel(5, 5).0, [230, 240, 250, 255]);
        let (width, height, _) = small_png(200, 100, note(200, 100), 1280).unwrap();
        assert_eq!((width, height), (200, 100));
        let (width, height, _) = small_png(5_000, 1, note(5_000, 1), 1280).unwrap();
        assert_eq!((width, height), (1280, 1));
    }

    #[test]
    fn a_wrong_size_is_an_error() {
        assert!(scale_for_reading(10, 10, vec![0; 10], 1.0).is_err());
        assert!(scale_for_reading(0, 0, Vec::new(), 1.0).is_err());
        assert!(small_png(10, 10, Vec::new(), 100).is_err());
    }
}
