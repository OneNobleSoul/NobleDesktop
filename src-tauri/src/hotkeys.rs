//! Global keyboard shortcuts.

use noble_core::model::{ModuleId, Settings};
use noble_core::workspaces::Workspace;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::log::log;
use crate::state::{lock, AppState};
use crate::windows::enabled;
use crate::{actions, workspaces};

/// Releases all shortcuts, for example while the user records a new one.
pub fn pause(app: &AppHandle) {
    on_main_thread(app, release);
}

/// Replaces all registered shortcuts, also those of the workspaces. The companion tells about combinations
/// taken by other programs.
pub fn register(app: &AppHandle, settings: &Settings) {
    let settings = settings.clone();
    on_main_thread(app, move |app| replace(app, &settings));
}

/// The plugin holds a lock while it waits for the main thread. When a shortcut is pressed at that
/// moment, the main thread waits for this lock, so only the main thread may call the plugin.
fn on_main_thread(app: &AppHandle, job: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    if let Err(error) = app.run_on_main_thread(move || job(&handle)) {
        log!("hotkeys: {error}");
    }
}

fn release(app: &AppHandle) {
    if let Err(error) = app.global_shortcut().unregister_all() {
        log!("hotkeys: {error}");
    }
}

fn replace(app: &AppHandle, settings: &Settings) {
    release(app);
    let mut taken = Vec::new();
    let mut add = |keys: &str, job: Box<dyn Fn(&AppHandle) + Send + Sync>| {
        let result = app.global_shortcut().on_shortcut(keys, move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                job(app);
            }
        });
        if let Err(error) = result {
            log!("hotkey {keys}: {error}");
            let text = if crate::tray::is_german(settings) {
                format!("{keys} ist schon von einem anderen Programm belegt.")
            } else {
                format!("{keys} is already used by another program.")
            };
            crate::services::say(app, text);
            taken.push(keys.to_owned());
        }
    };
    for (action, keys) in &settings.hotkeys {
        if !keys.is_empty() && available(settings, action) {
            let action = action.clone();
            add(keys, Box::new(move |app| actions::hotkey(app, &action)));
        }
    }
    for (id, keys) in of_workspaces(settings, workspaces::list(app)) {
        add(&keys, Box::new(move |app| actions::start_workspace(app, &id)));
    }
    let _ = app.emit("hotkeys:taken", &taken);
    lock(&app.state::<AppState>().runtime).taken_hotkeys = taken;
}

/// Id and combination of every workspace that may be started with one. It has to be confirmed, and a
/// combination stays with the action or the workspace that has it already.
fn of_workspaces(settings: &Settings, workspaces: Vec<Workspace>) -> Vec<(String, String)> {
    if !enabled(settings, ModuleId::Workspaces) {
        return Vec::new();
    }
    // The same combination can be written in several ways.
    let mut used: Vec<Shortcut> = settings.hotkeys.values().filter_map(|keys| keys.parse().ok()).collect();
    let is_free = |workspace: &Workspace| match workspace.hotkey.parse::<Shortcut>() {
        Ok(shortcut) if workspace.confirmed && !used.contains(&shortcut) => {
            used.push(shortcut);
            true
        }
        _ => false,
    };
    workspaces
        .into_iter()
        .filter(is_free)
        .map(|workspace| (workspace.id, workspace.hotkey))
        .collect()
}

fn available(settings: &Settings, action: &str) -> bool {
    match action {
        "clipboard" => enabled(settings, ModuleId::Clipboard),
        "shelf" => enabled(settings, ModuleId::Shelf),
        "mixer" => enabled(settings, ModuleId::Mixer),
        "focus" => enabled(settings, ModuleId::Focus),
        "quick" => enabled(settings, ModuleId::Quick),
        "board" => enabled(settings, ModuleId::Board),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspaces_take_what_is_left() {
        let workspace = |id: &str, hotkey: &str, confirmed| Workspace {
            id: id.into(),
            hotkey: hotkey.into(),
            confirmed,
            ..Workspace::default()
        };
        let all = || {
            vec![
                workspace("a", "Ctrl+Alt+1", true),
                workspace("b", "Alt+Ctrl+1", true),
                workspace("c", "Ctrl+Alt+2", false),
                workspace("d", "", true),
                workspace("e", "nonsense", true),
                workspace("f", "Alt+Ctrl+Space", true),
                workspace("g", "Ctrl+Alt+3", true),
            ]
        };
        let mut settings = Settings::default();
        let pair = |id: &str, keys: &str| (id.to_owned(), keys.to_owned());
        assert_eq!(
            of_workspaces(&settings, all()),
            [pair("a", "Ctrl+Alt+1"), pair("g", "Ctrl+Alt+3")],
            "twice, unconfirmed, empty, unreadable and the one of the palette"
        );
        settings.modules.insert(ModuleId::Workspaces, false);
        assert!(of_workspaces(&settings, all()).is_empty());
    }
}
