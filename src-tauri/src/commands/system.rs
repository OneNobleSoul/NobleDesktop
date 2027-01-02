use noble_core::focus::FocusState;
use noble_core::model::FocusMode;
use noble_win::audio::AudioState;
use noble_win::media::MediaState;
use noble_win::stats::{Sampler, SystemStats};
use tauri::{AppHandle, Emitter, State, WebviewWindow};

use super::blocking;
use crate::actions::{self, TurboState};
use crate::beside;
use crate::blocker::{self, BlockerState};
use crate::error::Result;
use crate::services;
use crate::state::{lock, now_ms, AppState};
use crate::windows::HUB;

#[tauri::command]
pub async fn audio_state(app: AppHandle, window: WebviewWindow) -> Result<AudioState> {
    // The hub only offers programs to choose from, and a game is none of them.
    if beside::is_view(window.label()) || window.label() == HUB {
        return blocking(move || beside::audio(&app)).await;
    }
    blocking(|| Ok(noble_win::audio::state()?)).await
}

#[tauri::command]
pub async fn audio_set_master(volume: Option<f32>, muted: Option<bool>) -> Result<()> {
    blocking(move || Ok(noble_win::audio::set_master(volume, muted)?)).await
}

#[tauri::command]
pub async fn audio_set_session(id: String, volume: Option<f32>, muted: Option<bool>) -> Result<()> {
    blocking(move || Ok(noble_win::audio::set_session(&id, volume, muted)?)).await
}

#[tauri::command]
pub async fn media_state() -> Result<MediaState> {
    blocking(|| Ok(noble_win::media::state(None)?)).await
}

#[tauri::command]
pub async fn media_control(action: noble_win::media::MediaAction) -> Result<()> {
    blocking(move || Ok(noble_win::media::control(action)?)).await
}

/// First values for a widget. Rates need two measurements and follow with the `stats` event.
#[tauri::command]
pub async fn stats_get() -> Result<SystemStats> {
    blocking(|| Ok(Sampler::new().sample())).await
}

#[tauri::command]
pub async fn focus_state(app: AppHandle) -> Result<FocusState> {
    Ok(services::focus_state(&app))
}

#[tauri::command]
pub async fn focus_start(app: AppHandle, mode: FocusMode, label: String) -> Result<FocusState> {
    Ok(services::start_focus(&app, mode, &label))
}

#[tauri::command]
pub async fn focus_toggle(app: AppHandle) -> Result<FocusState> {
    actions::toggle_focus(&app);
    Ok(services::focus_state(&app))
}

#[tauri::command]
pub async fn focus_skip(app: AppHandle, state: State<'_, AppState>) -> Result<FocusState> {
    lock(&state.focus).skip(now_ms());
    services::focus_changed(&app);
    Ok(services::focus_state(&app))
}

#[tauri::command]
pub async fn focus_stop(app: AppHandle, state: State<'_, AppState>) -> Result<FocusState> {
    lock(&state.focus).stop();
    services::focus_changed(&app);
    Ok(services::focus_state(&app))
}

#[tauri::command]
pub async fn guard_dismiss(app: AppHandle, state: State<'_, AppState>, minutes: u32) -> Result<()> {
    lock(&state.guard).dismiss(minutes.min(240), now_ms());
    app.emit("guard:clear", ())?;
    Ok(())
}

#[tauri::command]
pub async fn blocker_state(app: AppHandle) -> Result<BlockerState> {
    blocking(move || blocker::state(&app)).await
}

#[tauri::command]
pub async fn blocker_apply(app: AppHandle, domains: Vec<String>) -> Result<BlockerState> {
    blocking(move || blocker::apply(&app, &domains)).await
}

#[tauri::command]
pub async fn turbo_state(app: AppHandle) -> Result<TurboState> {
    Ok(actions::turbo_state(&app))
}

#[tauri::command]
pub async fn turbo_set(app: AppHandle, on: bool) -> Result<TurboState> {
    blocking(move || {
        actions::set_turbo(&app, on, false);
        crate::worker::drain(&app, std::time::Duration::from_secs(3));
        Ok(actions::turbo_state(&app))
    })
    .await
}
