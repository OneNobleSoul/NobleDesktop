use noble_core::games;
use noble_core::model::{ClipEntry, ClipKind, GamesSettings};
use noble_win::appwindows::{self, WindowKind};
use tauri::{AppHandle, Emitter, Manager, State};

use super::{blocking, data_url};
use crate::error::{AppError, Result};
use crate::state::{lock, AppState};
use crate::windows;

fn find(state: &AppState, id: &str) -> Result<ClipEntry> {
    lock(&state.clips)
        .entries()
        .iter()
        .find(|c| c.id == id)
        .cloned()
        .ok_or_else(|| AppError::msg("this entry no longer exists"))
}

fn image(state: &AppState, entry: &ClipEntry) -> Result<Vec<u8>> {
    let sealed = std::fs::read(state.paths.clip_images().join(&entry.image))?;
    Ok(noble_win::secret::unprotect(&sealed)?)
}

fn copy(state: &AppState, id: &str) -> Result<()> {
    let entry = find(state, id)?;
    match entry.kind {
        ClipKind::Image => noble_win::clipboard::write_png(&image(state, &entry)?)?,
        ClipKind::Files => noble_win::clipboard::write_files(&entry.text.lines().map(Into::into).collect::<Vec<_>>())?,
        _ => noble_win::clipboard::write_text(&entry.text)?,
    }
    Ok(())
}

fn deleted(app: &AppHandle, state: &AppState, images: &[String]) -> Result<()> {
    state.remove_clip_images(images);
    state.save_clips_for_good()?;
    app.emit("clipboard", ())?;
    Ok(())
}

#[tauri::command]
pub async fn clip_list(state: State<'_, AppState>, query: String, limit: usize) -> Result<Vec<ClipEntry>> {
    Ok(lock(&state.clips).list(&query, limit).into_iter().cloned().collect())
}

#[tauri::command]
pub async fn copy_secret(text: String) -> Result<()> {
    Ok(noble_win::clipboard::write_secret(&text)?)
}

#[tauri::command]
pub async fn clip_copy(app: AppHandle, id: String) -> Result<()> {
    blocking(move || copy(&app.state::<AppState>(), &id)).await
}

/// The window that had the keyboard before our panel. `None` when only copying is left: nothing is ever pressed
/// in a game, and a program without a name could be one.
pub(super) fn paste_target(app: &AppHandle) -> Option<(isize, WindowKind)> {
    let state = app.state::<AppState>();
    let target = lock(&state.runtime).paste_target;
    let kind = appwindows::kind(target)?;
    may_press_keys(&kind.process, &state.settings().games).then_some((target, kind))
}

/// Also false for a game the user has taken off the list.
fn may_press_keys(process: &str, settings: &GamesSettings) -> bool {
    !process.is_empty() && !games::is_game(process, settings)
}

#[tauri::command]
pub async fn clip_paste(app: AppHandle, id: String) -> Result<()> {
    blocking(move || {
        copy(&app.state::<AppState>(), &id)?;
        let target = paste_target(&app);
        windows::hide_flyout(&app)?;
        match target {
            Some((window, _)) => Ok(appwindows::paste_into(window)?),
            None => Ok(()),
        }
    })
    .await
}

#[tauri::command]
pub async fn clip_pin(app: AppHandle, state: State<'_, AppState>, id: String, pinned: bool) -> Result<()> {
    lock(&state.clips).pin(&id, pinned);
    state.save_clips()?;
    app.emit("clipboard", ())?;
    Ok(())
}

#[tauri::command]
pub async fn clip_delete(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<()> {
    let removed = lock(&state.clips).delete(&id);
    deleted(&app, &state, &removed)
}

#[tauri::command]
pub async fn clip_clear(app: AppHandle, state: State<'_, AppState>, keep_pinned: bool) -> Result<()> {
    let removed = lock(&state.clips).clear(keep_pinned);
    deleted(&app, &state, &removed)
}

#[tauri::command]
pub async fn clip_image(state: State<'_, AppState>, id: String) -> Result<String> {
    let entry = find(&state, &id)?;
    Ok(data_url("image/png", &image(&state, &entry)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_key_is_pressed_in_a_game() {
        let settings = GamesSettings {
            extra: vec!["my game.exe".into()],
            skip: vec!["valorant".into()],
            ..GamesSettings::default()
        };
        for program in [
            "notepad.exe",
            "cmd.exe",
            "windowsterminal.exe",
            "explorer.exe",
            "riotclientservices.exe",
        ] {
            assert!(may_press_keys(program, &settings), "{program}");
        }
        for program in ["cs2.exe", "valorant-win64-shipping.exe", "my game.exe", ""] {
            assert!(!may_press_keys(program, &settings), "{program}");
        }
    }
}
