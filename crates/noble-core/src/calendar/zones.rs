//! Names of time zones in calendars.

use super::rule::Rule;
use jiff::civil::DateTime;
use jiff::tz::{Offset, TimeZone};

/// The zone behind a name: one of the IANA list such as `Europe/Berlin`, also at the end of an old path
/// like `/vendor/Europe/Berlin`, or a Windows name such as `W. Europe Standard Time` from the table
/// `windowsZones` of CLDR (Unicode-3.0). `None` for a name nobody knows.
pub fn find(name: &str) -> Option<TimeZone> {
    let name = name.trim().trim_matches('"');
    if name.is_empty() || name.len() > 200 {
        return None;
    }
    if let Some((_, iana)) = WINDOWS.iter().find(|(windows, _)| windows.eq_ignore_ascii_case(name)) {
        return TimeZone::get(iana).ok();
    }
    if let Ok(zone) = TimeZone::get(name) {
        return Some(zone);
    }
    // `/vendor/Olson_20011030_5/America/Argentina/Salta`, and `tzone://Microsoft/Utc` of Exchange.
    let ends = name.match_indices('/').map(|(at, _)| &name[at + 1..]);
    ends.filter(|end| end.contains('/') || end.eq_ignore_ascii_case("utc"))
        .find_map(|end| TimeZone::get(end).ok())
}

/// Standard time or summer time in the description of a zone.
#[derive(Default)]
pub(super) struct Part {
    pub is_summer: bool,
    /// Of the first change.
    pub start: Option<DateTime>,
    /// Seconds from UTC.
    pub offset: Option<i32>,
    pub rule: Option<Rule>,
}

/// The rules of a zone that are in force last, as a zone.
pub(super) fn from_parts(parts: &[Part]) -> Option<TimeZone> {
    let last = |is_summer| {
        let parts = parts.iter().filter(|part| part.is_summer == is_summer && part.offset.is_some());
        parts.max_by_key(|part| part.start)
    };
    let standard = last(false).or_else(|| last(true))?;
    let offset = standard.offset?;
    let summer = last(true).filter(|part| part.offset != Some(offset));
    if let Some((begin, end)) = summer.and_then(|part| Some((change(part)?, change(standard)?))) {
        let text = format!("<STD>{}<DST>{},{begin},{end}", posix(offset), posix(summer?.offset?));
        return TimeZone::posix(&text).ok();
    }
    Some(Offset::from_seconds(offset).ok()?.to_time_zone())
}

/// When a part begins each year, such as `M3.5.0/2:00:00`. `None` when it no longer does.
fn change(part: &Part) -> Option<String> {
    let (rule, start) = (part.rule.as_ref()?, part.start?);
    if rule.until.is_some() || rule.count.is_some() {
        return None;
    }
    let (nth, weekday) = *rule.by_day.first()?;
    let month = rule.by_month.first().copied().unwrap_or(start.month());
    let week = match (nth, rule.by_month_day.first().copied().unwrap_or(start.day())) {
        (1.., _) => nth.min(5),
        // `BYMONTHDAY=8,9,10,11,12,13,14` is another way to say the second one, and one from 25 to 31 the last.
        (0, day @ 1..23) => (day - 1) / 7 + 1,
        // 5 is the last one.
        _ => 5,
    };
    let (weekday, time) = (weekday.to_sunday_zero_offset(), start.time());
    Some(format!(
        "M{month}.{week}.{weekday}/{}:{:02}:{:02}",
        time.hour(),
        time.minute(),
        time.second()
    ))
}

/// POSIX counts the other way round.
fn posix(offset: i32) -> String {
    let (sign, seconds) = (if offset > 0 { "-" } else { "" }, offset.abs());
    format!("{sign}{}:{:02}:{:02}", seconds / 3_600, seconds % 3_600 / 60, seconds % 60)
}

