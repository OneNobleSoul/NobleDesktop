//! A field of numbers behind the pixels of a picture, usually coarser than the picture itself.

pub struct Grid<const N: usize> {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<[f32; N]>,
}

impl<const N: usize> Grid<N> {
    pub fn new(width: usize, height: usize, cell: impl FnMut(usize) -> [f32; N]) -> Self {
        Self {
            width,
            height,
            cells: (0..width * height).map(cell).collect(),
        }
    }

    /// Mean of the square around every cell. At the borders the square is cut off.
    pub fn blur(&self, radius: usize) -> Self {
        let (w, h) = (self.width, self.height);
        let mut rows = vec![[0.0; N]; w * h];
        for (from, to) in self.cells.chunks_exact(w).zip(rows.chunks_exact_mut(w)) {
            let mut sum = [0.0f64; N];
            for cell in &from[..radius.min(w)] {
                add(&mut sum, cell, 1.0);
            }
            for x in 0..w {
                if x + radius < w {
                    add(&mut sum, &from[x + radius], 1.0);
                }
                if x > radius {
                    add(&mut sum, &from[x - radius - 1], -1.0);
                }
                let count = (x + radius).min(w - 1) - x.saturating_sub(radius) + 1;
                to[x] = sum.map(|v| (v / count as f64) as f32);
            }
        }
        // Column by column, but row by row in memory.
        let mut cells = vec![[0.0; N]; w * h];
        let mut sums = vec![[0.0f64; N]; w];
        let add_row = |sums: &mut [[f64; N]], y: usize, sign: f64| {
            for (sum, cell) in sums.iter_mut().zip(&rows[y * w..(y + 1) * w]) {
                add(sum, cell, sign);
            }
        };
        for y in 0..radius.min(h) {
            add_row(&mut sums, y, 1.0);
        }
        for (y, to) in cells.chunks_exact_mut(w).enumerate() {
            if y + radius < h {
                add_row(&mut sums, y + radius, 1.0);
            }
            if y > radius {
                add_row(&mut sums, y - radius - 1, -1.0);
            }
            let count = ((y + radius).min(h - 1) - y.saturating_sub(radius) + 1) as f64;
            for (cell, sum) in to.iter_mut().zip(&sums) {
                *cell = sum.map(|v| (v / count) as f32);
            }
        }
        Self {
            width: w,
            height: h,
            cells,
        }
    }

    /// Value between the cells, for a position in the units of this grid. Cell centres are at `.5`.
    pub fn at(&self, x: f32, y: f32) -> [f32; N] {
        let split = |v: f32, size: usize| {
            let v = (v - 0.5).clamp(0.0, (size - 1) as f32);
            (v as usize, (v as usize + 1).min(size - 1), v.fract())
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (split(x, self.width), split(y, self.height));
        let cell = |x: usize, y: usize| &self.cells[y * self.width + x];
        let (a, b, c, d) = (cell(x0, y0), cell(x1, y0), cell(x0, y1), cell(x1, y1));
        std::array::from_fn(|i| {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bottom = c[i] + (d[i] - c[i]) * fx;
            top + (bottom - top) * fy
        })
    }
}

fn add<const N: usize>(sum: &mut [f64; N], cell: &[f32; N], sign: f64) {
    for (sum, value) in sum.iter_mut().zip(cell) {
        *sum += f64::from(*value) * sign;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_is_the_mean_of_what_exists() {
        let (w, h) = (7, 5);
        let grid = Grid::new(w, h, |i| [(i * i % 11) as f32, i as f32]);
        for radius in [0, 1, 2, 9] {
            let blurred = grid.blur(radius);
            for (i, cell) in blurred.cells.iter().enumerate() {
                let (cx, cy) = (i % w, i / w);
                let near: Vec<_> = (0..w * h)
                    .filter(|j| (j % w).abs_diff(cx) <= radius && (j / w).abs_diff(cy) <= radius)
                    .map(|j| grid.cells[j])
                    .collect();
                for (n, value) in cell.iter().enumerate() {
                    let mean = near.iter().map(|c| c[n]).sum::<f32>() / near.len() as f32;
                    assert!((value - mean).abs() < 1e-4, "radius {radius}, cell {i}: {value} {mean}");
                }
            }
        }
    }

    #[test]
    fn positions_between_cells_are_mixed() {
        let grid = Grid::new(2, 2, |i| [i as f32]);
        assert_eq!(grid.at(0.5, 0.5), [0.0]);
        assert_eq!(grid.at(1.0, 0.5), [0.5]);
        assert_eq!(grid.at(1.0, 1.0), [1.5]);
        assert_eq!(grid.at(-3.0, 9.0), [2.0], "outside counts the nearest cell");
        assert_eq!(Grid::new(1, 1, |_| [4.0]).at(0.2, 0.9), [4.0]);
    }
}
