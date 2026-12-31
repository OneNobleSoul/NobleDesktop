//! Colour temperature of the screens through the gamma ramp of the graphics driver.

use crate::Result;

/// 256 steps each for red, green and blue.
pub type GammaRamp = [u16; 768];

/// Applies `ramp` to all monitors, `None` puts back what was active before.
///
/// Windows drops the ramp when a monitor is connected or wakes up, so the caller has to repeat
/// the call then. A tint survives a crash of the app: call this with `None` once at start, so that
/// the first change does not take the leftover for the original.
/// Monitors without support (HDR, some USB adapters) are skipped. It is an error
/// only when no monitor accepts the ramp.
pub fn set_gamma(ramp: Option<&GammaRamp>) -> Result<()> {
    imp::set_gamma(ramp)
}

/// A ramp that changes nothing.
#[cfg(any(windows, test))]
fn neutral_ramp() -> GammaRamp {
    std::array::from_fn(|index| (index % 256) as u16 * 257)
}

/// Some drivers return zeros instead of an error. Restoring that would turn the screen black.
#[cfg(any(windows, test))]
fn is_usable(ramp: &GammaRamp) -> bool {
    ramp.as_chunks::<256>()
        .0
        .iter()
        .all(|channel| channel.is_sorted() && channel[255] > channel[0])
}

#[cfg(windows)]
mod imp {
    use super::{is_usable, neutral_ramp, GammaRamp};
    use crate::{Result, WinError};
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex, PoisonError};
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        CreateDCW, DeleteDC, EnumDisplayDevicesW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, HDC,
    };
    use windows::Win32::UI::ColorSystem::{GetDeviceGammaRamp, SetDeviceGammaRamp};

    type DeviceName = [u16; 32];

    /// Ramps that were active before the first change, for example from a colour profile.
    static ORIGINAL: LazyLock<Mutex<HashMap<DeviceName, GammaRamp>>> = LazyLock::new(Mutex::default);

    pub fn set_gamma(ramp: Option<&GammaRamp>) -> Result<()> {
        let mut original = ORIGINAL.lock().unwrap_or_else(PoisonError::into_inner);
        let mut accepted = false;
        for name in displays() {
            let Some(display) = Display::open(&name) else { continue };
            accepted |= match ramp {
                Some(ramp) => {
                    if let (false, Some(current)) = (original.contains_key(&name), display.gamma()) {
                        original.insert(name, current);
                    }
                    display.set_gamma(ramp)
                }
                None => display.set_gamma(&original.remove(&name).unwrap_or_else(neutral_ramp)),
            };
        }
        if accepted {
            Ok(())
        } else {
            Err(WinError::Invalid("no monitor supports a colour temperature".into()))
        }
    }

    /// Device names like `\\.\DISPLAY1` of all monitors in use.
    fn displays() -> Vec<DeviceName> {
        let mut names = Vec::new();
        for index in 0.. {
            let mut device = DISPLAY_DEVICEW {
                cb: size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: `cb` is set, the call only writes into the struct.
            if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), index, &mut device, 0) }.as_bool() {
                break;
            }
            if device.StateFlags.contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) {
                names.push(device.DeviceName);
            }
        }
        names
    }

    struct Display(HDC);

    impl Display {
        fn open(name: &DeviceName) -> Option<Self> {
            let name = PCWSTR(name.as_ptr());
            // SAFETY: Windows terminates device names with NUL.
            let context = unsafe { CreateDCW(name, name, PCWSTR::null(), None) };
            (!context.is_invalid()).then_some(Self(context))
        }

        fn gamma(&self) -> Option<GammaRamp> {
            let mut ramp = [0; 768];
            // SAFETY: the buffer has the fixed size the function writes.
            let read = unsafe { GetDeviceGammaRamp(self.0, ramp.as_mut_ptr().cast()) }.as_bool();
            (read && is_usable(&ramp)).then_some(ramp)
        }

        fn set_gamma(&self, ramp: &GammaRamp) -> bool {
            // SAFETY: the buffer has the fixed size the function reads.
            unsafe { SetDeviceGammaRamp(self.0, ramp.as_ptr().cast()) }.as_bool()
        }
    }

    impl Drop for Display {
        fn drop(&mut self) {
            // SAFETY: created by CreateDCW and not used afterwards.
            let _ = unsafe { DeleteDC(self.0) };
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        #[ignore = "changes the picture for a moment and needs a graphics driver with gamma support"]
        fn the_old_ramp_comes_back() {
            let read = || {
                displays()
                    .iter()
                    .filter_map(|name| Display::open(name)?.gamma())
                    .collect::<Vec<_>>()
            };
            let before = read();
            let warm: GammaRamp = std::array::from_fn(|i| if i < 512 { neutral_ramp()[i] } else { neutral_ramp()[i] / 4 * 3 });
            set_gamma(Some(&warm)).unwrap();
            assert_ne!(read(), before);
            set_gamma(None).unwrap();
            assert_eq!(read(), before);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::GammaRamp;
    use crate::{Result, WinError};

    pub fn set_gamma(_ramp: Option<&GammaRamp>) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_ramp_covers_the_full_range() {
        let ramp = neutral_ramp();
        for channel in ramp.as_chunks::<256>().0 {
            assert_eq!((channel[0], channel[128], channel[255]), (0, 32_896, 65_535));
        }
        assert!(is_usable(&ramp));
    }

    #[test]
    fn broken_ramps_are_not_kept() {
        assert!(!is_usable(&[0; 768]));
        let mut falling = neutral_ramp();
        falling[300] = 65_535;
        assert!(!is_usable(&falling));
    }
}
