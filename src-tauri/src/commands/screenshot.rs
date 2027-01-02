#![allow(dead_code)] // stub: P6
//! Screenshots and the windows to edit them.

use serde::Serialize;
use tauri::ipc::Request;
use tauri::{AppHandle, WebviewWindow};

use super::{only_in, only_shot};
use crate::error::{AppError, Result};
use crate::windows::{FLYOUT, HUB};

#[derive(Debug, Serialize)]
pub struct ShotInfo {
    /// Only works in the window of this picture.
    pub url: String,
    pub width: u32,
    pub height: u32,
    /// Of its monitor.
    pub scale: f64,
}

fn gone<T>() -> Result<T> {
    Err(AppError::msg("the picture is gone"))
}

/// Cancels a selection that is open already.
#[tauri::command]
pub async fn screenshot(window: WebviewWindow, app: AppHandle) -> Result<()> {
    only_in(&window, &[HUB, FLYOUT])?;
    crate::screenshot::start(&app)
}

#[tauri::command]
pub async fn shot_open(window: WebviewWindow) -> Result<ShotInfo> {
    only_shot(&window)?;
    gone()
}

/// The body is a PNG.
#[tauri::command]
pub async fn shot_copy(window: WebviewWindow, _request: Request<'_>) -> Result<()> {
    only_shot(&window)?;
    gone()
}

/// The body is a PNG. Returns the path of the file.
#[tauri::command]
pub async fn shot_save(window: WebviewWindow, _request: Request<'_>) -> Result<String> {
    only_shot(&window)?;
    gone()
}

/// Whether changes would be lost. Also the answer to `shot:ask`.
#[tauri::command]
pub async fn shot_unsaved(window: WebviewWindow, on: bool) -> Result<()> {
    only_shot(&window)?;
    let _ = on;
    Ok(())
}
