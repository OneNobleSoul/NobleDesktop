//! Cutting out and enlarging pictures of the boards, and the web window they come from.

use std::sync::Mutex;

use noble_core::boards::{BoardImage, MAX_PICTURE_BYTES};
use tauri::AppHandle;

use super::blocking;
use crate::boards::{add_picture, picture_path};
use crate::error::Result;
use crate::state::lock;
use crate::web;

#[tauri::command]
pub async fn board_image_cutout(app: AppHandle, file: String) -> Result<BoardImage> {
    change(app, file, noble_image::cutout).await
}

#[tauri::command]
pub async fn board_image_enlarge(app: AppHandle, file: String) -> Result<BoardImage> {
    change(app, file, |bytes| noble_image::enlarge(bytes, MAX_PICTURE_BYTES)).await
}

#[tauri::command]
pub async fn web_open(app: AppHandle, url: String) -> Result<()> {
    blocking(move || web::open(&app, &url)).await
}

/// Stores the result as a new picture, the original stays.
async fn change(app: AppHandle, file: String, work: fn(&[u8]) -> noble_image::Result<Vec<u8>>) -> Result<BoardImage> {
    /// One picture after the other, each needs a processor core and up to half a gigabyte.
    static TURN: Mutex<()> = Mutex::new(());
    blocking(move || {
        let _turn = lock(&TURN);
        let bytes = std::fs::read(picture_path(&app, &file)?)?;
        let result = {
            let _calm = Background::begin();
            work(&bytes)?
        };
        add_picture(&app, &result, "")
    })
    .await
}

/// Lets the programs the user works with go first, as long as it exists.
struct Background;

impl Background {
    fn begin() -> Self {
        set_background(true);
        Self
    }
}

impl Drop for Background {
    fn drop(&mut self) {
        // The thread goes back to a pool, also after a panic.
        set_background(false);
    }
}

#[cfg(windows)]
fn set_background(on: bool) {
    use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_NORMAL};
    let priority = if on { THREAD_PRIORITY_BELOW_NORMAL } else { THREAD_PRIORITY_NORMAL };
    // SAFETY: the pseudo handle of the own thread is always valid. If it fails, nothing changes.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), priority) };
}

#[cfg(not(windows))]
fn set_background(_on: bool) {}
