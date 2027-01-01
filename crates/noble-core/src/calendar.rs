//! Calendars the user has added, read only. They come as ICS from a link or a file.
//!
//! A private link is like a password: it is stored sealed, never sent to the UI and never part of a
//! backup, a report or an error.

pub mod dates;
pub mod ics;
pub mod join;
pub mod rule;
pub mod zones;

use crate::sanitize::{clean_text, is_absolute_path, is_hex_color, is_host, is_id, split_url};
use crate::{CoreError, Result};
use jiff::civil::DateTime;
/// `TimeZone::system()` is the zone of this PC.
pub use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use time::Date;

use ics::Calendar;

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

impl StoredCalendar {
    /// Whether the calendar is to be looked at again. A server is asked every 30 minutes, later and later
    /// when it refuses. Without a connection no server is bothered, so that is tried again soon, and a file
    /// costs nothing.
    pub fn is_due(&self, now_ms: i64) -> bool {
        const MINUTE: i64 = 60_000;
        let pause = match (self.source.kind(), self.problem) {
            (CalendarKind::File, _) => 1,
            (CalendarKind::Link, CalendarProblem::Offline) => 5,
            (CalendarKind::Link, _) => 30 << self.failures.saturating_sub(1).min(3),
        };
        // The clock may have been set back.
        self.tried_at > now_ms || now_ms - self.tried_at >= pause * MINUTE
    }

    /// Notes an attempt and how it ended.
    pub fn tried(&mut self, now_ms: i64, problem: CalendarProblem) {
        self.tried_at = now_ms;
        self.problem = problem;
        if problem == CalendarProblem::None {
            self.updated_at = now_ms;
            self.failures = 0;
        } else {
            self.failures = self.failures.saturating_add(1);
        }
    }

    /// Takes over what the user has changed, apart from the link. Without a name the calendar gets the one
    /// it would have without the user, and a colour that is none changes nothing.
    pub fn change(&mut self, change: &CalendarChange, content: Option<&Calendar>) {
        if let Some(name) = &change.name {
            self.name = name_for(name, content, &self.source);
        }
        if let Some(color) = change.color.as_ref().filter(|color| is_hex_color(color)) {
            self.color.clone_from(color);
        }
        self.enabled = change.enabled.unwrap_or(self.enabled);
        self.remind = change.remind.unwrap_or(self.remind);
    }

    /// What the UI may know. `content` is missing until it was read.
    pub fn info(&self, content: Option<&Calendar>) -> CalendarInfo {
        CalendarInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            color: self.color.clone(),
            enabled: self.enabled,
            remind: self.remind,
            kind: self.source.kind(),
            place: self.source.place(),
            encrypted: !matches!(&self.source, CalendarSource::Link(link) if link.starts_with("http:")),
            updated_at: self.updated_at,
            problem: self.problem,
            events: content.map_or(0, |content| content.events.len() as u32),
            skipped: content.map_or(0, |content| content.skipped),
        }
    }
}

impl CalendarSource {
    /// Checks what the user has entered.
    pub fn from_draft(draft: &CalendarDraft) -> std::result::Result<Self, CalendarProblem> {
        match (draft.link.trim(), draft.path.as_str()) {
            (link, "") => check_link(link).map(Self::Link),
            ("", path) => check_file(path).map(Self::File),
            _ => Err(CalendarProblem::Address),
        }
    }

    pub fn kind(&self) -> CalendarKind {
        match self {
            Self::Link(_) => CalendarKind::Link,
            Self::File(_) => CalendarKind::File,
        }
    }

    /// Only the host or the name of the file, for everybody to see.
    pub fn place(&self) -> String {
        match self {
            Self::Link(link) => split_url(link).map_or_else(String::new, |(_, authority)| host_of(authority).to_ascii_lowercase()),
            Self::File(path) => {
                let path = path.to_string_lossy();
                path.rsplit(['/', '\\']).next().unwrap_or_default().to_owned()
            }
        }
    }

    /// Whether both lead to the same calendar.
    pub fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Link(a), Self::Link(b)) => a == b,
            // Windows does not care about the case.
            (Self::File(a), Self::File(b)) => a.as_os_str().eq_ignore_ascii_case(b),
            _ => false,
        }
    }
}

