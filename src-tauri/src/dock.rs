//! Size and place of the dock window and the strip it needs at the screen edge.

use std::sync::Mutex;

use noble_core::model::{DockEdge, ModuleId, Settings};
use noble_win::monitors::{Monitor, Rect};
use tauri::{AppHandle, Manager};

use crate::log::log;
use crate::state::{lock, AppState};
use crate::windows::{dock_rect, enabled, handle, set_rect, system_monitors, DOCK};
use crate::worker;

/// Size of the dock window in CSS pixels, as reported by the dock itself.
static SIZE: Mutex<(f64, f64)> = Mutex::new((400.0, 80.0));

pub fn resize(app: &AppHandle, width: f64, height: f64) {
    let size = (width.clamp(1.0, 8000.0), height.clamp(1.0, 8000.0));
    if std::mem::replace(&mut *lock(&SIZE), size) != size {
        layout(app);
    }
}

/// Thickness of the strip in physical pixels: icons, padding of the dock and the gap to the edge.
fn strip(settings: &Settings, scale: f64) -> i32 {
    ((f64::from(settings.appearance.dock.icon_size) + 20.0 + 12.0) * scale).round() as i32
}

/// Other programs keep off the strip. A dock that hides itself needs none.
fn reserves(settings: &Settings) -> bool {
    settings.dock.reserve && !settings.dock.autohide
}

/// The part of the monitor with the dock that is left for our own windows. Windows knows nothing
/// about the strip of a floating dock, they keep off it as if it was reserved.
pub fn free_area(settings: &Settings, monitor: &Monitor) -> Rect {
    let area = monitor.work_area();
    let dock = &settings.dock;
    if !enabled(settings, ModuleId::Dock) || dock.autohide || dock.reserve {
        return area;
    }
    let px = strip(settings, monitor.scale).min(area.w.min(area.h) / 2);
    match settings.appearance.dock.edge {
        DockEdge::Bottom => Rect { h: area.h - px, ..area },
        DockEdge::Right => Rect { w: area.w - px, ..area },
        DockEdge::Top => Rect {
            y: area.y + px,
            h: area.h - px,
            ..area
        },
        DockEdge::Left => Rect {
            x: area.x + px,
            w: area.w - px,
            ..area
        },
    }
}

pub fn layout(app: &AppHandle) {
    worker::queue(app, |app| {
        let Some(window) = app.get_webview_window(DOCK) else { return };
        let settings = app.state::<AppState>().settings();
        let edge = settings.appearance.dock.edge;
        let (width, height) = *lock(&SIZE);
        let hwnd = handle(&window);
        // Before the work area is read, which grows by this.
        if !reserves(&settings) {
            noble_win::taskbar::appbar_unregister(hwnd);
        }
        let Some(monitor) = system_monitors(app).into_iter().next() else {
            return;
        };
        // The dock lies on the edge it reserved, so its own strip counts as free space.
        let mut area = monitor.work_area();
        let register = || noble_win::taskbar::appbar_register(hwnd, edge, strip(&settings, monitor.scale), &monitor);
        match reserves(&settings).then(register) {
            None => {}
            Some(Err(error)) => log!("dock: {error}"),
            Some(Ok(strip)) => match edge {
                DockEdge::Bottom => area.h = strip.bottom() - area.y,
                DockEdge::Right => area.w = strip.right() - area.x,
                DockEdge::Top => {
                    area.h += area.y - strip.y;
                    area.y = strip.y;
                }
                DockEdge::Left => {
                    area.w += area.x - strip.x;
                    area.x = strip.x;
                }
            },
        }
        if let Err(error) = set_rect(&window, dock_rect(edge, width, height, &monitor, area)) {
            log!("dock: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1920 x 1080 with a taskbar of 48 pixels at the bottom.
    fn monitor(scale: f64) -> Monitor {
        Monitor {
            index: 0,
            name: String::new(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale,
            primary: true,
            work_x: 0,
            work_y: 0,
            work_width: 1920,
            work_height: 1032,
        }
    }

    #[test]
    fn our_windows_keep_off_a_floating_dock() {
        let mut settings = Settings::default();
        let mut area = |edge, scale| {
            settings.appearance.dock.edge = edge;
            free_area(&settings, &monitor(scale))
        };
        assert_eq!(area(DockEdge::Bottom, 1.0), Rect::new(0, 0, 1920, 956), "above the taskbar");
        assert_eq!(area(DockEdge::Top, 1.0), Rect::new(0, 76, 1920, 956));
        assert_eq!(area(DockEdge::Left, 1.5), Rect::new(114, 0, 1806, 1032));
        assert_eq!(area(DockEdge::Right, 1.5), Rect::new(0, 0, 1806, 1032));
    }

    #[test]
    fn nothing_is_taken_off_twice() {
        let screen = monitor(1.0);
        let free = |change: fn(&mut Settings)| {
            let mut settings = Settings::default();
            change(&mut settings);
            free_area(&settings, &screen)
        };
        let whole = screen.work_area();
        assert_eq!(free(|s| s.dock.reserve = true), whole, "Windows has taken the strip off");
        assert_eq!(free(|s| s.dock.autohide = true), whole);
        let without_dock = |s: &mut Settings| {
            s.modules.insert(ModuleId::Dock, false);
        };
        assert_eq!(free(without_dock), whole);
    }

    #[test]
    fn a_dock_that_hides_itself_reserves_nothing() {
        let mut settings = Settings::default();
        assert!(!reserves(&settings), "it floats unless the user wants something else");
        settings.dock.reserve = true;
        assert!(reserves(&settings));
        settings.dock.autohide = true;
        assert!(!reserves(&settings));
    }

    #[test]
    fn a_tiny_screen_keeps_half_of_its_room() {
        let tiny = Monitor {
            work_height: 100,
            ..monitor(2.0)
        };
        assert_eq!(free_area(&Settings::default(), &tiny).h, 50);
    }
}
