//! When reminders are due.
//!
//! Reminders use the wall clock of the user, not UTC: "every day at 9" stays at 9 in summer, in
//! winter and in another time zone. All functions therefore get the local time handed in.

use crate::model::{Reminder, Repeat};
use time::format_description::BorrowedFormatItem;
use time::macros::format_description;
use time::{Date, Duration, PrimitiveDateTime, Weekday};

const FORMAT: &[BorrowedFormatItem<'_>] = format_description!("[year]-[month]-[day]T[hour]:[minute]");

/// Reads `YYYY-MM-DDTHH:MM`. Signs, seconds and dates like 30 February are refused.
pub fn parse_local(text: &str) -> Option<PrimitiveDateTime> {
    if text.len() != 16 || !text.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    PrimitiveDateTime::parse(text, FORMAT).ok()
}

/// Whether the text is a real date in the form `YYYY-MM-DD`.
pub fn is_date(text: &str) -> bool {
    parse_local(&format!("{text}T00:00")).is_some()
}

/// Writes `YYYY-MM-DDTHH:MM`.
pub fn format_local(at: PrimitiveDateTime) -> String {
    let (date, time) = (at.date(), at.time());
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        date.year(),
        u8::from(date.month()),
        date.day(),
        time.hour(),
        time.minute()
    )
}

/// The next time an enabled reminder is due, strictly later than `after`.
pub fn next_due(reminder: &Reminder, after: PrimitiveDateTime) -> Option<PrimitiveDateTime> {
    if !reminder.enabled {
        return None;
    }
    let start = parse_local(&reminder.at)?;
    Series::new(start, reminder.repeat).after(after)
}

/// Returns the reminders that are due, as they were when they became due, and plans the next time.
///
/// - Occurrences missed while the PC was off are reported once, not one by one.
/// - A one-shot reminder is switched off, a repeating one moves `at` into the future.
/// - Repeating reminders that are switched off move along silently, so switching one on again does
///   not report something from last week.
///
/// `now` and `now_ms` are the same moment as local time and as Unix time. Reminders may change
/// without being due, so compare the list before saving instead of looking at the result.
pub fn collect_due(reminders: &mut [Reminder], now: PrimitiveDateTime, now_ms: i64) -> Vec<Reminder> {
    reminders.iter_mut().filter_map(|reminder| advance(reminder, now, now_ms)).collect()
}

fn advance(reminder: &mut Reminder, now: PrimitiveDateTime, now_ms: i64) -> Option<Reminder> {
    let start = parse_local(&reminder.at)?;
    let mut series = Series::new(start, reminder.repeat);
    if let Some(last_fired) = local_time_of(reminder.last_fired, now, now_ms) {
        series.recall_month_day(last_fired);
    }

    if reminder.repeat != Repeat::None && reminder.last_fired.saturating_sub(now_ms) > CLOCK_JUMP_MS {
        // The clock was far ahead when this fired and has been corrected since.
        reminder.last_fired = 0;
        plan(reminder, series.rewound_to(now.date()).and_then(|series| series.after(now)));
        return None;
    }

    // A weekday reminder may start on a weekend, its first occurrence is the Monday after.
    let first = series.after(start.checked_sub(Duration::MINUTE)?)?;
    if first > now {
        reminder.at = format_local(first);
        return None;
    }
    let due = reminder.enabled.then(|| reminder.clone());
    if reminder.repeat == Repeat::None {
        reminder.enabled = false;
    } else {
        plan(reminder, series.after(now));
    }
    if due.is_some() {
        reminder.last_fired = now_ms;
    }
    due
}

/// Corrections of a few seconds are normal and must not make a reminder fire twice.
const CLOCK_JUMP_MS: i64 = 24 * 60 * 60 * 1000;

/// Stores the next occurrence. Without one, at the end of the calendar, the reminder ends.
fn plan(reminder: &mut Reminder, next: Option<PrimitiveDateTime>) {
    match next {
        Some(next) => reminder.at = format_local(next),
        None => reminder.enabled = false,
    }
}

/// Converts a Unix time to local time with the offset between `now` and `now_ms`.
fn local_time_of(unix_ms: i64, now: PrimitiveDateTime, now_ms: i64) -> Option<PrimitiveDateTime> {
    if unix_ms <= 0 {
        return None;
    }
    now.checked_sub(Duration::milliseconds(now_ms.checked_sub(unix_ms)?))
}

