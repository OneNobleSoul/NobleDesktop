//! Pictures of the screen, selecting an area on it, and leaving own windows out of such pictures.

use std::sync::OnceLock;

use crate::monitors::Rect;
use crate::Result;

#[cfg(windows)]
pub(crate) mod frame;
#[cfg(windows)]
mod picker;
#[cfg(any(windows, test))]
mod selection;
#[cfg(windows)]
pub(crate) mod shot;

/// First build of Windows that can leave a window out of captures. Older ones would show it black.
const FIRST_BUILD: u32 = 19_041;

/// First build where that works for every window. Before it only layered ones are always left out.
const RELIABLE_BUILD: u32 = 22_621;

/// More pixels than any set of monitors has.
#[cfg(windows)]
const MAX_PIXELS: i64 = 200_000_000;

/// Pixels as Windows has them: blue, green, red and an unused byte, from top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// What the user has selected.
#[derive(Debug, Clone, PartialEq)]
pub struct Picked {
    /// On the virtual screen.
    pub area: Rect,
    /// Of the monitor in the middle of the area.
    pub scale: f64,
    pub picture: Picture,
}

/// Takes a picture of an area of the virtual screen, at most 200 million pixels.
pub fn grab(area: Rect) -> Result<Picture> {
    imp::grab(area)
}

/// Freezes the screen and lets the user drag a frame, with the mouse or the keyboard. `hint` is shown
/// at the top of the monitor with the pointer. Blocks the calling thread, which must not be the one of
/// the windows. `None` when it was cancelled: Esc, right click, lost focus, a minute without input
/// or [`close_picker`]. Error while another one is open.
pub fn pick(hint: &str) -> Result<Option<Picked>> {
    imp::pick(hint)
}

/// Cancels an open [`pick`]. False when there is none.
pub fn close_picker() -> bool {
    imp::close_picker()
}

/// Leaves a window of our own out of screenshots, recordings and shared screens, or shows it again.
/// Does nothing when it is right already. Reads the result back, and an error means that the window
/// would be visible. Only works for top-level windows, and only reliably for visible ones.
pub fn hide_from_capture(hwnd: isize, on: bool) -> Result<()> {
    imp::hide_from_capture(hwnd, on)
}

/// Whether Windows leaves the window out right now.
pub fn is_hidden_from_capture(hwnd: isize) -> bool {
    imp::is_hidden_from_capture(hwnd)
}

/// False on Windows before version 2004, over Remote Desktop and on other systems.
pub fn can_hide_from_capture() -> bool {
    build() >= FIRST_BUILD && !is_remote()
}

/// Whether this PC is used over Remote Desktop. That is a capture as well, so a window that is left out
/// would be gone for the user too. Changes while the app runs.
pub fn is_remote() -> bool {
    imp::is_remote()
}

/// Whether reading back proves that a window is missing in every capture. Before Windows 11 22H2 only a
/// real screenshot does.
pub fn is_hiding_proven() -> bool {
    build() >= RELIABLE_BUILD
}

/// Read once, because this is asked for every window twice a second.
fn build() -> u32 {
    static BUILD: OnceLock<u32> = OnceLock::new();
    *BUILD.get_or_init(crate::system::os_build)
}

/// The window library writes its own styles whenever it shows, maximises or restores a window. Where
/// [`is_hiding_proven`] says no, this keeps the one that leaving out needs. Call it on the thread of the
/// window, as often as you like.
pub fn keep_hidden_from_capture(hwnd: isize) {
    imp::keep_hidden_from_capture(hwnd);
}

/// Waits until the screen shows what the windows look like now, for half a second at most.
pub fn wait_for_screen() {
    imp::wait_for_screen();
}

#[cfg(windows)]
fn check_size(area: Rect) -> Result<()> {
    if area.is_empty() || i64::from(area.w) * i64::from(area.h) > MAX_PIXELS {
        return Err(crate::WinError::Invalid("this area of the screen cannot be read".into()));
    }
    Ok(())
}

