//! Finds the subject of a picture with the small network U2-Netp and makes the rest transparent.
//!
//! The network answers with a mask of 320 x 320, too coarse for a photo. So it looks a second time
//! at the part with the subject, and a guided filter (He, Sun and Tang) fits the mask to the edges
//! of the picture. Pixels on an edge still carry the colour of the old background, which would show
//! as a rim, so that part is taken out of them.

use std::ops::Range;
use std::sync::{Arc, OnceLock};

use image::imageops::{self, FilterType};
use image::{RgbImage, RgbaImage};
use tract_onnx::prelude::*;

use crate::grid::Grid;
use crate::{ImageError, Result};

/// Origin and licence are next to the file.
const MODEL: &[u8] = include_bytes!("../../../src-tauri/models/u2netp.onnx");

/// Side of the square the network looks at.
const SIDE: usize = 320;

/// Longest side of the smaller copy on which mask and edges are worked out.
const WORK_SIDE: u32 = 1024;

/// How far the mask may move to reach an edge, as part of the longest side.
const REACH: f32 = 0.007;

/// Differences in colour below this are texture and not an edge.
const SOFTNESS: f32 = 0.001;

/// Below the first value a pixel is background, above the second one it is subject.
const LEVELS: (f32, f32) = (0.2, 0.85);

/// The network has to be sure about this many cells of its mask, otherwise there is no subject.
const LEAST_CELLS: usize = 256;

type Network = Arc<TypedRunnableModel>;

/// Takes about 0.2 seconds and some memory, so it is prepared when it is needed for the first time.
fn network() -> Result<&'static Network> {
    static NETWORK: OnceLock<std::result::Result<Network, String>> = OnceLock::new();
    let load = || -> TractResult<Network> {
        let mut model = tract_onnx::onnx().model_for_read(&mut &*MODEL)?;
        // The other outputs are coarser masks that only matter for training.
        let mask = model.output_outlets()?[0];
        model.select_output_outlets(&[mask])?;
        model
            .with_input_fact(0, f32::fact([1, 3, SIDE, SIDE]).into())?
            .into_optimized()?
            .into_runnable()
    };
    NETWORK
        .get_or_init(|| load().map_err(|error| format!("{error:#}")))
        .as_ref()
        .map_err(|error| ImageError::Failed(error.clone()))
}

/// How sure the network is that a place belongs to the subject, 0 to 1.
fn look(picture: &RgbImage) -> Result<Grid<1>> {
    let failed = |error: TractError| ImageError::Failed(format!("{error:#}"));
    let small = imageops::resize(picture, SIDE as u32, SIDE as u32, FilterType::Lanczos3);
    let brightest = f32::from(small.iter().copied().max().unwrap_or(0).max(1));
    // Mean and deviation of the pictures the network was trained with.
    let input: Vec<f32> = [(0.485, 0.229), (0.456, 0.224), (0.406, 0.225)]
        .into_iter()
        .enumerate()
        .flat_map(|(c, (mean, deviation))| small.pixels().map(move |p| (f32::from(p[c]) / brightest - mean) / deviation))
        .collect();
    let input = Tensor::from_shape(&[1, 3, SIDE, SIDE], &input).map_err(failed)?;
    let output = network()?.run(tvec!(input.into())).map_err(failed)?;
    let mask = output[0].to_plain_array_view::<f32>().map_err(failed)?;
    let mut values = mask.iter().map(|v| v.clamp(0.0, 1.0));
    Ok(Grid::new(SIDE, SIDE, |_| [values.next().unwrap_or(0.0)]))
}

