#![allow(dead_code)] // stub: P6
//! Selecting an area of the screen, for the text on it and for its picture. Only one can be open.

use tauri::AppHandle;

use crate::error::Result;

/// Ends with the selection, however that ends.
pub struct Selecting(());

/// `None` when a selection was open. That one is cancelled.
/// Errors: `a game fills the screen`.
pub fn begin(_app: &AppHandle) -> Result<Option<Selecting>> {
    Ok(None)
}
