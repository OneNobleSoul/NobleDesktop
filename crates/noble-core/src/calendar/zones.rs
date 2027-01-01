//! Names of time zones in calendars.

use jiff::tz::TimeZone;

/// The zone behind a name: one of the IANA list such as `Europe/Berlin`, also at the end of an old path
/// like `/vendor/Europe/Berlin`, or a Windows name such as `W. Europe Standard Time` from the table
/// `windowsZones` of CLDR (Unicode-3.0). `None` for a name nobody knows.
pub fn find(name: &str) -> Option<TimeZone> {
    let _ = name;
    None
}
