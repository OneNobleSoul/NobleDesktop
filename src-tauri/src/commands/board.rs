//! Mood boards and their pictures.

use std::io::Read;
use std::path::{Path, PathBuf};

use base64::Engine;
use noble_core::boards::{BoardDoc, BoardImage, BoardInfo, MAX_PICTURE_BYTES};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use super::blocking;
use crate::boards::{add_picture, picture_path, store_of};
use crate::error::{AppError, Result};
use crate::media;
use crate::state::{now_ms, AppState};

/// Largest picture of a whole board.
const MAX_EXPORT_BYTES: usize = 200 * 1024 * 1024;

#[tauri::command]
pub async fn board_list(app: AppHandle) -> Result<Vec<BoardInfo>> {
    blocking(move || Ok(store_of(&app).list()?)).await
}

#[tauri::command]
pub async fn board_load(app: AppHandle, id: String) -> Result<BoardDoc> {
    blocking(move || Ok(store_of(&app).load(&id)?)).await
}

#[tauri::command]
pub async fn board_save(app: AppHandle, doc: BoardDoc) -> Result<BoardInfo> {
    blocking(move || {
        let info = store_of(&app).save(doc, now_ms())?;
        app.emit("boards", ())?;
        Ok(info)
    })
    .await
}

#[tauri::command]
pub async fn board_delete(app: AppHandle, id: String) -> Result<()> {
    blocking(move || {
        store_of(&app).delete(&id)?;
        Ok(app.emit("boards", ())?)
    })
    .await
}

#[tauri::command]
pub async fn board_inbox(app: AppHandle) -> Result<Vec<BoardImage>> {
    blocking(move || Ok(store_of(&app).take_inbox()?)).await
}

/// Takes either a file of the user or the content itself.
#[tauri::command]
pub async fn board_image_add(app: AppHandle, path: Option<PathBuf>, data: Option<String>, source: String) -> Result<BoardImage> {
    blocking(move || {
        let bytes = match (path, data) {
            (Some(path), _) if path.is_absolute() => read_limited(&path, MAX_PICTURE_BYTES)?,
            (None, Some(data)) => from_data_url(&data, MAX_PICTURE_BYTES)?,
            _ => return Err(AppError::msg("there is no picture to add")),
        };
        add_picture(&app, &bytes, &source)
    })
    .await
}

#[tauri::command]
pub async fn board_image_url(app: AppHandle, file: String) -> Result<String> {
    Ok(media::publish(&app.state::<AppState>(), picture_path(&app, &file)?))
}

#[tauri::command]
pub async fn board_image_save(app: AppHandle, file: String, name: String) -> Result<Option<PathBuf>> {
    blocking(move || {
        let picture = picture_path(&app, &file)?;
        let extension = picture.extension().and_then(|e| e.to_str()).unwrap_or("png");
        let Some(target) = ask_where(&app, &name, extension) else {
            return Ok(None);
        };
        std::fs::copy(&picture, &target)?;
        Ok(Some(target))
    })
    .await
}

#[tauri::command]
pub async fn board_image_copy(app: AppHandle, file: String) -> Result<()> {
    blocking(move || {
        let bytes = std::fs::read(picture_path(&app, &file)?)?;
        Ok(noble_win::clipboard::write_png(&noble_image::to_png(&bytes)?)?)
    })
    .await
}

#[tauri::command]
pub async fn board_export(app: AppHandle, name: String, data: String) -> Result<Option<PathBuf>> {
    blocking(move || {
        let bytes = from_data_url(&data, MAX_EXPORT_BYTES)?;
        if noble_image::probe(&bytes)?.extension != "png" {
            return Err(AppError::msg("the board could not be drawn"));
        }
        let Some(target) = ask_where(&app, &name, "png") else {
            return Ok(None);
        };
        // Not `write_atomic`: that would put its backup next to files of the user.
        std::fs::write(&target, bytes)?;
        Ok(Some(target))
    })
    .await
}

fn ask_where(app: &AppHandle, name: &str, extension: &str) -> Option<PathBuf> {
    let dialog = app
        .dialog()
        .file()
        .add_filter(extension.to_uppercase(), &[extension])
        .set_file_name(format!("{}.{extension}", file_stem(name)));
    dialog.blocking_save_file()?.into_path().ok()
}

/// A name Windows accepts for a file, made from what the user calls the board.
fn file_stem(name: &str) -> String {
    let allowed = |c: char| !c.is_control() && !r#"<>:"/\|?*"#.contains(c);
    let clean: String = name.chars().filter(|c| allowed(*c)).take(80).collect();
    let clean = clean.trim_matches([' ', '.']);
    if clean.is_empty() {
        "NobleDesktop".into()
    } else {
        clean.into()
    }
}

/// Reads one byte more than allowed at most, so a huge file is refused without loading it.
fn read_limited(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn from_data_url(data: &str, limit: usize) -> Result<Vec<u8>> {
    let damaged = || AppError::msg("the picture arrived damaged");
    let content = data
        .strip_prefix("data:")
        .and_then(|rest| rest.split_once(";base64,"))
        .ok_or_else(damaged)?
        .1;
    if content.len() / 4 * 3 > limit {
        return Err(AppError::msg("the picture is too large"));
    }
    base64::engine::general_purpose::STANDARD.decode(content).map_err(|_| damaged())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_urls_are_checked() {
        assert_eq!(from_data_url("data:image/png;base64,AAEC", 10).unwrap(), [0, 1, 2]);
        assert_eq!(
            from_data_url("data:image/png;base64,AAECAAEC", 3).unwrap_err().to_string(),
            "the picture is too large"
        );
        for bad in [
            "",
            "AAEC",
            "data:image/png,AAEC",
            "data:image/png;base64,???",
            "https://example.org/a.png",
        ] {
            assert!(from_data_url(bad, 10).is_err(), "{bad}");
        }
    }

    #[test]
    fn board_names_become_file_names() {
        assert_eq!(file_stem("Küche: Farben / Ideen?"), "Küche Farben  Ideen");
        assert_eq!(file_stem(r"..\..\x"), "x");
        assert_eq!(file_stem(" .. "), "NobleDesktop");
    }
}
