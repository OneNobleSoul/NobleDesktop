//! Pictures of the screen, selecting an area on it, and leaving own windows out of such pictures.

use crate::monitors::Rect;
use crate::Result;

/// First build of Windows that can leave a window out of captures. Older ones would show it black.
const FIRST_BUILD: u32 = 19_041;

/// Pixels as Windows has them: blue, green, red and an unused byte, from top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// What the user has selected.
#[derive(Debug, Clone, PartialEq)]
pub struct Picked {
    /// On the virtual screen.
    pub area: Rect,
    /// Of the monitor in the middle of the area.
    pub scale: f64,
    pub picture: Picture,
}

/// Takes a picture of an area of the virtual screen, at most 200 million pixels.
pub fn grab(area: Rect) -> Result<Picture> {
    imp::grab(area)
}

/// Freezes the screen and lets the user drag a frame, with the mouse or the keyboard. `hint` is shown
/// at the top of the monitor with the pointer. Blocks the calling thread, which must not be the one of
/// the windows. `None` when it was cancelled: Esc, right click, lost focus, a minute without input
/// or [`close_picker`]. Error while another one is open.
pub fn pick(hint: &str) -> Result<Option<Picked>> {
    imp::pick(hint)
}

/// Cancels an open [`pick`]. False when there is none.
pub fn close_picker() -> bool {
    imp::close_picker()
}

/// Leaves a window of our own out of screenshots, recordings and shared screens, or shows it again.
/// Does nothing when it is right already. Reads the result back, and an error means that the window
/// would be visible. Only works for top-level windows, and only reliably for visible ones.
pub fn hide_from_capture(hwnd: isize, on: bool) -> Result<()> {
    imp::hide_from_capture(hwnd, on)
}

/// Whether Windows leaves the window out right now.
pub fn is_hidden_from_capture(hwnd: isize) -> bool {
    imp::is_hidden_from_capture(hwnd)
}

/// False on Windows before version 2004 and on other systems.
pub fn can_hide_from_capture() -> bool {
    crate::system::os_build() >= FIRST_BUILD
}

#[cfg(windows)]
mod imp {
    use super::{Picked, Picture, Rect, Result};
    use noble_core::CoreError;

    pub fn grab(_area: Rect) -> Result<Picture> {
        Err(CoreError::not_available().into())
    }

    pub fn pick(_hint: &str) -> Result<Option<Picked>> {
        Err(CoreError::not_available().into())
    }

    pub fn close_picker() -> bool {
        false
    }

    pub fn hide_from_capture(_hwnd: isize, on: bool) -> Result<()> {
        if on {
            return Err(CoreError::not_available().into());
        }
        Ok(())
    }

    pub fn is_hidden_from_capture(_hwnd: isize) -> bool {
        false
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Picked, Picture, Rect, Result};
    use crate::WinError;

    pub fn grab(_area: Rect) -> Result<Picture> {
        Err(WinError::Unsupported)
    }

    pub fn pick(_hint: &str) -> Result<Option<Picked>> {
        Err(WinError::Unsupported)
    }

    pub fn close_picker() -> bool {
        false
    }

    pub fn hide_from_capture(_hwnd: isize, _on: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn is_hidden_from_capture(_hwnd: isize) -> bool {
        false
    }
}
