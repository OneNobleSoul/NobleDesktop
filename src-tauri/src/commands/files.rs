//! Search for files by name.

use noble_core::files::{FileHit, FileIndexState, FileKind};

use super::blocking;
use crate::error::Result;
use crate::files;

/// More results than anybody scrolls through.
const MAX_HITS: usize = 500;

#[tauri::command]
pub async fn files_search(query: String, kind: Option<FileKind>, limit: usize) -> Result<Vec<FileHit>> {
    blocking(move || Ok(files::search(&query, kind, limit.min(MAX_HITS)))).await
}

#[tauri::command]
pub async fn files_state() -> Result<FileIndexState> {
    Ok(files::state())
}

#[tauri::command]
pub async fn files_rescan() -> Result<()> {
    files::rescan();
    Ok(())
}

#[tauri::command]
pub async fn file_open(path: String) -> Result<()> {
    blocking(move || Ok(noble_win::apps::open_file(&path)?)).await
}
