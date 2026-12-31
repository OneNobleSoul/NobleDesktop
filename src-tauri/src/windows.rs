//! Creates, places and removes the windows of the app.
//!
//! Windows are built outside of the main thread: WebView2 needs the main thread to
//! keep pumping messages while a webview is created.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use noble_core::model::{DockEdge, ModuleId, Settings};
use noble_win::monitors::{Monitor, Rect};
use tauri::webview::WebviewWindowBuilder;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, AppState};
use crate::worker;

pub const HUB: &str = "hub";
pub const DOCK: &str = "dock";
pub const FLYOUT: &str = "flyout";
pub const RECORDER: &str = "recorder";

/// All own windows share one browser process, which needs identical arguments.
/// Chromium takes the wallpaper for covered and stops drawing it, so that check is off.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion \
--disable-backgrounding-occluded-windows --autoplay-policy=no-user-gesture-required";

pub fn enabled(settings: &Settings, module: ModuleId) -> bool {
    settings.modules.get(&module).copied().unwrap_or(true)
}

/// Raw handle for the Windows functions, 0 on other systems.
pub fn handle(window: &WebviewWindow) -> isize {
    #[cfg(windows)]
    return window.hwnd().map(|h| h.0 as isize).unwrap_or(0);
    #[cfg(not(windows))]
    {
        let _ = window;
        0
    }
}

/// Layer windows a desktop with these settings needs.
fn wanted(settings: &Settings, monitors: usize, hidden: bool) -> BTreeSet<String> {
    let mut labels = BTreeSet::new();
    if hidden {
        return labels;
    }
    for index in 0..monitors {
        if enabled(settings, ModuleId::Wallpaper) {
            labels.insert(format!("wallpaper-{index}"));
        }
        if enabled(settings, ModuleId::Widgets) {
            labels.insert(format!("desk-{index}"));
        }
        // Effects are everywhere. The companion and its speech bubbles live on the first monitor.
        let speaks = [ModuleId::Companion, ModuleId::Guard, ModuleId::Reminders]
            .into_iter()
            .any(|m| enabled(settings, m));
        if enabled(settings, ModuleId::Effects) || (index == 0 && speaks) {
            labels.insert(format!("overlay-{index}"));
        }
    }
    if enabled(settings, ModuleId::Dock) && monitors > 0 {
        labels.insert(DOCK.into());
    }
    labels
}

fn is_layer(label: &str) -> bool {
    label == DOCK || ["wallpaper-", "desk-", "overlay-"].iter().any(|prefix| label.starts_with(prefix))
}

pub fn monitor_index(label: &str) -> Option<usize> {
    label.rsplit_once('-').and_then(|(_, n)| n.parse().ok())
}

/// Brings the open windows in line with settings and monitors.
pub fn reconcile(app: &AppHandle) {
    worker::queue(app, |app| {
        let state = app.state::<AppState>();
        let settings = state.settings();
        let hidden = lock(&state.runtime).hidden;
        let monitors = monitors(app);
        let wanted = wanted(&settings, monitors.len(), hidden);
        for (label, window) in app.webview_windows() {
            if is_layer(&label) && !wanted.contains(&label) {
                if label == DOCK {
                    noble_win::taskbar::appbar_unregister(handle(&window));
                }
                let _ = window.destroy();
                lock(&state.hits).remove(&label);
            }
        }
        // The desk is placed relative to the wallpaper, so that one has to exist first.
        let (first, rest): (Vec<_>, Vec<_>) = wanted.into_iter().partition(|label| label.starts_with("wallpaper-"));
        for label in first.into_iter().chain(rest) {
            let monitor = monitor_index(&label).and_then(|i| monitors.get(i)).or(monitors.first());
            let Some(monitor) = monitor else { continue };
            let result = match app.get_webview_window(&label) {
                Some(window) => place(&window, monitor),
                None => create_layer(app, &label, monitor),
            };
            if let Err(error) = result {
                log!("window {label}: {error}");
            }
        }
    });
}

