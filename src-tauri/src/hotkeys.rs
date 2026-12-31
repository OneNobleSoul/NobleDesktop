//! Global keyboard shortcuts.

use noble_core::model::{ModuleId, Settings};
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::actions;
use crate::log::log;
use crate::windows::enabled;

/// Releases all shortcuts, for example while the user records a new one.
pub fn pause(app: &AppHandle) {
    if let Err(error) = app.global_shortcut().unregister_all() {
        log!("hotkeys: {error}");
    }
}

/// Replaces all registered shortcuts. The companion tells about combinations taken by other programs.
pub fn register(app: &AppHandle, settings: &Settings) {
    pause(app);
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
        }
    }
}

fn available(settings: &Settings, action: &str) -> bool {
    match action {
        "clipboard" => enabled(settings, ModuleId::Clipboard),
        "shelf" => enabled(settings, ModuleId::Shelf),
        "mixer" => enabled(settings, ModuleId::Mixer),
        "focus" => enabled(settings, ModuleId::Focus),
        _ => true,
    }
}
