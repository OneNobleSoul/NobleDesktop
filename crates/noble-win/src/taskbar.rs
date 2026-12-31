//! Hides the Windows taskbar and reserves screen edges for our dock.
//!
//! Explorer forgets both when it restarts. Its message
//! [`taskbar_created_message`](crate::desktop::taskbar_created_message) is the moment to call
//! [`hide`] and [`appbar_register`] again.

use crate::monitors::{Monitor, Rect};
use crate::Result;
use noble_core::model::DockEdge;

/// Whether the user lets the taskbar hide itself. [`hide`] changes this setting, so it has to
/// be stored before and handed to [`show`] later.
pub fn autohide() -> bool {
    imp::autohide()
}

/// Hides the taskbar on all monitors and gives its space to the apps.
pub fn hide() -> Result<()> {
    imp::hide()
}

/// Shows the taskbar on all monitors again. `autohide` is what [`autohide`] returned before
/// [`hide`]. Fails while Explorer is not running, because the setting cannot be restored then.
pub fn show(autohide: bool) -> Result<()> {
    imp::show(autohide)
}

/// True when a taskbar is shown on any monitor. Explorer shows it again on its own now and
/// then, for example when a new monitor is connected.
pub fn is_visible() -> bool {
    imp::is_visible()
}

/// Reserves a strip at a screen edge, so maximized windows leave it free. Returns the strip
/// that Windows granted next to the taskbar and other app bars. The window itself does not
/// move. Call this again with new values to change the strip.
pub fn appbar_register(hwnd: isize, edge: DockEdge, thickness_px: i32, monitor: &Monitor) -> Result<Rect> {
    imp::appbar_register(hwnd, edge, thickness_px, monitor)
}

/// Gives the reserved strip back. Does nothing for a window that reserved none.
pub fn appbar_unregister(hwnd: isize) {
    imp::appbar_unregister(hwnd);
}

/// Identifies the taskbar of the main monitor. Another value means that Explorer was restarted and
/// forgot the reserved edges. 0 while there is no taskbar.
pub fn id() -> isize {
    imp::id()
}

/// The message a registered window receives when something about the app bars changed.
/// `wParam` 1 asks to call [`appbar_register`] again. 0 outside of Windows.
pub fn appbar_message() -> u32 {
    imp::appbar_message()
}

/// The strip of `area` along one edge.
#[cfg(any(windows, test))]
fn strip(area: Rect, edge: DockEdge, thickness: i32) -> Rect {
    match edge {
        DockEdge::Left => Rect { w: thickness, ..area },
        DockEdge::Right => Rect {
            x: area.right() - thickness,
            w: thickness,
            ..area
        },
        DockEdge::Top => Rect { h: thickness, ..area },
        DockEdge::Bottom => Rect {
            y: area.bottom() - thickness,
            h: thickness,
            ..area
        },
    }
}

