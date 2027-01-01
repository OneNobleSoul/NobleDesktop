//! Workspaces. Only the hub changes them, every window may start one.

use noble_core::workspaces::{Workspace, WorkspaceDraftEntry, WorkspaceState};
use tauri::{AppHandle, WebviewWindow};

use super::{blocking, only_hub};
use crate::error::Result;
use crate::workspaces;

#[tauri::command]
pub async fn workspaces_list(app: AppHandle) -> Result<Vec<Workspace>> {
    Ok(workspaces::list(&app))
}

#[tauri::command]
pub async fn workspace_capture(window: WebviewWindow) -> Result<Vec<WorkspaceDraftEntry>> {
    only_hub(&window)?;
    blocking(|| Ok(workspaces::capture())).await
}

#[tauri::command]
pub async fn workspace_save(app: AppHandle, window: WebviewWindow, workspace: Workspace) -> Result<Workspace> {
    only_hub(&window)?;
    workspaces::save(&app, workspace)
}

#[tauri::command]
pub async fn workspace_confirm(app: AppHandle, window: WebviewWindow, id: String) -> Result<Workspace> {
    only_hub(&window)?;
    workspaces::confirm(&app, &id)
}

#[tauri::command]
pub async fn workspace_remove(app: AppHandle, window: WebviewWindow, id: String) -> Result<()> {
    only_hub(&window)?;
    workspaces::remove(&app, &id)
}

#[tauri::command]
pub async fn workspace_start(app: AppHandle, id: String) -> Result<()> {
    workspaces::start(&app, &id)
}

#[tauri::command]
pub async fn workspace_undo(app: AppHandle) -> Result<()> {
    blocking(move || workspaces::undo(&app)).await
}

#[tauri::command]
pub async fn workspace_state(app: AppHandle) -> Result<WorkspaceState> {
    Ok(workspaces::state(&app))
}
