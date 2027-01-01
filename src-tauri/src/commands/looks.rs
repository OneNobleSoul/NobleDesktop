use noble_core::looks;
use noble_core::model::{AppearancePart, Look, Settings};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

use super::blocking;
use crate::error::Result;
use crate::state::{lock, AppState};
use crate::{actions, tray};

#[tauri::command]
pub async fn list_looks(state: State<'_, AppState>) -> Result<Vec<Look>> {
    Ok(lock(&state.looks).list())
}

#[tauri::command]
pub async fn apply_look(app: AppHandle, id: String, keep: Vec<AppearancePart>) -> Result<Settings> {
    actions::apply_look(&app, &id, &keep)
}

#[tauri::command]
pub async fn undo_look(app: AppHandle) -> Result<Settings> {
    actions::undo_look(&app)
}

#[tauri::command]
pub async fn save_look(app: AppHandle, state: State<'_, AppState>, look: Look) -> Result<Look> {
    let saved = lock(&state.looks).save(look)?;
    changed(&app)?;
    Ok(saved)
}

#[tauri::command]
pub async fn delete_look(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<()> {
    lock(&state.looks).delete(&id)?;
    changed(&app)
}

#[tauri::command]
pub async fn export_look(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<Option<String>> {
    let look = lock(&state.looks).get(&id).cloned().ok_or(noble_core::CoreError::NotFound(id))?;
    blocking(move || {
        let dialog = app
            .dialog()
            .file()
            .add_filter("NobleDesktop Look", &["json"])
            .set_file_name(format!("{}.json", look.id));
        let Some(path) = dialog.blocking_save_file().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        // Not `write_atomic`: that would put its backup next to files of the user.
        std::fs::write(&path, looks::serialize_look(&look)?)?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

#[tauri::command]
pub async fn import_look(app: AppHandle) -> Result<Option<Look>> {
    blocking(move || {
        use tauri::Manager;
        let dialog = app.dialog().file().add_filter("NobleDesktop Look", &["json"]);
        let Some(path) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        let bytes = read_limited(&path, looks::MAX_FILE_BYTES)?;
        let look = lock(&app.state::<AppState>().looks).import(&bytes)?;
        changed(&app)?;
        Ok(Some(look))
    })
    .await
}

/// Reads one byte more than allowed at most, so a huge file is refused without loading it.
fn read_limited(path: &std::path::Path, limit: usize) -> Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn changed(app: &AppHandle) -> Result<()> {
    app.emit("looks", ())?;
    tray::rebuild(app);
    Ok(())
}
