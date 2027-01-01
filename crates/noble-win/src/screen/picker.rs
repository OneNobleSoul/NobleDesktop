//! Selecting an area on a frozen picture of the whole screen.

use super::frame::{ask_to_close, copy, Frame, WM_GIVE_UP};
use super::selection::Selection;
use super::shot::{PhysicalPixels, Shot};
use super::{check_size, Picked};
use crate::appwindows::bring_to_front;
use crate::input::cursor_pos;
use crate::label::Card;
use crate::monitors::{self, Monitor, Rect};
use crate::{Result, WinError};
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::core::w;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Graphics::Gdi::{ExcludeClipRect, FillRect, GetStockObject, HBRUSH, HDC, WHITE_BRUSH};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VIRTUAL_KEY, VK_A, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE,
    VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetSystemMetrics, SetCursorPos, IDC_CROSS, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONUP, WM_TIMER,
};

/// A forgotten selection would cover the screen for ever.
const PATIENCE_MS: u32 = 60_000;
/// Part of the brightness outside of the frame, of 256.
const DIMMED: u16 = 130;
/// Width of the line around the selection in pixels.
const LINE: i32 = 2;
/// Space between the hint and the upper edge of the monitor, for a scale of 100 %.
const HINT_TOP: f64 = 48.0;

/// The window of the open selection, or one of the three below.
static OPEN: AtomicIsize = AtomicIsize::new(CLOSED);
const CLOSED: isize = 0;
/// The picture is being taken.
const OPENING: isize = 1;
const CANCELLED: isize = 2;

/// Makes room for the next selection, whatever happens.
struct Turn;

impl Turn {
    fn take() -> Result<Self> {
        match OPEN.compare_exchange(CLOSED, OPENING, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => Ok(Self),
            Err(_) => Err(WinError::Invalid("an area is being selected already".into())),
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        OPEN.store(CLOSED, Ordering::Release);
    }
}

pub fn close() -> bool {
    match OPEN.compare_exchange(OPENING, CANCELLED, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) | Err(CANCELLED) => true,
        Err(CLOSED) => false,
        Err(window) => {
            ask_to_close(window);
            true
        }
    }
}

pub fn pick(hint: &str) -> Result<Option<Picked>> {
    let _turn = Turn::take()?;
    let _pixels = PhysicalPixels::new();
    // SAFETY: takes no arguments.
    let in_front = || unsafe { GetForegroundWindow() };
    let before = in_front();
    let screen = virtual_screen();
    check_size(screen)?;
    let monitors = monitors::list();
    let bright = Shot::take(screen)?;
    let dark = bright.dimmed(DIMMED)?;
    for monitor in &monitors {
        draw_hint(&dark, hint, monitor, screen)?;
    }
    let frame = Frame::new(w!("NobleScreenText"), hint, IDC_CROSS, screen, true)?;
    let is_wanted = OPEN
        .compare_exchange(OPENING, frame.id(), Ordering::AcqRel, Ordering::Acquire)
        .is_ok();
    if !is_wanted {
        return Ok(None);
    }
    frame.reveal(true, |dc, part| copy(dc, &dark, part))?;
    // Without the focus there is still the mouse.
    bring_to_front(frame.handle());
    let area = select(&frame, &bright, &dark, &monitors, screen);
    if in_front() == frame.handle() && !before.is_invalid() {
        bring_to_front(before);
    }
    Ok(area.map(|area| Picked {
        area,
        scale: monitor_at(&monitors, (area.x + area.w / 2, area.y + area.h / 2)).map_or(1.0, |monitor| monitor.scale),
        picture: bright.picture(area),
    }))
}

fn virtual_screen() -> Rect {
    // SAFETY: takes plain numbers.
    let metric = |index| unsafe { GetSystemMetrics(index) };
    Rect::new(
        metric(SM_XVIRTUALSCREEN),
        metric(SM_YVIRTUALSCREEN),
        metric(SM_CXVIRTUALSCREEN),
        metric(SM_CYVIRTUALSCREEN),
    )
}

fn monitor_at(monitors: &[Monitor], (x, y): (i32, i32)) -> Option<&Monitor> {
    monitors.iter().find(|m| m.bounds().contains(&Rect::new(x, y, 1, 1)))
}

/// On every monitor, because the pointer may go to another one.
fn draw_hint(dark: &Shot, hint: &str, monitor: &Monitor, screen: Rect) -> Result<()> {
    let card = Card {
        text: hint,
        detail: "",
        is_warning: false,
        scale: monitor.scale,
    };
    let (w, h) = card.size(monitor.width)?;
    let x = monitor.x - screen.x + (monitor.width - w) / 2;
    let y = monitor.y - screen.y + (HINT_TOP * monitor.scale) as i32;
    card.draw(dark.dc(), Rect::new(x, y, w, h));
    Ok(())
}

