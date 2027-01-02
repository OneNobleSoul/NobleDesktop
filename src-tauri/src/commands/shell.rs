use std::path::PathBuf;

use serde::Deserialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use super::blocking;
use crate::cli::FLYOUTS;
use crate::error::{AppError, Result};
use crate::state::{lock, AppState, Unread};
use crate::{media, messages, windows};

/// Pages of the hub, `HubPage` in the UI.
const PAGES: [&str; 19] = [
    "looks",
    "wallpaper",
    "surface",
    "widgets",
    "companion",
    "dock",
    "focus",
    "notes",
    "board",
    "workspaces",
    "games",
    "downloads",
    "capture",
    "cleanup",
    "disk",
    "apps",
    "blocker",
    "settings",
    "about",
];
const IMAGES: [&str; 7] = ["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"];
const VIDEOS: [&str; 3] = ["mp4", "webm", "mkv"];

pub fn is_page(page: &str) -> bool {
    PAGES.contains(&page)
}

/// The tabs are known to the UI only. It falls back to the first one.
fn is_tab(tab: &str) -> bool {
    tab.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

#[tauri::command]
pub async fn messages_open(app: AppHandle, id: String) -> Result<()> {
    messages::open(&app, &id)
}

#[tauri::command]
pub async fn messages_unread(state: State<'_, AppState>) -> Result<Vec<Unread>> {
    Ok(lock(&state.runtime).unread.clone())
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PickKind {
    Image,
    Video,
    Folder,
    Any,
}

#[tauri::command]
pub async fn pick_file(app: AppHandle, kind: PickKind) -> Result<Option<String>> {
    blocking(move || {
        let dialog = app.dialog().file();
        let picked = match kind {
            PickKind::Image => dialog.add_filter("Bilder", &IMAGES).blocking_pick_file(),
            PickKind::Video => dialog.add_filter("Videos", &VIDEOS).blocking_pick_file(),
            PickKind::Folder => dialog.blocking_pick_folder(),
            PickKind::Any => dialog.blocking_pick_file(),
        };
        Ok(picked.and_then(|p| p.into_path().ok()).map(|p| p.display().to_string()))
    })
    .await
}

/// Makes one picture or video readable for the webviews. Other files stay out of reach.
#[tauri::command]
pub async fn file_url(state: State<'_, AppState>, path: PathBuf) -> Result<String> {
    if !media::is_supported(&path) {
        return Err(AppError::msg("only pictures and videos can be shown"));
    }
    if !path.is_absolute() || !path.is_file() {
        return Err(AppError::msg("the file no longer exists"));
    }
    Ok(media::publish(&state, path))
}

#[tauri::command]
pub async fn open_url(url: String) -> Result<()> {
    Ok(noble_win::apps::open_url(&url)?)
}

#[tauri::command]
pub async fn reveal_path(path: String) -> Result<()> {
    Ok(noble_win::apps::reveal(&path)?)
}

#[tauri::command]
pub async fn open_hub(app: AppHandle, page: Option<String>, tab: Option<String>) -> Result<()> {
    if let Some(unknown) = page.as_deref().filter(|p| !is_page(p)) {
        return Err(AppError::msg(format!("unknown page: {unknown}")));
    }
    if tab.as_deref().is_some_and(|t| !is_tab(t)) {
        return Err(AppError::msg("not a tab"));
    }
    windows::open_hub(&app, page, tab);
    Ok(())
}

/// The hub was asked to close, but it has something that is not saved and asks the user first.
#[tauri::command]
pub async fn hub_stays(app: AppHandle) -> Result<()> {
    crate::app::hub_stays(&app);
    Ok(())
}

/// A panel opens beside the dock whose button was clicked, otherwise on the monitor with the pointer.
#[tauri::command]
pub async fn flyout_toggle(window: WebviewWindow, id: String) -> Result<()> {
    let id = FLYOUTS
        .into_iter()
        .find(|f| *f == id)
        .ok_or_else(|| AppError::msg("unknown panel"))?;
    let monitor = windows::monitor_index(window.label()).filter(|_| windows::is_dock(window.label()));
    windows::toggle_flyout_on(window.app_handle(), id, monitor);
    Ok(())
}

#[tauri::command]
pub async fn flyout_hide(app: AppHandle) -> Result<()> {
    windows::hide_flyout(&app)
}

#[tauri::command]
pub async fn quit(app: AppHandle) -> Result<()> {
    crate::app::quit(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_and_tab_are_safe_inside_an_address() {
        assert!(is_page("focus") && is_tab("night"));
        for bad in ["night&view=dock", "../x", "Night", "a b", "%26"] {
            assert!(!is_page(bad) && !is_tab(bad), "{bad}");
        }
    }
}
