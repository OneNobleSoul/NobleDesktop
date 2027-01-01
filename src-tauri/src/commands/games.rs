//! Games and the time played.

use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_hub};
use crate::error::Result;
use crate::games::{self, GamesState};

#[tauri::command]
pub async fn games_state(app: AppHandle) -> Result<GamesState> {
    Ok(games::state(&app))
}

#[tauri::command]
pub async fn games_programs(window: WebviewWindow) -> Result<Vec<String>> {
    only_hub(&window)?;
    blocking(|| Ok(games::programs())).await
}

#[tauri::command]
pub async fn games_forget(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    blocking(move || games::forget(&app)).await
}
