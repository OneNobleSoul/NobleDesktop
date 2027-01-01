//! The problem report and errors of our own pages.

use noble_core::CoreError;
use tauri::AppHandle;

use crate::error::Result;

/// Collects the facts and renders them with the end of the log. Never fails, what is missing becomes
/// `unknown`. `renderer` comes from a page: only printable ASCII, at most 200 characters.
#[tauri::command]
pub async fn report_build(app: AppHandle, renderer: String) -> Result<String> {
    let _ = (app, renderer);
    Err(CoreError::not_available().into())
}

/// Asks for a place, `NobleDesktop problem report.txt`, and writes the text there. `None` when cancelled.
/// Error `the text is too long` above 200000 bytes.
#[tauri::command]
pub async fn report_save(app: AppHandle, text: String) -> Result<Option<String>> {
    let _ = (app, text);
    Err(CoreError::not_available().into())
}

/// Logs `script in <view>: <message>`, at most 20 per minute. The view is `[a-z0-9-]` up to 32 characters,
/// the message one line up to 200.
#[tauri::command]
pub async fn ui_error(view: String, message: String) -> Result<()> {
    let _ = (view, message);
    Ok(())
}
