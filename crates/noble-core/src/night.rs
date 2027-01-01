//! Night light: which colour temperature the screen should have right now,
//! and the gamma ramp that produces it.

use crate::model::{NightLightSettings, NightMode, WeatherSettings};
use time::macros::format_description;
use time::{Date, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

/// Colour temperature of an unchanged screen.
pub const NEUTRAL_KELVIN: u32 = 6500;
/// Warmest temperature that can be set.
pub const WARMEST_KELVIN: u32 = 1900;
/// Below this the screen would be hard to read, and with it the way back.
pub const MIN_BRIGHTNESS: f32 = 0.3;

/// Fading takes this long at both ends of the night.
const FADE_SECS: i64 = 30 * 60;
const DAY_SECS: i64 = 24 * 60 * 60;

/// How far a ramp entry may be away from the unchanged ramp, as a fraction of full scale.
///
/// `SetDeviceGammaRamp` fails when an entry is more than 32768 of 65535 off, unless the
/// machine wide registry value `GdiICMGammaRange` is raised. The margin covers rounding.
const MAX_DEVIATION: f64 = 32_000.0 / 65_535.0;

/// Coefficients of the logarithmic fit for blue by Tanner Helland (black body, 0..=255).
const BLUE_SLOPE: f64 = 138.517_731_223_1;
const BLUE_OFFSET: f64 = 305.044_792_730_7;

/// Red, green and blue factors (0.0..=1.0) of white light with this temperature.
/// [`NEUTRAL_KELVIN`] and everything above it gives exactly `[1.0, 1.0, 1.0]`.
pub fn kelvin_to_rgb(kelvin: u32) -> [f32; 3] {
    white_point(f64::from(kelvin)).map(|c| c as f32)
}

fn white_point(kelvin: f64) -> [f64; 3] {
    let neutral = f64::from(NEUTRAL_KELVIN);
    let kelvin = kelvin.clamp(1000.0, neutral);
    let green = |k: f64| 99.470_802_586_1 * (k / 100.0).ln() - 161.119_568_166_1;
    let factor = |value: f64, reference: f64| (value / reference).clamp(0.0, 1.0);
    // Red is at full strength for every temperature up to neutral.
    [1.0, factor(green(kelvin), green(neutral)), factor(blue(kelvin), blue(neutral))]
}

fn blue(kelvin: f64) -> f64 {
    BLUE_SLOPE * (kelvin / 100.0 - 10.0).max(f64::MIN_POSITIVE).ln() - BLUE_OFFSET
}

/// The temperature whose blue factor is `factor`, the inverse of [`white_point`].
fn kelvin_for_blue(factor: f64) -> f64 {
    let value = factor * blue(f64::from(NEUTRAL_KELVIN));
    100.0 * (10.0 + ((value + BLUE_OFFSET) / BLUE_SLOPE).exp())
}

/// Gamma ramp in the layout of `SetDeviceGammaRamp`: 256 values each for red, green and blue.
///
/// Windows only accepts ramps close to the unchanged one (see `MAX_DEVIATION`), which rules out
/// very warm whites. Simply cutting off blue would turn them pink, so every grey level gets the
/// warmest temperature Windows allows for it: dark and medium tones reach `kelvin`,
/// white stops at about 3300 K.
pub fn gamma_ramp(kelvin: u32, brightness: f32) -> [u16; 768] {
    let brightness = if brightness.is_nan() {
        1.0
    } else {
        f64::from(brightness.clamp(MIN_BRIGHTNESS, 1.0))
    };
    let mut ramp = [0; 768];
    for level in 0..256 {
        let input = level as f64 / 255.0;
        let lowest = (input - MAX_DEVIATION).max(0.0);
        let output = input * brightness;
        let needed_blue = if output > 0.0 { (lowest / output).min(1.0) } else { 0.0 };
        let white = white_point(f64::from(kelvin).max(kelvin_for_blue(needed_blue)));
        for (channel, factor) in white.iter().enumerate() {
            let value = (output * factor).max(lowest);
            ramp[channel * 256 + level] = (value * 65_535.0).round() as u16;
        }
    }
    ramp
}

/// Sunrise and sunset of one day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SunTimes {
    /// Both in UTC. They can fall on the neighbouring UTC day, depending on the longitude.
    Day { sunrise: OffsetDateTime, sunset: OffsetDateTime },
    /// The sun does not set.
    PolarDay,
    /// The sun does not rise.
    PolarNight,
}

