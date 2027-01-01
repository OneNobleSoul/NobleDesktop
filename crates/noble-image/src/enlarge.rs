//! Doubles the size of a picture. The result is smooth and crisp, but it shows no detail that was
//! not there before.
//!
//! Works row by row, because all steps of a large photo at once would need gigabytes.

use std::collections::VecDeque;

use image::RgbaImage;

/// Colour and opacity from 0 to 1.
type Pixel = [f32; 4];

/// Weights of a Lanczos filter for a point a quarter of a pixel behind a source pixel. For the
/// point a quarter before it they are used backwards.
const TAPS: [f32; 6] = [0.030112, -0.133275, 0.892771, 0.271011, -0.067997, 0.007378];
const HALF: isize = TAPS.len() as isize / 2;

/// How much the edges are sharpened, and the difference in brightness that is left alone as noise.
const SHARPEN: f32 = 0.6;
const NOISE: f32 = 0.012;

pub fn enlarge(picture: &RgbaImage) -> RgbaImage {
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    let mut smooth = Smooth::new(picture);
    let mut result = RgbaImage::new(picture.width() * 2, picture.height() * 2);
    // The row itself and its neighbours above and below.
    let mut rows: VecDeque<Vec<Pixel>> = [0, 0, 1].into_iter().map(|y| smooth.row(y)).collect();
    for (y, line) in result.as_flat_samples_mut().samples.chunks_exact_mut(width * 8).enumerate() {
        if y > 0 {
            rows.pop_front();
            rows.push_back(smooth.row((y + 1).min(height * 2 - 1)));
        }
        let columns: Vec<Around> = (0..width * 2)
            .map(|x| Around::column([&rows[0][x], &rows[1][x], &rows[2][x]]))
            .collect();
        for (x, bytes) in line.as_chunks_mut().0.iter_mut().enumerate() {
            let near = [x.saturating_sub(1), x, (x + 1).min(width * 2 - 1)].map(|x| &columns[x]);
            // Adding a half rounds and is much faster than `round`.
            *bytes = sharpen(rows[1][x], near).map(|v| (v * 255.0 + 0.5) as u8);
        }
    }
    result
}

/// Darkest and brightest value and the mean brightness of some pixels. Invisible ones do not count.
struct Around {
    low: [f32; 3],
    high: [f32; 3],
    brightness: f32,
    weight: f32,
}

impl Around {
    const NOTHING: Self = Self {
        low: [f32::MAX; 3],
        high: [f32::MIN; 3],
        brightness: 0.0,
        weight: 0.0,
    };

    fn column(pixels: [&Pixel; 3]) -> Self {
        let mut all = Self::NOTHING;
        for (pixel, share) in pixels.into_iter().zip([1.0, 2.0, 1.0]) {
            if pixel[3] > 0.0 {
                let colour = [pixel[0], pixel[1], pixel[2]];
                all.add(&colour, &colour, brightness(pixel) * pixel[3] * share, pixel[3] * share);
            }
        }
        all
    }

    fn add(&mut self, low: &[f32; 3], high: &[f32; 3], brightness: f32, weight: f32) {
        for i in 0..3 {
            self.low[i] = self.low[i].min(low[i]);
            self.high[i] = self.high[i].max(high[i]);
        }
        self.brightness += brightness;
        self.weight += weight;
    }
}

fn brightness(pixel: &Pixel) -> f32 {
    0.299 * pixel[0] + 0.587 * pixel[1] + 0.114 * pixel[2]
}

/// Makes edges steeper. The result stays between the darkest and the brightest neighbour, so no
/// light or dark rims appear.
fn sharpen(pixel: Pixel, columns: [&Around; 3]) -> Pixel {
    if pixel[3] <= 0.0 {
        return [0.0; 4];
    }
    let mut all = Around::NOTHING;
    for (column, share) in columns.into_iter().zip([1.0, 2.0, 1.0]) {
        all.add(&column.low, &column.high, column.brightness * share, column.weight * share);
    }
    let edge = brightness(&pixel) - all.brightness / all.weight;
    let more = edge * edge.abs() / (edge.abs() + NOISE) * 4.0 * SHARPEN;
    let [r, g, b] = [0, 1, 2].map(|i| (pixel[i] + more).clamp(all.low[i], all.high[i]));
    [r, g, b, pixel[3]]
}

/// The picture in twice the size before it is sharpened.
struct Smooth<'a> {
    picture: &'a RgbaImage,
    /// Rows of the picture that are already twice as wide, the first one belongs to `top`. Colours
    /// are multiplied with the opacity, so that invisible pixels do not bleed into visible ones.
    wide: VecDeque<Vec<Pixel>>,
    top: isize,
}

