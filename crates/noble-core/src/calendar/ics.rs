//! Reads ICS files (RFC 5545) as calendars write them: folded lines, zones by several names,
//! repeated events with exceptions.

use std::borrow::Cow;
use std::collections::HashMap;

use super::join::{self, Join};
use super::rule::{self, Rule};
use super::zones::{self, Part};
use super::{CalendarProblem, MAX_EVENTS, MAX_NAME, MAX_TEXT};
use crate::sanitize::clean_text;
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;
use jiff::SignedDuration;

/// What is read of a line. Only pictures and long descriptions have more.
const MAX_LINE: usize = 64 * 1024;
/// Dates in the lists of one entry.
const MAX_DATES: usize = 1_000;
/// Different names of zones in a file, and parts of one zone.
const MAX_ZONES: usize = 1_000;
/// Blocks inside of each other. Three are usual.
const MAX_DEPTH: usize = 16;
/// Longest entry with a `DURATION`.
const MAX_DURATION: i64 = 366 * 86_400;

/// A time in a calendar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    pub at: DateTime,
    pub zone: Zone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// A whole day, without a time.
    Day,
    /// The same wall clock time everywhere.
    Floating,
    Utc,
    /// Number of a zone in the calendar.
    Named(usize),
}

/// An entry with everything that decides when it takes place.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub uid: String,
    pub start: Moment,
    pub end: Option<Moment>,
    pub duration: Option<SignedDuration>,
    pub rule: Option<Rule>,
    /// Further dates.
    pub also: Vec<Moment>,
    /// Dates that are left out.
    pub except: Vec<Moment>,
    /// The date of a series this entry replaces.
    pub replaces: Option<Moment>,
    pub cancelled: bool,
    pub sequence: i64,
    pub title: String,
    pub place: String,
    /// The video call, if there is one.
    pub join: Option<Join>,
}

/// A calendar in memory.
#[derive(Debug, Clone, Default)]
pub struct Calendar {
    /// What the calendar calls itself, or empty.
    pub name: String,
    pub events: Vec<Event>,
    /// Entries that could not be read, or only in part.
    pub skipped: u32,
    /// The zones the entries name. `None` for an unknown one, whose times are taken as local.
    pub(super) zones: Vec<Option<TimeZone>>,
}

/// Reads a calendar. Entries beyond [`MAX_EVENTS`] are skipped and counted. Problem `Format` when there is
/// no `VCALENDAR` or when it has no end, for example after half a download.
pub fn read(bytes: &[u8]) -> Result<Calendar, CalendarProblem> {
    let mut reader = Reader::default();
    for line in lines(bytes) {
        if let Some(line) = Line::split(&line) {
            reader.take(&line)?;
        }
    }
    reader.finish()
}

// Lines -----------------------------------------------------------------------

/// Joins folded lines, also where one breaks in the middle of a character. Only copies those that are folded.
fn lines(bytes: &[u8]) -> impl Iterator<Item = Cow<'_, str>> {
    let mut rest = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let first = next_line(&mut rest);
        if !matches!(rest.first(), Some(b' ' | b'\t')) {
            return Some(decode(&first[..first.len().min(MAX_LINE)]));
        }
        let mut joined = first[..first.len().min(MAX_LINE)].to_vec();
        while matches!(rest.first(), Some(b' ' | b'\t')) {
            let more = &next_line(&mut rest)[1..];
            joined.extend_from_slice(&more[..more.len().min(MAX_LINE - joined.len())]);
        }
        Some(decode(&joined).into_owned().into())
    })
}

fn next_line<'a>(rest: &mut &'a [u8]) -> &'a [u8] {
    let end = memchr::memchr(b'\n', rest).unwrap_or(rest.len());
    let mut line = &rest[..end];
    *rest = &rest[(end + 1).min(rest.len())..];
    while let [shorter @ .., b'\r'] = line {
        line = shorter;
    }
    line
}