/// Sun times for the calendar day `date` at a place, good to about two minutes (NOAA formulas).
/// Coordinates are in degrees, north and east are positive.
pub fn sun_times(date: Date, lat: f64, lon: f64) -> SunTimes {
    let midnight = date.midnight().assume_utc();
    let mean_noon = 12.0 * 3600.0 - lon * 240.0;
    let julian_day = (midnight.unix_timestamp() as f64 + mean_noon) / DAY_SECS as f64 + 2_440_587.5;
    let (declination, equation_of_time) = sun_position(julian_day);

    // Standard altitude: the disc touches the horizon, refraction included.
    let altitude = (-0.833_f64).to_radians();
    let lat = lat.clamp(-89.9, 89.9).to_radians();
    let cos_hour_angle = altitude.sin() / (lat.cos() * declination.cos()) - lat.tan() * declination.tan();
    if cos_hour_angle <= -1.0 {
        return SunTimes::PolarDay;
    }
    if cos_hour_angle >= 1.0 {
        return SunTimes::PolarNight;
    }
    let noon = mean_noon - equation_of_time;
    let half_day = cos_hour_angle.acos().to_degrees() * 240.0;
    let at = |seconds: f64| {
        midnight
            .checked_add(time::Duration::seconds(seconds.round() as i64))
            .unwrap_or(midnight)
    };
    SunTimes::Day {
        sunrise: at(noon - half_day),
        sunset: at(noon + half_day),
    }
}

/// Declination of the sun in radians and equation of time in seconds.
fn sun_position(julian_day: f64) -> (f64, f64) {
    let t = (julian_day - 2_451_545.0) / 36_525.0;
    let mean_longitude = (280.466_46 + t * (36_000.769_83 + t * 0.000_303_2)).rem_euclid(360.0).to_radians();
    let anomaly = (357.529_11 + t * (35_999.050_29 - t * 0.000_153_7)).to_radians();
    let eccentricity = 0.016_708_634 - t * (0.000_042_037 + t * 0.000_000_126_7);
    let center = (1.914_602 - t * (0.004_817 + t * 0.000_014)) * anomaly.sin()
        + (0.019_993 - t * 0.000_101) * (2.0 * anomaly).sin()
        + 0.000_289 * (3.0 * anomaly).sin();
    let node = (125.04 - 1934.136 * t).to_radians();
    let longitude = mean_longitude + (center - 0.005_69 - 0.004_78 * node.sin()).to_radians();
    let obliquity = (23.439_291 - 0.013_004_2 * t + 0.002_56 * node.cos()).to_radians();

    let y = (obliquity / 2.0).tan().powi(2);
    let equation_of_time = y * (2.0 * mean_longitude).sin() - 2.0 * eccentricity * anomaly.sin()
        + 4.0 * eccentricity * y * anomaly.sin() * (2.0 * mean_longitude).cos()
        - 0.5 * y * y * (4.0 * mean_longitude).sin()
        - 1.25 * eccentricity * eccentricity * (2.0 * anomaly).sin();
    ((obliquity.sin() * longitude.sin()).asin(), equation_of_time.to_degrees() * 240.0)
}