/// Monitors from Windows, or from the toolkit where `noble_win` has no answer.
pub fn monitors(app: &AppHandle) -> Vec<Monitor> {
    let list = noble_win::monitors::list();
    if !list.is_empty() {
        return list;
    }
    let primary = app.primary_monitor().ok().flatten().map(|m| *m.position());
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(index, m)| {
            let (position, size, work) = (m.position(), m.size(), m.work_area());
            Monitor {
                index: index as u32,
                name: m.name().cloned().unwrap_or_default(),
                x: position.x,
                y: position.y,
                width: size.width as i32,
                height: size.height as i32,
                scale: m.scale_factor(),
                primary: primary == Some(*position),
                work_x: work.position.x,
                work_y: work.position.y,
                work_width: work.size.width as i32,
                work_height: work.size.height as i32,
            }
        })
        .collect()
}

fn builder<'a>(app: &'a AppHandle, label: &str, query: &str) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(format!("index.html?{query}").into()))
        .title("NobleDesktop")
        .additional_browser_args(BROWSER_ARGS)
        .visible(false)
}

/// Borderless window without taskbar entry, the base of everything except the hub.
fn bare<'a>(app: &'a AppHandle, label: &str, query: &str) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    builder(app, label, query)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .resizable(false)
        .transparent(true)
        .focused(false)
}

fn create_layer(app: &AppHandle, label: &str, monitor: &Monitor) -> Result<()> {
    let view = label.split('-').next().unwrap_or(label);
    let query = format!("view={view}&monitor={}", monitor.index);
    let window = match view {
        // Files dropped on the shelf widget arrive through the native handler of the desk.
        "desk" => bare(app, label, &query).build()?,
        "wallpaper" => bare(app, label, &query).transparent(false).focusable(false).build()?,
        "overlay" => bare(app, label, &query)
            .focusable(false)
            .always_on_top(true)
            .disable_drag_drop_handler()
            .build()?,
        _ => bare(app, label, &query)
            .always_on_top(true)
            .inner_size(400.0, 80.0)
            .disable_drag_drop_handler()
            .build()?,
    };
    place(&window, monitor)?;
    window.show()?;
    // Showing can reorder windows, so the desk goes back to the bottom afterwards.
    if view == "desk" {
        place(&window, monitor)?;
    }
    Ok(())
}

/// Moves a layer window to its monitor and into its layer.
fn place(window: &WebviewWindow, monitor: &Monitor) -> Result<()> {
    let label = window.label();
    let hwnd = handle(window);
    if hwnd == 0 {
        // Not on Windows: good enough for development.
        let area = if label.starts_with("desk-") {
            monitor.work_area()
        } else {
            monitor.bounds()
        };
        if label != DOCK {
            window.set_position(tauri::PhysicalPosition::new(area.x, area.y))?;
            window.set_size(tauri::PhysicalSize::new(area.w.max(1) as u32, area.h.max(1) as u32))?;
        }
        return Ok(());
    }
    if label.starts_with("wallpaper-") {
        noble_win::desktop::attach_wallpaper(hwnd, &monitor.bounds())?;
    } else if label.starts_with("desk-") {
        noble_win::desktop::make_desk_window(hwnd, &monitor.work_area())?;
    } else if label.starts_with("overlay-") {
        noble_win::desktop::make_overlay_window(hwnd, &monitor.bounds())?;
    }
    Ok(())
}

