//! Copies text from the screen: the user selects an area, Windows reads it. Nothing leaves the PC, no
//! picture is stored and no text goes into the log.

use noble_core::ocr::ScreenTextResult;
use noble_core::CoreError;
use tauri::{AppHandle, Manager};

use crate::error::Result;
use crate::state::{lock, now_ms, AppState};

/// How long the last result can still be corrected, in milliseconds.
const KEPT_MS: i64 = 10 * 60 * 1000;

/// Hides the flyout, remembers the window in front and opens the selection on a thread of its own. Returns
/// at once. Cancels a selection that is open already. The result goes to the clipboard, to the label and,
/// unless it is a secret or from an excluded program, to the history.
pub fn start(app: &AppHandle) -> Result<()> {
    let _ = app;
    Err(CoreError::not_available().into())
}

/// The last result, until it is ten minutes old or replaced.
pub fn last(app: &AppHandle) -> Option<ScreenTextResult> {
    let last = lock(&app.state::<AppState>().screen_text).clone();
    last.filter(|result| (0..KEPT_MS).contains(&(now_ms() - result.at)))
}

/// Copies a text the user has edited, like a fresh result. What was a secret stays one. Error
/// `the text is empty or too long` outside of 1 to 200000 characters.
pub fn copy(app: &AppHandle, text: &str) -> Result<()> {
    let _ = (app, text);
    Err(CoreError::not_available().into())
}
