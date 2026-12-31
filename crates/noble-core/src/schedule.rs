//! Clock times and weekly rules for automatic looks.

use crate::model::{AutoLook, AutoLookRule};

/// Minutes after midnight for `H:MM` or `HH:MM`, `None` for everything else.
pub fn parse_hhmm(text: &str) -> Option<u16> {
    let (hours, minutes) = text.trim().split_once(':')?;
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if !(1..=2).contains(&hours.len()) || minutes.len() != 2 || !digits(hours) || !digits(minutes) {
        return None;
    }
    let (hours, minutes) = (hours.parse::<u16>().ok()?, minutes.parse::<u16>().ok()?);
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

/// Writes minutes after midnight as `HH:MM`.
pub fn format_hhmm(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// Whether `now` lies in the window. `from` belongs to it, `to` does not. The window may wrap
/// over midnight. Equal times mean the whole day.
pub fn in_window(now: u16, from: u16, to: u16) -> bool {
    if from < to {
        (from..to).contains(&now)
    } else {
        now >= from || now < to
    }
}

/// The first rule that is active on `weekday` (1 = Monday .. 7 = Sunday) at `minutes` after
/// midnight. Rules without a look or with an unreadable time never run.
pub fn active_rule(auto: &AutoLook, weekday: u8, minutes: u16) -> Option<&AutoLookRule> {
    if !auto.enabled {
        return None;
    }
    auto.rules.iter().find(|rule| is_active(rule, weekday, minutes))
}

/// Names one run of an active rule by its content and the day the run began. The app applies a look
/// once per run, so that a restart does not undo what the user changed since.
pub fn run_key(rule: &AutoLookRule, today: time::Date, minutes: u16) -> String {
    let wraps = parse_hhmm(&rule.from) >= parse_hhmm(&rule.to);
    let started_yesterday = wraps && parse_hhmm(&rule.to).is_some_and(|to| minutes < to);
    let start = if started_yesterday { today.previous_day() } else { Some(today) };
    let day = start.unwrap_or(today).to_julian_day();
    format!("{}/{}/{}/{day}", rule.id, rule.look_id, rule.from)
}

/// A window that wraps belongs to the day it starts on: `22:00`–`06:00` on Friday covers Saturday
/// morning, but not Friday morning.
fn is_active(rule: &AutoLookRule, weekday: u8, minutes: u16) -> bool {
    let (Some(from), Some(to)) = (parse_hhmm(&rule.from), parse_hhmm(&rule.to)) else {
        return false;
    };
    let started_yesterday = from >= to && minutes < to;
    let start_day = match (started_yesterday, weekday) {
        (false, day) => day,
        (true, 1) => 7,
        (true, day) => day.saturating_sub(1),
    };
    !rule.look_id.is_empty() && in_window(minutes, from, to) && (rule.days.is_empty() || rule.days.contains(&start_day))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(look: &str, from: &str, to: &str, days: &[u8]) -> AutoLookRule {
        AutoLookRule {
            id: look.into(),
            look_id: look.into(),
            from: from.into(),
            to: to.into(),
            days: days.to_vec(),
        }
    }

    fn auto(rules: Vec<AutoLookRule>) -> AutoLook {
        AutoLook { enabled: true, rules }
    }

    fn active(auto: &AutoLook, weekday: u8, time: &str) -> Option<String> {
        active_rule(auto, weekday, parse_hhmm(time).unwrap()).map(|r| r.look_id.clone())
    }

    #[test]
    fn reads_clock_times() {
        for (text, minutes) in [("00:00", 0), ("7:05", 425), ("07:05", 425), (" 23:59 ", 1439)] {
            assert_eq!(parse_hhmm(text), Some(minutes), "{text}");
        }
    }

    #[test]
    fn rejects_everything_else() {
        for text in [
            "",
            ":",
            "24:00",
            "23:60",
            "7:5",
            "007:05",
            "7",
            "+7:05",
            "-1:00",
            "07:05:00",
            "07 05",
            "٠٧:٠٥",
            "ab:cd",
            "7:é",
        ] {
            assert_eq!(parse_hhmm(text), None, "{text}");
        }
    }

    #[test]
    fn formats_what_it_reads() {
        for minutes in 0..24 * 60 {
            assert_eq!(parse_hhmm(&format_hhmm(minutes)), Some(minutes));
        }
    }

    #[test]
    fn window_inside_one_day() {
        assert!(!in_window(539, 540, 1020));
        assert!(in_window(540, 540, 1020));
        assert!(in_window(1019, 540, 1020));
        assert!(!in_window(1020, 540, 1020));
    }

    #[test]
    fn window_over_midnight() {
        let (from, to) = (22 * 60, 6 * 60);
        for (now, inside) in [
            (from - 1, false),
            (from, true),
            (1439, true),
            (0, true),
            (to - 1, true),
            (to, false),
            (720, false),
        ] {
            assert_eq!(in_window(now, from, to), inside, "{now}");
        }
    }

    #[test]
    fn equal_times_mean_the_whole_day() {
        assert!((0..24 * 60).all(|now| in_window(now, 480, 480)));
    }

    #[test]
    fn first_matching_rule_wins() {
        let auto = auto(vec![rule("a", "08:00", "12:00", &[]), rule("b", "10:00", "18:00", &[])]);
        assert_eq!(active(&auto, 3, "11:00").as_deref(), Some("a"));
        assert_eq!(active(&auto, 3, "12:00").as_deref(), Some("b"));
        assert_eq!(active(&auto, 3, "07:59"), None);
    }

    #[test]
    fn a_night_belongs_to_the_day_it_starts_on() {
        let friday = auto(vec![rule("night", "22:00", "06:00", &[5])]);
        assert_eq!(active(&friday, 5, "05:00"), None, "Friday morning belongs to Thursday");
        assert_eq!(active(&friday, 5, "23:00").as_deref(), Some("night"));
        assert_eq!(active(&friday, 6, "05:59").as_deref(), Some("night"));
        assert_eq!(active(&friday, 6, "06:00"), None);
        assert_eq!(active(&friday, 6, "23:00"), None);

        let sunday = auto(vec![rule("night", "22:00", "06:00", &[7])]);
        assert_eq!(active(&sunday, 1, "03:00").as_deref(), Some("night"), "the week wraps as well");
    }

    #[test]
    fn a_run_keeps_its_name_over_midnight() {
        let night = rule("night", "22:00", "06:00", &[]);
        let day = time::Date::from_calendar_date(2026, time::Month::December, 31).unwrap();
        let next = day.next_day().unwrap();
        let evening = run_key(&night, day, 23 * 60);
        assert_eq!(run_key(&night, next, 3 * 60), evening);
        assert_ne!(run_key(&night, next, 23 * 60), evening);
        let edited = AutoLookRule {
            look_id: "other".into(),
            ..night
        };
        assert_ne!(run_key(&edited, day, 23 * 60), evening);
        let always = rule("a", "08:00", "08:00", &[]);
        assert_eq!(run_key(&always, day, 9 * 60), run_key(&always, next, 7 * 60));
    }

    #[test]
    fn unusable_rules_never_run() {
        let broken = auto(vec![
            rule("a", "", "12:00", &[]),
            rule("b", "08:00", "99:99", &[]),
            rule("", "00:00", "00:00", &[]),
        ]);
        assert_eq!(active(&broken, 1, "09:00"), None);
        assert_eq!(active(&broken, 0, "00:00"), None, "a weekday out of range does no harm");
    }

    #[test]
    fn switched_off_means_no_rule() {
        let off = AutoLook {
            enabled: false,
            rules: vec![rule("a", "00:00", "00:00", &[])],
        };
        assert_eq!(active(&off, 1, "12:00"), None);
    }
}
