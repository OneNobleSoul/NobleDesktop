//! When the entries of a calendar take place.

use std::collections::{HashMap, HashSet};

use super::ics::{Calendar, Event, Moment, Zone};
use super::rule::Rule;
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Span, Timestamp};

/// Steps all series of a calendar may take together, see [`Rule::walk`].
const MAX_STEPS: u32 = 1_000_000;
/// Dates one calendar may find at once. More than anybody can look at.
const MAX_FOUND: usize = 20_000;

/// One date of an entry.
#[derive(Debug, Clone, PartialEq)]
pub struct Occurrence {
    /// Index into [`Calendar::events`].
    pub event: usize,
    /// In local time, like the end.
    pub start: DateTime,
    /// Exclusive.
    pub end: DateTime,
    pub start_at: Timestamp,
    pub end_at: Timestamp,
    pub all_day: bool,
}

/// Dates of a series that do not take place, or not there.
#[derive(Default)]
struct Gone {
    times: HashSet<Timestamp>,
    /// Given without a time, so they stand for every date on that day.
    days: HashSet<Date>,
    /// The day of each of them, which is all that counts for a series of whole days.
    all: HashSet<Date>,
}

impl Gone {
    fn has(&self, day: Date, start: Timestamp, all_day: bool) -> bool {
        if all_day {
            self.all.contains(&day)
        } else {
            self.times.contains(&start) || self.days.contains(&day)
        }
    }
}

impl Calendar {
    /// All dates that touch the days from `from` up to, but without, `to`, and the number of series that
    /// took too long to follow. Exceptions apply also when they come from far away. Takes at most 60,000
    /// steps for a series and 1,000,000 for all, so a hostile file costs time but never blocks.
    pub fn between(&self, from: Date, to: Date, local: &TimeZone) -> (Vec<Occurrence>, u32) {
        let mut found = Finder {
            calendar: self,
            from,
            to,
            local,
            found: Vec::new(),
        };
        let replaced = found.replaced();
        let none = Gone::default();
        let (mut steps, mut unfinished) = (MAX_STEPS, 0);
        for index in found.current() {
            let event = &self.events[index];
            if event.cancelled {
                continue;
            }
            let moved = if event.replaces.is_none() {
                replaced.get(event.uid.as_str())
            } else {
                None
            };
            unfinished += u32::from(!found.add(index, moved.unwrap_or(&none), &mut steps));
            if found.found.len() == MAX_FOUND {
                unfinished += 1;
                break;
            }
        }
        (found.found, unfinished)
    }
}

/// Looks for the dates of the entries in a window of days.
struct Finder<'a> {
    calendar: &'a Calendar,
    from: Date,
    to: Date,
    local: &'a TimeZone,
    found: Vec<Occurrence>,
}