/// Refuses strips that would leave no useful room for the apps.
#[cfg(any(windows, test))]
fn check_thickness(area: Rect, edge: DockEdge, thickness: i32) -> Result<()> {
    let available = match edge {
        DockEdge::Left | DockEdge::Right => area.w,
        DockEdge::Top | DockEdge::Bottom => area.h,
    };
    if (1..=available / 2).contains(&thickness) {
        Ok(())
    } else {
        Err(crate::WinError::Invalid(format!(
            "the dock cannot reserve {thickness} of {available} px"
        )))
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{DockEdge, Monitor, Rect, Result};
    use crate::WinError;

    pub fn autohide() -> bool {
        false
    }

    pub fn hide() -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn show(_: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn is_visible() -> bool {
        true
    }

    pub fn appbar_register(_: isize, _: DockEdge, _: i32, _: &Monitor) -> Result<Rect> {
        Err(WinError::Unsupported)
    }

    pub fn appbar_unregister(_: isize) {}

    pub fn id() -> isize {
        0
    }

    pub fn appbar_message() -> u32 {
        0
    }
}

#[cfg(windows)]
mod imp {
    use super::{check_thickness, strip, DockEdge, Monitor, Rect, Result};
    use crate::appwindows::window;
    use crate::WinError;
    use std::iter::successors;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::Shell::{
        SHAppBarMessage, ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETSTATE, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS,
        ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, IsWindowVisible, RegisterWindowMessageW, ShowWindowAsync, SHOW_WINDOW_CMD, SW_HIDE, SW_SHOWNA,
    };

    const PRIMARY: PCWSTR = w!("Shell_TrayWnd");
    const SECONDARY: PCWSTR = w!("Shell_SecondaryTrayWnd");

    pub fn autohide() -> bool {
        send(ABM_GETSTATE, &mut APPBARDATA::default()) as u32 & ABS_AUTOHIDE != 0
    }

    pub fn hide() -> Result<()> {
        // Without this setting an empty strip would remain where the taskbar was.
        if let Some(bar) = bars(PRIMARY).next() {
            set_autohide(bar, true);
        }
        set_visible(all_bars(), SW_HIDE);
        Ok(())
    }

    pub fn show(autohide: bool) -> Result<()> {
        let bar = bars(PRIMARY)
            .next()
            .ok_or_else(|| WinError::Invalid("the taskbar was not found".into()))?;
        set_visible(all_bars(), SW_SHOWNA);
        set_autohide(bar, autohide);
        Ok(())
    }

    pub fn is_visible() -> bool {
        // SAFETY: the function accepts any handle.
        all_bars().any(|bar| unsafe { IsWindowVisible(bar) }.as_bool())
    }

    pub fn appbar_register(hwnd: isize, edge: DockEdge, thickness: i32, monitor: &Monitor) -> Result<Rect> {
        let area = monitor.bounds();
        check_thickness(area, edge, thickness)?;
        let mut data = APPBARDATA {
            hWnd: window(hwnd)?,
            uCallbackMessage: appbar_message(),
            uEdge: edge_code(edge),
            ..Default::default()
        };
        // Fails when the window is registered already, which is fine.
        send(ABM_NEW, &mut data);
        data.rc = strip(area, edge, thickness).into();
        // Windows moves the strip away from other bars, but keeps the outer edge only.
        send(ABM_QUERYPOS, &mut data);
        data.rc = strip(data.rc.into(), edge, thickness).into();
        if send(ABM_SETPOS, &mut data) == 0 {
            return Err(WinError::Invalid("Windows did not reserve the screen edge".into()));
        }
        Ok(data.rc.into())
    }

    pub fn appbar_unregister(hwnd: isize) {
        send(
            ABM_REMOVE,
            &mut APPBARDATA {
                hWnd: HWND(hwnd as *mut _),
                ..Default::default()
            },
        );
    }

    pub fn id() -> isize {
        bars(PRIMARY).next().map_or(0, |bar| bar.0 as isize)
    }

    pub fn appbar_message() -> u32 {
        // SAFETY: the name is a static, NUL terminated string.
        unsafe { RegisterWindowMessageW(w!("NobleDesktop.AppBar")) }
    }

    fn edge_code(edge: DockEdge) -> u32 {
        match edge {
            DockEdge::Left => ABE_LEFT,
            DockEdge::Top => ABE_TOP,
            DockEdge::Right => ABE_RIGHT,
            DockEdge::Bottom => ABE_BOTTOM,
        }
    }

    fn set_autohide(taskbar: HWND, on: bool) {
        let state = if on { ABS_AUTOHIDE } else { ABS_ALWAYSONTOP };
        send(
            ABM_SETSTATE,
            &mut APPBARDATA {
                hWnd: taskbar,
                lParam: LPARAM(state as isize),
                ..Default::default()
            },
        );
    }

    fn send(message: u32, data: &mut APPBARDATA) -> usize {
        data.cbSize = size_of::<APPBARDATA>() as u32;
        // SAFETY: `cbSize` announces the size of the structure, the pointer is valid.
        unsafe { SHAppBarMessage(message, data) }
    }

    /// Does not wait for Explorer, so a hung Explorer cannot block us.
    fn set_visible(bars: impl Iterator<Item = HWND>, how: SHOW_WINDOW_CMD) {
        for bar in bars {
            // SAFETY: the function accepts any handle.
            let _ = unsafe { ShowWindowAsync(bar, how) };
        }
    }

    /// Looks the windows up every time, because Explorer creates new ones when it restarts.
    fn all_bars() -> impl Iterator<Item = HWND> {
        bars(PRIMARY).chain(bars(SECONDARY))
    }

    fn bars(class: PCWSTR) -> impl Iterator<Item = HWND> {
        // SAFETY: only called with the static class names above. A stale handle ends the search.
        let next = move |after: Option<HWND>| unsafe { FindWindowExW(None, after, class, None) }.ok();
        successors(next(None), move |previous| next(Some(*previous))).take(64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::appwindows::testing::{desktop_lock, pump, TestWindow};
        use crate::monitors;
        use windows::Win32::UI::WindowsAndMessaging::WS_POPUP;

        fn is_shown(window: &TestWindow) -> bool {
            // SAFETY: the function accepts any handle.
            unsafe { IsWindowVisible(window.0) }.as_bool()
        }

        #[test]
        fn all_bars_are_found_and_hidden() {
            let _desktop = desktop_lock();
            let area = Rect::new(0, 700, 800, 40);
            let ours = [
                TestWindow::new("Shell_TrayWnd", "", area, WS_POPUP),
                TestWindow::new("Shell_SecondaryTrayWnd", "", area, WS_POPUP),
                TestWindow::new("Shell_SecondaryTrayWnd", "", area, WS_POPUP),
            ];
            let found: Vec<HWND> = all_bars().collect();
            assert!(ours.iter().all(|bar| found.contains(&bar.0)));
            assert!(is_visible());

            // Only our own bars, so the test leaves a real taskbar alone.
            set_visible(ours.iter().map(|bar| bar.0), SW_HIDE);
            pump();
            assert!(!ours.iter().any(is_shown));
            set_visible(ours.iter().map(|bar| bar.0), SW_SHOWNA);
            pump();
            assert!(ours.iter().all(is_shown));
        }

        #[test]
        #[ignore = "hides the real taskbar for a moment"]
        fn hides_and_shows_the_real_taskbar() {
            let _desktop = desktop_lock();
            let bar = TestWindow::new("Shell_TrayWnd", "", Rect::new(0, 700, 800, 40), WS_POPUP);
            let before = autohide();
            hide().unwrap();
            pump();
            assert!(!is_shown(&bar));
            show(before).unwrap();
            pump();
            assert!(is_shown(&bar) && is_visible());
        }

        #[test]
        fn refuses_bad_values() {
            let monitor = monitors::list().remove(0);
            assert!(appbar_register(0, DockEdge::Bottom, 64, &monitor).is_err());
            let window = TestWindow::new("NobleDock", "Dock", Rect::new(0, 0, 100, 64), WS_POPUP);
            assert!(appbar_register(window.id(), DockEdge::Bottom, 0, &monitor).is_err());
            assert!(appbar_register(window.id(), DockEdge::Bottom, monitor.height, &monitor).is_err());
        }

        #[test]
        fn strips_are_granted_at_every_edge() {
            let _desktop = desktop_lock();
            let monitor = monitors::list().remove(0);
            let window = TestWindow::new("NobleDock", "Dock", Rect::new(0, 0, 100, 64), WS_POPUP);
            for edge in [DockEdge::Bottom, DockEdge::Left, DockEdge::Right, DockEdge::Top] {
                let granted = appbar_register(window.id(), edge, 64, &monitor).unwrap();
                assert!(monitor.bounds().contains(&granted), "{edge:?} {granted:?}");
                let thickness = if matches!(edge, DockEdge::Left | DockEdge::Right) {
                    granted.w
                } else {
                    granted.h
                };
                assert_eq!(thickness, 64);
            }
            appbar_unregister(window.id());
            appbar_unregister(window.id());
        }

        #[test]
        fn two_docks_do_not_overlap() {
            let _desktop = desktop_lock();
            let monitor = monitors::list().remove(0);
            let docks = [(); 2].map(|()| TestWindow::new("NobleDock", "Dock", Rect::new(0, 0, 100, 64), WS_POPUP));
            let first = appbar_register(docks[0].id(), DockEdge::Left, 50, &monitor).unwrap();
            let second = appbar_register(docks[1].id(), DockEdge::Left, 30, &monitor).unwrap();
            assert_eq!((second.x, second.w), (first.right(), 30));
            docks.iter().for_each(|dock| appbar_unregister(dock.id()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect::new(-1920, 100, 1920, 1080);

    #[test]
    fn strips_touch_their_edge() {
        assert_eq!(strip(AREA, DockEdge::Bottom, 64), Rect::new(-1920, 1116, 1920, 64));
        assert_eq!(strip(AREA, DockEdge::Top, 64), Rect::new(-1920, 100, 1920, 64));
        assert_eq!(strip(AREA, DockEdge::Left, 64), Rect::new(-1920, 100, 64, 1080));
        assert_eq!(strip(AREA, DockEdge::Right, 64), Rect::new(-64, 100, 64, 1080));
    }

    #[test]
    fn a_strip_takes_at_most_half_of_the_monitor() {
        assert!(check_thickness(AREA, DockEdge::Bottom, 540).is_ok());
        assert!(check_thickness(AREA, DockEdge::Bottom, 541).is_err());
        assert!(check_thickness(AREA, DockEdge::Left, 960).is_ok());
        assert!(check_thickness(AREA, DockEdge::Left, 0).is_err());
        assert!(check_thickness(AREA, DockEdge::Left, -5).is_err());
    }
}
