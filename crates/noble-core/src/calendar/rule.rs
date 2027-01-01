//! Rules of repeated events (`RRULE`).

use jiff::civil::{Date, DateTime, Weekday};
use jiff::Span;

/// Entries of a list. The longest one that makes sense has 742, every weekday of a year from both ends.
const MAX_LIST: usize = 1_000;
const MAX_INTERVAL: u32 = 10_000;
/// Steps one series may take. A daily one needs 365 a year.
const MAX_SERIES_STEPS: u32 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub frequency: Frequency,
    pub interval: u32,
    pub count: Option<u32>,
    /// Last possible start, and whether it is given in UTC. A day without a time counts to its end.
    pub until: Option<(DateTime, bool)>,
    /// With a number in front such as `2TU`, 0 for every one.
    pub by_day: Vec<(i8, Weekday)>,
    pub by_month_day: Vec<i8>,
    pub by_month: Vec<i8>,
    pub by_year_day: Vec<i16>,
    pub by_set_pos: Vec<i16>,
    pub week_start: Weekday,
}

/// Reads the value of an `RRULE`. `None` for what is not supported: anything below a day, `BYHOUR`,
/// `BYMINUTE`, `BYSECOND`, `BYWEEKNO` and other calendars than ours. Of such an event only the first date
/// is shown.
pub fn parse(text: &str) -> Option<Rule> {
    let mut frequency = None;
    let mut rule = Rule {
        frequency: Frequency::Daily,
        interval: 1,
        count: None,
        until: None,
        by_day: Vec::new(),
        by_month_day: Vec::new(),
        by_month: Vec::new(),
        by_year_day: Vec::new(),
        by_set_pos: Vec::new(),
        week_start: Weekday::Monday,
    };
    for part in text.split(';').map(str::trim).filter(|part| !part.is_empty()) {
        let (key, value) = part.split_once('=')?;
        let value = value.trim().to_ascii_uppercase();
        match key.trim().to_ascii_uppercase().as_str() {
            "FREQ" => {
                frequency = Some(match value.as_str() {
                    "DAILY" => Frequency::Daily,
                    "WEEKLY" => Frequency::Weekly,
                    "MONTHLY" => Frequency::Monthly,
                    "YEARLY" => Frequency::Yearly,
                    _ => return None,
                });
            }
            "INTERVAL" => rule.interval = value.parse().ok().filter(|n| (1..=MAX_INTERVAL).contains(n))?,
            "COUNT" => rule.count = Some(value.parse().ok().filter(|n| *n > 0)?),
            "UNTIL" => rule.until = Some(until(&value)?),
            "WKST" => rule.week_start = weekday(&value)?,
            "BYDAY" => rule.by_day = list(&value, by_day)?,
            "BYMONTHDAY" => rule.by_month_day = list(&value, |n| number(n, 31))?,
            "BYMONTH" => rule.by_month = list(&value, |n| number(n, 12).filter(|n| *n > 0))?,
            "BYYEARDAY" => rule.by_year_day = list(&value, |n| number(n, 366))?,
            "BYSETPOS" => rule.by_set_pos = list(&value, |n| number(n, 366))?,
            "BYHOUR" | "BYMINUTE" | "BYSECOND" | "BYWEEKNO" => return None,
            "RSCALE" if value != "GREGORIAN" => return None,
            "SKIP" if value != "OMIT" => return None,
            _ => {}
        }
    }
    rule.frequency = frequency?;
    Some(rule)
}

fn until(value: &str) -> Option<(DateTime, bool)> {
    let (at, is_utc) = super::ics::date_time(value)?;
    Some(match at {
        (day, None) => (day.at(23, 59, 59, 0), false),
        (day, Some(time)) => (day.to_datetime(time), is_utc),
    })
}

fn list<T>(value: &str, read: impl Fn(&str) -> Option<T>) -> Option<Vec<T>> {
    let entries: Vec<T> = value
        .split(',')
        .take(MAX_LIST + 1)
        .map(|entry| read(entry.trim()))
        .collect::<Option<_>>()?;
    (entries.len() <= MAX_LIST).then_some(entries)
}

/// From `-max` to `max` without 0. Negative ones count from the end.
fn number<T: TryFrom<i16>>(text: &str, max: i16) -> Option<T> {
    let number: i16 = text.parse().ok().filter(|n| *n != 0 && (-max..=max).contains(n))?;
    T::try_from(number).ok()
}

