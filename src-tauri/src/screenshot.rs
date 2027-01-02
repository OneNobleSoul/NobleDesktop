#![allow(dead_code)] // stub: P6
//! Pictures of the screen: the user selects an area and draws on it in a window of its own. A picture only
//! lives in memory until the user copies or saves it.

use std::path::PathBuf;
use std::sync::Arc;

use tauri::{AppHandle, Manager, Window};

use crate::beside;
use crate::discreet::{self, LeftOut};
use crate::error::Result;
use crate::state::{lock, AppState};
use crate::windows::{is_dock, is_shot, ISLAND};

/// The picture of an editor window.
pub struct Shot {
    /// Part of its address.
    pub id: String,
    pub bmp: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
    /// Of its monitor.
    pub scale: f64,
    /// Written by this editor. The next save replaces it.
    pub file: Option<PathBuf>,
    pub unsaved: bool,
    /// The page was asked about the picture and has not answered yet.
    pub asked: bool,
}

/// Opens the selection on a thread of its own and returns at once. Cancels a selection that is open already.
pub fn start(_app: &AppHandle) -> Result<()> {
    Ok(())
}

/// Whether this editor may close now. Otherwise its page asks the user about the picture.
pub fn closes(_window: &Window) -> bool {
    true
}

/// True when a picture would be lost. Its editor comes to the front and asks.
pub fn has_unsaved(_app: &AppHandle) -> bool {
    false
}

/// An editor has closed. Frees its picture.
pub fn closed(app: &AppHandle, label: &str) {
    lock(&app.state::<AppState>().shots).remove(label);
}

/// What lies above the programs is not part of the picture, unless the user wants it. An editor never is.
fn clear_view(app: &AppHandle) -> LeftOut {
    let keep_own = app.state::<AppState>().settings().screenshot.keep_own;
    discreet::leave_out(app, |label| is_shot(label) || !keep_own && is_extra(label))
}

fn is_extra(label: &str) -> bool {
    label == ISLAND || is_dock(label) || beside::is_view(label) || label.starts_with("overlay-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desktop_and_the_hub_stay_on_the_picture() {
        let gone = ["dock-1", "island", "overlay-0", "beside-1"];
        let kept = ["hub", "flyout", "wallpaper-0", "desk-0", "den-0", "message-own-1"];
        assert_eq!(gone.map(is_extra), [true; 4]);
        assert_eq!(kept.map(is_extra), [false; 6]);
    }
}