/// All occurrences of a reminder.
#[derive(Clone, Copy)]
struct Series {
    start: PrimitiveDateTime,
    repeat: Repeat,
    /// Day a monthly reminder is meant for. Shorter months use their last day instead.
    month_day: u8,
}

impl Series {
    fn new(start: PrimitiveDateTime, repeat: Repeat) -> Self {
        let month_day = start.day();
        Self { start, repeat, month_day }
    }

    /// The first occurrence strictly later than `after`.
    fn after(&self, after: PrimitiveDateTime) -> Option<PrimitiveDateTime> {
        let from = self.start.date().max(after.date());
        let fits = |date: Date| {
            let at = PrimitiveDateTime::new(date, self.start.time());
            (at > after && at >= self.start).then_some(at)
        };
        match self.repeat {
            Repeat::None => fits(self.start.date()),
            Repeat::Daily => fits(from).or_else(|| fits(from.next_day()?)),
            Repeat::Weekdays => {
                let mut date = from;
                while is_weekend(date) || fits(date).is_none() {
                    date = date.next_day()?;
                }
                fits(date)
            }
            Repeat::Weekly => {
                let weeks = (from - self.start.date()).whole_days() / 7;
                let date = self.start.date().checked_add(Duration::weeks(weeks))?;
                fits(date).or_else(|| fits(date.checked_add(Duration::WEEK)?))
            }
            Repeat::Monthly => {
                let mut date = self.in_month_of(from)?;
                while fits(date).is_none() {
                    date = self.in_month_of(first_of_next_month(date)?)?;
                }
                fits(date)
            }
        }
    }

    fn in_month_of(&self, date: Date) -> Option<Date> {
        date.replace_day(self.month_day.min(date.month().length(date.year()))).ok()
    }

    /// A reminder for the 31st waits on the 28th in February, where `at` alone no longer tells the
    /// two apart. The month before does: when the reminder fired there on time on a later day of
    /// the month, that day is the one the user picked.
    fn recall_month_day(&mut self, last_fired: PrimitiveDateTime) {
        // The clocks may have changed since, which moves the converted time by an hour.
        const ON_TIME: Duration = Duration::minutes(65);
        let day = self.start.day();
        if self.repeat != Repeat::Monthly || day != self.start.month().length(self.start.year()) {
            return;
        }
        let Some(last_month) = self.start.date().replace_day(1).ok().and_then(|first| first.previous_day()) else {
            return;
        };
        let fired_on = |day: &u8| {
            last_month
                .replace_day(*day)
                .is_ok_and(|date| (last_fired - PrimitiveDateTime::new(date, self.start.time())).abs() <= ON_TIME)
        };
        if let Some(picked) = (day + 1..=last_month.day()).find(fired_on) {
            self.month_day = picked;
        }
    }

    /// The same pattern, started no later than `day`.
    fn rewound_to(mut self, day: Date) -> Option<Self> {
        let date = match self.repeat {
            Repeat::Weekly => {
                let days_ahead = (self.start.date() - day).whole_days().max(0);
                self.start.date().checked_sub(Duration::weeks((days_ahead + 6) / 7))?
            }
            Repeat::Monthly => self.in_month_of(day)?,
            Repeat::None | Repeat::Daily | Repeat::Weekdays => day,
        };
        self.start = self.start.replace_date(date);
        Some(self)
    }
}

fn is_weekend(date: Date) -> bool {
    matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
}

