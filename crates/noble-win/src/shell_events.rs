//! What happens on the desktop, told at once instead of by asking again and again: the focus goes to
//! another window, and Explorer brings the hidden taskbar back.
//!
//! Explorer does the latter whenever the resolution changes, for example when a game starts or ends. With
//! the start menu open the taskbar then slides over the dock.

use crate::Result;

/// Calls `on_focus` whenever another window gets the focus. Hides the taskbar again when Explorer shows it
/// after [`taskbar::hide`](crate::taskbar::hide). Runs in a thread of its own until the app ends.
pub fn watch(on_focus: impl Fn() + Send + 'static) -> Result<()> {
    imp::watch(on_focus)
}

/// Explorer may be a new process, whose windows have to be watched from now on.
#[cfg(windows)]
pub(crate) fn look_for_explorer() {
    imp::look_for_explorer();
}

#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};

    pub fn watch(_: impl Fn()) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(windows)]
mod imp {
    use crate::{taskbar, Result, WinError};
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::{AtomicU32, Ordering};
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, PostThreadMessageW, EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, MSG, OBJID_WINDOW,
        WINEVENT_OUTOFCONTEXT, WM_APP,
    };

    const LOOK_FOR_EXPLORER: u32 = WM_APP + 1;

    /// The thread that waits for the events, 0 before it runs.
    static WATCHER: AtomicU32 = AtomicU32::new(0);

    thread_local! {
        static ON_FOCUS: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
        /// The process whose windows are watched.
        static EXPLORER: Cell<Option<(u32, HWINEVENTHOOK)>> = const { Cell::new(None) };
    }

    pub fn watch(on_focus: impl Fn() + Send + 'static) -> Result<()> {
        let run = move || {
            ON_FOCUS.set(Some(Box::new(on_focus)));
            // SAFETY: takes no arguments.
            WATCHER.store(unsafe { GetCurrentThreadId() }, Ordering::Relaxed);
            hook(EVENT_SYSTEM_FOREGROUND, 0);
            watch_explorer();
            let mut message = MSG::default();
            // SAFETY: the pointer is valid. The events arrive inside of this call.
            while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
                if message.message == LOOK_FOR_EXPLORER {
                    watch_explorer();
                }
                // SAFETY: the message comes from the call above.
                unsafe { DispatchMessageW(&message) };
            }
        };
        std::thread::Builder::new()
            .name("shell-events".into())
            .spawn(run)
            .map(|_| ())
            .map_err(|error| WinError::Invalid(error.to_string()))
    }

    pub fn look_for_explorer() {
        let thread = WATCHER.load(Ordering::Relaxed);
        if thread != 0 {
            // SAFETY: takes plain numbers. Fails when the thread is gone.
            let _ = unsafe { PostThreadMessageW(thread, LOOK_FOR_EXPLORER, WPARAM(0), LPARAM(0)) };
        }
    }

    /// Only Explorer is asked for new windows, all programs together would wake us too often.
    fn watch_explorer() {
        let process = taskbar::process();
        if process == 0 || EXPLORER.get().is_some_and(|(watched, _)| watched == process) {
            return;
        }
        let hook = hook(EVENT_OBJECT_SHOW, process);
        if let Some((_, old)) = EXPLORER.replace((!hook.is_invalid()).then_some((process, hook))) {
            // SAFETY: the hook was set by this thread.
            let _ = unsafe { UnhookWinEvent(old) };
        }
    }

    /// `process` 0 means all of them. The events come to the message loop of this thread.
    fn hook(event: u32, process: u32) -> HWINEVENTHOOK {
        // SAFETY: the function lives as long as the program.
        unsafe { SetWinEventHook(event, event, None, Some(receive), process, 0, WINEVENT_OUTOFCONTEXT) }
    }

    extern "system" fn receive(_: HWINEVENTHOOK, event: u32, window: HWND, object: i32, child: i32, _: u32, _: u32) {
        if event == EVENT_SYSTEM_FOREGROUND {
            watch_explorer();
            ON_FOCUS.with_borrow(|call| {
                if let Some(call) = call {
                    call();
                }
            });
        } else if event == EVENT_OBJECT_SHOW && object == OBJID_WINDOW.0 && child == 0 {
            taskbar::was_shown(window);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::appwindows::testing::{desktop_lock, pump, TestWindow};
        use crate::monitors::Rect;
        use std::time::{Duration, Instant};
        use windows::Win32::UI::WindowsAndMessaging::{IsWindowVisible, ShowWindow, SW_HIDE, WINDOW_EX_STYLE, WS_POPUP};

        /// The bar belongs to this process, which takes the part of Explorer.
        #[test]
        fn a_taskbar_that_comes_back_is_hidden_at_once() {
            let _desktop = desktop_lock();
            let bar = TestWindow::create(
                "Shell_SecondaryTrayWnd",
                "",
                Rect::new(0, 700, 800, 40),
                WS_POPUP,
                WINDOW_EX_STYLE(0),
                None,
            );
            let (started, ready) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let hook = hook(EVENT_OBJECT_SHOW, std::process::id());
                started.send(!hook.is_invalid()).unwrap();
                let mut message = MSG::default();
                // SAFETY: as above.
                while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {}
            });
            assert!(ready.recv().unwrap());
            let is_hidden = |within: Duration| {
                let end = Instant::now() + within;
                loop {
                    pump();
                    // SAFETY: the function accepts any handle.
                    if !unsafe { IsWindowVisible(bar.0) }.as_bool() {
                        return true;
                    }
                    if Instant::now() > end {
                        return false;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            };
            bar.show();
            assert!(!is_hidden(Duration::from_millis(300)), "nobody has hidden the taskbar");
            // SAFETY: the window exists.
            let _ = unsafe { ShowWindow(bar.0, SW_HIDE) };
            let _kept = taskbar::keep_hidden_in_test();
            bar.show();
            assert!(is_hidden(Duration::from_secs(10)));
        }
    }
}
