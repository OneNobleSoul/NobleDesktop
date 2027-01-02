//! Puts back what NobleDesktop changed in Windows. Every change is written to the
//! journal first, so this also works after a crash and in the uninstaller.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use noble_core::journal::{Journal, RestoreEntry};
use noble_core::model::{CursorShape, Settings};
use noble_core::store::SettingsStore;
use serde_json::Value;

use crate::error::{AppError, Result};
use crate::games::volumes;
use crate::mute;
use crate::state::{lock, now_ms};

/// Things in Windows the app can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Cursor,
    PowerPlan,
    DockEdge,
    Taskbar,
    DesktopIcons,
    NightLight,
    Autostart,
    Hosts,
    Microphones,
    Volumes,
}

impl Change {
    pub const ALL: [Change; 10] = [
        Self::Cursor,
        Self::PowerPlan,
        Self::DockEdge,
        Self::Taskbar,
        Self::DesktopIcons,
        Self::NightLight,
        Self::Autostart,
        Self::Hosts,
        Self::Microphones,
        Self::Volumes,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Cursor => "cursor",
            Self::PowerPlan => "powerPlan",
            Self::DockEdge => "dockEdge",
            Self::Taskbar => "taskbar",
            Self::DesktopIcons => "desktopIcons",
            Self::NightLight => "nightLight",
            Self::Autostart => "autostart",
            Self::Hosts => "hosts",
            Self::Microphones => "microphones",
            Self::Volumes => "volumes",
        }
    }

    /// German and English name in the restore list.
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Cursor => ("Mauszeiger", "Mouse pointer"),
            Self::PowerPlan => ("Energieplan", "Power plan"),
            Self::DockEdge => ("Freier Platz für das Dock", "Space for the dock"),
            Self::Taskbar => ("Taskleiste", "Taskbar"),
            Self::DesktopIcons => ("Desktop-Symbole", "Desktop icons"),
            Self::NightLight => ("Bildschirmfarben", "Screen colours"),
            Self::Autostart => ("Start mit Windows", "Start with Windows"),
            Self::Hosts => ("Websperre", "Site blocker"),
            Self::Microphones => ("Stumme Mikrofone", "Muted microphones"),
            Self::Volumes => ("Lautstärke von Programmen", "Volume of programs"),
        }
    }
}

/// Remembers the original value. Call it before the change is made.
pub fn remember(journal: &Mutex<Journal>, change: Change, detail: &str, original: Value) -> Result<()> {
    let (de, en) = change.label();
    lock(journal).record_once(change.id(), de, en, detail, original, now_ms())?;
    Ok(())
}

/// For a change that grows while it lasts: the newest value counts. Call it before the change too.
pub fn remember_latest(journal: &Mutex<Journal>, change: Change, original: Value) -> Result<()> {
    if is_changed(journal, change) {
        return Ok(lock(journal).amend(change.id(), original)?);
    }
    remember(journal, change, "", original)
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
        Change::DockEdge => crate::dock::release(&original),
        Change::Taskbar => noble_win::taskbar::show(original.as_bool().unwrap_or(false))?,
        Change::DesktopIcons => noble_win::desktop::set_icons_visible(true)?,
        Change::NightLight => noble_win::display::set_gamma(None)?,
        Change::Autostart => noble_win::autostart::disable()?,
        Change::Hosts => crate::blocker::remove()?,
        // Keeps the ones in the journal that cannot be reached.
        Change::Microphones => return mute::end(journal),
        Change::Volumes => return volumes::undo(journal),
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

/// Switches off everything that changes Windows, otherwise the app would change it again.
pub fn switch_off(settings: &mut Settings) {
    settings.appearance.cursor.shape = CursorShape::System;
    settings.dock.hide_taskbar = false;
    settings.dock.reserve = false;
    settings.desktop.hide_icons = false;
    settings.night_light.enabled = false;
    settings.startup.autostart = false;
}

/// `--restore` without a user interface. With `keep_settings` the app will change Windows again at its
/// next start. Returns the exit code, which is [`WAITS`] when everything that is left waits for a program or a
/// microphone.
pub fn run_headless(data: PathBuf, keep_settings: bool) -> i32 {
    // Two processes must not work with the same files, and a running app would hide the taskbar again.
    if !crate::app::end_running() {
        eprintln!("NobleDesktop is still running");
        return 1;
    }
    let (errors, left) = restore_offline(&data, keep_settings).unwrap_or_else(|error| (vec![error], Vec::new()));
    for error in &errors {
        eprintln!("{error}");
    }
    exit_code(errors.len(), &left)
}

/// Also in the script of the uninstaller, which has an explanation for it.
const WAITS: i32 = 2;

/// Every change that is still there has caused one of the errors.
fn exit_code(errors: usize, left: &[String]) -> i32 {
    let waits = |id: &String| [Change::Volumes, Change::Microphones].iter().any(|change| change.id() == id);
    match errors {
        0 => 0,
        _ if errors == left.len() && left.iter().all(waits) => WAITS,
        _ => 1,
    }
}

/// Returns the errors and the ids of what is still changed.
fn restore_offline(data: &Path, keep_settings: bool) -> Result<(Vec<AppError>, Vec<String>)> {
    let journal = Mutex::new(Journal::open(data)?);
    let (_, mut errors) = undo_all(&journal);
    let left = lock(&journal).ids_for_restore();
    if keep_settings {
        return Ok((errors, left));
    }
    let mut settings = SettingsStore::open(data)?;
    let mut next = settings.get().clone();
    switch_off(&mut next);
    if next != *settings.get() {
        if let Err(error) = settings.replace(next) {
            errors.push(error.into());
        }
    }
    Ok((errors, left))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_uninstaller_hears_when_only_a_program_or_a_microphone_is_missing() {
        let left = |list: &[Change]| -> Vec<String> { list.iter().map(|change| change.id().to_owned()).collect() };
        assert_eq!(exit_code(0, &[]), 0);
        assert_eq!(exit_code(1, &left(&[Change::Volumes])), WAITS);
        assert_eq!(exit_code(2, &left(&[Change::Microphones, Change::Volumes])), WAITS);
        assert_eq!(exit_code(2, &left(&[Change::Hosts, Change::Volumes])), 1);
        assert_eq!(exit_code(2, &left(&[Change::Volumes])), 1, "the settings could not be saved");
        assert_eq!(exit_code(1, &[]), 1, "nothing could be read");
    }

    #[test]
    fn nothing_that_was_put_back_is_changed_again() {
        let mut settings = Settings::default();
        settings.dock.hide_taskbar = true;
        settings.dock.reserve = true;
        settings.desktop.hide_icons = true;
        switch_off(&mut settings);
        assert!(!settings.dock.hide_taskbar && !settings.dock.reserve && !settings.desktop.hide_icons);
    }

    #[test]
    fn every_change_has_its_own_id() {
        let ids: std::collections::HashSet<_> = Change::ALL.iter().map(|change| change.id()).collect();
        assert_eq!(ids.len(), Change::ALL.len());
    }
}
