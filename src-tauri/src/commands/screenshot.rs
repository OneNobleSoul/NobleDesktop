//! Screenshots and the windows to edit them.

use serde::Serialize;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, State, WebviewWindow};

use super::{blocking, only_in, only_shot};
use crate::error::{AppError, Result};
use crate::screenshot::{answered, gone, save, start};
use crate::state::{lock, AppState};
use crate::windows::{FLYOUT, HUB};
use crate::{log::log, media};

/// A picture with as many pixels as we allow has less, even when it is nothing but noise.
const MAX_PNG: usize = 200 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct ShotInfo {
    /// Only works in the window of this picture.
    pub url: String,
    pub width: u32,
    pub height: u32,
    /// Of its monitor.
    pub scale: f64,
}

/// Cancels a selection that is open already. Errors: `a game fills the screen`.
#[tauri::command]
pub async fn screenshot(window: WebviewWindow, app: AppHandle) -> Result<()> {
    only_in(&window, &[HUB, FLYOUT])?;
    start(&app)
}

/// The page has just loaded, for the first time or after a crash, so there are no changes. Errors: `the
/// picture is gone`.
#[tauri::command]
pub async fn shot_open(window: WebviewWindow, state: State<'_, AppState>) -> Result<ShotInfo> {
    only_shot(&window)?;
    let mut shots = lock(&state.shots);
    let Some(shot) = shots.get_mut(window.label()) else { return gone() };
    shot.unsaved = false;
    shot.asked = None;
    Ok(ShotInfo {
        url: media::address(&shot.id),
        width: shot.width,
        height: shot.height,
        scale: shot.scale,
    })
}

/// The body is a PNG. No history keeps it. Errors: `the picture arrived damaged`, `the picture is too large`.
#[tauri::command]
pub async fn shot_copy(window: WebviewWindow, request: Request<'_>) -> Result<()> {
    only_shot(&window)?;
    let bytes = body(&request)?;
    blocking(move || Ok(noble_win::clipboard::write_private_png(&plain(&bytes)?)?)).await
}

/// The body is a PNG. Returns the path of the file, which is the same for every save of this editor. Errors:
/// those of [`shot_copy`], `the picture is gone`, and what the disk says.
#[tauri::command]
pub async fn shot_save(window: WebviewWindow, app: AppHandle, request: Request<'_>) -> Result<String> {
    only_shot(&window)?;
    let bytes = body(&request)?;
    let path = blocking(move || save(&app, window.label(), &plain(&bytes)?)).await?;
    Ok(path.display().to_string())
}

/// Whether something would be lost with the window. Also the answer to `shot:ask`. `stays`: the user keeps the
/// picture open, so the app does not end either.
#[tauri::command]
pub async fn shot_unsaved(window: WebviewWindow, app: AppHandle, on: bool, stays: bool) -> Result<()> {
    only_shot(&window)?;
    answered(&app, window.label(), on, stays);
    Ok(())
}

/// When the fast way to the backend has failed once, Tauri sends every byte as a number in a long text. That
/// would take minutes for a picture, so it counts as damaged.
fn body(request: &Request<'_>) -> Result<Vec<u8>> {
    match request.body() {
        InvokeBody::Raw(bytes) if (1..=MAX_PNG).contains(&bytes.len()) => Ok(bytes.clone()),
        InvokeBody::Raw(bytes) if !bytes.is_empty() => Err(noble_image::ImageError::TooLarge.into()),
        _ => damaged(),
    }
}

/// Nothing of the page gets into the file but the colours.
fn plain(png: &[u8]) -> Result<Vec<u8>> {
    match noble_image::plain_png(png) {
        Ok(plain) => Ok(plain),
        Err(error @ noble_image::ImageError::TooLarge) => Err(error.into()),
        Err(error) => {
            log!("a screenshot: {error}");
            damaged()
        }
    }
}

fn damaged<T>() -> Result<T> {
    Err(AppError::msg("the picture arrived damaged"))
}