/// Old programs write Latin-1 instead of UTF-8.
fn decode(line: &[u8]) -> Cow<'_, str> {
    match std::str::from_utf8(line) {
        Ok(text) => text.into(),
        // Cut in the middle of a character.
        Err(error) if error.error_len().is_none() => String::from_utf8_lossy(&line[..error.valid_up_to()]),
        Err(_) => line.iter().map(|byte| char::from(*byte)).collect::<String>().into(),
    }
}

/// `NAME;KEY="a:b":value`
struct Line<'a> {
    name: String,
    params: &'a str,
    value: &'a str,
}

impl<'a> Line<'a> {
    fn split(line: &'a str) -> Option<Self> {
        let mut is_quoted = false;
        let colon = line.bytes().position(|byte| {
            is_quoted ^= byte == b'"';
            byte == b':' && !is_quoted
        })?;
        let (head, value) = (&line[..colon], line[colon + 1..].trim());
        let (name, params) = head.split_once(';').unwrap_or((head, ""));
        Some(Self {
            name: name.trim().to_ascii_uppercase(),
            params,
            value,
        })
    }

    fn param(&self, key: &str) -> Option<&'a str> {
        let mut is_quoted = false;
        let params = self.params.split(move |c| {
            is_quoted ^= c == '"';
            c == ';' && !is_quoted
        });
        let (_, value) = params
            .filter_map(|param| param.split_once('='))
            .find(|(name, _)| name.trim().eq_ignore_ascii_case(key))?;
        Some(value.trim().trim_matches('"'))
    }

    /// The value as one line, without `\n`, `\,` and what else is escaped.
    fn text(&self, max_chars: usize) -> String {
        let mut text = unescape(self.value).split_whitespace().collect::<Vec<_>>().join(" ");
        clean_text(&mut text, max_chars);
        text
    }
}

fn unescape(value: &str) -> String {
    let mut text = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => text.extend(chars.next().map(|c| if matches!(c, 'n' | 'N') { '\n' } else { c })),
            c => text.push(c),
        }
    }
    text
}

// Values ----------------------------------------------------------------------

/// `20270324`, `20270324T0930` or `20270324T093000Z`, and whether it is UTC.
pub(super) fn date_time(text: &str) -> Option<((Date, Option<Time>), bool)> {
    let text = text.trim();
    let (text, is_utc) = match text.strip_suffix(['Z', 'z']) {
        Some(text) => (text, true),
        None => (text, false),
    };
    let Some((day, time)) = text.split_once(['T', 't']) else {
        return Some(((date(text)?, None), false));
    };
    let [hour, minute, second] = match time.len() {
        4 if time.is_ascii() => [&time[..2], &time[2..], "00"],
        6 if time.is_ascii() => [&time[..2], &time[2..4], &time[4..]],
        _ => return None,
    }
    .map(number);
    // A leap second has no place on a clock with 60.
    let time = Time::new(hour? as i8, minute? as i8, second?.min(59) as i8, 0).ok()?;
    Some(((date(day)?, Some(time)), is_utc))
}

fn date(text: &str) -> Option<Date> {
    if text.len() != 8 || !text.is_ascii() {
        return None;
    }
    Date::new(number(&text[..4])?, number(&text[4..6])? as i8, number(&text[6..])? as i8).ok()
}

/// Only digits, at most four.
fn number(text: &str) -> Option<i16> {
    let is_number = (1..=4).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit());
    is_number.then(|| text.parse().ok())?
}

/// `PT1H30M`, `P1DT2H` or `P2W`. Negative ones make no sense for an entry.
fn duration(text: &str) -> Option<SignedDuration> {
    let rest = text.trim_start_matches('+').strip_prefix('P')?;
    let (mut total, mut number) = (0i64, 0i64);
    for c in rest.chars() {
        let unit = match c {
            'T' => continue,
            '0'..='9' => {
                number = number.checked_mul(10)?.checked_add(i64::from(c as u8 - b'0'))?;
                continue;
            }
            'W' => 7 * 86_400,
            'D' => 86_400,
            'H' => 3_600,
            'M' => 60,
            'S' => 1,
            _ => return None,
        };
        total = total.checked_add(number.checked_mul(unit)?)?;
        number = 0;
    }
    Some(SignedDuration::from_secs(total.min(MAX_DURATION)))
}

