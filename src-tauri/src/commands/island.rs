//! Island: microphone, calls and the position in a song.

use noble_win::audio::CallState;

use super::blocking;
use crate::error::Result;

#[tauri::command]
pub async fn media_seek(position_ms: i64) -> Result<()> {
    blocking(move || Ok(noble_win::media::seek(position_ms)?)).await
}

#[tauri::command]
pub async fn mic_set(volume: Option<f32>, muted: Option<bool>) -> Result<()> {
    blocking(move || Ok(noble_win::audio::set_mic(volume, muted)?)).await
}

#[tauri::command]
pub async fn call_state() -> Result<CallState> {
    blocking(|| Ok(noble_win::audio::call()?)).await
}
