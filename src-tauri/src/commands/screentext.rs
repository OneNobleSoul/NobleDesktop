//! Text from the screen.

use noble_core::ocr::{OcrLanguage, ScreenTextResult};
use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_in};
use crate::error::Result;
use crate::screentext;
use crate::windows::{FLYOUT, HUB};

#[tauri::command]
pub async fn screen_text(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_in(&window, &[HUB, FLYOUT])?;
    blocking(move || screentext::start(&app)).await
}

#[tauri::command]
pub async fn screen_text_languages() -> Result<Vec<OcrLanguage>> {
    blocking(|| Ok(noble_win::ocr::languages()?)).await
}

#[tauri::command]
pub async fn screen_text_last(app: AppHandle, window: WebviewWindow) -> Result<Option<ScreenTextResult>> {
    only_in(&window, &[FLYOUT])?;
    Ok(screentext::last(&app))
}

#[tauri::command]
pub async fn screen_text_copy(app: AppHandle, window: WebviewWindow, text: String) -> Result<()> {
    only_in(&window, &[FLYOUT])?;
    blocking(move || screentext::copy(&app, &text)).await
}
