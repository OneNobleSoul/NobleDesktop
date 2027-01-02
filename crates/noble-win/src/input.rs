//! Pointer position, idle time and held keys.

use std::time::Duration;

/// Pointer position in physical pixels of the virtual screen. `(0, 0)` while the secure
/// desktop (UAC, lock screen) is active, because Windows hides the pointer from us then.
pub fn cursor_pos() -> (i32, i32) {
    imp::cursor_pos()
}

/// Milliseconds since the last mouse or keyboard input of the user.
pub fn idle_ms() -> u64 {
    imp::idle_ms()
}

/// The Enter key for [`wait_until_released`].
pub const ENTER: u16 = 0x0D;

/// Waits until the user lets go of a key, such as the one that started this. False when it is still held after
/// `limit`.
pub fn wait_until_released(key: u16, limit: Duration) -> bool {
    imp::wait_until_released(key, limit)
}

/// Both values are 32 bit tick counts that start again at zero every 49.7 days. Input that
/// arrives between the two queries can also make `last` slightly newer than `now`.
#[cfg(any(windows, test))]
fn elapsed(now: u32, last: u32) -> u64 {
    const NEWER: u32 = u32::MAX - 60_000;
    match now.wrapping_sub(last) {
        NEWER.. => 0,
        diff => u64::from(diff),
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn cursor_pos() -> (i32, i32) {
        (0, 0)
    }

    pub fn idle_ms() -> u64 {
        0
    }

    pub fn wait_until_released(_: u16, _: std::time::Duration) -> bool {
        true
    }
}

#[cfg(windows)]
mod imp {
    use crate::appwindows::is_down;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::POINT;
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    pub fn cursor_pos() -> (i32, i32) {
        let mut point = POINT::default();
        // SAFETY: the pointer is valid for the duration of the call.
        match unsafe { GetCursorPos(&mut point) } {
            Ok(()) => (point.x, point.y),
            Err(_) => (0, 0),
        }
    }

    pub fn idle_ms() -> u64 {
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // SAFETY: `cbSize` announces the size of the structure, the pointer is valid.
        if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
            return 0;
        }
        // SAFETY: takes no arguments.
        super::elapsed(unsafe { GetTickCount() }, info.dwTime)
    }

    pub fn wait_until_released(key: u16, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        while is_down(key) {
            if Instant::now() > end {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_survives_the_tick_wrap() {
        assert_eq!(elapsed(5_000, 1_000), 4_000);
        assert_eq!(elapsed(500, u32::MAX - 499), 1_000);
        assert_eq!(elapsed(1_000, 1_005), 0);
    }

    #[cfg(windows)]
    #[test]
    fn reports_a_position_on_the_virtual_screen() {
        use crate::appwindows::testing::{desktop_lock, wait_until};
        use windows::Win32::UI::WindowsAndMessaging::SetCursorPos;
        let _desktop = desktop_lock();
        let before = cursor_pos();
        // Real mouse movements can interfere, so one success is enough.
        assert!(wait_until(|| {
            // SAFETY: takes plain numbers.
            unsafe { SetCursorPos(120, 90) }.unwrap();
            cursor_pos() == (120, 90)
        }));
        // SAFETY: as above.
        unsafe { SetCursorPos(before.0, before.1) }.unwrap();
        assert!(idle_ms() < 7 * 24 * 60 * 60 * 1000);
    }

    #[cfg(windows)]
    #[test]
    fn a_key_that_is_up_is_not_waited_for() {
        let start = std::time::Instant::now();
        assert!(wait_until_released(ENTER, Duration::from_secs(5)));
        assert!(start.elapsed() < Duration::from_secs(1));
    }
}
