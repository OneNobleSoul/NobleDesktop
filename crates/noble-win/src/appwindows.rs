//! The windows of other apps: listing, activating, closing and where they are on screen.
//!
//! Window handles travel as `isize`, because the UI stores them as plain numbers. Every
//! function checks a handle before it is used, since the window can be gone by then.

use crate::monitors::{Monitor, Rect};
use crate::{Result, WinError};
use noble_core::workspaces::WindowState;
use serde::Serialize;
use std::path::PathBuf;

/// A window as Alt+Tab shows it. Mirrors `AppWindow` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppWindow {
    pub hwnd: isize,
    pub title: String,
    /// File name of the program, for example `notepad.exe`. Empty when Windows denies access.
    pub process: String,
    /// Full path of the program. Empty when Windows denies access.
    pub exe: String,
    /// See [`crate::processes::app_id`]. Empty for classic programs.
    pub app_id: String,
    pub minimized: bool,
    pub focused: bool,
    /// Position in [`crate::monitors::list`]. For a minimized window the monitor it goes back to.
    pub monitor: u32,
}

/// The visible part of the top edge of a window, something the companion can stand on.
/// CSS pixels relative to the monitor. Mirrors `Platform` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PlatformRect {
    pub hwnd: isize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    /// From the top edge down to the end of the window or the monitor.
    pub h: f64,
}

/// The window that has the keyboard focus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreground {
    pub hwnd: isize,
    /// Always empty for our own windows: asking for their title would wait for the UI thread.
    pub title: String,
    pub process: String,
    pub exe: String,
    pub pid: u32,
}

/// What a window is, as far as it can be told without opening its program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowKind {
    /// File name of the program in lower case, see [`crate::processes::by_id`]. Empty when it is unknown.
    pub process: String,
    pub class: String,
}

/// Where a window is and how it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub state: WindowState,
    /// The visible frame without its shadow. For a maximized or minimized window the place it goes back to.
    pub rect: Rect,
    /// Where it is on the screen now. Only differs from `rect` while it is maximized.
    pub shown: Rect,
    /// False without a border to drag.
    pub resizable: bool,
    /// Neither border nor title bar, such as a splash screen.
    pub bare: bool,
    pub pid: u32,
}

/// The windows Alt+Tab would show, front to back, without our own.
pub fn list() -> Vec<AppWindow> {
    imp::list()
}

/// Brings a window to the front and restores it when it is minimized. Goes to the open
/// dialog when the window is blocked by one.
pub fn activate(hwnd: isize) -> Result<()> {
    imp::activate(hwnd)
}

pub fn minimize(hwnd: isize) -> Result<()> {
    imp::minimize(hwnd)
}

/// Asks a window to close, the same as its close button. The app may show a dialog or refuse.
pub fn close(hwnd: isize) -> Result<()> {
    imp::close(hwnd)
}

/// The visible top edges of all app windows inside of the work area, front to back.
pub fn platforms(monitor: &Monitor) -> Vec<PlatformRect> {
    imp::platforms(monitor)
}

pub fn foreground() -> Option<Foreground> {
    imp::foreground()
}

/// The window the user works in, 0 for one of ours such as the hub or a widget with a text field. `None` in our
/// panels, which are only open in between. Much cheaper than [`foreground`].
pub fn working_window() -> Option<isize> {
    imp::working_window()
}

/// True when this window has the focus, or a web view inside of it.
pub fn is_foreground(hwnd: isize) -> bool {
    imp::is_foreground(hwnd)
}

/// `None` when the window is gone. Opens no process, so this can also be asked about a game.
pub fn kind(hwnd: isize) -> Option<WindowKind> {
    imp::kind(hwnd)
}

/// True when a game, a video or a browser in full screen mode fills the monitor.
pub fn is_fullscreen(monitor: &Monitor) -> bool {
    imp::is_fullscreen(monitor)
}

/// True while the user is in the app that fills the monitor. That ends when the start menu or a window
/// opens in front of it, but not when the focus goes to another monitor. `before` is the last answer. It
/// stays while the focus says nothing, for example in one of our panels.
pub fn is_immersed(monitor: &Monitor, before: bool) -> bool {
    imp::is_immersed(monitor, before)
}

/// True when windows hide the whole wallpaper of the monitor, so nobody would see it move.
pub fn is_covered(monitor: &Monitor) -> bool {
    imp::is_covered(monitor)
}

/// Like [`is_covered`] for one of our windows that may lie in front of a program.
pub fn is_covered_over(hwnd: isize, monitor: &Monitor) -> bool {
    imp::is_covered_over(hwnd, monitor)
}

/// True when this window lies in front of a program.
pub fn is_above_programs(hwnd: isize) -> bool {
    imp::is_above_programs(hwnd)
}

/// True when a window reaches the middle of the upper edge, so its title bar or its tabs lie
/// there: maximized, snapped and fullscreen windows. `reach` is measured from the middle to both
/// sides in CSS pixels.
pub fn is_top_taken(monitor: &Monitor, reach: f64) -> bool {
    imp::is_top_taken(monitor, reach)
}

/// Closes the current browser tab. Returns false without pressing anything when the window
/// lost the focus or shows a different title by now, so the wrong tab is never closed.
pub fn send_ctrl_w(hwnd: isize, expected_title: &str) -> Result<bool> {
    imp::send_ctrl_w(hwnd, expected_title)
}

/// Gives the focus back to a window and presses Ctrl+V there, or what this terminal takes for it. Waits up to
/// half a second for the focus. Windows drops the key press silently when the app runs as administrator.
pub fn paste_into(hwnd: isize) -> Result<()> {
    imp::paste_into(hwnd)
}

/// Where a window is now.
pub fn placement(hwnd: isize) -> Result<Placement> {
    imp::placement(hwnd)
}

/// Brings a window to the front and closer to where it belongs: first its visible frame to `rect`, and with the
/// next call into `state`. Does not wait for the program, so look at [`placement`] a moment later and repeat it.
/// On a monitor with another scale many programs change their size once more anyway. The window is not activated,
/// unless Windows does it while maximizing. [`WinError::Denied`] for a window of an administrator.
pub fn place(hwnd: isize, state: WindowState, rect: Rect) -> Result<()> {
    imp::place(hwnd, state, rect)
}

/// Windows of Explorer with the folder each one shows, one line for each tab. Only folders on a drive.
/// Asks Explorer, so it takes as long as Explorer does.
pub fn shown_folders() -> Result<Vec<(isize, String)>> {
    imp::shown_folders()
}

/// File name of the program whose window is in front at a place of the screen. `None` above the
/// desktop, and for windows that let clicks through.
pub fn program_at(x: i32, y: i32) -> Option<String> {
    imp::program_at(x, y)
}

/// File name of a running program, for example `notepad.exe`.
pub fn process_name(pid: u32) -> Option<String> {
    Some(process_exe(pid)?.file_name()?.to_string_lossy().into_owned())
}

/// Full path of a running program.
pub fn process_exe(pid: u32) -> Option<PathBuf> {
    imp::process_exe(pid)
}

/// False for network folders and for places without a path, which Explorer names `::{20D04FE0-…}`.
#[cfg(any(windows, test))]
fn is_on_drive(folder: &str) -> bool {
    folder.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && folder.get(1..3) == Some(r":\")
}

/// Distance of the visible frame from the edges of the window, which also has an invisible border for
/// the mouse.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Margin {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[cfg(any(windows, test))]
impl Margin {
    fn between(window: Rect, frame: Rect) -> Self {
        Self {
            left: frame.x - window.x,
            top: frame.y - window.y,
            right: window.right() - frame.right(),
            bottom: window.bottom() - frame.bottom(),
        }
    }

    fn add_to(self, frame: Rect) -> Rect {
        let (w, h) = (frame.w + self.left + self.right, frame.h + self.top + self.bottom);
        Rect::new(frame.x - self.left, frame.y - self.top, w, h)
    }

    fn remove_from(self, window: Rect) -> Rect {
        let (w, h) = (window.w - self.left - self.right, window.h - self.top - self.bottom);
        Rect::new(window.x + self.left, window.y + self.top, w.max(0), h.max(0))
    }
}

/// What the geometry below needs to know about a visible top-level window.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy)]
struct Surface {
    hwnd: isize,
    rect: Rect,
    /// False for helpers like the taskbar. They hide what is behind them, but are no platform.
    app: bool,
    /// False when the window lets the wallpaper shine through.
    opaque: bool,
    /// Maximized with a normal frame, in contrast to a borderless full screen window.
    maximized: bool,
}

/// Pieces of a top edge that are narrower than this offer no foothold.
#[cfg(any(windows, test))]
const MIN_PLATFORM_CSS_PX: f64 = 32.0;

/// Snapped windows leave gaps of a pixel or two on fractional scales.
#[cfg(any(windows, test))]
const GAP: i32 = 2;

/// Cuts everything out of the top edges that is hidden behind a window further in front.
/// `surfaces` is ordered front to back.
#[cfg(any(windows, test))]
fn visible_top_edges(surfaces: &[Surface], monitor: &Monitor) -> Vec<PlatformRect> {
    let (screen, free) = (monitor.bounds(), monitor.work_area());
    let mut platforms = Vec::new();
    for (i, window) in surfaces.iter().enumerate() {
        let y = window.rect.y;
        // At the very top there is no room to stand.
        if !window.app || y <= free.y || y >= free.bottom() {
            continue;
        }
        let mut pieces = vec![(window.rect.x.max(free.x), window.rect.right().min(free.right()))];
        for front in surfaces[..i].iter().map(|s| s.rect).filter(|r| r.y <= y && y < r.bottom()) {
            pieces = pieces
                .into_iter()
                .flat_map(|piece| without_span(piece, (front.x, front.right())))
                .collect();
        }
        let height = window.rect.bottom().min(screen.bottom()) - y;
        platforms.extend(
            pieces
                .into_iter()
                .map(|(left, right)| PlatformRect {
                    hwnd: window.hwnd,
                    x: f64::from(left - screen.x) / monitor.scale,
                    y: f64::from(y - screen.y) / monitor.scale,
                    w: f64::from(right - left) / monitor.scale,
                    h: f64::from(height) / monitor.scale,
                })
                .filter(|p| p.w >= MIN_PLATFORM_CSS_PX),
        );
    }
    platforms
}

/// `piece` without the part inside of `cut`: nothing, one or two pieces.
#[cfg(any(windows, test))]
fn without_span(piece: (i32, i32), cut: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let left = (piece.0, piece.1.min(cut.0));
    let right = (piece.0.max(cut.1), piece.1);
    [left, right].into_iter().filter(|(from, to)| from < to)
}

/// Looks at the windows from front to back until one fills the monitor, and returns it when it is fullscreen.
#[cfg(any(windows, test))]
fn fullscreen<'a>(surfaces: &'a [Surface], monitor: &Monitor) -> Option<&'a Surface> {
    let (screen, work) = (monitor.bounds(), monitor.work_area());
    let window = surfaces.iter().find(|s| s.app && s.rect.contains(&work))?;
    // Without a reserved taskbar a maximized window has the size of the monitor, too.
    (window.rect.contains(&screen) && !(window.maximized && work == screen)).then_some(window)
}