/// Rectangle of the dock or a panel: centred on its edge, inside the work area. It touches the edge,
/// because the visible gap is part of the window and catches the pointer.
pub fn dock_rect(edge: DockEdge, width: f64, height: f64, monitor: &Monitor, area: Rect) -> Rect {
    let px = |css: f64| (css * monitor.scale).round() as i32;
    let (w, h) = (px(width).clamp(1, area.w.max(1)), px(height).clamp(1, area.h.max(1)));
    let centre_x = area.x + (area.w - w) / 2;
    let centre_y = area.y + (area.h - h) / 2;
    match edge {
        DockEdge::Bottom => Rect::new(centre_x, area.bottom() - h, w, h),
        DockEdge::Top => Rect::new(centre_x, area.y, w, h),
        DockEdge::Left => Rect::new(area.x, centre_y, w, h),
        DockEdge::Right => Rect::new(area.right() - w, centre_y, w, h),
    }
}

pub fn set_rect(window: &WebviewWindow, rect: Rect) -> Result<()> {
    window.set_size(tauri::PhysicalSize::new(rect.w.max(1) as u32, rect.h.max(1) as u32))?;
    window.set_position(tauri::PhysicalPosition::new(rect.x, rect.y))?;
    Ok(())
}

/// Shows the main window, creating it when needed.
pub fn open_hub(app: &AppHandle, page: Option<String>) {
    worker::queue(app, move |app| {
        let result = match app.get_webview_window(HUB) {
            Some(window) => page.map_or(Ok(()), |page| window.emit("hub:page", page)).map(|()| window),
            None => {
                // Only known page names get this far, see `commands::shell::open_hub`.
                let query = page.map_or("view=hub".to_owned(), |page| format!("view=hub&page={page}"));
                builder(app, HUB, &query)
                    .inner_size(1180.0, 760.0)
                    .min_inner_size(960.0, 640.0)
                    .center()
                    .prevent_overflow()
                    .decorations(false)
                    .shadow(true)
                    .disable_drag_drop_handler()
                    .build()
            }
        };
        match result.and_then(|window| window.show().and_then(|()| window.unminimize()).and_then(|()| window.set_focus())) {
            Ok(()) => {}
            Err(error) => log!("hub: {error}"),
        }
    });
}

/// Size of the flyout window in CSS pixels. The panel inside is smaller, the rest is transparent.
const FLYOUT_SIZE: (f64, f64) = (700.0, 620.0);

/// Panel that was hidden last. A click on its dock button takes the focus away and hides it,
/// so the click itself must not open it again.
static LAST_HIDDEN: Mutex<Option<(String, Instant)>> = Mutex::new(None);

pub fn hide_flyout(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window(FLYOUT) {
        if window.is_visible()? {
            *lock(&LAST_HIDDEN) = Some((window.title().unwrap_or_default(), Instant::now()));
            window.hide()?;
        }
    }
    Ok(())
}

pub fn toggle_flyout(app: &AppHandle, id: &'static str) {
    worker::queue(app, move |app| {
        if let Err(error) = show_flyout(app, id) {
            log!("flyout {id}: {error}");
        }
    });
}

fn show_flyout(app: &AppHandle, id: &'static str) -> Result<()> {
    let just_hidden = lock(&LAST_HIDDEN)
        .take()
        .is_some_and(|(last, at)| last == id && at.elapsed() < Duration::from_millis(250));
    if just_hidden {
        return Ok(());
    }
    let state = app.state::<AppState>();
    crate::services::remember_foreground(app);
    let window = match app.get_webview_window(FLYOUT) {
        Some(window) => {
            if window.is_visible()? && window.is_focused()? && window.title().unwrap_or_default() == id {
                window.hide()?;
                return Ok(());
            }
            window
        }
        // The panel hides itself when it loses the focus, unless the user pinned it.
        None => bare(app, FLYOUT, &format!("view=flyout&panel={id}"))
            .always_on_top(true)
            .focused(true)
            .build()?,
    };
    // The title is never visible. It remembers which panel is open.
    window.set_title(id)?;
    window.emit_to(FLYOUT, "flyout:show", id)?;
    let monitors = monitors(app);
    let monitor = monitor_under_pointer(&monitors).ok_or_else(|| AppError::msg("no monitor found"))?;
    set_rect(&window, flyout_rect(id, state.settings().appearance.dock.edge, monitor))?;
    window.show()?;
    window.set_focus()?;
    Ok(())
}