pub fn cutout(mut picture: RgbaImage) -> Result<RgbaImage> {
    let (width, height) = picture.dimensions();
    let scale = (WORK_SIDE as f32 / width.max(height) as f32).min(1.0);
    let side = |v: u32| ((v as f32 * scale).round() as u32).max(1);
    let small = on_grey(&imageops::resize(&picture, side(width), side(height), FilterType::Triangle));
    let mask = find(&small)?;

    let (w, h) = (mask.width, mask.height);
    let colours = Grid::new(w, h, |i| {
        let start = i * 3;
        [start, start + 1, start + 2].map(|at| f32::from(small.as_raw()[at]) / 255.0)
    });
    let reach = ((w.max(h) as f32 * REACH).round() as usize).max(1);
    let edges = fit(&colours, &mask, reach);
    // Colours of the subject and of the background around every place, weighted by their share.
    let sides = Grid::new(w, h, |i| {
        let [r, g, b] = colours.cells[i];
        let a = opacity(edges.cells[i], [r, g, b]);
        let z = 1.0 - a;
        [r * a, g * a, b * a, a, r * z, g * z, b * z, z]
    })
    .blur(reach);

    let (kx, ky) = (w as f32 / width as f32, h as f32 / height as f32);
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        let (x, y) = ((x as f32 + 0.5) * kx, (y as f32 + 0.5) * ky);
        let mut colour = [pixel[0], pixel[1], pixel[2]].map(|v| f32::from(v) / 255.0);
        let a = opacity(edges.at(x, y), colour);
        if a <= 0.0 {
            // Also the colour, so that nothing of the background stays in the file.
            pixel.0 = [0; 4];
            continue;
        }
        if a < 1.0 {
            let s = sides.at(x, y);
            for (i, value) in colour.iter_mut().enumerate() {
                let (front, back) = (s[i] / s[3].max(1e-4), s[i + 4] / s[7].max(1e-4));
                *value = front + a * (*value - a * front - (1.0 - a) * back);
            }
            for (value, colour) in pixel.0.iter_mut().zip(colour) {
                *value = (colour * 255.0).round() as u8;
            }
        }
        pixel[3] = (f32::from(pixel[3]) * a).round() as u8;
    }
    Ok(picture)
}

/// Mask of the subject in the size of `picture`.
fn find(picture: &RgbImage) -> Result<Grid<1>> {
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    let whole = look(picture)?;
    if whole.cells.iter().filter(|m| m[0] > 0.9).count() < LEAST_CELLS {
        return Err(ImageError::NoSubject);
    }
    let first = stretch(&whole, w, h, 0..w, 0..h);
    let (xs, ys) = surroundings(&first);
    if xs.len() * ys.len() * 100 > w * h * 85 {
        return Ok(first);
    }
    let part = imageops::crop_imm(picture, xs.start as u32, ys.start as u32, xs.len() as u32, ys.len() as u32).to_image();
    let near = look(&part)?;
    if near.cells.iter().filter(|m| m[0] > 0.9).count() < LEAST_CELLS {
        return Ok(first);
    }
    Ok(stretch(&near, w, h, xs, ys))
}

/// Rectangle around the subject with some space on each side.
fn surroundings(mask: &Grid<1>) -> (Range<usize>, Range<usize>) {
    let (w, h) = (mask.width, mask.height);
    let (mut xs, mut ys) = (w..0, h..0);
    for (i, _) in mask.cells.iter().enumerate().filter(|(_, m)| m[0] > 0.5) {
        let (x, y) = (i % w, i / w);
        xs = xs.start.min(x)..xs.end.max(x + 1);
        ys = ys.start.min(y)..ys.end.max(y + 1);
    }
    if xs.is_empty() {
        return (0..w, 0..h);
    }
    let space = xs.len().max(ys.len()) * 12 / 100 + 4;
    let grow = |r: Range<usize>, end: usize| r.start.saturating_sub(space)..(r.end + space).min(end);
    (grow(xs, w), grow(ys, h))
}

/// Puts a square mask over a part of the picture. Everything around it is background.
fn stretch(mask: &Grid<1>, w: usize, h: usize, xs: Range<usize>, ys: Range<usize>) -> Grid<1> {
    let (kx, ky) = (SIDE as f32 / xs.len() as f32, SIDE as f32 / ys.len() as f32);
    Grid::new(w, h, |i| {
        let (x, y) = (i % w, i / w);
        if !xs.contains(&x) || !ys.contains(&y) {
            return [0.0];
        }
        mask.at(((x - xs.start) as f32 + 0.5) * kx, ((y - ys.start) as f32 + 0.5) * ky)
    })
}

/// Transparent parts would show leftovers the user has never seen.
fn on_grey(picture: &RgbaImage) -> RgbImage {
    RgbImage::from_fn(picture.width(), picture.height(), |x, y| {
        let [r, g, b, a] = picture.get_pixel(x, y).0.map(u32::from);
        image::Rgb([r, g, b].map(|v| ((v * a + 128 * (255 - a)) / 255) as u8))
    })
}

