#![allow(dead_code)] // stub: P7
//! Inserts text snippets and passes them on as a file. The list itself goes through `items`.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, WebviewWindow};

use super::{only_hub, only_in};
use crate::error::{AppError, Result};
use crate::windows::FLYOUT;

#[derive(Debug, Serialize)]
pub struct ClipText {
    pub text: String,
    /// Marked as private, or it looks like a password.
    pub secret: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum How {
    /// Comes back with a question when a terminal would run the text at once.
    Ask,
    Always,
    Copy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Pasted,
    Copied,
    Ask,
}

#[derive(Debug, Serialize)]
pub struct SnippetPasted {
    pub outcome: Outcome,
    /// Program such as `cmd.exe`, only for [`Outcome::Ask`].
    pub app: String,
}

#[derive(Debug, Serialize)]
pub struct Imported {
    pub added: u32,
    /// Were there already.
    pub known: u32,
}

/// Text in the clipboard, for the placeholder with that name.
#[tauri::command]
pub async fn snippet_clipboard(window: WebviewWindow) -> Result<Option<ClipText>> {
    only_in(&window, &[FLYOUT])?;
    Ok(None)
}

/// Inserts a filled text into the window that had the keyboard before. No history keeps it.
#[tauri::command]
pub async fn snippet_paste(window: WebviewWindow, app: AppHandle, text: String, how: How) -> Result<SnippetPasted> {
    only_in(&window, &[FLYOUT])?;
    let _ = (app, text, how);
    Err(AppError::msg("text snippets cannot be inserted yet"))
}

/// `None` when the dialog was cancelled.
#[tauri::command]
pub async fn snippets_export(window: WebviewWindow, app: AppHandle) -> Result<Option<String>> {
    only_hub(&window)?;
    let _ = app;
    Ok(None)
}

#[tauri::command]
pub async fn snippets_import(window: WebviewWindow, app: AppHandle) -> Result<Option<Imported>> {
    only_hub(&window)?;
    let _ = app;
    Ok(None)
}