/// Panels open next to the dock, the palette in the upper part of the screen.
fn flyout_rect(id: &str, edge: DockEdge, monitor: &Monitor) -> Rect {
    let area = monitor.work_area();
    if id != "palette" {
        return dock_rect(edge, FLYOUT_SIZE.0, FLYOUT_SIZE.1, monitor, area);
    }
    let centred = dock_rect(DockEdge::Top, FLYOUT_SIZE.0, FLYOUT_SIZE.1, monitor, area);
    Rect::new(centred.x, area.y + (area.h - centred.h) / 4, centred.w, centred.h)
}

pub fn monitor_under_pointer(monitors: &[Monitor]) -> Option<&Monitor> {
    let (x, y) = noble_win::input::cursor_pos();
    monitors
        .iter()
        .find(|m| m.bounds().contains(&Rect::new(x, y, 1, 1)))
        .or(monitors.first())
}

pub fn open_recorder(app: &AppHandle) {
    worker::queue(app, |app| {
        let result = match app.get_webview_window(RECORDER) {
            Some(window) => window.show().and_then(|()| window.set_focus()),
            None => {
                let Some(monitor) = monitors(app).into_iter().next() else { return };
                let area = monitor.work_area();
                let px = |css: f64| (css * monitor.scale).round() as i32;
                let (w, h) = (px(440.0), px(220.0));
                bare(app, RECORDER, "view=recorder")
                    .always_on_top(true)
                    .focused(true)
                    .build()
                    .and_then(|window| {
                        window.set_size(tauri::PhysicalSize::new(w as u32, h as u32))?;
                        window.set_position(tauri::PhysicalPosition::new(
                            area.x + (area.w - w) / 2,
                            area.bottom() - h - px(96.0),
                        ))?;
                        window.show()
                    })
            }
        };
        if let Err(error) = result {
            log!("recorder: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn layers_follow_the_modules() {
        let mut settings = Settings::default();
        let all = wanted(&settings, 2, false);
        assert_eq!(all.len(), 7);
        assert!(wanted(&settings, 2, true).is_empty());
        settings.modules.insert(ModuleId::Effects, false);
        let less = wanted(&settings, 2, false);
        assert!(less.contains("overlay-0"), "the companion still needs the first overlay");
        assert!(!less.contains("overlay-1"));
        for module in [ModuleId::Companion, ModuleId::Guard] {
            settings.modules.insert(module, false);
        }
        assert!(
            wanted(&settings, 2, false).contains("overlay-0"),
            "reminders need a place for their bubble"
        );
        settings.modules.insert(ModuleId::Reminders, false);
        assert!(!wanted(&settings, 2, false).contains("overlay-0"));
    }

    #[test]
    fn dock_sits_on_its_edge() {
        let m = monitor(1.5);
        let area = m.work_area();
        let bottom = dock_rect(DockEdge::Bottom, 600.0, 80.0, &m, area);
        assert_eq!((bottom.w, bottom.h), (900, 120));
        assert_eq!(bottom.bottom(), area.bottom());
        assert_eq!(bottom.x, (1920 - 900) / 2);
        let left = dock_rect(DockEdge::Left, 80.0, 600.0, &m, area);
        assert_eq!(left.x, area.x);
        let huge = dock_rect(DockEdge::Bottom, 9000.0, 80.0, &m, area);
        assert_eq!(huge.w, area.w);
    }

    #[test]
    fn labels_carry_the_monitor() {
        assert_eq!(monitor_index("desk-3"), Some(3));
        assert_eq!(monitor_index("dock"), None);
        assert!(is_layer("overlay-0") && is_layer("dock") && !is_layer("hub") && !is_layer("message-whatsapp"));
    }
}