impl<'a> Finder<'a> {
    fn zone(&self, zone: Zone) -> &'a TimeZone {
        static UTC: TimeZone = TimeZone::UTC;
        match zone {
            Zone::Utc => &UTC,
            Zone::Day | Zone::Floating => self.local,
            Zone::Named(number) => match self.calendar.zones.get(number) {
                Some(Some(zone)) => zone,
                _ => self.local,
            },
        }
    }

    fn instant(&self, moment: &Moment) -> Option<Timestamp> {
        instant(moment.at, self.zone(moment.zone))
    }

    fn gone<'m>(&self, moments: impl Iterator<Item = &'m Moment>) -> Gone {
        let mut gone = Gone::default();
        for moment in moments {
            let day = moment.at.date();
            gone.all.insert(day);
            if moment.zone == Zone::Day {
                gone.days.insert(day);
            } else {
                gone.times.extend(self.instant(moment));
            }
        }
        gone
    }

    /// Dates that have an entry of their own, by the series.
    fn replaced(&self) -> HashMap<&'a str, Gone> {
        let mut moments: HashMap<&str, Vec<&Moment>> = HashMap::new();
        for event in self.calendar.events.iter().filter(|event| !event.uid.is_empty()) {
            if let Some(moment) = &event.replaces {
                moments.entry(&event.uid).or_default().push(moment);
            }
        }
        moments
            .into_iter()
            .map(|(uid, moments)| (uid, self.gone(moments.into_iter())))
            .collect()
    }

    /// The entries that count. Of several versions of one it is the last. Some programs give the same id to
    /// everything, so different times with the same version are different entries.
    fn current(&self) -> Vec<usize> {
        let events = &self.calendar.events;
        let places: Vec<_> = events
            .iter()
            .map(|event| event.replaces.as_ref().and_then(|moment| self.instant(moment)))
            .collect();
        let mut versions: HashMap<(&str, Option<Timestamp>), i64> = HashMap::new();
        for (event, place) in events.iter().zip(&places) {
            let version = versions.entry((&event.uid, *place)).or_insert(event.sequence);
            *version = event.sequence.max(*version);
        }
        let mut seen = HashSet::new();
        let mut current: Vec<usize> = (0..events.len())
            .rev()
            .filter(|index| {
                let event = &events[*index];
                let key = (event.uid.as_str(), places[*index]);
                event.uid.is_empty() || (versions.get(&key) == Some(&event.sequence) && seen.insert((key, self.instant(&event.start))))
            })
            .collect();
        current.reverse();
        current
    }

    /// Adds the dates of an entry. False when it took too many steps.
    fn add(&mut self, index: usize, moved: &Gone, steps: &mut u32) -> bool {
        let calendar = self.calendar;
        let event = &calendar.events[index];
        let (start, zone) = (event.start, self.zone(event.start.zone));
        let length = self.length(event);
        let except = self.gone(event.except.iter());
        let is_gone = |day: Date, at: Timestamp, all_day: bool| except.has(day, at, all_day) || moved.has(day, at, all_day);
        let first = self.found.len();
        let mut is_finished = true;
        match &event.rule {
            Some(rule) if event.replaces.is_none() => {
                // An entry that began before the window can reach into it. Two days more for the zones.
                let margin = Span::new().days(length.days() + 2);
                let (begin, end) = (self.from.saturating_sub(margin), self.to.saturating_add(Span::new().days(2)));
                let until = Until::new(rule, start, self.local);
                is_finished = rule.walk(start.at.date(), begin, end, steps, &mut |day| {
                    let at = day.to_datetime(start.at.time());
                    if until.is_before(at, zone) {
                        return false;
                    }
                    self.push(index, at, zone, length, &is_gone);
                    self.found.len() < MAX_FOUND
                });
            }
            _ => self.push(index, start.at, zone, length, &is_gone),
        }
        for moment in &event.also {
            match moment.zone {
                Zone::Day => self.push(index, moment.at.date().to_datetime(start.at.time()), zone, length, &is_gone),
                other => self.push(index, moment.at, self.zone(other), length, &is_gone),
            }
        }
        if !event.also.is_empty() {
            let mut own = self.found.split_off(first);
            own.sort_by_key(|date| date.start_at);
            own.dedup_by_key(|date| date.start_at);
            self.found.append(&mut own);
        }
        is_finished
    }

    fn length(&self, event: &Event) -> Length {
        if event.start.zone == Zone::Day {
            let days = match (&event.end, event.duration) {
                (Some(end), _) => (end.at.date() - event.start.at.date()).get_days(),
                (None, Some(duration)) => (duration.as_hours() / 24) as i32,
                (None, None) => 1,
            };
            return Length::Days(days.max(1));
        }
        let end = event.end.as_ref().and_then(|end| self.instant(end));
        Length::Time(match (end, self.instant(&event.start), event.duration) {
            (Some(end), Some(start), _) => start.duration_until(end).max(SignedDuration::ZERO),
            (_, _, duration) => duration.unwrap_or(SignedDuration::ZERO),
        })
    }

    /// Adds the date at `at` if it touches the window.
    fn push(&mut self, event: usize, at: DateTime, zone: &TimeZone, length: Length, is_gone: &dyn Fn(Date, Timestamp, bool) -> bool) {
        let margin = Span::new().days(length.days() + 2);
        let is_near = at.date() < self.to.saturating_add(Span::new().days(2)) && at.date().saturating_add(margin) > self.from;
        if !is_near || self.found.len() >= MAX_FOUND {
            return;
        }
        let date = match length {
            Length::Days(days) => {
                let (start, end) = (at.date(), at.date().saturating_add(Span::new().days(days)));
                let Some((start_at, end_at)) = instant(start.into(), self.local).zip(instant(end.into(), self.local)) else {
                    return;
                };
                Occurrence {
                    event,
                    start: start.into(),
                    end: end.into(),
                    start_at,
                    end_at,
                    all_day: true,
                }
            }
            Length::Time(length) => {
                let Some(start_at) = instant(at, zone) else { return };
                let end_at = start_at.saturating_add(length).unwrap_or(start_at);
                let wall = |stamp: Timestamp| self.local.to_datetime(stamp);
                Occurrence {
                    event,
                    start: wall(start_at),
                    end: wall(end_at),
                    start_at,
                    end_at,
                    all_day: false,
                }
            }
        };
        let (from, to) = (DateTime::from(self.from), DateTime::from(self.to));
        // One without a length counts at midnight as well.
        let is_inside = date.start < to && (date.end > from || date.start >= from);
        if is_inside && !is_gone(at.date(), date.start_at, date.all_day) {
            self.found.push(date);
        }
    }
}

