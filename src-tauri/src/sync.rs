//! Turns settings into reality: windows, pointer, taskbar, autostart, hotkeys and tray.

use std::sync::Mutex;

use noble_core::model::{Cursor, CursorShape, ModuleId, Settings};
use noble_core::store::SettingsStore;
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

use crate::error::Result;
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, AppState};
use crate::windows::{self, enabled};
use crate::{companion, hotkeys, messages, services, tray, worker};

/// Changes the settings, saves them, tells every window and applies the difference.
pub fn update(app: &AppHandle, change: impl FnOnce(&mut SettingsStore) -> noble_core::Result<()>) -> Result<Settings> {
    // Changes from several threads reach the windows in the order they were saved.
    static ORDER: Mutex<()> = Mutex::new(());
    let state = app.state::<AppState>();
    let (old, new) = {
        let _order = lock(&ORDER);
        let (old, new) = {
            let mut store = lock(&state.settings);
            let old = store.get().clone();
            change(&mut store)?;
            (old, store.get().clone())
        };
        if old != new {
            app.emit("settings", &new)?;
        }
        (old, new)
    };
    if old != new {
        apply(app, Some(&old), &new);
    }
    Ok(new)
}

/// Applies what differs between two versions. `None` applies everything, used at start.
pub fn apply(app: &AppHandle, old: Option<&Settings>, new: &Settings) {
    let changed = |differs: &dyn Fn(&Settings) -> bool| old.is_none_or(differs);

    if changed(&|o| {
        o.modules != new.modules
            || companion::placement(o) != companion::placement(new)
            || (o.dock.screens, &o.dock.monitors) != (new.dock.screens, &new.dock.monitors)
    }) {
        windows::reconcile(app);
    }
    if changed(&|o| o.modules != new.modules || o.messages != new.messages) {
        messages::reconcile(app);
    }
    let removed: Vec<String> = old
        .into_iter()
        .flat_map(|o| &o.messages)
        .filter(|s| !new.messages.iter().any(|n| n.id == s.id))
        .map(|s| s.id.clone())
        .collect();
    if !removed.is_empty() {
        messages::forget(app, removed);
    }
    if changed(&|o| wanted_cursor(o) != wanted_cursor(new)) {
        worker::queue(app, apply_cursor);
    }
    if changed(&|o| hides_taskbar(o) != hides_taskbar(new)) {
        worker::queue(app, apply_taskbar);
    }
    if changed(&|o| o.desktop.hide_icons != new.desktop.hide_icons) {
        worker::queue(app, apply_icons);
    }
    if changed(&|o| o.startup.autostart != new.startup.autostart) {
        worker::queue(app, apply_autostart);
    }
    if changed(&|o| o.focus != new.focus) {
        lock(&app.state::<AppState>().focus).configure(&new.focus);
        services::focus_changed(app);
    }
    if changed(&|o| o.hotkeys != new.hotkeys || o.modules != new.modules) {
        hotkeys::register(app, new);
    }
    if changed(&|o| o.language != new.language || o.active_look != new.active_look || o.modules != new.modules) {
        tray::rebuild(app);
    }
    let is_other_light =
        |o: &Settings| o.night_light != new.night_light || o.modules.get(&ModuleId::NightLight) != new.modules.get(&ModuleId::NightLight);
    if old.is_some_and(is_other_light) {
        // What the user sets now counts more than the colours for a game.
        lock(&app.state::<AppState>().runtime).true_colors = false;
    }
    if changed(&|o| is_other_light(o) || o.weather != new.weather) {
        worker::queue(app, services::apply_night_light);
    }
    if changed(&|o| o.discreet != new.discreet) {
        worker::queue(app, crate::discreet::refresh);
    }
    if changed(&|o| o.modules != new.modules || o.dock != new.dock || o.appearance.dock != new.appearance.dock) {
        crate::dock::layout(app);
    }
}

fn wanted_cursor(settings: &Settings) -> Cursor {
    if enabled(settings, ModuleId::Cursor) {
        settings.appearance.cursor.clone()
    } else {
        Cursor::default()
    }
}

