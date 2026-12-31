//! Power plans and battery.

use crate::Result;
use serde::Serialize;

/// Mirror of `SystemStats.battery` in `types.ts`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    pub present: bool,
    /// 0..=100
    pub percent: u8,
    pub charging: bool,
}

/// Id and localised name of the active power plan.
pub fn active_scheme() -> Result<(String, String)> {
    imp::active_scheme()
}

/// Activates a power plan. The id must belong to a plan that exists on this PC.
pub fn set_scheme(guid: &str) -> Result<()> {
    imp::set_scheme(guid)
}

/// Id of the "High performance" plan. `None` on PCs that only offer "Balanced", which is
/// normal for devices with modern standby.
pub fn high_performance_guid() -> Option<String> {
    imp::high_performance_guid()
}

/// Charge of the battery. PCs without one report `present: false`.
pub fn battery() -> Battery {
    imp::battery()
}

/// True while the PC runs without mains power. A full battery on the charger does not count.
pub fn on_battery() -> bool {
    imp::on_battery()
}

/// Reads the fields of `SYSTEM_POWER_STATUS`, where 255 means unknown.
#[cfg(any(windows, test))]
fn battery_from(flags: u8, percent: u8) -> Battery {
    const CHARGING: u8 = 8;
    const NO_BATTERY: u8 = 128;
    if flags == u8::MAX || flags & NO_BATTERY != 0 {
        return Battery::default();
    }
    Battery {
        present: true,
        percent: if percent > 100 { 0 } else { percent },
        charging: flags & CHARGING != 0,
    }
}

#[cfg(windows)]
mod imp {
    use super::{battery_from, Battery};
    use crate::{Result, WinError};
    use windows::core::{Owned, GUID, HRESULT};
    use windows::Win32::Foundation::{ERROR_SUCCESS, HLOCAL, WIN32_ERROR};
    use windows::Win32::System::Power::{
        GetSystemPowerStatus, PowerEnumerate, PowerGetActiveScheme, PowerReadFriendlyName, PowerSetActiveScheme, ACCESS_SCHEME,
        SYSTEM_POWER_STATUS,
    };

    /// The plan has the same id on every Windows installation.
    const HIGH_PERFORMANCE: GUID = GUID::from_u128(0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c);
    /// `ACLineStatus` when the PC is not plugged in.
    const OFFLINE: u8 = 0;

    pub fn active_scheme() -> Result<(String, String)> {
        let mut raw: *mut GUID = std::ptr::null_mut();
        // SAFETY: on success `raw` points to a GUID from LocalAlloc that we own.
        let guid = unsafe {
            check("PowerGetActiveScheme", PowerGetActiveScheme(None, &mut raw))?;
            let _free = Owned::new(HLOCAL(raw.cast()));
            *raw
        };
        Ok((guid_text(&guid), scheme_name(&guid)))
    }

    pub fn set_scheme(guid: &str) -> Result<()> {
        let invalid = || WinError::Invalid(format!("unknown power plan: {guid}"));
        let guid = GUID::try_from(guid).map_err(|_| invalid())?;
        if !schemes().contains(&guid) {
            return Err(invalid());
        }
        // SAFETY: the GUID lives for the whole call.
        check("PowerSetActiveScheme", unsafe { PowerSetActiveScheme(None, Some(&guid)) })
    }

    pub fn high_performance_guid() -> Option<String> {
        schemes().contains(&HIGH_PERFORMANCE).then(|| guid_text(&HIGH_PERFORMANCE))
    }

    pub fn battery() -> Battery {
        status()
            .map(|status| battery_from(status.BatteryFlag, status.BatteryLifePercent))
            .unwrap_or_default()
    }

    pub fn on_battery() -> bool {
        status().is_some_and(|status| status.ACLineStatus == OFFLINE)
    }

    fn status() -> Option<SYSTEM_POWER_STATUS> {
        let mut status = SYSTEM_POWER_STATUS::default();
        // SAFETY: writes into the struct.
        unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
        Some(status)
    }

    /// Ids of all power plans on this PC.
    fn schemes() -> Vec<GUID> {
        let mut schemes = Vec::new();
        loop {
            let mut guid = GUID::zeroed();
            let mut size = size_of::<GUID>() as u32;
            let index = schemes.len() as u32;
            // SAFETY: the buffer is a GUID and `size` is its size.
            let result = unsafe { PowerEnumerate(None, None, None, ACCESS_SCHEME, index, Some((&raw mut guid).cast()), &mut size) };
            if result != ERROR_SUCCESS {
                return schemes;
            }
            schemes.push(guid);
        }
    }

    fn scheme_name(guid: &GUID) -> String {
        let mut buffer = [0_u16; 256];
        let mut size = size_of_val(&buffer) as u32;
        // SAFETY: `size` is the size of the buffer in bytes.
        let result = unsafe { PowerReadFriendlyName(None, Some(guid), None, None, Some(buffer.as_mut_ptr().cast()), &mut size) };
        if result != ERROR_SUCCESS {
            return String::new();
        }
        String::from_utf16_lossy(&buffer).trim_end_matches('\0').to_owned()
    }

    fn guid_text(guid: &GUID) -> String {
        format!("{guid:?}").to_lowercase()
    }

    fn check(what: &'static str, result: WIN32_ERROR) -> Result<()> {
        HRESULT::from(result).ok().map_err(WinError::api(what))
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Battery;
    use crate::{Result, WinError};

    pub fn active_scheme() -> Result<(String, String)> {
        Err(WinError::Unsupported)
    }

    pub fn set_scheme(_guid: &str) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn high_performance_guid() -> Option<String> {
        None
    }

    pub fn battery() -> Battery {
        Battery::default()
    }

    pub fn on_battery() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_flags() {
        assert_eq!(battery_from(128, 255), Battery::default());
        assert_eq!(battery_from(255, 255), Battery::default());
        assert_eq!(
            battery_from(1, 80),
            Battery {
                present: true,
                percent: 80,
                charging: false
            }
        );
        assert_eq!(
            battery_from(8 | 1, 100),
            Battery {
                present: true,
                percent: 100,
                charging: true
            }
        );
        assert_eq!(
            battery_from(0, 255),
            Battery {
                present: true,
                percent: 0,
                charging: false
            }
        );
    }

    #[test]
    fn unknown_plans_are_rejected() {
        for bad in ["", "high", "8c5e7fda-e8bf-4a96-9a85", "00000000-0000-0000-0000-000000000000"] {
            assert!(set_scheme(bad).is_err(), "{bad}");
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "Wine has no power plans"]
    fn activating_the_active_plan_works() {
        let (guid, name) = active_scheme().unwrap();
        assert_eq!(guid.len(), 36);
        assert!(!name.is_empty());
        set_scheme(&guid).unwrap();
        assert_eq!(active_scheme().unwrap().0, guid);
    }
}