#[cfg(windows)]
mod imp {
    use super::shot::Shot;
    use super::{check_size, Picture, Rect, Result};
    use crate::appwindows::{ex_style, window};
    use crate::desktop::{change_ex_style, make_opaque_layer};
    use crate::WinError;
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Dwm::DwmFlush;
    use windows::Win32::Graphics::Gdi::{RedrawWindow, RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE};
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, GetWindowDisplayAffinity, SetWindowDisplayAffinity, GWL_EXSTYLE, SM_REMOTESESSION, STYLESTRUCT,
        WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WM_NCDESTROY, WM_STYLECHANGING, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };

    pub use super::picker::{close as close_picker, pick};

    pub fn grab(area: Rect) -> Result<Picture> {
        check_size(area)?;
        Ok(Shot::take(area)?.picture(area))
    }

    pub fn hide_from_capture(hwnd: isize, on: bool) -> Result<()> {
        set_hidden(window(hwnd)?, on, !super::is_hiding_proven())
    }

    pub fn is_hidden_from_capture(hwnd: isize) -> bool {
        window(hwnd).is_ok_and(|window| is_hidden(window, !super::is_hiding_proven()))
    }

    pub fn keep_hidden_from_capture(hwnd: isize) {
        if super::is_hiding_proven() {
            return;
        }
        if let Ok(window) = window(hwnd) {
            keep_layer(window);
        }
    }

    pub fn is_remote() -> bool {
        // SAFETY: takes a plain number.
        unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
    }

    pub fn wait_for_screen() {
        let (done, wait) = channel();
        // On a thread of its own, because Windows may draw nothing at all while the monitors sleep.
        std::thread::spawn(move || {
            for _ in 0..2 {
                // The first one may end with a picture that was begun before the change.
                // SAFETY: takes no arguments. It fails without a desktop, and then there is nothing to wait for.
                let _ = unsafe { DwmFlush() };
            }
            let _ = done.send(());
        });
        let _ = wait.recv_timeout(Duration::from_millis(500));
    }

    pub(super) fn keep_layer(window: HWND) {
        // SAFETY: the function belongs to the program and stays valid. It fails on another thread.
        let _ = unsafe { SetWindowSubclass(window, Some(layered_proc), LAYERED_ID, 0) };
    }

    pub(super) fn set_hidden(window: HWND, on: bool, needs_layer: bool) -> Result<()> {
        if on && needs_layer && !is_hidden(window, true) {
            make_opaque_layer(window)?;
        }
        let wanted = if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE };
        if affinity(window) != Some(wanted.0) {
            // SAFETY: the function accepts any handle.
            unsafe { SetWindowDisplayAffinity(window, wanted) }.map_err(WinError::api("SetWindowDisplayAffinity"))?;
        }
        let style = ex_style(window);
        // A window that lets clicks through is layered because of them.
        if !on && needs_layer && style.contains(WS_EX_LAYERED) && !style.contains(WS_EX_TRANSPARENT) {
            change_ex_style(window, |style| style & !WS_EX_LAYERED)?;
            // SAFETY: the function accepts any handle.
            let _ = unsafe { RedrawWindow(Some(window), None, None, RDW_ERASE | RDW_INVALIDATE | RDW_FRAME | RDW_ALLCHILDREN) };
        }
        if on && !is_hidden(window, needs_layer) {
            return Err(WinError::Invalid("Windows does not leave the window out".into()));
        }
        Ok(())
    }

    pub(super) fn is_hidden(window: HWND, needs_layer: bool) -> bool {
        affinity(window) == Some(WDA_EXCLUDEFROMCAPTURE.0) && (!needs_layer || ex_style(window).contains(WS_EX_LAYERED))
    }

    fn affinity(window: HWND) -> Option<u32> {
        let mut affinity = 0;
        // SAFETY: the pointer is valid for the duration of the call.
        unsafe { GetWindowDisplayAffinity(window, &mut affinity) }.ok()?;
        Some(affinity)
    }

    const LAYERED_ID: usize = 0x4E44;

    unsafe extern "system" fn layered_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
        if message == WM_STYLECHANGING && w.0 as i32 == GWL_EXSTYLE.0 && affinity(window) == Some(WDA_EXCLUDEFROMCAPTURE.0) {
            // SAFETY: with this message `l` points to the styles, and changes to the new one are wanted.
            unsafe { (*(l.0 as *mut STYLESTRUCT)).styleNew |= WS_EX_LAYERED.0 };
        }
        if message == WM_NCDESTROY {
            // SAFETY: this is the thread of the window.
            let _ = unsafe { RemoveWindowSubclass(window, Some(layered_proc), LAYERED_ID) };
        }
        // SAFETY: passes the arguments on.
        unsafe { DefSubclassProc(window, message, w, l) }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Picked, Picture, Rect, Result};
    use crate::WinError;

    pub fn grab(_area: Rect) -> Result<Picture> {
        Err(WinError::Unsupported)
    }

    pub fn pick(_hint: &str) -> Result<Option<Picked>> {
        Err(WinError::Unsupported)
    }

    pub fn close_picker() -> bool {
        false
    }

    pub fn hide_from_capture(_hwnd: isize, _on: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn is_hidden_from_capture(_hwnd: isize) -> bool {
        false
    }

    pub fn keep_hidden_from_capture(_hwnd: isize) {}

    pub fn is_remote() -> bool {
        false
    }

    pub fn wait_for_screen() {}
}

