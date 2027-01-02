//! Workspaces: starts programs, puts their windows in place and changes the look.

use noble_core::model::{ModuleId, PinnedApp, Settings};
use noble_core::workspaces::{checked, Workspace, WorkspaceDraftEntry, MAX_WORKSPACES, TARGET_PREFIX};
use noble_core::CoreError;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::Shortcut;

use crate::error::{AppError, Result};
use crate::state::{lock, now_ms, AppState};
use crate::windows::{self, enabled};
use crate::{hotkeys, sync, tray};

mod desktop;
mod run;

pub use run::{mend_look, state, undo, Run};

/// All workspaces in the order they were made.
pub fn list(app: &AppHandle) -> Vec<Workspace> {
    lock(&app.state::<AppState>().workspaces).list().to_vec()
}

/// The windows that are open now, front to back, without our own, at most 30. Stores nothing.
pub fn capture() -> Vec<WorkspaceDraftEntry> {
    desktop::draft()
}

/// Checks a workspace with `noble_core::workspaces::checked` and stores it. An empty id makes a new one.
/// Sends `workspaces`, registers the hotkeys again and rebuilds the menu of the tray. Errors: more than 20,
/// `this hotkey is in use already`.
pub fn save(app: &AppHandle, workspace: Workspace) -> Result<Workspace> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let saved = {
        let mut all = lock(&state.workspaces);
        let workspace = admit(workspace, all.list(), &settings)?;
        all.save(to_value(&workspace)?, now_ms())?
    };
    changed(app);
    change_pins(app, &saved.id, |pin| {
        pin.name.clone_from(&saved.name);
        true
    })?;
    Ok(saved)
}

/// Changes the places of a workspace in the dock. `keep` returns whether one stays.
fn change_pins(app: &AppHandle, id: &str, keep: impl Fn(&mut PinnedApp) -> bool) -> Result<()> {
    let target = format!("{TARGET_PREFIX}{id}");
    let pinned = app.state::<AppState>().settings().dock.pinned;
    if pinned.iter().any(|pin| pin.target == target) {
        sync::update(app, |store| {
            let mut next = store.get().clone();
            next.dock.pinned.retain_mut(|pin| pin.target != target || keep(pin));
            store.replace(next).map(|_| ())
        })?;
    }
    Ok(())
}

/// What is stored for a workspace from the UI.
fn admit(workspace: Workspace, all: &[Workspace], settings: &Settings) -> Result<Workspace> {
    let stored = all.iter().find(|stored| stored.id == workspace.id);
    if workspace.id.is_empty() {
        if all.len() >= MAX_WORKSPACES {
            return Err(CoreError::Invalid(format!("there are {MAX_WORKSPACES} workspaces already")).into());
        }
    } else if stored.is_none() {
        return Err(CoreError::NotFound(workspace.id).into());
    }
    let workspace = checked(workspace, stored)?;
    // One that has lost its combination to an action meanwhile can still be changed.
    if stored.is_none_or(|stored| stored.hotkey != workspace.hotkey) {
        let others = all.iter().filter(|other| other.id != workspace.id).map(|other| &other.hotkey);
        check_hotkey(&workspace.hotkey, settings.hotkeys.values().chain(others))?;
    }
    Ok(workspace)
}

/// The same combination can be written in several ways.
fn check_hotkey<'a>(keys: &str, used: impl Iterator<Item = &'a String>) -> Result<()> {
    if keys.is_empty() {
        return Ok(());
    }
    let Ok(shortcut) = keys.parse::<Shortcut>() else {
        return Err(CoreError::Invalid("this is not a hotkey".into()).into());
    };
    if used.filter_map(|other| other.parse().ok()).any(|other: Shortcut| other == shortcut) {
        return Err(CoreError::Invalid("this hotkey is in use already".into()).into());
    }
    Ok(())
}

fn to_value(workspace: &Workspace) -> Result<Value> {
    serde_json::to_value(workspace).map_err(|error| AppError::msg(error.to_string()))
}

/// Tells everything that shows or starts workspaces.
fn changed(app: &AppHandle) {
    let _ = app.emit("workspaces", list(app));
    hotkeys::register(app, &app.state::<AppState>().settings());
    tray::rebuild(app);
}

/// The user has seen every target of a workspace from a file and allows it.
pub fn confirm(app: &AppHandle, id: &str) -> Result<Workspace> {
    let confirmed = {
        let state = app.state::<AppState>();
        let mut all = lock(&state.workspaces);
        if !all.list().iter().any(|workspace| workspace.id == id) {
            return Err(CoreError::NotFound(id.to_owned()).into());
        }
        all.save(json!({ "id": id, "confirmed": true }), now_ms())?
    };
    changed(app);
    Ok(confirmed)
}

