//! Places our windows on the desktop: behind the icons, directly above them or on top of
//! everything.
//!
//! Windows has no official way to draw behind the desktop icons. Every wallpaper app uses the
//! undocumented message `0x052C`, which makes Explorer split the desktop in layers. There are
//! two results, and [`attach_wallpaper`] supports both:
//!
//! ```text
//! Windows 10 to 11 23H2                   Windows 11 24H2 and newer
//! WorkerW                                 Progman (has no picture of its own)
//!   SHELLDLL_DefView    the icons           SHELLDLL_DefView    the icons
//! WorkerW               our parent          our window          has to be layered
//! Progman                                   WorkerW             draws the static wallpaper
//! ```
//!
//! All windows passed in here have to belong to the calling thread. The manifest of the app has
//! to list Windows 10 as supported, because child windows cannot be layered otherwise.
//!
//! Explorer destroys our windows together with its own when it restarts. Check [`is_attached`]
//! and [`is_desk_window`] when [`taskbar_created_message`] arrives, and create them again.

use crate::monitors::Rect;
use crate::Result;

/// Puts a window behind the desktop icons, or moves it when it is already there.
/// `area` is the monitor in physical pixels.
pub fn attach_wallpaper(hwnd: isize, area: &Rect) -> Result<()> {
    imp::attach_wallpaper(hwnd, area)
}

/// Turns the wallpaper back into a hidden top-level window and shows the static wallpaper.
pub fn detach_wallpaper(hwnd: isize) -> Result<()> {
    imp::detach_wallpaper(hwnd)
}

/// False when the window is not or no longer drawn directly behind the icons, for example
/// after Explorer restarted or rebuilt the desktop, or when it was not ready yet. Call
/// [`attach_wallpaper`] again then.
pub fn is_attached(hwnd: isize) -> bool {
    imp::is_attached(hwnd)
}

/// Makes Windows draw its own wallpaper again, which removes the last frame of ours.
pub fn refresh_static_wallpaper() -> Result<()> {
    imp::refresh_static_wallpaper()
}

/// Puts a window above the icons and below all apps, without a taskbar button. It belongs to
/// the desktop, so it stays visible when Win+D brings the desktop to the front.
///
/// The desktop is rebuilt by the first [`attach_wallpaper`], so call this after it.
pub fn make_desk_window(hwnd: isize, area: &Rect) -> Result<()> {
    imp::make_desk_window(hwnd, area)
}

/// Moves a window of the desktop that may lie in front of a program, and leaves it there.
pub fn move_desk_window(hwnd: isize, area: &Rect) -> Result<()> {
    imp::move_desk_window(hwnd, area)
}

/// Puts a window above all others without touching its place, its styles or the focus. Call
/// [`make_desk_window`] to send one of the desktop back.
pub fn bring_forward(hwnd: isize) -> Result<()> {
    imp::bring_forward(hwnd)
}

/// Puts a window in front of the programs once, without the focus. Any of them comes in front of it again as
/// soon as the user turns to it.
pub fn lift(hwnd: isize) -> Result<()> {
    imp::lift(hwnd)
}

/// False when the window does not or no longer belong to the current desktop. Call
/// [`make_desk_window`] again then.
pub fn is_desk_window(hwnd: isize) -> bool {
    imp::is_desk_window(hwnd)
}

/// Puts a window above everything else. It never takes the focus and lets clicks through
/// until [`set_click_through`] says otherwise. Without `show` a hidden window stays hidden.
pub fn make_overlay_window(hwnd: isize, area: &Rect, show: bool) -> Result<()> {
    imp::make_overlay_window(hwnd, area, show)
}

/// Marks a window as part of the desktop: not in Alt+Tab and without a taskbar button. In
/// contrast to the layers above it can take the focus.
pub fn make_panel(hwnd: isize) -> Result<()> {
    imp::make_panel(hwnd)
}

/// Shows or hides a window without focus and without touching anything else. The window
/// library writes its own idea of all styles whenever it shows a window, which would undo
/// everything the functions above have set.
pub fn set_visible(hwnd: isize, on: bool) -> Result<()> {
    imp::set_visible(hwnd, on)
}

/// True while a mouse button is held down, for example during a drag.
pub fn is_button_down() -> bool {
    imp::is_button_down()
}

/// False once Windows has destroyed the window.
pub fn exists(hwnd: isize) -> bool {
    imp::exists(hwnd)
}

/// False while a window is hidden, for example above a fullscreen app.
pub fn is_visible(hwnd: isize) -> bool {
    imp::is_visible(hwnd)
}

/// Gives the keyboard focus to one of our windows.
pub fn focus(hwnd: isize) -> Result<()> {
    imp::focus(hwnd)
}

/// Inner area of a window on the screen in physical pixels and its scale. Does not wait for
/// the thread of the window, so it is cheap enough to follow the mouse.
pub fn client_area(hwnd: isize) -> Option<(Rect, f64)> {
    imp::client_area(hwnd)
}

/// Decides whether the mouse reaches the window or what is behind it. A window that is left out of captures
/// stays that way.
pub fn set_click_through(hwnd: isize, on: bool) -> Result<()> {
    imp::set_click_through(hwnd, on)
}

/// Whether the icons of Windows are on the desktop. False while Explorer is not running.
pub fn icons_visible() -> bool {
    imp::icons_visible()
}

/// Hides or shows the icons of Windows until Explorer builds its desktop anew. The switch in the
/// menu of the desktop stays as it is: icons the user has switched off there are not shown.
pub fn set_icons_visible(on: bool) -> Result<()> {
    imp::set_icons_visible(on)
}

/// Explorer sends this message to all top-level windows after it (re)started. 0 outside of
/// Windows.
pub fn taskbar_created_message() -> u32 {
    imp::taskbar_created_message()
}

#[cfg(not(windows))]
mod imp {
    use super::{Rect, Result};
    use crate::WinError;