// Blocks ----------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Block {
    Calendar,
    Event,
    Zone,
    /// Standard time or summer time of a zone.
    Part {
        is_summer: bool,
    },
    Other,
}

impl Block {
    fn named(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "VCALENDAR" => Self::Calendar,
            "VEVENT" => Self::Event,
            "VTIMEZONE" => Self::Zone,
            "STANDARD" => Self::Part { is_summer: false },
            "DAYLIGHT" => Self::Part { is_summer: true },
            _ => Self::Other,
        }
    }
}

/// An entry while it is read.
#[derive(Default)]
struct Draft {
    uid: String,
    start: Option<Moment>,
    end: Option<Moment>,
    duration: Option<SignedDuration>,
    rule: Option<Rule>,
    also: Vec<Moment>,
    except: Vec<Moment>,
    replaces: Option<Moment>,
    cancelled: bool,
    sequence: i64,
    title: String,
    place: String,
    /// Texts that may hold the link of a video call, each with its rank. 0 is the best.
    links: Vec<(u8, String)>,
    /// Something in it cannot be read or is not supported.
    is_partly: bool,
}

/// A zone of its own, as Outlook writes `Customized Time Zone`.
#[derive(Default)]
struct OwnZone {
    name: String,
    /// The name in the IANA list, which some programs add.
    location: String,
    parts: Vec<Part>,
}

#[derive(Default)]
struct Reader {
    calendar: Calendar,
    /// The open blocks.
    path: Vec<Block>,
    draft: Draft,
    zone: OwnZone,
    part: Part,
    /// Names of zones and their number in the calendar.
    names: HashMap<String, usize>,
    own_zones: HashMap<String, TimeZone>,
    is_complete: bool,
}

impl Reader {
    fn take(&mut self, line: &Line) -> Result<(), CalendarProblem> {
        match line.name.as_str() {
            "BEGIN" => return self.begin(Block::named(line.value)),
            "END" => self.end(Block::named(line.value)),
            name => match self.path.last() {
                Some(Block::Calendar) => self.calendar_line(name, line),
                Some(Block::Event) => self.event_line(name, line),
                Some(Block::Zone) => match name {
                    "TZID" => self.zone.name = zone_name(line.value).to_owned(),
                    "X-LIC-LOCATION" => self.zone.location = line.value.to_owned(),
                    _ => {}
                },
                Some(Block::Part { .. }) => self.part_line(name, line),
                _ => {}
            },
        }
        Ok(())
    }

    fn begin(&mut self, block: Block) -> Result<(), CalendarProblem> {
        if matches!(block, Block::Event | Block::Zone) {
            // The end of the one before is missing.
            if let Some(open) = self.path.iter().position(|open| matches!(open, Block::Event | Block::Zone)) {
                self.calendar.skipped += u32::from(self.path[open] == Block::Event);
                self.path.truncate(open);
            }
        }
        match block {
            Block::Event => self.draft = Draft::default(),
            Block::Zone => self.zone = OwnZone::default(),
            Block::Part { is_summer } => {
                self.part = Part {
                    is_summer,
                    ..Part::default()
                }
            }
            _ => {}
        }
        if self.path.len() == MAX_DEPTH {
            return Err(CalendarProblem::Format);
        }
        self.path.push(block);
        Ok(())
    }

    /// Closes a block and everything in it that was left open.
    fn end(&mut self, block: Block) {
        let Some(open) = self.path.iter().rposition(|open| *open == block) else {
            return;
        };
        self.path.truncate(open);
        match block {
            Block::Calendar => self.is_complete = true,
            Block::Event => self.end_event(),
            Block::Part { .. } if self.zone.parts.len() < MAX_ZONES => self.zone.parts.push(std::mem::take(&mut self.part)),
            Block::Zone if self.own_zones.len() < MAX_ZONES => {
                let zone = std::mem::take(&mut self.zone);
                if let Some(rules) = zones::find(&zone.location).or_else(|| zones::from_parts(&zone.parts)) {
                    self.own_zones.insert(zone.name, rules);
                }
            }
            _ => {}
        }
    }

