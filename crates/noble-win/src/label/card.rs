//! Draws a short text with smaller lines below it, white on a dark card.

use crate::monitors::Rect;
use crate::Result;
use windows::core::{w, Error, PCWSTR};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateFontW, DeleteDC, DeleteObject, DrawTextW, FillRect, GetStockObject, SelectObject, SetBkMode, SetDCBrushColor,
    SetTextColor, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DC_BRUSH, DEFAULT_CHARSET, DRAW_TEXT_FORMAT, DT_CALCRECT, DT_END_ELLIPSIS,
    DT_NOPREFIX, DT_SINGLELINE, DT_WORDBREAK, HBRUSH, HDC, HFONT, OUT_DEFAULT_PRECIS, TRANSPARENT,
};

const FONT: PCWSTR = w!("Segoe UI");
const PAPER: COLORREF = rgb(24, 27, 39);
const TEXT: COLORREF = rgb(255, 255, 255);
const DETAIL: COLORREF = rgb(184, 190, 210);
const WARNING: COLORREF = rgb(255, 184, 77);

/// Sizes for a scale of 100 %.
const MAX_WIDTH: f64 = 420.0;
const PADDING: (f64, f64) = (18.0, 12.0);
const STRIPE: f64 = 4.0;
/// Between two lines.
const LEADING: f64 = 2.0;

pub struct Card<'a> {
    pub text: &'a str,
    /// Each line is cut off when it is too long. Empty for none.
    pub detail: &'a str,
    pub is_warning: bool,
    pub scale: f64,
}

impl Card<'_> {
    /// Width and height for at most this much space.
    pub fn size(&self, space: i32) -> Result<(i32, i32)> {
        let canvas = Canvas::new()?;
        let ((px, py), stripe) = (self.padding(), self.stripe());
        let room = (self.px(MAX_WIDTH).min(space - 2 * px) - 2 * px - stripe).max(1);
        let lines: Vec<_> = self.lines().iter().map(|line| line.measure(canvas.0, room)).collect();
        let width = lines.iter().map(|(w, _)| *w).max().unwrap_or_default();
        let height: i32 = lines.iter().map(|(_, h)| *h + self.px(LEADING)).sum();
        Ok((width + 2 * px + stripe, height - self.px(LEADING) + 2 * py))
    }

    /// Fills the area, which has the size from above.
    pub fn draw(&self, dc: HDC, area: Rect) {
        let ((px, py), stripe) = (self.padding(), self.stripe());
        fill(dc, area, PAPER);
        fill(dc, Rect::new(area.x, area.y, stripe, area.h), WARNING);
        let mut rest = Rect::new(area.x + stripe + px, area.y + py, area.w - 2 * px - stripe, area.h - 2 * py);
        for line in self.lines() {
            let (_, height) = line.measure(dc, rest.w);
            line.draw(dc, rest);
            rest.y += height + self.px(LEADING);
        }
    }

    fn lines(&self) -> Vec<Line<'_>> {
        let line = |text, size, weight, colour, format| Line {
            text,
            font: Font::new(self.px(size), weight),
            colour,
            format: format | DT_NOPREFIX,
        };
        let mut lines = vec![line(self.text, 15.0, 600, TEXT, DT_WORDBREAK)];
        let details = self.detail.lines().filter(|detail| !detail.is_empty());
        lines.extend(details.map(|detail| line(detail, 13.0, 400, DETAIL, DT_SINGLELINE | DT_END_ELLIPSIS)));
        lines
    }

    fn px(&self, css: f64) -> i32 {
        (css * self.scale).round() as i32
    }

    fn padding(&self) -> (i32, i32) {
        (self.px(PADDING.0), self.px(PADDING.1))
    }

    fn stripe(&self) -> i32 {
        if self.is_warning {
            self.px(STRIPE)
        } else {
            0
        }
    }
}

struct Line<'a> {
    text: &'a str,
    font: Font,
    colour: COLORREF,
    format: DRAW_TEXT_FORMAT,
}

impl Line<'_> {
    fn measure(&self, dc: HDC, width: i32) -> (i32, i32) {
        let size = self.write(dc, Rect::new(0, 0, width, 0), self.format | DT_CALCRECT);
        (size.w.min(width), size.h)
    }

    fn draw(&self, dc: HDC, area: Rect) {
        self.write(dc, area, self.format);
    }

    fn write(&self, dc: HDC, area: Rect, format: DRAW_TEXT_FORMAT) -> Rect {
        let mut text: Vec<u16> = self.text.encode_utf16().collect();
        let mut area: RECT = area.into();
        // SAFETY: the buffers are valid for the calls. Without `DT_MODIFYSTRING` the text stays as long as it is.
        // The font is taken out again before it is deleted.
        unsafe {
            let before = SelectObject(dc, self.font.0.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, self.colour);
            DrawTextW(dc, &mut text, &mut area, format);
            SelectObject(dc, before);
        }
        area.into()
    }
}

struct Font(HFONT);

impl Font {
    fn new(height: i32, weight: i32) -> Self {
        // SAFETY: the name is static. A negative height is the size of the letters without the space above.
        Self(unsafe {
            CreateFontW(
                -height,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                FONT,
            )
        })
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: created above and selected nowhere.
        let _ = unsafe { DeleteObject(self.0.into()) };
    }
}

/// Only for measuring.
struct Canvas(HDC);

impl Canvas {
    fn new() -> Result<Self> {
        // SAFETY: without another one it fits the screen.
        let dc = unsafe { CreateCompatibleDC(None) };
        if dc.is_invalid() {
            return Err(crate::WinError::api("CreateCompatibleDC")(Error::from_thread()));
        }
        Ok(Self(dc))
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: created above.
        let _ = unsafe { DeleteDC(self.0) };
    }
}

fn fill(dc: HDC, area: Rect, colour: COLORREF) {
    // SAFETY: the brush belongs to Windows, and the rectangle is valid for the duration of the call.
    unsafe {
        SetDCBrushColor(dc, colour);
        FillRect(dc, &area.into(), HBRUSH(GetStockObject(DC_BRUSH).0));
    }
}

const fn rgb(r: u32, g: u32, b: u32) -> COLORREF {
    COLORREF(r | g << 8 | b << 16)
}