fn by_day(text: &str) -> Option<(i8, Weekday)> {
    let (count, day) = text.split_at_checked(text.len().checked_sub(2)?)?;
    let count = if count.is_empty() { 0 } else { number(count, 53)? };
    Some((count, weekday(day)?))
}

fn weekday(text: &str) -> Option<Weekday> {
    Some(match text {
        "MO" => Weekday::Monday,
        "TU" => Weekday::Tuesday,
        "WE" => Weekday::Wednesday,
        "TH" => Weekday::Thursday,
        "FR" => Weekday::Friday,
        "SA" => Weekday::Saturday,
        "SU" => Weekday::Sunday,
        _ => return None,
    })
}

impl Rule {
    /// Calls `found` for each day of the series that begins on `start`, in order and before `end`. The
    /// first day always belongs to it, whatever the rule says. What lies long before `from` may be left out.
    /// Stops when `steps` reaches 0 or `found` says no. False when the steps were used up.
    pub fn walk(&self, start: Date, from: Date, end: Date, steps: &mut u32, found: &mut dyn FnMut(Date) -> bool) -> bool {
        if start >= end || !found(start) {
            return true;
        }
        let mut period = match self.frequency {
            Frequency::Daily => start,
            Frequency::Weekly => start.saturating_sub(days(i32::from(self.week_start.until(start.weekday())))),
            Frequency::Monthly => start.first_of_month(),
            Frequency::Yearly => start.first_of_year(),
        };
        // Whoever counts has to begin at the beginning.
        if self.count.is_none() {
            period = self.skip(period, from);
        }
        let mut left = self.count.map_or(u32::MAX, |count| count - 1);
        let cost = self.cost();
        let mut own = MAX_SERIES_STEPS;
        while period < end && left > 0 {
            if cost > own || cost > *steps {
                return false;
            }
            own -= cost;
            *steps -= cost;
            for day in self.days(start, period) {
                if day <= start {
                    continue;
                }
                if left == 0 || day >= end || !found(day) {
                    return true;
                }
                left -= 1;
            }
            match period.checked_add(self.periods(self.interval as i32)) {
                Ok(next) => period = next,
                Err(_) => return true,
            }
        }
        true
    }

    fn periods(&self, count: i32) -> Span {
        match self.frequency {
            Frequency::Daily => days(count),
            Frequency::Weekly => days(count.saturating_mul(7)),
            Frequency::Monthly => Span::new().months(count),
            Frequency::Yearly => Span::new().years(count),
        }
    }

    /// The last period of the series that begins well before `from`.
    fn skip(&self, first: Date, from: Date) -> Date {
        if from <= first {
            return first;
        }
        let years = i32::from(from.year()) - i32::from(first.year());
        let gone = match self.frequency {
            Frequency::Daily => (from - first).get_days(),
            Frequency::Weekly => (from - first).get_days() / 7,
            Frequency::Monthly => years * 12 + i32::from(from.month()) - i32::from(first.month()),
            Frequency::Yearly => years,
        };
        let interval = self.interval as i32;
        first.saturating_add(self.periods((gone / interval - 1).max(0) * interval))
    }

    /// Steps of one period, by the work it takes.
    fn cost(&self) -> u32 {
        let entries = self.by_day.len() + self.by_month_day.len() + self.by_year_day.len() + self.by_set_pos.len();
        let base = match self.frequency {
            Frequency::Daily | Frequency::Weekly => 1,
            Frequency::Monthly => 3,
            Frequency::Yearly => 12,
        };
        base * (1 + entries as u32 / 10)
    }

    /// Days of the period that the rule names, in order.
    fn days(&self, start: Date, period: Date) -> Vec<Date> {
        let mut days = match self.frequency {
            Frequency::Daily => vec![period],
            Frequency::Weekly => following(period, 7),
            Frequency::Monthly if !self.has_month(period) => Vec::new(),
            Frequency::Monthly => following(period, period.days_in_month().into()),
            Frequency::Yearly => self.days_of_year(start, period),
        };
        days.retain(|day| self.names(start, *day));
        if !self.by_set_pos.is_empty() {
            let count = days.len() as i16;
            let mut position = 0;
            days.retain(|_| {
                position += 1;
                self.by_set_pos.contains(&position) || self.by_set_pos.contains(&(position - count - 1))
            });
        }
        days
    }

