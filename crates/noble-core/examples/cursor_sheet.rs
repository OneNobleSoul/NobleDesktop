//! Draws all cursors into one picture, to look at them after a change:
//! `cargo run -p noble-core --example cursor_sheet -- sheet.png [size] [zoom] [color]`
//!
//! One row per style, one column per role. The backgrounds alternate between dark, light and
//! grey, the red pixel marks the hot spot.

use noble_core::cursor::{render_frame, CursorImage, CursorRole};
use noble_core::model::CursorShape::{self, *};
use std::error::Error;
use std::fs::File;

const SHAPES: [CursorShape; 8] = [Arrow, Heart, Star, Paw, Dot, Crosshair, Pixel, Blade];
const BACKGROUNDS: [[u8; 3]; 3] = [[24, 28, 40], [246, 246, 248], [122, 126, 134]];
/// Space around each cursor in pixels of the sheet.
const MARGIN: u32 = 4;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("usage: cursor_sheet <file.png> [size] [zoom] [color]")?;
    let size: u32 = args.next().map_or(Ok(32), |a| a.parse())?;
    let zoom: u32 = args.next().map_or(Ok(2), |a| a.parse())?;
    let color = args.next().unwrap_or("#6ee7c7".into());

    let cell = size * zoom + 2 * MARGIN;
    let (width, height) = (cell * CursorRole::ALL.len() as u32, cell * SHAPES.len() as u32);
    let mut sheet = vec![0; (width * height * 3) as usize];
    for (row, shape) in SHAPES.into_iter().enumerate() {
        for (column, role) in CursorRole::ALL.into_iter().enumerate() {
            let image = render_frame(shape, role, &color, size, 2);
            let background = BACKGROUNDS[(column + row) % BACKGROUNDS.len()];
            for y in 0..cell {
                for x in 0..cell {
                    let inner = (x.wrapping_sub(MARGIN) / zoom, y.wrapping_sub(MARGIN) / zoom);
                    let at = ((row as u32 * cell + y) * width + column as u32 * cell + x) as usize * 3;
                    sheet[at..at + 3].copy_from_slice(&pixel(&image, inner, background));
                }
            }
        }
    }

    let mut encoder = png::Encoder::new(File::create(path)?, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.write_header()?.write_image_data(&sheet)?;
    Ok(())
}

fn pixel(image: &CursorImage, (x, y): (u32, u32), background: [u8; 3]) -> [u8; 3] {
    if (x, y) == (image.hot_x, image.hot_y) {
        return [255, 40, 40];
    }
    if x >= image.width || y >= image.height {
        return background;
    }
    let at = ((y * image.width + x) * 4) as usize;
    let alpha = f32::from(image.rgba[at + 3]) / 255.0;
    std::array::from_fn(|i| (f32::from(background[i]) * (1.0 - alpha) + f32::from(image.rgba[at + i]) * alpha).round() as u8)
}
