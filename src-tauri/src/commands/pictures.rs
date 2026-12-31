//! Cutting out and enlarging pictures of the boards, and the web window they come from.

use noble_core::boards::BoardImage;
use tauri::AppHandle;

use crate::error::{AppError, Result};

#[tauri::command]
pub async fn board_image_cutout(_app: AppHandle, file: String) -> Result<BoardImage> {
    Err(AppError::msg(format!("not ready: {file}")))
}

#[tauri::command]
pub async fn board_image_enlarge(_app: AppHandle, file: String) -> Result<BoardImage> {
    Err(AppError::msg(format!("not ready: {file}")))
}

#[tauri::command]
pub async fn web_open(_app: AppHandle, url: String) -> Result<()> {
    Err(AppError::msg(format!("not ready: {url}")))
}
