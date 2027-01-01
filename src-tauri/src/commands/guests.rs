//! Widgets from other people.

use std::path::PathBuf;

use noble_core::guests::{GuestList, GuestOffer, GuestStop, GuestWidget};
use serde_json::Value;
use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_hub};
use crate::error::Result;
use crate::guests;

#[tauri::command]
pub async fn list_guests(app: AppHandle) -> Result<GuestList> {
    // The first time all packages are read.
    blocking(move || Ok(guests::list(&app))).await
}

#[tauri::command]
pub async fn open_guest(app: AppHandle, window: WebviewWindow, path: Option<PathBuf>, folder: Option<bool>) -> Result<Option<GuestOffer>> {
    only_hub(&window)?;
    blocking(move || guests::open(&app, path, folder.unwrap_or(false))).await
}

#[tauri::command]
pub async fn install_guest(app: AppHandle, window: WebviewWindow, token: String) -> Result<GuestWidget> {
    only_hub(&window)?;
    blocking(move || guests::install(&app, &token)).await
}

#[tauri::command]
pub async fn reload_guest(app: AppHandle, window: WebviewWindow, id: String) -> Result<GuestWidget> {
    only_hub(&window)?;
    blocking(move || guests::reload(&app, &id)).await
}

#[tauri::command]
pub async fn remove_guest(app: AppHandle, window: WebviewWindow, id: String) -> Result<()> {
    only_hub(&window)?;
    blocking(move || guests::remove(&app, &id)).await
}

#[tauri::command]
pub async fn export_guest(app: AppHandle, window: WebviewWindow, id: String) -> Result<Option<String>> {
    only_hub(&window)?;
    blocking(move || guests::export(&app, &id)).await
}

#[tauri::command]
pub async fn guest_preview(app: AppHandle, id: String) -> Result<Option<String>> {
    blocking(move || Ok(guests::preview(&app, &id))).await
}

#[tauri::command]
pub async fn guest_data(app: AppHandle, id: String) -> Result<Value> {
    blocking(move || guests::data(&app, &id)).await
}

#[tauri::command]
pub async fn save_guest_data(app: AppHandle, id: String, instance: String, value: Value) -> Result<()> {
    blocking(move || guests::save_data(&app, &id, &instance, &value)).await
}

#[tauri::command]
pub async fn guest_stopped(app: AppHandle, id: String, reason: GuestStop) -> Result<()> {
    blocking(move || {
        guests::stopped(&app, &id, reason);
        Ok(())
    })
    .await
}
