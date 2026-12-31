//! Puts back what NobleDesktop changed in Windows. Every change is written to the
//! journal first, so this also works after a crash and in the uninstaller.

use std::path::PathBuf;
use std::sync::Mutex;

use noble_core::journal::{Journal, RestoreEntry};
use serde_json::Value;

use crate::error::{AppError, Result};
use crate::state::{lock, now_ms};

/// Things in Windows the app can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Cursor,
    PowerPlan,
    Taskbar,
    NightLight,
    Autostart,
    Hosts,
}

impl Change {
    pub const ALL: [Change; 6] = [
        Self::Cursor,
        Self::PowerPlan,
        Self::Taskbar,
        Self::NightLight,
        Self::Autostart,
        Self::Hosts,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Cursor => "cursor",
            Self::PowerPlan => "powerPlan",
            Self::Taskbar => "taskbar",
            Self::NightLight => "nightLight",
            Self::Autostart => "autostart",
            Self::Hosts => "hosts",
        }
    }

    /// German and English name in the restore list.
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Cursor => ("Mauszeiger", "Mouse pointer"),
            Self::PowerPlan => ("Energieplan", "Power plan"),
            Self::Taskbar => ("Taskleiste", "Taskbar"),
            Self::NightLight => ("Bildschirmfarben", "Screen colours"),
            Self::Autostart => ("Start mit Windows", "Start with Windows"),
            Self::Hosts => ("Gesperrte Webseiten", "Blocked websites"),
        }
    }
}

/// Remembers the original value. Call it before the change is made.
pub fn remember(journal: &Mutex<Journal>, change: Change, detail: &str, original: Value) -> Result<()> {
    let (de, en) = change.label();
    lock(journal).record_once(change.id(), de, en, detail, original, now_ms())?;
    Ok(())
}

pub fn is_changed(journal: &Mutex<Journal>, change: Change) -> bool {
    lock(journal).original(change.id()).is_some()
}

/// Puts one change back and removes it from the journal. Does nothing when there is none.
pub fn undo(journal: &Mutex<Journal>, change: Change) -> Result<()> {
    let Some(original) = lock(journal).original(change.id()).cloned() else {
        return Ok(());
    };
    match change {
        Change::Cursor => noble_win::cursors::restore(&original)?,
        Change::PowerPlan => {
            let guid = original
                .as_str()
                .ok_or_else(|| AppError::msg("power plan missing in the journal"))?;
            noble_win::power::set_scheme(guid)?;
        }
        Change::Taskbar => noble_win::taskbar::show(original.as_bool().unwrap_or(false))?,
        Change::NightLight => noble_win::display::set_gamma(None)?,
        Change::Autostart => noble_win::autostart::disable()?,
        Change::Hosts => noble_win::elevated::apply_hosts(&[])?,
    }
    lock(journal).forget(change.id())?;
    Ok(())
}

/// Puts back everything. Continues after an error and returns what could not be restored.
pub fn undo_all(journal: &Mutex<Journal>) -> (Vec<RestoreEntry>, Vec<AppError>) {
    let before = lock(journal).entries();
    let mut errors = Vec::new();
    // Bound first: the lock must be free again before `undo` takes it.
    let ids = lock(journal).ids_for_restore();
    for id in ids {
        if let Some(change) = Change::ALL.into_iter().find(|c| c.id() == id) {
            if let Err(error) = undo(journal, change) {
                errors.push(error);
            }
        }
    }
    let left = lock(journal).entries();
    let restored = before.into_iter().filter(|e| !left.iter().any(|l| l.id == e.id)).collect();
    (restored, errors)
}

/// `--restore` without a user interface. Returns the exit code.
pub fn run_headless(data: PathBuf) -> i32 {
    let journal = match Journal::open(&data) {
        Ok(journal) => Mutex::new(journal),
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    let (_, errors) = undo_all(&journal);
    for error in &errors {
        eprintln!("{error}");
    }
    i32::from(!errors.is_empty())
}
