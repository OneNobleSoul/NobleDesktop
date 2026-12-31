//! Downloads with yt-dlp.

use noble_core::downloads::{Download, DownloadInfo, DownloadQuality, DownloadTools};
use tauri::AppHandle;

use super::blocking;
use crate::downloads;
use crate::error::Result;

#[tauri::command]
pub async fn dl_tools() -> Result<DownloadTools> {
    blocking(downloads::tools).await
}

#[tauri::command]
pub async fn dl_install() -> Result<()> {
    blocking(downloads::install).await
}

#[tauri::command]
pub async fn dl_probe(app: AppHandle, url: String) -> Result<DownloadInfo> {
    blocking(move || downloads::look_at(&app, &url)).await
}

#[tauri::command]
pub async fn dl_start(app: AppHandle, info: DownloadInfo, quality: DownloadQuality) -> Result<Download> {
    blocking(move || downloads::add(&app, info, quality)).await
}

#[tauri::command]
pub async fn dl_cancel(app: AppHandle, id: String) -> Result<()> {
    blocking(move || {
        downloads::stop(&app, Some(&id));
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn dl_list() -> Result<Vec<Download>> {
    Ok(downloads::list())
}

#[tauri::command]
pub async fn dl_clear(app: AppHandle) -> Result<()> {
    blocking(move || {
        downloads::clear(&app);
        Ok(())
    })
    .await
}
