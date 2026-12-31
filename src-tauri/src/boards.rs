//! Folder and inbox of the mood boards.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;

use noble_core::boards::{BoardImage, BoardStore, MAX_PICTURE_BYTES};
use tauri::{AppHandle, Emitter, Manager};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, AppState};

struct Boards(Mutex<BoardStore>);

pub fn start(app: &AppHandle) {
    let store = BoardStore::new(&app.state::<AppState>().paths.data);
    app.manage(Boards(Mutex::new(store)));
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = store_of(&app).remove_unused(SystemTime::now()) {
            log!("pictures of the boards: {error}");
        }
    });
}

/// Held while files are written, so two saves of the same board never overlap.
pub fn store_of(app: &AppHandle) -> MutexGuard<'_, BoardStore> {
    lock(&app.state::<Boards>().inner().0)
}

/// Puts a picture into the folder of the boards. `source` is the page it comes from, or empty.
pub fn add_picture(app: &AppHandle, bytes: &[u8], source: &str) -> Result<BoardImage> {
    if bytes.len() > MAX_PICTURE_BYTES {
        return Err(AppError::msg("the picture is too large"));
    }
    let info = noble_image::probe(bytes)?;
    Ok(store_of(app).add_picture(bytes, info.extension, (info.width, info.height), source)?)
}

/// File of a picture. Refuses every name the app did not generate itself.
pub fn picture_path(app: &AppHandle, file: &str) -> Result<PathBuf> {
    Ok(store_of(app).picture(file)?)
}

/// Keeps a picture from the web window until a board is open.
pub fn receive(app: &AppHandle, bytes: &[u8], source: &str) -> Result<()> {
    let image = add_picture(app, bytes, source)?;
    store_of(app).push_inbox(image)?;
    app.emit("board:inbox", ())?;
    Ok(())
}
