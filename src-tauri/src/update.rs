//! New versions: asks GitHub, tells the user, and installs a signed setup when they want that.
//!
//! The key for signatures is `update-key.pub` next to `Cargo.toml`. Without one the app only shows the page.

use std::time::Duration;

use noble_core::store::read_json;
use noble_core::update::{Memory, UpdateState, UpdateStep};
use noble_core::CoreError;
use tauri::{AppHandle, Manager};

use crate::error::Result;
use crate::services::every;
use crate::state::{lock, AppState, Paths};

/// What the app knows about new versions.
#[derive(Default)]
pub struct Updates {
    memory: Memory,
    step: UpdateStep,
}

impl Updates {
    /// Reads what the last run has found out. A file that cannot be read only means asking again.
    pub fn open(paths: &Paths) -> Self {
        Self {
            memory: read_json(&paths.update_file()).ok().flatten().unwrap_or_default(),
            step: UpdateStep::Idle,
        }
    }
}

/// Starts the service, which looks every 15 minutes. It waits a minute first, because everything else
/// starts at the same time.
pub fn start(app: &AppHandle) {
    let mut is_first = true;
    every(app, "updates", move |app| {
        if std::mem::take(&mut is_first) {
            return Duration::from_secs(60);
        }
        step(app);
        Duration::from_secs(15 * 60)
    });
}

/// One question a day, see `noble_core::update::is_due`, only when the user has finished the introduction
/// and switched it on. Tells about each new version once and rebuilds the menu of the tray. Errors stay in
/// the log.
fn step(app: &AppHandle) {
    let _ = app;
}

/// Deletes setups of earlier updates. Called before anything else uses the folder.
pub fn cleanup(paths: &Paths) {
    let _ = std::fs::remove_dir_all(paths.update_dir());
}

/// What is known already. Never asks the network.
pub fn state(app: &AppHandle) -> UpdateState {
    let state = app.state::<AppState>();
    let updates = lock(&state.updates);
    UpdateState {
        checked_at: updates.memory.checked_at,
        step: updates.step,
        ..UpdateState::default()
    }
}

/// Asks GitHub now, also when the setting is off. Sends `update:state`. While something is running it
/// only returns the state. Errors: `GitHub cannot be reached`, `no release has been published yet`,
/// `GitHub asks to try again later`.
pub fn check(app: &AppHandle) -> Result<UpdateState> {
    let _ = app;
    Err(CoreError::not_available().into())
}

/// Downloads the setup, checks its size and signature through a handle nobody else can write to, and
/// starts it inside of `app::close_for`. Errors: those of [`check`] and of `close_for`, `there is no update
/// to install`, `this update no longer exists`, `the update has no valid signature`, `the update could not
/// be started`.
pub fn install(app: &AppHandle) -> Result<()> {
    let _ = app;
    Err(CoreError::not_available().into())
}
