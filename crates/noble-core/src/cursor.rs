//! Mouse pointers, drawn in code in every size and colour.

mod format;
mod glyphs;
mod pixel;
mod raster;

pub use format::{encode_ani, encode_cur};

use crate::model::{Cursor, CursorShape};
use raster::{Colors, Point, Rgb, GRID};

/// Number of pictures in the animation of [`CursorRole::Wait`] and [`CursorRole::Busy`].
pub const FRAMES: u32 = 16;
/// How long each of them stays, in sixtieths of a second.
const FRAME_JIFFIES: u32 = 4;

const MIN_SIZE: u32 = 16;
/// Largest picture the file format can hold.
const MAX_SIZE: u32 = 256;

/// Situations for which Windows has its own pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CursorRole {
    Arrow,
    Hand,
    Text,
    /// The app does not react.
    Wait,
    /// Something loads in the background, clicking works.
    Busy,
    Cross,
    No,
    SizeNs,
    SizeWe,
    SizeNwse,
    SizeNesw,
    SizeAll,
    Up,
    Help,
}

impl CursorRole {
    pub const ALL: [Self; 14] = [
        Self::Arrow,
        Self::Hand,
        Self::Text,
        Self::Wait,
        Self::Busy,
        Self::Cross,
        Self::No,
        Self::SizeNs,
        Self::SizeWe,
        Self::SizeNwse,
        Self::SizeNesw,
        Self::SizeAll,
        Self::Up,
        Self::Help,
    ];

    /// Name of the value in `HKCU\Control Panel\Cursors`.
    pub fn registry_name(self) -> &'static str {
        match self {
            Self::Arrow => "Arrow",
            Self::Hand => "Hand",
            Self::Text => "IBeam",
            Self::Wait => "Wait",
            Self::Busy => "AppStarting",
            Self::Cross => "Crosshair",
            Self::No => "No",
            Self::SizeNs => "SizeNS",
            Self::SizeWe => "SizeWE",
            Self::SizeNwse => "SizeNWSE",
            Self::SizeNesw => "SizeNESW",
            Self::SizeAll => "SizeAll",
            Self::Up => "UpArrow",
            Self::Help => "Help",
        }
    }

    pub fn is_animated(self) -> bool {
        matches!(self, Self::Wait | Self::Busy)
    }
}

/// A rendered pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorImage {
    /// Straight alpha, top row first.
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// The pixel that clicks.
    pub hot_x: u32,
    pub hot_y: u32,
}

/// Draws one pointer, animated ones in their first position.
///
/// `color_hex` is `#rrggbb`, anything else gives the default colour. `size` is limited to 16..=256 pixels.
/// [`CursorShape::System`] has no drawing of its own and looks like [`CursorShape::Arrow`].
pub fn render(shape: CursorShape, role: CursorRole, color_hex: &str, size: u32) -> CursorImage {
    render_frame(shape, role, color_hex, size, 0)
}

/// Like [`render`], for one of the [`FRAMES`] pictures of an animation.
pub fn render_frame(shape: CursorShape, role: CursorRole, color_hex: &str, size: u32, frame: u32) -> CursorImage {
    let size = size.clamp(MIN_SIZE, MAX_SIZE);
    let colors = Colors::new(parse_color(color_hex));
    let turn = (frame % FRAMES) as f32 / FRAMES as f32;
    let (rgba, hot) = if shape == CursorShape::Pixel {
        let drawing = pixel::drawing(role, turn);
        (drawing.rasterize(size, &colors), drawing.hot(size))
    } else {
        let drawing = glyphs::drawing(shape, role, turn);
        (drawing.rasterize(size, &colors), drawing.hot * (size as f32 / GRID))
    };
    let Point { x, y } = hot;
    CursorImage {
        rgba,
        width: size,
        height: size,
        hot_x: (x as u32).min(size - 1),
        hot_y: (y as u32).min(size - 1),
    }
}

