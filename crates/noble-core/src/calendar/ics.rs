//! Reads ICS files (RFC 5545) as calendars write them: folded lines, zones by several names,
//! repeated events with exceptions.

use super::rule::Rule;
use super::CalendarProblem;
use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use jiff::SignedDuration;

/// A time in a calendar.
#[derive(Debug, Clone, PartialEq)]
pub struct Moment {
    pub at: DateTime,
    pub zone: Zone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Zone {
    /// A whole day, without a time.
    Day,
    /// The same wall clock time everywhere.
    Floating,
    Utc,
    /// Name of a zone in the file, see [`super::zones`].
    Named(String),
}

/// An entry with everything that decides when it takes place.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub uid: String,
    pub start: Moment,
    pub end: Option<Moment>,
    pub duration: Option<SignedDuration>,
    pub rule: Option<Rule>,
    /// Further dates, at most 1,000.
    pub also: Vec<Moment>,
    /// Dates that are left out, at most 1,000.
    pub except: Vec<Moment>,
    /// The date of a series this entry replaces.
    pub replaces: Option<Moment>,
    pub cancelled: bool,
    pub sequence: i64,
    pub title: String,
    pub place: String,
    /// Texts that may hold the link of a video call, the best one first.
    pub links: Vec<String>,
}

/// A calendar in memory.
#[derive(Debug, Clone, Default)]
pub struct Calendar {
    /// What the calendar calls itself, or empty.
    pub name: String,
    pub events: Vec<Event>,
    /// Entries and rules that could not be read completely.
    pub skipped: u32,
}

/// One date of an entry, in local time.
#[derive(Debug, Clone, PartialEq)]
pub struct Occurrence {
    /// Index into [`Calendar::events`].
    pub event: usize,
    pub start: DateTime,
    /// Exclusive.
    pub end: DateTime,
    pub all_day: bool,
}

/// Reads a calendar. Lines above 64 KiB and entries beyond [`super::MAX_EVENTS`] are skipped and
/// counted. Problem `Format` when there is no `VCALENDAR`.
pub fn read(bytes: &[u8]) -> Result<Calendar, CalendarProblem> {
    let _ = bytes;
    Err(CalendarProblem::Format)
}

impl Calendar {
    /// All dates that touch the days from `from` up to, but without, `to`. Exceptions apply also when
    /// they come from far away. Takes at most 60,000 steps for a series and 1,000,000 for all, so a
    /// hostile file costs time but never blocks.
    pub fn between(&self, from: Date, to: Date, local: &TimeZone) -> Vec<Occurrence> {
        let _ = (from, to, local);
        Vec::new()
    }
}
