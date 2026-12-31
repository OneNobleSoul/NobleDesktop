//! Quick settings and the notifications of Windows.

use noble_win::notifications::NotificationState;
use noble_win::quick::{PowerAction, QuickState, RadioKind};
use serde::Deserialize;
use tauri::AppHandle;

use super::blocking;
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SettingsPage {
    Network,
    Bluetooth,
    Sound,
    Display,
    Notifications,
    PrivacyNotifications,
}

#[tauri::command]
pub async fn quick_state() -> Result<QuickState> {
    blocking(|| Ok(noble_win::quick::state()?)).await
}

#[tauri::command]
pub async fn radio_set(kind: RadioKind, on: bool) -> Result<()> {
    blocking(move || Ok(noble_win::quick::set_radio(kind, on)?)).await
}

#[tauri::command]
pub async fn brightness_set(level: f32) -> Result<()> {
    blocking(move || Ok(noble_win::quick::set_brightness(level)?)).await
}

#[tauri::command]
pub async fn power_action(action: PowerAction) -> Result<()> {
    blocking(move || Ok(noble_win::quick::power(action)?)).await
}

#[tauri::command]
pub async fn taskbar_peek(_app: AppHandle) -> Result<()> {
    Err(AppError::msg("not ready"))
}

#[tauri::command]
pub async fn open_windows_settings(page: SettingsPage) -> Result<()> {
    Err(AppError::msg(format!("not ready: {page:?}")))
}

#[tauri::command]
pub async fn notifications_state() -> Result<NotificationState> {
    blocking(|| Ok(noble_win::notifications::state()?)).await
}

#[tauri::command]
pub async fn notifications_request() -> Result<NotificationState> {
    blocking(|| {
        noble_win::notifications::request()?;
        Ok(noble_win::notifications::state()?)
    })
    .await
}

#[tauri::command]
pub async fn notifications_clear(ids: Option<Vec<u32>>) -> Result<()> {
    blocking(move || Ok(noble_win::notifications::clear(ids.as_deref())?)).await
}
