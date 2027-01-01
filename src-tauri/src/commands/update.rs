//! New versions of the app.

use noble_core::update::UpdateState;
use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_hub};
use crate::error::Result;
use crate::update;

#[tauri::command]
pub async fn update_state(app: AppHandle) -> Result<UpdateState> {
    Ok(update::state(&app))
}

#[tauri::command]
pub async fn update_check(app: AppHandle, window: WebviewWindow) -> Result<UpdateState> {
    only_hub(&window)?;
    blocking(move || update::check(&app)).await
}

#[tauri::command]
pub async fn update_install(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    blocking(move || update::install(&app)).await
}
