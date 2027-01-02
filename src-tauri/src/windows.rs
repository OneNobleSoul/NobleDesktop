//! Creates, places and removes the windows of the app.
//!
//! Windows are built outside of the main thread: WebView2 needs the main thread to
//! keep pumping messages while a webview is created.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use noble_core::model::{DockEdge, ModuleId, Settings};
use noble_win::monitors::{Monitor, Rect};
use serde_json::json;
use tauri::webview::{Color, PageLoadEvent, WebviewWindowBuilder};
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindow};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::messages::is_remote_window;
use crate::state::{lock, AppState};
use crate::{beside, companion, crashes, discreet, dock, gone, worker};

pub const HUB: &str = "hub";
pub const ISLAND: &str = "island";
pub const FLYOUT: &str = "flyout";
pub const RECORDER: &str = "recorder";

/// All own windows share one browser process, which needs identical arguments.
/// Chromium takes the wallpaper for covered and stops drawing it, so that check is off.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion \
--disable-backgrounding-occluded-windows --autoplay-policy=no-user-gesture-required";

/// Colour of a window until its page has loaded, which would be white otherwise.
pub const NIGHT: Color = Color(12, 14, 26, 255);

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

/// True when Windows has destroyed the window but the toolkit still keeps it.
pub fn is_dead(window: &WebviewWindow) -> bool {
    let hwnd = handle(window);
    hwnd != 0 && !noble_win::desktop::exists(hwnd)
}

/// Shows or hides a window. For a borderless one the toolkit would write its own window styles each time,
/// and the layers would lose their place on the desktop and let no more clicks through. For one with a
/// frame it has to know whether the window is visible.
///
/// A window that others could see during discreet mode is hidden instead, and the error says why.
pub fn set_visible(window: &WebviewWindow, on: bool) -> Result<()> {
    if on {
        allow(window)?;
    }
    match handle(window) {
        hwnd if hwnd != 0 && !has_frame(window.label()) => noble_win::desktop::set_visible(hwnd, on)?,
        _ if on => window.show()?,
        _ => window.hide()?,
    }
    Ok(())
}

/// Everything that shows a window asks here first.
fn allow(window: &WebviewWindow) -> Result<()> {
    discreet::guard(window).inspect_err(|_| {
        let _ = set_visible(window, false);
    })
}

fn has_frame(label: &str) -> bool {
    label == HUB || is_shot(label) || is_remote_window(label)
}

/// True for the docks, one per monitor at most.
pub fn is_dock(label: &str) -> bool {
    label.starts_with("dock-")
}

/// True for the windows to edit a screenshot.
pub fn is_shot(label: &str) -> bool {
    label.starts_with("shot-")
}

/// Shows a window with a frame and gives it the focus.
pub fn bring_to_front(window: &WebviewWindow) -> Result<()> {
    set_visible(window, true)?;
    window.unminimize()?;
    Ok(window.set_focus()?)
}

/// Gives the keyboard focus to a borderless window. The toolkit takes them for hidden.
pub fn focus(window: &WebviewWindow) -> Result<()> {
    match handle(window) {
        0 => window.set_focus()?,
        hwnd => noble_win::desktop::focus(hwnd)?,
    }
    Ok(())
}

/// The toolkit says no as soon as the web view inside has the focus.
pub fn is_focused(window: &WebviewWindow) -> bool {
    match handle(window) {
        0 => window.is_focused().unwrap_or(false),
        hwnd => noble_win::appwindows::is_foreground(hwnd),
    }
}

/// Lets the user type into a widget without raising it above the open windows.
pub fn focus_desk(app: &AppHandle, label: &str) {
    let label = label.to_owned();
    worker::queue(app, move |app| {
        let monitors = monitors(app);
        let Some(window) = app.get_webview_window(&label) else { return };
        let Some(monitor) = monitor_index(&label).and_then(|i| monitors.get(i)) else {
            return;
        };
        let lower = || place(&window, monitor);
        let result = focus(&window).and_then(|()| lower()).and_then(|()| {
            // Windows may raise the window a moment after it got the focus.
            std::thread::sleep(Duration::from_millis(60));
            lower()
        });
        if let Err(error) = result {
            log!("focus {label}: {error}");
        }
    });
}