impl<'a> Smooth<'a> {
    fn new(picture: &'a RgbaImage) -> Self {
        let mut new = Self {
            picture,
            wide: VecDeque::new(),
            top: -HALF,
        };
        for y in 0..TAPS.len() as isize {
            let row = new.widen(new.top + y);
            new.wide.push_back(row);
        }
        new
    }

    /// Rows have to be asked for from top to bottom.
    fn row(&mut self, y: usize) -> Vec<Pixel> {
        let (first, weights) = window(y);
        while self.top < first {
            let row = self.widen(self.top + TAPS.len() as isize);
            self.wide.pop_front();
            self.wide.push_back(row);
            self.top += 1;
        }
        let rows: [&[Pixel]; 6] = std::array::from_fn(|i| &self.wide[i][..]);
        (0..self.picture.width() as usize * 2)
            .map(|x| {
                let [r, g, b, a] = mix(rows.map(|row| row[x]), &weights);
                let part = if a > 0.0 { 1.0 / a } else { 0.0 };
                [r * part, g * part, b * part, a]
            })
            .collect()
    }

    /// Row `y` in twice the width. Beyond the borders the last pixels repeat.
    fn widen(&self, y: isize) -> Vec<Pixel> {
        let width = self.picture.width() as usize;
        let y = y.clamp(0, self.picture.height() as isize - 1) as usize;
        let row: Vec<Pixel> = self.picture.as_raw()[y * width * 4..][..width * 4]
            .as_chunks()
            .0
            .iter()
            .map(|p: &[u8; 4]| {
                let a = f32::from(p[3]) / 255.0;
                [p[0], p[1], p[2], 255].map(|v| f32::from(v) / 255.0 * a)
            })
            .collect();
        (0..width * 2)
            .map(|x| {
                let (first, weights) = window(x);
                let at = |i: usize| row[(first + i as isize).clamp(0, width as isize - 1) as usize];
                mix(std::array::from_fn(at), &weights)
            })
            .collect()
    }
}

/// First source pixel and the weights for a position in the result.
fn window(position: usize) -> (isize, [f32; 6]) {
    let source = (position / 2) as isize;
    let mut weights = TAPS;
    if position.is_multiple_of(2) {
        weights.reverse();
        return (source - HALF, weights);
    }
    (source - HALF + 1, weights)
}

/// Weighted sum. It stays between the two pixels in the middle, the filter alone would overshoot.
fn mix(pixels: [Pixel; 6], weights: &[f32; 6]) -> Pixel {
    std::array::from_fn(|c| {
        let sum: f32 = (0..6).map(|i| pixels[i][c] * weights[i]).sum();
        let (a, b) = (pixels[2][c], pixels[3][c]);
        sum.clamp(a.min(b), a.max(b))
    })
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    #[test]
    fn flat_colours_stay_exactly_the_same() {
        for size in [(1, 1), (1, 7), (9, 2)] {
            let colour = Rgba([12, 200, 97, 255]);
            let result = enlarge(&RgbaImage::from_pixel(size.0, size.1, colour));
            assert_eq!(result.dimensions(), (size.0 * 2, size.1 * 2));
            assert!(result.pixels().all(|p| *p == colour), "{size:?}");
        }
    }

    #[test]
    fn an_edge_gets_no_rim_and_does_not_move() {
        let edge = RgbaImage::from_fn(20, 6, |x, _| {
            let v = if x < 10 { 60 } else { 180 };
            Rgba([v, v, v, 255])
        });
        let result = enlarge(&edge);
        let row: Vec<u8> = (0..40).map(|x| result.get_pixel(x, 5)[0]).collect();
        assert!(row.windows(2).all(|w| w[0] <= w[1]), "{row:?}");
        assert_eq!((row[0], row[39]), (60, 180));
        assert!(row[18] < 75 && row[21] > 165, "soft: {row:?}");
        for x in 0..20 {
            assert!((i32::from(row[x]) + i32::from(row[39 - x]) - 240).abs() <= 1, "{row:?}");
        }
    }

    #[test]
    fn invisible_colours_do_not_shine_through() {
        // Green that nobody sees next to a red shape.
        let picture = RgbaImage::from_fn(12, 12, |x, _| if x < 6 { Rgba([0, 255, 0, 0]) } else { Rgba([200, 0, 0, 255]) });
        let result = enlarge(&picture);
        assert!(result.pixels().any(|p| (1..255).contains(&p[3])));
        for p in result.pixels() {
            assert_eq!(p[1], 0, "{p:?}");
            assert!(p[3] == 0 || p[0].abs_diff(200) <= 2, "{p:?}");
        }
    }
}