/// How long each date of an entry lasts.
#[derive(Clone, Copy)]
enum Length {
    Days(i32),
    Time(SignedDuration),
}

impl Length {
    /// Whole days that are surely enough.
    fn days(self) -> i32 {
        match self {
            Self::Days(days) => days,
            Self::Time(time) => (time.as_hours() / 24) as i32 + 1,
        }
    }
}

/// The last start a rule allows.
enum Until {
    Never,
    Wall(DateTime),
    Instant(Timestamp),
}

impl Until {
    fn new(rule: &Rule, start: Moment, local: &TimeZone) -> Self {
        let Some((at, is_utc)) = rule.until else {
            return Self::Never;
        };
        let instant = instant(at, &TimeZone::UTC).filter(|_| is_utc);
        match instant {
            Some(instant) if start.zone != Zone::Day => Self::Instant(instant),
            // Whole days have no zone. Midnight in UTC only says the day, other times are midnight here.
            Some(instant) if at.time() != Time::midnight() => Self::Wall(local.to_datetime(instant)),
            _ => Self::Wall(at),
        }
    }

    fn is_before(&self, at: DateTime, zone: &TimeZone) -> bool {
        match self {
            Self::Never => false,
            Self::Wall(until) => at > *until,
            Self::Instant(until) => instant(at, zone).is_none_or(|at| at > *until),
        }
    }
}

/// A time that the clocks skip moves forward, and of one that comes twice it is the first.
fn instant(at: DateTime, zone: &TimeZone) -> Option<Timestamp> {
    let zoned = zone.to_ambiguous_zoned_datetime(at).compatible().ok()?;
    Some(zoned.timestamp())
}

#[cfg(test)]
mod tests {
    use super::super::ics::read;
    use super::*;
    use jiff::civil::date;

    fn berlin() -> TimeZone {
        TimeZone::get("Europe/Berlin").unwrap()
    }

    fn calendar(entries: &str) -> Calendar {
        let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\n{entries}\nEND:VCALENDAR\n");
        read(text.replace('\n', "\r\n").as_bytes()).unwrap()
    }

    fn event(uid: &str, lines: &str) -> String {
        format!("BEGIN:VEVENT\nUID:{uid}\n{lines}\nEND:VEVENT\n")
    }

    /// The dates from 23 March to 5 April 2026 in Berlin, where the clocks change on 29 March.
    fn dates(entries: &str) -> Vec<String> {
        let calendar = calendar(entries);
        let (mut found, unfinished) = calendar.between(date(2026, 3, 23), date(2026, 4, 6), &berlin());
        assert_eq!(unfinished, 0);
        found.sort_by_key(|date| date.start_at);
        let text = |at: DateTime| at.strftime("%d.%m. %H:%M").to_string();
        found
            .iter()
            .map(|date| {
                if date.all_day {
                    format!("{} whole", text(date.start))
                } else {
                    text(date.start)
                }
            })
            .collect()
    }

    fn one(lines: &str) -> Vec<String> {
        dates(&event("a", lines))
    }