/// Deletes a workspace and its places in the dock.
pub fn remove(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<AppState>();
    lock(&state.workspaces).delete(id)?;
    run::forget(app, id);
    changed(app);
    change_pins(app, id, |_| false)
}

/// Returns at once, the work goes on beside it and reports with `workspace:state`. Errors: an unknown id,
/// `another workspace is being set up`, the module is off, and `unconfirmed`, which also opens the question
/// in the hub.
pub fn start(app: &AppHandle, id: &str) -> Result<()> {
    let workspace = find_startable(&list(app), id, &app.state::<AppState>().settings());
    if matches!(&workspace, Err(AppError::Message(text)) if text == UNCONFIRMED) {
        windows::open_hub(app, Some("workspaces".into()), Some(id.to_owned()));
    }
    run::start(app, workspace?)
}

const UNCONFIRMED: &str = "unconfirmed";

fn find_startable(all: &[Workspace], id: &str, settings: &Settings) -> Result<Workspace> {
    if !enabled(settings, ModuleId::Workspaces) {
        return Err(AppError::msg("workspaces are switched off"));
    }
    let workspace = all.iter().find(|workspace| workspace.id == id);
    let workspace = workspace.ok_or_else(|| CoreError::NotFound(id.to_owned()))?;
    if !workspace.confirmed {
        return Err(AppError::msg(UNCONFIRMED));
    }
    Ok(workspace.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace(id: &str, hotkey: &str) -> Workspace {
        Workspace {
            id: id.into(),
            name: "Work".into(),
            hotkey: hotkey.into(),
            confirmed: true,
            ..Workspace::default()
        }
    }

    fn refusal(workspace: Workspace, all: &[Workspace]) -> String {
        let result = admit(workspace, all, &Settings::default());
        result.err().map(|error| error.to_string()).unwrap_or_default()
    }

    #[test]
    fn hotkeys_never_collide() {
        let all = [workspace("a", "Ctrl+Alt+1"), workspace("b", "")];
        for (keys, error) in [
            ("", ""),
            ("Ctrl+Alt+2", ""),
            ("Alt+Ctrl+1", "this hotkey is in use already"),
            ("ctrl+alt+1", "this hotkey is in use already"),
            // The palette, in another order.
            ("Alt+Ctrl+Space", "this hotkey is in use already"),
            ("Ctrl+Nonsense", "this is not a hotkey"),
            ("Shift+A", "this is not a hotkey"),
        ] {
            assert_eq!(refusal(workspace("b", keys), &all), error, "{keys}");
            assert_eq!(refusal(workspace("", keys), &all), error, "a new one with {keys}");
        }
        assert_eq!(refusal(workspace("a", "Ctrl+Alt+1"), &all), "", "its own one");
        // An action was given the combination later. Everything else can still be changed.
        let lost = [workspace("a", "Ctrl+Alt+Space")];
        assert_eq!(refusal(workspace("a", "Ctrl+Alt+Space"), &lost), "");
    }

    #[test]
    fn there_is_a_limit_and_no_ghost() {
        let all: Vec<_> = (0..MAX_WORKSPACES).map(|n| workspace(&format!("w{n}"), "")).collect();
        assert_eq!(refusal(workspace("", ""), &all), "there are 20 workspaces already");
        assert_eq!(refusal(workspace("", ""), &all[1..]), "");
        assert_eq!(refusal(workspace("w3", ""), &all), "");
        assert!(admit(workspace("gone", ""), &all, &Settings::default()).is_err());
    }

    #[test]
    fn the_ui_cannot_confirm() {
        let stored = Workspace {
            confirmed: false,
            ..workspace("a", "")
        };
        let admitted = admit(workspace("a", ""), &[stored], &Settings::default()).unwrap();
        assert!(!admitted.confirmed);
        assert!(admit(workspace("", ""), &[], &Settings::default()).unwrap().confirmed);
    }

    #[test]
    fn a_workspace_starts_only_when_it_may() {
        let foreign = Workspace {
            confirmed: false,
            ..workspace("b", "")
        };
        let all = [workspace("a", ""), foreign];
        let mut settings = Settings::default();
        let error = |id: &str, settings: &Settings| find_startable(&all, id, settings).err().map(|error| error.to_string());
        assert_eq!(error("a", &settings), None);
        assert_eq!(error("b", &settings).as_deref(), Some("unconfirmed"));
        assert!(error("c", &settings).is_some());
        settings.modules.insert(ModuleId::Workspaces, false);
        assert_eq!(error("a", &settings).as_deref(), Some("workspaces are switched off"));
    }
}
