//! The pixel style: hand-drawn bitmaps, scaled up without smoothing.

use super::raster::{point, to_byte, Colors, Point};
use super::CursorRole;

/// Side length of the canvas in cells. The bitmaps are at most 14 cells wide, the outline takes the rest.
const CELLS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Fill,
    Soft,
    Ink,
}

pub struct PixelDrawing {
    cells: [[Cell; CELLS]; CELLS],
    /// In cells.
    hot: Point,
}

const ARROW: &[&str] = &[
    "#",
    "##",
    "###",
    "####",
    "#####",
    "######",
    "#######",
    "########",
    "#########",
    "######",
    "##.###",
    "#...##",
    "....###",
    ".....##",
];

const HAND: &[&str] = &[
    "...##",
    "...##",
    "...##",
    "...##x##",
    "...##x##x##",
    "...##x##x##x#",
    "##x##x##x##x##",
    "##x###########",
    ".#############",
    ".#############",
    "..############",
    "..###########",
    "...##########",
    "...#########",
];

const TEXT: &[&str] = &[
    "##.##", ".###.", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", ".###.", "##.##",
];

const CROSS: &[&str] = &[
    "......#......",
    "......#......",
    "......#......",
    "......#......",
    ".............",
    ".............",
    "####..#..####",
    ".............",
    ".............",
    "......#......",
    "......#......",
    "......#......",
    "......#......",
];

const NO: &[&str] = &[
    "....#####....",
    "..#########..",
    ".####...####.",
    ".####.....##.",
    "######.....##",
    "##.####....##",
    "##...###...##",
    "##....####.##",
    "##.....######",
    ".##.....####.",
    ".####...####.",
    "..#########..",
    "....#####....",
];

const SIZE_WE: &[&str] = &[
    "...#......#...",
    "..##......##..",
    ".############.",
    "##############",
    ".############.",
    "..##......##..",
    "...#......#...",
];

const SIZE_NWSE: &[&str] = &[
    "######.....",
    "#####......",
    "####.......",
    "#####......",
    "##.###.....",
    "#...###...#",
    ".....###.##",
    "......#####",
    ".......####",
    "......#####",
    ".....######",
];

const SIZE_ALL: &[&str] = &[
    "......#......",
    ".....###.....",
    "....#####....",
    "......#......",
    "..#...#...#..",
    ".##...#...##.",
    "#############",
    ".##...#...##.",
    "..#...#...#..",
    "......#......",
    "....#####....",
    ".....###.....",
    "......#......",
];

const UP: &[&str] = &[
    ".....#.....",
    "....###....",
    "...#####...",
    "..#######..",
    ".#########.",
    "###########",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
];

const SMALL_ARROW: &[&str] = &[
    "#", "##", "###", "####", "#####", "######", "#######", "####", "#.##", "...##", "...##",
];

const QUESTION_MARK: &[&str] = &[".###.", "##.##", "...##", "..##.", "..#..", ".....", "..#.."];

/// Draws one role. `turn` is the position of the animation, 0.0..1.0.
pub fn drawing(role: CursorRole, turn: f32) -> PixelDrawing {
    let blank = |x: f32, y: f32| PixelDrawing {
        cells: [[Cell::Empty; CELLS]; CELLS],
        hot: point(x, y),
    };
    let mirrored: Vec<String> = SIZE_NWSE.iter().map(|row| row.chars().rev().collect()).collect();
    let mirrored: Vec<&str> = mirrored.iter().map(String::as_str).collect();
    let mut drawing = match role {
        CursorRole::Arrow => blank(1.5, 1.5).stamp(ARROW, 1, 1),
        CursorRole::Hand => blank(5.0, 1.5).stamp(HAND, 1, 1),
        CursorRole::Text => blank(7.5, 8.0).stamp(TEXT, 5, 1),
        CursorRole::Wait => blank(8.0, 8.0).dots(turn),
        CursorRole::Busy => blank(1.5, 1.5).stamp(SMALL_ARROW, 1, 1).ring(10, 10, turn),
        CursorRole::Cross => blank(7.5, 7.5).stamp(CROSS, 1, 1),
        CursorRole::No => blank(7.5, 7.5).stamp(NO, 1, 1),
        CursorRole::SizeWe => blank(8.0, 7.5).stamp(SIZE_WE, 1, 4),
        CursorRole::SizeNs => blank(8.0, 7.5).stamp(SIZE_WE, 1, 4).transposed(),
        CursorRole::SizeNwse => blank(7.5, 7.5).stamp(SIZE_NWSE, 2, 2),
        CursorRole::SizeNesw => blank(7.5, 7.5).stamp(&mirrored, 2, 2),
        CursorRole::SizeAll => blank(7.5, 7.5).stamp(SIZE_ALL, 1, 1),
        CursorRole::Up => blank(7.5, 1.5).stamp(UP, 2, 1),
        CursorRole::Help => blank(1.5, 1.5).stamp(SMALL_ARROW, 1, 1).stamp(QUESTION_MARK, 10, 8),
    };
    drawing.outline();
    drawing
}