/// Why `source` cannot become a calendar of `list`, apart from the one with the id `own`.
pub fn refusal(list: &[StoredCalendar], source: &CalendarSource, own: Option<&str>) -> CalendarProblem {
    let mut others = list.iter().filter(|other| own != Some(other.id.as_str()));
    if others.any(|other| other.source.is_same(source)) {
        CalendarProblem::Exists
    } else if own.is_none() && list.len() >= MAX_CALENDARS {
        CalendarProblem::Limit
    } else {
        CalendarProblem::None
    }
}

/// The name for a calendar: `wish` if there is one, else what the calendar calls itself, else its place.
pub fn name_for(wish: &str, content: Option<&Calendar>, source: &CalendarSource) -> String {
    let own = content.map_or("", |content| content.name.as_str());
    let place = source.place();
    let place = place.strip_suffix(".ics").unwrap_or(&place);
    let names = [wish, own, place].map(|name| {
        let mut name = name.to_owned();
        clean_text(&mut name, MAX_NAME);
        name.trim().to_owned()
    });
    names.into_iter().find(|name| !name.is_empty()).unwrap_or_else(|| "?".into())
}

/// Readable on light and dark ground.
const COLORS: [&str; MAX_CALENDARS] = [
    "#4f8ef7", "#f0883e", "#3fb26f", "#a371f7", "#e5534b", "#2ba8b8", "#d4a72c", "#e06ab0", "#7f8ea3", "#8fb339",
];

/// `wish` if it is a colour, else one that no other calendar has.
pub fn color_for(wish: &str, others: &[StoredCalendar]) -> String {
    if is_hex_color(wish) {
        return wish.to_owned();
    }
    let is_free = |color: &&&str| others.iter().all(|other| !other.color.eq_ignore_ascii_case(color));
    (*COLORS.iter().find(is_free).unwrap_or(&COLORS[0])).to_owned()
}

/// Drops entries of a list from a file that could not have been added here.
pub fn sanitize(list: &mut Vec<StoredCalendar>) {
    let mut ids = HashSet::new();
    list.retain_mut(|calendar| {
        calendar.color = color_for(&calendar.color, &[]);
        calendar.name = name_for(&calendar.name, None, &calendar.source);
        let is_fine = match &calendar.source {
            CalendarSource::Link(link) => check_link(link).as_ref() == Ok(link),
            CalendarSource::File(path) => check_file(&path.to_string_lossy()).is_ok(),
        };
        // The id is part of a file name.
        is_fine && is_id(&calendar.id) && ids.insert(calendar.id.to_ascii_lowercase())
    });
    list.truncate(MAX_CALENDARS);
}

/// Checks a link from the user and returns the address to ask. `webcal` becomes `https`. `http` is
/// only allowed to private addresses, `localhost`, `*.local` and `*.home.arpa`. Problems: `Address`,
/// also with user and password in it, and `Insecure`.
pub fn check_link(link: &str) -> std::result::Result<String, CalendarProblem> {
    let (scheme, rest) = link.trim().split_once("://").ok_or(CalendarProblem::Address)?;
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "https" | "webcal" | "webcals" => "https",
        "http" => "http",
        _ => return Err(CalendarProblem::Address),
    };
    let link = format!("{scheme}://{rest}");
    let (_, authority) = split_url(&link).ok_or(CalendarProblem::Address)?;
    if !is_host(authority) || is_odd_number(host_of(authority)) {
        return Err(CalendarProblem::Address);
    }
    if scheme == "http" && !is_at_home(host_of(authority)) {
        return Err(CalendarProblem::Insecure);
    }
    Ok(link)
}

/// Only files with the ending `.ics` on this PC. At a path in the network Windows would sign in at a
/// foreign server.
fn check_file(path: &str) -> std::result::Result<PathBuf, CalendarProblem> {
    let is_calendar = Path::new(path)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ics"));
    let is_network = matches!(path.as_bytes(), [b'/' | b'\\', b'/' | b'\\', ..]);
    if is_calendar && !is_network && is_absolute_path(path) {
        Ok(PathBuf::from(path))
    } else {
        Err(CalendarProblem::File)
    }
}

