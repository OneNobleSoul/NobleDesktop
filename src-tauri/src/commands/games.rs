//! Games and the time played.

use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_hub};
use crate::beside::{self, BesideState};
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

/// The view for a second screen may also close itself.
fn only_beside(window: &WebviewWindow) -> Result<()> {
    if beside::is_view(window.label()) {
        return Ok(());
    }
    only_hub(window)
}

#[tauri::command]
pub async fn beside_state(app: AppHandle, window: WebviewWindow) -> Result<BesideState> {
    only_beside(&window)?;
    Ok(beside::state(&app))
}

/// Opens or closes it within half a second. The event `beside` tells when.
#[tauri::command]
pub async fn beside_show(app: AppHandle, window: WebviewWindow, on: bool) -> Result<()> {
    only_beside(&window)?;
    beside::show(&app, on);
    Ok(())
}