    #[test]
    fn zones_meet_in_local_time() {
        for (start, expected) in [
            ("DTSTART:20260325T080000Z", "25.03. 09:00"),
            ("DTSTART:20260330T080000Z", "30.03. 10:00"),
            ("DTSTART:20260325T080000", "25.03. 08:00"),
            ("DTSTART;TZID=Europe/Berlin:20260325T080000", "25.03. 08:00"),
            ("DTSTART;TZID=\"Europe/Berlin\":20260325T080000", "25.03. 08:00"),
            ("DTSTART;TZID=W. Europe Standard Time:20260325T080000", "25.03. 08:00"),
            // In America the clocks have changed three weeks before.
            ("DTSTART;TZID=America/New_York:20260325T090000", "25.03. 14:00"),
            ("DTSTART;TZID=Eastern Standard Time:20260330T090000", "30.03. 15:00"),
            ("DTSTART;TZID=/vendor.example/America/New_York:20260325T090000", "25.03. 14:00"),
            ("DTSTART;TZID=Asia/Tokyo:20260401T050000", "31.03. 22:00"),
        ] {
            assert_eq!(one(start), [expected], "{start}");
        }
    }

    #[test]
    fn clocks_that_change() {
        // 02:30 does not exist on 29 March and comes twice on 25 October.
        assert_eq!(
            one("DTSTART;TZID=Europe/Berlin:20260328T023000\nRRULE:FREQ=DAILY;COUNT=3"),
            ["28.03. 02:30", "29.03. 03:30", "30.03. 02:30"]
        );
        let twice = calendar(&event("a", "DTSTART;TZID=Europe/Berlin:20261025T023000\nDURATION:PT1H"));
        let (found, _) = twice.between(date(2026, 10, 25), date(2026, 10, 26), &berlin());
        assert_eq!(found[0].start_at.to_string(), "2026-10-25T00:30:00Z");
        assert_eq!(found[0].end_at.to_string(), "2026-10-25T01:30:00Z");
        // A series in New York moves by an hour for a while.
        assert_eq!(
            one("DTSTART;TZID=America/New_York:20260302T090000\nRRULE:FREQ=WEEKLY"),
            ["23.03. 14:00", "30.03. 15:00"]
        );
    }

    #[test]
    fn a_zone_of_its_own() {
        let zone = "BEGIN:VTIMEZONE
TZID:Customized Time Zone
BEGIN:STANDARD
DTSTART:16010101T030000
TZOFFSETFROM:+0200
TZOFFSETTO:+0100
RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=10
END:STANDARD
BEGIN:DAYLIGHT
DTSTART:16010101T020000
TZOFFSETFROM:+0100
TZOFFSETTO:+0200
RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=3
END:DAYLIGHT
END:VTIMEZONE
";
        let entry = event("a", "DTSTART;TZID=Customized Time Zone:20260325T110000\nRRULE:FREQ=WEEKLY");
        let in_new_york = |text: &str| {
            let (found, _) = calendar(text).between(date(2026, 3, 23), date(2026, 4, 6), &TimeZone::get("America/New_York").unwrap());
            found.iter().map(|date| date.start.hour()).collect::<Vec<_>>()
        };
        // New York is five hours behind before the change in Europe and six after it.
        assert_eq!(in_new_york(&format!("{zone}{entry}")), [6, 5]);
        // The description may come after the entries.
        assert_eq!(in_new_york(&format!("{entry}{zone}")), [6, 5]);
        // Nobody knows the zone without it, so the time is taken as it stands.
        assert_eq!(in_new_york(&entry), [11, 11]);
    }

    #[test]
    fn whole_days() {
        assert_eq!(
            one("DTSTART;VALUE=DATE:20260327\nDTEND;VALUE=DATE:20260329"),
            ["27.03. 00:00 whole"]
        );
        assert_eq!(one("DTSTART;VALUE=DATE:20260331"), ["31.03. 00:00 whole"]);
        // It reaches into the window, or ends right before it.
        assert_eq!(
            one("DTSTART;VALUE=DATE:20260310\nDTEND;VALUE=DATE:20260324"),
            ["10.03. 00:00 whole"]
        );
        assert!(one("DTSTART;VALUE=DATE:20260310\nDTEND;VALUE=DATE:20260323").is_empty());
        assert!(one("DTSTART;VALUE=DATE:20260406").is_empty());
        // Programs that take the last day for the end, and one that adds a time.
        for end in [
            "DTEND;VALUE=DATE:20260327",
            "DTEND;VALUE=DATE:20260326",
            "DTEND;VALUE=DATE:20260328T000000",
            "DURATION:P1D",
        ] {
            let calendar = calendar(&event("a", &format!("DTSTART;VALUE=DATE:20260327\n{end}")));
            let (found, _) = calendar.between(date(2026, 3, 1), date(2026, 4, 1), &berlin());
            assert_eq!(found[0].end, date(2026, 3, 28).at(0, 0, 0, 0), "{end}");
        }
        assert_eq!(one("DTSTART;VALUE=DATE:19800401\nRRULE:FREQ=YEARLY"), ["01.04. 00:00 whole"]);
        assert!(one("DTSTART;VALUE=DATE:20240229\nRRULE:FREQ=YEARLY").is_empty());
    }

