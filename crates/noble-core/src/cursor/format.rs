//! Writers for the Windows cursor formats `.cur` and `.ani`.

use super::CursorImage;

const HEADER_BYTES: usize = 6;
const ENTRY_BYTES: usize = 16;
const BITMAP_HEADER_BYTES: u32 = 40;

/// Writes a cursor with one image per size: 32 bit colour with alpha plus the one bit mask
/// that remote sessions and old programs use.
///
/// Images outside of 1..=256 pixels do not fit into the format and are left out.
pub fn encode_cur(images: &[CursorImage]) -> Vec<u8> {
    let fits = |image: &&CursorImage| {
        let pixels = image.width as usize * image.height as usize;
        (1..=256).contains(&image.width) && (1..=256).contains(&image.height) && image.rgba.len() == pixels * 4
    };
    let images: Vec<_> = images.iter().filter(fits).collect();
    let bitmaps: Vec<_> = images.iter().map(|image| bitmap(image)).collect();

    let mut file = Vec::new();
    push_u16(&mut file, 0);
    push_u16(&mut file, 2); // Type 2 is a cursor, 1 an icon.
    push_u16(&mut file, images.len() as u16);
    let mut offset = HEADER_BYTES + ENTRY_BYTES * images.len();
    for (image, bitmap) in images.iter().zip(&bitmaps) {
        // 256 is stored as 0.
        file.extend([image.width as u8, image.height as u8, 0, 0]);
        push_u16(&mut file, image.hot_x.min(image.width - 1) as u16);
        push_u16(&mut file, image.hot_y.min(image.height - 1) as u16);
        push_u32(&mut file, bitmap.len() as u32);
        push_u32(&mut file, offset as u32);
        offset += bitmap.len();
    }
    bitmaps.iter().for_each(|bitmap| file.extend(bitmap));
    file
}

/// A bitmap as it is stored inside of cursors: colours and mask one after the other, bottom row first.
fn bitmap(image: &CursorImage) -> Vec<u8> {
    let (width, height) = (image.width as usize, image.height as usize);
    // Rows of the mask are padded to 32 bits.
    let mask_row = width.div_ceil(32) * 4;
    let image_bytes = image.rgba.len() + mask_row * height;

    let mut data = Vec::with_capacity(BITMAP_HEADER_BYTES as usize + image_bytes);
    push_u32(&mut data, BITMAP_HEADER_BYTES);
    push_u32(&mut data, image.width);
    push_u32(&mut data, image.height * 2); // Colours and mask together.
    push_u16(&mut data, 1);
    push_u16(&mut data, 32);
    push_u32(&mut data, 0);
    push_u32(&mut data, image_bytes as u32);
    data.extend([0; 16]);

    let rows = || image.rgba.chunks_exact(width * 4).rev();
    for row in rows() {
        data.extend(row.as_chunks().0.iter().flat_map(|[r, g, b, a]| [b, g, r, a]));
    }
    for row in rows() {
        let mut mask = vec![0_u8; mask_row];
        for (x, [_, _, _, alpha]) in row.as_chunks().0.iter().enumerate() {
            if *alpha == 0 {
                mask[x / 8] |= 0x80 >> (x % 8);
            }
        }
        data.extend(mask);
    }
    data
}

/// Writes an animation. Every frame holds the same picture in several sizes and stays
/// for `jiffies` sixtieths of a second.
pub fn encode_ani(frames: &[Vec<CursorImage>], jiffies: u32) -> Vec<u8> {
    const HAS_CURSOR_FRAMES: u32 = 1;
    let count = frames.len() as u32;
    let mut header = Vec::with_capacity(36);
    for value in [36, count, count, 0, 0, 0, 0, jiffies.max(1), HAS_CURSOR_FRAMES] {
        push_u32(&mut header, value);
    }
    let mut list = b"fram".to_vec();
    for frame in frames {
        push_chunk(&mut list, b"icon", &encode_cur(frame));
    }
    let mut content = b"ACON".to_vec();
    push_chunk(&mut content, b"anih", &header);
    push_chunk(&mut content, b"LIST", &list);
    let mut file = Vec::new();
    push_chunk(&mut file, b"RIFF", &content);
    file
}

fn push_chunk(target: &mut Vec<u8>, id: &[u8; 4], data: &[u8]) {
    target.extend(id);
    push_u32(target, data.len() as u32);
    target.extend(data);
    if data.len() % 2 == 1 {
        target.push(0);
    }
}

fn push_u16(target: &mut Vec<u8>, value: u16) {
    target.extend(value.to_le_bytes());
}

