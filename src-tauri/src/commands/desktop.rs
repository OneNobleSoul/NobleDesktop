use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use noble_win::apps::StartApp;
use noble_win::appwindows::AppWindow;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use super::{blocking, data_url};
use crate::error::Result;
use crate::state::{lock, AppState, HitRect};
use crate::{dock, tray, windows};

#[tauri::command]
pub async fn windows_list() -> Result<Vec<AppWindow>> {
    Ok(noble_win::appwindows::list())
}

#[tauri::command]
pub async fn window_activate(hwnd: isize) -> Result<()> {
    Ok(noble_win::appwindows::activate(hwnd)?)
}

#[tauri::command]
pub async fn window_minimize(hwnd: isize) -> Result<()> {
    Ok(noble_win::appwindows::minimize(hwnd)?)
}

#[tauri::command]
pub async fn window_close(hwnd: isize) -> Result<()> {
    Ok(noble_win::appwindows::close(hwnd)?)
}

#[tauri::command]
pub async fn apps_list() -> Result<Vec<StartApp>> {
    blocking(|| Ok(noble_win::apps::start_apps()?)).await
}

#[tauri::command]
pub async fn app_launch(target: String) -> Result<()> {
    blocking(move || Ok(noble_win::apps::launch(&target)?)).await
}

/// The dock draws icons at up to 80 px and grows them, so 128 px stays sharp.
#[tauri::command]
pub async fn app_icon(target: String) -> Result<String> {
    if target.is_empty() || (!target.starts_with("shell:") && !Path::new(&target).exists()) {
        return Ok(String::new());
    }
    blocking(move || {
        Ok(noble_win::apps::icon_png(&target, 128)
            .map(|png| data_url("image/png", &png))
            .unwrap_or_default())
    })
    .await
}

#[tauri::command]
pub async fn set_hit_regions(window: WebviewWindow, state: State<'_, AppState>, regions: Vec<HitRect>) -> Result<()> {
    lock(&state.hits).entry(window.label().to_owned()).or_default().regions = regions;
    if window.label() == "overlay-0" {
        // The companion reports its place when it is ready.
        lock(&state.runtime).can_speak = true;
    }
    Ok(())
}

/// A widget wants to be typed into. Clicks alone do not give the focus to the desk.
#[tauri::command]
pub async fn focus_window(window: WebviewWindow) -> Result<()> {
    if window.label().starts_with("desk-") {
        windows::focus_desk(window.app_handle(), window.label());
    }
    Ok(())
}

#[tauri::command]
pub async fn dock_resize(app: AppHandle, width: f64, height: f64) -> Result<()> {
    dock::resize(&app, width, height);
    Ok(())
}

#[tauri::command]
pub async fn set_edit_mode(window: WebviewWindow, on: bool) -> Result<()> {
    static HUB_WAITS: AtomicBool = AtomicBool::new(false);
    let app = window.app_handle();
    let has_desk = app.webview_windows().keys().any(|label| label.starts_with("desk-"));
    if on && has_desk && window.label() == windows::HUB {
        // It would cover the widgets.
        HUB_WAITS.store(true, Ordering::Relaxed);
        window.minimize()?;
    } else if !on && HUB_WAITS.swap(false, Ordering::Relaxed) {
        if let Some(hub) = app.get_webview_window(windows::HUB) {
            hub.unminimize()?;
        }
    }
    tray::set_edit_mode(app, on);
    Ok(())
}
