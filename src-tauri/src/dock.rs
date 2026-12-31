//! Size and place of the dock window and the screen edge it reserves.

use std::sync::Mutex;

use noble_core::model::DockEdge;
use tauri::{AppHandle, Manager};

use crate::log::log;
use crate::state::{lock, AppState};
use crate::windows::{dock_rect, handle, monitors, set_rect, DOCK};
use crate::worker;

/// Size of the dock window in CSS pixels, as reported by the dock itself.
static SIZE: Mutex<(f64, f64)> = Mutex::new((400.0, 80.0));

pub fn resize(app: &AppHandle, width: f64, height: f64) {
    let size = (width.clamp(1.0, 8000.0), height.clamp(1.0, 8000.0));
    if std::mem::replace(&mut *lock(&SIZE), size) != size {
        layout(app);
    }
}

/// Thickness of the reserved edge in CSS pixels: icons, padding of the dock and the gap to the edge.
fn reserved(icon_size: u32) -> f64 {
    f64::from(icon_size) + 20.0 + 12.0
}

pub fn layout(app: &AppHandle) {
    worker::queue(app, |app| {
        let Some(window) = app.get_webview_window(DOCK) else { return };
        let Some(monitor) = monitors(app).into_iter().next() else { return };
        let settings = app.state::<AppState>().settings();
        let edge = settings.appearance.dock.edge;
        let (width, height) = *lock(&SIZE);
        let hwnd = handle(&window);
        // The dock lies on the edge it reserved, so its own strip counts as free space.
        let mut area = monitor.work_area();
        let registered = if settings.dock.autohide {
            noble_win::taskbar::appbar_unregister(hwnd);
            Ok(None)
        } else {
            let px = (reserved(settings.appearance.dock.icon_size) * monitor.scale).round() as i32;
            noble_win::taskbar::appbar_register(hwnd, edge, px, &monitor).map(Some)
        };
        if let Ok(Some(strip)) = registered {
            match edge {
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
            }
        }
        if let Err(error) = set_rect(&window, dock_rect(edge, width, height, &monitor, area)) {
            log!("dock: {error}");
        }
    });
}