    #[test]
    fn the_window_has_a_first_and_a_last_moment() {
        assert!(one("DTSTART:20260322T210000\nDTEND:20260323T000000").is_empty());
        assert_eq!(one("DTSTART:20260322T210000\nDTEND:20260323T000100"), ["22.03. 21:00"]);
        assert_eq!(one("DTSTART:20260323T000000"), ["23.03. 00:00"]);
        assert!(one("DTSTART:20260406T000000").is_empty());
        // The end before the start means no length.
        assert_eq!(one("DTSTART:20260405T230000\nDTEND:20200101T000000"), ["05.04. 23:00"]);
        // Two weeks that began long ago.
        assert_eq!(one("DTSTART:20260101T000000\nDURATION:P100D\nRRULE:FREQ=YEARLY"), ["01.01. 00:00"]);
    }

    #[test]
    fn a_series_ends_by_count_or_date() {
        assert_eq!(
            one("DTSTART;TZID=Europe/Berlin:20260320T180000\nRRULE:FREQ=DAILY;COUNT=5"),
            ["23.03. 18:00", "24.03. 18:00"]
        );
        for until in ["20260324", "20260324T190000Z", "20260324T200000"] {
            assert_eq!(
                one(&format!(
                    "DTSTART;TZID=Europe/Berlin:20260320T200000\nRRULE:FREQ=DAILY;UNTIL={until}"
                )),
                ["23.03. 20:00", "24.03. 20:00"],
                "{until}"
            );
        }
        // Midnight in UTC says the day, and the evening before is midnight in Berlin.
        for until in ["20260324", "20260324T000000Z", "20260323T230000Z"] {
            assert_eq!(
                one(&format!("DTSTART;VALUE=DATE:20260320\nRRULE:FREQ=DAILY;UNTIL={until}")),
                ["23.03. 00:00 whole", "24.03. 00:00 whole"],
                "{until}"
            );
        }
        // Cut off before it begins.
        assert!(one("DTSTART:20260324T080000\nRRULE:FREQ=DAILY;UNTIL=20260301").is_empty());
    }

    #[test]
    fn further_dates_and_exceptions() {
        assert_eq!(
            one("DTSTART;TZID=Europe/Berlin:20260101T060000\nRDATE;TZID=Europe/Berlin:20260324T060000,20260402T060000"),
            ["24.03. 06:00", "02.04. 06:00"]
        );
        assert_eq!(
            one("DTSTART:20260324T060000\nRDATE;VALUE=PERIOD:20260325T070000Z/PT1H"),
            ["24.03. 06:00", "25.03. 08:00"]
        );
        // The same date twice is one date.
        assert_eq!(
            one("DTSTART:20260404T060000\nRRULE:FREQ=DAILY\nRDATE:20260405T060000"),
            ["04.04. 06:00", "05.04. 06:00"]
        );
        let series = "DTSTART;TZID=Europe/Berlin:20260401T083000\nRRULE:FREQ=DAILY\n";
        for except in [
            "EXDATE;TZID=Europe/Berlin:20260402T083000,20260404T083000",
            "EXDATE;TZID=Europe/Berlin:20260402T083000\nEXDATE;TZID=Europe/Berlin:20260404T083000",
            "EXDATE:20260402T063000Z,20260404T063000Z",
            "EXDATE;TZID=W. Europe Standard Time:20260402T083000,20260404T083000",
            "EXDATE;VALUE=DATE:20260402,20260404",
        ] {
            assert_eq!(
                one(&format!("{series}{except}")),
                ["01.04. 08:30", "03.04. 08:30", "05.04. 08:30"],
                "{except}"
            );
        }
        // For whole days only the day counts, however it is written.
        for except in [
            "EXDATE;VALUE=DATE:20260404",
            "EXDATE:20260404T000000Z",
            "EXDATE;TZID=America/New_York:20260404T000000",
        ] {
            let found = one(&format!("DTSTART;VALUE=DATE:20260403\nRRULE:FREQ=DAILY\n{except}"));
            assert_eq!(found, ["03.04. 00:00 whole", "05.04. 00:00 whole"], "{except}");
        }
    }