fn first_of_next_month(date: Date) -> Option<Date> {
    date.replace_day(date.month().length(date.year())).ok()?.next_day()
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    /// Unix time of a local time at UTC+1.
    fn ms(local: PrimitiveDateTime) -> i64 {
        (local.assume_utc().unix_timestamp() - 3600) * 1000
    }

    fn at(text: &str) -> PrimitiveDateTime {
        parse_local(text).unwrap()
    }

    fn reminder(at: &str, repeat: Repeat) -> Reminder {
        Reminder {
            id: "r".into(),
            text: "Wasser trinken".into(),
            at: at.into(),
            repeat,
            enabled: true,
            last_fired: 0,
        }
    }

    /// Runs the reminder up to `now` and tells whether it fired.
    fn tick(reminder: &mut Reminder, now: &str) -> bool {
        let now = at(now);
        !collect_due(std::slice::from_mut(reminder), now, ms(now)).is_empty()
    }

    fn occurrences(start: &str, repeat: Repeat, after: &str, count: usize) -> Vec<String> {
        let reminder = reminder(start, repeat);
        std::iter::successors(next_due(&reminder, at(after)), |last| next_due(&reminder, *last))
            .take(count)
            .map(format_local)
            .collect()
    }

    #[test]
    fn reads_and_writes_local_times() {
        for text in ["2026-02-28T09:05", "2028-02-29T00:00", "9999-12-31T23:59", "0000-01-01T00:00"] {
            assert_eq!(format_local(at(text)), text);
        }
        for text in [
            "",
            "2026-02-30T09:00",
            "2026-02-29T09:00",
            "2026-13-01T09:00",
            "2026-01-01T24:00",
            "2026-01-01 09:00",
            "2026-01-01T09:00:00",
            "2026-1-1T9:00",
            "-026-01-01T09:00",
            "+026-01-01T09:00",
            "-2026-01-01T9:00",
            "2026-01-01T09:0é",
            "٢٠٢٦-٠١",
        ] {
            assert_eq!(parse_local(text), None, "{text}");
        }
        assert!(is_date("2026-12-31"));
        assert!(!is_date("2026-12-32") && !is_date("") && !is_date("2026-12-31T"));
    }

    #[test]
    fn once() {
        assert_eq!(
            occurrences("2026-03-01T09:00", Repeat::None, "2026-02-01T00:00", 5),
            ["2026-03-01T09:00"]
        );
        assert_eq!(
            next_due(&reminder("2026-03-01T09:00", Repeat::None), at("2026-03-01T09:00")),
            None,
            "strictly later"
        );
    }

    #[test]
    fn daily_over_the_end_of_the_year() {
        assert_eq!(
            occurrences("2026-12-30T23:59", Repeat::Daily, "2026-12-30T23:59", 2),
            ["2026-12-31T23:59", "2027-01-01T23:59"]
        );
        assert_eq!(
            occurrences("2026-12-30T00:00", Repeat::Daily, "2026-12-30T23:59", 1),
            ["2026-12-31T00:00"]
        );
    }

    #[test]
    fn weekdays_skip_the_weekend() {
        assert_eq!(
            occurrences("2026-01-01T08:00", Repeat::Weekdays, "2026-01-01T07:00", 4),
            ["2026-01-01T08:00", "2026-01-02T08:00", "2026-01-05T08:00", "2026-01-06T08:00"]
        );
        assert_eq!(
            occurrences("2026-01-03T08:00", Repeat::Weekdays, "2026-01-01T00:00", 1),
            ["2026-01-05T08:00"]
        );
    }

    #[test]
    fn weekly_keeps_the_weekday() {
        assert_eq!(
            occurrences("2026-01-01T08:00", Repeat::Weekly, "2026-02-26T08:00", 2),
            ["2026-03-05T08:00", "2026-03-12T08:00"]
        );
        assert_eq!(
            occurrences("2026-01-01T08:00", Repeat::Weekly, "2025-06-01T00:00", 1),
            ["2026-01-01T08:00"]
        );
    }

    #[test]
    fn monthly_uses_the_last_day_of_short_months() {
        assert_eq!(
            occurrences("2027-12-31T09:00", Repeat::Monthly, "2027-12-31T09:00", 4),
            ["2028-01-31T09:00", "2028-02-29T09:00", "2028-03-31T09:00", "2028-04-30T09:00"]
        );
    }

    #[test]
    fn nothing_after_the_end_of_the_calendar() {
        for repeat in [Repeat::Daily, Repeat::Weekdays, Repeat::Weekly, Repeat::Monthly] {
            assert_eq!(
                next_due(&reminder("9999-12-31T09:00", repeat), at("9999-12-31T09:00")),
                None,
                "{repeat:?}"
            );
        }
        let mut last = reminder("9999-12-31T09:00", Repeat::Daily);
        assert!(tick(&mut last, "9999-12-31T10:00"));
        assert!(!last.enabled);
    }

    #[test]
    fn disabled_or_unreadable_reminders_are_never_due() {
        let mut off = reminder("2026-01-01T09:00", Repeat::None);
        off.enabled = false;
        let unreadable = reminder("tomorrow", Repeat::Daily);
        let now = datetime!(2026-02-01 09:00);
        let mut list = [off, unreadable];
        let before = list.clone();
        assert!(list.iter().all(|r| next_due(r, now).is_none()));
        assert!(collect_due(&mut list, now, ms(now)).is_empty());
        assert_eq!(list, before);
    }

    #[test]
    fn a_one_shot_reminder_fires_once() {
        let mut r = reminder("2026-01-01T09:00", Repeat::None);
        assert!(!tick(&mut r, "2026-01-01T08:59"));
        let now = datetime!(2026-01-01 09:00:20);
        let due = collect_due(std::slice::from_mut(&mut r), now, ms(now));
        assert_eq!(
            due,
            [reminder("2026-01-01T09:00", Repeat::None)],
            "returned as it was when it became due"
        );
        assert!(!r.enabled);
        assert_eq!(r.last_fired, ms(now));
        assert!(!tick(&mut r, "2026-01-01T09:01"));
    }

    #[test]
    fn missed_occurrences_fire_once() {
        for (repeat, next) in [
            (Repeat::Daily, "2026-06-18T09:00"),
            (Repeat::Weekdays, "2026-06-18T09:00"),
            (Repeat::Weekly, "2026-06-18T09:00"),
            (Repeat::Monthly, "2026-07-01T09:00"),
        ] {
            let mut r = reminder("2026-01-01T09:00", repeat);
            assert!(tick(&mut r, "2026-06-17T20:00"), "{repeat:?}");
            assert_eq!(r.at, next, "{repeat:?}");
            assert!(r.enabled);
            assert!(!tick(&mut r, "2026-06-17T20:01"), "{repeat:?}");
        }
    }

    #[test]
    fn several_due_reminders_come_together() {
        let now = datetime!(2026-01-01 09:00);
        let mut list = [
            reminder("2026-01-01T09:00", Repeat::Daily),
            reminder("2026-01-01T09:01", Repeat::Daily),
            reminder("2025-01-01T09:00", Repeat::None),
        ];
        assert_eq!(collect_due(&mut list, now, ms(now)).len(), 2);
    }

    #[test]
    fn weekday_reminder_created_on_a_weekend_waits_for_monday() {
        let mut r = reminder("2026-01-03T09:00", Repeat::Weekdays);
        assert!(!tick(&mut r, "2026-01-03T09:00"));
        assert_eq!(r.at, "2026-01-05T09:00");
        assert!(tick(&mut r, "2026-01-05T09:00"));
        assert_eq!(r.at, "2026-01-06T09:00");
    }

    /// Follows a monthly reminder that always fires on time and lists where it waits next.
    fn follow(start: &str, months: usize) -> Vec<String> {
        let mut r = reminder(start, Repeat::Monthly);
        (0..months)
            .map(|_| {
                let due = r.at.clone();
                assert!(tick(&mut r, &due));
                r.at[5..10].to_owned()
            })
            .collect()
    }

    #[test]
    fn monthly_remembers_the_31st() {
        assert_eq!(
            follow("2026-01-31T09:00", 6),
            ["02-28", "03-31", "04-30", "05-31", "06-30", "07-31"]
        );
        assert_eq!(follow("2028-01-30T09:00", 3), ["02-29", "03-30", "04-30"]);
        assert_eq!(follow("2026-01-31T00:00", 3), ["02-28", "03-31", "04-30"]);
        assert_eq!(follow("2026-12-31T23:59", 3), ["01-31", "02-28", "03-31"]);
    }

    #[test]
    fn monthly_keeps_a_day_that_only_looks_like_the_last() {
        assert_eq!(follow("2026-01-28T09:00", 3), ["02-28", "03-28", "04-28"]);
        assert_eq!(follow("2026-04-30T09:00", 3), ["05-30", "06-30", "07-30"]);
        assert_eq!(follow("2026-02-28T09:00", 2), ["03-28", "04-28"]);
    }

    #[test]
    fn the_31st_survives_a_clock_change_between_two_months() {
        let mut r = reminder("2026-11-30T09:00", Repeat::Monthly);
        // Fired on 31 October at 09:00 summer time, which is 08:00 in winter time.
        r.last_fired = ms(at("2026-10-31T08:00"));
        assert!(tick(&mut r, "2026-11-30T09:00"));
        assert_eq!(r.at, "2026-12-31T09:00");
    }

    #[test]
    fn a_late_firing_does_not_move_the_day() {
        let mut r = reminder("2026-03-30T09:00", Repeat::Monthly);
        assert!(tick(&mut r, "2026-03-31T17:00"));
        assert_eq!(r.at, "2026-04-30T09:00");
        assert!(tick(&mut r, "2026-04-30T09:00"));
        assert_eq!(r.at, "2026-05-30T09:00");
    }

    #[test]
    fn a_skipped_hour_fires_right_after_it() {
        let mut r = reminder("2026-03-28T02:30", Repeat::Daily);
        assert!(tick(&mut r, "2026-03-28T02:30"));
        assert!(!tick(&mut r, "2026-03-29T01:59"));
        assert!(tick(&mut r, "2026-03-29T03:00"), "02:30 does not exist on this day");
        assert_eq!(r.at, "2026-03-30T02:30");
    }

    #[test]
    fn a_repeated_hour_fires_only_once() {
        let mut r = reminder("2026-10-25T02:30", Repeat::Daily);
        assert!(tick(&mut r, "2026-10-25T02:30"));
        assert!(!tick(&mut r, "2026-10-25T02:00"), "the clock was set back by an hour");
        assert!(!tick(&mut r, "2026-10-25T02:30"));
        assert_eq!(r.at, "2026-10-26T02:30");
    }

    #[test]
    fn a_small_clock_correction_does_not_repeat_a_reminder() {
        let mut r = reminder("2026-01-01T09:00", Repeat::Daily);
        assert!(tick(&mut r, "2026-01-01T09:00"));
        assert!(!tick(&mut r, "2026-01-01T08:58"));
        assert!(!tick(&mut r, "2026-01-01T09:00"));
    }

    #[test]
    fn a_clock_that_was_years_ahead_does_not_silence_repeating_reminders() {
        for (repeat, start, next) in [
            (Repeat::Daily, "2026-01-01T09:00", "2026-06-17T09:00"),
            (Repeat::Weekdays, "2026-01-01T09:00", "2026-06-17T09:00"),
            (Repeat::Weekly, "2026-01-01T09:00", "2026-06-18T09:00"),
            (Repeat::Monthly, "2026-01-31T09:00", "2026-06-30T09:00"),
        ] {
            let mut r = reminder(start, repeat);
            assert!(tick(&mut r, "2099-03-15T12:00"));
            assert!(r.at.starts_with("2099"));
            assert!(!tick(&mut r, "2026-06-17T08:00"), "{repeat:?}");
            assert_eq!(r.at, next, "{repeat:?}");
            assert!(tick(&mut r, next), "{repeat:?} fires again");
        }
    }

    #[test]
    fn a_future_start_is_left_alone() {
        let mut r = reminder("2027-01-01T09:00", Repeat::Daily);
        let before = r.clone();
        assert!(!tick(&mut r, "2026-01-01T09:00"));
        assert_eq!(r, before);
    }

    #[test]
    fn a_disabled_repeating_reminder_moves_along_silently() {
        let mut r = reminder("2026-01-01T09:00", Repeat::Daily);
        r.enabled = false;
        assert!(!tick(&mut r, "2026-01-10T10:00"));
        r.enabled = true;
        assert!(!tick(&mut r, "2026-01-10T10:01"), "nothing old is reported after switching it on");
        assert_eq!((r.at.as_str(), r.last_fired), ("2026-01-11T09:00", 0));
    }

    #[test]
    fn hostile_timestamps_do_not_panic() {
        let now = datetime!(2026-01-01 09:00);
        for last_fired in [i64::MIN, -1, i64::MAX] {
            for start in ["0000-01-01T00:00", "9999-12-31T23:59", "2026-02-28T09:00"] {
                for repeat in [Repeat::None, Repeat::Daily, Repeat::Weekdays, Repeat::Weekly, Repeat::Monthly] {
                    let mut r = reminder(start, repeat);
                    r.last_fired = last_fired;
                    collect_due(std::slice::from_mut(&mut r), now, ms(now));
                    collect_due(std::slice::from_mut(&mut r), now, i64::MIN);
                }
            }
        }
    }
}
