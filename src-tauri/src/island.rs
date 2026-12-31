//! What the island at the top edge has to know about the PC: running calls, and whether a window
//! lies below it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use noble_core::model::{ModuleId, Settings};
use noble_win::audio::CallState;
use tauri::{AppHandle, Emitter, Manager};

use crate::log::log;
use crate::services::every;
use crate::state::{lock, AppState, HitRect};
use crate::windows::{self, enabled, handle, ISLAND};

/// The strip at the screen edge that opens the island, in CSS pixels. `edge.ts` has the same size.
const EDGE: (f64, f64) = (280.0, 2.0);

/// Half the width of the closed island in CSS pixels.
const REACH: f64 = 180.0;

static IN_CALL: AtomicBool = AtomicBool::new(false);

/// True at the strip in the middle of the upper edge of a window with this width.
pub fn is_edge(x: f64, y: f64, width: f64) -> bool {
    (0.0..EDGE.1).contains(&y) && (x - width / 2.0).abs() < EDGE.0 / 2.0
}

/// The panel is much higher than the closed island.
pub fn is_open(regions: &[HitRect]) -> bool {
    regions.iter().any(|region| region.h > 100.0)
}

/// Volumes are on show in the open panel, and the state of the microphone during a call.
pub fn needs_audio(app: &AppHandle, settings: &Settings) -> bool {
    let is_open = || {
        lock(&app.state::<AppState>().hits)
            .get(ISLAND)
            .is_some_and(|hit| is_open(&hit.regions))
    };
    enabled(settings, ModuleId::Island) && (IN_CALL.load(Ordering::Relaxed) || is_open())
}

pub fn start(app: &AppHandle) {
    let mut watch = Watch::default();
    every(app, "island", move |app| watch.step(app));
}

#[derive(Default)]
struct Watch {
    ticks: u32,
    quiet: bool,
    call: CallState,
    /// The same error comes back every two seconds and is only worth one line in the log.
    failed: bool,
}

impl Watch {
    fn step(&mut self, app: &AppHandle) -> Duration {
        const PAUSE: Duration = Duration::from_millis(500);
        let settings = app.state::<AppState>().settings();
        let window = app.get_webview_window(ISLAND).filter(|_| enabled(&settings, ModuleId::Island));
        let Some(window) = window else {
            *self = Self::default();
            IN_CALL.store(false, Ordering::Relaxed);
            return PAUSE * 2;
        };
        // Hidden above a fullscreen app.
        if !noble_win::desktop::is_visible(handle(&window)) {
            return PAUSE;
        }
        let every_two_seconds = self.ticks.is_multiple_of(4);
        self.ticks = self.ticks.wrapping_add(1);
        if settings.island.quiet_when_covered {
            self.quiet(app, every_two_seconds);
        }
        if every_two_seconds {
            self.call(app);
        }
        PAUSE
    }

    fn quiet(&mut self, app: &AppHandle, again: bool) {
        let Some(monitor) = windows::monitors(app).into_iter().next() else {
            return;
        };
        let quiet = noble_win::appwindows::is_top_taken(&monitor, REACH);
        // Repeated, because a window that is still loading does not hear it.
        if std::mem::replace(&mut self.quiet, quiet) != quiet || again {
            let _ = app.emit_to(ISLAND, "island:quiet", quiet);
        }
    }

    fn call(&mut self, app: &AppHandle) {
        match noble_win::audio::call() {
            Ok(call) => {
                self.failed = false;
                IN_CALL.store(call.active, Ordering::Relaxed);
                if call != self.call {
                    let _ = app.emit_to(ISLAND, "call", &call);
                    self.call = call;
                }
            }
            Err(error) => {
                if !std::mem::replace(&mut self.failed, true) {
                    log!("call: {error}");
                }
            }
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
