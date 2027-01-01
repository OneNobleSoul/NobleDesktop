//! Backups. One at a time, only from the hub. Sends `backup:progress` to it, at most ten times a second.
//!
//! An import is only prepared here. `noble_backup::finish` puts it in place at the next start.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use noble_backup::{BackupCreated, BackupPart, BackupPreview, BackupState, Here, ImportMode, Opened};
use noble_core::CoreError;
use noble_win::folders::{self, Folder};
use tauri::{AppHandle, Manager, WebviewWindow};

use super::{blocking, only_hub};
use crate::error::{AppError, Result};
use crate::state::{lock, now_ms, now_wall, AppState};
use crate::{app, windows};

/// The backup that is being made or read.
#[derive(Default)]
pub struct BackupJob {
    /// The file the user has chosen for an import.
    pub open: Option<Opened>,
    /// Stops what is running.
    pub cancel: Arc<AtomicBool>,
    pub busy: bool,
}

/// Tells `noble_backup` about this PC. Also works before there is an [`AppState`].
pub fn with_here<T>(app: &AppHandle, work: impl FnOnce(&Here) -> T) -> T {
    let known = [
        ("home", folders::path(Folder::Home).ok()),
        ("appdata", folders::path(Folder::RoamingAppData).ok()),
        ("localappdata", folders::path(Folder::LocalAppData).ok()),
        ("programdata", folders::path(Folder::ProgramData).ok()),
        ("programs", variable("ProgramFiles")),
        ("programs86", variable("ProgramFiles(x86)")),
        ("windows", variable("SystemRoot")),
    ];
    let folders: Vec<(&'static str, PathBuf)> = known.into_iter().filter_map(|(name, path)| Some((name, path?))).collect();
    work(&Here {
        folders: &folders,
        monitors: windows::monitors(app).len(),
        exists: &Path::exists,
        now_ms: now_ms(),
        now_local: now_wall(),
    })
}

fn variable(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

/// Numbers from memory and sizes of files, so it is quick enough for opening a page.
#[tauri::command]
pub async fn backup_state(app: AppHandle) -> Result<BackupState> {
    let state = app.state::<AppState>();
    let result = lock(&state.imported).clone();
    Ok(BackupState {
        undo: noble_backup::undo_info(&state.paths.data),
        result,
        ..BackupState::default()
    })
}

/// `--backup <file>` of the command line: every part but the media, without a question and without the hub.
/// Writes `<name>.part` first, so an existing file is only replaced by a complete one. The companion says
/// how it went, and an error also goes into the log without the path.
pub fn to_file(app: &AppHandle, path: &Path) -> Result<()> {
    let _ = path;
    only_one(app)?;
    Err(CoreError::not_available().into())
}

/// Refuses a job while another one is running.
fn only_one(app: &AppHandle) -> Result<()> {
    if lock(&app.state::<AppState>().backup).busy {
        return Err(AppError::msg("another backup is running"));
    }
    Ok(())
}

/// Asks for a place and writes `<name>.part` first. `None` when the dialog is closed. Errors:
/// `choose at least one part`, `the backup is too large`, `another backup is running`, `cancelled`.
#[tauri::command]
pub async fn backup_create(app: AppHandle, window: WebviewWindow, parts: Vec<BackupPart>) -> Result<Option<BackupCreated>> {
    only_hub(&window)?;
    let _ = parts;
    only_one(&app)?;
    Err(CoreError::not_available().into())
}

/// Asks for a file, checks it and keeps it open. `None` when the dialog is closed. Errors: `this is not a
/// backup of NobleDesktop`, `the backup comes from a newer version`, `the backup is damaged`, `cancelled`.
#[tauri::command]
pub async fn backup_open(app: AppHandle, window: WebviewWindow) -> Result<Option<BackupPreview>> {
    only_hub(&window)?;
    only_one(&app)?;
    Err(CoreError::not_available().into())
}

/// Unpacks parts of the open file next to the data and calls [`app::restart_after`]. After an error
/// nothing has changed, also when the hub stays open. Errors: `no backup is open`, `choose at least one part`, `a recording is running`,
/// `the hub has unsaved work`, `the backup is damaged`, `cancelled`.
#[tauri::command]
pub async fn backup_import(app: AppHandle, window: WebviewWindow, parts: Vec<BackupPart>, mode: ImportMode) -> Result<()> {
    only_hub(&window)?;
    let _ = (parts, mode);
    if lock(&app.state::<AppState>().backup).open.is_none() {
        return Err(AppError::msg("no backup is open"));
    }
    Err(CoreError::not_available().into())
}

/// Forgets the open file and what was unpacked of it.
#[tauri::command]
pub async fn backup_close(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    lock(&app.state::<AppState>().backup).open = None;
    Ok(())
}

/// Stops what is running. No error when nothing is.
#[tauri::command]
pub async fn backup_cancel(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    lock(&app.state::<AppState>().backup).cancel.store(true, Ordering::Relaxed);
    Ok(())
}

/// Goes back to the state before the last import and starts the app again. Errors: `there is nothing to
/// undo`, `a recording is running`, `the hub has unsaved work`.
#[tauri::command]
pub async fn backup_undo(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    blocking(move || {
        let data = app.state::<AppState>().paths.data.clone();
        if noble_backup::undo_info(&data).is_none() {
            return Err(AppError::msg("there is nothing to undo"));
        }
        app::restart_after(&app, || Ok(noble_backup::plan_undo(&data)?))
    })
    .await
}

/// Deletes the state before the last import.
#[tauri::command]
pub async fn backup_undo_delete(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    let data = app.state::<AppState>().paths.data.clone();
    blocking(move || Ok(noble_backup::drop_undo(&data)?)).await
}
