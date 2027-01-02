//! Which monitors have a dock, and its size, its place and the strip it needs at the screen edge.

use std::collections::BTreeMap;
use std::sync::Mutex;

use noble_core::journal::Journal;
use noble_core::model::{DockEdge, DockScreens, ModuleId, Settings};
use noble_win::monitors::{Monitor, Rect};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::error::Result;
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, AppState};
use crate::windows::{dock_rect, enabled, handle, is_dock, monitor_index, set_rect, system_monitors};
use crate::{watchdog, worker};

/// Size of a dock in CSS pixels until its page has measured itself.
pub const FIRST_SIZE: (f64, f64) = (400.0, 80.0);

/// Sizes of the dock windows in CSS pixels by monitor, as reported by the docks themselves.
static SIZES: Mutex<BTreeMap<usize, (f64, f64)>> = Mutex::new(BTreeMap::new());

/// Whether this monitor has a dock. The same rule as `hasDock` in ui/src/lib/tools/screens.ts. `monitors`
/// is how many are connected.
pub fn is_on(settings: &Settings, index: usize, monitors: usize) -> bool {
    if !enabled(settings, ModuleId::Dock) || index >= monitors {
        return false;
    }
    let chosen = || settings.dock.monitors.iter().map(|&monitor| monitor as usize);
    match settings.dock.screens {
        DockScreens::All => true,
        // The main one helps out while none of the chosen ones is connected.
        DockScreens::Chosen if chosen().any(|monitor| monitor < monitors) => chosen().any(|monitor| monitor == index),
        DockScreens::Main | DockScreens::Chosen => index == 0,
    }
}

/// The dock in this window has measured itself. Other windows have no say.
pub fn resize(app: &AppHandle, label: &str, width: f64, height: f64) {
    let Some(index) = monitor_index(label).filter(|_| is_dock(label)) else {
        return;
    };
    let size = (width.clamp(1.0, 8000.0), height.clamp(1.0, 8000.0));
    if lock(&SIZES).insert(index, size) != Some(size) {
        place(app, Some(index));
    }
}

/// A new page has to report its size once, also when it is the same as before.
pub fn forget(index: usize) {
    lock(&SIZES).remove(&index);
}

/// Thickness of the strip in physical pixels: icons, padding of the dock and the gap to the edge.
fn strip(settings: &Settings, scale: f64) -> i32 {
    ((f64::from(settings.appearance.dock.icon_size) + 20.0 + 12.0) * scale).round() as i32
}

/// Other programs keep off the strip. A dock that hides itself needs none.
fn reserves(settings: &Settings) -> bool {
    enabled(settings, ModuleId::Dock) && settings.dock.reserve && !settings.dock.autohide
}

/// The part of a monitor with a dock that is left for our own windows. Windows knows nothing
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

/// Puts every dock in its place and reserves or frees its strip.
pub fn layout(app: &AppHandle) {
    place(app, None);
}

/// Places the dock of one monitor or all of them.
fn place(app: &AppHandle, only: Option<usize>) {
    worker::queue(app, move |app| {
        let settings = app.state::<AppState>().settings();
        let windows = app.webview_windows().into_iter();
        let docks: Vec<(usize, WebviewWindow)> = windows
            .filter(|(label, _)| is_dock(label))
            .filter_map(|(label, window)| Some((monitor_index(&label)?, window)))
            .filter(|(index, _)| only.is_none_or(|only| only == *index))
            .collect();
        // Before the work areas are read, which grow by this.
        if !reserves(&settings) {
            if let Err(error) = restore::undo(&app.state::<AppState>().journal, Change::DockEdge) {
                log!("dock: {error}");
            }
        }
        let monitors = system_monitors(app);
        let sizes = lock(&SIZES).clone();
        for (index, window) in docks {
            // The window of a missing monitor closes soon.
            let Some(monitor) = monitors.get(index) else { continue };
            let size = sizes.get(&index).copied().unwrap_or(FIRST_SIZE);
            if let Err(error) = place_one(&window, &settings, monitor, size) {
                log!("dock {index}: {error}");
            }
        }
    });
}

fn place_one(window: &WebviewWindow, settings: &Settings, monitor: &Monitor, (width, height): (f64, f64)) -> Result<()> {
    let edge = settings.appearance.dock.edge;
    let mut area = monitor.work_area();
    if reserves(settings) {
        let thickness = strip(settings, monitor.scale);
        let reserved = remember(&window.state::<AppState>().journal, handle(window))
            .and_then(|()| Ok(noble_win::taskbar::appbar_register(handle(window), edge, thickness, monitor)?));
        watchdog::start();
        match reserved {
            Ok(strip) => area = with_strip(area, edge, strip),
            // Without a strip of its own it floats.
            Err(error) => log!("dock: {error}"),
        }
    }
    set_rect(window, dock_rect(edge, width, height, monitor, area))
}

/// Explorer keeps the strip of a window that is gone after a crash, and the watching process needs its handle to
/// give it back. Call it before the strip is reserved.
fn remember(journal: &Mutex<Journal>, window: isize) -> Result<()> {
    let mut known = noted(journal);
    if !known.contains(&window) {
        known.push(window);
        restore::remember_latest(journal, Change::DockEdge, json!(known))?;
    }
    Ok(())
}

