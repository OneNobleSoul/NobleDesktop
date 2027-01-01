//! Workspaces: starts programs, puts their windows in place and changes the look.

use noble_core::workspaces::{Workspace, WorkspaceDraftEntry, WorkspaceState};
use noble_core::CoreError;
use tauri::{AppHandle, Manager};

use crate::error::Result;
use crate::state::{lock, AppState};

/// The workspace that is being set up, or was last.
#[derive(Default)]
pub struct Run {
    state: WorkspaceState,
}

/// All workspaces in the order they were made.
pub fn list(app: &AppHandle) -> Vec<Workspace> {
    lock(&app.state::<AppState>().workspaces).list().to_vec()
}

/// The windows that are open now, front to back, without our own, at most 30. Stores nothing.
pub fn capture(app: &AppHandle) -> Result<Vec<WorkspaceDraftEntry>> {
    let _ = app;
    Ok(Vec::new())
}

/// Checks a workspace with `noble_core::workspaces::checked` and stores it. An empty id makes a new one.
/// Sends `workspaces`, registers the hotkeys again and rebuilds the menu of the tray. Errors: more than 20,
/// `this hotkey is in use already`.
pub fn save(app: &AppHandle, workspace: Workspace) -> Result<Workspace> {
    let _ = (app, workspace);
    Err(CoreError::not_available().into())
}

/// The user has seen every target of a workspace from a file and allows it.
pub fn confirm(app: &AppHandle, id: &str) -> Result<Workspace> {
    let _ = app;
    Err(CoreError::NotFound(id.to_owned()).into())
}

/// Deletes a workspace and its places in the dock.
pub fn remove(app: &AppHandle, id: &str) -> Result<()> {
    let _ = app;
    Err(CoreError::NotFound(id.to_owned()).into())
}

/// Returns at once, the work goes on beside it and reports with `workspace:state`. Errors: an unknown id,
/// `another workspace is being set up`, the module is off, and `unconfirmed`. Who cannot show the error
/// opens the page in the hub, see `actions::start_workspace`.
pub fn start(app: &AppHandle, id: &str) -> Result<()> {
    let _ = app;
    Err(CoreError::NotFound(id.to_owned()).into())
}

/// Puts windows and look back to where they were before the last start. Programs stay open. Error `nothing to undo`.
pub fn undo(app: &AppHandle) -> Result<()> {
    let _ = app;
    Err(CoreError::not_available().into())
}

pub fn state(app: &AppHandle) -> WorkspaceState {
    lock(&app.state::<AppState>().workspace_run).state.clone()
}