    pub fn attach_wallpaper(_: isize, _: &Rect) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn detach_wallpaper(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn is_attached(_: isize) -> bool {
        false
    }

    pub fn refresh_static_wallpaper() -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn make_desk_window(_: isize, _: &Rect) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn move_desk_window(_: isize, _: &Rect) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn bring_forward(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn lift(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn is_desk_window(_: isize) -> bool {
        false
    }

    pub fn make_overlay_window(_: isize, _: &Rect, _: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn make_panel(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn set_visible(_: isize, _: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn is_button_down() -> bool {
        false
    }

    pub fn exists(_: isize) -> bool {
        false
    }

    pub fn is_visible(_: isize) -> bool {
        true
    }

    pub fn focus(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn client_area(_: isize) -> Option<(Rect, f64)> {
        None
    }

    pub fn set_click_through(_: isize, _: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn icons_visible() -> bool {
        false
    }

    pub fn set_icons_visible(_: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn taskbar_created_message() -> u32 {
        0
    }
}

#[cfg(windows)]
pub(crate) use imp::{change_ex_style, make_opaque_layer};

#[cfg(windows)]
mod imp {
    use super::{Rect, Result};
    use crate::appwindows::{bring_to_front, ex_style, process_id, window};
    use crate::{screen, WinError};
    use std::iter::successors;
    use std::thread::sleep;
    use std::time::Duration;
    use windows::core::{w, Error, PCWSTR};
    use windows::Win32::Foundation::{SetLastError, COLORREF, ERROR_SUCCESS, HWND, LPARAM, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::MapWindowPoints;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, GetAncestor, GetClientRect, GetWindow, GetWindowLongPtrW, IsWindowVisible, RegisterWindowMessageW,
        SendMessageTimeoutW, SetLayeredWindowAttributes, SetParent, SetWindowLongPtrW, SetWindowPos, ShowWindow, ShowWindowAsync,
        SystemParametersInfoW, GA_PARENT, GWLP_HWNDPARENT, GWL_EXSTYLE, GWL_STYLE, GW_CHILD, GW_HWNDNEXT, GW_OWNER, HWND_BOTTOM,
        HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST, LWA_ALPHA, SET_WINDOW_POS_FLAGS, SMTO_ABORTIFHUNG, SPI_SETDESKWALLPAPER, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNA,
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WINDOW_EX_STYLE, WINDOW_LONG_PTR_INDEX, WINDOW_STYLE, WS_CAPTION, WS_CHILD, WS_EX_APPWINDOW,
        WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
        WS_THICKFRAME, WS_VISIBLE,
    };

    const PROGMAN: PCWSTR = w!("Progman");
    const WORKER: PCWSTR = w!("WorkerW");
    const ICONS: PCWSTR = w!("SHELLDLL_DefView");
    /// Inside of `ICONS`. Without it the empty desktop still takes clicks and shows its menu.
    const ICON_LIST: PCWSTR = w!("SysListView32");
    const SPLIT_DESKTOP: u32 = 0x052C;
    const IN_PLACE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(SWP_NOACTIVATE.0 | SWP_FRAMECHANGED.0);
    const SHOW_IN_PLACE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(IN_PLACE.0 | SWP_SHOWWINDOW.0);
    /// Only layered windows pass clicks on to other processes. Such a window gets no opacity,
    /// because the web view draws past the surface the opacity belongs to.
    const CLICK_THROUGH: WINDOW_EX_STYLE = WINDOW_EX_STYLE(WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0);
    const ONLY_ORDER: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(SWP_NOACTIVATE.0 | SWP_NOMOVE.0 | SWP_NOSIZE.0);

    /// Where the desktop icons live and what belongs behind them.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Desktop {
        /// Up to Windows 11 23H2: an empty top-level window right behind the icons.
        Split { icon_host: HWND, worker: HWND },
        /// Windows 11 24H2 and newer: everything is a child of Progman.
        Raised { progman: HWND, icons: HWND },
    }

    impl Desktop {
        /// The window that becomes the parent of our wallpaper.
        fn wallpaper_parent(self) -> HWND {
            match self {
                Self::Split { worker, .. } => worker,
                Self::Raised { progman, .. } => progman,
            }
        }
    }

    pub fn attach_wallpaper(hwnd: isize, area: &Rect) -> Result<()> {
        let window = window(hwnd)?;
        let progman = progman().ok_or_else(no_desktop)?;
        place_behind_icons(window, split(progman)?, area)
    }

    pub fn detach_wallpaper(hwnd: isize) -> Result<()> {
        let window = window(hwnd)?;
        // SAFETY: the function accepts any handle. Hiding first avoids a flash on top of the apps.
        let _ = unsafe { ShowWindow(window, SW_HIDE) };
        if style(window).contains(WS_CHILD) {
            // SAFETY: `None` makes it a top-level window again.
            unsafe { SetParent(window, None) }.map_err(WinError::api("SetParent"))?;
            change_style(window, |style| (style & !WS_CHILD) | WS_POPUP)?;
        }
        refresh_static_wallpaper()
    }

    pub fn is_attached(hwnd: isize) -> bool {
        match (window(hwnd), progman().and_then(current)) {
            (Ok(window), Some(desktop)) => is_behind_icons(window, desktop),
            _ => false,
        }
    }

    pub fn refresh_static_wallpaper() -> Result<()> {
        // On the raised desktop nothing of ours remains, and this call would rebuild the desktop.
        if matches!(progman().and_then(current), Some(Desktop::Raised { .. })) {
            return Ok(());
        }
        let keep_registry = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
        // SAFETY: without a path Windows loads the wallpaper it already knows.
        unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, keep_registry) }.map_err(WinError::api("SystemParametersInfoW"))
    }

    pub fn make_desk_window(hwnd: isize, area: &Rect) -> Result<()> {
        make_desk_window_of(window(hwnd)?, progman().and_then(icon_host), area)
    }

    pub fn move_desk_window(hwnd: isize, area: &Rect) -> Result<()> {
        set_position(window(hwnd)?, HWND_TOP, area, SHOW_IN_PLACE | SWP_NOZORDER)
    }

    pub fn bring_forward(hwnd: isize) -> Result<()> {
        // The desktop owns the window and must not come along.
        set_position(window(hwnd)?, HWND_TOPMOST, &Rect::new(0, 0, 0, 0), ONLY_ORDER | SWP_NOOWNERZORDER)
    }

    pub fn lift(hwnd: isize) -> Result<()> {
        // Windows refuses a place in front of the active program, except on the way back from above all others.
        bring_forward(hwnd)?;
        set_position(window(hwnd)?, HWND_NOTOPMOST, &Rect::default(), ONLY_ORDER | SWP_NOOWNERZORDER)
    }

    pub fn is_desk_window(hwnd: isize) -> bool {
        match (window(hwnd), progman().and_then(icon_host)) {
            (Ok(window), Some(host)) => owner(window) == Some(host),
            (Ok(_), None) => true,
            _ => false,
        }
    }

    pub fn make_overlay_window(hwnd: isize, area: &Rect, show: bool) -> Result<()> {
        let window = window(hwnd)?;
        change_ex_style(window, |style| helper_style(style) | CLICK_THROUGH)?;
        set_position(window, HWND_TOPMOST, area, if show { SHOW_IN_PLACE } else { IN_PLACE })
    }

    pub fn make_panel(hwnd: isize) -> Result<()> {
        change_ex_style(window(hwnd)?, |style| (style & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW)
    }

    pub fn set_visible(hwnd: isize, on: bool) -> Result<()> {
        // The result only tells whether the window was visible before.
        // SAFETY: the function accepts any handle. It posts the change to the thread of the window.
        let _ = unsafe { ShowWindowAsync(window(hwnd)?, if on { SW_SHOWNA } else { SW_HIDE }) };
        Ok(())
    }

    pub fn is_button_down() -> bool {
        // SAFETY: takes a plain number. The top bit tells whether the button is down.
        [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON]
            .into_iter()
            .any(|button| unsafe { GetAsyncKeyState(i32::from(button.0)) } < 0)
    }

    pub fn exists(hwnd: isize) -> bool {
        window(hwnd).is_ok()
    }

    pub fn is_visible(hwnd: isize) -> bool {
        // SAFETY: the function accepts any handle.
        window(hwnd).is_ok_and(|window| unsafe { IsWindowVisible(window) }.as_bool())
    }

    pub fn focus(hwnd: isize) -> Result<()> {
        if bring_to_front(window(hwnd)?) {
            Ok(())
        } else {
            Err(WinError::Invalid("Windows did not allow the focus change".into()))
        }
    }

    pub fn client_area(hwnd: isize) -> Option<(Rect, f64)> {
        let window = window(hwnd).ok()?;
        let mut client = RECT::default();
        // SAFETY: the pointer is valid for the duration of the call.
        unsafe { GetClientRect(window, &mut client) }.ok()?;
        let mut origin = [POINT::default()];
        // SAFETY: the slice is valid for the duration of the call.
        unsafe { MapWindowPoints(Some(window), None, &mut origin) };
        // SAFETY: the function accepts any handle and returns 0 for a stale one.
        let dpi = unsafe { GetDpiForWindow(window) };
        let area = Rect::new(origin[0].x, origin[0].y, client.right, client.bottom);
        (dpi > 0).then(|| (area, f64::from(dpi) / 96.0))
    }

    pub fn set_click_through(hwnd: isize, on: bool) -> Result<()> {
        // Where Windows only leaves out layered windows, the window has to stay one.
        let keeps_layer = !on && !screen::is_hiding_proven() && screen::is_hidden_from_capture(hwnd);
        change_ex_style(window(hwnd)?, |style| match on {
            true => style | CLICK_THROUGH,
            false if keeps_layer => style & !WS_EX_TRANSPARENT,
            false => style & !CLICK_THROUGH,
        })
    }

    pub fn icons_visible() -> bool {
        icon_list().is_some_and(|list| style(list).contains(WS_VISIBLE))
    }

    pub fn set_icons_visible(on: bool) -> Result<()> {
        if on && icons_switched_off() {
            return Ok(());
        }
        match icon_list() {
            Some(list) => set_visible(list.0 as isize, on),
            // A new desktop of Explorer comes with its icons.
            None if on => Ok(()),
            None => Err(no_desktop()),
        }
    }

    /// The user has switched the icons off in the menu of the desktop.
    fn icons_switched_off() -> bool {
        windows_registry::CURRENT_USER
            .open(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced")
            .and_then(|key| key.get_u32("HideIcons"))
            .is_ok_and(|hidden| hidden != 0)
    }

    fn icon_list() -> Option<HWND> {
        let progman = progman()?;
        child(child(icon_host(progman)?, ICONS)?, ICON_LIST)
    }

    pub fn taskbar_created_message() -> u32 {
        // SAFETY: the name is a static, NUL terminated string.
        unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }
    }

    fn no_desktop() -> WinError {
        WinError::Invalid("the desktop of Explorer was not found".into())
    }

    fn progman() -> Option<HWND> {
        // SAFETY: the class name is a static, NUL terminated string.
        unsafe { FindWindowW(PROGMAN, None) }.ok()
    }

    /// Asks Explorer for the layered desktop and waits until it is there.
    fn split(progman: HWND) -> Result<Desktop> {
        // SAFETY: the message carries numbers only. A hung Explorer costs a second at most.
        unsafe { SendMessageTimeoutW(progman, SPLIT_DESKTOP, WPARAM(0xD), LPARAM(1), SMTO_ABORTIFHUNG, 1000, None) };
        for _ in 0..20 {
            match current(progman) {
                Some(split @ Desktop::Split { .. }) => return Ok(split),
                Some(raised) if is_raised(progman) => return Ok(raised),
                // The icons may still be on their way from Progman into their own window.
                _ => sleep(Duration::from_millis(25)),
            }
        }
        current(progman).ok_or_else(no_desktop)
    }

    /// Once Explorer has split the desktop, the static wallpaper has a window of its own. Until then, such as
    /// shortly after its start, the icons paint it themselves and cover ours. The styles of Progman tell
    /// nothing, it is created with them.
    fn is_raised(progman: HWND) -> bool {
        child(progman, WORKER).is_some()
    }

    /// The layers as they are right now, `None` when the desktop is not split.
    fn current(progman: HWND) -> Option<Desktop> {
        if let Some(icons) = child(progman, ICONS) {
            return Some(Desktop::Raised { progman, icons });
        }
        let icon_host = icon_worker(progman)?;
        let worker = next_worker(Some(icon_host))?;
        Some(Desktop::Split { icon_host, worker })
    }

    /// The top-level window that contains the icons.
    fn icon_host(progman: HWND) -> Option<HWND> {
        match child(progman, ICONS) {
            Some(_) => Some(progman),
            None => icon_worker(progman),
        }
    }

    /// Old file dialogs contain the same icon view, so only windows of Explorer's desktop count.
    fn icon_worker(progman: HWND) -> Option<HWND> {
        let explorer = process_id(progman);
        // The limit guards against windows that change their order while we look at them.
        successors(next_worker(None), |previous| next_worker(Some(*previous)))
            .take(500)
            .find(|worker| process_id(*worker) == explorer && child(*worker, ICONS).is_some())
    }

    fn next_worker(after: Option<HWND>) -> Option<HWND> {
        // SAFETY: the class name is a static, NUL terminated string. A stale handle is an error.
        unsafe { FindWindowExW(None, after, WORKER, None) }.ok()
    }

    fn child(parent: HWND, class: PCWSTR) -> Option<HWND> {
        // SAFETY: only called with the static class names above.
        unsafe { FindWindowExW(Some(parent), None, class, None) }.ok()
    }

    fn place_behind_icons(window: HWND, desktop: Desktop, area: &Rect) -> Result<()> {
        change_ex_style(window, helper_style)?;
        let parent = desktop.wallpaper_parent();
        // The styles are set every time, because the window library can overwrite them.
        if matches!(desktop, Desktop::Raised { .. }) {
            // The raised desktop only draws layered children.
            make_opaque_layer(window)?;
        }
        // Windows expects the child style before the parent changes.
        let frame = WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
        change_style(window, |style| (style & !frame) | WS_CHILD)?;
        if parent_of(window) != parent {
            // SAFETY: both handles were checked. The result is not reliable for windows that had no parent.
            let result = unsafe { SetParent(window, Some(parent)) };
            if parent_of(window) != parent {
                return Err(WinError::api("SetParent")(result.err().unwrap_or_else(Error::from_thread)));
            }
        }
        let above = match desktop {
            Desktop::Split { .. } => HWND_TOP,
            Desktop::Raised { icons, .. } => icons,
        };
        set_position(window, above, &relative_to(parent, area), SHOW_IN_PLACE)?;
        if let Desktop::Raised { progman, .. } = desktop {
            keep_static_wallpaper_below(progman)?;
        }
        Ok(())
    }

    /// Explorer sometimes creates its wallpaper window again and leaves it in front of ours.
    fn keep_static_wallpaper_below(progman: HWND) -> Result<()> {
        match child(progman, WORKER) {
            Some(worker) => set_position(worker, HWND_BOTTOM, &Rect::default(), ONLY_ORDER),
            None => Ok(()),
        }
    }

    fn is_behind_icons(window: HWND, desktop: Desktop) -> bool {
        if parent_of(window) != desktop.wallpaper_parent() || !style(window).contains(WS_CHILD) {
            return false;
        }
        let Desktop::Raised { progman, icons } = desktop else {
            return true;
        };
        if !ex_style(window).contains(WS_EX_LAYERED) || !is_raised(progman) {
            return false;
        }
        let layers = children(progman);
        let position = |layer: HWND| layers.iter().position(|w| *w == layer);
        let ours = position(window);
        let above_static = child(progman, WORKER).is_none_or(|worker| ours < position(worker));
        position(icons) < ours && above_static
    }

    /// Direct children from front to back.
    fn children(parent: HWND) -> Vec<HWND> {
        // SAFETY: the function accepts any handle, a stale one ends the iteration.
        let first = unsafe { GetWindow(parent, GW_CHILD) }.ok();
        // SAFETY: as above.
        successors(first, |previous| unsafe { GetWindow(*previous, GW_HWNDNEXT) }.ok())
            .take(500)
            .collect()
    }

    fn make_desk_window_of(window: HWND, desktop: Option<HWND>, area: &Rect) -> Result<()> {
        change_ex_style(window, helper_style)?;
        if let Some(desktop) = desktop {
            // Owned windows always stay in front of their owner, even when Win+D raises it.
            set_long(window, GWLP_HWNDPARENT, desktop.0 as isize)?;
        }
        set_position(window, HWND_BOTTOM, area, SHOW_IN_PLACE)
    }

    fn owner(window: HWND) -> Option<HWND> {
        // SAFETY: the function accepts any handle.
        unsafe { GetWindow(window, GW_OWNER) }.ok()
    }

    fn parent_of(window: HWND) -> HWND {
        // SAFETY: the function accepts any handle.
        unsafe { GetAncestor(window, GA_PARENT) }
    }

    /// No taskbar button and no focus on click.
    fn helper_style(style: WINDOW_EX_STYLE) -> WINDOW_EX_STYLE {
        (style & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE
    }

    /// A layered child stays invisible until it has an opacity, so both belong together.
    /// Windows gives no error when asked for an opacity that was never set, so it is always set.
    pub(crate) fn make_opaque_layer(window: HWND) -> Result<()> {
        change_ex_style(window, |style| style | WS_EX_LAYERED)?;
        // SAFETY: the function accepts any handle.
        unsafe { SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA) }.map_err(WinError::api("SetLayeredWindowAttributes"))
    }

    fn style(window: HWND) -> WINDOW_STYLE {
        // SAFETY: the function accepts any handle.
        WINDOW_STYLE(unsafe { GetWindowLongPtrW(window, GWL_STYLE) } as u32)
    }

    fn change_style(window: HWND, change: impl FnOnce(WINDOW_STYLE) -> WINDOW_STYLE) -> Result<()> {
        set_long(window, GWL_STYLE, change(style(window)).0 as isize)
    }

    pub(crate) fn change_ex_style(window: HWND, change: impl FnOnce(WINDOW_EX_STYLE) -> WINDOW_EX_STYLE) -> Result<()> {
        set_long(window, GWL_EXSTYLE, change(ex_style(window)).0 as isize)
    }

    fn set_long(window: HWND, index: WINDOW_LONG_PTR_INDEX, value: isize) -> Result<()> {
        // SAFETY: only used for styles and the owner, which are plain values for Windows. The
        // return value 0 is only an error when it comes with an error code.
        let error = unsafe {
            SetLastError(ERROR_SUCCESS);
            (SetWindowLongPtrW(window, index, value) == 0).then(Error::from_thread)
        };
        match error {
            Some(e) if e.code().is_err() => Err(WinError::api("SetWindowLongPtrW")(e)),
            _ => Ok(()),
        }
    }

    fn set_position(window: HWND, after: HWND, area: &Rect, flags: SET_WINDOW_POS_FLAGS) -> Result<()> {
        // SAFETY: the function accepts any handle.
        unsafe { SetWindowPos(window, Some(after), area.x, area.y, area.w, area.h, flags) }.map_err(WinError::api("SetWindowPos"))
    }

    /// The desktop windows start at the leftmost monitor, not at the primary one.
    fn relative_to(parent: HWND, area: &Rect) -> Rect {
        let mut corners = [
            POINT { x: area.x, y: area.y },
            POINT {
                x: area.right(),
                y: area.bottom(),
            },
        ];
        // SAFETY: the slice is valid for the duration of the call.
        unsafe { MapWindowPoints(None, Some(parent), &mut corners) };
        Rect::new(corners[0].x, corners[0].y, corners[1].x - corners[0].x, corners[1].y - corners[0].y)
    }

    /// Explorer is replaced by windows of this process with the same class names and layout.
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::appwindows::testing::{describe, desktop_lock, pump, wait_until, TestWindow};
        use std::cell::Cell;
        use windows::Win32::Foundation::LRESULT;
        use windows::Win32::UI::WindowsAndMessaging::{
            CallWindowProcW, DestroyWindow, GetForegroundWindow, GetLayeredWindowAttributes, GetWindowRect, IsWindow, IsWindowVisible,
            WindowFromPoint, GWLP_WNDPROC, GW_HWNDPREV, WNDPROC, WS_CLIPCHILDREN, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOPMOST,
            WS_OVERLAPPEDWINDOW,
        };

        const MONITOR: Rect = Rect::new(100, 50, 640, 480);

        thread_local! {
            static ORIGINAL_PROC: Cell<WNDPROC> = const { Cell::new(None) };
        }

        struct FakeExplorer {
            progman: TestWindow,
            icons: HWND,
        }

        impl FakeExplorer {
            /// The desktop does not start at the primary monitor, like with a monitor on the left.
            const AREA: Rect = Rect::new(-200, -100, 1400, 800);

            fn new(style: WINDOW_EX_STYLE, split: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT) -> Self {
                let progman = TestWindow::create("Progman", "", Self::AREA, WS_POPUP | WS_CLIPCHILDREN, style, None);
                let icons = child_of(progman.0, "SHELLDLL_DefView");
                child_of(icons, "SysListView32");
                // SAFETY: replaces the window procedure with a function of the right type.
                let original = unsafe { SetWindowLongPtrW(progman.0, GWLP_WNDPROC, split as usize as isize) };
                // SAFETY: Windows returned the previous window procedure.
                ORIGINAL_PROC.set(unsafe { std::mem::transmute::<isize, WNDPROC>(original) });
                progman.show();
                Self { progman, icons }
            }

            /// Windows 10 to Windows 11 23H2.
            fn classic() -> Self {
                Self::new(WINDOW_EX_STYLE(0), split_classic)
            }

            /// Windows 11 24H2 and newer.
            fn raised() -> Self {
                Self::new(WS_EX_NOREDIRECTIONBITMAP, split_raised)
            }
        }

        fn child_of(parent: HWND, class: &str) -> HWND {
            let area = Rect::new(0, 0, FakeExplorer::AREA.w, FakeExplorer::AREA.h);
            let child = TestWindow::create(class, "", area, WS_CHILD, WINDOW_EX_STYLE(0), Some(parent));
            child.show();
            // The parent destroys it.
            let handle = child.0;
            std::mem::forget(child);
            handle
        }

        fn worker(area: Rect) -> HWND {
            let worker = TestWindow::new("WorkerW", "", area, WS_POPUP);
            let handle = worker.0;
            std::mem::forget(worker);
            handle
        }

        /// Moves the icons into a new top-level window and creates an empty one behind it.
        unsafe extern "system" fn split_classic(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            if message == SPLIT_DESKTOP {
                if let Some(icons) = child(window, ICONS) {
                    let (behind, host) = (worker(FakeExplorer::AREA), worker(FakeExplorer::AREA));
                    // SAFETY: all windows exist.
                    unsafe { SetParent(icons, Some(host)) }.unwrap();
                    set_position(host, HWND_BOTTOM, &Rect::default(), ONLY_ORDER).unwrap();
                    set_position(behind, HWND_BOTTOM, &Rect::default(), ONLY_ORDER).unwrap();
                    set_position(window, HWND_BOTTOM, &Rect::default(), ONLY_ORDER).unwrap();
                }
            }
            // SAFETY: passes the arguments on to the previous window procedure.
            unsafe { CallWindowProcW(ORIGINAL_PROC.get(), window, message, w, l) }
        }

        /// Creates the window that draws the static wallpaper below the icons.
        unsafe extern "system" fn split_raised(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            if message == SPLIT_DESKTOP && (w.0, l.0) == (0xD, 1) && child(window, WORKER).is_none() {
                set_position(child_of(window, "WorkerW"), HWND_BOTTOM, &Rect::default(), ONLY_ORDER).unwrap();
            }
            // SAFETY: passes the arguments on to the previous window procedure.
            unsafe { CallWindowProcW(ORIGINAL_PROC.get(), window, message, w, l) }
        }

        /// Explorer shortly after its start.
        unsafe extern "system" fn split_never(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            // SAFETY: passes the arguments on to the previous window procedure.
            unsafe { CallWindowProcW(ORIGINAL_PROC.get(), window, message, w, l) }
        }

        fn wallpaper() -> TestWindow {
            TestWindow::new("NobleWallpaper", "Wallpaper", Rect::new(0, 0, 200, 200), WS_OVERLAPPEDWINDOW)
        }

        fn screen_rect(window: HWND) -> Rect {
            let mut rect = Default::default();
            // SAFETY: the pointer is valid for the duration of the call.
            unsafe { GetWindowRect(window, &mut rect) }.unwrap();
            rect.into()
        }

        fn opacity(window: HWND) -> u8 {
            let mut alpha = 0;
            // SAFETY: the pointer is valid for the duration of the call.
            unsafe { GetLayeredWindowAttributes(window, None, Some(&mut alpha), None) }.unwrap();
            alpha
        }

        fn visible(window: HWND) -> bool {
            // SAFETY: the function accepts any handle.
            unsafe { IsWindowVisible(window) }.as_bool()
        }

        #[test]
        fn classic_desktop_gets_the_wallpaper_in_the_window_behind_the_icons() {
            let _desktop = desktop_lock();
            let explorer = FakeExplorer::classic();
            let desktop = split(explorer.progman.0).unwrap();
            let Desktop::Split { icon_host, worker } = desktop else {
                panic!("{desktop:?}")
            };
            assert_eq!(child(icon_host, ICONS), Some(explorer.icons));
            assert_eq!(child(worker, ICONS), None);

            let window = wallpaper();
            assert!(!is_behind_icons(window.0, desktop));
            place_behind_icons(window.0, desktop, &MONITOR).unwrap();
            assert!(is_behind_icons(window.0, desktop));
            assert_eq!(parent_of(window.0), worker);
            assert_eq!(screen_rect(window.0), MONITOR);
            assert!(visible(window.0));
            assert!(style(window.0).contains(WS_CHILD) && !style(window.0).contains(WS_CAPTION) && !style(window.0).contains(WS_POPUP));
            assert!(ex_style(window.0).contains(WS_EX_NOACTIVATE) && !ex_style(window.0).contains(WS_EX_LAYERED));

            // Asking again changes nothing, and moving works while attached.
            assert_eq!(split(explorer.progman.0).unwrap(), desktop);
            let moved = Rect::new(-200, -100, 800, 600);
            place_behind_icons(window.0, desktop, &moved).unwrap();
            assert_eq!(screen_rect(window.0), moved);

            // Explorer restarts and takes everything inside of its windows with it.
            // SAFETY: the window belongs to this thread.
            unsafe { DestroyWindow(worker) }.unwrap();
            assert_eq!(current(explorer.progman.0).filter(|now| is_behind_icons(window.0, *now)), None);
            // SAFETY: the function accepts any handle.
            assert!(!unsafe { IsWindow(Some(window.0)) }.as_bool());
            assert!(!super::super::is_attached(window.id()));
            // SAFETY: the window belongs to this thread.
            unsafe { DestroyWindow(icon_host) }.unwrap();
        }

        #[test]
        fn raised_desktop_gets_the_wallpaper_between_icons_and_static_wallpaper() {
            let _desktop = desktop_lock();
            let explorer = FakeExplorer::raised();
            let progman = explorer.progman.0;
            let desktop = split(progman).unwrap();
            assert_eq!(
                desktop,
                Desktop::Raised {
                    progman,
                    icons: explorer.icons
                }
            );

            let (first, second) = (wallpaper(), wallpaper());
            place_behind_icons(first.0, desktop, &MONITOR).unwrap();
            place_behind_icons(second.0, desktop, &Rect::new(740, 50, 300, 200)).unwrap();
            let static_wallpaper = child(progman, WORKER).unwrap();
            assert_eq!(children(progman), [explorer.icons, second.0, first.0, static_wallpaper]);
            assert_eq!(screen_rect(first.0), MONITOR);
            for window in [&first, &second] {
                assert!(is_behind_icons(window.0, desktop));
                assert!(style(window.0).contains(WS_CHILD));
                assert!(ex_style(window.0).contains(WS_EX_LAYERED));
                assert_eq!(opacity(window.0), 255);
            }

            // The window library writes its own styles over ours when it shows a window.
            for lost in [WS_EX_LAYERED.0, 0] {
                if lost == 0 {
                    change_style(first.0, |style| (style & !WS_CHILD) | WS_POPUP).unwrap();
                } else {
                    change_ex_style(first.0, |style| style & !WINDOW_EX_STYLE(lost)).unwrap();
                }
                assert!(!is_behind_icons(first.0, desktop));
                place_behind_icons(first.0, desktop, &MONITOR).unwrap();
                assert!(is_behind_icons(first.0, desktop));
                assert_eq!(opacity(first.0), 255);
            }

            // A changed Windows wallpaper leaves the static window in front of ours.
            set_position(static_wallpaper, explorer.icons, &Rect::default(), ONLY_ORDER).unwrap();
            assert!(!is_behind_icons(first.0, desktop));
            place_behind_icons(first.0, desktop, &MONITOR).unwrap();
            assert!(is_behind_icons(first.0, desktop) && is_behind_icons(second.0, desktop));

            set_position(explorer.icons, first.0, &Rect::default(), ONLY_ORDER).unwrap();
            assert!(!is_behind_icons(first.0, desktop), "the wallpaper must not cover the icons");
        }

        #[test]
        fn a_wallpaper_behind_a_desktop_that_was_not_ready_is_not_attached() {
            let _desktop = desktop_lock();
            let explorer = FakeExplorer::new(WS_EX_NOREDIRECTIONBITMAP, split_never);
            let window = wallpaper();
            attach_wallpaper(window.id(), &MONITOR).unwrap();
            assert_eq!(parent_of(window.0), explorer.progman.0);
            assert!(!is_attached(window.id()), "the icons still cover it");
            child_of(explorer.progman.0, "WorkerW");
            attach_wallpaper(window.id(), &MONITOR).unwrap();
            assert!(is_attached(window.id()));
        }

        #[test]
        fn detached_wallpaper_is_a_hidden_top_level_window() {
            let _desktop = desktop_lock();
            let explorer = FakeExplorer::raised();
            let window = wallpaper();
            place_behind_icons(window.0, split(explorer.progman.0).unwrap(), &MONITOR).unwrap();
            for _ in 0..2 {
                detach_wallpaper(window.id()).unwrap();
                assert!(!visible(window.0));
                assert!(style(window.0).contains(WS_POPUP) && !style(window.0).contains(WS_CHILD));
                assert_ne!(parent_of(window.0), explorer.progman.0);
            }
        }

        #[test]
        fn icons_are_hidden_in_both_layouts_and_nothing_else_is() {
            let _desktop = desktop_lock();
            for explorer in [FakeExplorer::classic(), FakeExplorer::raised()] {
                let desktop = split(explorer.progman.0).unwrap();
                let window = wallpaper();
                place_behind_icons(window.0, desktop, &MONITOR).unwrap();
                assert!(icons_visible());
                for _ in 0..2 {
                    set_icons_visible(false).unwrap();
                    pump();
                    assert!(!icons_visible());
                    assert!(visible(explorer.icons), "it shows the menu of the empty desktop");
                    assert!(is_behind_icons(window.0, desktop));
                }
                set_icons_visible(true).unwrap();
                pump();
                assert!(icons_visible());
                if let Desktop::Split { icon_host, worker } = desktop {
                    for window in [icon_host, worker] {
                        // SAFETY: the windows belong to this thread.
                        unsafe { DestroyWindow(window) }.unwrap();
                    }
                }
            }
        }

        #[test]
        fn without_explorer_there_are_no_icons_to_hide() {
            let _desktop = desktop_lock();
            let _lonely = TestWindow::new("Progman", "", FakeExplorer::AREA, WS_POPUP);
            assert!(!icons_visible());
            assert!(set_icons_visible(false).is_err());
            set_icons_visible(true).unwrap();
        }

        #[test]
        #[ignore = "hides the real desktop icons for a moment"]
        fn reads_the_real_desktop_icons() {
            let _desktop = desktop_lock();
            assert!(!icons_switched_off() && icons_visible());
            set_icons_visible(false).unwrap();
            let hidden = wait_until(|| !icons_visible());
            set_icons_visible(true).unwrap();
            assert!(hidden && wait_until(icons_visible));
        }

        #[test]
        fn file_dialogs_are_not_the_desktop() {
            let _desktop = desktop_lock();
            let dialog = TestWindow::new("NobleDialog", "Open", FakeExplorer::AREA, WS_POPUP);
            child_of(dialog.0, "SHELLDLL_DefView");
            let lonely = TestWindow::new("Progman", "", FakeExplorer::AREA, WS_POPUP);
            assert_eq!(current(lonely.0), None);
            assert!(split(lonely.0).is_err());
        }

        #[test]
        fn desk_window_stays_above_the_raised_desktop() {
            let _desktop = desktop_lock();
            let explorer = FakeExplorer::classic();
            let Desktop::Split { icon_host: host, worker } = split(explorer.progman.0).unwrap() else {
                panic!()
            };
            assert_eq!(icon_host(explorer.progman.0), Some(host));
            let app = TestWindow::new("NobleApp", "App", MONITOR, WS_POPUP);
            let desk = wallpaper();
            make_desk_window_of(desk.0, Some(host), &MONITOR).unwrap();
            assert_eq!(owner(desk.0), Some(host));
            assert_eq!(screen_rect(desk.0), MONITOR);
            let style = ex_style(desk.0);
            assert!(style.contains(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) && !style.contains(WS_EX_TOPMOST));
            assert!(is_above(app.0, desk.0) && is_above(desk.0, host));

            // Win+D brings the desktop to the front.
            set_position(host, HWND_TOP, &Rect::default(), ONLY_ORDER).unwrap();
            assert!(is_above(host, app.0) && is_above(desk.0, host));

            for window in [host, worker] {
                // SAFETY: the windows belong to this thread.
                unsafe { DestroyWindow(window) }.unwrap();
            }
        }

        fn is_above(front: HWND, back: HWND) -> bool {
            // SAFETY: the function accepts any handle, a stale one ends the iteration.
            successors(Some(front), |w| unsafe { GetWindow(*w, GW_HWNDNEXT) }.ok())
                .skip(1)
                .any(|w| w == back)
        }

        #[test]
        fn desk_window_works_without_explorer() {
            let _desktop = desktop_lock();
            let desk = wallpaper();
            make_desk_window_of(desk.0, None, &MONITOR).unwrap();
            assert_eq!(owner(desk.0), None);
            assert_eq!(screen_rect(desk.0), MONITOR);
        }

        #[test]
        fn overlay_lets_clicks_through_until_told_otherwise() {
            let _desktop = desktop_lock();
            let app = TestWindow::new("NobleApp", "App", MONITOR, WS_POPUP);
            // Other programs may cover the screen of the test machine.
            set_position(app.0, HWND_TOPMOST, &MONITOR, SWP_NOACTIVATE).unwrap();
            let overlay = wallpaper();
            make_overlay_window(overlay.id(), &MONITOR, true).unwrap();
            pump();
            assert_eq!(screen_rect(overlay.0), MONITOR);
            let style = ex_style(overlay.0);
            assert!(style.contains(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT));

            // SAFETY: takes a plain point.
            let hit = || unsafe { WindowFromPoint(POINT { x: 300, y: 300 }) };
            assert_eq!(hit(), app.0, "in front: {}", describe(hit()));
            set_click_through(overlay.id(), false).unwrap();
            assert_eq!(hit(), overlay.0, "in front: {}", describe(hit()));
            set_click_through(overlay.id(), true).unwrap();
            assert_eq!(hit(), app.0, "in front: {}", describe(hit()));
        }

        #[test]
        fn hiding_and_showing_keeps_all_styles() {
            let _desktop = desktop_lock();
            let overlay = wallpaper();
            make_overlay_window(overlay.id(), &MONITOR, true).unwrap();
            let before = (style(overlay.0), ex_style(overlay.0));
            set_visible(overlay.id(), false).unwrap();
            pump();
            assert!(!visible(overlay.0));
            set_visible(overlay.id(), true).unwrap();
            pump();
            assert!(visible(overlay.0));
            assert_eq!((style(overlay.0), ex_style(overlay.0)), before);
            set_visible(overlay.id(), false).unwrap();
            pump();
            make_overlay_window(overlay.id(), &MONITOR, false).unwrap();
            pump();
            assert!(!visible(overlay.0), "it gets its place without being seen");
        }

        #[test]
        fn client_area_is_measured_on_the_screen() {
            let _desktop = desktop_lock();
            let window = TestWindow::new("NobleArea", "Area", MONITOR, WS_POPUP);
            let (area, scale) = client_area(window.id()).unwrap();
            assert_eq!(area, MONITOR);
            assert!(scale >= 1.0);
            assert_eq!(client_area(0), None);
        }

        #[test]
        fn desk_window_can_type_without_leaving_the_bottom() {
            let _desktop = desktop_lock();
            let app = TestWindow::new("NobleApp", "App", MONITOR, WS_POPUP);
            let desk = wallpaper();
            make_desk_window_of(desk.0, None, &MONITOR).unwrap();
            focus(desk.id()).unwrap();
            // The first message after the focus change may raise the window once more.
            for _ in 0..2 {
                make_desk_window_of(desk.0, None, &MONITOR).unwrap();
                pump();
            }
            // SAFETY: no arguments.
            assert_eq!(unsafe { GetForegroundWindow() }, desk.0);
            assert!(is_above(app.0, desk.0), "above the desk: {:?}", {
                let above = successors(Some(desk.0), |w| unsafe { GetWindow(*w, GW_HWNDPREV) }.ok());
                above.map(describe).collect::<Vec<_>>()
            });
        }

        #[test]
        fn desk_window_comes_forward_alone_and_goes_back() {
            let _desktop = desktop_lock();
            let _explorer = FakeExplorer::raised();
            let app = TestWindow::new("NobleApp", "App", MONITOR, WS_POPUP);
            let (den, desk) = (wallpaper(), wallpaper());
            // Without reading messages in between: Wine may sort the windows anew then.
            let back = || {
                for window in [&den, &desk] {
                    make_desk_window(window.id(), &MONITOR).unwrap();
                }
                assert!(is_above(app.0, den.0) && is_above(den.0, desk.0));
                assert!(!ex_style(den.0).contains(WS_EX_TOPMOST));
            };
            back();
            bring_forward(den.id()).unwrap();
            assert!(is_above(den.0, app.0) && is_above(app.0, desk.0));
            assert!(is_above(app.0, owner(den.0).unwrap()), "the desktop stays behind");
            assert!(is_desk_window(den.id()));
            assert_eq!(screen_rect(den.0), MONITOR);
            back();
        }

        #[test]
        fn a_lifted_desk_window_goes_behind_a_program_again() {
            let _desktop = desktop_lock();
            let _explorer = FakeExplorer::raised();
            let app = TestWindow::new("NobleApp", "App", MONITOR, WS_POPUP);
            let view = wallpaper();
            make_desk_window(view.id(), &MONITOR).unwrap();
            assert!(is_above(app.0, view.0));
            lift(view.id()).unwrap();
            assert!(is_above(view.0, app.0) && !ex_style(view.0).contains(WS_EX_TOPMOST));
            assert!(is_above(app.0, owner(view.0).unwrap()), "the desktop stays behind");
            assert!(is_desk_window(view.id()));
            assert_eq!(screen_rect(view.0), MONITOR);
            let smaller = Rect::new(MONITOR.x, MONITOR.y, MONITOR.w, MONITOR.h - 64);
            move_desk_window(view.id(), &smaller).unwrap();
            assert!(is_above(view.0, app.0), "a new place does not send it back");
            assert_eq!(screen_rect(view.0), smaller);
            // As when the user turns to the program.
            set_position(app.0, HWND_TOP, &Rect::default(), ONLY_ORDER).unwrap();
            assert!(is_above(app.0, view.0));
        }

        #[test]
        fn panels_can_take_the_focus_but_are_not_in_alt_tab() {
            let _desktop = desktop_lock();
            let panel = wallpaper();
            change_ex_style(panel.0, |style| style | WS_EX_APPWINDOW).unwrap();
            make_panel(panel.id()).unwrap();
            let style = ex_style(panel.0);
            assert!(style.contains(WS_EX_TOOLWINDOW) && !style.contains(WS_EX_APPWINDOW) && !style.contains(WS_EX_NOACTIVATE));
        }

        #[test]
        fn public_functions_find_the_desktop_on_their_own() {
            let _desktop = desktop_lock();
            let _explorer = FakeExplorer::raised();
            let (window, desk) = (wallpaper(), wallpaper());
            assert!(!is_attached(window.id()) && !is_desk_window(desk.id()));
            attach_wallpaper(window.id(), &MONITOR).unwrap();
            make_desk_window(desk.id(), &MONITOR).unwrap();
            assert!(is_attached(window.id()) && is_desk_window(desk.id()));
            detach_wallpaper(window.id()).unwrap();
            assert!(!is_attached(window.id()));
        }

        #[test]
        fn stale_handles_are_refused() {
            for hwnd in [0, 0x7FFF_FFF0] {
                assert!(attach_wallpaper(hwnd, &MONITOR).is_err());
                assert!(detach_wallpaper(hwnd).is_err());
                assert!(!is_attached(hwnd));
                assert!(!is_desk_window(hwnd));
                assert!(make_desk_window(hwnd, &MONITOR).is_err());
                assert!(make_overlay_window(hwnd, &MONITOR, true).is_err());
                assert!(set_click_through(hwnd, true).is_err());
                assert!(set_visible(hwnd, true).is_err());
                assert!(make_panel(hwnd).is_err());
            }
        }

        #[test]
        fn taskbar_message_is_registered() {
            assert!(taskbar_created_message() >= 0xC000);
            assert_eq!(taskbar_created_message(), taskbar_created_message());
        }
    }
}
