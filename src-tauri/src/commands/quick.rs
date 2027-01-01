//! Quick settings and the notifications of Windows.

use noble_win::notifications::NotificationState;
use noble_win::quick::{PowerAction, QuickState, RadioKind};
use serde::Deserialize;
use tauri::AppHandle;

use super::blocking;
use crate::error::Result;
use crate::quick;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SettingsPage {
    Network,
    Bluetooth,
    Sound,
    Display,
    Notifications,
    PrivacyNotifications,
    Language,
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
pub async fn taskbar_peek(app: AppHandle) -> Result<()> {
    blocking(move || quick::peek(&app)).await
}

#[tauri::command]
pub async fn open_windows_settings(page: SettingsPage) -> Result<()> {
    let name = match page {
        SettingsPage::Network => "network-wifi",
        SettingsPage::Bluetooth => "bluetooth",
        SettingsPage::Sound => "sound",
        SettingsPage::Display => "display",
        SettingsPage::Notifications => "notifications",
        SettingsPage::PrivacyNotifications => "privacy-notifications",
        SettingsPage::Language => "regionlanguage",
    };
    blocking(move || Ok(noble_win::apps::open_settings(name)?)).await
}

#[tauri::command]
pub async fn notifications_state(app: AppHandle) -> Result<NotificationState> {
    blocking(move || quick::notifications(&app)).await
}

#[tauri::command]
pub async fn notifications_request(app: AppHandle) -> Result<NotificationState> {
    blocking(move || quick::request_notifications(&app)).await
}

#[tauri::command]
pub async fn notifications_clear(app: AppHandle, ids: Option<Vec<u32>>) -> Result<()> {
    blocking(move || quick::clear_notifications(&app, ids.as_deref())).await
}