/// Whether a request for a calendar may follow a redirect `from` one address `to` another: to
/// `https`, or to the same scheme, host and port. Never to a private or local address of another
/// host, because the server chooses the target and not the user.
pub fn may_follow(from: &str, to: &str) -> bool {
    let (Some((from_scheme, from)), Some((to_scheme, to))) = (split_url(from), split_url(to)) else {
        return false;
    };
    if from_scheme == to_scheme && from.eq_ignore_ascii_case(to) {
        return true;
    }
    let host = host_of(to);
    to_scheme == "https" && (host.eq_ignore_ascii_case(host_of(from)) || !(is_at_home(host) || is_odd_number(host)))
}

/// Without the port. An IPv6 address keeps its brackets.
fn host_of(authority: &str) -> &str {
    let end = match authority.find(']') {
        Some(end) => end + 1,
        None => authority.find(':').unwrap_or(authority.len()),
    };
    &authority[..end]
}

/// This PC and its own network.
fn is_at_home(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    let host = host.trim_end_matches('.');
    match host.trim_start_matches('[').trim_end_matches(']').parse() {
        Ok(IpAddr::V4(ip)) => is_private(ip),
        Ok(IpAddr::V6(ip)) => {
            ip.to_ipv4_mapped().is_some_and(is_private)
                || ip == Ipv6Addr::LOCALHOST
                || ip == Ipv6Addr::UNSPECIFIED
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
        }
        Err(_) => host == "localhost" || [".localhost", ".local", ".home.arpa"].iter().any(|end| host.ends_with(end)),
    }
}

fn is_private(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified()
}

/// `127.1` and `0x7f000001` are addresses for Windows, although they do not look like one.
fn is_odd_number(host: &str) -> bool {
    let last = host.trim_end_matches('.').rsplit('.').next().unwrap_or_default();
    let is_number = last.bytes().all(|b| b.is_ascii_digit()) || last.to_ascii_lowercase().starts_with("0x");
    is_number && host.parse::<Ipv4Addr>().is_err()
}

/// Reads a calendar and looks once whether all of its series can be followed from `today` on.
pub fn read(bytes: &[u8], today: Date, local: &TimeZone) -> std::result::Result<Calendar, CalendarProblem> {
    let mut content = ics::read(bytes)?;
    if let Some(today) = civil(today) {
        let (_, unfinished) = content.between(today, today.saturating_add(jiff::Span::new().days(MAX_DAYS)), local);
        content.skipped += unfinished;
    }
    Ok(content)
}

/// A day from the UI, as `YYYY-MM-DD`.
pub fn day(text: &str) -> Result<Date> {
    let day = Date::parse(text, time::macros::format_description!("[year]-[month]-[day]"));
    day.map_err(|_| CoreError::Invalid("this is not a day".into()))
}

/// Appointments of all shown calendars that touch the days from `from` up to, but without, `to`: sorted
/// by day, whole days first, at most [`MAX_APPOINTMENTS`]. Each comes with the link to its meeting, or an
/// empty text. Error for more than [`MAX_DAYS`]. `local` is the zone the times are shown in.
pub fn between(calendars: &[(&StoredCalendar, &Calendar)], from: Date, to: Date, local: &TimeZone) -> Result<Vec<(Appointment, String)>> {
    let days = (to - from).whole_days();
    let (Some(first), Some(end), 0..=MAX_DAYS) = (civil(from), civil(to), days) else {
        return Err(CoreError::Invalid(format!("at most {MAX_DAYS} days")));
    };
    let mut found = Vec::new();
    for (stored, content) in calendars.iter().filter(|(stored, _)| stored.enabled) {
        let (dates, _) = content.between(first, end, local);
        found.extend(dates.into_iter().map(|date| (*stored, &content.events[date.event], date)));
    }
    found.sort_by(|(_, a, x), (_, b, y)| {
        let key = |date: &dates::Occurrence| (date.start.date(), !date.all_day, date.start_at);
        key(x).cmp(&key(y)).then_with(|| a.title.cmp(&b.title))
    });
    found.truncate(MAX_APPOINTMENTS);
    let mut ids = HashMap::new();
    Ok(found
        .into_iter()
        .map(|(stored, event, date)| {
            let id = id_of(&stored.id, event, &date);
            let same: &mut u32 = ids.entry(id.clone()).or_default();
            *same += 1;
            let id = if *same == 1 { id } else { format!("{id}-{same}") };
            let join = event.join.as_ref();
            let appointment = Appointment {
                id,
                calendar: stored.id.clone(),
                color: stored.color.clone(),
                title: event.title.clone(),
                place: event.place.clone(),
                all_day: date.all_day,
                start: wall(date.start),
                end: wall(date.end),
                start_at: date.start_at.as_millisecond(),
                end_at: date.end_at.as_millisecond(),
                join_name: join.map_or_else(String::new, |join| join.name.to_owned()),
                join_host: join.map_or_else(String::new, |join| join.host.clone()),
            };
            (appointment, join.map_or_else(String::new, |join| join.url.clone()))
        })
        .collect())
}