#[cfg(all(test, windows))]
pub(crate) mod tests {
    use super::*;
    use crate::appwindows::ex_style;
    use crate::appwindows::testing::{desktop_lock, pump, wait_until, TestWindow};
    use crate::desktop::{make_desk_window, make_overlay_window, set_click_through, set_visible};
    use crate::label::{self, Tone};
    use noble_core::ocr::{factor, layout, OcrWord, ScreenTextForm};
    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, RECT};
    use windows::Win32::Graphics::Gdi::{
        CreateFontW, DeleteObject, FillRect, GetDC, GetStockObject, ReleaseDC, SelectObject, SetDCBrushColor, TextOutW, CLEARTYPE_QUALITY,
        CLIP_DEFAULT_PRECIS, DC_BRUSH, DEFAULT_CHARSET, HBRUSH, HDC, OUT_DEFAULT_PRECIS,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE, WINDOW_EX_STYLE, WS_CHILD, WS_EX_LAYERED, WS_POPUP,
    };

    /// As [`Picture`] has them.
    pub(crate) const BLUE: [u8; 4] = [200, 60, 20, 255];
    const RED: [u8; 4] = [30, 20, 220, 255];
    const WHITE: [u8; 4] = [255; 4];

    const BEHIND: Rect = Rect::new(150, 150, 400, 300);
    const IN_FRONT: Rect = Rect::new(250, 250, 200, 100);
    const SPOT: Rect = Rect::new(340, 290, 20, 20);

    fn draw(window: &TestWindow, draw: impl FnOnce(HDC)) {
        // SAFETY: both calls belong together and the window exists.
        unsafe {
            let dc = GetDC(Some(window.0));
            draw(dc);
            ReleaseDC(Some(window.0), dc);
        }
    }

    fn paint(window: &TestWindow, [blue, green, red, _]: [u8; 4]) {
        let area = RECT {
            right: 4000,
            bottom: 4000,
            ..Default::default()
        };
        draw(window, |dc| {
            // SAFETY: the brush belongs to Windows, and the rectangle is valid for the duration of the call.
            unsafe {
                SetDCBrushColor(dc, COLORREF(u32::from_le_bytes([red, green, blue, 0])));
                FillRect(dc, &area, HBRUSH(GetStockObject(DC_BRUSH).0));
            }
        });
        pump();
    }

    /// Above everything else the test machine shows.
    pub(crate) fn topmost(area: Rect, colour: [u8; 4]) -> TestWindow {
        let window = TestWindow::new("NobleCapture", "Capture", area, WS_POPUP);
        move_to(&window, area);
        paint(&window, colour);
        window
    }

    fn move_to(window: &TestWindow, area: Rect) {
        // SAFETY: the window exists.
        unsafe { SetWindowPos(window.0, Some(HWND_TOPMOST), area.x, area.y, area.w, area.h, SWP_NOACTIVATE) }.unwrap();
        pump();
    }

    /// What a screenshot shows at the spot, once it is this colour. Otherwise the test fails.
    pub(crate) fn assert_captured(colour: [u8; 4], when: &str) {
        let mut seen = Vec::new();
        let is_right = wait_until(|| {
            pump();
            wait_for_screen();
            seen = grab(SPOT).unwrap().bgra;
            seen.chunks(4).all(|pixel| pixel == colour)
        });
        assert!(is_right, "{when}: {:?} instead of {colour:?}", &seen[..4]);
    }

    /// Runs on another thread, as most of the app does, while this one answers the messages.
    fn from_another_thread(work: impl FnOnce() -> Result<()> + Send + 'static) {
        let thread = std::thread::spawn(work);
        while !thread.is_finished() {
            pump();
            std::thread::yield_now();
        }
        thread.join().unwrap().unwrap();
    }

    #[test]
    fn a_window_is_excluded_from_capture_and_comes_back() {
        let _desktop = desktop_lock();
        let _behind = topmost(BEHIND, BLUE);
        let window = topmost(IN_FRONT, RED);
        assert_captured(RED, "before");
        let id = window.id();
        for _ in 0..2 {
            from_another_thread(move || hide_from_capture(id, true));
            assert!(is_hidden_from_capture(id));
            assert_captured(BLUE, "while it is left out");
            from_another_thread(move || hide_from_capture(id, false));
            assert!(!is_hidden_from_capture(id));
            paint(&window, RED);
            assert_captured(RED, "afterwards");
        }
        assert!(!ex_style(window.0).contains(WS_EX_LAYERED), "no style stays behind");
    }

    #[test]
    fn a_layered_window_is_excluded_from_capture_on_every_build() {
        let _desktop = desktop_lock();
        let _behind = topmost(BEHIND, BLUE);
        let window = topmost(IN_FRONT, RED);
        imp::set_hidden(window.0, true, true).unwrap();
        assert!(imp::is_hidden(window.0, true));
        assert_captured(BLUE, "with the layer");
        imp::set_hidden(window.0, false, true).unwrap();
        paint(&window, RED);
        assert_captured(RED, "afterwards");
    }

    #[test]
    fn nothing_undoes_that_a_window_is_excluded_from_capture() {
        let _desktop = desktop_lock();
        let _behind = topmost(BEHIND, BLUE);
        let window = topmost(IN_FRONT, RED);
        let id = window.id();
        let check = |when: &str| {
            pump();
            move_to(&window, IN_FRONT);
            assert!(is_hidden_from_capture(id), "{when}");
            paint(&window, RED);
            assert_captured(BLUE, when);
        };
        hide_from_capture(id, true).unwrap();
        make_overlay_window(id, &IN_FRONT, true).unwrap();
        check("above everything");
        for on in [false, true, false] {
            set_click_through(id, on).unwrap();
            check("with or without clicks");
        }
        for on in [false, true] {
            set_visible(id, on).unwrap();
            pump();
        }
        check("hidden and shown");
        make_desk_window(id, &IN_FRONT).unwrap();
        check("on the desktop");
        move_to(&window, Rect::new(260, 240, 300, 200));
        check("moved and resized");
    }

    /// The window library replaces all styles at once.
    #[test]
    fn a_window_excluded_from_capture_keeps_its_layer() {
        let _desktop = desktop_lock();
        let window = topmost(IN_FRONT, RED);
        // SAFETY: a plain value for the styles of an own window.
        let overwrite = || unsafe { SetWindowLongPtrW(window.0, GWL_EXSTYLE, 0) };
        imp::keep_layer(window.0);
        imp::keep_layer(window.0);
        imp::set_hidden(window.0, true, true).unwrap();
        overwrite();
        assert!(imp::is_hidden(window.0, true));
        imp::set_hidden(window.0, false, true).unwrap();
        assert!(!ex_style(window.0).contains(WS_EX_LAYERED), "only while it is left out");
    }

    #[test]
    fn a_hidden_window_excluded_from_capture_leaves_no_trace() {
        let _desktop = desktop_lock();
        let _behind = topmost(BEHIND, BLUE);
        let window = topmost(IN_FRONT, RED);
        let id = window.id();
        set_visible(id, false).unwrap();
        assert_captured(BLUE, "hidden");
        hide_from_capture(id, true).unwrap();
        set_visible(id, true).unwrap();
        paint(&window, RED);
        assert_captured(BLUE, "left out before it was shown");
    }

    #[test]
    fn a_label_is_excluded_from_capture() {
        let _desktop = desktop_lock();
        let _behind = topmost(BEHIND, BLUE);
        label::show("Reading text", "", Some(Rect::new(250, 200, 200, 60)), Tone::Normal, None).unwrap();
        assert_captured(BLUE, "behind the label");
        label::hide();
    }

    #[test]
    fn only_top_level_windows_can_be_excluded_from_capture() {
        let _desktop = desktop_lock();
        let parent = topmost(BEHIND, BLUE);
        let child = TestWindow::create("NobleChild", "", IN_FRONT, WS_CHILD, WINDOW_EX_STYLE(0), Some(parent.0));
        assert!(hide_from_capture(child.id(), true).is_err());
        for stale in [0, 0x7FFF_FFF0] {
            assert!(hide_from_capture(stale, true).is_err());
            assert!(!is_hidden_from_capture(stale));
        }
    }

    #[test]
    fn a_picture_has_the_pixels_of_the_screen() {
        let _desktop = desktop_lock();
        let _behind = topmost(BEHIND, BLUE);
        let _window = topmost(IN_FRONT, RED);
        assert_captured(RED, "the window");
        let picture = grab(Rect::new(248, 260, 4, 1)).unwrap();
        assert_eq!((picture.width, picture.height), (4, 1));
        assert_eq!(picture.bgra, [BLUE, BLUE, RED, RED].concat());
        for wrong in [Rect::new(0, 0, 0, 10), Rect::new(0, 0, 10, -1), Rect::new(0, 0, 20_000, 20_000)] {
            assert!(grab(wrong).is_err(), "{wrong:?}");
        }
    }

    /// The app enlarges what it reads in the same way.
    fn read(picture: &Picture, factor: f64, tag: &str) -> Result<(String, Vec<Vec<OcrWord>>)> {
        let (width, height, bgra) = noble_image::scale_for_reading(picture.width, picture.height, picture.bgra.clone(), factor).unwrap();
        crate::ocr::read(&Picture { width, height, bgra }, tag)
    }

    /// The picture with an empty border of that many pixels.
    fn framed(picture: &Picture, border: usize) -> Picture {
        let (width, height) = (picture.width as usize, picture.height as usize);
        let full = width + 2 * border;
        let mut bgra = WHITE.repeat(full * (height + 2 * border));
        for (row, line) in picture.bgra.chunks_exact(4 * width).enumerate() {
            let start = 4 * ((row + border) * full + border);
            bgra[start..start + line.len()].copy_from_slice(line);
        }
        let (width, height) = (full as u32, (height + 2 * border) as u32);
        Picture { width, height, bgra }
    }

    /// Set by the CI when a language for text recognition is installed.
    #[test]
    #[ignore = "needs the text recognition of Windows"]
    fn reads_the_real_text_on_the_screen() {
        let _desktop = desktop_lock();
        let area = Rect::new(200, 200, 360, 160);
        let sheet = topmost(area, WHITE);
        let rows = [("Invoice 4711", ""), ("Tea", "450"), ("Milk", "120"), ("Bread", "380")];
        draw(&sheet, |dc| {
            // SAFETY: the font is taken out again before it is deleted, and the texts are valid for the calls.
            unsafe {
                // 9 point, the usual size of text in windows.
                let (quality, clip) = (CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS);
                let font = CreateFontW(
                    -12,
                    0,
                    0,
                    0,
                    400,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    clip,
                    quality,
                    0,
                    w!("Segoe UI"),
                );
                let before = SelectObject(dc, font.into());
                for (index, (left, right)) in (0i32..).zip(rows) {
                    let text = |text: &str| text.encode_utf16().collect::<Vec<_>>();
                    let _ = TextOutW(dc, 20, 20 + index * 24, &text(left));
                    let _ = TextOutW(dc, 200, 20 + index * 24, &text(right));
                }
                SelectObject(dc, before);
                let _ = DeleteObject(font.into());
            }
        });
        wait_for_screen();
        let picture = grab(area).unwrap();
        let usual = factor(picture.width, picture.height, 1.0, crate::ocr::max_side().unwrap());
        let result = read(&picture, usual, "");
        if std::env::var_os("NOBLE_OCR").is_none() && crate::ocr::languages().unwrap().is_empty() {
            assert!(matches!(result, Err(crate::WinError::NoOcrLanguage)), "{result:?}");
            return;
        }
        let (tag, lines) = result.unwrap();
        let text = layout(&lines, &tag);
        // Shows in the log whether another size or a border would read more.
        for border in [0, 40] {
            let picture = framed(&picture, border);
            for factor in [1.0, 1.5, 2.0, 3.0, 4.0] {
                let (_, lines) = read(&picture, factor, "").unwrap();
                println!("{factor}, border {border}: {:?}", layout(&lines, &tag).lines);
            }
        }
        for (row, (_, number)) in rows.iter().enumerate().skip(1) {
            let first = 20 + row * 24;
            let lines = picture.bgra.chunks_exact(4 * picture.width as usize).skip(first).take(16);
            let dark = lines
                .flat_map(|line| line[4 * 200..4 * 230].as_chunks::<4>().0)
                .filter(|[_, green, ..]| *green < 128);
            assert!(dark.count() > 20, "{number} is not on the picture");
        }
        // Windows overlooks the last number, which stands alone at the end of a short line.
        assert!(text.lines.starts_with("Invoice 4711\nTea 450\nMilk 120\nBread"), "{tag}: {text:?}");
        assert_eq!(text.form, ScreenTextForm::Table);
        assert!(text.table.starts_with("Invoice 4711\nTea\t450\nMilk\t120\nBread"), "{text:?}");
        assert!(crate::ocr::max_side().unwrap() >= 2_000);
        let (fallback, _) = read(&picture, usual, "xx-not-a-language").unwrap();
        assert!(!fallback.is_empty());
    }
}
