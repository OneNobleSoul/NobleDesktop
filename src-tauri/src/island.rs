//! What the island at the top edge has to know about the PC: running calls, and whether a window
//! lies below it.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use noble_core::model::{ModuleId, Settings};
use noble_win::audio::CallState;
use tauri::{AppHandle, Emitter, Manager};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::mute;
use crate::restore::{self, Change};
use crate::services::every;
use crate::state::{lock, AppState, HitRect};
use crate::windows::{self, enabled, handle, ISLAND};

/// The strip at the screen edge that opens the island, in CSS pixels. `edge.ts` has the same size.
const EDGE: (f64, f64) = (280.0, 2.0);

/// Half the width of the closed island in CSS pixels.
const REACH: f64 = 180.0;

/// After a lost connection a call comes back within this time and is still muted then.
const AFTER_CALL: Duration = Duration::from_secs(60);

/// True at the strip in the middle of the upper edge of a window with this width.
pub fn is_edge(x: f64, y: f64, width: f64) -> bool {
    (0.0..EDGE.1).contains(&y) && (x - width / 2.0).abs() < EDGE.0 / 2.0
}

/// The panel is much higher than the closed island.
pub fn is_open(regions: &[HitRect]) -> bool {
    regions.iter().any(|region| region.h > 100.0)
}

/// Volumes are only on show in the open panel.
pub fn needs_audio(app: &AppHandle, settings: &Settings) -> bool {
    let is_open = || {
        lock(&app.state::<AppState>().hits)
            .get(ISLAND)
            .is_some_and(|hit| is_open(&hit.regions))
    };
    enabled(settings, ModuleId::Island) && is_open()
}

/// The call right now. The island hears about it when something changed.
pub fn look(app: &AppHandle) -> Result<CallState> {
    static TOLD: Mutex<Option<CallState>> = Mutex::new(None);
    let mut told = lock(&TOLD);
    let call = mute::look(&app.state::<AppState>().journal)?;
    if told.replace(call.clone()).as_ref() != Some(&call) {
        let _ = app.emit_to(ISLAND, "call", &call);
    }
    Ok(call)
}

/// The mute button of a call. What counts is whether the call hears the user afterwards.
pub fn set_mute(app: &AppHandle, on: bool) -> Result<()> {
    let done = mute::set(&app.state::<AppState>().journal, on);
    if look(app)?.muted == on {
        return Ok(());
    }
    done.and_then(|()| Err(AppError::msg("Windows did not change the microphone")))
}

pub fn start(app: &AppHandle) {
    let mut watch = Watch::default();
    every(app, "island", move |app| watch.step(app));
}

#[derive(Default)]
struct Watch {
    ticks: u32,
    quiet: bool,
    /// Since when there is no call.
    idle: Option<Instant>,
    /// The same error comes back every two seconds and is only worth one line in the log.
    failed: bool,
}

impl Watch {
    fn step(&mut self, app: &AppHandle) -> Duration {
        const PAUSE: Duration = Duration::from_millis(500);
        let state = app.state::<AppState>();
        let settings = state.settings();
        let window = app.get_webview_window(ISLAND).filter(|_| enabled(&settings, ModuleId::Island));
        let Some(window) = window else {
            *self = Self::default();
            mute::settle(&state.journal);
            return PAUSE * 2;
        };
        // Hidden above a fullscreen app. A mute has to hold there too.
        let is_visible = noble_win::desktop::is_visible(handle(&window));
        if !is_visible && !restore::is_changed(&state.journal, Change::Microphones) {
            return PAUSE;
        }
        let every_two_seconds = self.ticks.is_multiple_of(4);
        self.ticks = self.ticks.wrapping_add(1);
        if is_visible && settings.island.quiet_when_covered {
            self.quiet(app, every_two_seconds);
        }
        if every_two_seconds {
            match look(app) {
                Ok(call) => {
                    self.failed = false;
                    if call.active {
                        self.idle = None;
                    } else if self.idle.get_or_insert_with(Instant::now).elapsed() > AFTER_CALL {
                        mute::settle(&state.journal);
                    }
                }
                Err(error) => {
                    if !std::mem::replace(&mut self.failed, true) {
                        log!("call: {error}");
                    }
                }
            }
        }
        PAUSE
    }

    fn quiet(&mut self, app: &AppHandle, again: bool) {
        let Some(monitor) = windows::system_monitors(app).into_iter().next() else {
            return;
        };
        let quiet = noble_win::appwindows::is_top_taken(&monitor, REACH);
        // Repeated, because a window that is still loading does not hear it.
        if std::mem::replace(&mut self.quiet, quiet) != quiet || again {
            let _ = app.emit_to(ISLAND, "island:quiet", quiet);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_lies_in_the_middle_of_the_edge() {
        assert!(is_edge(300.0, 0.0, 600.0));
        assert!(is_edge(161.0, 1.5, 600.0));
        assert!(!is_edge(159.0, 0.0, 600.0), "too far to the left");
        assert!(!is_edge(441.0, 0.0, 600.0), "too far to the right");
        assert!(!is_edge(300.0, 2.0, 600.0), "title bars below stay free");
        assert!(!is_edge(300.0, -1.0, 600.0), "a monitor above");
    }

    #[test]
    fn only_the_panel_counts_as_open() {
        let region = |h| HitRect {
            x: 0.0,
            y: 0.0,
            w: 300.0,
            h,
        };
        assert!(!is_open(&[]));
        assert!(!is_open(&[region(2.0), region(48.0)]));
        assert!(is_open(&[region(340.0)]));
    }
}
