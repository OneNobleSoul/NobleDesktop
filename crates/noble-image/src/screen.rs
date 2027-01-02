//! Pictures of the screen, as Windows has them: blue, green, red and an unused byte for every pixel.

use std::io::Cursor;

use image::codecs::png::{PngDecoder, PngEncoder};
use image::imageops::{self, FilterType};
use image::{DynamicImage, ImageDecoder, Rgb, RgbImage, RgbaImage};

use crate::{encode, failed, ImageError, Result, MAX_SIDE};

/// Most pixels of a screenshot, as many as the clipboard takes.
const MAX_SHOT: u64 = 40_000_000;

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

/// An uncompressed bitmap, for a page that shows the picture right away. Every pixel stays as it is.
pub fn bmp(width: u32, height: u32, bgra: &[u8]) -> Result<Vec<u8>> {
    check_size(width, height)?;
    if bgra.len() != width as usize * height as usize * 4 {
        return Err(ImageError::Failed("its size is wrong".into()));
    }
    const HEADER: u32 = 14 + 40;
    let size = bgra.len() as u32;
    let mut file = Vec::with_capacity(HEADER as usize + bgra.len());
    file.extend(b"BM");
    for number in [HEADER + size, 0, HEADER, 40, width] {
        file.extend(number.to_le_bytes());
    }
    // A negative height means that the first row is the one at the top.
    file.extend((-(height as i32)).to_le_bytes());
    // One plane with 32 bits for each pixel, not compressed.
    for number in [1 | 32 << 16, 0, size, 0, 0, 0, 0] {
        file.extend(u32::to_le_bytes(number));
    }
    file.extend(bgra);
    Ok(file)
}

/// Decodes a PNG and writes it anew, with its colours and nothing else: no transparency, no texts, no profile,
/// and nothing behind its end. Transparent places show white.
pub fn plain_png(png: &[u8]) -> Result<Vec<u8>> {
    let decoder = PngDecoder::new(Cursor::new(png)).map_err(|_| ImageError::Unknown)?;
    let (width, height) = decoder.dimensions();
    check_size(width, height)?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(failed)?;
    if picture.color().has_alpha() {
        let mut pixels = picture.into_rgba8();
        for pixel in pixels.pixels_mut() {
            let [colours @ .., alpha] = &mut pixel.0;
            // What lies below a transparent place was never seen, and the user does not expect it in the file.
            for colour in colours.iter_mut().filter(|_| *alpha < 255) {
                let (seen, hidden) = (u32::from(*alpha), 255 - u32::from(*alpha));
                *colour = ((u32::from(*colour) * seen + 255 * hidden + 127) / 255) as u8;
            }
        }
        picture = pixels.into();
    }
    let mut plain = Vec::new();
    encode(PngEncoder::new(&mut plain), picture.into_rgb8().into(), None)?;
    Ok(plain)
}