    /// The days of a year that are worth a look. Most yearly rules name a single one.
    fn days_of_year(&self, start: Date, first: Date) -> Vec<Date> {
        if !self.has_no_days() {
            return following(first, first.days_in_year().into());
        }
        let months = (1..=12).filter(|month| match self.by_month.as_slice() {
            [] => *month == start.month(),
            months => months.contains(month),
        });
        months
            .filter_map(|month| Date::new(first.year(), month, start.day()).ok())
            .collect()
    }

    /// Without days the rule takes the one of the start.
    fn has_no_days(&self) -> bool {
        self.by_day.is_empty() && self.by_month_day.is_empty() && self.by_year_day.is_empty()
    }

    fn has_month(&self, day: Date) -> bool {
        self.by_month.is_empty() || self.by_month.contains(&day.month())
    }

    fn names(&self, start: Date, day: Date) -> bool {
        if !self.has_month(day) {
            return false;
        }
        let is_month_day = self.by_month_day.is_empty()
            || self.by_month_day.contains(&day.day())
            || self.by_month_day.contains(&(day.day() - day.days_in_month() - 1));
        let is_year_day = self.by_year_day.is_empty()
            || self.by_year_day.contains(&day.day_of_year())
            || self.by_year_day.contains(&(day.day_of_year() - day.days_in_year() - 1));
        match self.frequency {
            Frequency::Daily => is_month_day && is_year_day && self.has_weekday(day),
            Frequency::Weekly if self.by_day.is_empty() => day.weekday() == start.weekday(),
            Frequency::Weekly => self.has_weekday(day),
            Frequency::Monthly if self.by_day.is_empty() && self.by_month_day.is_empty() => day.day() == start.day(),
            Frequency::Monthly => is_month_day && self.has_nth(day, day.day().into(), day.days_in_month().into()),
            Frequency::Yearly if self.by_month.is_empty() => {
                is_month_day && is_year_day && self.has_nth(day, day.day_of_year(), day.days_in_year())
            }
            // With months the numbers count inside of each month.
            Frequency::Yearly => is_month_day && is_year_day && self.has_nth(day, day.day().into(), day.days_in_month().into()),
        }
    }

    fn has_weekday(&self, day: Date) -> bool {
        self.by_day.is_empty() || self.by_day.iter().any(|(_, weekday)| *weekday == day.weekday())
    }

    /// `at` is the number of the day in its month or year, and `length` how many there are.
    fn has_nth(&self, day: Date, at: i16, length: i16) -> bool {
        let (from_start, from_end) = ((at - 1) / 7 + 1, -((length - at) / 7 + 1));
        self.by_day.is_empty()
            || self.by_day.iter().any(|(nth, weekday)| {
                *weekday == day.weekday() && (*nth == 0 || i16::from(*nth) == from_start || i16::from(*nth) == from_end)
            })
    }
}

fn days(count: i32) -> Span {
    Span::new().days(count)
}

