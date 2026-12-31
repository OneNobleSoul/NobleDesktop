use noble_core::journal::RestoreEntry;
use noble_core::model::{CursorShape, Settings};
use noble_win::monitors::Monitor;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use super::blocking;
use crate::error::Result;
use crate::state::{lock, AppState};
use crate::{actions, hotkeys, restore, services, sync, windows};

#[tauri::command]
pub async fn get_settings(window: WebviewWindow, state: State<'_, AppState>) -> Result<Settings> {
    // Every window asks for the settings first. It may have missed the last pause event.
    services::repeat_pause(window.app_handle(), window.label());
    Ok(state.settings())
}

#[tauri::command]
pub async fn patch_settings(app: AppHandle, patch: Value) -> Result<Settings> {
    sync::update(&app, |store| store.patch(patch).map(|_| ()))
}

#[tauri::command]
pub async fn reset_settings(app: AppHandle) -> Result<Settings> {
    sync::update(&app, |store| {
        // The welcome steps do not come back.
        store
            .replace(Settings {
                onboarded: true,
                ..Settings::default()
            })
            .map(|_| ())
    })
}

#[tauri::command]
pub async fn hotkeys_pause(app: AppHandle, state: State<'_, AppState>, on: bool) -> Result<()> {
    if on {
        hotkeys::pause(&app);
    } else {
        hotkeys::register(&app, &state.settings());
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Env {
    platform: &'static str,
    version: &'static str,
    os_build: u32,
    monitors: Vec<Monitor>,
    data_dir: String,
    demo: bool,
}

#[tauri::command]
pub async fn get_env(app: AppHandle, state: State<'_, AppState>) -> Result<Env> {
    Ok(Env {
        platform: std::env::consts::OS,
        version: env!("CARGO_PKG_VERSION"),
        os_build: noble_win::system::os_build(),
        monitors: windows::monitors(&app),
        data_dir: state.paths.data.display().to_string(),
        demo: false,
    })
}

#[tauri::command]
pub async fn restore_list(state: State<'_, AppState>) -> Result<Vec<RestoreEntry>> {
    Ok(lock(&state.journal).entries())
}

/// Switches off everything that changes Windows, so that nothing is applied again afterwards.
#[tauri::command]
pub async fn restore_all(app: AppHandle) -> Result<Vec<RestoreEntry>> {
    blocking(move || {
        let state = app.state::<AppState>();
        let before = lock(&state.journal).entries();
        actions::set_turbo(&app, false, false);
        sync::update(&app, |store| {
            let mut next = store.get().clone();
            next.appearance.cursor.shape = CursorShape::System;
            next.dock.hide_taskbar = false;
            next.night_light.enabled = false;
            next.startup.autostart = false;
            store.replace(next).map(|_| ())
        })?;
        crate::worker::drain(&app, std::time::Duration::from_secs(5));
        // Picks up what is left, for example the hosts file.
        let (_, mut errors) = restore::undo_all(&state.journal);
        if let Some(error) = errors.pop() {
            return Err(error);
        }
        let left = lock(&state.journal).entries();
        Ok(before.into_iter().filter(|e| !left.iter().any(|l| l.id == e.id)).collect())
    })
    .await
}