fn check_size(width: u32, height: u32) -> Result<()> {
    if width == 0 || height == 0 {
        return Err(ImageError::Unknown);
    }
    if width.max(height) > MAX_SIDE || u64::from(width) * u64::from(height) > MAX_SHOT {
        return Err(ImageError::TooLarge);
    }
    Ok(())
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
    fn a_bitmap_keeps_every_pixel() {
        for (width, height) in [(1, 1), (7, 3), (64, 2)] {
            // Every pixel has a colour of its own, so a turned row or a wrong order is noticed.
            let bgra: Vec<u8> = (0..width * height).flat_map(|i| [i as u8, 255 - i as u8, 7, 255]).collect();
            let file = bmp(width, height, &bgra).unwrap();
            assert_eq!(file.len(), 54 + bgra.len());
            let picture = crate::decode(&file).unwrap().into_rgba8();
            assert_eq!(picture.dimensions(), (width, height));
            let back: Vec<u8> = picture.pixels().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
            assert_eq!(back, bgra);
        }
        assert!(bmp(2, 2, &[0; 12]).is_err() && bmp(0, 4, &[]).is_err());
        assert!(matches!(bmp(8_000, 5_001, &[]), Err(ImageError::TooLarge)));
        assert!(matches!(bmp(MAX_SIDE + 1, 1, &[]), Err(ImageError::TooLarge)));
    }

    /// The names of all parts of a PNG, and how much lies behind its end.
    fn parts(png: &[u8]) -> (Vec<String>, usize) {
        let (mut names, mut at) = (Vec::new(), 8);
        while names.last().map(String::as_str) != Some("IEND") {
            let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            names.push(String::from_utf8(png[at + 4..at + 8].to_vec()).unwrap());
            at += 12 + length;
        }
        (names, png.len() - at)
    }

    fn part(name: &[u8; 4], content: &[u8]) -> Vec<u8> {
        let length = (content.len() as u32).to_be_bytes();
        let sum = (!crc(&[name.as_slice(), content].concat())).to_be_bytes();
        [&length, name.as_slice(), content, &sum].concat()
    }

    fn crc(bytes: &[u8]) -> u32 {
        bytes.iter().fold(u32::MAX, |sum, byte| {
            (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
                (sum >> 1) ^ (0xEDB8_8320 & (sum & 1).wrapping_neg())
            })
        })
    }

    #[test]
    fn a_plain_png_has_colours_and_nothing_else() {
        let mut pixels = RgbaImage::from_fn(40, 30, |x, y| image::Rgba([x as u8 * 6, y as u8 * 8, 90, 255]));
        pixels.put_pixel(3, 4, image::Rgba([10, 20, 30, 0]));
        let mut png = Vec::new();
        encode(PngEncoder::new(&mut png), pixels.clone().into(), Some(b"a colour profile".to_vec())).unwrap();
        // Behind the header of 8 and IHDR with 25 bytes.
        let text = [part(b"tEXt", b"Comment\0geheim"), part(b"tIME", &[7, 231, 1, 2, 3, 4, 5])].concat();
        png.splice(33..33, text);
        png.extend(b"the rest of a longer file");
        let (names, rest) = parts(&png);
        assert!(["tEXt", "tIME", "iCCP"].iter().all(|name| names.contains(&(*name).into())) && rest > 0);

        let plain = plain_png(&png).unwrap();
        let (names, rest) = parts(&plain);
        assert_eq!(rest, 0);
        assert_eq!((names[0].as_str(), names.last().unwrap().as_str()), ("IHDR", "IEND"));
        assert!(names[1..names.len() - 1].iter().all(|name| name == "IDAT"), "{names:?}");
        assert_eq!(plain[24..26], [8, 2], "eight bits of red, green and blue");
        let picture = crate::decode(&plain).unwrap().into_rgba8();
        pixels.put_pixel(3, 4, image::Rgba([255; 4]));
        assert_eq!(picture, pixels, "the hidden colour is gone, the others stay");
    }

    #[test]
    fn only_a_png_of_a_reasonable_size_is_taken() {
        let mut png = Vec::new();
        encode(PngEncoder::new(&mut png), RgbImage::new(4, 4).into(), None).unwrap();
        assert!(plain_png(&png).is_ok());
        assert!(plain_png(&png[..png.len() / 2]).is_err());
        assert!(matches!(plain_png(b"no picture"), Err(ImageError::Unknown)));
        assert!(plain_png(&bmp(1, 1, &[0; 4]).unwrap()).is_err());
        // The header alone is enough to refuse it.
        let size = |width: u32, height: u32| [&width.to_be_bytes()[..], &height.to_be_bytes(), &[8, 2, 0, 0, 0]].concat();
        let huge = |width, height| [&png[..8], &part(b"IHDR", &size(width, height)), &part(b"IDAT", b"")].concat();
        for (width, height) in [(8_000, 5_001), (MAX_SIDE + 1, 1)] {
            assert!(matches!(plain_png(&huge(width, height)), Err(ImageError::TooLarge)));
        }
    }

    #[test]
    fn a_wrong_size_is_an_error() {
        assert!(scale_for_reading(10, 10, vec![0; 10], 1.0).is_err());
        assert!(scale_for_reading(0, 0, Vec::new(), 1.0).is_err());
        assert!(small_png(10, 10, Vec::new(), 100).is_err());
    }
}