/// The taskbar disappears only together with a dock that replaces it.
fn hides_taskbar(settings: &Settings) -> bool {
    settings.dock.hide_taskbar && enabled(settings, ModuleId::Dock)
}

fn report(what: &str, result: Result<()>) {
    if let Err(error) = result {
        log!("{what}: {error}");
    }
}

/// Pointer that is active at the moment, to skip steps while a colour is being dragged.
static APPLIED_CURSOR: Mutex<Option<Cursor>> = Mutex::new(None);

pub fn apply_cursor(app: &AppHandle) {
    let state = app.state::<AppState>();
    let cursor = wanted_cursor(&state.settings());
    if lock(&APPLIED_CURSOR).as_ref() == Some(&cursor) {
        return;
    }
    report("mouse pointer", set_cursor(&state, &cursor));
    *lock(&APPLIED_CURSOR) = Some(cursor);
}

fn set_cursor(state: &AppState, cursor: &Cursor) -> Result<()> {
    if cursor.shape == CursorShape::System {
        return restore::undo(&state.journal, Change::Cursor);
    }
    let dir = state.paths.cursors();
    let mut files = Vec::new();
    for (role, name, bytes) in noble_core::cursor::build_set(cursor) {
        let path = dir.join(name);
        std::fs::write(&path, bytes)?;
        files.push((role.registry_name(), path));
    }
    if !restore::is_changed(&state.journal, Change::Cursor) {
        restore::remember(&state.journal, Change::Cursor, "", noble_win::cursors::current()?)?;
    }
    noble_win::cursors::apply(&files)?;
    noble_win::cursors::set_base_size(cursor.size)?;
    Ok(())
}

pub fn apply_taskbar(app: &AppHandle) {
    let state = app.state::<AppState>();
    let hide = hides_taskbar(&state.settings()) && !lock(&state.runtime).hidden;
    let result = if hide {
        restore::remember(&state.journal, Change::Taskbar, "", json!(noble_win::taskbar::autohide()))
            .and_then(|()| Ok(noble_win::taskbar::hide()?))
            .inspect(|()| crate::watchdog::start())
    } else {
        restore::undo(&state.journal, Change::Taskbar)
    };
    report("taskbar", result);
    crate::dock::layout(app);
}

/// They come back while everything of ours is hidden.
pub fn hides_icons(app: &AppHandle, settings: &Settings) -> bool {
    settings.desktop.hide_icons && !lock(&app.state::<AppState>().runtime).hidden
}

pub fn apply_icons(app: &AppHandle) {
    let state = app.state::<AppState>();
    if !hides_icons(app, &state.settings()) {
        return report("desktop icons", restore::undo(&state.journal, Change::DesktopIcons));
    }
    // Icons the user has switched off in Windows are hidden already and must not come back.
    if noble_win::desktop::icons_visible() {
        let result = restore::remember(&state.journal, Change::DesktopIcons, "", json!(true))
            .and_then(|()| Ok(noble_win::desktop::set_icons_visible(false)?));
        report("desktop icons", result);
    }
    if restore::is_changed(&state.journal, Change::DesktopIcons) {
        crate::watchdog::start();
    }
}

/// The user may have switched the app off in the Task Manager. Then our own switch follows.
pub fn adopt_autostart(state: &AppState) {
    let mut store = lock(&state.settings);
    if store.get().startup.autostart && noble_win::autostart::is_blocked() {
        report(
            "start with Windows",
            store
                .patch(json!({ "startup": { "autostart": false } }))
                .map(|_| ())
                .map_err(Into::into),
        );
    }
}

fn apply_autostart(app: &AppHandle) {
    let state = app.state::<AppState>();
    let on = state.settings().startup.autostart;
    if on == noble_win::autostart::is_enabled() {
        return;
    }
    let result = if on {
        restore::remember(&state.journal, Change::Autostart, "", json!(false)).and_then(|()| {
            let exe = std::env::current_exe()?;
            Ok(noble_win::autostart::enable(&exe, &["--autostart"])?)
        })
    } else {
        restore::undo(&state.journal, Change::Autostart)
    };
    report("start with Windows", result);
}
