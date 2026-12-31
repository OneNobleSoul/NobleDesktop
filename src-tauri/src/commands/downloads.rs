//! Downloads with yt-dlp.

use noble_core::downloads::{Download, DownloadInfo, DownloadQuality, DownloadTools};
use tauri::AppHandle;

use crate::error::{AppError, Result};

fn not_ready<T>() -> Result<T> {
    Err(AppError::msg("not ready"))
}

#[tauri::command]
pub async fn dl_tools() -> Result<DownloadTools> {
    not_ready()
}

#[tauri::command]
pub async fn dl_install() -> Result<()> {
    not_ready()
}

#[tauri::command]
pub async fn dl_probe(url: String) -> Result<DownloadInfo> {
    let _ = url;
    not_ready()
}

#[tauri::command]
pub async fn dl_start(_app: AppHandle, info: DownloadInfo, quality: DownloadQuality) -> Result<Download> {
    let _ = (info, quality);
    not_ready()
}

#[tauri::command]
pub async fn dl_cancel(_app: AppHandle, id: String) -> Result<()> {
    let _ = id;
    not_ready()
}

#[tauri::command]
pub async fn dl_list(_app: AppHandle) -> Result<Vec<Download>> {
    not_ready()
}

#[tauri::command]
pub async fn dl_clear(_app: AppHandle) -> Result<()> {
    not_ready()
}
