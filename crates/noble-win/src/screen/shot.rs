//! A picture of the screen in memory that Windows can draw on and from.

use super::Picture;
use crate::monitors::Rect;
use crate::{Result, WinError};
use windows::core::Error;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, GetDC, ReleaseDC, SelectObject, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
};
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

/// This thread measures in physical pixels as long as the value lives.
pub struct PhysicalPixels(DPI_AWARENESS_CONTEXT);

impl PhysicalPixels {
    pub fn new() -> Self {
        // SAFETY: takes a constant and returns what was set before.
        Self(unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) })
    }
}

impl Drop for PhysicalPixels {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: Windows returned this value to this thread.
            unsafe { SetThreadDpiAwarenessContext(self.0) };
        }
    }
}

struct ScreenDc(HDC);

impl Drop for ScreenDc {
    fn drop(&mut self) {
        // SAFETY: matches the `GetDC` in `Shot::take`.
        unsafe { ReleaseDC(None, self.0) };
    }
}

/// 32 bit for each pixel, from top to bottom.
pub struct Shot {
    area: Rect,
    dc: HDC,
    bitmap: HBITMAP,
    /// What was selected before, Windows wants it back.
    previous: HGDIOBJ,
    bits: *mut u8,
}

impl Shot {
    /// The screen as it is right now.
    pub fn take(area: Rect) -> Result<Self> {
        let _pixels = PhysicalPixels::new();
        let shot = Self::blank(area)?;
        // SAFETY: `None` means the whole screen.
        let screen = ScreenDc(unsafe { GetDC(None) });
        // SAFETY: both are valid, and Windows cuts off what reaches beyond the screen.
        unsafe { BitBlt(shot.dc, 0, 0, area.w, area.h, Some(screen.0), area.x, area.y, SRCCOPY) }.map_err(WinError::api("BitBlt"))?;
        Ok(shot)
    }

    /// The same picture with this part of its brightness, of 256.
    pub fn dimmed(&self, brightness: u16) -> Result<Self> {
        let mut shot = Self::blank(self.area)?;
        let source = self.pixels();
        for (to, from) in shot.pixels_mut().iter_mut().zip(source) {
            *to = (u16::from(*from) * brightness / 256) as u8;
        }
        Ok(shot)
    }

    /// Black, or at least it has to be painted before use.
    pub fn blank(area: Rect) -> Result<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: area.w,
                // Negative means from top to bottom.
                biHeight: -area.h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: without another one it fits the screen.
        let dc = unsafe { CreateCompatibleDC(None) };
        if dc.is_invalid() {
            return Err(WinError::api("CreateCompatibleDC")(Error::from_thread()));
        }
        let mut bits = std::ptr::null_mut();
        // SAFETY: the header describes the bitmap, and `bits` is valid for the duration of the call.
        let bitmap = unsafe { CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) };
        let bitmap = bitmap.map_err(|error| {
            // SAFETY: created above and used by nobody.
            let _ = unsafe { DeleteDC(dc) };
            WinError::api("CreateDIBSection")(error)
        })?;
        Ok(Self {
            area,
            dc,
            bitmap,
            // SAFETY: both were created above.
            previous: unsafe { SelectObject(dc, bitmap.into()) },
            bits: bits.cast(),
        })
    }

    /// For drawing, from the top left corner of the area.
    pub fn dc(&self) -> HDC {
        self.dc
    }

    /// A part of it. What lies outside is black.
    pub fn picture(&self, part: Rect) -> Picture {
        let (width, height) = (part.w.max(0) as usize, part.h.max(0) as usize);
        let mut bgra = vec![0; width * height * 4];
        let from = (part.x.max(self.area.x), part.y.max(self.area.y));
        let to = (part.right().min(self.area.right()), part.bottom().min(self.area.bottom()));
        let pixels = self.pixels();
        let length = (to.0 - from.0).max(0) as usize * 4;
        for y in from.1..to.1 {
            let source = ((y - self.area.y) as usize * self.area.w as usize + (from.0 - self.area.x) as usize) * 4;
            let target = ((y - part.y) as usize * width + (from.0 - part.x) as usize) * 4;
            if let (Some(to), Some(from)) = (bgra.get_mut(target..target + length), pixels.get(source..source + length)) {
                to.copy_from_slice(from);
            }
        }
        // Windows leaves the fourth byte empty, which others take for invisible.
        bgra.iter_mut().skip(3).step_by(4).for_each(|alpha| *alpha = 255);
        Picture {
            width: width as u32,
            height: height as u32,
            bgra,
        }
    }

    fn len(&self) -> usize {
        self.area.w as usize * self.area.h as usize * 4
    }

    fn pixels(&self) -> &[u8] {
        // SAFETY: Windows may still be drawing. Afterwards the memory of the bitmap has this size and lives as long as it.
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts(self.bits, self.len())
        }
    }

    fn pixels_mut(&mut self) -> &mut [u8] {
        // SAFETY: as above, and nobody else has access.
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, self.len())
        }
    }
}

impl Drop for Shot {
    fn drop(&mut self) {
        // SAFETY: both were created in `blank`. A bitmap can only be deleted once it is not selected any more.
        unsafe {
            SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