/// Colour temperature for this moment. `now` is the local wall clock time, `utc_offset` its zone.
///
/// The screen starts to change at the beginning of the night and is neutral again when it ends.
/// Mode `sun` needs a location and uses the schedule until there is one.
pub fn target_kelvin(settings: &NightLightSettings, weather: &WeatherSettings, now: PrimitiveDateTime, utc_offset: UtcOffset) -> u32 {
    if !settings.enabled {
        return NEUTRAL_KELVIN;
    }
    let night = match settings.mode {
        NightMode::Manual => Some(Night::ENDLESS),
        NightMode::Schedule => scheduled_night(settings, now.time()),
        NightMode::Sun if has_location(weather) => night_by_sun(now.assume_offset(utc_offset).unix_timestamp(), weather.lat, weather.lon),
        NightMode::Sun => scheduled_night(settings, now.time()),
    };
    let warmth = night.map_or(0.0, |n| n.warmth());
    // Equal steps in 1/K look equal, equal steps in K do not.
    let warmest = settings.temperature.clamp(WARMEST_KELVIN, NEUTRAL_KELVIN);
    let neutral = 1.0 / f64::from(NEUTRAL_KELVIN);
    let target = neutral + (1.0 / f64::from(warmest) - neutral) * warmth;
    (1.0 / target).round() as u32
}

/// Position inside the current night, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Night {
    since_start: i64,
    until_end: i64,
}

impl Night {
    const ENDLESS: Self = Self {
        since_start: i64::MAX,
        until_end: i64::MAX,
    };

    /// 0.0 at both ends, 1.0 once the fade is complete. Short nights never get fully warm.
    fn warmth(self) -> f64 {
        let nearest_end = self.since_start.min(self.until_end).clamp(0, FADE_SECS);
        nearest_end as f64 / FADE_SECS as f64
    }
}

/// `None` outside of the schedule, for unreadable times and when both times are equal.
fn scheduled_night(settings: &NightLightSettings, now: Time) -> Option<Night> {
    let from = seconds_of_day(&settings.from)?;
    let to = seconds_of_day(&settings.to)?;
    let now = i64::from(now.hour()) * 3600 + i64::from(now.minute()) * 60 + i64::from(now.second());
    let length = (to - from).rem_euclid(DAY_SECS);
    let since_start = (now - from).rem_euclid(DAY_SECS);
    (since_start < length).then_some(Night {
        since_start,
        until_end: length - since_start,
    })
}

fn seconds_of_day(hhmm: &str) -> Option<i64> {
    let time = Time::parse(hhmm, format_description!("[hour]:[minute]")).ok()?;
    Some(i64::from(time.hour()) * 3600 + i64::from(time.minute()) * 60)
}

/// The default 0/0 lies in the Atlantic and means that nobody picked a place yet.
fn has_location(weather: &WeatherSettings) -> bool {
    let valid = (-90.0..=90.0).contains(&weather.lat) && (-180.0..=180.0).contains(&weather.lon);
    valid && (weather.lat != 0.0 || weather.lon != 0.0)
}

/// `None` while the sun is up. `now` is in Unix seconds.
fn night_by_sun(now: i64, lat: f64, lon: f64) -> Option<Night> {
    let events = horizon_events(now, lat, lon);
    let (past, future) = events.split_at(events.partition_point(|e| e.at <= now));
    let sunset = past.iter().rev().take_while(|e| !e.sun_is_up).last()?;
    let sunrise = future.iter().find(|e| e.sun_is_up);
    Some(Night {
        since_start: now - sunset.at,
        until_end: sunrise.map_or(i64::MAX, |e| e.at - now),
    })
}

struct HorizonEvent {
    at: i64,
    sun_is_up: bool,
}

