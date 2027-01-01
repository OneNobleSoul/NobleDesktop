//! Workspaces: a set of programs with the places of their windows, started with one click.
//!
//! A workspace starts programs with parameters, so one from a file never runs before the user has
//! seen what it starts, see [`from_outside`].

use crate::store::Item;
use crate::{CoreError, Result};
use serde::{Deserialize, Serialize};

/// `PinnedApp::target` of a workspace in the dock is this plus its id.
pub const TARGET_PREFIX: &str = "workspace:";
pub const MAX_WORKSPACES: usize = 20;
pub const MAX_ENTRIES: usize = 30;
pub const MAX_NAME: usize = 60;
/// Characters of the parameters of a program.
pub const MAX_ARGS: usize = 1000;

/// The id in `workspace:<id>`, `None` for every other target.
pub fn id_of(target: &str) -> Option<&str> {
    target.strip_prefix(TARGET_PREFIX).filter(|id| crate::sanitize::is_id(id))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum WindowState {
    #[default]
    Normal,
    Maximized,
    Minimized,
}

/// Enough to find a monitor again after others were added or removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkspaceMonitor {
    pub name: String,
    /// Place among the monitors with the same name.
    pub nth: u32,
    pub index: u32,
    pub primary: bool,
}

/// Place of a window as fractions of the work area, 0.0..=1.0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkspaceWindow {
    pub monitor: WorkspaceMonitor,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub state: WindowState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    #[default]
    App,
    Folder,
    Url,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkspaceEntry {
    pub id: String,
    pub kind: EntryKind,
    pub name: String,
    /// What `PinnedApp::target` may hold, a folder on a drive, or an `http(s)` address.
    pub target: String,
    /// Parameters, only for an `.exe`.
    pub args: String,
    /// App id or path of the program its window belongs to. Empty until it is known.
    pub identity: String,
    /// `None` only opens it. Always so for a web page.
    pub window: Option<WorkspaceWindow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub entries: Vec<WorkspaceEntry>,
    /// Look to switch to, or empty.
    pub look: String,
    /// Accelerator, or empty. Only works once the workspace is confirmed.
    pub hotkey: String,
    /// The user has made it here or has seen all its targets. The UI cannot set it.
    pub confirmed: bool,
}

/// A window on the screen right now, offered for a new workspace.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceDraftEntry {
    #[serde(flatten)]
    pub entry: WorkspaceEntry,
    /// Helps to tell windows apart. Never stored.
    pub title: String,
    pub minimized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkspaceOutcome {
    /// Its window was open and is in its place.
    Moved,
    /// Started, and its window is in its place.
    Started,
    /// Started without a place to go to.
    Opened,
    /// Started, but no window came in time.
    NoWindow,
    /// Windows does not let us move a window of an administrator.
    Denied,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceResult {
    pub entry: String,
    pub name: String,
    pub outcome: WorkspaceOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceState {
    /// Id of the one that is being set up, or empty.
    pub running: String,
    /// Id of the one started last, or empty.
    pub last: String,
    pub can_undo: bool,
    pub results: Vec<WorkspaceResult>,
}

/// `workspaces.json` is a [`crate::store::Collection`]. Its generic `save` does not know which fields
/// the UI must not set, so changes go through [`checked`] first.
impl Item for Workspace {
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, _previous: Option<&Self>, _now_ms: i64) {}
    /// The limits of [`checked`] for a single workspace.
    fn validate(&self) -> Result<()> {
        Err(CoreError::not_available())
    }
}

/// Checks a workspace from the UI. `stored` is the version before, whose `confirmed` and `identity`
/// stay. A new one is confirmed, because the user made it here.
///
/// Errors: a name without 1 to [`MAX_NAME`] characters, more than [`MAX_ENTRIES`] entries, a target
/// that does not fit its kind (`sanitize::is_launch_target`, a folder on a drive, `is_web_url`),
/// parameters without an `.exe`, longer than [`MAX_ARGS`] or with control characters, and a hotkey
/// that is no accelerator. Places are brought into the work area, at least 0.05 wide and high.
pub fn checked(workspace: Workspace, stored: Option<&Workspace>) -> Result<Workspace> {
    let _ = (workspace, stored);
    Err(CoreError::not_available())
}

/// Takes over workspaces from a file of somebody else. Entries and workspaces that fail [`checked`]
/// are dropped, ids are made unique, and every one loses its hotkey and its confirmation, whatever
/// the file says.
pub fn from_outside(workspaces: Vec<Workspace>) -> Vec<Workspace> {
    let _ = workspaces;
    Vec::new()
}

/// Index of the monitor a window belongs on: same name and place among equal names, else the primary
/// one if it was the primary one, else the same index, else the primary one. `None` without monitors.
pub fn find_monitor(wanted: &WorkspaceMonitor, present: &[WorkspaceMonitor]) -> Option<usize> {
    let _ = (wanted, present);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_in_the_dock_name_a_workspace() {
        assert_eq!(id_of("workspace:00ff00ff00ff00ff"), Some("00ff00ff00ff00ff"));
        for other in ["workspace:", "workspace:a b", "workspace:../x", r"C:\workspace:a.exe", "00ff"] {
            assert_eq!(id_of(other), None, "{other}");
        }
    }
}