/// Cell `index` of a closed chain in which `bright` neighbours are lit.
fn running_light(index: usize, length: usize, bright: usize, turn: f32) -> Cell {
    let first = (turn * length as f32) as usize;
    if (index + length - first % length) % length < bright {
        Cell::Fill
    } else {
        Cell::Soft
    }
}

impl PixelDrawing {
    /// Position that clicks, on a canvas of `size` pixels.
    pub fn hot(&self, size: u32) -> Point {
        self.hot * (size as f32 / CELLS as f32)
    }

    fn stamp(mut self, bitmap: &[&str], left: usize, top: usize) -> Self {
        for (y, row) in bitmap.iter().enumerate() {
            for (x, symbol) in row.bytes().enumerate() {
                let cell = match symbol {
                    b'#' => Cell::Fill,
                    b'x' => Cell::Ink,
                    _ => continue,
                };
                self.cells[top + y][left + x] = cell;
            }
        }
        self
    }

    /// Eight dots in a circle, two bright ones run around.
    fn dots(mut self, turn: f32) -> Self {
        const DOTS: [(usize, usize); 8] = [(7, 1), (11, 3), (13, 7), (11, 11), (7, 13), (3, 11), (1, 7), (3, 3)];
        for (i, (left, top)) in DOTS.into_iter().enumerate() {
            let cell = running_light(i, DOTS.len(), 2, turn);
            for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                self.cells[top + y][left + x] = cell;
            }
        }
        self
    }

    /// A small circle line with a bright part that runs around.
    fn ring(mut self, left: usize, top: usize, turn: f32) -> Self {
        const RING: [(usize, usize); 12] = [
            (2, 0),
            (3, 0),
            (4, 1),
            (4, 2),
            (4, 3),
            (3, 4),
            (2, 4),
            (1, 4),
            (0, 3),
            (0, 2),
            (0, 1),
            (1, 0),
        ];
        for (i, (x, y)) in RING.into_iter().enumerate() {
            self.cells[top + y][left + x] = running_light(i, RING.len(), 4, turn);
        }
        self
    }

    fn transposed(mut self) -> Self {
        let source = self.cells;
        self.cells = std::array::from_fn(|y| std::array::from_fn(|x| source[x][y]));
        self.hot = point(self.hot.y, self.hot.x);
        self
    }

    /// Surrounds everything with one cell of ink.
    fn outline(&mut self) {
        let source = self.cells;
        let filled = |x: usize, y: usize| matches!(source.get(y).and_then(|row| row.get(x)), Some(Cell::Fill | Cell::Soft));
        for (y, row) in self.cells.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                let neighbours = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)];
                if *cell == Cell::Empty && neighbours.into_iter().any(|(x, y)| filled(x, y)) {
                    *cell = Cell::Ink;
                }
            }
        }
    }

    /// RGBA with straight alpha, top row first.
    pub fn rasterize(&self, size: u32, colors: &Colors) -> Vec<u8> {
        let size = size as usize;
        let cell_at = |pixel: usize| (pixel * 2 + 1) * CELLS / (size * 2);
        let mut rgba = Vec::with_capacity(size * size * 4);
        for y in 0..size {
            for x in 0..size {
                let color = match self.cells[cell_at(y)][cell_at(x)] {
                    Cell::Empty => {
                        rgba.extend([0; 4]);
                        continue;
                    }
                    Cell::Fill => colors.fill,
                    Cell::Soft => colors.soft(),
                    Cell::Ink => colors.ink,
                };
                rgba.extend(color.map(to_byte));
                rgba.push(255);
            }
        }
        rgba
    }
}
