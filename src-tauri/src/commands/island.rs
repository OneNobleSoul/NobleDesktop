//! Island: microphone, calls and the position in a song.

use noble_win::audio::CallState;
use tauri::AppHandle;

use super::blocking;
use crate::error::Result;
use crate::island;

#[tauri::command]
pub async fn media_seek(position_ms: i64) -> Result<()> {
    blocking(move || Ok(noble_win::media::seek(position_ms)?)).await
}

#[tauri::command]
pub async fn mic_set(app: AppHandle, volume: Option<f32>, muted: Option<bool>) -> Result<()> {
    blocking(move || {
        noble_win::audio::set_mic(volume, muted)?;
        if muted.is_some() {
            // The island shows the mute as well.
            let _ = island::look(&app);
        }
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn call_state(app: AppHandle) -> Result<CallState> {
    blocking(move || island::look(&app)).await
}

#[tauri::command]
pub async fn call_mute(app: AppHandle, muted: bool) -> Result<()> {
    blocking(move || island::set_mute(&app, muted)).await
}
