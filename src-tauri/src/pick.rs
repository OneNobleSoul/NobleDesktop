//! Selecting an area of the screen, for the text on it and for its picture. Only one can be open.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

use noble_win::label::{self, Tone};
use noble_win::monitors::Rect;
use noble_win::screen::{self, Picked};
use noble_win::{appwindows, WinError};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, AppState};
use crate::windows::{self, handle, FLYOUT};

/// How often an open selection looks for a game that has started.
const LOOK: Duration = Duration::from_millis(500);

/// From the hotkey until the area is selected or the selection is cancelled.
static SELECTING: AtomicBool = AtomicBool::new(false);

/// Ends with the selection, however that ends.
pub struct Selecting(());

impl Drop for Selecting {
    fn drop(&mut self) {
        SELECTING.store(false, Ordering::Release);
    }
}

/// `None` when a selection was open. That one is cancelled, whichever tool it was for.
/// Errors: `a game fills the screen`.
pub fn begin(app: &AppHandle) -> Result<Option<Selecting>> {
    if SELECTING.swap(true, Ordering::AcqRel) {
        screen::close_picker();
        return Ok(None);
    }
    let selecting = Selecting(());
    if game_fills_screen(app) {
        return Err(AppError::msg("a game fills the screen"));
    }
    Ok(Some(selecting))
}

/// Freezes the screen until the user has selected an area. `None` when it was cancelled, also by a game that
/// has started: nothing may appear above it, not even an error.
pub fn area(app: &AppHandle, selecting: Selecting, hint: &str) -> Result<Option<Picked>> {
    if game_fills_screen(app) {
        return Ok(None);
    }
    let (done, is_done) = channel::<()>();
    let watching = app.clone();
    std::thread::Builder::new().name("select-area".into()).spawn(move || {
        while is_done.recv_timeout(LOOK) == Err(RecvTimeoutError::Timeout) {
            if game_fills_screen(&watching) {
                screen::close_picker();
            }
        }
    })?;
    let picked = screen::pick(hint);
    drop(done);
    drop(selecting);
    Ok(picked?)
}

/// The frame would lie on every monitor, also above a game the user has turned away from. A video may be
/// covered. Only reads the list of windows and, if one fills a screen, that of the programs.
fn game_fills_screen(app: &AppHandle) -> bool {
    windows::system_monitors(app).iter().any(appwindows::is_fullscreen)
        && noble_core::games::any_running(&noble_win::processes::running(), &app.state::<AppState>().settings().games)
}

pub fn say(text: &str, detail: &str, near: Option<Rect>, tone: Tone, on_click: Option<label::OnClick>) {
    match label::show(text, detail, near, tone, on_click) {
        Ok(()) | Err(WinError::Unsupported) => {}
        Err(error) => log!("label: {error}"),
    }
}

/// The panel would be on the picture, and the program before gets the focus back.
pub fn leave_flyout(app: &AppHandle) {
    let Some(flyout) = app.get_webview_window(FLYOUT) else { return };
    if !noble_win::desktop::is_visible(handle(&flyout)) {
        return;
    }
    if screen::can_hide_from_capture() {
        // It may fade out slowly. Before it is shown again, `discreet::guard` puts this right.
        let _ = screen::hide_from_capture(handle(&flyout), true);
    }
    if let Err(error) = windows::hide_flyout(app) {
        log!("flyout: {error}");
    }
    let before = lock(&app.state::<AppState>().runtime).paste_target;
    if before != 0 {
        // That window may be closed by now.
        let _ = appwindows::activate(before);
    }
    if !screen::can_hide_from_capture() {
        std::thread::sleep(Duration::from_millis(300));
    }
    screen::wait_for_screen();
}