    fn calendar_line(&mut self, name: &str, line: &Line) {
        if matches!(name, "X-WR-CALNAME" | "NAME") && self.calendar.name.is_empty() {
            self.calendar.name = line.text(MAX_NAME);
        }
    }

    fn part_line(&mut self, name: &str, line: &Line) {
        match name {
            "DTSTART" => {
                self.part.start = date_time(line.value).map(|((day, time), _)| day.to_datetime(time.unwrap_or(Time::midnight())));
            }
            "TZOFFSETTO" => self.part.offset = zones::offset(line.value),
            "RRULE" => self.part.rule = rule::parse(line.value),
            _ => {}
        }
    }

    fn event_line(&mut self, name: &str, line: &Line) {
        match name {
            "UID" => line.value.clone_into(&mut self.draft.uid),
            "DTSTART" => self.draft.start = self.moment(line, line.value),
            "DTEND" => {
                self.draft.end = self.moment(line, line.value);
                self.draft.is_partly |= self.draft.end.is_none();
            }
            "DURATION" => {
                self.draft.duration = duration(line.value);
                self.draft.is_partly |= self.draft.duration.is_none();
            }
            "RRULE" => {
                // More than one is allowed, but nobody writes that.
                self.draft.is_partly |= self.draft.rule.is_some();
                self.draft.rule = rule::parse(line.value);
                self.draft.is_partly |= self.draft.rule.is_none();
            }
            "EXRULE" => self.draft.is_partly = true,
            "RDATE" => {
                let more = self.moments(line, self.draft.also.len());
                self.draft.also.extend(more);
            }
            "EXDATE" => {
                let more = self.moments(line, self.draft.except.len());
                self.draft.except.extend(more);
            }
            "RECURRENCE-ID" => {
                self.draft.replaces = self.moment(line, line.value);
                self.draft.is_partly |= self.draft.replaces.is_none() || line.param("RANGE").is_some();
            }
            "STATUS" => self.draft.cancelled = line.value.eq_ignore_ascii_case("CANCELLED"),
            "SEQUENCE" => self.draft.sequence = line.value.parse().unwrap_or_default(),
            "SUMMARY" => self.draft.title = line.text(MAX_TEXT),
            "LOCATION" => {
                self.draft.place = line.text(MAX_TEXT);
                self.link(4, line);
            }
            "X-GOOGLE-CONFERENCE" => self.link(0, line),
            "X-MICROSOFT-SKYPETEAMSMEETINGURL" => self.link(1, line),
            "CONFERENCE" => self.link(2, line),
            "URL" => self.link(3, line),
            "DESCRIPTION" => self.link(5, line),
            _ => {}
        }
    }

    fn link(&mut self, rank: u8, line: &Line) {
        if line.value.contains("://") {
            self.draft.links.push((rank, unescape(line.value)));
        }
    }

    fn moment(&mut self, line: &Line, value: &str) -> Option<Moment> {
        let ((day, time), is_utc) = date_time(value)?;
        let is_day = line.param("VALUE").is_some_and(|value| value.eq_ignore_ascii_case("DATE"));
        let zone = match time {
            Some(_) if is_day => Zone::Day,
            None => Zone::Day,
            Some(_) if is_utc => Zone::Utc,
            Some(_) => line.param("TZID").map_or(Zone::Floating, |name| self.zone_number(name)),
        };
        let time = time.filter(|_| zone != Zone::Day).unwrap_or(Time::midnight());
        Some(Moment {
            at: day.to_datetime(time),
            zone,
        })
    }

    /// The dates of a line, as many as fit to those the entry has. A period only counts with its start.
    fn moments(&mut self, line: &Line, before: usize) -> Vec<Moment> {
        let mut list = Vec::new();
        for value in line.value.split(',').filter(|value| !value.trim().is_empty()) {
            let moment = self.moment(line, value.split('/').next().unwrap_or(value));
            if moment.is_none() || before + list.len() == MAX_DATES {
                self.draft.is_partly = true;
                break;
            }
            list.extend(moment);
        }
        list
    }

