//! Sets what the user wants while a game runs, and gives it back after it.
//!
//! Every part goes back on its own, and only where it is still as the game got it. The look from before is
//! also in a file, for the next start after a crash. Night light and discreet mode end with the app anyway.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use noble_core::looks::KeptLook;
use noble_core::model::{GameProfile, Settings};
use noble_core::store::{read_json, write_json, SettingsStore};
use noble_core::CoreError;
use tauri::{AppHandle, Manager};

use super::volumes;
use crate::actions::UNDO_STEPS;
use crate::error::Result;
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, AppState, Paths};
use crate::{discreet, services, sync, watchdog, worker, workspaces};

/// The look from before the game that runs. Only changed while the settings are locked, so that both belong
/// together. The file could differ in the last digit of a number.
static KEPT: Mutex<Option<KeptLook>> = Mutex::new(None);

/// The app ends. A game that starts now gets nothing any more.
static LEFT: AtomicBool = AtomicBool::new(false);

/// `name` is the name of the game.
pub fn begin(app: &AppHandle, profile: &GameProfile, name: &str) {
    if !profile.look_id.is_empty() {
        if let Err(error) = set_look(app, &profile.look_id) {
            log!("look for a game: {error}");
        }
    }
    volumes::begin();
    follow(app);
    if profile.true_colors {
        lock(&app.state::<AppState>().runtime).true_colors = true;
        worker::queue(app, services::apply_night_light);
    }
    if profile.discreet {
        discreet::set_game(app, Some(name));
    }
}

/// Called on every step while nothing changes, also without a game.
pub fn follow(app: &AppHandle) {
    let state = app.state::<AppState>();
    let profile = lock(&state.runtime).profile.clone();
    if !LEFT.load(Ordering::Relaxed) && profile.as_ref().is_none_or(|profile| profile.look_id.is_empty()) {
        // Only does something when the settings could not be saved at the end of a game, which is in the log.
        let _ = give_back_look(app);
    }
    let wanted = profile.map(|profile| profile.volumes).unwrap_or_default();
    if wanted.is_empty() || LEFT.load(Ordering::Relaxed) {
        return volumes::settle(&state.journal);
    }
    volumes::follow(&state.journal, &wanted);
    if restore::is_changed(&state.journal, Change::Volumes) {
        watchdog::start();
    }
}

pub fn end(app: &AppHandle) {
    if let Err(error) = give_back_look(app) {
        log!("look from before a game: {error}");
    }
    let state = app.state::<AppState>();
    volumes::settle(&state.journal);
    // Somebody who has changed the night light meanwhile has ended the pause.
    let had_true_colors = std::mem::take(&mut lock(&state.runtime).true_colors);
    if had_true_colors {
        worker::queue(app, services::apply_night_light);
    }
    discreet::set_game(app, None);
}

fn set_look(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<AppState>();
    let look = lock(&state.looks).get(id).cloned();
    let look = look.ok_or_else(|| CoreError::NotFound(id.to_owned()))?;
    sync::update(app, |store| {
        let mut kept = lock(&KEPT);
        let mut next = store.get().clone();
        if next.active_look.as_deref() == Some(id) || LEFT.load(Ordering::Relaxed) {
            return Ok(());
        }
        if let Some(older) = kept.take() {
            // The settings could not be saved at the end of the game before.
            older.give_back(&mut next);
        }
        let look = KeptLook::apply(&mut next, &look);
        // First, so that a crash in between is harmless.
        write_json(&state.paths.game_profile_file(), &look)?;
        store.replace(next)?;
        *kept = Some(look);
        Ok(())
    })?;
    Ok(())
}

fn give_back_look(app: &AppHandle) -> Result<()> {
    if lock(&KEPT).is_none() {
        return Ok(());
    }
    let state = app.state::<AppState>();
    let mut kept = None;
    sync::update(app, |store| {
        kept = lock(&KEPT).clone();
        kept.as_ref().map_or(Ok(()), |kept| put_back(&state, store, kept))
    })?;
    if let Some(kept) = kept {
        // A workspace that was started during the game leads back to the look of the game.
        workspaces::mend_look(app, |face| kept.mend(face));
    }
    Ok(())
}

/// The look from before goes into the settings, and where nobody would see it again onto the steps of "undo".
fn put_back(state: &AppState, store: &mut SettingsStore, kept: &KeptLook) -> noble_core::Result<()> {
    let mut next = store.get().clone();
    let lost = kept.give_back(&mut next);
    if next != *store.get() {
        store.replace(next)?;
    }
    *lock(&KEPT) = None;
    forget(&state.paths);
    let mut undo = lock(&state.undo);
    undo.iter_mut().for_each(|face| kept.mend(face));
    if let Some(lost) = lost.filter(|lost| !undo.contains(lost)) {
        if undo.len() == UNDO_STEPS {
            undo.remove(0);
        }
        undo.push(lost.clone());
    }
    Ok(())
}

/// For the start: gives back the look a game has left behind. An import brings a look of its own.
pub fn settle(app: &AppHandle, was_imported: bool) {
    let state = app.state::<AppState>();
    let file = state.paths.game_profile_file();
    if was_imported {
        return forget(&state.paths);
    }
    match read_json::<KeptLook>(&file) {
        Ok(Some(kept)) => {
            let result = put_back(&state, &mut lock(&state.settings), &kept);
            match result {
                Ok(()) => log!("the look from before a game is back"),
                Err(error) => {
                    log!("look from before a game: {error}");
                    *lock(&KEPT) = Some(kept);
                }
            }
        }
        // Also takes away a damaged file.
        Ok(None) => forget(&state.paths),
        Err(error) => log!("look from before a game: {error}"),
    }
}

/// For the end of the app, while the game goes on. Runs on the main thread and may wait for no window.
pub fn leave(app: &AppHandle) {
    LEFT.store(true, Ordering::Relaxed);
    let state = app.state::<AppState>();
    lock(&state.runtime).profile = None;
    let mut store = lock(&state.settings);
    let kept = lock(&KEPT).clone();
    if let Some(kept) = kept {
        if let Err(error) = put_back(&state, &mut store, &kept) {
            log!("look from before a game: {error}");
        }
    }
}

/// The settings with the look of the user instead of the one for a game.
pub fn own_settings(app: &AppHandle) -> Settings {
    let state = app.state::<AppState>();
    let store = lock(&state.settings);
    let mut settings = store.get().clone();
    if let Some(kept) = &*lock(&KEPT) {
        kept.give_back(&mut settings);
    }
    settings
}

/// True while a game has a look of its own, and looks by time have to wait.
pub fn holds_look(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let look = lock(&state.runtime).profile.as_ref().map(|profile| profile.look_id.clone());
    look.is_some_and(|id| lock(&state.looks).get(&id).is_some())
}

/// The user has chosen all settings anew, so no look from before the game comes back.
pub fn let_go(app: &AppHandle) {
    let state = app.state::<AppState>();
    let _store = lock(&state.settings);
    *lock(&KEPT) = None;
    forget(&state.paths);
}

/// Without its copies, or the next start would read the look from one of them.
fn forget(paths: &Paths) {
    let file = paths.game_profile_file();
    for copy in [&file.with_extension("json.bak"), &file.with_extension("json.corrupt"), &file] {
        let _ = std::fs::remove_file(copy);
    }
}