/// Sunrises and sunsets from yesterday to tomorrow in order. Polar days count as one long event
/// that starts at solar midnight.
fn horizon_events(now: i64, lat: f64, lon: f64) -> Vec<HorizonEvent> {
    let solar_offset = (lon * 240.0).round() as i64;
    let Ok(solar_now) = OffsetDateTime::from_unix_timestamp(now + solar_offset) else {
        return Vec::new();
    };
    let today = solar_now.date();
    let mut events = Vec::with_capacity(6);
    for date in [today.previous_day(), Some(today), today.next_day()].into_iter().flatten() {
        let start = date.midnight().assume_utc().unix_timestamp() - solar_offset;
        let mut push = |at, sun_is_up| events.push(HorizonEvent { at, sun_is_up });
        match sun_times(date, lat, lon) {
            SunTimes::PolarDay => push(start, true),
            SunTimes::PolarNight => push(start, false),
            SunTimes::Day { sunrise, sunset } => {
                // Close to the polar circles an event can slip past midnight. Staying inside
                // the day keeps the list in order.
                let inside = |t: OffsetDateTime| t.unix_timestamp().clamp(start, start + DAY_SECS - 1);
                push(inside(sunrise), true);
                push(inside(sunset), false);
            }
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::{date, datetime, offset};

    const BERLIN: (f64, f64) = (52.52, 13.405);
    const TROMSO: (f64, f64) = (69.65, 18.96);

    fn settings(mode: NightMode, temperature: u32) -> NightLightSettings {
        NightLightSettings {
            enabled: true,
            mode,
            temperature,
            ..Default::default()
        }
    }

    fn place((lat, lon): (f64, f64)) -> WeatherSettings {
        WeatherSettings {
            lat,
            lon,
            ..Default::default()
        }
    }

    #[test]
    fn white_gets_warmer_step_by_step() {
        assert_eq!(kelvin_to_rgb(6500), [1.0, 1.0, 1.0]);
        assert_eq!(kelvin_to_rgb(20_000), [1.0, 1.0, 1.0]);
        let mut previous = kelvin_to_rgb(6500);
        for kelvin in (1000..6500).rev().step_by(100) {
            let rgb = kelvin_to_rgb(kelvin);
            assert_eq!(rgb[0], 1.0);
            assert!(rgb[1] < previous[1], "green at {kelvin}");
            assert!(rgb[2] < previous[2] || rgb[2] == 0.0, "blue at {kelvin}");
            assert!(rgb[1] >= rgb[2]);
            previous = rgb;
        }
        assert!(kelvin_to_rgb(0).iter().all(|c| c.is_finite()));
    }

    #[test]
    fn blue_inverse_matches() {
        for kelvin in [2200.0, 3300.0, 4500.0, 6500.0] {
            let factor = white_point(kelvin)[2];
            assert!((kelvin_for_blue(factor) - kelvin).abs() < 0.01);
        }
    }

    #[test]
    fn neutral_ramp_is_the_identity() {
        let ramp = gamma_ramp(NEUTRAL_KELVIN, 1.0);
        for channel in ramp.chunks(256) {
            assert!(channel.iter().enumerate().all(|(i, v)| usize::from(*v) == i * 257));
        }
        assert_eq!(gamma_ramp(NEUTRAL_KELVIN, f32::NAN), ramp);
        assert_eq!(gamma_ramp(NEUTRAL_KELVIN, 7.0), ramp);
    }

    #[test]
    fn every_ramp_is_monotonic_and_accepted_by_windows() {
        for kelvin in (0..=7000).step_by(250) {
            for brightness in [0.0, 0.3, 0.5, 0.8, 1.0] {
                let ramp = gamma_ramp(kelvin, brightness);
                for channel in ramp.chunks(256) {
                    assert!(channel.windows(2).all(|w| w[0] <= w[1]), "{kelvin} K at {brightness}");
                    for (i, value) in channel.iter().enumerate() {
                        for step in [256, 257] {
                            assert!(
                                (i * step).abs_diff(usize::from(*value)) < 32_768,
                                "{kelvin} K at {brightness}, entry {i}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn very_warm_ramps_keep_the_hue() {
        let ramp = gamma_ramp(2000, 1.0);
        let rgb = |i: usize| [ramp[i], ramp[256 + i], ramp[512 + i]].map(f64::from);
        let [r, g, b] = rgb(110);
        let ideal = white_point(2000.0);
        assert!((g / r - ideal[1]).abs() < 0.01 && (b / r - ideal[2]).abs() < 0.01);
        let [r, g, b] = rgb(255);
        let allowed = white_point(3300.0);
        assert!(
            (g / r - allowed[1]).abs() < 0.02 && (b / r - allowed[2]).abs() < 0.02,
            "{r} {g} {b}"
        );
    }

    #[test]
    fn dimming_scales_all_channels() {
        let ramp = gamma_ramp(NEUTRAL_KELVIN, 0.6);
        for channel in ramp.chunks(256) {
            assert_eq!(channel[255], (65_535.0_f64 * 0.6).round() as u16);
        }
    }

    #[test]
    fn sun_times_match_published_tables() {
        let cases = [
            (
                date!(2024 - 06 - 21),
                BERLIN,
                datetime!(2024-06-21 02:43 UTC),
                datetime!(2024-06-21 19:33 UTC),
            ),
            (
                date!(2024 - 12 - 21),
                BERLIN,
                datetime!(2024-12-21 07:15 UTC),
                datetime!(2024-12-21 14:54 UTC),
            ),
            (
                date!(2024 - 01 - 01),
                (-33.87, 151.21),
                datetime!(2023-12-31 18:48 UTC),
                datetime!(2024-01-01 09:09 UTC),
            ),
            (
                date!(2024 - 03 - 20),
                (-0.18, -78.47),
                datetime!(2024-03-20 11:18 UTC),
                datetime!(2024-03-20 23:25 UTC),
            ),
        ];
        for (date, (lat, lon), expected_rise, expected_set) in cases {
            let SunTimes::Day { sunrise, sunset } = sun_times(date, lat, lon) else {
                panic!("no sunrise on {date} at {lat}");
            };
            assert!((sunrise - expected_rise).abs() <= time::Duration::minutes(2), "{date}: {sunrise}");
            assert!((sunset - expected_set).abs() <= time::Duration::minutes(2), "{date}: {sunset}");
        }
    }

    #[test]
    fn polar_day_and_night() {
        let (lat, lon) = TROMSO;
        assert_eq!(sun_times(date!(2024 - 06 - 21), lat, lon), SunTimes::PolarDay);
        assert_eq!(sun_times(date!(2024 - 12 - 21), lat, lon), SunTimes::PolarNight);
        assert_eq!(sun_times(date!(2024 - 06 - 21), 90.0, 0.0), SunTimes::PolarDay);
        assert_eq!(sun_times(date!(2024 - 06 - 21), -90.0, 180.0), SunTimes::PolarNight);

        let sun = settings(NightMode::Sun, 3000);
        for hour in 0..24 {
            let summer = datetime!(2024-06-21 00:15) + time::Duration::hours(hour);
            let winter = datetime!(2024-12-21 00:15) + time::Duration::hours(hour);
            assert_eq!(target_kelvin(&sun, &place(TROMSO), summer, offset!(+2)), NEUTRAL_KELVIN);
            assert_eq!(target_kelvin(&sun, &place(TROMSO), winter, offset!(+1)), 3000);
        }
    }

    #[test]
    fn date_limits_do_not_panic() {
        let sun = settings(NightMode::Sun, 3000);
        for now in [PrimitiveDateTime::MIN, PrimitiveDateTime::MAX] {
            for zone in [offset!(-12), offset!(+14)] {
                for lon in [-180.0, 180.0] {
                    target_kelvin(&sun, &place((50.0, lon)), now, zone);
                }
            }
        }
        sun_times(Date::MIN, 50.0, 180.0);
        sun_times(Date::MAX, 50.0, -180.0);
    }

    #[test]
    fn off_and_manual() {
        let weather = WeatherSettings::default();
        let noon = datetime!(2024-05-05 12:00);
        let mut night = settings(NightMode::Manual, 3400);
        assert_eq!(target_kelvin(&night, &weather, noon, UtcOffset::UTC), 3400);
        night.temperature = 100;
        assert_eq!(target_kelvin(&night, &weather, noon, UtcOffset::UTC), WARMEST_KELVIN);
        night.temperature = 99_999;
        assert_eq!(target_kelvin(&night, &weather, noon, UtcOffset::UTC), NEUTRAL_KELVIN);
        night.temperature = 3400;
        night.enabled = false;
        assert_eq!(target_kelvin(&night, &weather, noon, UtcOffset::UTC), NEUTRAL_KELVIN);
    }

    #[test]
    fn schedule_wraps_over_midnight() {
        let night = settings(NightMode::Schedule, 3000);
        let kelvin = |now| target_kelvin(&night, &WeatherSettings::default(), now, offset!(+2));
        assert_eq!(kelvin(datetime!(2024-05-05 20:59)), NEUTRAL_KELVIN);
        assert_eq!(kelvin(datetime!(2024-05-05 21:00)), NEUTRAL_KELVIN);
        let halfway = kelvin(datetime!(2024-05-05 21:15));
        assert!((4000..4200).contains(&halfway), "{halfway}");
        assert_eq!(kelvin(datetime!(2024-05-05 21:30)), 3000);
        assert_eq!(kelvin(datetime!(2024-05-06 00:00)), 3000);
        assert_eq!(kelvin(datetime!(2024-05-06 06:30)), 3000);
        assert_eq!(kelvin(datetime!(2024-05-06 06:45)), halfway);
        assert_eq!(kelvin(datetime!(2024-05-06 07:00)), NEUTRAL_KELVIN);
    }

    #[test]
    fn unusable_schedules_leave_the_screen_alone() {
        let weather = WeatherSettings::default();
        for (from, to) in [
            ("21:00", "21:00"),
            ("", "07:00"),
            ("25:00", "07:00"),
            ("21:00", "7"),
            ("ab:cd", "07:00"),
        ] {
            let night = NightLightSettings {
                from: from.into(),
                to: to.into(),
                ..settings(NightMode::Schedule, 3000)
            };
            assert_eq!(
                target_kelvin(&night, &weather, datetime!(2024-05-05 23:00), UtcOffset::UTC),
                NEUTRAL_KELVIN,
                "{from}-{to}"
            );
        }
    }

    #[test]
    fn sun_mode_follows_the_sun() {
        let sun = settings(NightMode::Sun, 3000);
        let kelvin = |now| target_kelvin(&sun, &place(BERLIN), now, offset!(+2));
        assert_eq!(kelvin(datetime!(2024-06-21 21:25)), NEUTRAL_KELVIN);
        assert!((3500..5500).contains(&kelvin(datetime!(2024-06-21 21:48))));
        assert_eq!(kelvin(datetime!(2024-06-21 22:10)), 3000);
        assert_eq!(kelvin(datetime!(2024-06-22 04:00)), 3000);
        assert_eq!(kelvin(datetime!(2024-06-22 04:50)), NEUTRAL_KELVIN);
    }

    #[test]
    fn sun_mode_without_a_place_uses_the_schedule() {
        let sun = settings(NightMode::Sun, 3000);
        for lat in [0.0, f64::NAN, 91.0] {
            let weather = place((lat, 0.0));
            assert_eq!(target_kelvin(&sun, &weather, datetime!(2024-05-05 23:00), UtcOffset::UTC), 3000);
            assert_eq!(
                target_kelvin(&sun, &weather, datetime!(2024-05-05 20:30), UtcOffset::UTC),
                NEUTRAL_KELVIN
            );
        }
    }

    /// Ten minutes may change the picture by a third of the full range, also around the polar circle.
    #[test]
    fn temperature_never_jumps() {
        let sun = settings(NightMode::Sun, 2000);
        let mired = |kelvin: u32| 1e6 / f64::from(kelvin);
        // The rounding to whole kelvins adds up to a quarter.
        let largest_step = (mired(2000) - mired(NEUTRAL_KELVIN)) / 3.0 + 0.26;
        for place in [place(BERLIN), place(TROMSO), place((66.6, -170.0)), place((-67.0, 175.0))] {
            let mut now = datetime!(2024-01-01 00:00);
            let mut previous = target_kelvin(&sun, &place, now, UtcOffset::UTC);
            for _ in 0..366 * 24 * 6 {
                now += time::Duration::minutes(10);
                let current = target_kelvin(&sun, &place, now, UtcOffset::UTC);
                assert!((mired(current) - mired(previous)).abs() <= largest_step, "{now} at {}", place.lat);
                previous = current;
            }
        }
    }
}
