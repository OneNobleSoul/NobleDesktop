//! Places of windows as fractions of a work area and back to pixels.

use super::setup::Seen;
use super::{find_monitor, WindowState, WorkspaceMonitor, WorkspaceWindow, MIN_SIDE};

/// Smallest size a window gets, in pixels. Otherwise a small part of a small monitor is no longer a window.
const MIN_SIZE: (i32, i32) = (200, 150);
/// Programs round, and borders are estimated now and then.
const TOLERANCE: u32 = 2;

/// Physical pixels of the virtual screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    fn right(&self) -> i32 {
        self.x.saturating_add(self.w)
    }

    fn bottom(&self) -> i32 {
        self.y.saturating_add(self.h)
    }

    /// Pixels both areas share.
    fn overlap(&self, other: &Self) -> i64 {
        let shared = |from: i32, to: i32| i64::from(to.saturating_sub(from).max(0));
        shared(self.x.max(other.x), self.right().min(other.right())) * shared(self.y.max(other.y), self.bottom().min(other.bottom()))
    }

    /// Square of the distance between the two centres.
    fn distance(&self, other: &Self) -> i128 {
        let twice = |start: i32, length: i32| 2 * i128::from(start) + i128::from(length);
        let (x, y) = (
            twice(self.x, self.w) - twice(other.x, other.w),
            twice(self.y, self.h) - twice(other.y, other.h),
        );
        x * x + y * y
    }
}

/// A monitor that is connected now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Screen {
    pub monitor: WorkspaceMonitor,
    pub bounds: Area,
    /// Without the taskbar and other bars.
    pub work: Area,
}

/// Names come from Windows. Two monitors of the same model are told apart by their order.
pub fn screens(present: impl IntoIterator<Item = (String, bool, Area, Area)>) -> Vec<Screen> {
    let mut screens: Vec<Screen> = Vec::new();
    for (index, (name, primary, bounds, work)) in (0u32..).zip(present) {
        let nth = screens.iter().filter(|screen| screen.monitor.name == name).count() as u32;
        screens.push(Screen {
            monitor: WorkspaceMonitor { name, nth, index, primary },
            bounds,
            work,
        });
    }
    screens
}

/// The screen most of a window is on, or the nearest one.
fn screen_of<'a>(shown: &Area, screens: &'a [Screen]) -> Option<&'a Screen> {
    screens
        .iter()
        // The first one wins a tie, and that is the primary one.
        .rev()
        .max_by_key(|screen| (screen.bounds.overlap(shown), -screen.bounds.distance(shown)))
}

/// Remembers where a window is. `shown` decides about the monitor, `area` is the place it goes back to when
/// it is maximized or minimized now. `None` without monitors.
pub fn place_of(state: WindowState, area: &Area, shown: &Area, screens: &[Screen]) -> Option<WorkspaceWindow> {
    let screen = screen_of(shown, screens)?;
    let fraction = |from: i32, length: i32| f64::from(from) / f64::from(length.max(1));
    let (w, h) = (fraction(area.w, screen.work.w), fraction(area.h, screen.work.h));
    let (x, y) = (
        fraction(area.x.saturating_sub(screen.work.x), screen.work.w),
        fraction(area.y.saturating_sub(screen.work.y), screen.work.h),
    );
    let (w, h) = (w.clamp(MIN_SIDE, 1.0), h.clamp(MIN_SIDE, 1.0));
    Some(WorkspaceWindow {
        monitor: screen.monitor.clone(),
        x: x.clamp(0.0, 1.0 - w),
        y: y.clamp(0.0, 1.0 - h),
        w,
        h,
        state,
    })
}

/// Where a window belongs now: its screen and the pixels inside of the work area. `None` without monitors.
pub fn area_for<'a>(window: &WorkspaceWindow, screens: &'a [Screen]) -> Option<(&'a Screen, Area)> {
    let present: Vec<_> = screens.iter().map(|screen| screen.monitor.clone()).collect();
    let screen = &screens[find_monitor(&window.monitor, &present)?];
    let work = screen.work;
    // Edges are rounded, not sizes, so two windows side by side leave no gap. The cast saturates, a file
    // may hold any number.
    let edge = |fraction: f64, length: i32| (fraction * f64::from(length)).round() as i32;
    let span = |from: f64, size: f64, length: i32, least: i32| {
        let start = edge(from, length);
        let size = edge(from + size, length).saturating_sub(start).max(least).min(length);
        (start.clamp(0, (length - size).max(0)), size)
    };
    let (x, w) = span(window.x, window.w, work.w, MIN_SIZE.0);
    let (y, h) = span(window.y, window.h, work.h, MIN_SIZE.1);
    Some((screen, Area::new(work.x + x, work.y + y, w, h)))
}