/// Brings the companion that lives behind the programs in front of them, or sends it back.
pub fn raise_den(app: &AppHandle, label: &str, on: bool) {
    let Some(index) = monitor_index(label).filter(|_| label.starts_with("den-")) else {
        return;
    };
    worker::queue(app, move |app| {
        let monitors = monitors(app);
        let Some(monitor) = monitors.get(index) else { return };
        let is_lifted = beside::is_lifted(app, index);
        // The view beside a game and the widgets go below it again.
        for label in [format!("den-{index}"), beside::label(index), format!("desk-{index}")] {
            let Some(window) = app.get_webview_window(&label) else { continue };
            let result = if on {
                noble_win::desktop::bring_forward(handle(&window)).map_err(Into::into)
            } else if is_lifted && companion::is_stage(&label) {
                noble_win::desktop::lift(handle(&window)).map_err(Into::into)
            } else {
                place(&window, monitor)
            };
            if let Err(error) = result {
                log!("raise {label}: {error}");
            }
            if on {
                break;
            }
        }
    });
}

/// Lets the user type into the island.
pub fn focus_island(app: &AppHandle) {
    worker::queue(app, |app| {
        let Some(window) = app.get_webview_window(ISLAND) else { return };
        if let Err(error) = focus(&window) {
            log!("focus island: {error}");
        }
    });
}

/// The app the user worked in before gets the keyboard back once the island has closed.
pub fn return_focus(app: &AppHandle) {
    worker::queue(app, |app| {
        let has_focus = app.get_webview_window(ISLAND).is_some_and(|window| is_focused(&window));
        let before = lock(&app.state::<AppState>().runtime).paste_target;
        if has_focus && before != 0 {
            // That window may be closed by now, and then there is nothing to return to.
            let _ = noble_win::appwindows::activate(before);
        }
    });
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
        // Effects are everywhere, the companion is on one monitor or visits them all.
        if enabled(settings, ModuleId::Effects) || companion::needs_overlay(settings, index, monitors) {
            labels.insert(format!("overlay-{index}"));
        }
        if companion::needs_den(settings, index, monitors) {
            labels.insert(format!("den-{index}"));
        }
        if dock::is_on(settings, index, monitors) {
            labels.insert(format!("dock-{index}"));
        }
    }
    if enabled(settings, ModuleId::Island) && monitors > 0 {
        labels.insert(ISLAND.into());
    }
    labels
}

fn is_layer(label: &str) -> bool {
    label == ISLAND
        || ["wallpaper-", "desk-", "den-", "overlay-", "beside-", "dock-"]
            .iter()
            .any(|prefix| label.starts_with(prefix))
}

/// Order in which the layers get their place. Each window of the desktop goes below what is there, so the
/// animal walks in front of the view beside a game, and that one covers the widgets. They are placed
/// relative to the wallpaper, so that one has to exist first.
fn level(label: &str) -> u8 {
    match label.split('-').next() {
        Some("wallpaper") => 0,
        Some("den") => 1,
        Some("beside") => 2,
        _ => 3,
    }
}

pub fn monitor_index(label: &str) -> Option<usize> {
    label.rsplit_once('-').and_then(|(_, n)| n.parse().ok())
}

/// The monitor of a window that lies above all programs. `None` for the other windows.
pub fn monitor_on_top(label: &str) -> Option<usize> {
    if label == ISLAND {
        Some(0)
    } else {
        monitor_index(label).filter(|_| label.starts_with("overlay-") || is_dock(label))
    }
}

/// True when this window has to stay hidden, because the user is in a game or video on its monitor.
fn gives_way(window: &WebviewWindow) -> bool {
    let state = window.state::<AppState>();
    let runtime = lock(&state.runtime);
    monitor_on_top(window.label()).is_some_and(|index| runtime.immersed.get(index) == Some(&true))
}