/// The window with the focus, seen from a fullscreen app.
#[cfg(any(windows, test))]
struct Focus<'a> {
    /// It is the fullscreen app, or belongs to it.
    same_app: bool,
    /// One of our panels, which open above everything.
    own_panel: bool,
    class: &'a str,
    rect: Rect,
}

/// The desktop covers all monitors, so nobody can tell which one is meant. The others come and go
/// while the user switches between apps.
#[cfg(any(windows, test))]
const IN_PASSING: [&str; 6] = [
    "Progman",
    "WorkerW",
    "ForegroundStaging",
    "XamlExplorerHostIslandWindow",
    "MultitaskingViewFrame",
    "TaskSwitcherWnd",
];

/// True when the user has turned from the fullscreen app to something else on the same monitor. `None` when
/// the focus says nothing about that: the palette opens in a game, and the dock is clicked after leaving it.
#[cfg(any(windows, test))]
fn has_left(focus: &Focus, monitor: &Monitor) -> Option<bool> {
    if focus.own_panel || IN_PASSING.contains(&focus.class) {
        return None;
    }
    let screen = monitor.bounds();
    let (x, y) = (focus.rect.x + focus.rect.w / 2, focus.rect.y + focus.rect.h / 2);
    let is_here = x >= screen.x && x < screen.right() && y >= screen.y && y < screen.bottom();
    // The start menu may cover the monitor. Anything else that does is a layer above the game.
    let is_layer = focus.rect.contains(&screen) && focus.class != "Windows.UI.Core.CoreWindow";
    Some(is_here && !focus.same_app && !is_layer)
}

/// A window that merely lies near the edge is not meant, the user can move that one.
#[cfg(any(windows, test))]
fn takes_top(surfaces: &[Surface], monitor: &Monitor, reach: f64) -> bool {
    let work = monitor.work_area();
    let middle = work.x + work.w / 2;
    let reach = (reach * monitor.scale) as i32;
    surfaces.iter().filter(|s| s.app).any(|window| {
        let r = window.rect;
        r.y <= work.y + GAP && r.bottom() > work.y + GAP && r.x < middle + reach && r.right() > middle - reach
    })
}

/// Removes window after window from the work area and checks whether something is left.
#[cfg(any(windows, test))]
fn covers_work_area(surfaces: &[Surface], monitor: &Monitor) -> bool {
    let mut rest = vec![monitor.work_area()];
    for window in surfaces.iter().filter(|s| s.opaque) {
        let r = window.rect;
        let cut = Rect::new(
            r.x.saturating_sub(GAP),
            r.y.saturating_sub(GAP),
            r.w.saturating_add(2 * GAP),
            r.h.saturating_add(2 * GAP),
        );
        rest = rest.into_iter().flat_map(|part| without_rect(part, cut)).collect();
        if rest.is_empty() {
            return true;
        }
    }
    false
}

#[cfg(any(windows, test))]
fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

/// `rect` without the part inside of `cut`, split into up to four rectangles.
#[cfg(any(windows, test))]
fn without_rect(rect: Rect, cut: Rect) -> impl Iterator<Item = Rect> {
    let from_edges = |x: i32, y: i32, right: i32, bottom: i32| Rect::new(x, y, right.saturating_sub(x), bottom.saturating_sub(y));
    let (top, bottom) = (rect.y.max(cut.y), rect.bottom().min(cut.bottom()));
    let overlaps = top < bottom && rect.x < cut.right() && cut.x < rect.right();
    let parts = if overlaps {
        [
            from_edges(rect.x, rect.y, rect.right(), top),
            from_edges(rect.x, bottom, rect.right(), rect.bottom()),
            from_edges(rect.x, top, cut.x, bottom),
            from_edges(cut.right(), top, rect.right(), bottom),
        ]
    } else {
        [rect, Rect::default(), Rect::default(), Rect::default()]
    };
    parts.into_iter().filter(|part| !part.is_empty())
}

/// Virtual key codes. Named here because the key order below is platform independent logic.
#[cfg(any(windows, test))]
mod vk {
    pub const SHIFT: u16 = 0x10;
    pub const CONTROL: u16 = 0x11;
    pub const INSERT: u16 = 0x2D;
    pub const V: u16 = 0x56;
    pub const W: u16 = 0x57;
}

/// Key presses `(key, down)` for `main` + `key`, where `main` is Ctrl or Shift. The user may still hold the
/// keys of the hotkey that triggered this, and Ctrl+Shift+W would close the whole browser window. So these
/// keys are released first. Ctrl goes down before that, because a lone Alt or Windows key press opens a menu
/// when it is released.
#[cfg(any(windows, test))]
fn chord(main: u16, key: u16, held: &[u16]) -> Vec<(u16, bool)> {
    let release = held.iter().map(|modifier| (*modifier, false));
    let mut keys = Vec::new();
    if main == vk::CONTROL {
        keys.push((main, true));
        keys.extend(release);
    } else {
        if !held.is_empty() {
            // Done before Shift goes down: together with Alt or Ctrl it switches the language of the keyboard.
            keys.push((vk::CONTROL, true));
            keys.extend(release);
            keys.push((vk::CONTROL, false));
        }
        keys.push((main, true));
    }
    keys.extend([(key, true), (key, false), (main, false)]);
    keys
}

