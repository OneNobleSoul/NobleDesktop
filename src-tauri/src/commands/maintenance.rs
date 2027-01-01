use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use noble_core::cleanup::{self, CleanupCategory, CleanupResult, RecycleBin};
use noble_core::disk::{self, DiskNode};
use noble_win::uninstall::InstalledApp;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use super::blocking;
use crate::error::{AppError, Result};
use crate::state::{lock, now_ms, AppState, DiskJob};

struct WindowsBin;

impl RecycleBin for WindowsBin {
    fn info(&self) -> Option<(u64, u64)> {
        noble_win::recycle::info().ok()
    }
    fn empty(&self) -> bool {
        noble_win::recycle::empty().is_ok()
    }
}

#[tauri::command]
pub async fn cleanup_scan() -> Result<Vec<CleanupCategory>> {
    blocking(|| Ok(cleanup::scan(&noble_win::folders::cleanup_roots(), Some(&WindowsBin), now_ms()))).await
}

#[tauri::command]
pub async fn cleanup_run(ids: Vec<String>) -> Result<CleanupResult> {
    blocking(move || {
        Ok(cleanup::run(
            &noble_win::folders::cleanup_roots(),
            &ids,
            Some(&WindowsBin),
            now_ms(),
        )?)
    })
    .await
}

#[derive(Serialize, Clone, Default)]
struct DiskProgress {
    job: String,
    files: u64,
    bytes: u64,
    current: String,
    done: bool,
    error: String,
}

/// Only one scan runs at a time. A new one stops the one before.
#[tauri::command]
pub async fn disk_scan(app: AppHandle, state: State<'_, AppState>, path: PathBuf) -> Result<String> {
    if !path.is_absolute() || !path.is_dir() {
        return Err(AppError::msg("this folder does not exist"));
    }
    let id = noble_core::store::new_id();
    let cancel = Arc::new(AtomicBool::new(false));
    let job = DiskJob {
        id: id.clone(),
        cancel: cancel.clone(),
        tree: None,
    };
    if let Some(before) = lock(&state.disk).replace(job) {
        before.cancel.store(true, Ordering::Relaxed);
    }
    let name = id.clone();
    std::thread::Builder::new()
        .name("disk-scan".into())
        .spawn(move || run_scan(&app, name, path, &cancel))?;
    Ok(id)
}

fn run_scan(app: &AppHandle, job: String, path: PathBuf, cancel: &AtomicBool) {
    let mut progress = DiskProgress {
        job: job.clone(),
        ..Default::default()
    };
    let mut last = Instant::now();
    let result = disk::scan(&path, cancel, |step| {
        progress.files = step.files;
        progress.bytes = step.bytes;
        if last.elapsed() >= Duration::from_millis(150) {
            last = Instant::now();
            progress.current = step.current;
            let _ = app.emit("disk:progress", &progress);
        }
    });
    let state = app.state::<AppState>();
    match result {
        Ok(Some(tree)) => {
            if let Some(current) = lock(&state.disk).as_mut().filter(|j| j.id == job) {
                current.tree = Some(tree);
            }
        }
        Ok(None) => progress.error = "cancelled".into(),
        Err(error) => progress.error = error.to_string(),
    }
    progress.done = true;
    progress.current = String::new();
    let _ = app.emit("disk:progress", &progress);
}

#[tauri::command]
pub async fn disk_cancel(state: State<'_, AppState>, job: String) -> Result<()> {
    if let Some(current) = lock(&state.disk).as_ref().filter(|j| j.id == job) {
        current.cancel.store(true, Ordering::Relaxed);
    }
    Ok(())
}

/// More entries than this would only be slivers in the treemap.
const NODE_LIMIT: usize = 60;

#[tauri::command]
pub async fn disk_node(state: State<'_, AppState>, job: String, path: String) -> Result<DiskNode> {
    let disk = lock(&state.disk);
    let tree = disk
        .as_ref()
        .filter(|j| j.id == job)
        .and_then(|j| j.tree.as_ref())
        .ok_or_else(|| AppError::msg("this scan is no longer available"))?;
    Ok(tree.node(&path, NODE_LIMIT)?)
}

#[tauri::command]
pub async fn apps_installed() -> Result<Vec<InstalledApp>> {
    blocking(|| Ok(noble_win::uninstall::installed_apps())).await
}

#[tauri::command]
pub async fn app_uninstall(id: String) -> Result<()> {
    blocking(move || Ok(noble_win::uninstall::uninstall(&id)?)).await
}