/// For a dock that closes while others may stay.
pub fn give_back_strip(journal: &Mutex<Journal>, window: isize) {
    noble_win::taskbar::appbar_unregister(window);
    let known = noted(journal);
    let rest: Vec<isize> = known.iter().copied().filter(|hwnd| *hwnd != window).collect();
    let result = if rest.len() == known.len() {
        Ok(())
    } else if rest.is_empty() {
        lock(journal).forget(Change::DockEdge.id()).map_err(Into::into)
    } else {
        restore::remember_latest(journal, Change::DockEdge, json!(rest))
    };
    if let Err(error) = result {
        log!("dock: {error}");
    }
}

fn noted(journal: &Mutex<Journal>) -> Vec<isize> {
    lock(journal).original(Change::DockEdge.id()).map(handles).unwrap_or_default()
}

fn handles(noted: &Value) -> Vec<isize> {
    Vec::deserialize(noted).unwrap_or_default()
}

/// Gives back the strips of the windows in the journal, which may be gone.
pub fn release(noted: &Value) {
    let (alive, dead): (Vec<_>, Vec<_>) = handles(noted).into_iter().partition(|hwnd| noble_win::desktop::exists(*hwnd));
    alive.into_iter().for_each(noble_win::taskbar::appbar_unregister);
    if !dead.is_empty() {
        noble_win::taskbar::appbar_clear(&dead);
    }
}

/// The dock lies on the edge it reserved, so its own strip counts as free space.
fn with_strip(mut area: Rect, edge: DockEdge, strip: Rect) -> Rect {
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
    area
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

    // The same table as in ui/src/lib/tools/screens.test.ts.
    #[test]
    fn docks_are_on_the_chosen_monitors() {
        let mut settings = Settings::default();
        let mut docks = |screens, chosen: &[u32]| {
            settings.dock.screens = screens;
            settings.dock.monitors = chosen.to_vec();
            // One more than there are, which never has a dock.
            [1, 2, 3].map(|count| (0..=count).filter(|&index| is_on(&settings, index, count)).collect::<Vec<_>>())
        };
        use DockScreens::{All, Chosen, Main};
        assert_eq!(docks(Main, &[0]), [[0], [0], [0]]);
        assert_eq!(docks(Main, &[1, 2]), [[0], [0], [0]]);
        assert_eq!(docks(All, &[0]), [vec![0], vec![0, 1], vec![0, 1, 2]]);
        assert_eq!(docks(Chosen, &[1]), [[0], [1], [1]]);
        assert_eq!(docks(Chosen, &[0, 2]), [vec![0], vec![0], vec![0, 2]]);
        assert_eq!(docks(Chosen, &[7]), [[0], [0], [0]]);
        assert_eq!(docks(Chosen, &[]), [[0], [0], [0]]);
        settings.dock.screens = All;
        settings.modules.insert(ModuleId::Dock, false);
        assert!(!is_on(&settings, 0, 2) && !is_on(&settings, 1, 2));
    }

    #[test]
    fn a_dock_lies_on_the_strip_it_reserved() {
        // Left of the main monitor, with a taskbar of 48 pixels at the bottom.
        let bounds = Rect::new(-1920, 0, 1920, 1080);
        let free = |strip: Rect, edge| match edge {
            DockEdge::Top => Rect::new(-1920, strip.h, 1920, 1032 - strip.h),
            DockEdge::Bottom => Rect::new(-1920, 0, 1920, 1032 - strip.h),
            DockEdge::Left => Rect::new(-1920 + strip.w, 0, 1920 - strip.w, 1032),
            DockEdge::Right => Rect::new(-1920, 0, 1920 - strip.w, 1032),
        };
        for (edge, strip) in [
            (DockEdge::Top, Rect::new(-1920, 0, 1920, 76)),
            (DockEdge::Bottom, Rect::new(-1920, 956, 1920, 76)),
            (DockEdge::Left, Rect::new(-1920, 0, 76, 1032)),
            (DockEdge::Right, Rect::new(-76, 0, 76, 1032)),
        ] {
            let area = with_strip(free(strip, edge), edge, strip);
            assert_eq!(area, Rect::new(-1920, 0, 1920, 1032), "{edge:?}");
            assert!(bounds.contains(&area));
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
    fn the_journal_knows_every_dock_with_a_strip() {
        let dir = std::env::temp_dir().join(format!("nobledesktop-dock-edge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let journal = Mutex::new(Journal::open(&dir).unwrap());
        remember(&journal, 5).unwrap();
        remember(&journal, 5).unwrap();
        remember(&journal, 7).unwrap();
        assert_eq!(noted(&journal), [5, 7]);
        give_back_strip(&journal, 5);
        let after_a_crash = Mutex::new(Journal::open(&dir).unwrap());
        assert_eq!(noted(&after_a_crash), [7]);
        restore::undo(&after_a_crash, Change::DockEdge).unwrap();
        assert!(!restore::is_changed(&after_a_crash, Change::DockEdge));
        give_back_strip(&journal, 7);
        assert!(
            !restore::is_changed(&journal, Change::DockEdge),
            "the last one leaves nothing behind"
        );
        assert!(handles(&json!({ "damaged": true })).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_dock_that_hides_itself_reserves_nothing() {
        let mut settings = Settings::default();
        assert!(!reserves(&settings), "it floats unless the user wants something else");
        settings.dock.reserve = true;
        assert!(reserves(&settings));
        settings.dock.autohide = true;
        assert!(!reserves(&settings));
        settings.dock.autohide = false;
        settings.modules.insert(ModuleId::Dock, false);
        assert!(!reserves(&settings), "there is no dock");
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