/// Reads mouse and keyboard until an area is selected or nobody wants one any more.
fn select(frame: &Frame, bright: &Shot, dark: &Shot, monitors: &[Monitor], screen: Rect) -> Option<Rect> {
    let local = |area: Rect| Rect::new(area.x - screen.x, area.y - screen.y, area.w, area.h);
    let mut selection = Selection::new(screen, cursor_pos());
    // Keys act when they are let go, or the next window would get the rest of a long key press. One that was
    // pressed before this window opened does not count.
    let mut pressed = None;
    frame.set_timer(PATIENCE_MS);
    while let Some(message) = frame.next_message() {
        let before = selection.area();
        let at = || point(message.lParam, screen);
        let key = VIRTUAL_KEY(message.wParam.0 as u16);
        let selected = match message.message {
            WM_GIVE_UP | WM_TIMER | WM_RBUTTONUP => return None,
            WM_PAINT => {
                frame.paint(|dc, part| paint(dc, part, selection.area().map(local), bright, dark));
                continue;
            }
            WM_MOUSEMOVE => {
                selection.move_to(at());
                None
            }
            WM_LBUTTONDOWN => {
                // SAFETY: the window belongs to this thread.
                unsafe { SetCapture(frame.handle()) };
                selection.press(at());
                None
            }
            WM_LBUTTONUP => {
                // SAFETY: takes no arguments.
                let _ = unsafe { ReleaseCapture() };
                selection.release(at())
            }
            WM_KEYDOWN => {
                pressed = Some(key);
                if let Some((x, y)) = step(key) {
                    let from = selection.pointer();
                    // The mouse message that follows moves the frame.
                    // SAFETY: takes plain numbers.
                    let _ = unsafe { SetCursorPos(from.0 + x, from.1 + y) };
                }
                None
            }
            WM_KEYUP if pressed.take() == Some(key) => match key {
                VK_ESCAPE => return None,
                VK_RETURN | VK_SPACE => selection.confirm(),
                VK_A => monitor_at(monitors, selection.pointer()).map(Monitor::bounds),
                _ => None,
            },
            _ => {
                frame.dispatch(&message);
                continue;
            }
        };
        if selected.is_some() {
            return selected;
        }
        frame.set_timer(PATIENCE_MS);
        if before != selection.area() {
            let changed = [before, selection.area()].into_iter().flatten();
            changed.for_each(|area| frame.invalidate(grown(local(area), LINE)));
        }
    }
    None
}

/// How far an arrow key moves the pointer.
fn step(key: VIRTUAL_KEY) -> Option<(i32, i32)> {
    // SAFETY: takes a plain number. The top bit tells whether the key is down.
    let is_fine = unsafe { GetKeyState(i32::from(VK_CONTROL.0)) } < 0;
    let far = if is_fine { 1 } else { 10 };
    match key {
        VK_LEFT => Some((-far, 0)),
        VK_RIGHT => Some((far, 0)),
        VK_UP => Some((0, -far)),
        VK_DOWN => Some((0, far)),
        _ => None,
    }
}

/// Two signed 16 bit numbers, from the corner of the window.
fn point(place: LPARAM, screen: Rect) -> (i32, i32) {
    let (x, y) = (place.0 as i16, (place.0 >> 16) as i16);
    (screen.x + i32::from(x), screen.y + i32::from(y))
}

fn grown(area: Rect, by: i32) -> Rect {
    Rect::new(area.x - by, area.y - by, area.w + 2 * by, area.h + 2 * by)
}