    fn zone_number(&mut self, name: &str) -> Zone {
        let name = zone_name(name);
        if let Some(number) = self.names.get(name) {
            return Zone::Named(*number);
        }
        let number = self.names.len();
        // Beyond the limit the number leads nowhere, like an unknown name.
        if number < MAX_ZONES {
            self.names.insert(name.to_owned(), number);
        }
        Zone::Named(number)
    }

    fn end_event(&mut self) {
        let draft = std::mem::take(&mut self.draft);
        let Some(start) = draft.start.filter(|_| self.calendar.events.len() < MAX_EVENTS) else {
            self.calendar.skipped += 1;
            return;
        };
        self.calendar.skipped += u32::from(draft.is_partly);
        let mut links = draft.links;
        links.sort_by_key(|(rank, _)| *rank);
        self.calendar.events.push(Event {
            uid: draft.uid,
            start,
            end: draft.end,
            duration: draft.duration,
            rule: draft.rule,
            also: draft.also,
            except: draft.except,
            replaces: draft.replaces,
            cancelled: draft.cancelled,
            sequence: draft.sequence,
            title: draft.title,
            place: draft.place,
            join: links.iter().find_map(|(_, text)| join::find(text)),
        });
    }

    fn finish(self) -> Result<Calendar, CalendarProblem> {
        if !self.is_complete {
            return Err(CalendarProblem::Format);
        }
        let mut calendar = self.calendar;
        calendar.zones = vec![None; self.names.len()];
        for (name, number) in &self.names {
            // Our own list knows more about a zone than most files.
            calendar.zones[*number] = zones::find(name).or_else(|| self.own_zones.get(name).cloned());
        }
        let is_unknown =
            |event: &&Event| matches!(event.start.zone, Zone::Named(number) if !matches!(calendar.zones.get(number), Some(Some(_))));
        calendar.skipped += calendar.events.iter().filter(is_unknown).count() as u32;
        Ok(calendar)
    }
}

