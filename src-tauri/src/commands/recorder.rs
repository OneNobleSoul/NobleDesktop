//! Writes screen recordings to disk while they are running.

use std::fs::OpenOptions;
use std::io::Write;

use base64::Engine;
use noble_win::folders::Folder;
use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::error::{AppError, Result};
use crate::state::{lock, AppState, Recording};
use crate::{userfile, windows};

/// About ten seconds of video in very high quality. More in one piece is a mistake.
const MAX_CHUNK: usize = 96 * 1024 * 1024;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Extension {
    Webm,
    Mp4,
}

#[tauri::command]
pub async fn rec_begin(state: State<'_, AppState>, extension: Extension) -> Result<String> {
    let extension = match extension {
        Extension::Webm => "webm",
        Extension::Mp4 => "mp4",
    };
    let folder = userfile::folder(&state.settings().recorder.folder, Folder::Videos)?;
    let path = folder.join(format!("NobleDesktop {}.{extension}", userfile::stamp()?));
    // `create_new` never overwrites an older recording.
    let file = OpenOptions::new().write(true).create_new(true).open(&path)?;
    let id = noble_core::store::new_id();
    lock(&state.recordings).insert(id.clone(), Recording { path, file });
    Ok(id)
}

#[tauri::command]
pub async fn rec_chunk(state: State<'_, AppState>, id: String, data: String) -> Result<()> {
    if data.len() > MAX_CHUNK {
        return Err(AppError::msg("the recording delivers too much data at once"));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|_| AppError::msg("damaged recording data"))?;
    let mut recordings = lock(&state.recordings);
    let recording = recordings.get_mut(&id).ok_or_else(|| AppError::msg("unknown recording"))?;
    Ok(recording.file.write_all(&bytes)?)
}

/// Returns the path of the finished file, or nothing when it was thrown away.
#[tauri::command]
pub async fn rec_end(state: State<'_, AppState>, id: String, discard: bool) -> Result<String> {
    let Recording { path, file } = lock(&state.recordings)
        .remove(&id)
        .ok_or_else(|| AppError::msg("unknown recording"))?;
    file.sync_all()?;
    drop(file);
    if discard {
        std::fs::remove_file(&path)?;
        return Ok(String::new());
    }
    Ok(path.display().to_string())
}

#[tauri::command]
pub async fn open_recorder(app: AppHandle) -> Result<()> {
    windows::open_recorder(&app);
    Ok(())
}
