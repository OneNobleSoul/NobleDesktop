#![allow(dead_code)] // stub: P2
//! Sets what the user wants while a game runs, and gives it back after it.

use noble_core::model::{GameProfile, Settings};
use tauri::{AppHandle, Manager};

use crate::state::{AppState, Paths};

/// `name` is the name of the game.
pub fn begin(_app: &AppHandle, _profile: &GameProfile, _name: &str) {}

/// Called on every step while nothing changes, also without a game.
pub fn follow(_app: &AppHandle) {}

pub fn end(_app: &AppHandle, _profile: &GameProfile) {}

/// For the start: gives back the look a game has left behind. An import brings a look of its own.
pub fn settle(_app: &AppHandle, _was_imported: bool) {}

/// For the end of the app, while the game goes on. Runs on the main thread and may wait for no window.
pub fn leave(_app: &AppHandle) {}

/// The settings with the look of the user instead of the one for a game.
pub fn own_settings(app: &AppHandle) -> Settings {
    app.state::<AppState>().settings()
}

/// True while a game has a look of its own, and looks by time have to wait.
pub fn holds_look(_app: &AppHandle) -> bool {
    false
}

/// The user has chosen all settings anew, so no look from before the game comes back.
pub fn let_go(app: &AppHandle) {
    forget(&app.state::<AppState>().paths);
}

/// Without its copies, or the next start would read the look from one of them.
fn forget(paths: &Paths) {
    let file = paths.game_profile_file();
    for copy in [&file, &file.with_extension("json.bak"), &file.with_extension("json.corrupt")] {
        let _ = std::fs::remove_file(copy);
    }
}
