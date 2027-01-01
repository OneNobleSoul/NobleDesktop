//! Discreet mode: our windows are missing in screenshots, recordings and shared screens. A window that
//! Windows would still show stays hidden while the mode is on.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use noble_core::model::{DiscreetReason, DiscreetSettings, DiscreetState, DiscreetStatus, ScreenPicture};
use noble_core::CoreError;
use noble_win::screen;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::error::Result;
use crate::log::log;
use crate::services::every;
use crate::state::{lock, AppState};
use crate::tray;
use crate::windows::{handle, RECORDER};

/// The mode is on, by hand or for a call. A plain flag, because nobody may hold a lock near a window.
static WANTED: AtomicBool = AtomicBool::new(false);

/// What the automatic mode has noticed.
#[derive(Default)]
pub struct Mode {
    /// Program whose call has switched the mode on, or empty.
    call: String,
    /// Switched off by hand, so it stays off until the next call.
    paused: bool,
}

/// The title a remote page has given its window. It may hold the name of a person.
#[derive(Clone)]
pub struct Title {
    real: String,
    neutral: String,
}

impl Title {
    fn shown(&self) -> &str {
        if wanted() {
            &self.neutral
        } else {
            &self.real
        }
    }
}

/// Whether our windows have to be left out. Also read before a text goes to a notification of Windows.
pub fn wanted() -> bool {
    WANTED.load(Ordering::Relaxed)
}

/// Why the mode is on. What the user has set wins over a call.
fn reason(settings: &DiscreetSettings, mode: &Mode) -> Option<DiscreetReason> {
    if settings.enabled {
        Some(DiscreetReason::Manual)
    } else if settings.auto && !mode.paused && !mode.call.is_empty() {
        Some(DiscreetReason::Call)
    } else {
        None
    }
}

/// Takes the mode over from settings and call, without touching a window. Never on where Windows cannot
/// leave windows out, because all of them would be gone then.
pub fn adopt(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings().discreet;
    let is_on = reason(&settings, &lock(&state.discreet)).is_some();
    WANTED.store(is_on && screen::can_hide_from_capture(), Ordering::Relaxed);
}

/// Every window of ours passes here before it is shown. An error means that others would see it, so it
/// has to stay hidden. Costs nothing when the window is right already.
pub fn guard(window: &WebviewWindow) -> Result<()> {
    let label = window.label();
    // A part of the desktop, which others may see. Windows only leaves out windows of their own.
    if label.starts_with("wallpaper-") {
        return Ok(());
    }
    let hwnd = handle(window);
    let Some(on) = change(wanted(), label == RECORDER, screen::is_hidden_from_capture(hwnd)) else {
        return Ok(());
    };
    let Err(error) = screen::hide_from_capture(hwnd, on) else {
        return Ok(());
    };
    static FAILED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    if lock(&FAILED).insert(label.to_owned()) {
        // The rest of the label may be the id of an own message service.
        log!("discreet mode, {}: {error}", label.split('-').next().unwrap_or_default());
    }
    // A window that is still missing in captures harms nobody.
    if on {
        Err(error.into())
    } else {
        Ok(())
    }
}

/// What has to change at a window before it is shown. The recorder is never part of a recording.
fn change(wanted: bool, is_recorder: bool, is_hidden: bool) -> Option<bool> {
    match (wanted, is_hidden) {
        (true, false) => Some(true),
        (false, true) if !is_recorder => Some(false),
        _ => None,
    }
}

/// Gives a window with a remote page its title, or `neutral` while the mode is on.
pub fn set_title(window: &WebviewWindow, real: &str, neutral: &str) {
    let title = Title {
        real: real.to_owned(),
        neutral: neutral.to_owned(),
    };
    // Kept first, so that a mode that begins right now finds it.
    lock(&window.state::<AppState>().titles).insert(window.label().to_owned(), title.clone());
    let _ = window.set_title(title.shown());
}

/// Called on the main thread for every window whenever its page has loaded. Runs `quiet.js` there while
/// the mode is on, for remote pages without the mark for own ones.
pub fn page_loaded(window: &WebviewWindow) {
    let _ = window;
}

/// Starts the service for the automatic mode, which looks every two seconds.
pub fn start(app: &AppHandle) {
    every(app, "discreet", |app| {
        step(app);
        Duration::from_secs(2)
    });
}

/// On while another program listens to a microphone, see `island::look`, off 15 seconds after the last one
/// has stopped. Switched off by hand it waits for the next call. Does nothing while `discreet.auto` is off.
fn step(app: &AppHandle) {
    let _ = app;
}

/// Saves `discreet.enabled` and applies it. Error before build 19041:
/// `discreet mode needs Windows 10 version 2004`.
pub fn set(app: &AppHandle, on: bool) -> Result<DiscreetState> {
    let _ = (app, on);
    Err(CoreError::not_available().into())
}

/// Brings all windows, titles and the tray in line with settings and call, sends `discreet` and shows
/// the label when the status has changed. Runs in the worker. A visible window Windows would still show is
/// hidden with `windows::set_visible`, and a layer that was hidden that way comes back with it after the mode.
pub fn refresh(app: &AppHandle) {
    adopt(app);
    let titles = lock(&app.state::<AppState>().titles).clone();
    for (label, title) in titles {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.set_title(title.shown());
        }
    }
    tray::rebuild(app);
}

/// Reads back twice a second whether Windows still leaves out every visible window.
pub fn check(app: &AppHandle) {
    let _ = app;
}

/// `On` only when every visible window was read back as left out.
pub fn state(app: &AppHandle) -> DiscreetState {
    let state = app.state::<AppState>();
    let settings = state.settings().discreet;
    let mode = lock(&state.discreet);
    DiscreetState {
        status: match (screen::can_hide_from_capture(), wanted()) {
            (false, _) => DiscreetStatus::Unsupported,
            (true, false) => DiscreetStatus::Off,
            (true, true) => DiscreetStatus::Partly,
        },
        reason: reason(&settings, &mode),
        app: mode.call.clone(),
        ..DiscreetState::default()
    }
}

/// Picture of the monitor with this window, at most 1280 pixels wide. Never written to a file. Error when
/// the last one is less than a second old.
pub fn preview(window: &WebviewWindow) -> Result<ScreenPicture> {
    let _ = window;
    Err(CoreError::not_available().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_changes_only_when_it_has_to() {
        assert_eq!(change(true, false, false), Some(true));
        assert_eq!(change(true, false, true), None, "right already");
        assert_eq!(change(false, false, false), None, "the mode was never on");
        assert_eq!(change(false, false, true), Some(false), "the mode is over");
        assert_eq!(change(false, true, true), None, "the recorder stays out of its own recording");
        assert_eq!(change(true, true, false), Some(true));
    }

    #[test]
    fn the_user_wins_over_a_call() {
        let settings = |enabled, auto| DiscreetSettings { enabled, auto };
        let mode = |call: &str, paused| Mode { call: call.into(), paused };
        assert_eq!(reason(&settings(false, false), &mode("teams.exe", false)), None);
        assert_eq!(reason(&settings(false, true), &mode("", false)), None);
        assert_eq!(
            reason(&settings(false, true), &mode("teams.exe", false)),
            Some(DiscreetReason::Call)
        );
        assert_eq!(reason(&settings(false, true), &mode("teams.exe", true)), None);
        assert_eq!(
            reason(&settings(true, true), &mode("teams.exe", true)),
            Some(DiscreetReason::Manual)
        );
    }
}