/// Paints every pixel once, from the inside to the outside, so nothing flickers.
fn paint(dc: HDC, part: Rect, selected: Option<Rect>, bright: &Shot, dark: &Shot) {
    if let Some(inner) = selected {
        let outer = grown(inner, LINE);
        let exclude = |area: Rect| {
            // SAFETY: only changes where this `dc` paints.
            unsafe { ExcludeClipRect(dc, area.x, area.y, area.right(), area.bottom()) };
        };
        copy(dc, bright, inner);
        exclude(inner);
        // SAFETY: the brush belongs to Windows, and the rectangle is valid for the duration of the call.
        unsafe { FillRect(dc, &outer.into(), HBRUSH(GetStockObject(WHITE_BRUSH).0)) };
        exclude(outer);
    }
    copy(dc, dark, part);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appwindows::testing::{desktop_lock, wait_until, TestWindow};
    use crate::desktop::focus;
    use crate::screen::tests::{assert_captured, topmost, BLUE};
    use windows::Win32::Foundation::{HWND, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WS_POPUP};

    /// Sends messages to the open selection like mouse and keyboard would.
    struct Hand {
        window: HWND,
        screen: Rect,
    }

    impl Hand {
        fn mouse(&self, message: u32, (x, y): (i32, i32)) {
            let place = ((y - self.screen.y) << 16) | ((x - self.screen.x) & 0xFFFF);
            self.send(message, 0, place as isize);
        }

        fn key(&self, key: VIRTUAL_KEY) {
            self.send(WM_KEYDOWN, key.0, 0);
            self.send(WM_KEYUP, key.0, 0);
        }

        fn send(&self, message: u32, w: u16, l: isize) {
            // SAFETY: these messages carry plain numbers.
            unsafe { PostMessageW(Some(self.window), message, WPARAM(w.into()), LPARAM(l)) }.unwrap();
        }
    }

    fn pick_with(act: impl FnOnce(&Hand) + Send + 'static) -> Option<Picked> {
        let hand = std::thread::spawn(move || {
            let window = || OPEN.load(Ordering::Acquire);
            assert!(
                wait_until(|| window() > CANCELLED && crate::desktop::is_visible(window())),
                "nothing opened"
            );
            let _pixels = PhysicalPixels::new();
            act(&Hand {
                window: HWND(window() as *mut _),
                screen: virtual_screen(),
            });
        });
        let picked = pick("Drag a frame around the text. Esc cancels.");
        hand.join().unwrap();
        picked.unwrap()
    }

    #[test]
    fn the_drawn_frame_is_what_comes_back() {
        let _desktop = desktop_lock();
        let _sheet = topmost(Rect::new(200, 200, 300, 200), BLUE);
        assert_captured(BLUE, "before the picture is taken");
        let picked = pick_with(|hand| {
            hand.mouse(WM_LBUTTONDOWN, (249, 239));
            hand.mouse(WM_LBUTTONUP, (251, 241));
            hand.mouse(WM_LBUTTONDOWN, (449, 349));
            hand.mouse(WM_MOUSEMOVE, (300, 300));
            hand.mouse(WM_LBUTTONUP, (250, 250));
        });
        let picked = picked.unwrap();
        assert_eq!(picked.area, Rect::new(250, 250, 200, 100), "the click before does not count");
        assert!(picked.scale >= 1.0);
        assert_eq!((picked.picture.width, picked.picture.height), (200, 100));
        let blue = picked.picture.bgra.chunks(4).filter(|pixel| **pixel == BLUE).count();
        assert_eq!(blue, 200 * 100, "neither dark nor with the line of the frame");
        assert!(!close(), "nothing is open any more");
    }

    #[test]
    fn a_whole_monitor_can_be_taken_with_one_key() {
        let _desktop = desktop_lock();
        let picked = pick_with(|hand| {
            hand.mouse(WM_MOUSEMOVE, (5, 5));
            // Was pressed for something else before the selection opened.
            hand.send(WM_KEYUP, VK_RETURN.0, 0);
            hand.key(VK_A);
        });
        let area = picked.unwrap().area;
        assert!(monitors::list().iter().any(|monitor| monitor.bounds() == area), "{area:?}");
    }

    #[test]
    fn the_keyboard_draws_a_frame() {
        let _desktop = desktop_lock();
        let picked = pick_with(|hand| {
            hand.mouse(WM_MOUSEMOVE, (100, 100));
            hand.key(VK_RETURN);
            hand.mouse(WM_MOUSEMOVE, (149, 129));
            hand.key(VK_SPACE);
        });
        assert_eq!(picked.unwrap().area, Rect::new(100, 100, 50, 30));
    }

    #[test]
    fn it_can_be_cancelled_and_returns_the_focus() {
        let _desktop = desktop_lock();
        let app = TestWindow::new("NobleApp", "App", Rect::new(100, 100, 300, 200), WS_POPUP);
        let ways: [fn(&Hand); 4] = [
            |hand| hand.key(VK_ESCAPE),
            |hand| hand.mouse(WM_RBUTTONUP, (10, 10)),
            |_| assert!(close()),
            |_| {
                assert!(pick("").is_err(), "only one at a time");
                assert!(close());
            },
        ];
        for way in ways {
            focus(app.id()).unwrap();
            assert_eq!(pick_with(way), None);
            // SAFETY: takes no arguments.
            assert_eq!(unsafe { GetForegroundWindow() }, app.0);
        }
    }
}