    #[test]
    fn single_dates_of_a_series_move_or_are_cancelled() {
        let series = event("a", "DTSTART;TZID=Europe/Berlin:20260112T083000\nRRULE:FREQ=WEEKLY;BYDAY=MO,TU");
        let change = |lines: &str| event("a", lines);
        assert_eq!(dates(&series), ["23.03. 08:30", "24.03. 08:30", "30.03. 08:30", "31.03. 08:30"]);
        let moved = change("RECURRENCE-ID;TZID=Europe/Berlin:20260324T083000\nDTSTART;TZID=Europe/Berlin:20260324T160000");
        assert_eq!(
            dates(&format!("{series}{moved}")),
            ["23.03. 08:30", "24.03. 16:00", "30.03. 08:30", "31.03. 08:30"]
        );
        // The order in the file says nothing.
        assert_eq!(dates(&format!("{moved}{series}")).len(), 4);
        let out = change("RECURRENCE-ID:20260324T073000Z\nDTSTART:20270101T083000");
        assert_eq!(dates(&format!("{series}{out}")), ["23.03. 08:30", "30.03. 08:30", "31.03. 08:30"]);
        let into = change("RECURRENCE-ID;TZID=Europe/Berlin:20270601T083000\nDTSTART:20260325T190000");
        assert_eq!(dates(&format!("{series}{into}")).len(), 5);
        let cancelled =
            change("RECURRENCE-ID;TZID=Europe/Berlin:20260330T083000\nDTSTART;TZID=Europe/Berlin:20260330T083000\nSTATUS:CANCELLED");
        assert_eq!(
            dates(&format!("{series}{cancelled}")),
            ["23.03. 08:30", "24.03. 08:30", "31.03. 08:30"]
        );
        // Exchange writes only the day at times.
        let by_day = change("RECURRENCE-ID;VALUE=DATE:20260330\nDTSTART:20260330T120000");
        assert_eq!(
            dates(&format!("{series}{by_day}")),
            ["23.03. 08:30", "24.03. 08:30", "30.03. 12:00", "31.03. 08:30"]
        );
        // Someone else's exception says nothing about this series.
        let other = event(
            "b",
            "RECURRENCE-ID;TZID=Europe/Berlin:20260324T083000\nDTSTART;TZID=Europe/Berlin:20260324T160000",
        );
        assert_eq!(dates(&format!("{series}{other}")).len(), 5);
        // An invitation to one date alone comes without the series.
        assert_eq!(dates(&moved), ["24.03. 16:00"]);
    }

    #[test]
    fn whole_days_of_a_series_move_too() {
        let series = event("a", "DTSTART;VALUE=DATE:20260401\nRRULE:FREQ=DAILY;COUNT=3");
        for date in [
            "RECURRENCE-ID;VALUE=DATE:20260402",
            "RECURRENCE-ID;TZID=America/New_York:20260402T000000",
        ] {
            let moved = event("a", &format!("{date}\nDTSTART;VALUE=DATE:20260405"));
            assert_eq!(
                dates(&format!("{series}{moved}")),
                ["01.04. 00:00 whole", "03.04. 00:00 whole", "05.04. 00:00 whole"],
                "{date}"
            );
        }
    }

    #[test]
    fn the_last_version_counts() {
        let version = |sequence: u32, hour: u32| event("a", &format!("DTSTART:20260324T{hour:02}0000\nSEQUENCE:{sequence}"));
        assert_eq!(dates(&format!("{}{}", version(2, 9), version(1, 10))), ["24.03. 09:00"]);
        assert_eq!(dates(&format!("{}{}", version(1, 9), version(2, 10))), ["24.03. 10:00"]);
        // A double entry is one, but different times under one id are different entries.
        assert_eq!(dates(&format!("{}{}", version(0, 9), version(0, 9))), ["24.03. 09:00"]);
        assert_eq!(dates(&format!("{}{}", version(0, 9), version(0, 10))).len(), 2);
        let cancelled = event("a", "DTSTART:20260324T090000\nSTATUS:CANCELLED\nSEQUENCE:3");
        assert!(dates(&format!("{}{cancelled}", version(2, 9))).is_empty());
        // Without an id everything is an entry of its own.
        let nameless = "BEGIN:VEVENT\nDTSTART:20260324T090000\nEND:VEVENT\n";
        assert_eq!(dates(&format!("{nameless}{nameless}")).len(), 2);
    }