#[cfg(all(windows, test))]
pub(crate) use imp::explorer_windows;
#[cfg(windows)]
pub(crate) use imp::{bring_to_front, class_name, ex_style, focus_tray, is_down, process_id, window};

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn list() -> Vec<AppWindow> {
        Vec::new()
    }

    pub fn activate(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn minimize(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn close(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn platforms(_: &Monitor) -> Vec<PlatformRect> {
        Vec::new()
    }

    pub fn foreground() -> Option<Foreground> {
        None
    }

    pub fn working_window() -> Option<isize> {
        None
    }

    pub fn is_foreground(_: isize) -> bool {
        false
    }

    pub fn kind(_: isize) -> Option<WindowKind> {
        None
    }

    pub fn is_fullscreen(_: &Monitor) -> bool {
        false
    }

    pub fn is_immersed(_: &Monitor, _: bool) -> bool {
        false
    }

    pub fn is_covered(_: &Monitor) -> bool {
        false
    }

    pub fn is_covered_over(_: isize, _: &Monitor) -> bool {
        false
    }

    pub fn is_above_programs(_: isize) -> bool {
        false
    }

    pub fn is_top_taken(_: &Monitor, _: f64) -> bool {
        false
    }

    pub fn send_ctrl_w(_: isize, _: &str) -> Result<bool> {
        Err(WinError::Unsupported)
    }

    pub fn paste_into(_: isize) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn placement(_: isize) -> Result<Placement> {
        Err(WinError::Unsupported)
    }

    pub fn place(_: isize, _: WindowState, _: Rect) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn shown_folders() -> Result<Vec<(isize, String)>> {
        Err(WinError::Unsupported)
    }

    pub fn program_at(_: i32, _: i32) -> Option<String> {
        None
    }

    pub fn process_exe(_: u32) -> Option<PathBuf> {
        None
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::thread::sleep;
    use std::time::{Duration, Instant};
    use windows::core::{Interface, Owned, BOOL, HSTRING, PWSTR};
    use windows::Win32::Foundation::{COLORREF, ERROR_ACCESS_DENIED, HWND, LPARAM, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromRect, MonitorFromWindow, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_LOCAL_SERVER};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_B, VK_INSERT, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN,
        VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN,
    };
    use windows::Win32::UI::Shell::{Folder2, IShellFolderViewDual, IShellWindows, IWebBrowser2, PathCreateFromUrlW, ShellWindows};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, FindWindowExW, GetAncestor, GetClassNameW, GetForegroundWindow, GetLastActivePopup, GetLayeredWindowAttributes,
        GetWindow, GetWindowLongPtrW, GetWindowPlacement, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow,
        IsWindowVisible, IsZoomed, PostMessageW, SetForegroundWindow, SetWindowPos, ShowWindowAsync, WindowFromPoint, GA_ROOT,
        GA_ROOTOWNER, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, HWND_NOTOPMOST, HWND_TOPMOST, LAYERED_WINDOW_ATTRIBUTES_FLAGS, LWA_ALPHA,
        LWA_COLORKEY, SET_WINDOW_POS_FLAGS, SM_CXPADDEDBORDER, SM_CXSIZEFRAME, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_NOZORDER, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOWMINNOACTIVE, SW_SHOWNOACTIVATE, WINDOWPLACEMENT, WINDOW_EX_STYLE,
        WINDOW_STYLE, WM_CLOSE, WS_CAPTION, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_EX_TRANSPARENT, WS_THICKFRAME,
    };

    /// Everything that changes the meaning of a key press. The first two belong to Ctrl.
    const MODIFIERS: [u16; 8] = [
        VK_LCONTROL.0,
        VK_RCONTROL.0,
        VK_LSHIFT.0,
        VK_RSHIFT.0,
        VK_LMENU.0,
        VK_RMENU.0,
        VK_LWIN.0,
        VK_RWIN.0,
    ];
    /// Terminals that hand Ctrl+V on to the program inside and insert with Shift+Insert.
    const SHIFT_INSERT: [&str; 3] = ["PuTTY", "KiTTY", "mintty"];

    const FOCUS_TIMEOUT: Duration = Duration::from_millis(500);
    /// Apps move the focus to their text field right after they became active.
    const FOCUS_SETTLE: Duration = Duration::from_millis(30);

    /// Frame of a store app. The app itself lives in a child window of another process.
    const STORE_APP_FRAME: &str = "ApplicationFrameWindow";
    const STORE_APP_CONTENT: windows::core::PCWSTR = windows::core::w!("Windows.UI.Core.CoreWindow");

    /// Desktop, taskbar and flyouts of the shell. Closing the desktop window would open the
    /// shutdown dialog, so these never count as an app.
    const SHELL_CLASSES: [&str; 5] = [
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "Windows.UI.Core.CoreWindow",
    ];

    pub fn list() -> Vec<AppWindow> {
        let focused = root_owner(focused_window());
        let monitors = crate::monitors::list();
        top_level_windows()
            .into_iter()
            .filter(|w| process_id(*w) != std::process::id() && is_app(*w))
            .filter_map(|window| {
                let title = Some(title(window)).filter(|title| !title.is_empty())?;
                let pid = app_process(window);
                let (process, exe) = program(pid);
                Some(AppWindow {
                    hwnd: window.0 as isize,
                    title,
                    process,
                    exe,
                    app_id: crate::processes::app_id(pid).unwrap_or_default(),
                    minimized: is_minimized(window),
                    focused: window == focused,
                    monitor: screen_of(window)
                        .and_then(|(screen, _)| monitors.iter().find(|m| (m.x, m.y) == (screen.x, screen.y)))
                        .map_or(0, |m| m.index),
                })
            })
            .collect()
    }

    pub fn activate(hwnd: isize) -> Result<()> {
        let window = app_window(hwnd)?;
        if is_minimized(window) {
            show_async(window, SW_RESTORE)?;
        }
        // SAFETY: takes any handle, returns the window itself when there is no dialog.
        let popup = unsafe { GetLastActivePopup(window) };
        let target = if is_visible(popup) { popup } else { window };
        if bring_to_front(target) {
            Ok(())
        } else {
            Err(WinError::Invalid("Windows did not allow the focus change".into()))
        }
    }

    pub fn minimize(hwnd: isize) -> Result<()> {
        show_async(app_window(hwnd)?, SW_MINIMIZE)
    }

    pub fn close(hwnd: isize) -> Result<()> {
        let window = app_window(hwnd)?;
        // SAFETY: posting does not wait for the other process and passes no pointers.
        unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.map_err(WinError::api("PostMessageW"))
    }

    pub fn platforms(monitor: &Monitor) -> Vec<PlatformRect> {
        visible_top_edges(&surfaces(), monitor)
    }

    pub fn is_fullscreen(monitor: &Monitor) -> bool {
        fullscreen(&surfaces(), monitor).is_some()
    }

    pub fn is_immersed(monitor: &Monitor, before: bool) -> bool {
        let surfaces = surfaces();
        let Some(app) = fullscreen(&surfaces, monitor) else {
            return false;
        };
        let window = focused_window();
        // Nobody has the focus for a moment when it changes.
        let Some(rect) = extended_frame(window) else {
            return before;
        };
        let pid = process_id(window);
        let app = HWND(app.hwnd as _);
        let focus = Focus {
            // Another window with an entry of its own in Alt+Tab is not the video in this one.
            same_app: root_owner(window) == root_owner(app) || pid == process_id(app) && !is_app(window),
            own_panel: pid == std::process::id() && ex_style(window).contains(WS_EX_TOOLWINDOW),
            class: &class_name(window),
            rect,
        };
        match has_left(&focus, monitor) {
            None => before,
            // Asked last, so nobody opens the process of a game for its name.
            Some(true) => program(pid).0.eq_ignore_ascii_case("GameBar.exe"),
            Some(false) => true,
        }
    }

    pub fn is_covered(monitor: &Monitor) -> bool {
        covers_work_area(&surfaces(), monitor)
    }

    pub fn is_covered_over(hwnd: isize, monitor: &Monitor) -> bool {
        let above = top_level_windows().into_iter().take_while(|window| window.0 as isize != hwnd);
        covers_work_area(&above.filter_map(surface).collect::<Vec<_>>(), monitor)
    }

    pub fn is_above_programs(hwnd: isize) -> bool {
        let Some(own) = window(hwnd).ok().and_then(extended_frame) else {
            return false;
        };
        let below = top_level_windows()
            .into_iter()
            .skip_while(|window| window.0 as isize != hwnd)
            .skip(1);
        below.filter_map(surface).any(|s| s.app && overlap(s.rect, own))
    }

    pub fn is_top_taken(monitor: &Monitor, reach: f64) -> bool {
        takes_top(&surfaces(), monitor, reach)
    }

    pub fn foreground() -> Option<Foreground> {
        let window = focused_window();
        if window.is_invalid() {
            return None;
        }
        let pid = app_process(window);
        let (process, exe) = program(pid);
        let title = if pid == std::process::id() { String::new() } else { title(window) };
        Some(Foreground {
            hwnd: window.0 as isize,
            title,
            process,
            exe,
            pid,
        })
    }

    pub fn working_window() -> Option<isize> {
        let window = focused_window();
        if window.is_invalid() {
            return None;
        }
        if process_id(window) != std::process::id() {
            return Some(window.0 as isize);
        }
        // The desktop owns the widgets, and nobody owns a panel.
        let is_widget = ex_style(window).contains(WS_EX_TOOLWINDOW) && has_owner(window);
        (is_widget || is_app(window)).then_some(0)
    }

    pub fn is_foreground(hwnd: isize) -> bool {
        hwnd != 0 && focused_window().0 as isize == hwnd
    }

    pub fn kind(hwnd: isize) -> Option<WindowKind> {
        let window = window(hwnd).ok()?;
        let class = class_name(window);
        let pid = app_process(window);
        // The frame of a store app alone says nothing about the app.
        let is_unknown = pid == 0 || (class == STORE_APP_FRAME && pid == process_id(window));
        let process = if is_unknown { None } else { crate::processes::by_id().remove(&pid) };
        Some(WindowKind {
            process: process.unwrap_or_default(),
            class,
        })
    }

    pub fn send_ctrl_w(hwnd: isize, expected_title: &str) -> Result<bool> {
        let window = app_window(hwnd)?;
        if focused_window() != window || title(window) != expected_title {
            return Ok(false);
        }
        press(vk::CONTROL, vk::W).map(|()| true)
    }

    pub fn paste_into(hwnd: isize) -> Result<()> {
        // Any window is fine here: files can be pasted onto the desktop as well.
        let window = window(hwnd)?;
        let app = root_owner(window);
        bring_to_front(window);
        let deadline = Instant::now() + FOCUS_TIMEOUT;
        // The focus may also go to a dialog of the same app.
        let has_focus = || root_owner(focused_window()) == app;
        let lost = || WinError::Invalid("the window did not get the focus back".into());
        while !has_focus() {
            if Instant::now() > deadline {
                return Err(lost());
            }
            sleep(Duration::from_millis(10));
        }
        sleep(FOCUS_SETTLE);
        // Something else may have come to the front meanwhile, such as a game that has just started.
        if !has_focus() {
            return Err(lost());
        }
        let class = class_name(window);
        if SHIFT_INSERT.iter().any(|terminal| class.eq_ignore_ascii_case(terminal)) {
            press(vk::SHIFT, vk::INSERT)
        } else {
            press(vk::CONTROL, vk::V)
        }
    }

    pub fn placement(hwnd: isize) -> Result<Placement> {
        let window = app_window(hwnd)?;
        let gone = || WinError::Invalid("the window no longer exists".into());
        let state = state(window);
        let shown = extended_frame(window).ok_or_else(gone)?;
        let rect = match state {
            WindowState::Normal => shown,
            _ => normal_frame(window).ok_or_else(gone)?,
        };
        let style = style(window);
        Ok(Placement {
            state,
            rect,
            // A minimized window lies far away from every monitor.
            shown: if state == WindowState::Minimized { rect } else { shown },
            resizable: style.contains(WS_THICKFRAME),
            bare: !style.contains(WS_THICKFRAME) && !style.contains(WS_CAPTION),
            pid: process_id(window),
        })
    }

    pub fn place(hwnd: isize, wanted: WindowState, rect: Rect) -> Result<()> {
        let window = app_window(hwnd)?;
        let now = state(window);
        let is_there = match wanted {
            WindowState::Normal => false,
            WindowState::Maximized => now == wanted && monitor_of(window) == monitor_at(rect),
            WindowState::Minimized => now == wanted,
        };
        if is_there {
        } else if now == WindowState::Normal && wanted != now && is_at(window, rect) {
            let how = if wanted == WindowState::Maximized {
                SW_MAXIMIZE
            } else {
                SW_SHOWMINNOACTIVE
            };
            show_async(window, how)?;
        } else {
            // A maximized window would keep its size, and a minimized one its monitor.
            if now != WindowState::Normal {
                show_async(window, SW_SHOWNOACTIVATE)?;
            }
            set_pos(window, None, margin(window).add_to(rect), SWP_NOZORDER)?;
        }
        // Windows reserves the top for the program in front, but not when the window was topmost before.
        if wanted != WindowState::Minimized && !ex_style(window).contains(WS_EX_TOPMOST) {
            for order in [HWND_TOPMOST, HWND_NOTOPMOST] {
                set_pos(window, Some(order), Rect::default(), SWP_NOMOVE | SWP_NOSIZE)?;
            }
        }
        Ok(())
    }

    /// Only the corner counts, many programs have a smallest size.
    fn is_at(window: HWND, rect: Rect) -> bool {
        extended_frame(window).is_some_and(|now| now.x.abs_diff(rect.x) <= 2 && now.y.abs_diff(rect.y) <= 2)
    }

    /// Does not wait for the window, and does not activate it.
    fn set_pos(window: HWND, order: Option<HWND>, rect: Rect, flags: SET_WINDOW_POS_FLAGS) -> Result<()> {
        let flags = flags | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
        // SAFETY: takes any handle and plain numbers.
        unsafe { SetWindowPos(window, order, rect.x, rect.y, rect.w, rect.h, flags) }.map_err(refused("SetWindowPos"))
    }

    /// Tells a window of an administrator from other failures.
    fn refused(what: &'static str) -> impl FnOnce(windows::core::Error) -> WinError {
        move |error| {
            if error.code() == ERROR_ACCESS_DENIED.to_hresult() {
                WinError::Denied
            } else {
                WinError::api(what)(error)
            }
        }
    }

    fn state(window: HWND) -> WindowState {
        // SAFETY: the function accepts any handle.
        if is_minimized(window) {
            WindowState::Minimized
        } else if unsafe { IsZoomed(window) }.as_bool() {
            WindowState::Maximized
        } else {
            WindowState::Normal
        }
    }

    fn monitor_of(window: HWND) -> HMONITOR {
        // SAFETY: the function accepts any handle. For a minimized window it takes the place it goes back to.
        unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) }
    }

    fn monitor_at(rect: Rect) -> HMONITOR {
        // SAFETY: the pointer is valid for the duration of the call.
        unsafe { MonitorFromRect(&rect.into(), MONITOR_DEFAULTTONEAREST) }
    }

    /// The monitor of a window and its work area.
    fn screen_of(window: HWND) -> Option<(Rect, Rect)> {
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: the pointer is valid and `cbSize` announces the size of the structure.
        unsafe { GetMonitorInfoW(monitor_of(window), &mut monitor) }.ok().ok()?;
        Some((monitor.rcMonitor.into(), monitor.rcWork.into()))
    }

    /// The visible frame a maximized or minimized window goes back to.
    fn normal_frame(window: HWND) -> Option<Rect> {
        let mut info = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: the pointer is valid and `length` announces the size of the structure.
        unsafe { GetWindowPlacement(window, &mut info) }.ok()?;
        // Windows counts these from the corner of the work area instead of the monitor.
        let (screen, work) = screen_of(window)?;
        let mut rect = Rect::from(info.rcNormalPosition);
        rect.x = rect.x.saturating_add(work.x - screen.x);
        rect.y = rect.y.saturating_add(work.y - screen.y);
        Some(margin(window).remove_from(rect))
    }

    /// Measured for a normal window. The others have no border to measure, so theirs is calculated.
    fn margin(window: HWND) -> Margin {
        let mut rect = RECT::default();
        // SAFETY: the pointer is valid for the duration of the call.
        let outer = unsafe { GetWindowRect(window, &mut rect) };
        if let (WindowState::Normal, Ok(()), Some(frame)) = (state(window), outer, extended_frame(window)) {
            return Margin::between(rect.into(), frame);
        }
        if !style(window).contains(WS_THICKFRAME) {
            return Margin::default();
        }
        // SAFETY: both functions take a handle or plain numbers.
        let border = unsafe {
            let dpi = GetDpiForWindow(window);
            GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
        };
        // One pixel of it is the line that can be seen.
        let side = (border - 1).max(0);
        Margin {
            left: side,
            top: 0,
            right: side,
            bottom: side,
        }
    }

    /// Every window Explorer knows, with the folder it shows. An error for one that was closed in the
    /// meantime or has not opened its folder yet.
    pub(crate) fn explorer_windows() -> Result<Vec<windows::core::Result<(isize, String)>>> {
        let _com = crate::apps::Com::init();
        // SAFETY: COM is initialised, the id is a static value.
        let windows: IShellWindows =
            unsafe { CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER) }.map_err(WinError::api("ShellWindows"))?;
        // SAFETY: as above.
        let count = unsafe { windows.Count() }.map_err(WinError::api("IShellWindows"))?;
        let describe = |index: i32| {
            // SAFETY: the interfaces are valid, and their texts are freed by `BSTR`.
            unsafe {
                let window: IWebBrowser2 = windows.Item(&index.into())?.cast()?;
                let view: IShellFolderViewDual = window.Document()?.cast()?;
                let folder: Folder2 = view.Folder()?.cast()?;
                let path = folder.Self_()?.Path()?.to_string();
                // Special folders such as OneDrive may only have an address.
                let path = if is_on_drive(&path) {
                    path
                } else {
                    folder_from(&window.LocationURL()?.to_string())
                };
                Ok((window.HWND()?.0, path))
            }
        };
        Ok((0..count).map(describe).collect())
    }

    /// The folder in an address such as `file:///C:/My%20Work`, empty for everything else.
    pub(super) fn folder_from(address: &str) -> String {
        let mut path = [0u16; 2_084];
        let mut len = path.len() as u32;
        // SAFETY: the address outlives the call, and `len` is the size of the buffer.
        let result = unsafe { PathCreateFromUrlW(&HSTRING::from(address), PWSTR(path.as_mut_ptr()), &mut len, 0) };
        result.map_or_else(|_| String::new(), |()| String::from_utf16_lossy(&path[..len as usize]))
    }

    pub fn shown_folders() -> Result<Vec<(isize, String)>> {
        let windows = explorer_windows()?.into_iter().flatten();
        Ok(windows.filter(|(_, folder)| is_on_drive(folder)).collect())
    }

    pub fn program_at(x: i32, y: i32) -> Option<String> {
        let point = Rect::new(x, y, 1, 1);
        // `WindowFromPoint` alone would skip a program that is blocked by its own dialog.
        let window = top_level_windows()
            .into_iter()
            .find(|window| surface(*window).is_some_and(|s| s.rect.contains(&point)) && !is_hole(*window, x, y))?;
        super::process_name(app_process(window))
    }

    /// True where a window with an opacity of its own for every pixel is see-through and lets clicks pass.
    fn is_hole(window: HWND, x: i32, y: i32) -> bool {
        // SAFETY: takes plain numbers, and `GetAncestor` accepts any handle.
        let hit = || unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
        alpha(window, ex_style(window)).is_none() && hit() != window
    }

    pub fn process_exe(pid: u32) -> Option<PathBuf> {
        // SAFETY: opens a handle with the least possible rights, `Owned` closes it.
        let process = unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?) };
        // Long paths are rare, so the big buffer is only tried when the small one is too short.
        [512, 32_768].into_iter().find_map(|capacity| {
            let mut path = vec![0u16; capacity];
            let mut len = capacity as u32;
            // SAFETY: `len` is the size of the buffer, the process handle is open.
            unsafe { QueryFullProcessImageNameW(*process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len) }.ok()?;
            Some(OsString::from_wide(&path[..len as usize]).into())
        })
    }

    /// Checks a handle that came from outside.
    pub(crate) fn window(hwnd: isize) -> Result<HWND> {
        let window = HWND(hwnd as *mut _);
        // SAFETY: IsWindow accepts any value.
        if unsafe { IsWindow(Some(window)) }.as_bool() {
            Ok(window)
        } else {
            Err(WinError::Invalid("the window no longer exists".into()))
        }
    }

    /// Like [`window`], but refuses child windows and everything that belongs to the shell.
    fn app_window(hwnd: isize) -> Result<HWND> {
        let window = window(hwnd)?;
        // SAFETY: the function accepts any handle.
        let is_top_level = unsafe { GetAncestor(window, GA_ROOT) } == window;
        if is_top_level && !is_shell(window) {
            Ok(window)
        } else {
            Err(WinError::Invalid("this is not an app window".into()))
        }
    }

    /// The rules of Alt+Tab, apart from the title.
    fn is_app(window: HWND) -> bool {
        let style = ex_style(window);
        let forced = style.contains(WS_EX_APPWINDOW);
        let helper = style.contains(WS_EX_NOACTIVATE) || has_owner(window);
        is_visible(window) && !style.contains(WS_EX_TOOLWINDOW) && (forced || !helper) && !is_cloaked(window) && !is_shell(window)
    }

    fn is_shell(window: HWND) -> bool {
        SHELL_CLASSES.contains(&class_name(window).as_str())
    }

    fn has_owner(window: HWND) -> bool {
        // SAFETY: the function accepts any handle.
        unsafe { GetWindow(window, GW_OWNER) }.is_ok_and(|owner| !owner.is_invalid())
    }

    /// Everything that is visible on the screen, front to back.
    fn surfaces() -> Vec<Surface> {
        top_level_windows().into_iter().filter_map(surface).collect()
    }

    /// `None` for windows nobody can see and for our own overlay, desk and dock windows.
    fn surface(window: HWND) -> Option<Surface> {
        let style = ex_style(window);
        let own_helper = process_id(window) == std::process::id() && style.contains(WS_EX_TOOLWINDOW);
        let is_desktop = matches!(class_name(window).as_str(), "Progman" | "WorkerW");
        if !is_visible(window) || is_minimized(window) || own_helper || is_desktop || style.contains(WS_EX_TRANSPARENT) {
            return None;
        }
        let alpha = alpha(window, style);
        if alpha == Some(0) || is_cloaked(window) {
            return None;
        }
        let rect = extended_frame(window).filter(|r| !r.is_empty())?;
        Some(Surface {
            hwnd: window.0 as isize,
            rect,
            app: is_app(window),
            opaque: alpha == Some(255),
            maximized: is_maximized_with_frame(window),
        })
    }

    /// Opacity of a whole window, `None` when it differs from pixel to pixel.
    fn alpha(window: HWND, style: WINDOW_EX_STYLE) -> Option<u8> {
        if !style.contains(WS_EX_LAYERED) {
            return Some(255);
        }
        let (mut key, mut alpha, mut flags) = (COLORREF(0), 255, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
        // SAFETY: the three pointers are valid for the duration of the call.
        unsafe { GetLayeredWindowAttributes(window, Some(&mut key), Some(&mut alpha), Some(&mut flags)) }.ok()?;
        if flags.contains(LWA_COLORKEY) {
            return None;
        }
        Some(if flags.contains(LWA_ALPHA) { alpha } else { 255 })
    }

    fn is_maximized_with_frame(window: HWND) -> bool {
        // SAFETY: the function accepts any handle.
        let zoomed = unsafe { IsZoomed(window) }.as_bool();
        let style = style(window);
        zoomed && (style.contains(WS_CAPTION) || style.contains(WS_THICKFRAME))
    }

    fn style(window: HWND) -> WINDOW_STYLE {
        // SAFETY: the function accepts any handle.
        WINDOW_STYLE(unsafe { GetWindowLongPtrW(window, GWL_STYLE) } as u32)
    }

    /// Cloaked windows count as visible, but are not on the screen: suspended store apps and
    /// windows on another virtual desktop.
    fn is_cloaked(window: HWND) -> bool {
        let mut cloaked = 0u32;
        // SAFETY: the attribute is a 32 bit value and the size says so.
        let known = unsafe { DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut cloaked).cast(), size_of::<u32>() as u32) };
        known.is_ok() && cloaked != 0
    }

    /// The window without its invisible resize border and shadow.
    fn extended_frame(window: HWND) -> Option<Rect> {
        let mut rect = RECT::default();
        // SAFETY: the attribute is a RECT and the size says so.
        let framed = unsafe {
            DwmGetWindowAttribute(
                window,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&raw mut rect).cast(),
                size_of::<RECT>() as u32,
            )
        };
        // SAFETY: the pointer is valid for the duration of the call.
        framed.or_else(|_| unsafe { GetWindowRect(window, &mut rect) }).ok()?;
        Some(rect.into())
    }

    /// Brings a window to the front. Windows only grants this to the process that received the
    /// last input. An empty mouse event makes us that process without any visible effect.
    pub(crate) fn bring_to_front(window: HWND) -> bool {
        // SAFETY: the function accepts any handle.
        if unsafe { SetForegroundWindow(window) }.as_bool() && focused_window() == window {
            return true;
        }
        send(&[INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0::default(),
        }]);
        // SAFETY: as above.
        unsafe { SetForegroundWindow(window) }.as_bool()
    }

    /// Presses Win+B, which gives the keyboard to the icons next to the clock of the taskbar.
    pub(crate) fn focus_tray() {
        let (win, b) = (VK_LWIN.0, VK_B.0);
        send(&[(win, true), (b, true), (b, false), (win, false)].map(|(key, down)| key_event(key, down)));
    }

    /// True while the key is held down.
    pub(crate) fn is_down(key: u16) -> bool {
        // SAFETY: takes a plain number. The top bit tells whether the key is down.
        unsafe { GetAsyncKeyState(i32::from(key)) < 0 }
    }

    /// Presses `key` together with `main`, which is Ctrl or Shift.
    fn press(main: u16, key: u16) -> Result<()> {
        let others = if main == vk::CONTROL { &MODIFIERS[2..] } else { &MODIFIERS[..] };
        let held: Vec<u16> = others.iter().copied().filter(|key| is_down(*key)).collect();
        let keys: Vec<INPUT> = chord(main, key, &held)
            .into_iter()
            .map(|(key, down)| key_event(key, down))
            .collect();
        if send(&keys) {
            Ok(())
        } else {
            Err(WinError::api("SendInput")(windows::core::Error::from_thread()))
        }
    }

    fn key_event(key: u16, down: bool) -> INPUT {
        // These share their scan code with other keys. Without the flag Insert is the 0 of the number pad.
        let extended = matches!(VIRTUAL_KEY(key), VK_RCONTROL | VK_RMENU | VK_LWIN | VK_RWIN | VK_INSERT);
        let mut flags = KEYBD_EVENT_FLAGS(0);
        if extended {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if !down {
            flags |= KEYEVENTF_KEYUP;
        }
        // SAFETY: takes plain numbers.
        let scan = unsafe { MapVirtualKeyW(u32::from(key), MAPVK_VK_TO_VSC) } as u16;
        let event = KEYBDINPUT {
            wVk: VIRTUAL_KEY(key),
            wScan: scan,
            dwFlags: flags,
            ..Default::default()
        };
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: event },
        }
    }

    /// True when Windows accepted all events.
    fn send(events: &[INPUT]) -> bool {
        // SAFETY: the slice holds initialised events and the size matches the structure.
        let accepted = unsafe { SendInput(events, size_of::<INPUT>() as i32) };
        accepted as usize == events.len()
    }

    /// Does not wait for the window, so a hung app cannot block us.
    fn show_async(window: HWND, how: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) -> Result<()> {
        // SAFETY: the function accepts any handle.
        unsafe { ShowWindowAsync(window, how) }.ok().map_err(refused("ShowWindowAsync"))
    }

    fn focused_window() -> HWND {
        // SAFETY: takes no arguments.
        unsafe { GetForegroundWindow() }
    }

    fn root_owner(window: HWND) -> HWND {
        // SAFETY: the function accepts any handle.
        unsafe { GetAncestor(window, GA_ROOTOWNER) }
    }

    fn is_visible(window: HWND) -> bool {
        // SAFETY: the function accepts any handle.
        unsafe { IsWindowVisible(window) }.as_bool()
    }

    fn is_minimized(window: HWND) -> bool {
        // SAFETY: the function accepts any handle.
        unsafe { IsIconic(window) }.as_bool()
    }

    pub(crate) fn ex_style(window: HWND) -> WINDOW_EX_STYLE {
        // SAFETY: the function accepts any handle.
        WINDOW_EX_STYLE(unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32)
    }

    pub(crate) fn class_name(window: HWND) -> String {
        // Windows limits class names to 256 characters.
        let mut name = [0u16; 257];
        // SAFETY: the buffer is passed with its length.
        let len = unsafe { GetClassNameW(window, &mut name) };
        String::from_utf16_lossy(&name[..len.max(0) as usize])
    }

    /// Never call this for our own windows, it would wait for the UI thread.
    fn title(window: HWND) -> String {
        let mut text = [0u16; 512];
        // SAFETY: the buffer is passed with its length.
        let len = unsafe { GetWindowTextW(window, &mut text) };
        String::from_utf16_lossy(&text[..len.max(0) as usize])
    }

    pub(crate) fn process_id(window: HWND) -> u32 {
        let mut pid = 0;
        // SAFETY: the pointer is valid for the duration of the call.
        unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        pid
    }

    /// The process of the app, not the one of the frame Windows draws around store apps.
    fn app_process(window: HWND) -> u32 {
        let frame = process_id(window);
        if class_name(window) != STORE_APP_FRAME {
            return frame;
        }
        // SAFETY: the class name is a static, NUL terminated string.
        let content = unsafe { FindWindowExW(Some(window), None, STORE_APP_CONTENT, None) };
        content.map(process_id).ok().filter(|pid| *pid != 0).unwrap_or(frame)
    }

    /// File name and full path of a program.
    fn program(pid: u32) -> (String, String) {
        let exe = process_exe(pid).unwrap_or_default();
        let name = exe.file_name().unwrap_or_default().to_string_lossy().into_owned();
        (name, exe.to_string_lossy().into_owned())
    }

    /// All top-level windows from front to back.
    fn top_level_windows() -> Vec<HWND> {
        unsafe extern "system" fn push(window: HWND, list: LPARAM) -> BOOL {
            // SAFETY: `list` points to the vector below, which outlives the enumeration.
            unsafe { (*(list.0 as *mut Vec<HWND>)).push(window) };
            true.into()
        }
        let mut list: Vec<HWND> = Vec::new();
        // SAFETY: the callback only runs during this call and gets a valid pointer to `list`.
        let _ = unsafe { EnumWindows(Some(push), LPARAM(&raw mut list as isize)) };
        list
    }

    #[cfg(test)]
    mod tests {
        use super::super::testing::*;
        use super::*;
        use crate::monitors;
        use std::process::{Child, Command};
        use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
        use windows::Win32::UI::WindowsAndMessaging::{
            SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, ShowWindow, HWND_BOTTOM, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
            SWP_NOSIZE, SW_HIDE, SW_MAXIMIZE, WS_OVERLAPPEDWINDOW, WS_POPUP,
        };

        /// Another copy of the test program that only shows a window, see [`foreign_window`].
        struct OtherApp {
            process: Child,
            hwnd: isize,
        }

        impl OtherApp {
            fn start(title: &str) -> Self {
                Self::start_as("NobleForeign", title)
            }

            fn start_as(class: &str, title: &str) -> Self {
                let mut command = Command::new(std::env::current_exe().unwrap());
                command
                    .args(["--exact", "appwindows::imp::tests::foreign_window"])
                    .env(FOREIGN_TITLE, title)
                    .env(FOREIGN_CLASS, class);
                let mut process = command.stdout(std::process::Stdio::null()).spawn().unwrap();
                let find = || list().into_iter().find(|w| w.title == title).map(|w| w.hwnd);
                if !wait_until(|| find().is_some()) {
                    let _ = process.kill();
                    panic!("the window of the other app did not show up");
                }
                Self {
                    process,
                    hwnd: find().unwrap(),
                }
            }

            fn entry(&self) -> Option<AppWindow> {
                list().into_iter().find(|w| w.hwnd == self.hwnd)
            }

            fn title(&self) -> String {
                title(HWND(self.hwnd as *mut _))
            }
        }

        impl Drop for OtherApp {
            fn drop(&mut self) {
                let _ = self.process.kill();
                let _ = self.process.wait();
            }
        }

        const FOREIGN_TITLE: &str = "NOBLE_TEST_WINDOW";
        const FOREIGN_CLASS: &str = "NOBLE_TEST_CLASS";

        /// Not a test of its own: the program that [`OtherApp`] starts. It writes shortcuts
        /// into its title and ends when its window is closed.
        #[test]
        fn foreign_window() {
            let Ok(title) = std::env::var(FOREIGN_TITLE) else { return };
            let class = std::env::var(FOREIGN_CLASS).unwrap();
            let window = TestWindow::new(&class, &title, Rect::new(300, 200, 500, 400), WS_OVERLAPPEDWINDOW);
            wait_until_or(Duration::from_secs(30), || {
                pump();
                // SAFETY: the function accepts any handle.
                !unsafe { IsWindow(Some(window.0)) }.as_bool()
            });
        }

        #[test]
        fn lists_and_controls_a_window_of_another_app() {
            let _desktop = desktop_lock();
            let app = OtherApp::start("Noble other app");
            let entry = app.entry().unwrap();
            assert!(entry.process.starts_with("noble_win"), "{entry:?}");
            assert!(
                entry.exe.ends_with(&entry.process) && PathBuf::from(&entry.exe).is_file(),
                "{entry:?}"
            );
            assert!(!entry.minimized);

            minimize(app.hwnd).unwrap();
            assert!(wait_until(|| app.entry().is_some_and(|w| w.minimized && !w.focused)));

            activate(app.hwnd).unwrap();
            assert!(wait_until(|| app.entry().is_some_and(|w| !w.minimized && w.focused)));
            let front = foreground().unwrap();
            assert_eq!(
                (front.hwnd, front.title.as_str(), &front.process),
                (app.hwnd, "Noble other app", &entry.process)
            );
            assert_eq!(front.pid, app.process.id());

            close(app.hwnd).unwrap();
            assert!(wait_until(|| app.entry().is_none()));
            // The window is hidden first and destroyed a moment later.
            assert!(wait_until(|| close(app.hwnd).is_err()));
        }

        #[test]
        fn shortcuts_reach_only_the_expected_window() {
            let _desktop = desktop_lock();
            let app = OtherApp::start("Noble shortcuts");
            activate(app.hwnd).unwrap();
            assert!(wait_until(|| foreground().is_some_and(|f| f.hwnd == app.hwnd)));

            assert!(!send_ctrl_w(app.hwnd, "Another tab").unwrap());
            sleep(Duration::from_millis(100));
            assert_eq!(app.title(), "Noble shortcuts");

            assert!(send_ctrl_w(app.hwnd, "Noble shortcuts").unwrap());
            assert!(wait_until(|| app.title() == "Ctrl+W"), "{}", app.title());

            let other = TestWindow::new("NobleInFront", "In front", Rect::new(0, 0, 300, 300), WS_OVERLAPPEDWINDOW);
            assert!(bring_to_front(other.0));
            assert!(!send_ctrl_w(app.hwnd, "Ctrl+W").unwrap());

            paste_into(app.hwnd).unwrap();
            assert!(wait_until(|| app.title() == "Ctrl+V"), "{}", app.title());
        }

        #[test]
        fn some_terminals_get_shift_insert() {
            let _desktop = desktop_lock();
            let app = OtherApp::start_as("mintty", "Noble terminal");
            paste_into(app.hwnd).unwrap();
            assert!(wait_until(|| app.title() == "Shift+Insert"), "{}", app.title());
        }

        #[test]
        fn the_kind_of_a_window_names_its_program() {
            let _desktop = desktop_lock();
            let app = OtherApp::start("Noble kind");
            let found = kind(app.hwnd).unwrap();
            assert_eq!(found.class, "NobleForeign");
            assert_eq!(found.process, app.entry().unwrap().process.to_lowercase());
            for gone in [0, 1, -1] {
                assert_eq!(kind(gone), None, "{gone}");
            }
        }

        fn is_near(a: Rect, b: Rect) -> bool {
            [(a.x, b.x), (a.y, b.y), (a.w, b.w), (a.h, b.h)]
                .iter()
                .all(|(a, b)| a.abs_diff(*b) <= 2)
        }

        /// Places the window the way the workspaces do, and returns where it is then.
        fn bring(app: &OtherApp, wanted: WindowState, rect: Rect) -> Placement {
            let arrived =
                || placement(app.hwnd).is_ok_and(|now| now.state == wanted && (wanted != WindowState::Normal || is_near(now.rect, rect)));
            let is_right = (0..4).any(|_| {
                place(app.hwnd, wanted, rect).unwrap();
                wait_until_or(Duration::from_millis(800), arrived)
            });
            let now = placement(app.hwnd).unwrap();
            assert!(is_right, "{wanted:?} {rect:?}: {now:?}");
            now
        }

        #[test]
        fn a_window_goes_to_its_place() {
            let _desktop = desktop_lock();
            let app = OtherApp::start("Noble place");
            let work = monitors::list()[0].work_area();
            let half = bring(&app, WindowState::Normal, Rect::new(work.x, work.y, work.w / 2, work.h));
            assert!(half.resizable && !half.bare);
            assert_eq!((half.pid, half.shown), (app.process.id(), half.rect));

            let corner = Rect::new(work.x + 40, work.y + 30, 400, 300);
            for state in [WindowState::Maximized, WindowState::Minimized, WindowState::Maximized] {
                let now = bring(&app, state, corner);
                assert_eq!(now.shown.contains(&work), state == WindowState::Maximized, "{now:?}");
            }
            bring(&app, WindowState::Normal, corner);
        }

        #[test]
        #[ignore = "Wine forgets the place behind a maximized window"]
        fn the_place_behind_a_window_is_kept_on_real_windows() {
            let _desktop = desktop_lock();
            let app = OtherApp::start("Noble behind");
            let work = monitors::list()[0].work_area();
            let corner = Rect::new(work.x + 40, work.y + 30, 400, 300);
            for state in [WindowState::Maximized, WindowState::Minimized] {
                let now = bring(&app, state, corner);
                assert!(is_near(now.rect, corner), "{state:?}: {now:?}");
            }
        }

        #[test]
        fn a_placed_window_comes_to_the_front() {
            let _desktop = desktop_lock();
            let app = OtherApp::start("Noble raise");
            let area = Rect::new(80, 80, 420, 320);
            let cover = TestWindow::new("NobleCover", "Cover", Rect::new(0, 0, 700, 600), WS_OVERLAPPEDWINDOW);
            assert!(bring_to_front(cover.0));
            place(app.hwnd, WindowState::Normal, area).unwrap();
            let is_in_front = || {
                pump();
                let order = top_level_windows();
                let position = |hwnd: isize| order.iter().position(|window| window.0 as isize == hwnd);
                position(app.hwnd) < position(cover.id())
            };
            assert!(wait_until(is_in_front));
            assert_eq!(focused_window(), cover.0, "the focus stays where it is");
            assert!(wait_until(|| !ex_style(HWND(app.hwnd as *mut _)).contains(WS_EX_TOPMOST)));
        }

        #[test]
        fn our_panels_are_only_open_in_between() {
            let _desktop = desktop_lock();
            let area = Rect::new(60, 60, 300, 200);
            let works_in = |window: &TestWindow| {
                window.show();
                assert!(bring_to_front(window.0));
                working_window()
            };
            let hub = TestWindow::new("NobleHub", "Hub", area, WS_OVERLAPPEDWINDOW);
            assert_eq!(works_in(&hub), Some(0));
            let panel = TestWindow::create("NoblePanel", "Panel", area, WS_POPUP, WS_EX_TOOLWINDOW, None);
            assert_eq!(works_in(&panel), None);
            let widget = TestWindow::create("NobleWidget", "Widget", area, WS_POPUP, WS_EX_TOOLWINDOW, Some(hub.0));
            assert_eq!(works_in(&widget), Some(0));
        }

        #[test]
        fn finds_the_program_at_a_place() {
            let _desktop = desktop_lock();
            let screen = monitors::list().remove(0);
            let (x, y) = (screen.x + 200, screen.y + 200);
            let own = process_name(std::process::id());
            let raise = |window: &TestWindow| {
                // SAFETY: the window exists.
                unsafe { SetWindowPos(window.0, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) }.unwrap();
            };
            let window = TestWindow::new("NobleAt", "At", Rect::new(x - 50, y - 50, 100, 100), WS_POPUP);
            raise(&window);
            assert_eq!(program_at(x, y), own);
            assert_eq!(program_at(screen.x - 30_000, y), None);

            // A dialog blocks its window, which is then skipped by Windows, but not by us.
            // SAFETY: the window exists.
            let _ = unsafe { EnableWindow(window.0, false) };
            assert_eq!(program_at(x, y), own);
            // SAFETY: as above.
            let _ = unsafe { ShowWindow(window.0, SW_HIDE) };
            let below = program_at(x, y);
            let through = TestWindow::create(
                "NobleAt",
                "Through",
                screen.bounds(),
                WS_POPUP,
                WS_EX_LAYERED | WS_EX_TRANSPARENT,
                None,
            );
            // SAFETY: as above.
            unsafe { SetLayeredWindowAttributes(through.0, COLORREF(0), 255, LWA_ALPHA) }.unwrap();
            through.show();
            raise(&through);
            assert_eq!(program_at(x, y), below, "clicks go through this one");
        }

        #[test]
        fn alt_tab_rules() {
            let _desktop = desktop_lock();
            let area = Rect::new(50, 60, 300, 200);
            let normal = TestWindow::new("NobleRules", "Normal", area, WS_OVERLAPPEDWINDOW);
            assert!(is_app(normal.0));
            assert!(!list().iter().any(|w| w.hwnd == normal.id()), "our own windows are not listed");

            let hidden = TestWindow::create("NobleRules", "Hidden", area, WS_POPUP, WINDOW_EX_STYLE(0), None);
            assert!(!is_app(hidden.0));

            let with_style = |style| {
                let window = TestWindow::create("NobleRules", "Styled", area, WS_POPUP, style, None);
                window.show();
                is_app(window.0)
            };
            assert!(with_style(WINDOW_EX_STYLE(0)));
            assert!(!with_style(WS_EX_TOOLWINDOW));
            assert!(!with_style(WS_EX_NOACTIVATE));
            assert!(with_style(WS_EX_NOACTIVATE | WS_EX_APPWINDOW));

            let owned = TestWindow::create("NobleRules", "Dialog", area, WS_POPUP, WINDOW_EX_STYLE(0), Some(normal.0));
            owned.show();
            assert!(!is_app(owned.0));

            let desktop = TestWindow::new("WorkerW", "Desktop", area, WS_POPUP);
            assert!(!is_app(desktop.0));
            assert!(close(desktop.id()).is_err());
        }

        #[test]
        fn stale_and_foreign_handles_are_refused() {
            for hwnd in [0, -1, 0x7FFF_FFF0] {
                assert!(activate(hwnd).is_err());
                assert!(minimize(hwnd).is_err());
                assert!(close(hwnd).is_err());
                assert!(paste_into(hwnd).is_err());
                assert!(send_ctrl_w(hwnd, "").is_err());
                assert!(placement(hwnd).is_err());
                assert!(place(hwnd, WindowState::Normal, Rect::new(0, 0, 300, 200)).is_err());
            }
        }

        #[test]
        fn geometry_of_real_windows() {
            let _desktop = desktop_lock();
            let screen = monitors::list().remove(0);
            let raise = |window: &TestWindow| {
                let keep_size = SWP_NOMOVE | SWP_NOSIZE;
                // Topmost, because other programs may cover the screen of the test machine.
                // SAFETY: the window exists.
                unsafe { SetWindowPos(window.0, Some(HWND_TOPMOST), 0, 0, 0, 0, keep_size) }.unwrap();
            };
            let back = TestWindow::new("NobleGeometry", "Back", Rect::new(100, 200, 500, 300), WS_POPUP);
            raise(&back);
            let front = TestWindow::new("NobleGeometry", "Front", Rect::new(300, 150, 100, 200), WS_POPUP);
            raise(&front);
            let platforms = platforms(&screen);
            let spans: Vec<_> = platforms
                .iter()
                .filter(|p| p.hwnd == back.id())
                .map(|p| (p.x * screen.scale, p.w * screen.scale))
                .collect();
            let layers: Vec<_> = surfaces().iter().map(|s| testing::describe(HWND(s.hwnd as _))).collect();
            assert_eq!(spans, [(100.0, 200.0), (400.0, 200.0)], "{layers:#?}");
            assert!(!is_fullscreen(&screen));
            assert!(!is_covered(&screen));

            let full = TestWindow::new("NobleGeometry", "Game", screen.bounds(), WS_POPUP);
            raise(&full);
            assert!(is_fullscreen(&screen));
            assert!(is_covered(&screen));
            assert!(platforms_of(&screen, &back).is_empty());

            minimize(full.id()).unwrap();
            pump();
            assert!(!is_fullscreen(&screen));
        }

        fn platforms_of(screen: &Monitor, window: &TestWindow) -> Vec<PlatformRect> {
            platforms(screen).into_iter().filter(|p| p.hwnd == window.id()).collect()
        }

        #[test]
        fn a_maximized_window_covers_but_is_not_fullscreen() {
            let _desktop = desktop_lock();
            let screen = monitors::list().remove(0);
            let window = TestWindow::new("NobleMaximized", "Editor", Rect::new(10, 10, 400, 300), WS_OVERLAPPEDWINDOW);
            show_async(window.0, SW_MAXIMIZE).unwrap();
            pump();
            assert!(is_covered(&screen));
            assert!(!is_fullscreen(&screen));

            // Players take the frame away. Then the same size is fullscreen.
            // SAFETY: the window belongs to this thread.
            unsafe {
                let style = GetWindowLongPtrW(window.0, GWL_STYLE);
                SetWindowLongPtrW(window.0, GWL_STYLE, style & !((WS_CAPTION | WS_THICKFRAME).0 as isize));
                assert!(IsZoomed(window.0).as_bool());
            }
            assert!(!is_maximized_with_frame(window.0));
        }

        #[test]
        fn a_lifted_window_is_covered_by_what_lies_in_front_of_it() {
            let _desktop = desktop_lock();
            let screen = monitors::list().remove(0);
            let place = |window: HWND, after: HWND| {
                let only_order = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                // SAFETY: the window exists.
                unsafe { SetWindowPos(window, Some(after), 0, 0, 0, 0, only_order) }.unwrap();
            };
            let program = TestWindow::new("NobleProgram", "Editor", screen.bounds(), WS_POPUP);
            let view = TestWindow::create("NobleView", "View", screen.work_area(), WS_POPUP, WS_EX_TOOLWINDOW, None);
            view.show();
            place(view.0, program.0);
            assert!(is_covered(&screen) && is_covered_over(view.id(), &screen));
            place(program.0, view.0);
            assert!(is_covered(&screen) && !is_covered_over(view.id(), &screen));
            // Behind everything else that is open on this PC.
            place(view.0, HWND_BOTTOM);
            assert!(!is_above_programs(view.id()));
            place(program.0, HWND_BOTTOM);
            assert!(is_above_programs(view.id()));
            minimize(program.id()).unwrap();
            pump();
            assert!(!is_above_programs(view.id()), "there is nothing below it any more");
            assert!(!is_above_programs(0));
        }

        #[test]
        fn invisible_overlays_hide_nothing() {
            let _desktop = desktop_lock();
            let screen = monitors::list().remove(0);
            let overlay = |style, alpha| {
                let window = TestWindow::create("NobleLayer", "Overlay", screen.bounds(), WS_POPUP, WS_EX_LAYERED | style, None);
                // SAFETY: the window exists.
                unsafe { SetLayeredWindowAttributes(window.0, COLORREF(0), alpha, LWA_ALPHA) }.unwrap();
                window.show();
                // SAFETY: as above.
                unsafe { SetWindowPos(window.0, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) }.unwrap();
                window
            };
            let click_through = overlay(WS_EX_TRANSPARENT, 255);
            assert!(surface(click_through.0).is_none());
            let faded_out = overlay(WINDOW_EX_STYLE(0), 0);
            assert!(surface(faded_out.0).is_none());
            let own_helper = overlay(WS_EX_TOOLWINDOW, 255);
            assert!(surface(own_helper.0).is_none());
            let glass = overlay(WINDOW_EX_STYLE(0), 128);
            assert!(!surface(glass.0).unwrap().opaque);
            assert!(!is_covered(&screen));
            let solid = overlay(WINDOW_EX_STYLE(0), 255);
            assert!(surface(solid.0).unwrap().opaque);
            assert!(is_covered(&screen));
        }

        #[test]
        fn knows_the_running_test_program() {
            let own = process_exe(std::process::id()).unwrap();
            assert_eq!(own.file_name(), std::env::current_exe().unwrap().file_name());
            assert_eq!(
                process_name(std::process::id()).unwrap(),
                own.file_name().unwrap().to_string_lossy()
            );
            assert_eq!(process_exe(0), None);
            assert_eq!(process_name(u32::MAX - 3), None);
        }
    }
}

