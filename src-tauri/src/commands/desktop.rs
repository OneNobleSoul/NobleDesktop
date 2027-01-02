use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use noble_core::workspaces;
use noble_win::apps::StartApp;
use noble_win::appwindows::AppWindow;
use noble_win::desktop_items::DesktopItem;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use super::{blocking, data_url};
use crate::companion::{self, Act, Arrival, Place, Spot};
use crate::error::Result;
use crate::rewards::{self, RewardsState};
use crate::state::{lock, AppState, HitRect};
use crate::{actions, dock, island, tray, windows};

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
pub async fn app_launch(app: AppHandle, target: String) -> Result<()> {
    if let Some(id) = workspaces::id_of(&target) {
        // The dock cannot show errors.
        actions::start_workspace(&app, id);
        return Ok(());
    }
    blocking(move || Ok(noble_win::apps::launch(&target)?)).await
}

/// The dock draws icons at up to 80 px and grows them, so 128 px stays sharp. The UI has an own
/// picture for workspaces.
#[tauri::command]
pub async fn app_icon(target: String) -> Result<String> {
    if target.is_empty() || workspaces::id_of(&target).is_some() || (!target.starts_with("shell:") && !Path::new(&target).exists()) {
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
pub async fn desktop_items() -> Result<Vec<DesktopItem>> {
    blocking(|| Ok(noble_win::desktop_items::list()?)).await
}

#[tauri::command]
pub async fn recycle_bin_open() -> Result<()> {
    blocking(|| Ok(noble_win::apps::open_recycle_bin()?)).await
}

#[tauri::command]
pub async fn set_hit_regions(window: WebviewWindow, state: State<'_, AppState>, regions: Vec<HitRect>) -> Result<()> {
    let before = std::mem::replace(
        &mut lock(&state.hits).entry(window.label().to_owned()).or_default().regions,
        regions.clone(),
    );
    if window.label() == windows::ISLAND && island::is_open(&before) && !island::is_open(&regions) {
        windows::return_focus(window.app_handle());
    }
    // An overlay reports its areas when it is ready.
    companion::set_ready(window.app_handle(), window.label(), true);
    Ok(())
}

#[tauri::command]
pub async fn companion_place(app: AppHandle) -> Result<Place> {
    Ok(companion::place(&app))
}

/// The companion has walked off the screen of this overlay. False when it has to come back.
#[tauri::command]
pub async fn companion_go(window: WebviewWindow, to: usize, arrival: Arrival) -> Result<bool> {
    let (app, label) = (window.app_handle().clone(), window.label().to_owned());
    blocking(move || companion::go(&app, &label, to, arrival)).await
}

#[tauri::command]
pub async fn companion_carry(window: WebviewWindow, to: usize, at: Option<Spot>) -> Result<()> {
    companion::carry(window.app_handle(), window.label(), to, at);
    Ok(())
}

#[tauri::command]
pub async fn companion_do(app: AppHandle, act: Act) -> Result<()> {
    companion::play(&app, act)
}

/// The user has put the companion to bed, or it was woken.
#[tauri::command]
pub async fn companion_nap(window: WebviewWindow, on: bool) -> Result<()> {
    companion::nap(window.app_handle(), window.label(), on);
    Ok(())
}

/// The user holds the companion or has opened its menu, so no program may cover it, or that is over.
#[tauri::command]
pub async fn companion_front(window: WebviewWindow, on: bool) -> Result<()> {
    windows::raise_den(window.app_handle(), window.label(), on);
    Ok(())
}

/// What focus, water and habits have brought so far.
#[tauri::command]
pub async fn rewards_state(app: AppHandle) -> Result<RewardsState> {
    Ok(rewards::state(&app))
}

/// Something wants to be typed into. Clicks alone do not give the focus to desk and island.
#[tauri::command]
pub async fn focus_window(window: WebviewWindow) -> Result<()> {
    if window.label().starts_with("desk-") {
        windows::focus_desk(window.app_handle(), window.label());
    } else if window.label() == windows::ISLAND {
        windows::focus_island(window.app_handle());
    }
    Ok(())
}

#[tauri::command]
pub async fn dock_resize(window: WebviewWindow, width: f64, height: f64) -> Result<()> {
    dock::resize(window.app_handle(), window.label(), width, height);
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