fn zone_name(name: &str) -> &str {
    name.trim().trim_matches('"')
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn calendar(lines: &str) -> Result<Calendar, CalendarProblem> {
        read(
            format!(
                "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{}\r\nEND:VCALENDAR\r\n",
                lines.replace('\n', "\r\n")
            )
            .as_bytes(),
        )
    }

    /// The only entry, with a start and these lines.
    fn entry(lines: &str) -> Event {
        let mut calendar = calendar(&format!("BEGIN:VEVENT\nDTSTART:20260324T080000Z\n{lines}\nEND:VEVENT")).unwrap();
        assert_eq!(calendar.events.len(), 1);
        calendar.events.remove(0)
    }

    #[test]
    fn texts_are_unfolded_and_unescaped() {
        let event =
            entry("SUMMARY:Besprechung mit\\, Komma\\; und Umla\n ut äö\\n\\nzweite\n\t Zeile \\\\ Ende\nLOCATION:  Raum 3:\\NHof ");
        assert_eq!(event.title, "Besprechung mit, Komma; und Umlaut äö zweite Zeile \\ Ende");
        assert_eq!(event.place, "Raum 3: Hof");
        assert_eq!(entry("SUMMARY;LANGUAGE=de;X-A=\"a:b;c\":Titel").title, "Titel");
        assert_eq!(entry("summary:klein").title, "klein");
        assert_eq!(entry("SUMMARY:a\\").title, "a");
        assert_eq!(entry("SUMMARY:\u{202e}gro\u{0}ß").title, entry("SUMMARY:groß").title);
        assert_eq!(entry(&format!("SUMMARY:{}", "ä".repeat(5_000))).title.chars().count(), MAX_TEXT);
    }

    #[test]
    fn a_line_may_break_inside_of_a_character() {
        let text = b"BEGIN:VCALENDAR\r\nX-WR-CALNAME:\xC3\r\n \xA4rzte\r\nEND:VCALENDAR";
        assert_eq!(read(text).unwrap().name, "ärzte");
    }

    #[test]
    fn several_ways_to_write_lines() {
        let text = "BEGIN:VCALENDAR\nX-WR-CALNAME:Arbeit\\, privat\nBEGIN:VEVENT\nDTSTART:20260324\nEND:VEVENT\nEND:VCALENDAR";
        for text in [
            text.to_owned(),
            text.replace('\n', "\r\n"),
            text.replace('\n', "\r\r\n"),
            format!("\u{feff}{text}"),
            text.replace('\n', "\n\n"),
        ] {
            let calendar = read(text.as_bytes()).unwrap();
            assert_eq!(
                (calendar.name.as_str(), calendar.events.len(), calendar.skipped),
                ("Arbeit, privat", 1, 0)
            );
        }
        let old = b"BEGIN:VCALENDAR\nX-WR-CALNAME:B\xFCro\nEND:VCALENDAR";
        assert_eq!(read(old).unwrap().name, "Büro");
    }

    #[test]
    fn a_picture_in_an_entry_does_no_harm() {
        let picture = format!("ATTACH;ENCODING=BASE64:{}", "QUJD\n QUJD".repeat(100_000));
        let event = entry(&format!("{picture}\nSUMMARY:Danach"));
        assert_eq!(event.title, "Danach");
    }

    #[test]
    fn what_is_no_calendar() {
        for text in [
            "",
            "<!doctype html><title>Anmelden</title>",
            "BEGIN:VEVENT\nEND:VEVENT",
            "\u{0}\u{0}\u{0}\u{0}",
            "BEGIN:VCARD\nEND:VCARD",
            // Only half of it arrived.
            "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20260324\nEND:VEVENT\n",
        ] {
            assert_eq!(read(text.as_bytes()).unwrap_err(), CalendarProblem::Format, "{text}");
        }
        assert_eq!(read(&[0; 100_000]).unwrap_err(), CalendarProblem::Format);
        assert_eq!(calendar(&"BEGIN:VALARM\n".repeat(100_000)).unwrap_err(), CalendarProblem::Format);
        assert!(calendar("").unwrap().events.is_empty());
    }

    #[test]
    fn blocks_inside_and_beside_entries() {
        let calendar = calendar(
            "BEGIN:VTODO
DTSTART:20260324T050000Z
SUMMARY:Aufgabe
END:VTODO
BEGIN:VEVENT
DTSTART:20260324T080000Z
BEGIN:VALARM
SUMMARY:Alarm
DURATION:PT5M
END:VALARM
SUMMARY:Termin
END:VEVENT
BEGIN:VEVENT
SUMMARY:ohne Anfang
END:VEVENT
END:VEVENT
BEGIN:VEVENT
DTSTART:20260324T080000Z
SUMMARY:ohne Ende
BEGIN:VEVENT
DTSTART:20260325T080000Z
SUMMARY:Letzter
END:VEVENT",
        )
        .unwrap();
        let titles: Vec<_> = calendar.events.iter().map(|event| event.title.as_str()).collect();
        assert_eq!(titles, ["Termin", "Letzter"]);
        assert_eq!(calendar.events[0].duration, None);
        assert_eq!(calendar.skipped, 2);
    }

    #[test]
    fn several_calendars_in_one_file() {
        let one = |name: &str| format!("BEGIN:VCALENDAR\nX-WR-CALNAME:{name}\nBEGIN:VEVENT\nDTSTART:20260324\nEND:VEVENT\nEND:VCALENDAR\n");
        let calendar = read(format!("{}{}", one("Eins"), one("Zwei")).as_bytes()).unwrap();
        assert_eq!((calendar.name.as_str(), calendar.events.len()), ("Eins", 2));
    }

    #[test]
    fn what_cannot_be_read_is_counted() {
        for (line, skipped) in [
            ("SUMMARY:gut", 0),
            ("RRULE:FREQ=DAILY", 0),
            ("RRULE:FREQ=HOURLY", 1),
            ("EXRULE:FREQ=DAILY", 1),
            ("DTEND:morgen", 1),
            ("DURATION:-PT1H", 1),
            ("RDATE:20260301,unsinn", 1),
            ("RECURRENCE-ID;RANGE=THISANDFUTURE:20260324T080000Z", 1),
            ("DTSTART;TZID=Mars/Olympus:20260324T080000", 1),
            // Several problems of one entry are one.
            ("RRULE:FREQ=HOURLY\nDTEND:morgen", 1),
        ] {
            let calendar = calendar(&format!("BEGIN:VEVENT\nDTSTART:20260324T080000Z\n{line}\nEND:VEVENT")).unwrap();
            assert_eq!((calendar.events.len(), calendar.skipped), (1, skipped), "{line}");
        }
    }

    #[test]
    fn the_link_of_a_call_by_rank() {
        let url = |lines: &str| entry(lines).join.map(|join| join.url);
        let google = "X-GOOGLE-CONFERENCE:https://meet.google.com/abc-defg-hij";
        let zoom = "LOCATION:https://zoom.us/j/1";
        assert_eq!(url(&format!("{zoom}\n{google}")).unwrap(), "https://meet.google.com/abc-defg-hij");
        assert_eq!(
            url("DESCRIPTION:Dial in:\\nhttps://whereby.com/raum\\nBis gleich\nURL:https://example.org").unwrap(),
            "https://whereby.com/raum"
        );
        assert_eq!(
            url("DESCRIPTION:https://teams.microsoft.com/l/meetup-join/19%3ameeting\n _lang%40thread.v2/0?context=%7b%22Tid%22%7d")
                .unwrap(),
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_lang%40thread.v2/0?context=%7b%22Tid%22%7d"
        );
        assert_eq!(url("DESCRIPTION:https://example.org/a"), None);
    }

    #[test]
    fn times_and_days() {
        let read =
            |text| date_time(text).map(|((day, time), is_utc)| (day.to_datetime(time.unwrap_or(Time::midnight())), time.is_some(), is_utc));
        assert_eq!(read("20260324"), Some((date(2026, 3, 24).at(0, 0, 0, 0), false, false)));
        assert_eq!(read(" 20260324T0930 "), Some((date(2026, 3, 24).at(9, 30, 0, 0), true, false)));
        assert_eq!(read("20261231T235960Z"), Some((date(2026, 12, 31).at(23, 59, 59, 0), true, true)));
        for text in [
            "",
            "2026",
            "2026-03-24",
            "20260230",
            "20260324T",
            "20260324T25",
            "20260324T250000",
            "20260324T09300",
            "20260324Tüü",
            "20260324T1é2",
            "20260324T+9+1+1",
            "ä0260324",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn durations() {
        let minutes = |text| duration(text).map(|length| length.as_mins());
        assert_eq!(minutes("PT1H30M"), Some(90));
        assert_eq!(minutes("+P1DT2H"), Some(26 * 60));
        assert_eq!(minutes("P2W"), Some(14 * 24 * 60));
        assert_eq!(minutes("PT0S"), Some(0));
        assert_eq!(minutes("P900000D"), Some(MAX_DURATION / 60));
        for text in ["", "PT1X", "1H", "-PT5M", "PT99999999999999999999H", "PT9999999999999999H"] {
            assert_eq!(minutes(text), None, "{text}");
        }
    }

    #[test]
    fn a_large_calendar_is_read_up_to_the_limit() {
        let one = |n: usize| {
            format!(
                "BEGIN:VEVENT\nUID:{n}\nDTSTART;TZID=Zone {n}:20260324T080000\nSUMMARY:Termin {n}\nDESCRIPTION:{}\nEND:VEVENT\n",
                "Text ".repeat(40)
            )
        };
        let text = (0..MAX_EVENTS + 5).map(one).collect::<String>();
        let started = std::time::Instant::now();
        let calendar = calendar(&text).unwrap();
        assert!(started.elapsed().as_secs() < 15, "{:?}", started.elapsed());
        assert_eq!(calendar.events.len(), MAX_EVENTS);
        assert_eq!(
            calendar.skipped as usize,
            MAX_EVENTS + 5,
            "all zones are unknown, and five entries are too many"
        );
        assert_eq!(calendar.zones.len(), MAX_ZONES);
    }
}
