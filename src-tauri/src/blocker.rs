//! Blocked websites: the list in the hosts file and the small program that may write it.

use noble_win::elevated::{self, Bundled};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::error::Result;
use crate::restore::{self, Change};
use crate::state::{lock, AppState};

/// Lies next to the app.
const HELPER: &str = "nobledesktop-hosts.exe";

/// Mirrors `BlockerState` in `ui/src/lib/types.ts`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockerState {
    active: Vec<String>,
    needs_apply: bool,
    /// The helper below Program Files is there, safe and new enough.
    ready: bool,
    /// Path of the installed helper, also before it exists. Empty outside of Windows.
    helper: String,
}

fn bundled() -> Result<Bundled> {
    Ok(Bundled {
        path: std::env::current_exe()?.with_file_name(HELPER),
        // Written by build.rs.
        sha256: env!("NOBLE_HOSTS_SHA256"),
    })
}

/// What is blocked now and whether it differs from the settings. Needs no administrator rights.
pub fn state(app: &AppHandle) -> Result<BlockerState> {
    let active = elevated::blocked_domains()?;
    let mut wanted: Vec<String> = app
        .state::<AppState>()
        .settings()
        .blocker
        .domains
        .iter()
        .filter_map(|d| noble_core::hosts::validate_domain(d).ok())
        .collect();
    let mut current = active.clone();
    wanted.sort_unstable();
    wanted.dedup();
    current.sort_unstable();
    let (helper, ready) = elevated::helper();
    Ok(BlockerState {
        active,
        needs_apply: wanted != current,
        ready,
        helper,
    })
}

/// Makes `domains` the block list, an empty list clears it. Windows asks for administrator rights. The
/// change stands in the journal before it is made, and is taken out again when the first one fails.
pub fn apply(app: &AppHandle, domains: &[String]) -> Result<BlockerState> {
    let state = app.state::<AppState>();
    if domains.is_empty() {
        restore::undo(&state.journal, Change::Hosts)?;
        // Entries from an older installation are not in the journal.
        if !elevated::blocked_domains()?.is_empty() {
            remove()?;
        }
    } else {
        let first = !restore::is_changed(&state.journal, Change::Hosts);
        restore::remember(&state.journal, Change::Hosts, "", serde_json::Value::Null)?;
        if let Err(error) = elevated::apply_hosts(domains, &bundled()?) {
            if first {
                lock(&state.journal).forget(Change::Hosts.id())?;
            }
            return Err(error.into());
        }
    }
    self::state(app)
}

/// Clears the list and takes the helper away, in one question of Windows.
pub fn remove() -> Result<()> {
    Ok(elevated::remove(&bundled()?)?)
}
