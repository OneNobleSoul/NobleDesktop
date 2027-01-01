//! A short notice on the screen that never takes the focus and is left out of captures.

use crate::monitors::Rect;
use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Gone after 3 seconds.
    Normal,
    /// Gone after 8 seconds.
    Warning,
}

/// Runs on the thread of the label when it is clicked.
pub type OnClick = Box<dyn Fn() + Send>;

/// Shows `text` with smaller lines `detail`, which may be empty. Replaces the label before. Stands next to
/// `near` inside of the work area, or at the top of the monitor with the pointer. Nothing is shown when
/// Windows would not leave it out of captures, and that is an error.
pub fn show(text: &str, detail: &str, near: Option<Rect>, tone: Tone, on_click: Option<OnClick>) -> Result<()> {
    imp::show(text, detail, near, tone, on_click)
}

/// Takes the label away, if there is one.
pub fn hide() {
    imp::hide();
}

/// Distance to the area next to it and to the edges of the screen, for a scale of 100 %.
#[cfg(any(windows, test))]
const GAP: f64 = 12.0;

/// Distance to the upper edge of the monitor, below the island when it is closed.
#[cfg(any(windows, test))]
const TOP: f64 = 72.0;

/// Below `near`, above it when there is no room, and inside of it when it fills the screen.
#[cfg(any(windows, test))]
fn place((w, h): (i32, i32), near: Option<Rect>, work: Rect, scale: f64) -> Rect {
    let gap = (GAP * scale) as i32;
    let fit = |start: i32, size: i32, from: i32, to: i32| start.min(to - gap - size).max(from + gap);
    let Some(near) = near else {
        return Rect::new(work.x + (work.w - w) / 2, work.y + (TOP * scale) as i32, w, h);
    };
    let (below, above) = (near.bottom() + gap, near.y - gap - h);
    let y = if below + h + gap <= work.bottom() {
        below
    } else if above >= work.y + gap {
        above
    } else {
        near.bottom() - gap - h
    };
    Rect::new(
        fit(near.x + (near.w - w) / 2, w, work.x, work.right()),
        fit(y, h, work.y, work.bottom()),
        w,
        h,
    )
}

#[cfg(windows)]
mod card;
#[cfg(windows)]
pub(crate) use card::Card;

#[cfg(windows)]
mod imp {
    use super::{place, Card, OnClick, Rect, Result, Tone};
    use crate::input::cursor_pos;
    use crate::screen::frame::{ask_to_close, copy, Frame, WM_GIVE_UP};
    use crate::screen::shot::{PhysicalPixels, Shot};
    use crate::{monitors, WinError};
    use std::sync::{mpsc, Mutex, MutexGuard, PoisonError};
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{IDC_ARROW, IDC_HAND, WM_LBUTTONUP, WM_PAINT, WM_TIMER};

    /// Window of the label that can be seen, or 0.
    static SHOWN: Mutex<isize> = Mutex::new(0);

    fn shown() -> MutexGuard<'static, isize> {
        SHOWN.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn show(text: &str, detail: &str, near: Option<Rect>, tone: Tone, on_click: Option<OnClick>) -> Result<()> {
        // Two at once would both replace the same label before.
        static TURN: Mutex<()> = Mutex::new(());
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let (text, detail) = (text.to_owned(), detail.to_owned());
        let (ready, started) = mpsc::channel();
        std::thread::Builder::new().name("label".into()).spawn(move || {
            let _pixels = PhysicalPixels::new();
            let (frame, picture) = match open(&text, &detail, near, tone, on_click.is_some()) {
                Ok(label) => label,
                Err(error) => return drop(ready.send(Err(error))),
            };
            ask_to_close(std::mem::replace(&mut *shown(), frame.id()));
            let _ = ready.send(Ok(()));
            let is_clicked = wait(&frame, &picture, tone);
            {
                let mut shown = shown();
                if *shown == frame.id() {
                    *shown = 0;
                }
            }
            drop(frame);
            if let Some(on_click) = on_click.filter(|_| is_clicked) {
                on_click();
            }
        })?;
        started.recv().map_err(|_| WinError::Invalid("the label did not start".into()))?
    }

    pub fn hide() {
        let mut shown = shown();
        if *shown != 0 {
            ask_to_close(std::mem::take(&mut *shown));
        }
    }

    fn open(text: &str, detail: &str, near: Option<Rect>, tone: Tone, has_click: bool) -> Result<(Frame, Shot)> {
        let monitors = monitors::list();
        let (x, y) = near.map_or_else(cursor_pos, |near| (near.x + near.w / 2, near.y + near.h / 2));
        let under = monitors.iter().find(|m| m.bounds().contains(&Rect::new(x, y, 1, 1)));
        let monitor = under
            .or(monitors.first())
            .ok_or_else(|| WinError::Invalid("no monitor was found".into()))?;
        let card = Card {
            text,
            detail,
            is_warning: tone == Tone::Warning,
            scale: monitor.scale,
        };
        let work = monitor.work_area();
        let size = card.size(work.w)?;
        let picture = Shot::blank(Rect::new(0, 0, size.0, size.1))?;
        card.draw(picture.dc(), Rect::new(0, 0, size.0, size.1));
        let cursor = if has_click { IDC_HAND } else { IDC_ARROW };
        let frame = Frame::new(w!("NobleLabel"), text, cursor, place(size, near, work, monitor.scale), false)?;
        frame.round_corners();
        frame.reveal(false, |dc, part| copy(dc, &picture, part))?;
        Ok((frame, picture))
    }

