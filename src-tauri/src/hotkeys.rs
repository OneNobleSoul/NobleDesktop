//! Global keyboard shortcuts.

use noble_core::model::{ModuleId, Settings};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::actions;
use crate::log::log;
use crate::state::{lock, AppState};
use crate::windows::enabled;

/// Releases all shortcuts, for example while the user records a new one.
pub fn pause(app: &AppHandle) {
    on_main_thread(app, release);
}

/// Replaces all registered shortcuts. The companion tells about combinations taken by other programs.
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
    let shortcuts = app.global_shortcut();
    for (action, keys) in &settings.hotkeys {
        if keys.is_empty() || !available(settings, action) {
            continue;
        }
        let name = action.clone();
        let result = shortcuts.on_shortcut(keys.as_str(), move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                actions::hotkey(app, &name);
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
            taken.push(keys.clone());
        }
    }
    let _ = app.emit("hotkeys:taken", &taken);
    lock(&app.state::<AppState>().runtime).taken_hotkeys = taken;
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
