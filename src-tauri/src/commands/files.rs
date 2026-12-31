//! Search for files by name.

use std::path::PathBuf;

use noble_core::files::{FileHit, FileIndexState, FileKind};
use tauri::AppHandle;

use crate::error::{AppError, Result};

#[tauri::command]
pub async fn files_search(_app: AppHandle, query: String, kind: Option<FileKind>, limit: usize) -> Result<Vec<FileHit>> {
    let _ = (query, kind, limit);
    Err(AppError::msg("not ready"))
}

#[tauri::command]
pub async fn files_state(_app: AppHandle) -> Result<FileIndexState> {
    Err(AppError::msg("not ready"))
}

#[tauri::command]
pub async fn files_rescan(_app: AppHandle) -> Result<()> {
    Err(AppError::msg("not ready"))
}

#[tauri::command]
pub async fn file_open(path: PathBuf) -> Result<()> {
    Err(AppError::msg(format!("not ready: {}", path.display())))
}
