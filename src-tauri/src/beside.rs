#![allow(dead_code)] // stub: P3
//! The view for a second screen: clock, music, volume, messages and playtime beside a game. This is the
//! only place that knows on which monitor it is open.

use noble_core::model::Settings;
use noble_win::audio::AudioState;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::error::Result;
use crate::state::{lock, AppState};

/// Where the view is, and why. Lives in `Runtime`.
#[derive(Debug, Default)]
pub struct Beside {
    at: Option<usize>,
    /// The user has opened it, so it stays without a game.
    by_hand: bool,
}

/// Payload of the `beside` event.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BesideState {
    /// Where it is open.
    pub monitor: Option<usize>,
    pub by_hand: bool,
}

pub fn label(monitor: usize) -> String {
    format!("beside-{monitor}")
}

pub fn is_view(label: &str) -> bool {
    label.starts_with("beside-")
}

pub fn state(app: &AppHandle) -> BesideState {
    let state = app.state::<AppState>();
    let beside = &lock(&state.runtime).beside;
    BesideState {
        monitor: beside.at,
        by_hand: beside.by_hand,
    }
}

/// The monitor with the view.
pub fn at(app: &AppHandle) -> Option<usize> {
    state(app).monitor
}

/// Opens or closes the view. `full` has one entry per monitor and is true where a fullscreen program runs.
pub fn check(_app: &AppHandle, _full: &[bool]) {}

/// The user opens or closes it. The next look at the desktop acts.
pub fn show(_app: &AppHandle, _on: bool) {}

/// Explorer has taken the window along.
pub fn is_lost(_app: &AppHandle, _settings: &Settings) -> bool {
    false
}

/// True when the view lies over the desktop of this monitor.
pub fn covers(app: &AppHandle, monitor: usize) -> bool {
    at(app) == Some(monitor)
}

/// True when the view shows the volume of programs and somebody can see it.
pub fn shows_mixer(_app: &AppHandle) -> bool {
    false
}

/// The volumes for the view. Games are missing there, and nobody asks Windows about them.
pub fn audio(_app: &AppHandle) -> Result<AudioState> {
    Ok(noble_win::audio::state()?)
}
