//! A message of Windows itself, for the moments in which the app has no window of its own.

/// Shows `text` and waits until the user has closed it. Does nothing outside of Windows.
pub fn show(title: &str, text: &str) {
    imp::show(title, text);
}

#[cfg(windows)]
mod imp {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND};

    pub fn show(title: &str, text: &str) {
        let (title, text) = (HSTRING::from(title), HSTRING::from(text));
        // SAFETY: both texts end with a null and live until the call returns. No window is needed.
        unsafe { MessageBoxW(None, &text, &title, MB_OK | MB_ICONWARNING | MB_SETFOREGROUND) };
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn show(_: &str, _: &str) {}
}
