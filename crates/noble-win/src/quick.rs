//! Quick settings: Wi-Fi, Bluetooth, brightness, and locking or switching off the PC.

mod brightness;

use serde::{Deserialize, Serialize};

use crate::{Result, WinError};

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickState {
    pub wifi: Wifi,
    pub bluetooth: Radio,
    pub brightness: Brightness,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Wifi {
    pub available: bool,
    pub on: bool,
    /// Name of the network, empty without a connection.
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Radio {
    pub available: bool,
    pub on: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Brightness {
    pub available: bool,
    /// 0..=1
    pub level: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RadioKind {
    Wifi,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PowerAction {
    Lock,
    Sleep,
    SignOut,
    Restart,
    Shutdown,
}

/// What this PC has and how it is set. Parts Windows cannot tell are reported as not available.
/// Takes up to half a second, so call it from a background thread.
pub fn state() -> Result<QuickState> {
    let (wifi, bluetooth) = imp::radios()?;
    Ok(QuickState {
        wifi,
        bluetooth,
        brightness: brightness::state(),
    })
}

pub fn set_radio(kind: RadioKind, on: bool) -> Result<()> {
    imp::set_radio(kind, on)
}

/// `level` is 0..=1.
pub fn set_brightness(level: f32) -> Result<()> {
    if !level.is_finite() {
        return Err(WinError::Invalid("the brightness has to be a number".into()));
    }
    brightness::set(level.clamp(0.0, 1.0))
}

/// Open programs may ask to save first and stop the sign-out that way, nothing is ended by force.
pub fn power(action: PowerAction) -> Result<()> {
    crate::power::perform(action)
}

#[cfg(windows)]
mod imp {
    use super::{Radio, RadioKind, Wifi};
    use crate::audio::ComGuard;
    use crate::media::{wait, wait_for};
    use crate::processes::display_text;
    use crate::{Result, WinError};
    use std::time::Duration;
    use windows::Devices::Radios::{Radio as Device, RadioAccessStatus as Access, RadioKind as Kind, RadioState as State};
    use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
    use windows::Win32::System::Com::COINIT_MULTITHREADED;
    use windows_future::IAsyncOperation;

    /// Some adapters load their software again when they are switched on.
    const SWITCH_TIME: Duration = Duration::from_secs(15);

    pub fn radios() -> Result<(Wifi, Radio)> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let devices = devices();
        let wifi = combined(&devices, Kind::WiFi);
        let wifi = Wifi {
            available: wifi.available,
            on: wifi.on,
            name: if wifi.on { network_name() } else { String::new() },
        };
        Ok((wifi, combined(&devices, Kind::Bluetooth)))
    }

    pub fn set_radio(kind: RadioKind, on: bool) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let kind = match kind {
            RadioKind::Wifi => Kind::WiFi,
            RadioKind::Bluetooth => Kind::Bluetooth,
        };
        allowed(Device::RequestAccessAsync())?;
        let devices: Vec<Device> = devices().into_iter().filter(|d| is_kind(d, kind)).collect();
        if devices.is_empty() {
            return Err(WinError::Invalid("this PC has no such radio".into()));
        }
        // One adapter that refuses does not hold up the others.
        devices.iter().map(|device| switch(device, on)).fold(Ok(()), Result::and)
    }

    fn switch(device: &Device, on: bool) -> Result<()> {
        if on && device.State() == Ok(State::Disabled) {
            return Err(WinError::Invalid("the radio is switched off on the device itself".into()));
        }
        let state = if on { State::On } else { State::Off };
        // It may have switched although the answer never came.
        allowed(device.SetStateAsync(state)).or_else(|error| if device.State() == Ok(state) { Ok(()) } else { Err(error) })
    }

    fn allowed(answer: windows::core::Result<IAsyncOperation<Access>>) -> Result<()> {
        let answer = answer.and_then(|operation| wait_for(SWITCH_TIME, operation));
        match answer.map_err(WinError::api("switching the radio"))? {
            Access::Allowed => Ok(()),
            _ => Err(WinError::Invalid("Windows does not let apps switch radios".into())),
        }
    }

    /// Empty on PCs without radios and on Windows editions that do not know them.
    fn devices() -> Vec<Device> {
        Device::GetRadiosAsync()
            .and_then(wait)
            .map(|list| list.into_iter().collect())
            .unwrap_or_default()
    }

    fn is_kind(device: &Device, kind: Kind) -> bool {
        device.Kind() == Ok(kind)
    }

    /// A PC can have several adapters of one kind. They are shown and switched as one.
    fn combined(devices: &[Device], kind: Kind) -> Radio {
        let mut own = devices.iter().filter(|d| is_kind(d, kind)).peekable();
        Radio {
            available: own.peek().is_some(),
            on: own.any(|d| d.State() == Ok(State::On)),
        }
    }

    /// Name of the connected wireless network. The WLAN functions would need access to the location.
    fn network_name() -> String {
        let Ok(profiles) = NetworkInformation::GetConnectionProfiles() else {
            return String::new();
        };
        profiles
            .into_iter()
            .filter(|p| p.IsWlanConnectionProfile() == Ok(true))
            .find(|p| {
                p.GetNetworkConnectivityLevel()
                    .is_ok_and(|level| level != NetworkConnectivityLevel::None)
            })
            .and_then(|p| p.ProfileName().ok())
            .map(|name| display_text(&name.to_string()))
            .unwrap_or_default()
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Radio, RadioKind, Wifi};
    use crate::{Result, WinError};

    pub fn radios() -> Result<(Wifi, Radio)> {
        Ok(Default::default())
    }

    pub fn set_radio(_kind: RadioKind, _on: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_matches_the_ui() {
        assert_eq!(
            serde_json::to_value(QuickState::default()).unwrap(),
            serde_json::json!({
                "wifi": { "available": false, "on": false, "name": "" },
                "bluetooth": { "available": false, "on": false },
                "brightness": { "available": false, "level": 0.0 },
            })
        );
        assert_eq!(serde_json::from_str::<PowerAction>(r#""signOut""#).unwrap(), PowerAction::SignOut);
        assert_eq!(serde_json::from_str::<RadioKind>(r#""wifi""#).unwrap(), RadioKind::Wifi);
        assert!(serde_json::from_str::<PowerAction>(r#""format""#).is_err());
    }

    #[test]
    fn odd_brightness_is_refused() {
        assert!(set_brightness(f32::NAN).is_err());
        assert!(set_brightness(f32::INFINITY).is_err());
    }

    #[test]
    #[ignore = "asks the real radios and screens"]
    fn reads_the_real_state() {
        let started = std::time::Instant::now();
        let state = state().unwrap();
        println!("{state:?} after {:?}", started.elapsed());
        assert!((0.0..=1.0).contains(&state.brightness.level));
        assert!(state.wifi.available || (!state.wifi.on && state.wifi.name.is_empty()));
        assert!(state.bluetooth.available || !state.bluetooth.on);
    }
}
