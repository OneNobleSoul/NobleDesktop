//! Discreet mode.

use std::time::Duration;

use noble_core::model::{DiscreetState, ScreenPicture};
use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_hub, only_in};
use crate::error::Result;
use crate::windows::{FLYOUT, HUB, ISLAND};
use crate::{discreet, worker};

/// Longest wait for the windows.
const PATIENCE: Duration = Duration::from_secs(3);

#[tauri::command]
pub async fn discreet_state(app: AppHandle) -> Result<DiscreetState> {
    blocking(move || Ok(discreet::state(&app))).await
}

#[tauri::command]
pub async fn discreet_set(app: AppHandle, window: WebviewWindow, on: bool) -> Result<DiscreetState> {
    only_in(&window, &[HUB, FLYOUT, ISLAND])?;
    blocking(move || {
        discreet::set(&app, on)?;
        // So the answer is what has come of it.
        worker::drain(&app, PATIENCE);
        Ok(discreet::state(&app))
    })
    .await
}

#[tauri::command]
pub async fn discreet_preview(window: WebviewWindow) -> Result<ScreenPicture> {
    only_hub(&window)?;
    blocking(move || discreet::preview(&window)).await
}