    /// Until it is clicked, which is true, or its time is over.
    fn wait(frame: &Frame, picture: &Shot, tone: Tone) -> bool {
        frame.set_timer(match tone {
            Tone::Normal => 3_000,
            Tone::Warning => 8_000,
        });
        while let Some(message) = frame.next_message() {
            match message.message {
                WM_PAINT => frame.paint(|dc, part| copy(dc, picture, part)),
                WM_LBUTTONUP => return true,
                WM_TIMER | WM_GIVE_UP => return false,
                _ => frame.dispatch(&message),
            }
        }
        false
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::appwindows::testing::{desktop_lock, wait_until};
        use crate::desktop::is_visible;
        use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect, PostMessageW};

        const NEAR: Rect = Rect::new(300, 200, 200, 100);

        #[test]
        fn a_label_replaces_the_one_before_and_leaves_the_focus_alone() {
            let _desktop = desktop_lock();
            // SAFETY: takes no arguments.
            let in_front = || unsafe { GetForegroundWindow() };
            let before = in_front();
            show("Reading text", "", Some(NEAR), Tone::Normal, None).unwrap();
            let first = *shown();
            assert!(is_visible(first));
            show("12 characters copied", "Invoice 4711 & more", Some(NEAR), Tone::Warning, None).unwrap();
            let second = *shown();
            assert!(is_visible(second) && second != first);
            assert!(wait_until(|| !is_visible(first)), "the first one is gone");
            assert_eq!(in_front(), before);
            let mut place = Default::default();
            // SAFETY: the pointer is valid for the duration of the call.
            unsafe { GetWindowRect(HWND(second as *mut _), &mut place) }.unwrap();
            assert!(Rect::from(place).y >= NEAR.bottom(), "{place:?}");
            hide();
            assert!(wait_until(|| !is_visible(second)));
            assert_eq!(*shown(), 0);
            hide();
        }

        #[test]
        fn a_click_closes_it_and_runs_once() {
            let _desktop = desktop_lock();
            let (sender, clicks) = mpsc::channel();
            show("Done", "", None, Tone::Normal, Some(Box::new(move || sender.send(()).unwrap()))).unwrap();
            let label = *shown();
            for _ in 0..2 {
                // SAFETY: the message carries plain numbers. The second one may find nothing any more.
                let _ = unsafe { PostMessageW(Some(HWND(label as *mut _)), WM_LBUTTONUP, WPARAM(0), LPARAM(0)) };
            }
            clicks.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            assert!(!is_visible(label));
            assert!(clicks.recv().is_err(), "the thread has ended without another one");
        }

        #[test]
        fn it_goes_by_itself() {
            let _desktop = desktop_lock();
            show("Done", "", None, Tone::Normal, None).unwrap();
            let label = *shown();
            assert!(is_visible(label));
            assert!(wait_until(|| !is_visible(label)));
            assert_eq!(*shown(), 0);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{OnClick, Rect, Result, Tone};
    use crate::WinError;

    pub fn show(_text: &str, _detail: &str, _near: Option<Rect>, _tone: Tone, _on_click: Option<OnClick>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn hide() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Rect = Rect::new(-1920, 0, 1920, 1040);

    #[test]
    fn a_label_stands_next_to_its_area() {
        let size = (300, 60);
        let at = |near| place(size, Some(near), WORK, 1.0);
        assert_eq!(at(Rect::new(-1000, 100, 400, 200)), Rect::new(-950, 312, 300, 60), "below");
        assert_eq!(at(Rect::new(-1000, 800, 400, 200)), Rect::new(-950, 728, 300, 60), "above");
        assert_eq!(at(Rect::new(-1920, 0, 1920, 1080)), Rect::new(-1110, 968, 300, 60), "inside");
        assert_eq!(at(Rect::new(-1920, 100, 20, 20)).x, -1908, "never beyond the left edge");
        assert_eq!(at(Rect::new(-20, 100, 20, 20)).right(), -12, "never beyond the right edge");
    }

    #[test]
    fn without_an_area_it_stands_at_the_top() {
        assert_eq!(place((300, 60), None, WORK, 2.0), Rect::new(-1110, 144, 300, 60));
    }

    #[test]
    fn a_label_that_is_too_large_begins_at_the_edge() {
        let label = place((5_000, 5_000), Some(Rect::new(-1000, 100, 10, 10)), WORK, 1.0);
        assert_eq!((label.x, label.y), (-1908, 12));
    }
}
