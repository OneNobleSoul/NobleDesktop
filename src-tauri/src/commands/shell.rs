use std::path::PathBuf;

use serde::Deserialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use super::blocking;
use crate::cli::FLYOUTS;
use crate::error::{AppError, Result};
use crate::state::{lock, AppState, Unread};
use crate::{messages, windows};

/// Pages of the hub, `HubPage` in the UI.
const PAGES: [&str; 15] = [
    "looks",
    "wallpaper",
    "surface",
    "widgets",
    "companion",
    "dock",
    "focus",
    "notes",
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
pub async fn file_url(app: AppHandle, path: PathBuf) -> Result<String> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    if !IMAGES.contains(&extension.as_str()) && !VIDEOS.contains(&extension.as_str()) {
        return Err(AppError::msg("only pictures and videos can be shown"));
    }
    if !path.is_absolute() || !path.is_file() {
        return Err(AppError::msg("the file no longer exists"));
    }
    app.asset_protocol_scope().allow_file(&path)?;
    let encoded = percent_encode(&path.to_string_lossy());
    Ok(if cfg!(windows) {
        format!("http://asset.localhost/{encoded}")
    } else {
        format!("asset://localhost/{encoded}")
    })
}

/// Same result as `encodeURIComponent`, which the asset protocol expects.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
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
pub async fn open_hub(app: AppHandle, page: Option<String>) -> Result<()> {
    if let Some(unknown) = page.as_deref().filter(|p| !is_page(p)) {
        return Err(AppError::msg(format!("unknown page: {unknown}")));
    }
    windows::open_hub(&app, page);
    Ok(())
}

#[tauri::command]
pub async fn flyout_toggle(app: AppHandle, id: String) -> Result<()> {
    let id = FLYOUTS
        .into_iter()
        .find(|f| *f == id)
        .ok_or_else(|| AppError::msg("unknown panel"))?;
    windows::toggle_flyout(&app, id);
    Ok(())
}

#[tauri::command]
pub async fn flyout_hide(app: AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window(windows::FLYOUT) {
        window.hide()?;
    }
    Ok(())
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
    fn encodes_like_the_browser() {
        assert_eq!(percent_encode(r"C:\Bilder\Föhr 1.png"), "C%3A%5CBilder%5CF%C3%B6hr%201.png");
        assert_eq!(percent_encode("a-b_c.d!~*'()"), "a-b_c.d!~*'()");
    }
}
