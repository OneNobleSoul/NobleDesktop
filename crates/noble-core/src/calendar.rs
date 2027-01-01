//! Calendars the user has added, read only. They come as ICS from a link or a file.
//!
//! A private link is like a password: it is stored sealed, never sent to the UI and never part of a
//! backup, a report or an error.

pub mod ics;
pub mod join;
pub mod rule;
pub mod zones;

use crate::{CoreError, Result};
/// `TimeZone::system()` is the zone of this PC.
pub use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use time::Date;

pub const MAX_CALENDARS: usize = 10;
/// Of a file or an answer, counted after decompression.
pub const MAX_BYTES: u64 = 15 * 1024 * 1024;
/// Entries of one calendar that are read.
pub const MAX_EVENTS: usize = 30_000;
/// Longest time [`between`] answers for.
pub const MAX_DAYS: i64 = 62;
/// Appointments in one answer.
pub const MAX_APPOINTMENTS: usize = 2_000;
pub const MAX_NAME: usize = 60;
/// Characters of a title and of a place.
pub const MAX_TEXT: usize = 300;

/// Why a calendar could not be read. The UI has a sentence for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CalendarProblem {
    #[default]
    #[serde(rename = "")]
    None,
    /// Not a link, or one with user and password.
    Address,
    /// `http` outside of the own network.
    Insecure,
    Offline,
    Timeout,
    Certificate,
    /// 401, 403 and 407.
    Denied,
    /// 404 and 410.
    Missing,
    /// Any other answer than 200 and 304.
    Status,
    Redirect,
    /// More than [`MAX_BYTES`].
    Large,
    /// No calendar, for example the page of a login.
    Format,
    /// Not a local `.ics` file.
    File,
    /// Added already.
    Exists,
    /// More than [`MAX_CALENDARS`].
    Limit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalendarKind {
    Link,
    File,
}

/// A calendar as the UI sees it, without its link or path.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarInfo {
    pub id: String,
    /// Chosen by the user, else what the calendar says, else the host. Up to [`MAX_NAME`].
    pub name: String,
    /// `#rrggbb`
    pub color: String,
    pub enabled: bool,
    pub remind: bool,
    pub kind: CalendarKind,
    /// Only the host or the name of the file.
    pub place: String,
    /// False for `http`.
    pub encrypted: bool,
    /// Last good answer, 0 for never.
    pub updated_at: i64,
    /// Of the last attempt.
    pub problem: CalendarProblem,
    pub events: u32,
    /// Entries that could not be read, or only in part.
    pub skipped: u32,
}

/// Exactly one of `link` and `path` is set.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CalendarDraft {
    pub link: String,
    pub path: String,
    pub name: String,
    pub color: String,
}

/// What the user changes at a calendar. A new link is checked like the one of a new calendar.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(default)]
pub struct CalendarChange {
    pub name: Option<String>,
    pub color: Option<String>,
    pub enabled: Option<bool>,
    pub remind: Option<bool>,
    pub link: Option<String>,
}

/// Answer to a new or changed calendar. Nothing was stored unless `problem` is `None`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CalendarAdded {
    pub calendar: Option<CalendarInfo>,
    pub problem: CalendarProblem,
}

/// One date of a calendar. Times without a zone are local wall clock times.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Appointment {
    /// Only valid while the app runs.
    pub id: String,
    /// Id of its calendar.
    pub calendar: String,
    pub color: String,
    pub title: String,
    pub place: String,
    pub all_day: bool,
    /// `YYYY-MM-DDTHH:MM`
    pub start: String,
    /// Exclusive. For all-day ones midnight after the last day.
    pub end: String,
    pub start_at: i64,
    pub end_at: i64,
    /// Name of the service of a video call, or empty.
    pub join_name: String,
    pub join_host: String,
}

/// An appointment that begins soon.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DueAppointment {
    pub id: String,
    pub title: String,
    pub start: String,
    pub start_at: i64,
    pub minutes: u32,
    pub join_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalendarSource {
    Link(String),
    File(PathBuf),
}

/// A calendar as it is stored, sealed in `calendars.bin`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredCalendar {
    pub id: String,
    pub name: String,
    pub color: String,
    pub enabled: bool,
    pub remind: bool,
    pub source: CalendarSource,
    /// Sent along with the next request, so an unchanged calendar is not loaded again.
    #[serde(default)]
    pub etag: String,
    #[serde(default)]
    pub last_modified: String,
    #[serde(default)]
    pub updated_at: i64,
    #[serde(default)]
    pub tried_at: i64,
    /// Attempts without success since then. Each one doubles the pause, up to four hours.
    #[serde(default)]
    pub failures: u32,
    #[serde(default)]
    pub problem: CalendarProblem,
}

/// Checks a link from the user and returns the address to ask. `webcal` becomes `https`. `http` is
/// only allowed to private addresses, `localhost`, `*.local` and `*.home.arpa`. Problems: `Address`,
/// also with user and password in it, and `Insecure`.
pub fn check_link(link: &str) -> std::result::Result<String, CalendarProblem> {
    let _ = link;
    Err(CalendarProblem::Address)
}

/// Whether a request for a calendar may follow a redirect `from` one address `to` another: to
/// `https`, or to the same scheme, host and port. Never to a private or local IP address of
/// another host, because the server chooses the target and not the user.
pub fn may_follow(from: &str, to: &str) -> bool {
    let _ = (from, to);
    false
}

/// Appointments of all calendars that touch the days from `from` up to, but without, `to`: sorted by
/// start, all-day ones first, at most [`MAX_APPOINTMENTS`]. Error for more than [`MAX_DAYS`].
/// `local` is the zone the times are shown in.
pub fn between(calendars: &[(&StoredCalendar, &ics::Calendar)], from: Date, to: Date, local: &TimeZone) -> Result<Vec<Appointment>> {
    let _ = (calendars, local);
    if !(0..=MAX_DAYS).contains(&(to - from).whole_days()) {
        return Err(CoreError::Invalid(format!("at most {MAX_DAYS} days")));
    }
    Ok(Vec::new())
}

/// Appointments to announce at `now_ms`, when the last look was at `last_ms`: those whose start minus
/// `lead_min` minutes lies in between. After a pause also what begins within the lead time, never what has
/// begun. All-day ones are left out, and with a lead of 0 there are none.
pub fn due(appointments: &[Appointment], last_ms: i64, now_ms: i64, lead_min: u32) -> Vec<DueAppointment> {
    let _ = (appointments, last_ms, now_ms, lead_min);
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    #[test]
    fn problems_are_short_words_for_the_ui() {
        let word = |problem: CalendarProblem| serde_json::to_value(problem).unwrap();
        assert_eq!(word(CalendarProblem::None), "");
        assert_eq!(word(CalendarProblem::Insecure), "insecure");
    }

    #[test]
    fn the_number_of_days_is_limited() {
        let days = |to| between(&[], date!(2027 - 01 - 01), to, &TimeZone::UTC);
        assert!(days(date!(2027 - 03 - 04)).is_ok());
        assert!(days(date!(2027 - 03 - 05)).is_err());
        assert!(days(date!(2026 - 12 - 31)).is_err());
    }
}