/// Whether a window stands where it should. For a maximized one only the monitor counts, and a minimized
/// one is nowhere.
pub fn is_in_place(wanted: WindowState, area: &Area, screen: &Screen, seen: &Seen) -> bool {
    let is_near = |a: i32, b: i32| a.abs_diff(b) <= TOLERANCE;
    let (now, shown) = (&seen.area, &seen.shown);
    wanted == seen.state
        && match wanted {
            WindowState::Minimized => true,
            WindowState::Maximized => screen.bounds.overlap(shown) * 2 > i64::from(shown.w) * i64::from(shown.h),
            // The right and lower edge instead of the size, otherwise two deviations would add up.
            WindowState::Normal => {
                is_near(area.x, now.x)
                    && is_near(area.y, now.y)
                    && is_near(area.right(), now.right())
                    && is_near(area.bottom(), now.bottom())
            }
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(name: &str, x: i32, y: i32, w: i32, h: i32, primary: bool) -> (String, bool, Area, Area) {
        (name.into(), primary, Area::new(x, y, w, h), Area::new(x, y, w, h - 40))
    }

    /// A screen with 100 % and a larger one to the left with 200 %, both with a taskbar of 40 pixels.
    fn two() -> Vec<Screen> {
        screens([screen("A", 0, 0, 1920, 1080, true), screen("B", -3840, -500, 3840, 2160, false)])
    }

    fn remembered(area: Area, screens: &[Screen]) -> WorkspaceWindow {
        place_of(WindowState::Normal, &area, &area, screens).unwrap()
    }

    #[test]
    fn a_place_comes_back_to_the_pixel() {
        let screens = two();
        for area in [
            Area::new(0, 0, 1920, 1040),
            Area::new(960, 0, 960, 1040),
            Area::new(123, 45, 677, 333),
            Area::new(-3840, -500, 1281, 2120),
            Area::new(-1000, 700, 999, 901),
        ] {
            let window = remembered(area, &screens);
            let (screen, back) = area_for(&window, &screens).unwrap();
            assert_eq!(back, area);
            assert_eq!(screen.monitor.name, if area.x < 0 { "B" } else { "A" });
        }
    }

    #[test]
    fn halves_meet_on_every_size() {
        for width in [1366, 1919, 2561, 3440] {
            let screens = screens([screen("A", 0, 0, width, 1081, true)]);
            let half = |x: f64| WorkspaceWindow {
                x,
                w: 0.5,
                h: 1.0,
                ..WorkspaceWindow::default()
            };
            let (left, right) = (area_for(&half(0.0), &screens).unwrap().1, area_for(&half(0.5), &screens).unwrap().1);
            assert_eq!(left.x + left.w, right.x, "{width}");
            assert_eq!(right.x + right.w, width);
        }
    }

    #[test]
    fn the_same_place_fits_a_monitor_of_another_size() {
        let window = remembered(Area::new(-1920, -500, 1920, 2120), &two());
        assert_eq!((window.monitor.name.as_str(), window.x, window.w), ("B", 0.5, 0.5));
        // The large screen is gone, the window takes the right half of the other one.
        let left = screens([screen("A", 0, 0, 1920, 1080, true)]);
        assert_eq!(area_for(&window, &left).unwrap().1, Area::new(960, 0, 960, 1040));
    }

    #[test]
    fn windows_stay_on_the_screen() {
        let screens = two();
        // Half outside, as a window the user has pushed to the side.
        let window = remembered(Area::new(1700, 900, 800, 600), &screens);
        assert_eq!(area_for(&window, &screens).unwrap().1, Area::new(1120, 440, 800, 600));
        // Larger than the work area.
        let window = remembered(Area::new(-50, -50, 5000, 5000), &screens[..1]);
        assert_eq!(area_for(&window, &screens).unwrap().1, Area::new(0, 0, 1920, 1040));
        // Tiny, and a screen that is smaller than the smallest window.
        let window = remembered(Area::new(10, 10, 20, 20), &screens);
        assert_eq!(area_for(&window, &screens).unwrap().1, Area::new(10, 10, 200, 150));
        let small = super::screens([screen("S", 0, 0, 160, 120, true)]);
        assert_eq!(area_for(&window, &small).unwrap().1, Area::new(0, 0, 160, 80));
    }

    #[test]
    fn nonsense_in_the_file_still_gives_a_window_on_the_screen() {
        let screens = two();
        for (x, y, w, h) in [(1e300, -1e300, 1e300, -5.0), (0.99, 0.99, 0.0, 0.0), (f64::NAN, 2.0, f64::NAN, 1.0)] {
            let window = WorkspaceWindow {
                x,
                y,
                w,
                h,
                ..WorkspaceWindow::default()
            };
            let (screen, area) = area_for(&window, &screens).unwrap();
            assert!(area.w >= 200 && area.h >= 150, "{area:?}");
            assert_eq!(screen.work.overlap(&area), i64::from(area.w) * i64::from(area.h), "{area:?}");
        }
        assert!(area_for(&WorkspaceWindow::default(), &[]).is_none());
        assert!(place_of(WindowState::Normal, &Area::default(), &Area::default(), &[]).is_none());
    }

    #[test]
    fn a_window_belongs_to_the_screen_it_covers_most() {
        let screens = two();
        let name = |area: Area| screen_of(&area, &screens).unwrap().monitor.name.as_str();
        assert_eq!(name(Area::new(-100, 0, 500, 500)), "A");
        assert_eq!(name(Area::new(-400, 0, 500, 500)), "B");
        assert_eq!(name(Area::new(-250, 0, 500, 500)), "A", "half and half goes to the primary one");
        assert_eq!(name(Area::new(-32000, -32000, 160, 28)), "B", "the nearest one");
        assert_eq!(name(Area::new(2500, 0, 500, 500)), "A");
    }

    #[test]
    fn a_maximized_window_keeps_the_place_it_goes_back_to() {
        let screens = two();
        // Maximized on B, but its normal place is on A.
        let window = place_of(
            WindowState::Maximized,
            &Area::new(100, 100, 800, 600),
            &Area::new(-3848, -508, 3856, 2136),
            &screens,
        )
        .unwrap();
        assert_eq!(window.monitor.name, "B");
        assert!((0.0..=1.0 - window.w).contains(&window.x));
        let (screen, area) = area_for(&window, &screens).unwrap();
        let is_right = |state, shown: Area| {
            let seen = Seen {
                state,
                shown,
                ..Seen::default()
            };
            is_in_place(WindowState::Maximized, &area, screen, &seen)
        };
        let (here, there) = (Area::new(-3848, -508, 3856, 2136), Area::new(-8, -8, 1936, 1056));
        assert!(is_right(WindowState::Maximized, here));
        assert!(!is_right(WindowState::Maximized, there), "on the other monitor");
        assert!(!is_right(WindowState::Normal, here));
    }

    #[test]
    fn two_pixels_are_close_enough() {
        let screens = two();
        let wanted = Area::new(100, 100, 800, 600);
        let is_right = |state, area: Area| {
            let seen = Seen {
                state,
                area,
                ..Seen::default()
            };
            is_in_place(state, &wanted, &screens[0], &seen)
        };
        assert!(is_right(WindowState::Normal, Area::new(98, 102, 802, 598)));
        assert!(!is_right(WindowState::Normal, Area::new(97, 100, 800, 600)));
        assert!(!is_right(WindowState::Normal, Area::new(100, 100, 803, 600)));
        assert!(is_right(WindowState::Minimized, Area::default()));
    }

    #[test]
    fn equal_monitors_are_counted() {
        let screens = screens([
            screen("A", 0, 0, 100, 100, true),
            screen("B", 100, 0, 100, 100, false),
            screen("A", 200, 0, 100, 100, false),
        ]);
        let order: Vec<_> = screens
            .iter()
            .map(|s| (s.monitor.name.as_str(), s.monitor.nth, s.monitor.index))
            .collect();
        assert_eq!(order, [("A", 0, 0), ("B", 0, 1), ("A", 1, 2)]);
    }
}
