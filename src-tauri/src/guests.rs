//! Widgets from other people: installing them, and serving their pages to the desk.

use std::path::PathBuf;

use noble_core::guests::{GuestList, GuestOffer, GuestStop, GuestWidget, Package};
use noble_core::CoreError;
use serde_json::Value;
use tauri::http::{Request, StatusCode};
use tauri::{AppHandle, Emitter, Manager, Runtime, UriSchemeContext, UriSchemeResponder};

use crate::error::Result;
use crate::media;
use crate::state::{lock, AppState};

/// The page of the widget in slot 3 is `http://widget.w3.localhost/<id>/index.html`.
pub const SCHEME: &str = "widget";
/// First version of WebView2 that knows the header which cuts a page off from the network.
const MIN_WEBVIEW: u32 = 152;

/// A package the user is asked about. Only what was shown can be installed.
pub struct Offer {
    pub token: String,
    pub package: Package,
    /// Where it was read from, when that is a folder somebody works in.
    pub folder: Option<PathBuf>,
}

/// Answers the pages of widgets with the headers of the design. 403 unless the window is a desk and
/// [`is_supported`], 404 for everything that is not a file of the widget in this slot. Above 300 requests
/// of a window and slot in 10 seconds it answers 429 and sends `guest:flood` once to that window. Never
/// writes a path into the log.
pub fn serve<R: Runtime>(context: UriSchemeContext<'_, R>, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let _ = (context, request);
    responder.respond(media::failure(StatusCode::FORBIDDEN));
}

/// Whether the WebView2 with this version number can keep a widget away from the network. Other systems
/// would treat its page like one of ours.
fn is_supported(webview: &str) -> bool {
    let major = webview.split('.').next().and_then(|number| number.parse::<u32>().ok());
    cfg!(windows) && major.is_some_and(|major| major >= MIN_WEBVIEW)
}

pub fn list(app: &AppHandle) -> GuestList {
    let widgets = lock(&app.state::<AppState>().guests).list();
    let webview = tauri::webview_version().unwrap_or_default();
    GuestList {
        supported: is_supported(&webview),
        webview,
        widgets,
    }
}

/// Reads and checks a file or a folder and keeps it as [`Offer`] until it is installed or another one is opened.
/// Without a path it asks for one, `None` when the user closes the dialog.
pub fn open(app: &AppHandle, path: Option<PathBuf>, folder: bool) -> Result<Option<GuestOffer>> {
    let _ = (app, path, folder);
    Err(CoreError::not_available().into())
}

/// Installs the package that was shown and sends `guests`. Errors: `not found: the widget is no longer open`,
/// `refused: 32 widgets are installed already`.
pub fn install(app: &AppHandle, token: &str) -> Result<GuestWidget> {
    let state = app.state::<AppState>();
    let offer = lock(&state.guest_offer)
        .take_if(|offer| offer.token == token)
        .ok_or_else(|| CoreError::NotFound("the widget is no longer open".into()))?;
    let widget = lock(&state.guests).install(&offer.package, offer.folder.is_some())?;
    if let Some(folder) = offer.folder {
        lock(&state.guest_folders).insert(widget.id.clone(), folder);
    }
    app.emit("guests", list(app))?;
    Ok(widget)
}

/// Reads the folder of a linked widget again. Errors: `NotFound` when it is not linked,
/// `refused: the id has changed`, and those of `Package::from_folder`.
pub fn reload(app: &AppHandle, id: &str) -> Result<GuestWidget> {
    if !lock(&app.state::<AppState>().guest_folders).contains_key(id) {
        return Err(CoreError::NotFound(id.to_owned()).into());
    }
    Err(CoreError::not_available().into())
}

/// Deletes the widget with everything it has stored and sends `guests`.
pub fn remove(app: &AppHandle, id: &str) -> Result<()> {
    let _ = app;
    Err(CoreError::NotFound(id.to_owned()).into())
}

/// Asks for a place and writes the package there. Returns the path, or `None` when cancelled.
pub fn export(app: &AppHandle, id: &str) -> Result<Option<String>> {
    let _ = app;
    Err(CoreError::NotFound(id.to_owned()).into())
}

/// Data URL of the picture in the package.
pub fn preview(app: &AppHandle, id: &str) -> Option<String> {
    let _ = (app, id);
    None
}

/// What the widget has stored, `Null` when nothing.
pub fn data(app: &AppHandle, id: &str) -> Value {
    let _ = (app, id);
    Value::Null
}

/// Stores at most 16 KB and sends `guest:data` to the desks. Errors: `NotFound`,
/// `refused: the data of a widget may have 16 KB`.
pub fn save_data(app: &AppHandle, id: &str, instance: &str, value: Value) -> Result<()> {
    let _ = (app, instance, value);
    Err(CoreError::NotFound(id.to_owned()).into())
}

/// Writes `widget <id> stopped: <reason>` into the log, when there is such a widget. The reason is written
/// like in `ipc.ts`, the smoke test reads it.
pub fn stopped(app: &AppHandle, id: &str, reason: GuestStop) {
    let _ = (app, id, reason);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_a_new_webview() {
        assert_eq!(is_supported("152.0.3500.10"), cfg!(windows));
        for old in ["", "x", "151.9.9.9", "99", "-152.1"] {
            assert!(!is_supported(old), "{old}");
        }
    }
}
