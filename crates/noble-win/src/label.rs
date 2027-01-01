//! A short notice on the screen that never takes the focus and is left out of captures.

use crate::monitors::Rect;
use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Gone after 3 seconds.
    Normal,
    /// Gone after 8 seconds.
    Warning,
}

/// Runs on the thread of the label when it is clicked.
pub type OnClick = Box<dyn Fn() + Send>;

/// Shows `text` with a smaller line `detail`, which may be empty. Replaces the label before. Stands next
/// to `near` inside of the work area, or at the top of the monitor with the pointer.
pub fn show(text: &str, detail: &str, near: Option<Rect>, tone: Tone, on_click: Option<OnClick>) -> Result<()> {
    imp::show(text, detail, near, tone, on_click)
}

/// Takes the label away, if there is one.
pub fn hide() {
    imp::hide();
}

#[cfg(windows)]
mod imp {
    use super::{OnClick, Rect, Result, Tone};
    use noble_core::CoreError;

    pub fn show(_text: &str, _detail: &str, _near: Option<Rect>, _tone: Tone, _on_click: Option<OnClick>) -> Result<()> {
        Err(CoreError::not_available().into())
    }

    pub fn hide() {}
}

#[cfg(not(windows))]
mod imp {
    use super::{OnClick, Rect, Result, Tone};
    use crate::WinError;

    pub fn show(_text: &str, _detail: &str, _near: Option<Rect>, _tone: Tone, _on_click: Option<OnClick>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn hide() {}
}