/// Brings the open windows in line with settings and monitors.
pub fn reconcile(app: &AppHandle) {
    worker::queue(app, |app| {
        let state = app.state::<AppState>();
        let settings = state.settings();
        let hidden = lock(&state.runtime).hidden;
        let monitors = monitors(app);
        let mut wanted = wanted(&settings, monitors.len(), hidden);
        // The companion keeps its windows until it has walked off the screen.
        let visits = companion::monitor(app);
        if !hidden && enabled(&settings, ModuleId::Companion) && visits < monitors.len() {
            wanted.insert(format!("overlay-{visits}"));
            wanted.insert(companion::stage(&settings, visits));
        }
        if let Some(at) = beside::at(app).filter(|at| !hidden && *at < monitors.len()) {
            wanted.insert(beside::label(at));
        }
        for (label, window) in app.webview_windows() {
            if !is_layer(&label) {
                continue;
            }
            if is_dead(&window) {
                // Makes room for the new one below.
                match gone::forget(app, &label) {
                    Ok(()) => log!("window {label} was taken along by Windows"),
                    Err(error) => log!("window {label}: {error}"),
                }
                lock(&state.hits).remove(&label);
            } else if !wanted.contains(&label) {
                if is_dock(&label) {
                    dock::give_back_strip(&state.journal, handle(&window));
                }
                uncover(&label, &window);
                let _ = window.destroy();
                lock(&state.hits).remove(&label);
            }
        }
        let mut wanted: Vec<_> = wanted.into_iter().collect();
        wanted.sort_by_key(|label| level(label));
        for label in wanted {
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

/// Hides a wallpaper window before it is closed, otherwise its last frame would stay on the desktop.
pub fn uncover(label: &str, window: &WebviewWindow) {
    if label.starts_with("wallpaper-") {
        let _ = noble_win::desktop::detach_wallpaper(handle(window));
    }
}

/// Monitors as our own windows use them: each work area ends at the dock of its monitor, also when that
/// floats above the other programs.
pub fn monitors(app: &AppHandle) -> Vec<Monitor> {
    without_docks(system_monitors(app), &app.state::<AppState>().settings())
}

fn without_docks(mut list: Vec<Monitor>, settings: &Settings) -> Vec<Monitor> {
    let count = list.len();
    for (index, monitor) in list.iter_mut().enumerate() {
        if dock::is_on(settings, index, count) {
            let free = dock::free_area(settings, monitor);
            (monitor.work_x, monitor.work_y, monitor.work_width, monitor.work_height) = (free.x, free.y, free.w, free.h);
        }
    }
    list
}

/// Monitors as other programs use them. Comes from Windows, or from the toolkit where `noble_win`
/// has no answer.
pub fn system_monitors(app: &AppHandle) -> Vec<Monitor> {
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

pub fn builder<'a>(app: &'a AppHandle, label: &str, query: &str) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(format!("index.html?{query}").into()))
        .title("NobleDesktop")
        .additional_browser_args(BROWSER_ARGS)
        .visible(false)
        .on_navigation(|target| is_own_page(target, tauri::is_dev()))
        .on_page_load(|window, page| {
            if page.event() == PageLoadEvent::Finished {
                discreet::page_loaded(&window);
            }
        })
}

/// Our windows can call every command, so they never leave our own pages. `is_dev` means that the pages
/// come from the server of Vite. With a port the name leads to whatever program listens there.
fn is_own_page(target: &Url, is_dev: bool) -> bool {
    match (target.scheme(), target.host_str()) {
        ("tauri", _) => true,
        ("http" | "https", Some("tauri.localhost")) => target.port().is_none(),
        ("http", Some("localhost")) => is_dev,
        ("about", _) => target.path() == "blank",
        _ => false,
    }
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
        // Files dropped on the shelf arrive through the native handler of desk and dock.
        "desk" => bare(app, label, &query).build()?,
        "wallpaper" => bare(app, label, &query)
            .transparent(false)
            .background_color(NIGHT)
            .focusable(false)
            .build()?,
        "den" => bare(app, label, &query).focusable(false).build()?,
        "beside" => bare(app, label, &query)
            .transparent(false)
            .background_color(NIGHT)
            .focusable(false)
            .build()?,
        "overlay" => bare(app, label, &query).focusable(false).always_on_top(true).build()?,
        "dock" => {
            dock::forget(monitor.index as usize);
            let window = bare(app, label, &query).always_on_top(true).build()?;
            // On its monitor from the start, so the page gets the right scale and never flashes on another one.
            let edge = app.state::<AppState>().settings().appearance.dock.edge;
            let (width, height) = dock::FIRST_SIZE;
            set_rect(&window, dock_rect(edge, width, height, monitor, monitor.work_area()))?;
            window
        }
        _ => bare(app, label, &query).always_on_top(true).build()?,
    };
    crashes::watch(&window);
    if ["desk", "beside"].contains(&view) {
        mute(&window);
    }
    place(&window, monitor)?;
    // Windows shows a window of the desktop with its place. To show it once more would raise it above the programs.
    let is_shown = cfg!(windows) && ["desk", "den", "beside"].contains(&view);
    if is_shown || gives_way(&window) {
        return Ok(());
    }
    set_visible(&window, true)
}

/// The widgets on the desk make no sound of their own, and those from other people must not start any.
/// One that needs sound would have to play it in another window.
#[cfg(windows)]
fn mute(window: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::Interface;

    let label = window.label().to_owned();
    let result = window.with_webview(move |webview| {
        // SAFETY: called on the thread of the window with interfaces it owns.
        let muted = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|webview| webview.cast::<ICoreWebView2_8>()?.SetIsMuted(true))
        };
        if let Err(error) = muted {
            log!("sound of {label}: {error}");
        }
    });
    if let Err(error) = result {
        log!("sound of the desk: {error}");
    }
}