/// Renders the files of a complete cursor scheme as role, file name and contents.
///
/// Every file holds the sizes for the usual display scalings, because Windows picks the closest one.
/// [`CursorShape::System`] gives an empty list: it means that Windows keeps its own pointers.
pub fn build_set(cursor: &Cursor) -> Vec<(CursorRole, String, Vec<u8>)> {
    if cursor.shape == CursorShape::System {
        return Vec::new();
    }
    let base = cursor.size.clamp(24, 96);
    let sizes = [base, base * 5 / 4, base * 3 / 2, base * 2];
    let images = |role, frame| {
        let one = |size| render_frame(cursor.shape, role, &cursor.color, size, frame);
        sizes.map(one).to_vec()
    };
    let file = |role: CursorRole| {
        let name = role.registry_name().to_lowercase();
        if role.is_animated() {
            let frames: Vec<_> = (0..FRAMES).map(|frame| images(role, frame)).collect();
            (role, format!("noble-{name}.ani"), encode_ani(&frames, FRAME_JIFFIES))
        } else {
            (role, format!("noble-{name}.cur"), encode_cur(&images(role, 0)))
        }
    };
    CursorRole::ALL.map(file).to_vec()
}

fn parse_color(hex: &str) -> Rgb {
    let parse = |hex: &str| {
        let digits = hex
            .strip_prefix('#')
            .filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()))?;
        u32::from_str_radix(digits, 16).ok()
    };
    let value = parse(hex).or_else(|| parse(&Cursor::default().color)).unwrap_or(0xff_ffff);
    [16, 8, 0].map(|shift| (value >> shift & 0xff) as f32 / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use CursorShape::*;

    const SHAPES: [CursorShape; 8] = [Arrow, Heart, Star, Paw, Dot, Crosshair, Pixel, Blade];
    const COLOR: &str = "#6ee7c7";

    fn every_cursor(size: u32) -> impl Iterator<Item = (CursorShape, CursorRole, CursorImage)> {
        SHAPES
            .into_iter()
            .flat_map(move |shape| CursorRole::ALL.map(|role| (shape, role, render(shape, role, COLOR, size))))
    }

    fn alpha(image: &CursorImage, x: u32, y: u32) -> u8 {
        image.rgba[((y * image.width + x) * 4 + 3) as usize]
    }

    #[test]
    fn every_cursor_is_drawn_and_not_cut_off() {
        for (shape, role, image) in every_cursor(48) {
            let visible = image.rgba.chunks(4).filter(|p| p[3] > 128).count();
            assert!((150..1700).contains(&visible), "{shape:?} {role:?}: {visible} pixels");
            if shape != Pixel {
                let border = (0..48).flat_map(|i| [(i, 0), (i, 47), (0, i), (47, i)]);
                let touched = border.filter(|(x, y)| alpha(&image, *x, *y) > 40).count();
                assert_eq!(touched, 0, "{shape:?} {role:?} touches the border");
            }
        }
    }

    #[test]
    fn roles_and_styles_differ() {
        let all: Vec<_> = every_cursor(32).collect();
        for (i, (shape, role, image)) in all.iter().enumerate() {
            for (other_shape, other_role, other) in &all[..i] {
                // The forbidden sign is the same in all smooth styles.
                let shared = *role == CursorRole::No && *other_role == CursorRole::No && *shape != Pixel && *other_shape != Pixel;
                assert_eq!(image == other, shared, "{shape:?} {role:?} and {other_shape:?} {other_role:?}");
            }
        }
    }

    #[test]
    fn pointers_click_at_their_tip() {
        for size in [24, 32, 48, 96, 192] {
            for shape in [Arrow, Heart, Star, Paw, Pixel, Blade] {
                for role in [CursorRole::Arrow, CursorRole::Busy, CursorRole::Help] {
                    let image = render(shape, role, COLOR, size);
                    let (x, y) = (image.hot_x, image.hot_y);
                    assert!(
                        alpha(&image, x, y) > 100,
                        "{shape:?} {role:?} {size}: the hot spot is on the drawing"
                    );
                    assert!(x <= size / 8 && y <= size / 8);
                    let outline = size / 8 + 1;
                    let mut beyond = (0..size)
                        .flat_map(|i| (0..size).map(move |j| (i, j)))
                        .filter(|(i, j)| i + j + outline < x + y);
                    assert!(
                        beyond.all(|(i, j)| alpha(&image, i, j) < 100),
                        "{shape:?} {role:?} {size}: nothing lies beyond the tip"
                    );
                }
            }
        }
    }

    #[test]
    fn symmetric_cursors_click_in_their_center() {
        use CursorRole::*;
        for (shape, role, image) in every_cursor(64) {
            let is_centered = matches!(role, Text | Wait | Cross | No | SizeNs | SizeWe | SizeNwse | SizeNesw | SizeAll)
                || (role == Arrow && matches!(shape, Dot | Crosshair));
            if is_centered {
                assert!(image.hot_x.abs_diff(32) <= 2 && image.hot_y.abs_diff(32) <= 2, "{shape:?} {role:?}");
            }
        }
    }

    /// The outline has to be visible where the fill is not, and the other way round.
    #[test]
    fn visible_on_every_background() {
        for color in ["#000000", "#ffffff", "#808080", "#1e2a5a", "#ff0000", "#ffff00", "#6ee7c7"] {
            for (shape, role) in SHAPES.into_iter().flat_map(|s| CursorRole::ALL.map(|r| (s, r))) {
                let image = render(shape, role, color, 32);
                for background in [0.0, 0.18, 0.5, 1.0] {
                    let background = [background; 3];
                    let stands_out = |p: &&[u8]| {
                        let color = [p[0], p[1], p[2]].map(|c| f32::from(c) / 255.0);
                        p[3] > 200 && raster::contrast(color, background) > 2.5
                    };
                    let pixels = image.rgba.chunks(4).filter(stands_out).count();
                    assert!(pixels > 30, "{color} {shape:?} {role:?} on {background:?}: {pixels} pixels");
                }
            }
        }
    }

    #[test]
    fn animations_move_and_everything_else_stands_still() {
        for shape in SHAPES {
            for role in CursorRole::ALL {
                let first = render(shape, role, COLOR, 32);
                assert_eq!(render_frame(shape, role, COLOR, 32, FRAMES), first, "the animation is a loop");
                let moves = (1..FRAMES).any(|frame| render_frame(shape, role, COLOR, 32, frame) != first);
                assert_eq!(moves, role.is_animated(), "{shape:?} {role:?}");
            }
        }
    }

    #[test]
    fn unusable_input_has_a_fallback() {
        let expected = render(Heart, CursorRole::Arrow, &Cursor::default().color, 32);
        for color in [
            "", "#", "red", "#fff", "6ee7c7", "#6ee7c", "#6ee7c70", "#gggggg", "#+12345", "#ü1234",
        ] {
            assert_eq!(render(Heart, CursorRole::Arrow, color, 32), expected, "{color}");
        }
        assert_eq!(render(Heart, CursorRole::Arrow, "#6EE7C7", 32), expected);
        assert_eq!(render(Arrow, CursorRole::Arrow, COLOR, 0).width, 16);
        assert_eq!(render(Pixel, CursorRole::Hand, COLOR, 16).rgba.len(), 16 * 16 * 4);
        assert_eq!(render(Arrow, CursorRole::Arrow, COLOR, u32::MAX).width, 256);
        assert_eq!(
            render(System, CursorRole::Help, COLOR, 32),
            render(Arrow, CursorRole::Help, COLOR, 32)
        );
    }

    #[test]
    fn a_set_has_one_file_per_role() {
        let cursor = Cursor {
            shape: Paw,
            color: COLOR.into(),
            size: 1,
        };
        let set = build_set(&cursor);
        assert_eq!(set.len(), CursorRole::ALL.len());
        for (i, (role, name, bytes)) in set.iter().enumerate() {
            assert!(set[..i].iter().all(|(_, other, _)| other != name));
            if role.is_animated() {
                assert!(name.ends_with(".ani") && bytes.starts_with(b"RIFF"), "{name}");
            } else {
                assert!(name.ends_with(".cur") && bytes.starts_with(&[0, 0, 2, 0, 4, 0, 24, 24]), "{name}");
            }
        }
        assert_eq!(set[2].1, "noble-ibeam.cur");
    }

    #[test]
    fn the_system_style_has_no_files() {
        assert!(build_set(&Cursor::default()).is_empty());
    }
}
