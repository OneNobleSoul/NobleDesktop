//! A borderless window above all others that only shows a picture. It is left out of captures before anybody
//! can see it. Its owner reads the messages in a loop, so nothing has to be stored with the window.

use super::shot::Shot;
use crate::monitors::Rect;
use crate::{Result, WinError};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_CLOAK, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{BeginPaint, BitBlt, EndPaint, InvalidateRect, HDC, PAINTSTRUCT, SRCCOPY};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, LoadCursorW, PostMessageW, RegisterClassW, SetTimer,
    ShowWindow, MSG, SW_SHOW, SW_SHOWNA, WA_INACTIVE, WINDOW_EX_STYLE, WM_ACTIVATE, WM_APP, WM_CLOSE, WM_DISPLAYCHANGE, WM_DPICHANGED,
    WM_ERASEBKGND, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

/// Arrives when the window has lost the focus, has to close, or the monitors have changed.
pub const WM_GIVE_UP: u32 = WM_APP + 1;

pub struct Frame {
    window: HWND,
    area: Rect,
}

impl Frame {
    /// Hidden for now. `title` is for screen readers. Without `takes_focus` no click activates it.
    pub fn new(class: PCWSTR, title: &str, cursor: PCWSTR, area: Rect, takes_focus: bool) -> Result<Self> {
        // SAFETY: `None` is the program itself, and the cursor belongs to Windows.
        let (module, cursor) = unsafe { (GetModuleHandleW(None), LoadCursorW(None, cursor)) };
        let module = module.map_err(WinError::api("GetModuleHandleW"))?;
        let description = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: module.into(),
            hCursor: cursor.unwrap_or_default(),
            lpszClassName: class,
            ..Default::default()
        };
        // SAFETY: the name is static. Registering a class twice fails without harm.
        unsafe { RegisterClassW(&description) };
        let focus = if takes_focus { WINDOW_EX_STYLE(0) } else { WS_EX_NOACTIVATE };
        let title = HSTRING::from(title);
        // SAFETY: the strings outlive the call.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | focus,
                class,
                &title,
                WS_POPUP,
                area.x,
                area.y,
                area.w,
                area.h,
                None,
                None,
                Some(module.into()),
                None,
            )
        };
        let window = window.map_err(WinError::api("CreateWindowExW"))?;
        Ok(Self { window, area })
    }

    pub fn id(&self) -> isize {
        self.window.0 as isize
    }

    pub fn handle(&self) -> HWND {
        self.window
    }

    /// Since Windows 11, nothing happens before.
    pub fn round_corners(&self) {
        self.set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0);
    }

    /// Shows the window with its first picture at once. An error means that others would see it in a
    /// capture, and it stays hidden.
    pub fn reveal(&self, takes_focus: bool, paint: impl FnOnce(HDC, Rect)) -> Result<()> {
        if super::can_hide_from_capture() {
            super::hide_from_capture(self.id(), true)?;
        }
        // Without this it would be black until it is painted.
        self.set(DWMWA_CLOAK, 1);
        // SAFETY: the window belongs to this thread. The result only tells whether it was visible before.
        let _ = unsafe { ShowWindow(self.window, if takes_focus { SW_SHOW } else { SW_SHOWNA }) };
        self.invalidate(Rect::new(0, 0, self.area.w, self.area.h));
        self.paint(paint);
        self.set(DWMWA_CLOAK, 0);
        Ok(())
    }

    /// Call it for `WM_PAINT`. The closure gets the part that has to be painted.
    pub fn paint(&self, paint: impl FnOnce(HDC, Rect)) {
        let mut about = PAINTSTRUCT::default();
        // SAFETY: the pointers are valid, and both calls belong together.
        unsafe {
            let dc = BeginPaint(self.window, &mut about);
            if !dc.is_invalid() {
                paint(dc, about.rcPaint.into());
            }
            let _ = EndPaint(self.window, &about);
        }
    }

    pub fn invalidate(&self, part: Rect) {
        // SAFETY: the rectangle is valid for the duration of the call.
        let _ = unsafe { InvalidateRect(Some(self.window), Some(&part.into()), false) };
    }

    /// `WM_TIMER` arrives after this time. Calling it again starts anew.
    pub fn set_timer(&self, milliseconds: u32) {
        // SAFETY: without a function the message goes to the window.
        unsafe { SetTimer(Some(self.window), 1, milliseconds, None) };
    }

    /// The next message of this window, `None` when the thread has to end.
    pub fn next_message(&self) -> Option<MSG> {
        let mut message = MSG::default();
        // SAFETY: the pointer is valid for the duration of the call. -1 reports an error.
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            if message.hwnd == self.window {
                return Some(message);
            }
            self.dispatch(&message);
        }
        None
    }

    pub fn dispatch(&self, message: &MSG) {
        // SAFETY: the message comes straight from the queue.
        unsafe { DispatchMessageW(message) };
    }

    fn set(&self, attribute: DWMWINDOWATTRIBUTE, value: i32) {
        // SAFETY: both attributes are 32 bit values. Older versions of Windows refuse unknown ones.
        let _ = unsafe { DwmSetWindowAttribute(self.window, attribute, (&raw const value).cast(), size_of::<i32>() as u32) };
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        // SAFETY: created on this thread and destroyed by nobody else.
        let _ = unsafe { DestroyWindow(self.window) };
    }
}

/// Closes a window of any thread, once its owner reads the message.
pub fn ask_to_close(window: isize) {
    // SAFETY: the message carries no pointers, and a window that is gone is no harm.
    let _ = unsafe { PostMessageW(Some(HWND(window as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

/// Copies a part of the picture to the same place.
pub fn copy(to: HDC, from: &Shot, part: Rect) {
    // SAFETY: both are valid, and Windows cuts off what reaches beyond them.
    let _ = unsafe { BitBlt(to, part.x, part.y, part.w, part.h, Some(from.dc()), part.x, part.y, SRCCOPY) };
}

unsafe extern "system" fn window_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let gives_up = match message {
        WM_CLOSE | WM_DISPLAYCHANGE => true,
        WM_ACTIVATE => w.0 as u32 & 0xFFFF == WA_INACTIVE,
        // The picture covers everything, and its size was made for these pixels.
        WM_ERASEBKGND => return LRESULT(1),
        WM_DPICHANGED => return LRESULT(0),
        _ => false,
    };
    if gives_up {
        // SAFETY: the message carries no pointers.
        let _ = unsafe { PostMessageW(Some(window), WM_GIVE_UP, WPARAM(0), LPARAM(0)) };
        return LRESULT(0);
    }
    // SAFETY: passes the arguments on.
    unsafe { DefWindowProcW(window, message, w, l) }
}
