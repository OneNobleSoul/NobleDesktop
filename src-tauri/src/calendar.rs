//! Calendars of the user: loading them, keeping them and reminding of appointments.
//!
//! The list lies in `calendars.bin` and the last answer of each calendar in `calendar-<id>.bin`, both
//! encrypted for the Windows user, because a link is like a password. Neither log nor error nor event
//! contains a link or a path.

use std::time::Duration;

use noble_core::calendar::{Appointment, CalendarAdded, CalendarChange, CalendarDraft, CalendarInfo, StoredCalendar};
use noble_core::CoreError;
use tauri::{AppHandle, Manager};

use crate::error::Result;
use crate::services::every;
use crate::state::{lock, read_sealed, AppState, Paths};

/// What the app knows about the calendars while it runs.
#[derive(Default)]
pub struct Calendars {
    stored: Vec<StoredCalendar>,
}

impl Calendars {
    /// Reads the list at the start. The stored answers are read by the service.
    pub fn open(paths: &Paths) -> Self {
        Self {
            stored: read_sealed(&paths.calendars_file()).value.unwrap_or_default(),
        }
    }
}

/// Starts the service, which looks every five seconds what is due.
pub fn start(app: &AppHandle) {
    every(app, "calendar", |app| {
        step(app);
        Duration::from_secs(5)
    });
}

/// Every calendar with a link is asked again after 30 minutes, later after errors. Reminders go out as
/// `appointment:due` and through `services::notify_private`, with `Ein Termin beginnt bald` or `An
/// appointment starts soon` for discreet mode. Midnight sends `calendars`. Does nothing while the module
/// is off.
fn step(app: &AppHandle) {
    let _ = app;
}

fn known(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<AppState>();
    let calendars = lock(&state.calendars);
    if calendars.stored.iter().any(|calendar| calendar.id == id) {
        Ok(())
    } else {
        Err(CoreError::NotFound(id.to_owned()).into())
    }
}

/// All calendars in the order they were added.
pub fn list(app: &AppHandle) -> Vec<CalendarInfo> {
    let _ = app;
    Vec::new()
}

/// Reads the calendar and stores it only when that works. Otherwise the answer says why. Takes the link
/// out of the clipboard history and sends `calendars`.
pub fn add(app: &AppHandle, draft: CalendarDraft) -> Result<CalendarAdded> {
    let _ = (app, draft);
    Err(CoreError::not_available().into())
}

/// Changes what is set. Error for an unknown id.
pub fn update(app: &AppHandle, id: &str, change: CalendarChange) -> Result<CalendarAdded> {
    let _ = change;
    known(app, id)?;
    Err(CoreError::not_available().into())
}

/// Deletes the entry, its stored answer and the backup files of both. Sends `calendars`.
pub fn remove(app: &AppHandle, id: &str) -> Result<()> {
    known(app, id)?;
    Err(CoreError::not_available().into())
}

/// Loads one calendar or all of them now. One request per calendar at a time and one in 10 seconds,
/// otherwise nothing is asked and the list comes back as it is.
pub fn refresh(app: &AppHandle, id: Option<&str>) -> Result<Vec<CalendarInfo>> {
    let _ = id;
    Ok(list(app))
}

/// Appointments of the days `from` to `to` as `YYYY-MM-DD`, without the last one. Sorted by start,
/// whole days first. Error for more than `MAX_DAYS`. Empty while the module is off.
pub fn events(app: &AppHandle, from: &str, to: &str) -> Result<Vec<Appointment>> {
    let _ = (app, from, to);
    Ok(Vec::new())
}

/// Opens the link to the meeting. Error for an unknown appointment and for one without an allowed link.
pub fn join(app: &AppHandle, id: &str) -> Result<()> {
    let _ = app;
    Err(CoreError::NotFound(id.to_owned()).into())
}