/// Windows for the tests of this crate.
#[cfg(all(test, windows))]
pub(crate) mod testing {
    use super::{vk, Rect};
    use std::sync::{Mutex, MutexGuard, PoisonError};
    use std::time::{Duration, Instant};
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetWindowRect, PeekMessageW, RegisterClassW, SetWindowTextW,
        ShowWindow, MSG, PM_REMOVE, SW_SHOWNA, WINDOW_EX_STYLE, WINDOW_STYLE, WM_KEYDOWN, WNDCLASSW,
    };

    /// Focus, clipboard and window order exist once per desktop, so tests that depend on them
    /// take turns.
    pub(crate) fn desktop_lock() -> MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tells in a failed test which window was in the way.
    pub(crate) fn describe(window: HWND) -> String {
        let mut rect = Default::default();
        // SAFETY: the pointer is valid for the duration of the call.
        let _ = unsafe { GetWindowRect(window, &mut rect) };
        let process = super::process_name(super::imp::process_id(window)).unwrap_or_default();
        format!(
            "{:?} {} {process} {:#x} {rect:?}",
            window.0,
            super::imp::class_name(window),
            super::imp::ex_style(window).0
        )
    }

    /// A window that disappears at the end of the test.
    pub(crate) struct TestWindow(pub HWND);

    impl TestWindow {
        /// A visible top-level window.
        pub(crate) fn new(class: &str, title: &str, area: Rect, style: WINDOW_STYLE) -> Self {
            let window = Self::create(class, title, area, style, WINDOW_EX_STYLE(0), None);
            window.show();
            window
        }

        pub(crate) fn create(
            class: &str,
            title: &str,
            area: Rect,
            style: WINDOW_STYLE,
            ex_style: WINDOW_EX_STYLE,
            parent: Option<HWND>,
        ) -> Self {
            let class = HSTRING::from(class);
            let description = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                lpszClassName: PCWSTR(class.as_ptr()),
                ..Default::default()
            };
            // SAFETY: the name outlives the call. Registering a class twice fails without harm.
            unsafe { RegisterClassW(&description) };
            let title = HSTRING::from(title);
            // SAFETY: the strings outlive the call.
            let window = unsafe {
                CreateWindowExW(
                    ex_style, &class, &title, style, area.x, area.y, area.w, area.h, parent, None, None, None,
                )
            };
            Self(window.unwrap())
        }

        pub(crate) fn show(&self) {
            // SAFETY: the window exists.
            let _ = unsafe { ShowWindow(self.0, SW_SHOWNA) };
            pump();
        }

        pub(crate) fn id(&self) -> isize {
            self.0 .0 as isize
        }
    }

    impl Drop for TestWindow {
        fn drop(&mut self) {
            // SAFETY: fails without harm when the window is gone already.
            let _ = unsafe { DestroyWindow(self.0) };
        }
    }

    /// Writes shortcuts into the title, so another process can see that they arrived.
    unsafe extern "system" fn window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if message == WM_KEYDOWN {
            // SAFETY: takes a plain number.
            let is_held = |key: u16| unsafe { GetKeyState(i32::from(key)) } < 0;
            // The flag of an extended key tells Insert from the number pad.
            let is_extended = lparam.0 & (1 << 24) != 0;
            let shortcut = [
                (vk::CONTROL, vk::V, "Ctrl+V"),
                (vk::CONTROL, vk::W, "Ctrl+W"),
                (vk::SHIFT, vk::INSERT, "Shift+Insert"),
            ]
            .into_iter()
            .find(|(main, key, _)| usize::from(*key) == wparam.0 && is_held(*main) && is_extended == (*key == vk::INSERT));
            if let Some((.., name)) = shortcut {
                // SAFETY: the window belongs to this thread.
                let _ = unsafe { SetWindowTextW(window, &HSTRING::from(name)) };
            }
        }
        // SAFETY: passes the arguments on unchanged.
        unsafe { DefWindowProcW(window, message, wparam, lparam) }
    }

    /// Handles all waiting messages of this thread.
    pub(crate) fn pump() {
        let mut message = MSG::default();
        // SAFETY: the pointer is valid, and the message comes straight from the queue.
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            // SAFETY: as above.
            unsafe { DispatchMessageW(&message) };
        }
    }

    pub(crate) fn wait_until(condition: impl FnMut() -> bool) -> bool {
        wait_until_or(Duration::from_secs(5), condition)
    }

    pub(crate) fn wait_until_or(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
        let end = Instant::now() + timeout;
        while !condition() {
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
    use crate::monitors::tests::monitor;

    /// 1920 x 1080 with a taskbar at the bottom.
    fn screen() -> Monitor {
        monitor(Rect::new(0, 0, 1920, 1080), true)
    }

    fn surface(hwnd: isize, rect: Rect) -> Surface {
        Surface {
            hwnd,
            rect,
            app: true,
            opaque: true,
            maximized: false,
        }
    }

    /// Left end and width of the platforms of one window.
    fn spans(platforms: &[PlatformRect], hwnd: isize) -> Vec<(f64, f64)> {
        platforms.iter().filter(|p| p.hwnd == hwnd).map(|p| (p.x, p.w)).collect()
    }

    #[test]
    fn only_folders_on_a_drive_count() {
        for folder in [r"C:\", r"d:\Übung 100%\a#b"] {
            assert!(is_on_drive(folder), "{folder}");
        }
        for other in ["", "C", "C:", r"Ü:\", r"\\server\share", "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"] {
            assert!(!is_on_drive(other), "{other}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_folder_can_come_from_its_address() {
        for (address, folder) in [
            ("file:///C:/My%20Work/a%23b", r"C:\My Work\a#b"),
            ("file:///D:/%DCbung%20100%25", r"D:\Übung 100%"),
            ("", ""),
        ] {
            assert_eq!(imp::folder_from(address), folder, "{address}");
        }
    }

    #[test]
    fn the_invisible_border_is_added_and_removed() {
        // Measured on Windows with 100 %.
        let (window, frame) = (Rect::new(93, 100, 814, 607), Rect::new(100, 100, 800, 600));
        let margin = Margin::between(window, frame);
        assert_eq!((margin.add_to(frame), margin.remove_from(window)), (window, frame));
        assert_eq!(Margin::default().add_to(frame), frame);
        assert_eq!(margin.remove_from(Rect::new(0, 0, 3, 3)).w, 0);
    }

    #[test]
    fn a_free_window_is_one_platform() {
        let platforms = visible_top_edges(&[surface(1, Rect::new(100, 200, 800, 300))], &screen());
        assert_eq!(
            platforms,
            [PlatformRect {
                hwnd: 1,
                x: 100.0,
                y: 200.0,
                w: 800.0,
                h: 300.0
            }]
        );
    }

    #[test]
    fn a_window_in_front_splits_the_edge() {
        let front = surface(1, Rect::new(300, 100, 200, 400));
        let back = surface(2, Rect::new(100, 200, 800, 300));
        let platforms = visible_top_edges(&[front, back], &screen());
        assert_eq!(spans(&platforms, 1), [(300.0, 200.0)]);
        assert_eq!(spans(&platforms, 2), [(100.0, 200.0), (500.0, 400.0)]);
    }

    #[test]
    fn windows_behind_or_beside_hide_nothing() {
        let window = surface(1, Rect::new(100, 200, 800, 300));
        let below_the_edge = surface(2, Rect::new(0, 201, 1000, 100));
        let ends_at_the_edge = surface(3, Rect::new(0, 100, 1000, 100));
        let behind = surface(4, Rect::new(0, 50, 1000, 900));
        let platforms = visible_top_edges(&[below_the_edge, ends_at_the_edge, window, behind], &screen());
        assert_eq!(spans(&platforms, 1), [(100.0, 800.0)]);
    }

    #[test]
    fn hidden_and_tiny_pieces_are_no_platform() {
        let front = surface(1, Rect::new(120, 100, 780, 400));
        let back = surface(2, Rect::new(100, 200, 800, 300));
        assert!(spans(&visible_top_edges(&[front, back], &screen()), 2).is_empty());
    }

    #[test]
    fn taskbar_hides_windows_but_is_no_platform() {
        let taskbar = Surface {
            app: false,
            ..surface(1, Rect::new(0, 1040, 1920, 40))
        };
        let behind = surface(2, Rect::new(100, 1050, 800, 300));
        assert!(visible_top_edges(&[taskbar, behind], &screen()).is_empty());
    }

    #[test]
    fn nothing_stands_on_the_edge_of_the_dock() {
        let left = Monitor {
            work_x: 76,
            work_width: 1844,
            ..screen()
        };
        assert_eq!(
            spans(&visible_top_edges(&[surface(1, Rect::new(0, 200, 500, 300))], &left), 1),
            [(76.0, 424.0)]
        );
        let top = Monitor {
            work_y: 76,
            work_height: 1004,
            ..screen()
        };
        for y in [40, 76] {
            assert!(visible_top_edges(&[surface(1, Rect::new(100, y, 500, 300))], &top).is_empty());
        }
    }

    #[test]
    fn platforms_are_relative_to_their_monitor_in_css_pixels() {
        let right = Monitor {
            scale: 1.5,
            ..monitor(Rect::new(1920, -300, 1500, 900), false)
        };
        let across = surface(1, Rect::new(1800, 0, 420, 2000));
        let elsewhere = surface(2, Rect::new(0, 100, 500, 500));
        let maximized = surface(3, Rect::new(1920, -300, 1500, 860));
        let platforms = visible_top_edges(&[elsewhere, across, maximized], &right);
        assert_eq!(
            platforms,
            [PlatformRect {
                hwnd: 1,
                x: 0.0,
                y: 200.0,
                w: 200.0,
                h: 400.0
            }]
        );
    }

    fn is_full(surfaces: &[Surface], monitor: &Monitor) -> bool {
        fullscreen(surfaces, monitor).is_some()
    }

    #[test]
    fn a_game_is_left_for_the_start_menu_but_not_for_another_monitor() {
        const SMALL: Rect = Rect::new(600, 300, 640, 600);
        let left = |class: &str, rect: Rect| {
            let focus = Focus {
                same_app: false,
                own_panel: false,
                class,
                rect,
            };
            has_left(&focus, &screen())
        };
        let (yes, no) = (Some(true), Some(false));
        assert_eq!(left("Windows.UI.Core.CoreWindow", SMALL), yes, "the start menu");
        assert_eq!(
            left("Windows.UI.Core.CoreWindow", screen().bounds()),
            yes,
            "one as large as the screen"
        );
        assert_eq!(left("Notepad", SMALL), yes);
        assert_eq!(left("Notepad", Rect::new(2000, 0, 640, 480)), no, "on the monitor to the right");
        let layer = left("Chrome_WidgetWin_1", screen().bounds());
        assert_eq!(layer, no, "a layer of another program above the game");
        assert_eq!(left("Progman", screen().bounds()), None, "the desktop is on every monitor");
        assert_eq!(left("ForegroundStaging", Rect::new(0, 0, 0, 0)), None, "Alt+Tab");
        let of = |same_app, own_panel| Focus {
            same_app,
            own_panel,
            class: "C",
            rect: SMALL,
        };
        assert_eq!(has_left(&of(true, false), &screen()), no, "a dialog of the game");
        assert_eq!(has_left(&of(false, true), &screen()), None, "the palette or a click on the dock");
    }

    #[test]
    fn borderless_windows_are_fullscreen_maximized_ones_are_not() {
        let screen = screen();
        let full = surface(1, screen.bounds());
        let maximized = Surface {
            maximized: true,
            ..surface(2, screen.work_area())
        };
        let small = surface(3, Rect::new(10, 10, 300, 300));
        assert!(is_full(&[full], &screen));
        assert!(is_full(&[small, full], &screen));
        assert!(!is_full(&[maximized, full], &screen));
        assert!(!is_full(&[small], &screen));
        assert!(!is_full(&[], &screen));
    }

    #[test]
    fn without_a_taskbar_a_maximized_window_is_not_fullscreen() {
        let screen = Monitor {
            work_height: 1080,
            ..screen()
        };
        let window = surface(1, screen.bounds());
        assert!(!is_full(&[Surface { maximized: true, ..window }], &screen));
        assert!(is_full(&[window], &screen));
    }

    #[test]
    fn fullscreen_on_another_monitor_does_not_count() {
        let right = monitor(Rect::new(1920, 0, 1920, 1080), false);
        assert!(!is_full(&[surface(1, right.bounds())], &screen()));
        assert!(is_full(&[surface(1, right.bounds())], &right));
    }

    #[test]
    fn snapped_windows_cover_the_wallpaper_together() {
        let left = surface(1, Rect::new(0, 0, 959, 1040));
        let top_right = surface(2, Rect::new(961, 0, 959, 519));
        let bottom_right = surface(3, Rect::new(961, 521, 959, 519));
        assert!(covers_work_area(&[left, top_right, bottom_right], &screen()));
        assert!(!covers_work_area(&[left, top_right], &screen()));
        assert!(!covers_work_area(&[], &screen()));
    }

    #[test]
    fn title_bars_at_the_top_are_noticed() {
        const REACH: f64 = 200.0;
        let taken = |window: Surface| takes_top(&[window], &screen(), REACH);
        let maximized = surface(1, screen().work_area());
        assert!(taken(maximized));
        assert!(taken(surface(1, Rect::new(0, 0, 960, 1040))), "snapped to the left half");
        assert!(taken(surface(1, Rect::new(-8, -8, 1936, 1056))), "with the invisible frame");
        assert!(!taken(surface(1, Rect::new(300, 80, 1200, 700))), "a window below the edge");
        assert!(!taken(surface(1, Rect::new(0, 0, 700, 520))), "a corner");
        assert!(!taken(Surface { app: false, ..maximized }), "the desktop or the taskbar");
        assert!(!taken(surface(1, Rect::new(1920, 0, 1920, 1080))), "another monitor");
        assert!(!takes_top(&[], &screen(), REACH));
        let sharp = Monitor { scale: 2.0, ..screen() };
        assert!(
            takes_top(&[surface(1, Rect::new(0, 0, 700, 520))], &sharp, REACH),
            "the reach grows with the scale"
        );
    }

    #[test]
    fn windows_side_by_side_do_not_overlap() {
        let left = Rect::new(0, 0, 1920, 1080);
        assert!(overlap(left, Rect::new(1900, 1000, 500, 500)));
        assert!(!overlap(left, Rect::new(1920, 0, 1920, 1080)) && !overlap(left, Rect::new(0, -40, 1920, 40)));
    }

    #[test]
    fn translucent_windows_do_not_cover() {
        let glass = Surface {
            opaque: false,
            ..surface(1, screen().bounds())
        };
        assert!(!covers_work_area(&[glass], &screen()));
    }

    #[test]
    fn cutting_a_hole_leaves_four_parts() {
        let rect = Rect::new(0, 0, 100, 100);
        let parts: Vec<_> = without_rect(rect, Rect::new(20, 30, 40, 50)).collect();
        assert_eq!(parts.len(), 4);
        assert_eq!(parts.iter().map(|r| r.w * r.h).sum::<i32>(), 100 * 100 - 40 * 50);
        assert_eq!(without_rect(rect, Rect::new(100, 0, 50, 50)).collect::<Vec<_>>(), [rect]);
        assert_eq!(without_rect(rect, rect).count(), 0);
    }

    #[test]
    fn held_modifiers_are_released_after_ctrl_went_down() {
        assert_eq!(
            chord(vk::CONTROL, vk::V, &[]),
            [(vk::CONTROL, true), (vk::V, true), (vk::V, false), (vk::CONTROL, false)]
        );
        let (shift, windows) = (0xA0, 0x5B);
        let keys = chord(vk::CONTROL, vk::W, &[shift, windows]);
        assert_eq!(keys[..4], [(vk::CONTROL, true), (shift, false), (windows, false), (vk::W, true)]);
    }

    #[test]
    fn shift_goes_down_alone() {
        let insert = [(vk::SHIFT, true), (vk::INSERT, true), (vk::INSERT, false), (vk::SHIFT, false)];
        assert_eq!(chord(vk::SHIFT, vk::INSERT, &[]), insert);
        // Ctrl of Ctrl+3, and Alt.
        let held = [0xA2, 0xA4];
        let keys = chord(vk::SHIFT, vk::INSERT, &held);
        assert_eq!(keys[..4], [(vk::CONTROL, true), (0xA2, false), (0xA4, false), (vk::CONTROL, false)]);
        assert_eq!(keys[4..], insert);
    }

    #[test]
    fn json_matches_the_ui_types() {
        let window = AppWindow {
            hwnd: 5,
            title: "T".into(),
            process: "p.exe".into(),
            exe: "C:\\p.exe".into(),
            app_id: "P_1!App".into(),
            minimized: false,
            focused: true,
            monitor: 1,
        };
        let expected = serde_json::json!({ "hwnd": 5, "title": "T", "process": "p.exe", "exe": "C:\\p.exe", "appId": "P_1!App", "minimized": false, "focused": true, "monitor": 1 });
        assert_eq!(serde_json::to_value(window).unwrap(), expected);
        let platform = PlatformRect {
            hwnd: 5,
            x: 1.0,
            y: 2.0,
            w: 3.0,
            h: 4.0,
        };
        assert_eq!(
            serde_json::to_value(platform).unwrap(),
            serde_json::json!({ "hwnd": 5, "x": 1.0, "y": 2.0, "w": 3.0, "h": 4.0 })
        );
    }
}