/// `+0100` or `-093000` in seconds.
pub(super) fn offset(text: &str) -> Option<i32> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(digits) => (-1, digits),
        None => (1, text.trim_start_matches('+')),
    };
    if !matches!(digits.len(), 4 | 6) || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let part = |at: usize| digits.get(at..at + 2).and_then(|pair| pair.parse::<i32>().ok()).unwrap_or(0);
    let seconds = part(0) * 3_600 + part(2) * 60 + part(4);
    (seconds <= 15 * 3_600).then_some(sign * seconds)
}

/// Windows name and IANA name of the territory 001.
// Unicode CLDR, windowsZones.xml. Copyright 1991-2026 Unicode, Inc. Unicode-3.0.
#[rustfmt::skip]
const WINDOWS: &[(&str, &str)] = &[
    ("AUS Central Standard Time", "Australia/Darwin"),
    ("AUS Eastern Standard Time", "Australia/Sydney"),
    ("Afghanistan Standard Time", "Asia/Kabul"),
    ("Alaskan Standard Time", "America/Anchorage"),
    ("Alberta Standard Time", "America/Edmonton"),
    ("Aleutian Standard Time", "America/Adak"),
    ("Altai Standard Time", "Asia/Barnaul"),
    ("Arab Standard Time", "Asia/Riyadh"),
    ("Arabian Standard Time", "Asia/Dubai"),
    ("Arabic Standard Time", "Asia/Baghdad"),
    ("Argentina Standard Time", "America/Buenos_Aires"),
    ("Astrakhan Standard Time", "Europe/Astrakhan"),
    ("Atlantic Standard Time", "America/Halifax"),
    ("Aus Central W. Standard Time", "Australia/Eucla"),
    ("Azerbaijan Standard Time", "Asia/Baku"),
    ("Azores Standard Time", "Atlantic/Azores"),
    ("Bahia Standard Time", "America/Bahia"),
    ("Bangladesh Standard Time", "Asia/Dhaka"),
    ("Belarus Standard Time", "Europe/Minsk"),
    ("Bougainville Standard Time", "Pacific/Bougainville"),
    ("British Columbia Standard Time", "America/Vancouver"),
    ("Canada Central Standard Time", "America/Regina"),
    ("Cape Verde Standard Time", "Atlantic/Cape_Verde"),
    ("Caucasus Standard Time", "Asia/Yerevan"),
    ("Cen. Australia Standard Time", "Australia/Adelaide"),
    ("Central America Standard Time", "America/Guatemala"),
    ("Central Asia Standard Time", "Asia/Bishkek"),
    ("Central Brazilian Standard Time", "America/Cuiaba"),
    ("Central Europe Standard Time", "Europe/Budapest"),
    ("Central European Standard Time", "Europe/Warsaw"),
    ("Central Pacific Standard Time", "Pacific/Guadalcanal"),
    ("Central Standard Time", "America/Chicago"),
    ("Central Standard Time (Mexico)", "America/Mexico_City"),
    ("Chatham Islands Standard Time", "Pacific/Chatham"),
    ("China Standard Time", "Asia/Shanghai"),
    ("Cuba Standard Time", "America/Havana"),
    ("Dateline Standard Time", "Etc/GMT+12"),
    ("E. Africa Standard Time", "Africa/Nairobi"),
    ("E. Australia Standard Time", "Australia/Brisbane"),
    ("E. Europe Standard Time", "Europe/Chisinau"),
    ("E. South America Standard Time", "America/Sao_Paulo"),
    ("Easter Island Standard Time", "Pacific/Easter"),
    ("Eastern Standard Time", "America/New_York"),
    ("Eastern Standard Time (Mexico)", "America/Cancun"),
    ("Egypt Standard Time", "Africa/Cairo"),
    ("Ekaterinburg Standard Time", "Asia/Yekaterinburg"),
    ("FLE Standard Time", "Europe/Kiev"),
    ("Fiji Standard Time", "Pacific/Fiji"),
    ("GMT Standard Time", "Europe/London"),
    ("GTB Standard Time", "Europe/Bucharest"),
    ("Georgian Standard Time", "Asia/Tbilisi"),
    ("Greenland Standard Time", "America/Godthab"),
    ("Greenwich Standard Time", "Atlantic/Reykjavik"),
    ("Haiti Standard Time", "America/Port-au-Prince"),
    ("Hawaiian Standard Time", "Pacific/Honolulu"),
    ("India Standard Time", "Asia/Calcutta"),
    ("Iran Standard Time", "Asia/Tehran"),
    ("Israel Standard Time", "Asia/Jerusalem"),
    ("Jordan Standard Time", "Asia/Amman"),
    ("Kaliningrad Standard Time", "Europe/Kaliningrad"),
    ("Korea Standard Time", "Asia/Seoul"),
    ("Libya Standard Time", "Africa/Tripoli"),
    ("Line Islands Standard Time", "Pacific/Kiritimati"),
    ("Lord Howe Standard Time", "Australia/Lord_Howe"),
    ("Magadan Standard Time", "Asia/Magadan"),
    ("Magallanes Standard Time", "America/Punta_Arenas"),
    ("Manitoba Standard Time", "America/Winnipeg"),
    ("Marquesas Standard Time", "Pacific/Marquesas"),
    ("Mauritius Standard Time", "Indian/Mauritius"),
    ("Middle East Standard Time", "Asia/Beirut"),
    ("Montevideo Standard Time", "America/Montevideo"),
    ("Morocco Standard Time", "Africa/Casablanca"),
    ("Mountain Standard Time", "America/Denver"),
    ("Mountain Standard Time (Mexico)", "America/Mazatlan"),
    ("Myanmar Standard Time", "Asia/Rangoon"),
    ("N. Central Asia Standard Time", "Asia/Novosibirsk"),
    ("Namibia Standard Time", "Africa/Windhoek"),
    ("Nepal Standard Time", "Asia/Katmandu"),
    ("New Zealand Standard Time", "Pacific/Auckland"),
    ("Newfoundland Standard Time", "America/St_Johns"),
    ("Norfolk Standard Time", "Pacific/Norfolk"),
    ("North Asia East Standard Time", "Asia/Irkutsk"),
    ("North Asia Standard Time", "Asia/Krasnoyarsk"),
    ("North Korea Standard Time", "Asia/Pyongyang"),
    ("Omsk Standard Time", "Asia/Omsk"),
    ("Pacific SA Standard Time", "America/Santiago"),
    ("Pacific Standard Time", "America/Los_Angeles"),
    ("Pacific Standard Time (Mexico)", "America/Tijuana"),
    ("Pakistan Standard Time", "Asia/Karachi"),
    ("Paraguay Standard Time", "America/Asuncion"),
    ("Qyzylorda Standard Time", "Asia/Qyzylorda"),
    ("Romance Standard Time", "Europe/Paris"),
    ("Russia Time Zone 10", "Asia/Srednekolymsk"),
    ("Russia Time Zone 11", "Asia/Kamchatka"),
    ("Russia Time Zone 3", "Europe/Samara"),
    ("Russian Standard Time", "Europe/Moscow"),
    ("SA Eastern Standard Time", "America/Cayenne"),
    ("SA Pacific Standard Time", "America/Bogota"),
    ("SA Western Standard Time", "America/La_Paz"),
    ("SE Asia Standard Time", "Asia/Bangkok"),
    ("Saint Pierre Standard Time", "America/Miquelon"),
    ("Sakhalin Standard Time", "Asia/Sakhalin"),
    ("Samoa Standard Time", "Pacific/Apia"),
    ("Sao Tome Standard Time", "Africa/Sao_Tome"),
    ("Saratov Standard Time", "Europe/Saratov"),
    ("Singapore Standard Time", "Asia/Singapore"),
    ("South Africa Standard Time", "Africa/Johannesburg"),
    ("South Sudan Standard Time", "Africa/Juba"),
    ("Sri Lanka Standard Time", "Asia/Colombo"),
    ("Sudan Standard Time", "Africa/Khartoum"),
    ("Syria Standard Time", "Asia/Damascus"),
    ("Taipei Standard Time", "Asia/Taipei"),
    ("Tasmania Standard Time", "Australia/Hobart"),
    ("Tocantins Standard Time", "America/Araguaina"),
    ("Tokyo Standard Time", "Asia/Tokyo"),
    ("Tomsk Standard Time", "Asia/Tomsk"),
    ("Tonga Standard Time", "Pacific/Tongatapu"),
    ("Transbaikal Standard Time", "Asia/Chita"),
    ("Turkey Standard Time", "Europe/Istanbul"),
    ("Turks And Caicos Standard Time", "America/Grand_Turk"),
    ("US Eastern Standard Time", "America/Indianapolis"),
    ("US Mountain Standard Time", "America/Phoenix"),
    ("UTC", "Etc/UTC"),
    ("UTC+12", "Etc/GMT-12"),
    ("UTC+13", "Etc/GMT-13"),
    ("UTC-02", "Etc/GMT+2"),
    ("UTC-08", "Etc/GMT+8"),
    ("UTC-09", "Etc/GMT+9"),
    ("UTC-11", "Etc/GMT+11"),
    ("Ulaanbaatar Standard Time", "Asia/Ulaanbaatar"),
    ("Venezuela Standard Time", "America/Caracas"),
    ("Vladivostok Standard Time", "Asia/Vladivostok"),
    ("Volgograd Standard Time", "Europe/Volgograd"),
    ("W. Australia Standard Time", "Australia/Perth"),
    ("W. Central Africa Standard Time", "Africa/Lagos"),
    ("W. Europe Standard Time", "Europe/Berlin"),
    ("W. Mongolia Standard Time", "Asia/Hovd"),
    ("West Asia Standard Time", "Asia/Tashkent"),
    ("West Bank Standard Time", "Asia/Hebron"),
    ("West Pacific Standard Time", "Pacific/Port_Moresby"),
    ("Yakutsk Standard Time", "Asia/Yakutsk"),
    ("Yukon Standard Time", "America/Whitehorse"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn name(zone: &str) -> Option<String> {
        find(zone)?.iana_name().map(str::to_owned)
    }

    #[test]
    fn every_windows_name_leads_to_a_zone() {
        for (windows, iana) in WINDOWS {
            assert!(find(windows).is_some(), "{windows}: {iana}");
        }
        assert_eq!(name("W. Europe Standard Time").unwrap(), "Europe/Berlin");
        assert_eq!(name("w. europe standard time").unwrap(), "Europe/Berlin");
    }

    #[test]
    fn names_of_the_list_also_at_the_end_of_a_path() {
        for (given, expected) in [
            ("Europe/Berlin", "Europe/Berlin"),
            (" \"Europe/Berlin\" ", "Europe/Berlin"),
            ("/citadel.org/20190914_1/America/New_York", "America/New_York"),
            (
                "/softwarestudio.org/Olson_20011030_5/America/Argentina/Salta",
                "America/Argentina/Salta",
            ),
            ("/freeassociation.sourceforge.net/Europe/Vienna", "Europe/Vienna"),
        ] {
            assert_eq!(name(given).as_deref(), Some(expected), "{given}");
        }
        for utc in ["UTC", "Etc/UTC", "tzone://Microsoft/Utc", "GMT"] {
            assert_eq!(
                find(utc).map(|zone| zone.to_offset(jiff::Timestamp::UNIX_EPOCH).seconds()),
                Some(0),
                "{utc}"
            );
        }
    }

    #[test]
    fn other_names_are_unknown() {
        for name in [
            "",
            "/",
            "Mars/Olympus",
            "Customized Time Zone",
            "tzone://Microsoft/Custom",
            "../../etc/passwd",
            &"a/".repeat(50_000),
        ] {
            assert!(find(name).is_none(), "{}", name.len());
        }
    }
}