fn push_u32(target: &mut Vec<u8>, value: u32) {
    target.extend(value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u16_at(data: &[u8], at: usize) -> usize {
        u16::from_le_bytes(data[at..at + 2].try_into().unwrap()).into()
    }

    fn u32_at(data: &[u8], at: usize) -> usize {
        u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize
    }

    /// Transparent except for one red pixel in the upper left corner.
    fn image(width: u32, height: u32) -> CursorImage {
        let mut rgba = vec![0; (width * height * 4) as usize];
        rgba[..4].copy_from_slice(&[255, 10, 20, 200]);
        CursorImage {
            rgba,
            width,
            height,
            hot_x: 3,
            hot_y: 4,
        }
    }

    #[test]
    fn directory_points_to_the_images() {
        let file = encode_cur(&[image(33, 20), image(256, 256)]);
        assert_eq!((u16_at(&file, 0), u16_at(&file, 2), u16_at(&file, 4)), (0, 2, 2));
        assert_eq!(file[6..10], [33, 20, 0, 0]);
        assert_eq!((u16_at(&file, 10), u16_at(&file, 12)), (3, 4));
        assert_eq!(file[22..24], [0, 0], "256 is stored as 0");
        let (length, offset) = (u32_at(&file, 14), u32_at(&file, 18));
        assert_eq!(offset, 6 + 2 * 16);
        assert_eq!(length, 40 + 33 * 20 * 4 + 8 * 20);
        assert_eq!(u32_at(&file, 22 + 12), offset + length);
        assert_eq!(u32_at(&file, 22 + 12) + u32_at(&file, 22 + 8), file.len());
    }

    #[test]
    fn bitmap_is_bottom_up_bgra_with_mask() {
        let data = bitmap(&image(33, 20));
        assert_eq!((u32_at(&data, 0), u32_at(&data, 4), u32_at(&data, 8)), (40, 33, 40));
        assert_eq!((u16_at(&data, 12), u16_at(&data, 14), u32_at(&data, 16)), (1, 32, 0));
        assert_eq!(u32_at(&data, 20), data.len() - 40);
        let last_row = 40 + 33 * 19 * 4;
        assert_eq!(data[last_row..last_row + 8], [20, 10, 255, 200, 0, 0, 0, 0]);
        let mask = 40 + 33 * 20 * 4;
        assert_eq!(data[mask..mask + 8], [255, 255, 255, 255, 0x80, 0, 0, 0]);
        assert_eq!(data[data.len() - 8..], [0x7f, 255, 255, 255, 0x80, 0, 0, 0]);
    }

    #[test]
    fn images_that_do_not_fit_are_left_out() {
        let mut short = image(16, 16);
        short.rgba.pop();
        let file = encode_cur(&[image(257, 16), short, image(16, 16)]);
        assert_eq!(u16_at(&file, 4), 1);
        assert_eq!(encode_cur(&[]), [0, 0, 2, 0, 0, 0]);
    }

    #[test]
    fn hot_spot_stays_inside() {
        let mut outside = image(16, 16);
        outside.hot_x = 99;
        let file = encode_cur(&[outside]);
        assert_eq!(u16_at(&file, 10), 15);
    }

    #[test]
    fn animation_is_a_valid_riff_file() {
        let frames = vec![vec![image(16, 16)], vec![image(16, 16)], vec![image(16, 16)]];
        let file = encode_ani(&frames, 4);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(u32_at(&file, 4), file.len() - 8);
        assert_eq!(&file[8..16], b"ACONanih");
        assert_eq!(u32_at(&file, 16), 36);
        assert_eq!((u32_at(&file, 20), u32_at(&file, 24), u32_at(&file, 28)), (36, 3, 3));
        assert_eq!((u32_at(&file, 48), u32_at(&file, 52)), (4, 1));
        assert_eq!(&file[56..60], b"LIST");
        assert_eq!(u32_at(&file, 60), file.len() - 64);
        assert_eq!(&file[64..68], b"fram");
        let expected = encode_cur(&frames[0]);
        let mut at = 68;
        for _ in 0..3 {
            assert_eq!(&file[at..at + 4], b"icon");
            let length = u32_at(&file, at + 4);
            assert_eq!(file[at + 8..at + 8 + length], expected);
            at += 8 + length + length % 2;
        }
        assert_eq!(at, file.len());
    }

    #[test]
    fn chunks_have_an_even_length() {
        let mut data = Vec::new();
        push_chunk(&mut data, b"test", &[1, 2, 3]);
        assert_eq!(data, b"test\x03\0\0\0\x01\x02\x03\0");
    }
}
