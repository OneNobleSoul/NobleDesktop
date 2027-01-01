//! Rules of repeated events (`RRULE`).

use jiff::civil::{Date, DateTime, Weekday};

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
    /// Last possible start, and whether it is given in UTC.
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
/// `BYMINUTE`, `BYSECOND` and `BYWEEKNO`. Of such an event only the first date is shown.
pub fn parse(text: &str) -> Option<Rule> {
    let _ = text;
    None
}

impl Rule {
    /// Calls `found` for each day of the series that begins on `start`, in order and up to `end`.
    /// Stops when `steps` reaches 0 or `found` says no. False when the steps were used up.
    pub fn walk(&self, start: Date, end: Date, steps: &mut u32, found: &mut dyn FnMut(Date) -> bool) -> bool {
        let _ = (start, end, steps, found);
        true
    }
}