#[cfg(not(windows))]
fn mute(_window: &WebviewWindow) {}

/// Moves a layer window to its monitor and into its layer.
fn place(window: &WebviewWindow, monitor: &Monitor) -> Result<()> {
    // Windows also shows most layers when they get their place.
    allow(window)?;
    let label = window.label();
    let hwnd = handle(window);
    let island = || {
        let app = window.app_handle();
        island_rect(&app.state::<AppState>().settings(), monitor, system_monitors(app).len())
    };
    if hwnd == 0 && cfg!(windows) {
        return Err(AppError::msg("the window does not answer"));
    }
    if hwnd == 0 {
        // Good enough for development.
        let area = if label.starts_with("desk-") || label.starts_with("beside-") {
            monitor.work_area()
        } else if label == ISLAND {
            island()
        } else {
            monitor.bounds()
        };
        if is_layer(label) && !is_dock(label) {
            window.set_position(tauri::PhysicalPosition::new(area.x, area.y))?;
            window.set_size(tauri::PhysicalSize::new(area.w.max(1) as u32, area.h.max(1) as u32))?;
        }
        return Ok(());
    }
    let show = !gives_way(window);
    let is_den = label.starts_with("den-");
    // The view that lies in front of the programs stays there, with the animal in front of it.
    let is_lifted = (is_den || beside::is_view(label)) && beside::is_lifted(window.app_handle(), monitor.index as usize);
    // On the way to a monitor with another scale the toolkit resizes the window once more,
    // so the second round sets the final size.
    for _ in 0..2 {
        if label.starts_with("wallpaper-") {
            noble_win::desktop::attach_wallpaper(hwnd, &monitor.bounds())?;
        } else if is_den || label.starts_with("desk-") || label.starts_with("beside-") {
            let area = if is_den { monitor.bounds() } else { monitor.work_area() };
            if is_lifted && noble_win::desktop::is_desk_window(hwnd) {
                noble_win::desktop::move_desk_window(hwnd, &area)?;
            } else {
                noble_win::desktop::make_desk_window(hwnd, &area)?;
                if is_lifted {
                    noble_win::desktop::lift(hwnd)?;
                }
            }
        } else if label.starts_with("overlay-") {
            noble_win::desktop::make_overlay_window(hwnd, &monitor.bounds(), show)?;
        } else if label == ISLAND {
            noble_win::desktop::make_overlay_window(hwnd, &island(), show)?;
        } else {
            noble_win::desktop::make_panel(hwnd)?;
        }
    }
    // Whoever opens a panel also shows it, but a dock that had to hide comes back by itself.
    if show && is_dock(label) && !noble_win::desktop::is_visible(hwnd) {
        noble_win::desktop::set_visible(hwnd, true)?;
    }
    forget_click_through(window);
    Ok(())
}