/// Guided filter: describes the mask around every place as a linear function of the colour. Such a
/// function follows the edges of the picture and also works on the picture in full size.
fn fit(colours: &Grid<3>, mask: &Grid<1>, radius: usize) -> Grid<4> {
    let (w, h) = (mask.width, mask.height);
    let means = Grid::new(w, h, |i| {
        let ([r, g, b], [m]) = (colours.cells[i], mask.cells[i]);
        [r, g, b, m, r * m, g * m, b * m, r * r, r * g, r * b, g * g, g * b, b * b]
    })
    .blur(radius);
    Grid::new(w, h, |i| {
        let [r, g, b, m, rm, gm, bm, rr, rg, rb, gg, gb, bb] = means.cells[i];
        let (rm, gm, bm) = (rm - r * m, gm - g * m, bm - b * m);
        let (rr, gg, bb) = (rr - r * r + SOFTNESS, gg - g * g + SOFTNESS, bb - b * b + SOFTNESS);
        let (rg, rb, gb) = (rg - r * g, rb - r * b, gb - g * b);
        // Solves the three linear equations with the inverse of the symmetric matrix.
        let (a, b_, c) = (gg * bb - gb * gb, rb * gb - rg * bb, rg * gb - rb * gg);
        let (d, e, f) = (rr * bb - rb * rb, rb * rg - rr * gb, rr * gg - rg * rg);
        let determinant = rr * a + rg * b_ + rb * c;
        let red = (a * rm + b_ * gm + c * bm) / determinant;
        let green = (b_ * rm + d * gm + e * bm) / determinant;
        let blue = (c * rm + e * gm + f * bm) / determinant;
        [red, green, blue, m - red * r - green * g - blue * b]
    })
    .blur(radius)
}

fn opacity(edge: [f32; 4], colour: [f32; 3]) -> f32 {
    let mask = edge[0] * colour[0] + edge[1] * colour[1] + edge[2] * colour[2] + edge[3];
    ((mask - LEVELS.0) / (LEVELS.1 - LEVELS.0)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    /// A red ball in front of a sky, as large as the network expects at least.
    fn ball(width: u32, height: u32, radius: f32) -> RgbaImage {
        let (cx, cy) = (width as f32 * 0.55, height as f32 * 0.5);
        RgbaImage::from_fn(width, height, |x, y| {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let inside = (radius - dx.hypot(dy) + 0.5).clamp(0.0, 1.0);
            let light = 1.0 - (dx + dy + radius).max(0.0) / radius * 0.25;
            let sky = [150.0 + y as f32 * 0.1, 190.0, 225.0];
            let ball = [225.0 * light, 45.0 * light, 40.0 * light];
            let [r, g, b] = [0, 1, 2].map(|i| (sky[i] + (ball[i] - sky[i]) * inside) as u8);
            Rgba([r, g, b, 255])
        })
    }

    #[test]
    fn a_ball_is_cut_out_with_clean_edges() {
        let mut picture = ball(640, 480, 120.0);
        // Something that was transparent before stays it.
        for (x, y) in (340..350).flat_map(|x| (200..210).map(move |y| (x, y))) {
            picture.get_pixel_mut(x, y)[3] = 0;
        }
        let result = cutout(picture.clone()).unwrap();
        assert_eq!(result.dimensions(), (640, 480));
        assert_eq!(result.get_pixel(345, 205)[3], 0);
        assert_eq!(
            result.get_pixel(352, 240),
            picture.get_pixel(352, 240),
            "the subject stays as it is"
        );
        for corner in [(0, 0), (639, 0), (0, 479), (639, 479)] {
            assert_eq!(result.get_pixel(corner.0, corner.1).0, [0; 4]);
        }
        let solid = result.pixels().filter(|p| p[3] > 127).count() as f32;
        let expected = std::f32::consts::PI * 120.0 * 120.0;
        assert!((solid / expected - 1.0).abs() < 0.03, "{solid} of {expected}");
        // What is left of an edge pixel is red, not the blue of the sky.
        for p in result.pixels().filter(|p| (40..220).contains(&p[3])) {
            assert!(p[0] > p[2], "{p:?}");
        }
    }

    #[test]
    fn a_picture_without_a_subject_is_refused() {
        let empty = RgbaImage::from_fn(400, 300, |x, _| {
            let v = (x / 2) as u8;
            Rgba([v, v, v, 255])
        });
        assert!(matches!(cutout(empty), Err(ImageError::NoSubject)));
        assert!(matches!(cutout(RgbaImage::new(3000, 1)), Err(ImageError::NoSubject)));
    }
}