    #[test]
    fn a_rule_nobody_can_read_leaves_the_first_date() {
        assert_eq!(one("DTSTART:20260324T050000\nRRULE:FREQ=HOURLY;COUNT=5"), ["24.03. 05:00"]);
        assert_eq!(one("DTSTART:20260324T050000\nRRULE:FREQ=DAILY;BYHOUR=5,6"), ["24.03. 05:00"]);
    }

    #[test]
    fn a_long_meeting_has_its_length() {
        let calendar = calendar(&event(
            "a",
            "DTSTART;TZID=Europe/Berlin:20260328T220000\nDTEND;TZID=America/New_York:20260328T200000\nRRULE:FREQ=DAILY",
        ));
        let (found, _) = calendar.between(date(2026, 3, 29), date(2026, 3, 30), &berlin());
        // From 21:00 to midnight in UTC, and so three hours each day.
        let hours: Vec<_> = found
            .iter()
            .map(|date| date.start_at.duration_until(date.end_at).as_hours())
            .collect();
        assert_eq!(hours, [3, 3]);
    }

    #[test]
    fn a_hostile_calendar_ends() {
        let endless = |n: usize| {
            let rule = [
                "FREQ=DAILY;COUNT=2000000000",
                "FREQ=DAILY;BYMONTH=2;BYMONTHDAY=30;COUNT=5",
                "FREQ=YEARLY;BYDAY=MO;COUNT=1000000",
            ][n % 3];
            event(
                &n.to_string(),
                &format!("DTSTART:00010101T000000Z\nDURATION:PT99999999H\nRRULE:{rule}"),
            )
        };
        let calendar = calendar(&(0..2_000).map(endless).collect::<String>());
        let started = std::time::Instant::now();
        let (found, unfinished) = calendar.between(date(2026, 3, 23), date(2026, 4, 6), &berlin());
        assert!(unfinished > 1_000);
        assert!(found.len() <= MAX_FOUND);
        assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    }

    #[test]
    fn many_exceptions_of_one_id_do_not_add_up() {
        let masters = (0..3_000).map(|n| {
            event(
                "a",
                &format!("DTSTART:2026{:02}{:02}T{:02}0000", n / 672 + 1, n / 24 % 28 + 1, n % 24),
            )
        });
        let changes = (0..3_000).map(|n| {
            event(
                "a",
                &format!("RECURRENCE-ID:20200101T{:02}{:02}00\nDTSTART:19990101T000000", n / 60 % 24, n % 60),
            )
        });
        let calendar = calendar(&masters.chain(changes).collect::<String>());
        let started = std::time::Instant::now();
        let (found, _) = calendar.between(date(2026, 3, 1), date(2026, 3, 3), &berlin());
        assert_eq!(found.len(), 48);
        assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    }

    #[test]
    fn the_borders_of_all_times_are_no_problem() {
        for lines in [
            "DTSTART:00010101T000000Z\nRRULE:FREQ=DAILY",
            "DTSTART:99991231T235959Z\nDURATION:P2W\nRRULE:FREQ=DAILY",
            "DTSTART;VALUE=DATE:99991231\nRRULE:FREQ=YEARLY",
            "DTSTART;VALUE=DATE:00010101\nDTEND;VALUE=DATE:99991231\nRRULE:FREQ=DAILY",
        ] {
            let calendar = calendar(&event("a", lines));
            for (from, to) in [
                (date(1, 1, 1), date(1, 2, 1)),
                (date(9999, 12, 1), date(9999, 12, 31)),
                (date(2026, 3, 1), date(2026, 3, 2)),
            ] {
                calendar.between(from, to, &berlin());
                calendar.between(from, to, &TimeZone::get("Pacific/Kiritimati").unwrap());
            }
        }
    }
}