/// Stays the same as long as the entry keeps its time, also when the file was loaded again.
fn id_of(calendar: &str, event: &ics::Event, date: &dates::Occurrence) -> String {
    let mut hasher = DefaultHasher::new();
    (&event.uid, date.start_at.as_second(), date.all_day).hash(&mut hasher);
    if event.uid.is_empty() {
        event.title.hash(&mut hasher);
    }
    format!("{calendar}-{:016x}", hasher.finish())
}

fn civil(day: Date) -> Option<jiff::civil::Date> {
    jiff::civil::Date::new(day.year().try_into().ok()?, u8::from(day.month()) as i8, day.day() as i8).ok()
}

fn wall(at: DateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        at.year(),
        at.month(),
        at.day(),
        at.hour(),
        at.minute()
    )
}

/// Appointments to announce at `now_ms`: those that begin within `lead_min` minutes, but never what has
/// begun, is over a whole day or is in `told`. So one that is new or was moved is announced late rather
/// than not at all. With a lead of 0 there are none.
pub fn due(appointments: &[Appointment], told: &HashSet<String>, now_ms: i64, lead_min: u32) -> Vec<DueAppointment> {
    let lead = i64::from(lead_min) * 60_000;
    let is_due = |a: &&Appointment| !a.all_day && a.start_at > now_ms && a.start_at - now_ms <= lead && !told.contains(&a.id);
    let due = appointments.iter().filter(is_due);
    due.map(|a| DueAppointment {
        id: a.id.clone(),
        title: a.title.clone(),
        start: a.start.clone(),
        start_at: a.start_at,
        minutes: ((a.start_at - now_ms + 59_999) / 60_000) as u32,
        join_name: a.join_name.clone(),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    fn stored(id: &str, link: &str) -> StoredCalendar {
        StoredCalendar {
            id: id.into(),
            name: id.into(),
            color: "#4f8ef7".into(),
            enabled: true,
            remind: true,
            source: CalendarSource::Link(link.into()),
            etag: String::new(),
            last_modified: String::new(),
            updated_at: 0,
            tried_at: 0,
            failures: 0,
            problem: CalendarProblem::None,
        }
    }

    fn content(entries: &[(&str, &str, &str)]) -> Calendar {
        let entries = entries
            .iter()
            .map(|(uid, title, lines)| format!("BEGIN:VEVENT\nUID:{uid}\nSUMMARY:{title}\n{lines}\nEND:VEVENT\n"));
        let text = format!(
            "BEGIN:VCALENDAR\nX-WR-CALNAME:Familie\n{}END:VCALENDAR\n",
            entries.collect::<String>()
        );
        ics::read(text.as_bytes()).unwrap()
    }

    #[test]
    fn problems_are_short_words_for_the_ui() {
        let word = |problem: CalendarProblem| serde_json::to_value(problem).unwrap();
        assert_eq!(word(CalendarProblem::None), "");
        assert_eq!(word(CalendarProblem::Insecure), "insecure");
    }

    #[test]
    fn links_that_are_fine() {
        for (link, address) in [
            (
                "https://calendar.google.com/calendar/ical/a%40b/private-1/basic.ics",
                "https://calendar.google.com/calendar/ical/a%40b/private-1/basic.ics",
            ),
            (
                "  webcal://p01-caldav.icloud.com/published/2/AbC\n",
                "https://p01-caldav.icloud.com/published/2/AbC",
            ),
            ("WebCals://cloud.example/x?export", "https://cloud.example/x?export"),
            ("HTTPS://cloud.example:8443/x", "https://cloud.example:8443/x"),
            ("https://192.168.1.5/cal.ics", "https://192.168.1.5/cal.ics"),
            ("http://192.168.1.5:5232/cal.ics", "http://192.168.1.5:5232/cal.ics"),
            ("http://localhost:8080/", "http://localhost:8080/"),
            ("http://nas.local/cal.ics", "http://nas.local/cal.ics"),
            ("http://nas.home.arpa/cal.ics", "http://nas.home.arpa/cal.ics"),
            ("http://[fd00::1]:80/cal.ics", "http://[fd00::1]:80/cal.ics"),
            ("http://[::1]/cal.ics", "http://[::1]/cal.ics"),
        ] {
            assert_eq!(check_link(link).as_deref(), Ok(address), "{link}");
        }
    }

    #[test]
    fn links_that_are_refused() {
        for link in [
            "",
            "calendar.google.com/x",
            "https://",
            "https:///x",
            "ftp://a.example/x",
            "file:///C:/cal.ics",
            "https://user:secret@a.example/x",
            "https://user@a.example/x",
            "https://a.example\\@b.example/x",
            "https://a b.example/x",
            "https://0x7f000001/x",
            "https://127.1/x",
            "https://2130706433/x",
        ] {
            assert_eq!(check_link(link), Err(CalendarProblem::Address), "{link}");
        }
        for link in [
            "http://a.example/x",
            "http://8.8.8.8/x",
            "http://local/x",
            "http://evil-local/x",
            "http://192.168.1.5.a.example/x",
            "http://[2001:db8::1]/x",
        ] {
            assert_eq!(check_link(link), Err(CalendarProblem::Insecure), "{link}");
        }
    }

    #[test]
    fn redirects_stay_safe() {
        for (from, to) in [
            ("https://a.example/x", "https://b.example/y"),
            ("https://a.example/x", "https://a.example/y"),
            ("http://nas.local/x", "http://nas.local/y"),
            ("http://nas.local/x", "https://nas.local/y"),
            ("https://192.168.1.5/x", "https://192.168.1.5:8443/y"),
        ] {
            assert!(may_follow(from, to), "{from} {to}");
        }
        for (from, to) in [
            ("https://a.example/x", "http://a.example/x"),
            ("https://a.example/x", "http://192.168.1.1/x"),
            ("https://a.example/x", "https://192.168.1.1/x"),
            ("https://a.example/x", "https://127.0.0.1/x"),
            ("https://a.example/x", "https://127.1/x"),
            ("https://a.example/x", "https://0x7f.1/x"),
            ("https://a.example/x", "https://localhost/x"),
            ("https://a.example/x", "https://localhost./x"),
            ("https://a.example/x", "https://router.local/x"),
            ("https://a.example/x", "https://[::1]/x"),
            ("https://a.example/x", "https://[::ffff:127.0.0.1]/x"),
            ("https://a.example/x", "https://169.254.169.254/x"),
            ("https://a.example/x", "file:///c:/x"),
            ("http://nas.local/x", "http://nas.local:81/x"),
            ("http://nas.local/x", "http://other.local/x"),
            ("https://a.example/x", ""),
        ] {
            assert!(!may_follow(from, to), "{from} {to}");
        }
    }

    #[test]
    fn a_draft_has_a_link_or_a_file() {
        let source = |link: &str, path: &str| {
            let (link, path) = (link.to_owned(), path.to_owned());
            CalendarSource::from_draft(&CalendarDraft {
                link,
                path,
                ..CalendarDraft::default()
            })
        };
        assert_eq!(
            source("webcal://a.example/x", ""),
            Ok(CalendarSource::Link("https://a.example/x".into()))
        );
        assert_eq!(source("", ""), Err(CalendarProblem::Address));
        assert_eq!(source("https://a.example/x", r"C:\a.ics"), Err(CalendarProblem::Address));
        let file = source("", r"C:\Users\x\Termine.ICS").unwrap();
        assert_eq!((file.kind(), file.place().as_str()), (CalendarKind::File, "Termine.ICS"));
        for path in [
            r"\\server\share\a.ics",
            "//server/share/a.ics",
            r"\\?\C:\a.ics",
            "a.ics",
            r"C:a.ics",
            r"C:\a.txt",
            r"C:\a",
        ] {
            assert_eq!(source("", path), Err(CalendarProblem::File), "{path}");
        }
    }

    #[test]
    fn only_the_host_is_shown() {
        let secret = stored("a", "https://Cloud.Example:8443/geheim/token.ics?key=1");
        let info = secret.info(None);
        assert_eq!(info.place, "cloud.example");
        assert!(!serde_json::to_string(&info).unwrap().contains("geheim"));
        assert!(info.encrypted);
        assert!(!stored("a", "http://[fd00::1]:80/x").info(None).encrypted);
        assert_eq!(stored("a", "http://[fd00::1]:80/x").source.place(), "[fd00::1]");
    }

    #[test]
    fn names_and_colors_for_new_calendars() {
        let (link, file) = (
            stored("a", "https://cloud.example/x").source,
            CalendarSource::File(r"C:\x\Müll.ics".into()),
        );
        let content = content(&[]);
        assert_eq!(name_for("  Arbeit ", Some(&content), &link), "Arbeit");
        assert_eq!(name_for(" ", Some(&content), &link), "Familie");
        assert_eq!(name_for("", None, &link), "cloud.example");
        assert_eq!(name_for("", None, &file), "Müll");

        let mut others = Vec::new();
        for _ in 0..MAX_CALENDARS {
            let color = color_for("", &others);
            assert!(others.iter().all(|other: &StoredCalendar| other.color != color));
            others.push(StoredCalendar {
                color,
                ..stored("a", "https://a.example/x")
            });
        }
        assert!(is_hex_color(&color_for("", &others)));
        assert_eq!(color_for("#123456", &[]), "#123456");
        assert!(is_hex_color(&color_for("red", &[])));
    }

    #[test]
    fn a_changed_list_is_cleaned() {
        let fine = stored("0011223344556677", "https://a.example/x");
        let mut list = vec![
            fine.clone(),
            fine.clone(),
            stored("../../evil", "https://a.example/x"),
            stored("0011223344556678", "http://a.example/x"),
            StoredCalendar {
                source: CalendarSource::File(r"\\server\a.ics".into()),
                ..stored("0011223344556679", "")
            },
            StoredCalendar {
                color: "url(x)".into(),
                name: String::new(),
                ..stored("001122334455667a", "https://b.example/x")
            },
        ];
        sanitize(&mut list);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], fine);
        assert_eq!(list[1].name, "b.example");
        assert!(is_hex_color(&list[1].color));
    }

    #[test]
    fn changes_from_the_user() {
        let mut calendar = stored("a", "https://a.example/x");
        let content = content(&[]);
        let change = |calendar: &mut StoredCalendar, change: CalendarChange| calendar.change(&change, Some(&content));
        change(
            &mut calendar,
            CalendarChange {
                name: Some(" Arbeit ".into()),
                ..Default::default()
            },
        );
        change(
            &mut calendar,
            CalendarChange {
                color: Some("red".into()),
                remind: Some(false),
                ..Default::default()
            },
        );
        assert_eq!(
            (calendar.name.as_str(), calendar.color.as_str(), calendar.enabled, calendar.remind),
            ("Arbeit", "#4f8ef7", true, false)
        );
        change(
            &mut calendar,
            CalendarChange {
                name: Some("  ".into()),
                color: Some("#00ff00".into()),
                ..Default::default()
            },
        );
        assert_eq!((calendar.name.as_str(), calendar.color.as_str()), ("Familie", "#00ff00"));
    }

    #[test]
    fn a_calendar_is_added_once_and_only_ten_fit() {
        let link = |n: usize| CalendarSource::Link(format!("https://a.example/{n}"));
        let mut list: Vec<_> = (0..MAX_CALENDARS - 1)
            .map(|n| stored(&n.to_string(), &format!("https://a.example/{n}")))
            .collect();
        assert_eq!(refusal(&list, &link(0), None), CalendarProblem::Exists);
        assert_eq!(
            refusal(&list, &link(0), Some("0")),
            CalendarProblem::None,
            "the link it has already"
        );
        assert_eq!(refusal(&list, &link(0), Some("1")), CalendarProblem::Exists);
        assert_eq!(refusal(&list, &link(99), None), CalendarProblem::None);
        list[0].source = CalendarSource::File(r"C:\x\Termine.ics".into());
        assert_eq!(
            refusal(&list, &CalendarSource::File(r"c:\X\termine.ICS".into()), None),
            CalendarProblem::Exists
        );
        list.push(stored("last", "https://b.example/"));
        assert_eq!(refusal(&list, &link(99), None), CalendarProblem::Limit);
        assert_eq!(refusal(&list, &link(99), Some("1")), CalendarProblem::None);
    }

    #[test]
    fn days_from_the_ui() {
        assert_eq!(day("2027-01-31").unwrap(), date!(2027 - 01 - 31));
        for text in ["", "2027-1-31", "2027-02-30", "31.01.2027", "2027-01-31T00:00"] {
            assert!(day(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_server_that_refuses_is_asked_less_often() {
        const MINUTE: i64 = 60_000;
        let mut calendar = stored("a", "https://a.example/x");
        let pause = |calendar: &StoredCalendar| {
            (0..600)
                .find(|minute| calendar.is_due(calendar.tried_at + minute * MINUTE))
                .unwrap()
        };
        calendar.tried(1_000_000_000, CalendarProblem::None);
        assert_eq!((pause(&calendar), calendar.updated_at), (30, 1_000_000_000));
        for expected in [30, 60, 120, 240, 240] {
            calendar.tried(2_000_000_000, CalendarProblem::Status);
            assert_eq!(pause(&calendar), expected);
        }
        calendar.failures = u32::MAX;
        calendar.tried(2_000_000_000, CalendarProblem::Offline);
        assert_eq!(pause(&calendar), 5);
        assert_eq!(calendar.updated_at, 1_000_000_000, "the last good state stays");
        calendar.tried(3_000_000_000, CalendarProblem::None);
        assert_eq!(calendar.failures, 0);
        assert!(calendar.is_due(1_000), "the clock was set back");
        calendar.source = CalendarSource::File(r"C:\a.ics".into());
        assert_eq!(pause(&calendar), 1);
    }

    #[test]
    fn the_number_of_days_is_limited() {
        let days = |to| between(&[], date!(2027 - 01 - 01), to, &TimeZone::UTC);
        assert!(days(date!(2027 - 03 - 04)).is_ok());
        assert!(days(date!(2027 - 03 - 05)).is_err());
        assert!(days(date!(2026 - 12 - 31)).is_err());
    }

    #[test]
    fn appointments_of_all_shown_calendars() {
        let (work, home, hidden) = (
            stored("work", "https://a.example/x"),
            stored("home", "https://b.example/x"),
            stored("hidden", "https://c.example/x"),
        );
        let hidden = StoredCalendar { enabled: false, ..hidden };
        let at_work = content(&[
            (
                "1",
                "Runde",
                "DTSTART:20270105T090000Z\nDTEND:20270105T093000Z\nLOCATION:Raum 3\nURL:https://zoom.us/j/1",
            ),
            ("2", "Messe", "DTSTART;VALUE=DATE:20270105\nDTEND;VALUE=DATE:20270107"),
        ]);
        let at_home = content(&[("1", "Arzt", "DTSTART:20270105T090000Z"), ("2", "Kino", "DTSTART:20270104T190000Z")]);
        let found = between(
            &[(&work, &at_work), (&home, &at_home), (&hidden, &at_home)],
            date!(2027 - 01 - 04),
            date!(2027 - 01 - 07),
            &TimeZone::UTC,
        )
        .unwrap();
        let titles: Vec<_> = found.iter().map(|(a, _)| a.title.as_str()).collect();
        assert_eq!(titles, ["Kino", "Messe", "Arzt", "Runde"]);
        let (meeting, link) = &found[3];
        assert_eq!(
            (meeting.start.as_str(), meeting.end.as_str()),
            ("2027-01-05T09:00", "2027-01-05T09:30")
        );
        assert_eq!(
            (meeting.join_name.as_str(), meeting.join_host.as_str(), link.as_str()),
            ("Zoom", "zoom.us", "https://zoom.us/j/1")
        );
        assert_eq!(meeting.end_at - meeting.start_at, 30 * 60_000);
        assert!(found[1].0.all_day && found[1].0.end == "2027-01-07T00:00" && found[1].1.is_empty());
    }

    #[test]
    fn every_appointment_has_its_own_id_that_stays() {
        let calendar = stored("work", "https://a.example/x");
        let entry = ("", "Runde", "DTSTART:20270105T090000Z\nRRULE:FREQ=DAILY;COUNT=3");
        let ids = |entries: &[(&str, &str, &str)]| {
            let content = content(entries);
            let found = between(
                &[(&calendar, &content)],
                date!(2027 - 01 - 04),
                date!(2027 - 01 - 14),
                &TimeZone::UTC,
            )
            .unwrap();
            found.into_iter().map(|(a, _)| a.id).collect::<Vec<_>>()
        };
        let all = ids(&[entry, entry]);
        assert_eq!(all.len(), 6);
        assert_eq!(all.iter().collect::<HashSet<_>>().len(), 6);
        let later = ids(&[("9", "Davor", "DTSTART:20270104T090000Z"), entry]);
        assert!(later[1..].iter().all(|id| all.contains(id)));
    }

    #[test]
    fn no_more_than_the_limit() {
        let calendar = stored("work", "https://a.example/x");
        let many: Vec<_> = (0..80).map(|n| n.to_string()).collect();
        let entries: Vec<_> = many
            .iter()
            .map(|uid| (uid.as_str(), "x", "DTSTART:20270101T090000Z\nRRULE:FREQ=DAILY"))
            .collect();
        let content = content(&entries);
        let found = between(
            &[(&calendar, &content)],
            date!(2027 - 01 - 01),
            date!(2027 - 03 - 01),
            &TimeZone::UTC,
        )
        .unwrap();
        assert_eq!(found.len(), MAX_APPOINTMENTS);
        assert!(found[0].0.start.starts_with("2027-01-01"));
    }

    #[test]
    fn announced_once_and_never_too_late() {
        const MINUTE: i64 = 60_000;
        let start = 1_800_000_000_000;
        let appointment = |id: &str, start_at: i64, all_day: bool| Appointment {
            id: id.into(),
            calendar: "a".into(),
            color: String::new(),
            title: "Runde".into(),
            place: String::new(),
            all_day,
            start: String::new(),
            end: String::new(),
            start_at,
            end_at: start_at,
            join_name: String::new(),
            join_host: String::new(),
        };
        let list = [
            appointment("a", start, false),
            appointment("day", start, true),
            appointment("b", start + 5 * MINUTE, false),
        ];
        let ids = |now, lead, told: &[&str]| {
            let told = told.iter().map(|id| (*id).to_owned()).collect();
            due(&list, &told, now, lead)
                .into_iter()
                .map(|a| (a.id, a.minutes))
                .collect::<Vec<_>>()
        };
        assert!(ids(start - 10 * MINUTE - 1, 10, &[]).is_empty());
        assert_eq!(ids(start - 10 * MINUTE, 10, &[]), [("a".into(), 10)]);
        assert_eq!(
            ids(start - 10 * MINUTE + 5_000, 10, &[]),
            [("a".into(), 10)],
            "a few seconds later it is still ten"
        );
        assert!(ids(start - 9 * MINUTE, 10, &["a"]).is_empty(), "only once");
        // The PC slept, or the appointment is new.
        assert_eq!(ids(start - 90_000, 10, &[]), [("a".into(), 2), ("b".into(), 7)]);
        assert_eq!(ids(start, 10, &[]), [("b".into(), 5)], "not when it has begun");
        assert!(ids(start - MINUTE, 0, &[]).is_empty());
    }
}
