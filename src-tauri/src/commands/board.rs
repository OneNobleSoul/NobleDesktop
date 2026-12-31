//! Mood boards and their pictures.

use std::path::PathBuf;

use noble_core::boards::{BoardDoc, BoardImage, BoardInfo};
use tauri::{AppHandle, State};

use crate::error::{AppError, Result};
use crate::state::AppState;

fn not_ready<T>() -> Result<T> {
    Err(AppError::msg("not ready"))
}

#[tauri::command]
pub async fn board_list(_state: State<'_, AppState>) -> Result<Vec<BoardInfo>> {
    not_ready()
}

#[tauri::command]
pub async fn board_load(_state: State<'_, AppState>, id: String) -> Result<BoardDoc> {
    let _ = id;
    not_ready()
}

#[tauri::command]
pub async fn board_save(_state: State<'_, AppState>, doc: BoardDoc) -> Result<BoardInfo> {
    let _ = doc;
    not_ready()
}

#[tauri::command]
pub async fn board_delete(_state: State<'_, AppState>, id: String) -> Result<()> {
    let _ = id;
    not_ready()
}

#[tauri::command]
pub async fn board_inbox(_state: State<'_, AppState>) -> Result<Vec<BoardImage>> {
    not_ready()
}

#[tauri::command]
pub async fn board_image_add(
    _state: State<'_, AppState>,
    path: Option<PathBuf>,
    data: Option<String>,
    source: String,
) -> Result<BoardImage> {
    let _ = (path, data, source);
    not_ready()
}

#[tauri::command]
pub async fn board_image_url(_state: State<'_, AppState>, file: String) -> Result<String> {
    let _ = file;
    not_ready()
}

#[tauri::command]
pub async fn board_image_save(_app: AppHandle, file: String, name: String) -> Result<Option<PathBuf>> {
    let _ = (file, name);
    not_ready()
}

#[tauri::command]
pub async fn board_image_copy(_state: State<'_, AppState>, file: String) -> Result<()> {
    let _ = file;
    not_ready()
}

#[tauri::command]
pub async fn board_export(_app: AppHandle, name: String, data: String) -> Result<Option<PathBuf>> {
    let _ = (name, data);
    not_ready()
}