/// The next step of the pointer service decides again whether clicks go through.
fn forget_click_through(window: &WebviewWindow) {
    if let Some(hit) = lock(&window.state::<AppState>().hits).get_mut(window.label()) {
        hit.through = None;
    }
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

/// Size of the island window in CSS pixels: the open panel with room for its shadow and messages.
const ISLAND_SIZE: (f64, f64) = (600.0, 440.0);

/// Space above the island in CSS pixels. The strip of a dock that stays visible is no part of the
/// work area here. For one that hides itself the island leaves the room. `monitors` is how many there are.
pub fn island_offset(settings: &Settings, monitors: usize) -> f64 {
    /// Padding of the dock and its gap to the edge.
    const DOCK_FRAME: f64 = 32.0;
    let look = &settings.appearance.dock;
    if dock::is_on(settings, 0, monitors) && settings.dock.autohide && look.edge == DockEdge::Top {
        f64::from(look.icon_size) + DOCK_FRAME
    } else {
        0.0
    }
}

fn island_rect(settings: &Settings, monitor: &Monitor, monitors: usize) -> Rect {
    let mut area = monitor.work_area();
    let offset = (island_offset(settings, monitors) * monitor.scale).round() as i32;
    area.y += offset;
    area.h -= offset;
    dock_rect(DockEdge::Top, ISLAND_SIZE.0, ISLAND_SIZE.1, monitor, area)
}

/// Moves first: on a monitor with another scale the toolkit adapts the size by itself.
pub fn set_rect(window: &WebviewWindow, rect: Rect) -> Result<()> {
    let position = tauri::PhysicalPosition::new(rect.x, rect.y);
    window.set_position(position)?;
    window.set_size(tauri::PhysicalSize::new(rect.w.max(1) as u32, rect.h.max(1) as u32))?;
    window.set_position(position)?;
    Ok(())
}

/// Size and place of a new window in CSS pixels, in the middle of what the dock leaves free. The
/// toolkit would take the whole work area, which reaches below a floating dock.
pub fn opening(app: &AppHandle, width: f64, height: f64) -> ((f64, f64), (f64, f64)) {
    match monitors(app).first() {
        Some(monitor) => centred(monitor, width, height),
        None => ((width, height), (0.0, 0.0)),
    }
}

fn centred(monitor: &Monitor, width: f64, height: f64) -> ((f64, f64), (f64, f64)) {
    let area = monitor.work_area();
    let css = |px: i32| f64::from(px) / monitor.scale;
    let (width, height) = (width.min(css(area.w)), height.min(css(area.h)));
    let place = (
        css(area.x) + (css(area.w) - width) / 2.0,
        css(area.y) + (css(area.h) - height) / 2.0,
    );
    ((width, height), place)
}

/// Shows the main window, creating it when needed.
///
/// Page and tab become part of an address. Only known names get this far, see `commands::shell::open_hub`.
pub fn open_hub(app: &AppHandle, page: Option<String>, tab: Option<String>) {
    worker::queue(app, move |app| {
        let result = match app.get_webview_window(HUB) {
            Some(window) => page
                .map_or(Ok(()), |page| window.emit("hub:page", json!({ "page": page, "tab": tab })))
                .map(|()| window),
            None => {
                let mut query = "view=hub".to_owned();
                for (name, value) in [("page", page), ("tab", tab)] {
                    query.extend(value.map(|value| format!("&{name}={value}")));
                }
                let ((width, height), (x, y)) = opening(app, 1180.0, 760.0);
                builder(app, HUB, &query)
                    // For the button that pastes a link.
                    .enable_clipboard_access()
                    .inner_size(width, height)
                    .min_inner_size(960.0, 640.0)
                    .position(x, y)
                    .decorations(false)
                    .shadow(true)
                    .background_color(NIGHT)
                    .build()
                    .inspect(crashes::watch)
            }
        };
        if let Err(error) = result.map_err(AppError::from).and_then(|window| bring_to_front(&window)) {
            log!("hub: {error}");
        }
    });
}

/// Size of the flyout window in CSS pixels. The panel inside is smaller, the rest is transparent.
const FLYOUT_SIZE: (f64, f64) = (700.0, 660.0);

/// Panel that was hidden last. A click on its dock button takes the focus away and hides it,
/// so the click itself must not open it again.
static LAST_HIDDEN: Mutex<Option<(Panel, Instant)>> = Mutex::new(None);

/// The monitor the flyout was opened on.
static FLYOUT_ON: AtomicUsize = AtomicUsize::new(0);

/// An open panel: its id and its monitor.
struct Panel(String, usize);

impl Panel {
    fn of(window: &WebviewWindow) -> Self {
        Self(window.title().unwrap_or_default(), FLYOUT_ON.load(Ordering::Relaxed))
    }

    /// Whether asking for it once more closes it. The same button in the dock of another monitor moves it there.
    fn is_asked_again(&self, id: &str, monitor: Option<usize>) -> bool {
        self.0 == id && monitor.is_none_or(|monitor| monitor == self.1)
    }
}

pub fn hide_flyout(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window(FLYOUT) {
        if window.is_visible()? {
            *lock(&LAST_HIDDEN) = Some((Panel::of(&window), Instant::now()));
            set_visible(&window, false)?;
        }
    }
    Ok(())
}

/// Opens or closes a panel on the monitor with the pointer.
pub fn toggle_flyout(app: &AppHandle, id: &'static str) {
    toggle_flyout_on(app, id, None);
}

/// Like [`toggle_flyout`], on the monitor of the dock that was clicked.
pub fn toggle_flyout_on(app: &AppHandle, id: &'static str, monitor: Option<usize>) {
    worker::queue(app, move |app| {
        if let Err(error) = show_flyout(app, id, monitor) {
            log!("flyout {id}: {error}");
        }
    });
}

fn show_flyout(app: &AppHandle, id: &'static str, on: Option<usize>) -> Result<()> {
    let just_hidden = lock(&LAST_HIDDEN)
        .take()
        .is_some_and(|(panel, at)| panel.is_asked_again(id, on) && at.elapsed() < Duration::from_millis(250));
    if just_hidden {
        return Ok(());
    }
    let state = app.state::<AppState>();
    crate::services::remember_foreground(app);
    let window = match app.get_webview_window(FLYOUT) {
        Some(window) => {
            if window.is_visible()? && is_focused(&window) && Panel::of(&window).is_asked_again(id, on) {
                return set_visible(&window, false);
            }
            window
        }
        // The panel hides itself when it loses the focus, unless the user pinned it.
        None => bare(app, FLYOUT, &format!("view=flyout&panel={id}"))
            .always_on_top(true)
            .focused(true)
            .build()
            .inspect(crashes::watch)?,
    };
    let monitors = monitors(app);
    let monitor = on
        .and_then(|index| monitors.get(index))
        .or_else(|| monitor_under_pointer(&monitors))
        .ok_or_else(|| AppError::msg("no monitor found"))?;
    FLYOUT_ON.store(monitor.index as usize, Ordering::Relaxed);
    // The title is never visible. It remembers which panel is open.
    window.set_title(id)?;
    window.emit_to(FLYOUT, "flyout:show", id)?;
    let rect = flyout_rect(id, state.settings().appearance.dock.edge, monitor);
    set_rect(&window, rect)?;
    place(&window, monitor)?;
    set_visible(&window, true)?;
    // The scale of another monitor may only arrive once the window is visible.
    set_rect(&window, rect)?;
    focus(&window)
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
        let Some(monitor) = monitors(app).into_iter().next() else { return };
        let result = match app.get_webview_window(RECORDER) {
            Some(window) => Ok(window),
            None => {
                let area = monitor.work_area();
                let px = |css: f64| (css * monitor.scale).round() as i32;
                let (w, h) = (px(440.0), px(220.0));
                bare(app, RECORDER, "view=recorder")
                    .always_on_top(true)
                    .focused(true)
                    // The bar does not belong into the recording.
                    .content_protected(true)
                    .build()
                    .inspect(crashes::watch)
                    .map_err(AppError::from)
                    .and_then(|window| {
                        let rect = Rect::new(area.x + (area.w - w) / 2, area.bottom() - h - px(96.0), w, h);
                        set_rect(&window, rect).map(|()| window)
                    })
            }
        };
        let shown = result.and_then(|window| {
            place(&window, &monitor)?;
            set_visible(&window, true)?;
            focus(&window)
        });
        if let Err(error) = shown {
            log!("recorder: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use noble_core::model::{DockScreens, SecondCompanion};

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
        assert_eq!(all.len(), 8);
        assert!(all.contains("dock-0") && !all.contains("dock-1"));
        assert!(!wanted(&settings, 0, false).contains(ISLAND), "no monitor, no island");
        assert!(wanted(&settings, 2, true).is_empty());
        settings.companion.behind = true;
        let behind: Vec<_> = wanted(&settings, 2, false).difference(&all).cloned().collect();
        assert_eq!(behind, ["den-0"]);
        assert!(behind[0].as_str() < "desk-0", "`reconcile` places it first");
        settings.companion.second = SecondCompanion {
            enabled: true,
            apart: true,
            monitor: 1,
            ..SecondCompanion::default()
        };
        let apart: Vec<_> = wanted(&settings, 2, false).difference(&all).cloned().collect();
        assert_eq!(apart, ["den-0", "den-1"], "the second animal lives there on its own");
        settings.companion.behind = false;
        settings.modules.insert(ModuleId::Effects, false);
        let less = wanted(&settings, 2, false);
        assert!(less.contains("overlay-0") && less.contains("overlay-1"));
        settings.companion.second.enabled = false;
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
        settings.modules.insert(ModuleId::Island, false);
        assert!(!wanted(&settings, 2, false).contains(ISLAND));
    }

    #[test]
    fn docks_are_where_the_settings_want_them() {
        let mut settings = Settings::default();
        let docks = |settings: &Settings, monitors| -> Vec<String> {
            let labels = wanted(settings, monitors, false).into_iter();
            labels.filter(|label| is_dock(label)).collect()
        };
        settings.dock.screens = DockScreens::All;
        assert_eq!(docks(&settings, 3), ["dock-0", "dock-1", "dock-2"]);
        assert!(wanted(&settings, 3, true).is_empty() && docks(&settings, 0).is_empty());
        settings.dock.screens = DockScreens::Chosen;
        settings.dock.monitors = vec![1];
        assert_eq!(docks(&settings, 2), ["dock-1"]);
        assert_eq!(docks(&settings, 1), ["dock-0"], "until the chosen one is back");
        settings.modules.insert(ModuleId::Dock, false);
        assert!(docks(&settings, 2).is_empty());
    }

    /// Two monitors side by side, with 100 % and 150 %.
    #[test]
    fn every_monitor_ends_at_its_own_dock() {
        let screens = || {
            let second = Monitor {
                index: 1,
                x: 1920,
                work_x: 1920,
                work_height: 1080,
                primary: false,
                ..monitor(1.5)
            };
            vec![monitor(1.0), second]
        };
        let mut settings = Settings::default();
        let areas = |settings: &Settings| -> Vec<Rect> {
            let free = without_docks(screens(), settings);
            free.iter().map(Monitor::work_area).collect()
        };
        let whole: Vec<_> = screens().iter().map(Monitor::work_area).collect();
        assert_eq!(
            areas(&settings),
            [Rect::new(0, 0, 1920, 956), whole[1]],
            "only the main one has a dock"
        );
        settings.dock.screens = DockScreens::All;
        assert_eq!(areas(&settings)[1], Rect::new(1920, 0, 1920, 966));
        settings.dock.screens = DockScreens::Chosen;
        settings.dock.monitors = vec![1];
        settings.appearance.dock.edge = DockEdge::Top;
        assert_eq!(areas(&settings), [whole[0], Rect::new(1920, 114, 1920, 966)]);
        settings.appearance.dock.edge = DockEdge::Left;
        assert_eq!(areas(&settings), [whole[0], Rect::new(2034, 0, 1806, 1080)]);
        settings.dock.reserve = true;
        assert_eq!(areas(&settings), whole, "Windows takes the strip off");
    }

    #[test]
    fn a_panel_closes_only_where_it_is() {
        let mixer = Panel("mixer".into(), 0);
        assert!(mixer.is_asked_again("mixer", Some(0)));
        assert!(!mixer.is_asked_again("mixer", Some(1)), "moves to the other monitor");
        assert!(!mixer.is_asked_again("shelf", Some(0)) && !mixer.is_asked_again("shelf", None));
        assert!(mixer.is_asked_again("mixer", None), "a hotkey closes it from anywhere");
    }

    #[test]
    fn the_island_hangs_below_a_dock_at_the_top() {
        let m = monitor(1.5);
        let mut settings = Settings::default();
        settings.appearance.dock.icon_size = 48;
        let free = island_rect(&settings, &m, 1);
        assert_eq!((free.x, free.y, free.w, free.h), (510, 0, 900, 660));

        settings.appearance.dock.edge = DockEdge::Top;
        settings.dock.autohide = true;
        assert_eq!(island_rect(&settings, &m, 1).y, 120);
        settings.dock.autohide = false;
        assert_eq!(island_rect(&settings, &m, 1).y, 0, "a visible dock is no part of the work area");
        settings.dock.autohide = true;
        settings.dock.screens = DockScreens::Chosen;
        settings.dock.monitors = vec![1];
        assert_eq!(island_rect(&settings, &m, 2).y, 0, "the dock is on the other monitor");
        assert_eq!(island_rect(&settings, &m, 1).y, 120, "which is not connected");
        settings.modules.insert(ModuleId::Dock, false);
        assert_eq!(island_rect(&settings, &m, 1).y, 0);

        let tiny = Monitor { work_height: 300, ..m };
        assert_eq!(island_rect(&settings, &tiny, 1).h, 300, "never larger than the screen");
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
    fn own_windows_stay_on_own_pages() {
        let is_own = |address: &str, is_dev| is_own_page(&address.parse().unwrap(), is_dev);
        for own in [
            "http://tauri.localhost/index.html?view=hub",
            "https://tauri.localhost/",
            "tauri://localhost/index.html",
            "about:blank",
        ] {
            assert!(is_own(own, false), "{own}");
        }
        for foreign in [
            "https://example.org/",
            "http://tauri.localhost.example.org/",
            "http://tauri.localhost@example.org/",
            "http://tauri.localhost:8080/",
            "http://widget.w0.localhost/x/index.html",
            "http://media.localhost/1",
            "http://ipc.localhost/",
            "about:srcdoc",
            "data:text/html,x",
            "blob:http://tauri.localhost/1",
            "javascript:alert(1)",
            "file:///C:/x.html",
        ] {
            assert!(!is_own(foreign, false) && !is_own(foreign, true), "{foreign}");
        }
        let vite = "http://localhost:1420/index.html?view=hub";
        assert!(is_own(vite, true) && !is_own(vite, false));
    }

    #[test]
    fn new_windows_open_beside_a_floating_dock() {
        // 1920 x 1080 at 125 %, as on many laptops.
        let mut m = monitor(1.25);
        m.work_height = 1030;
        assert_eq!(centred(&m, 1180.0, 760.0), ((1180.0, 760.0), (178.0, 32.0)));
        m.work_height -= 95;
        let ((width, height), (x, y)) = centred(&m, 1180.0, 760.0);
        assert_eq!((width, height), (1180.0, 748.0), "as high as the free area");
        assert_eq!((x, y), (178.0, 0.0));
        (m.work_x, m.work_width) = (200, 1720);
        assert_eq!(centred(&m, 1000.0, 600.0).1 .0, 348.0);
    }

    #[test]
    fn the_view_lies_between_animal_and_widgets() {
        let mut layers = ["desk-1", "overlay-1", "beside-1", "dock-1", "den-1", "wallpaper-1"];
        layers.sort_by_key(|label| level(label));
        assert_eq!(layers, ["wallpaper-1", "den-1", "beside-1", "desk-1", "overlay-1", "dock-1"]);
        assert!(layers.into_iter().all(is_layer));
        assert_eq!(monitor_on_top("beside-1"), None, "programs may cover it");
    }

    /// Nobody may close an editor only because monitors or settings changed.
    #[test]
    fn an_editor_is_a_usual_window() {
        assert!(is_shot("shot-3") && has_frame("shot-3"));
        assert!(!is_layer("shot-3") && monitor_on_top("shot-3").is_none());
    }

    #[test]
    fn labels_carry_the_monitor() {
        assert_eq!(monitor_index("desk-3"), Some(3));
        assert_eq!(monitor_index("island"), None);
        assert!(is_dock("dock-1") && !is_dock("dock") && !is_dock("desk-1"));
        assert_eq!(monitor_on_top("dock-1"), Some(1));
        assert_eq!((monitor_on_top("overlay-2"), monitor_on_top("island")), (Some(2), Some(0)));
        assert_eq!((monitor_on_top("desk-1"), monitor_on_top("flyout")), (None, None));
        assert!(
            is_layer("overlay-0")
                && is_layer("den-0")
                && is_layer("dock-0")
                && !is_layer("dock")
                && is_layer("island")
                && !is_layer("hub")
                && !is_layer("message-whatsapp")
        );
        assert!(has_frame("hub") && has_frame("web") && has_frame("message-whatsapp"));
        assert!(!has_frame("flyout") && !has_frame("recorder") && !has_frame("desk-0"));
    }
}
