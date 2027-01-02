#![allow(dead_code)] // stub: P5
//! Treats for focus, water and habits, kept in `rewards.json`.

use noble_core::rewards::{Rewards, Unlock, UNLOCKS};
use noble_core::store::read_with;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::state::{lock, AppState, Paths};

/// Payload of the `rewards` event.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardsState {
    pub total: u32,
    pub unlocks: &'static [Unlock],
    /// Only in the event: new treats, and ids of what they have brought.
    pub gained: u32,
    pub fresh: Vec<&'static str>,
}

pub fn open(paths: &Paths) -> Rewards {
    let read = |bytes: &[u8]| serde_json::from_slice::<Rewards>(bytes).ok();
    read_with(&paths.rewards_file(), read).value.unwrap_or_default().repaired()
}

pub fn state(app: &AppHandle) -> RewardsState {
    RewardsState {
        total: lock(&app.state::<AppState>().rewards).total,
        unlocks: &UNLOCKS,
        gained: 0,
        fresh: Vec::new(),
    }
}

/// A phase of work came to its end.
pub fn focus_done(_app: &AppHandle, _minutes: u32) {}

/// A habit was saved. Looks at today and yesterday.
pub fn habits_changed(_app: &AppHandle) {}