fn following(first: Date, count: i32) -> Vec<Date> {
    (0..count).filter_map(|n| first.checked_add(days(n)).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn walk(rule: &Rule, start: Date, from: Date, end: Date) -> Vec<Date> {
        let mut found = Vec::new();
        let is_finished = rule.walk(start, from, end, &mut 100_000, &mut |day| {
            let is_allowed = rule.until.is_none_or(|(until, _)| day.at(0, 0, 0, 0) <= until);
            found.extend(Some(day).filter(|day| is_allowed && *day >= from));
            is_allowed
        });
        assert!(is_finished);
        found
    }

    /// Random rules with the dates that python-dateutil 2.9 finds: start, window, rule, dates.
    #[test]
    fn rules_agree_with_another_program() {
        for line in include_str!("rules.txt").lines() {
            let fields: Vec<&str> = line.split('|').collect();
            let [start, from, end, rule, expected] = fields[..] else {
                panic!("{line}")
            };
            let day = |text: &str| text.parse::<Date>().unwrap();
            let found = walk(&parse(rule).unwrap(), day(start), day(from), day(end));
            let found: Vec<String> = found.iter().map(Date::to_string).collect();
            assert_eq!(found.join(","), expected, "{line}");
        }
    }

    #[test]
    fn the_first_date_counts_even_when_the_rule_says_otherwise() {
        let found = walk(
            &parse("FREQ=WEEKLY;BYDAY=MO;COUNT=3").unwrap(),
            date(2026, 3, 4),
            date(2026, 1, 1),
            date(2027, 1, 1),
        );
        assert_eq!(found, [date(2026, 3, 4), date(2026, 3, 9), date(2026, 3, 16)]);
    }

    #[test]
    fn the_end_may_be_a_day_or_a_time() {
        let until = |text: &str| parse(&format!("FREQ=DAILY;UNTIL={text}")).unwrap().until.unwrap();
        assert_eq!(until("20260324"), (date(2026, 3, 24).at(23, 59, 59, 0), false));
        assert_eq!(until("20260324T083000"), (date(2026, 3, 24).at(8, 30, 0, 0), false));
        assert_eq!(until("20260324T083000Z"), (date(2026, 3, 24).at(8, 30, 0, 0), true));
    }

    #[test]
    fn what_is_not_supported_is_no_rule() {
        for text in [
            "",
            "COUNT=3",
            "FREQ=HOURLY",
            "FREQ=SECONDLY;COUNT=5",
            "FREQ=DAILY;BYHOUR=9,15",
            "FREQ=YEARLY;BYWEEKNO=20",
            "FREQ=YEARLY;RSCALE=CHINESE",
            "FREQ=DAILY;INTERVAL=0",
            "FREQ=DAILY;INTERVAL=99999999999999",
            "FREQ=DAILY;COUNT=0",
            "FREQ=DAILY;COUNT=-1",
            "FREQ=DAILY;UNTIL=99999999T999999Z",
            "FREQ=MONTHLY;BYDAY=0MO",
            "FREQ=MONTHLY;BYDAY=ä",
            "FREQ=MONTHLY;BYMONTHDAY=32",
            "FREQ=YEARLY;BYMONTH=-1",
            "FREQ",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
        assert!(parse("freq=weekly;wkst=su;X-NEW=1;SKIP=OMIT;").is_some());
        assert_eq!(parse(&format!("FREQ=DAILY;BYMONTHDAY={}1", "1,".repeat(MAX_LIST))), None);
    }

    /// Rules that name no day or too many. Each has to end, and soon.
    #[test]
    fn a_hostile_rule_runs_out_of_steps() {
        let everything: Vec<String> = (1..=53)
            .flat_map(|n| ["MO", "TU", "WE", "TH", "FR", "SA", "SU"].map(|day| format!("{n}{day}")))
            .collect();
        let everything = format!("FREQ=YEARLY;BYDAY={};BYMONTHDAY=31;BYMONTH=2;COUNT=1000000", everything.join(","));
        for (text, ends) in [
            ("FREQ=DAILY;BYMONTH=2;BYMONTHDAY=30", true),
            ("FREQ=DAILY;BYMONTH=2;BYMONTHDAY=30;COUNT=5", false),
            ("FREQ=DAILY;COUNT=2000000000", false),
            ("FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=30;COUNT=1", true),
            ("FREQ=MONTHLY;BYSETPOS=300;COUNT=2", false),
            (everything.as_str(), false),
        ] {
            let mut steps = 1_000_000;
            let is_finished = parse(text)
                .unwrap()
                .walk(date(1, 1, 1), date(2026, 1, 1), date(2026, 3, 1), &mut steps, &mut |_| true);
            assert_eq!(is_finished, ends, "{text}");
            assert!(steps >= 1_000_000 - MAX_SERIES_STEPS);
        }
    }

    #[test]
    fn an_old_series_costs_no_more_than_a_new_one() {
        for text in ["FREQ=DAILY", "FREQ=WEEKLY;INTERVAL=3", "FREQ=MONTHLY;BYDAY=-1FR", "FREQ=YEARLY"] {
            let mut steps = 200;
            assert!(
                parse(text)
                    .unwrap()
                    .walk(date(1900, 1, 1), date(2026, 1, 1), date(2026, 3, 1), &mut steps, &mut |_| true),
                "{text}"
            );
        }
    }

    #[test]
    fn the_end_of_time_is_no_problem() {
        for text in [
            "FREQ=DAILY",
            "FREQ=WEEKLY;INTERVAL=10000",
            "FREQ=MONTHLY;INTERVAL=10000",
            "FREQ=YEARLY;INTERVAL=10000",
        ] {
            assert!(
                parse(text)
                    .unwrap()
                    .walk(date(9999, 1, 1), date(9999, 1, 1), Date::MAX, &mut 1_000, &mut |_| true),
                "{text}"
            );
        }
    }
}
