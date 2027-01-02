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

/// Hides the taskbar on all monitors and gives its space to the apps. It stays hidden while
/// [`shell_events::watch`](crate::shell_events::watch) runs, otherwise Explorer may show it again.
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

/// Lets a hidden taskbar slide out. [`hide`] ends this again. Returns true when it covers the apps
/// and false when Windows did not play along, so that the apps had to make room for it. Takes up to
/// three seconds, so call it from a background thread.
pub fn reveal() -> Result<bool> {
    imp::reveal()
}

/// What the pointer does with the taskbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contact {
    None,
    /// It is on a taskbar, its hidden icons, or a menu or panel of Windows.
    Over,
    /// A button is pressed on a taskbar or its hidden icons. That may open a menu of another
    /// program, which nobody can recognise.
    Press,
}

pub fn contact() -> Contact {
    imp::contact()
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

/// Like [`appbar_unregister`] for windows that are gone because their program has crashed. Explorer keeps their
/// strips until it has a reason to look.
pub fn appbar_clear(dead: &[isize]) {
    imp::appbar_clear(dead);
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

/// A taskbar that hid itself leaves only a thin line on the screen.
#[cfg(any(windows, test))]
fn is_exposed(bar: Rect, monitor: Rect) -> bool {
    let shown = |start: i32, end: i32, from: i32, to: i32| i64::from((end.min(to) - start.max(from)).max(0));
    let area = shown(bar.x, bar.right(), monitor.x, monitor.right()) * shown(bar.y, bar.bottom(), monitor.y, monitor.bottom());
    area * 2 > i64::from(bar.w) * i64::from(bar.h)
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
    use super::{Contact, DockEdge, Monitor, Rect, Result};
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

    pub fn reveal() -> Result<bool> {
        Err(WinError::Unsupported)
    }

    pub fn contact() -> Contact {
        Contact::None
    }

    pub fn appbar_register(_: isize, _: DockEdge, _: i32, _: &Monitor) -> Result<Rect> {
        Err(WinError::Unsupported)
    }

    pub fn appbar_unregister(_: isize) {}

    pub fn appbar_clear(_: &[isize]) {}

    pub fn id() -> isize {
        0
    }

    pub fn appbar_message() -> u32 {
        0
    }
}

#[cfg(windows)]
pub(crate) use imp::{process, was_shown};

#[cfg(all(windows, test))]
pub(crate) use imp::keep_hidden_in_test;

#[cfg(windows)]
mod imp {
    use super::{check_thickness, is_exposed, strip, Contact, DockEdge, Monitor, Rect, Result};
    use crate::appwindows::{bring_to_front, class_name, focus_tray, process_id, window};
    use crate::desktop::is_button_down;
    use crate::{monitors, WinError};
    use std::iter::successors;
    use std::sync::{Mutex, MutexGuard, PoisonError};
    use std::time::{Duration, Instant};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
    use windows::Win32::UI::Shell::{
        SHAppBarMessage, ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETSTATE, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS,
        ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, FindWindowExW, GetAncestor, GetCursorPos, GetWindowRect, IsWindowVisible, RegisterWindowMessageW,
        ShowWindowAsync, WindowFromPoint, GA_ROOT, SHOW_WINDOW_CMD, SW_HIDE, SW_SHOWNA, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    const PRIMARY: PCWSTR = w!("Shell_TrayWnd");
    const SECONDARY: PCWSTR = w!("Shell_SecondaryTrayWnd");

    /// The taskbar has to stay away, whatever Explorer does. Locked while it is hidden once more, so
    /// that cannot come after somebody has shown it on purpose.
    static KEEP_HIDDEN: Mutex<bool> = Mutex::new(false);

    fn keep_hidden() -> MutexGuard<'static, bool> {
        KEEP_HIDDEN.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The taskbars, and the hidden icons of Windows 10 and 11.
    const BARS: [&str; 4] = [
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "NotifyIconOverflowWindow",
        "TopLevelWindowForOverflowXamlIsland",
    ];

    /// What opens from there: classic menus, the menus of Windows 11, its quick settings, start menu
    /// and calendar, and the previews of open windows. Store apps have a frame of another class.
    const MENUS: [&str; 6] = [
        "#32768",
        "Xaml_WindowedPopupClass",
        "ControlCenterWindow",
        "Windows.UI.Core.CoreWindow",
        "TaskListThumbnailWnd",
        "XamlExplorerHostIslandWindow",
    ];

    pub fn autohide() -> bool {
        send(ABM_GETSTATE, &mut APPBARDATA::default()) as u32 & ABS_AUTOHIDE != 0
    }

    pub fn hide() -> Result<()> {
        *keep_hidden() = true;
        crate::shell_events::look_for_explorer();
        // Without this setting an empty strip would remain where the taskbar was. Explorer shows the
        // taskbar once more when it changes.
        if let Some(bar) = bars(PRIMARY).next().filter(|_| !autohide()) {
            set_autohide(bar, true);
        }
        set_visible(all_bars(), SW_HIDE);
        Ok(())
    }

    pub fn show(autohide: bool) -> Result<()> {
        *keep_hidden() = false;
        let bar = primary()?;
        set_visible(all_bars(), SW_SHOWNA);
        set_autohide(bar, autohide);
        Ok(())
    }

    pub fn reveal() -> Result<bool> {
        *keep_hidden() = false;
        let bar = primary()?;
        set_visible(all_bars(), SW_SHOWNA);
        // Explorer shows it a moment later, and a hidden window cannot take the focus.
        for _ in 0..10 {
            // SAFETY: the function accepts any handle.
            if unsafe { IsWindowVisible(bar) }.as_bool() {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        // It slides out for the keyboard focus, and away again without it.
        bring_to_front(bar);
        if slides_out(bar) {
            return Ok(true);
        }
        focus_tray();
        let covers = slides_out(bar);
        if !covers {
            set_autohide(bar, false);
        }
        Ok(covers)
    }

    /// Waits for the animation. A bar that is on its way out would still be seen at the beginning.
    fn slides_out(bar: HWND) -> bool {
        let end = Instant::now() + Duration::from_millis(1500);
        std::thread::sleep(Duration::from_millis(600));
        while !on_screen(bar) {
            if Instant::now() > end {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        true
    }

    fn on_screen(bar: HWND) -> bool {
        let mut rect = RECT::default();
        // SAFETY: the pointer is valid, the function accepts any handle.
        if unsafe { GetWindowRect(bar, &mut rect) }.is_err() {
            return false;
        }
        monitors::list().iter().any(|monitor| is_exposed(rect.into(), monitor.bounds()))
    }

    pub fn contact() -> Contact {
        let mut point = POINT::default();
        // SAFETY: the pointer is valid, the other functions accept any handle.
        let window = unsafe {
            if GetCursorPos(&mut point).is_err() {
                return Contact::None;
            }
            GetAncestor(WindowFromPoint(point), GA_ROOT)
        };
        let class = class_name(window);
        if BARS.contains(&class.as_str()) && is_button_down() {
            Contact::Press
        } else if BARS.iter().chain(&MENUS).any(|part| *part == class) {
            Contact::Over
        } else {
            Contact::None
        }
    }

    fn primary() -> Result<HWND> {
        bars(PRIMARY)
            .next()
            .ok_or_else(|| WinError::Invalid("the taskbar was not found".into()))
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

    pub fn appbar_clear(dead: &[isize]) {
        let free = || -> Vec<Rect> { monitors::list().iter().map(Monitor::work_area).collect() };
        let before = free();
        dead.iter().for_each(|hwnd| appbar_unregister(*hwnd));
        if free() == before {
            shake();
        }
    }

    /// Explorer drops bars without a window when it tells the others about a change, but it has counted the free
    /// space before that. So it needs a second change, and it counts each monitor on its own.
    fn shake() {
        // SAFETY: `STATIC` is a class of Windows itself, no pointers are passed on.
        let window = unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), None, WS_POPUP, 0, 0, 0, 0, None, None, None, None) };
        let Ok(window) = window else { return };
        for monitor in monitors::list() {
            let _ = appbar_register(window.0 as isize, DockEdge::Top, 1, &monitor);
        }
        appbar_unregister(window.0 as isize);
        // SAFETY: we created the window on this thread and nobody else destroys it.
        let _ = unsafe { DestroyWindow(window) };
    }

    /// The process of Explorer that owns the taskbar, 0 while there is none.
    pub(crate) fn process() -> u32 {
        bars(PRIMARY).next().map_or(0, process_id)
    }

    /// Explorer has shown one of its windows.
    pub(crate) fn was_shown(window: HWND) {
        let keep = keep_hidden();
        if *keep && BARS[..2].contains(&class_name(window).as_str()) {
            set_visible(std::iter::once(window), SW_HIDE);
        }
    }

    #[cfg(test)]
    pub(crate) fn keep_hidden_in_test() -> impl Drop {
        struct Kept;
        impl Drop for Kept {
            fn drop(&mut self) {
                *keep_hidden() = false;
            }
        }
        *keep_hidden() = true;
        Kept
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
        use crate::appwindows::testing::{desktop_lock, pump, wait_until, TestWindow};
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
        #[ignore = "hides the real taskbar for a moment"]
        fn the_hidden_taskbar_slides_out() {
            let _desktop = desktop_lock();
            let before = autohide();
            hide().unwrap();
            std::thread::sleep(Duration::from_secs(1));
            let result = reveal();
            let (shown, kept_autohide) = (primary().is_ok_and(on_screen), autohide());
            show(before).unwrap();
            println!("covers the apps: {kept_autohide}, pointer: {:?}", contact());
            assert_eq!(result.unwrap(), kept_autohide);
            assert!(shown);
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

        #[test]
        fn a_dock_that_died_gives_its_strip_back() {
            let _desktop = desktop_lock();
            let monitor = monitors::list().remove(0);
            let window = || TestWindow::new("NobleDock", "Dock", Rect::new(0, 0, 100, 64), WS_POPUP);
            let free = || monitors::list().remove(0).work_area();
            let before = free();
            let dead = window();
            let id = dead.id();
            let first = appbar_register(id, DockEdge::Left, 50, &monitor).unwrap();
            drop(dead);
            appbar_clear(&[id]);
            assert!(wait_until(|| free() == before), "{:?}", free());
            let next = window();
            assert_eq!(appbar_register(next.id(), DockEdge::Left, 50, &monitor).unwrap(), first);
            appbar_unregister(next.id());
        }

        #[test]
        fn a_second_change_is_harmless() {
            let _desktop = desktop_lock();
            let free = || monitors::list().remove(0).work_area();
            let before = free();
            shake();
            assert!(wait_until(|| free() == before), "{:?}", free());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect::new(-1920, 100, 1920, 1080);

    #[test]
    fn a_taskbar_that_slid_away_is_not_exposed() {
        let bar = |y| Rect::new(-1920, y, 1920, 48);
        assert!(is_exposed(bar(1132), AREA));
        assert!(is_exposed(bar(1150), AREA), "still moving, but mostly there");
        assert!(!is_exposed(bar(1178), AREA), "two pixels are left");
        assert!(!is_exposed(bar(2000), AREA));
        assert!(!is_exposed(Rect::new(-3000, 100, 48, 1080), AREA), "left of the monitor");
        assert!(!is_exposed(Rect::new(0, 0, 0, 0), AREA));
    }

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
