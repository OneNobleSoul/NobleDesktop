//! Background threads. Each one sleeps most of the time and does nothing
//! while no window needs its result.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::Thread;
use std::time::{Duration, Instant};

use noble_core::clipboard as history;
use noble_core::focus::{FocusPhase, FocusState};
use noble_core::games::wants_turbo;
use noble_core::guard::{GuardStep, GuardWindow};
use noble_core::model::{FocusMode, GuardAction, ModuleId, Settings};
use noble_win::clipboard::{ClipContent, ClipEvent};
use noble_win::media::MediaState;
use serde::Serialize;
use tauri::{AppHandle, Emitter, EventTarget, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::error::Result;
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, now_local, now_ms, now_wall, AppState, HitRect};
use crate::windows::{self, enabled, handle, monitor_index, FLYOUT, HUB, ISLAND};
use crate::{actions, beside, companion, island, messages, rewards, sync, worker};

/// Runs `step` until the app ends. `step` returns the pause before the next run. The thread can be woken
/// earlier with `unpark`.
pub fn every(app: &AppHandle, name: &str, mut step: impl FnMut(&AppHandle) -> Duration + Send + 'static) -> Option<Thread> {
    let app = app.clone();
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || loop {
        let pause = step(&app);
        std::thread::park_timeout(pause);
    });
    match spawned {
        Ok(handle) => Some(handle.thread().clone()),
        Err(error) => {
            log!("service {name}: {error}");
            None
        }
    }
}

pub fn start(app: &AppHandle) {
    let mut pointer = Pointer::default();
    every(app, "pointer", move |app| pointer.step(app));
    let mut desktop = Desktop::default();
    let watcher = every(app, "desktop", move |app| desktop.step(app));
    if let Some(watcher) = watcher.filter(|_| cfg!(windows)) {
        let on_focus = move || {
            FOCUS_MOVED.store(true, Ordering::Relaxed);
            watcher.unpark();
        };
        if let Err(error) = noble_win::shell_events::watch(on_focus) {
            log!("shell events: {error}");
        }
    }
    every(app, "clock", |app| {
        clock(app);
        Duration::from_secs(1)
    });
    let mut plan = Plan::default();
    every(app, "plan", move |app| {
        plan.step(app);
        Duration::from_secs(5)
    });
    let mut meters = Meters::default();
    every(app, "meters", move |app| meters.step(app));
    clipboard(app);
    island::start(app);
    crate::quick::start(app);
    crate::games::start(app);
    crate::files::start(app);
    crate::boards::start(app);
    crate::downloads::start(app);
    crate::calendar::start(app);
    crate::discreet::start(app);
    crate::update::start(app);
}

// Pointer ---------------------------------------------------------------------

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
struct PointerEvent {
    x: f64,
    y: f64,
    idle_ms: u64,
}

/// An overlay without the pointer hears this often for how long nobody has been there.
const AWAY: Duration = Duration::from_secs(1);

/// Follows the mouse, because click-through windows do not get mouse events.
#[derive(Default)]
struct Pointer {
    last: (i32, i32),
    still: u32,
    /// The island was told that the pointer is there.
    on_island: bool,
    /// When an overlay was last told that the pointer is somewhere else.
    away: HashMap<String, Instant>,
    /// Window handles. Asking for them takes a detour over the main thread.
    handles: HashMap<String, isize>,
}

impl Pointer {
    fn step(&mut self, app: &AppHandle) -> Duration {
        remember_foreground(app);
        let layers: Vec<_> = app
            .webview_windows()
            .into_iter()
            .filter(|(label, _)| {
                ["desk-", "den-", "overlay-", "wallpaper-", "dock-"]
                    .iter()
                    .any(|p| label.starts_with(p))
                    || [ISLAND, windows::FLYOUT, windows::RECORDER].contains(&label.as_str())
            })
            .collect();
        self.handles.retain(|label, _| layers.iter().any(|(l, _)| l == label));
        if layers.is_empty() {
            return Duration::from_millis(500);
        }
        let position = noble_win::input::cursor_pos();
        let moved = position != self.last;
        self.last = position;
        self.still = if moved { 0 } else { self.still.saturating_add(1) };
        // While nothing moves only the idle time changes; once a second is enough for that.
        let tell = moved || self.still.is_multiple_of(30);
        let state = app.state::<AppState>();
        let on_flyout = self.is_on_flyout(&state, position);
        for (label, window) in layers {
            let hwnd = *self.handles.entry(label.clone()).or_insert_with(|| handle(&window));
            let Some((area, scale)) = noble_win::desktop::client_area(hwnd) else {
                // Closed, or created again under the same name.
                self.handles.remove(&label);
                continue;
            };
            let (x, y) = inner_place(position, &area, scale);
            if !label.starts_with("wallpaper-") {
                update_click_through(&state, &label, hwnd, x, y);
            }
            if label == ISLAND {
                // With the dock at the top a panel hangs above the island. There the pointer counts as away.
                let (x, y) = if on_flyout { (-1.0, -1.0) } else { (x, y) };
                if self.reaches_island(&state, hwnd, moved, (x, y), f64::from(area.w) / scale) {
                    let _ = app.emit_to(ISLAND, "pointer", PointerEvent { x, y, idle_ms: 0 });
                }
            }
            let near = x >= -64.0 && y >= -64.0 && x <= f64::from(area.w) / scale + 64.0 && y <= f64::from(area.h) / scale + 64.0;
            let follows = companion::is_stage(&label) || label.starts_with("wallpaper-");
            let (x, y, tell) = if near {
                self.away.remove(&label);
                (x, y, tell)
            } else {
                let is_due = self.away.get(&label).is_none_or(|at| at.elapsed() >= AWAY);
                let tell = companion::is_stage(&label) && is_due;
                if tell {
                    self.away.insert(label.clone(), Instant::now());
                }
                (-1.0, -1.0, tell)
            };
            if tell && follows {
                let idle_ms = noble_win::input::idle_ms();
                let _ = app.emit_to(label.as_str(), "pointer", PointerEvent { x, y, idle_ms });
            }
        }
        // 30 Hz while the mouse moves, slower when it rests.
        Duration::from_millis(if self.still < 60 { 33 } else { 66 })
    }

    /// True while the pointer is on an open panel of the dock.
    fn is_on_flyout(&self, state: &AppState, position: (i32, i32)) -> bool {
        let Some(&hwnd) = self.handles.get(FLYOUT) else {
            return false;
        };
        let area = noble_win::desktop::client_area(hwnd).filter(|_| noble_win::desktop::is_visible(hwnd));
        area.is_some_and(|(area, scale)| {
            let (x, y) = inner_place(position, &area, scale);
            lock(&state.hits).get(FLYOUT).is_some_and(|hit| inside(&hit.regions, x, y))
        })
    }

    /// True when the island has to know where the pointer is: while it moves on the island and
    /// once when it left. Not during a drag, which must neither open nor close anything.
    fn reaches_island(&mut self, state: &AppState, hwnd: isize, moved: bool, (x, y): (f64, f64), width: f64) -> bool {
        let on_island = island::is_edge(x, y, width) || lock(&state.hits).get(ISLAND).is_some_and(|hit| inside(&hit.regions, x, y));
        if !(moved && on_island || on_island != self.on_island)
            || noble_win::desktop::is_button_down()
            || !noble_win::desktop::is_visible(hwnd)
        {
            return false;
        }
        self.on_island = on_island;
        true
    }
}

/// A place on the screen as CSS pixels of a window.
fn inner_place(position: (i32, i32), area: &noble_win::monitors::Rect, scale: f64) -> (f64, f64) {
    (f64::from(position.0 - area.x) / scale, f64::from(position.1 - area.y) / scale)
}

/// Never holds a lock while it changes a window. Windows asks the thread of that window, and the
/// thread may wait for the lock.
fn update_click_through(state: &AppState, label: &str, hwnd: isize, x: f64, y: f64) {
    let through = {
        let mut hits = lock(&state.hits);
        let hit = hits.entry(label.to_owned()).or_default();
        let through = !inside(&hit.regions, x, y);
        if hit.through.replace(through) == Some(through) {
            return;
        }
        through
    };
    if noble_win::desktop::set_click_through(hwnd, through).is_err() {
        if let Some(hit) = lock(&state.hits).get_mut(label) {
            hit.through = None;
        }
    }
}

fn inside(regions: &[HitRect], x: f64, y: f64) -> bool {
    regions.iter().any(|r| x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h)
}

// Desktop: open windows, pauses, fullscreen -------------------------------------

/// Another window got the focus since the last look at the desktop.
static FOCUS_MOVED: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Desktop {
    windows_hash: u64,
    platforms_hash: u64,
    /// Per monitor: an app fills it.
    fullscreen: Vec<bool>,
    /// A game or a fullscreen app asks for turbo.
    turbo_wanted: bool,
    /// Per monitor: the user is in that app, and nothing of ours may lie above it.
    immersed: Vec<bool>,
    /// Labels of the windows that had to make room.
    gone: HashSet<String>,
    /// The focus moved around a fullscreen app. Its window and the resolution follow a moment later.
    moved: Option<Instant>,
    /// Last look at everything that is not checked on each step.
    checked: Option<Instant>,
    /// Last time every window was told whether to pause.
    told: Option<Instant>,
    /// The taskbar that knows our reserved edge.
    taskbar: isize,
    /// Last look whether the taskbar is still hidden. `shell_events` notices that at once, unless it fails.
    taskbar_checked: Option<Instant>,
    ticks: u32,
    monitors_hash: u64,
    /// Last attempt to put a lost window back, and how many there were in a row.
    repaired: Option<Instant>,
    repairs: u32,
}

fn hash_json<T: Serialize>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    serde_json::to_string(value).unwrap_or_default().hash(&mut hasher);
    hasher.finish()
}

impl Desktop {
    fn step(&mut self, app: &AppHandle) -> Duration {
        let settings = app.state::<AppState>().settings();
        self.ticks = self.ticks.wrapping_add(1);
        let climbs = companion::climbs(&settings);
        if climbs {
            self.platforms(app);
        }
        const OFTEN: Duration = Duration::from_millis(100);
        const SELDOM: Duration = Duration::from_millis(500);
        let moved = FOCUS_MOVED.swap(false, Ordering::Relaxed);
        if moved && self.fullscreen.contains(&true) {
            self.moved = Some(Instant::now());
        }
        let hurries = self.moved.is_some_and(|at| at.elapsed() < Duration::from_secs(2));
        if moved || hurries || self.checked.is_none_or(|at| at.elapsed() + OFTEN / 2 >= SELDOM) {
            self.checked = Some(Instant::now());
            if enabled(&settings, ModuleId::Dock) {
                self.windows(app);
            }
            self.pauses(app, &settings);
            companion::check(app, &self.fullscreen);
            beside::check(app, &self.fullscreen);
            self.health(app, &settings);
            crate::discreet::check(app);
        }
        if climbs || hurries {
            OFTEN
        } else {
            SELDOM
        }
    }

    fn platforms(&mut self, app: &AppHandle) {
        let monitors = windows::monitors(app);
        let places = companion::places(app).into_iter();
        let found: Vec<_> = places
            .filter_map(|index| Some((index, noble_win::appwindows::platforms(monitors.get(index)?))))
            .collect();
        if found.is_empty() {
            return;
        }
        let hash = hash_json(&found);
        // Repeated every two seconds, because the overlay forgets them when it reloads.
        if hash != self.platforms_hash || self.ticks.is_multiple_of(20) {
            self.platforms_hash = hash;
            for (index, platforms) in found {
                let _ = app.emit_to(companion::label(index), "platforms", platforms);
            }
        }
    }

    fn windows(&mut self, app: &AppHandle) {
        let list = noble_win::appwindows::list();
        let hash = hash_json(&list);
        if hash != self.windows_hash {
            self.windows_hash = hash;
            let for_dock = |to: &EventTarget| matches!(to, EventTarget::WebviewWindow { label } if windows::is_dock(label));
            let _ = app.emit_filter("windows", list, for_dock);
        }
    }

    /// Stops animations nobody sees and leaves the screen to fullscreen apps.
    fn pauses(&mut self, app: &AppHandle, settings: &Settings) {
        let monitors = windows::system_monitors(app);
        let state = app.state::<AppState>();
        let saving = settings.performance.pause_on_battery && noble_win::power::on_battery();
        let (turbo, turbo_auto, in_game) = {
            let runtime = lock(&state.runtime);
            let in_game = runtime.game.is_some() && wants_turbo(&settings.games, runtime.profile.as_ref());
            (runtime.turbo, runtime.turbo_auto, in_game)
        };
        let look = || -> Vec<bool> { monitors.iter().map(noble_win::appwindows::is_fullscreen).collect() };
        let mut fullscreen = look();
        if fullscreen != self.fullscreen {
            // A maximized window covers the edge for a moment when the dock starts to reserve it.
            std::thread::sleep(Duration::from_millis(150));
            fullscreen = look();
        }
        // Whoever starts a game is in it until the focus says something else.
        let before = |index| self.fullscreen.get(index) != Some(&true) || self.immersed.get(index) != Some(&false);
        let immersed: Vec<bool> = std::iter::zip(&monitors, &fullscreen)
            .enumerate()
            .map(|(index, (monitor, full))| *full && noble_win::appwindows::is_immersed(monitor, before(index)))
            .collect();
        lock(&state.runtime).immersed.clone_from(&immersed);
        // Repeated, because a window that is still loading does not hear it.
        let again = self.told.is_none_or(|at| at.elapsed() > Duration::from_secs(2));
        if again {
            self.told = Some(Instant::now());
        }
        let windows = app.webview_windows();
        self.gone.retain(|label| windows.contains_key(label));
        for (label, window) in windows {
            if messages::is_remote_window(&label) || windows::is_shot(&label) {
                continue;
            }
            let above = windows::monitor_on_top(&label);
            let on_top = above.is_some();
            // Hub and panels are not bound to a monitor.
            let index = above.or_else(|| monitor_index(&label));
            let at = |list: &[bool]| index.and_then(|i| list.get(i)).copied().unwrap_or(false);
            // When a monitor goes, Windows pushes its windows onto another one, maybe above a game.
            let is_lost = index.is_some_and(|index| index >= monitors.len());
            let gone = on_top && (is_lost || at(&immersed));
            let comes_back = !gone && (self.gone.remove(&label) || on_top && at(&self.immersed));
            if gone {
                self.gone.insert(label.clone());
            }
            // Hidden on every check, because a change of the resolution shows them again.
            if gone || comes_back {
                // A window above a game would cost it the direct path to the screen.
                let _ = windows::set_visible(&window, !gone);
            }
            let is_view = beside::is_view(&label);
            // Windows does not count our own view as something that covers them.
            let under_view = ["wallpaper-", "desk-"].iter().any(|prefix| label.starts_with(prefix));
            let in_front = (is_view || label.starts_with("den-")) && index.is_some_and(|i| beside::is_lifted(app, i));
            let is_covered = |monitor: &noble_win::monitors::Monitor| {
                if in_front {
                    noble_win::appwindows::is_covered_over(windows::handle(&window), monitor)
                } else {
                    noble_win::appwindows::is_covered(monitor)
                }
            };
            let covered = !on_top
                && settings.performance.pause_when_covered
                && (index.and_then(|i| monitors.get(i)).is_some_and(is_covered)
                    || under_view && index.is_some_and(|i| beside::covers(app, i)));
            let hidden = gone || !on_top && !in_front && at(&fullscreen) && settings.performance.pause_on_fullscreen;
            // Nothing moves in the view, and a song that stands still would be wrong.
            let paused = covered || hidden || !is_view && (saving || turbo && settings.turbo.pause_visuals);
            let before = lock(&state.runtime).paused.insert(label.clone(), paused);
            if before != Some(paused) || again {
                let _ = app.emit_to(label.as_str(), "visuals:paused", paused);
            }
            if companion::is_stage(&label) {
                let rests = if settings.companion.awake { covered || hidden } else { paused };
                let before = lock(&state.runtime).resting.insert(label.clone(), rests);
                if before != Some(rests) || again {
                    let _ = app.emit_to(label.as_str(), "companion:rests", rests);
                }
            }
        }
        let wanted = in_game || settings.turbo.auto_fullscreen && fullscreen.contains(&true);
        // Only when that changes, so the user can still switch it off during a game.
        if wanted != std::mem::replace(&mut self.turbo_wanted, wanted) {
            if wanted && !turbo {
                actions::set_turbo(app, true, true);
            } else if !wanted && turbo_auto {
                actions::set_turbo(app, false, true);
            }
        }
        self.fullscreen = fullscreen;
        self.immersed = immersed;
    }

    /// Notices new monitors, a restarted Explorer and a taskbar that came back on its own.
    fn health(&mut self, app: &AppHandle, settings: &Settings) {
        // The island moves when a dock at the top edge starts to hide itself or gets larger icons.
        let monitors = windows::system_monitors(app);
        let hash = hash_json(&(&monitors, windows::monitors(app), windows::island_offset(settings, monitors.len())));
        let monitors_changed = std::mem::replace(&mut self.monitors_hash, hash) != hash;
        if monitors_changed {
            let sizes: Vec<String> = monitors.iter().map(|m| format!("{}x{}@{}", m.width, m.height, m.scale)).collect();
            log!("monitors: {}", sizes.join(" "));
        }
        // One that discreet mode keeps hidden never got its place and is not lost.
        let detached = cfg!(windows)
            && app.webview_windows().iter().any(|(label, window)| {
                let hwnd = handle(window);
                (label.starts_with("wallpaper-") && !noble_win::desktop::is_attached(hwnd))
                    || (["desk-", "den-", "beside-"].iter().any(|prefix| label.starts_with(prefix))
                        && !noble_win::desktop::is_desk_window(hwnd)
                        && crate::discreet::guard(window).is_ok())
            });
        // When Explorer ends it takes these windows along.
        let missing = cfg!(windows)
            && !lock(&app.state::<AppState>().runtime).hidden
            && ([(ModuleId::Wallpaper, "wallpaper-0"), (ModuleId::Widgets, "desk-0")]
                .into_iter()
                .any(|(module, label)| enabled(settings, module) && app.get_webview_window(label).is_none())
                || companion::is_lost(app, settings)
                || beside::is_lost(app));
        // A new taskbar means that Explorer was restarted. It has forgotten the edge of the dock.
        let taskbar = noble_win::taskbar::id();
        let before = if taskbar == 0 {
            0
        } else {
            std::mem::replace(&mut self.taskbar, taskbar)
        };
        let restarted = ![0, taskbar].contains(&before);
        if restarted {
            log!("the Explorer was restarted");
        }
        if taskbar != 0 && before != taskbar {
            // It is ready soon, so the repairs below start from the beginning.
            self.repairs = 0;
        }
        // Explorer needs a while after its start. One that never gets ready is asked less and less.
        let pause = Duration::from_secs(2 << self.repairs.min(6));
        let lost = (detached || missing) && self.repaired.is_none_or(|at| at.elapsed() > pause);
        if lost {
            self.repaired = Some(Instant::now());
            self.repairs += 1;
        } else if !detached && !missing {
            self.repairs = 0;
        }
        if monitors_changed || lost || restarted {
            windows::reconcile(app);
            crate::dock::layout(app);
        }
        if monitors_changed {
            // A page only hears of changes to its own monitor.
            let _ = app.emit("monitors", ());
        }
        if settings.dock.hide_taskbar
            && enabled(settings, ModuleId::Dock)
            && (monitors_changed || self.taskbar_checked.is_none_or(|at| at.elapsed() > Duration::from_secs(2)))
            && !crate::quick::is_peeking()
        {
            self.taskbar_checked = Some(Instant::now());
            if monitors_changed || noble_win::taskbar::is_visible() {
                worker::queue(app, |app| {
                    // Without auto-hide an empty strip stays where the hidden taskbar is. Explorer may take
                    // a while to answer that, so it is asked here.
                    if noble_win::taskbar::is_visible() || !noble_win::taskbar::autohide() {
                        sync::apply_taskbar(app);
                    }
                });
            }
        }
        // Explorer builds its desktop anew now and then, not only when it restarts.
        if sync::hides_icons(app, settings) && noble_win::desktop::icons_visible() {
            worker::queue(app, sync::apply_icons);
        }
    }
}

// Clock: focus timer and guard ------------------------------------------------

#[derive(Serialize, Clone)]
struct Say {
    text: String,
    ms: u32,
}

/// Shows a speech bubble, after the start as soon as the overlay is there.
pub fn say(app: &AppHandle, text: String) {
    let state = app.state::<AppState>();
    let mut runtime = lock(&state.runtime);
    runtime.speech.push(text);
}

fn speak(app: &AppHandle) {
    let texts = {
        let state = app.state::<AppState>();
        let can_speak = companion::can_speak(app);
        let mut runtime = lock(&state.runtime);
        if !can_speak {
            // Nobody wants to read a long list once the companion comes back.
            let old = runtime.speech.len().saturating_sub(5);
            runtime.speech.drain(..old);
            return;
        }
        std::mem::take(&mut runtime.speech)
    };
    for text in texts {
        companion::tell(app, "say", Say { text, ms: 6000 });
    }
}

pub fn focus_state(app: &AppHandle) -> FocusState {
    lock(&app.state::<AppState>().focus).state(now_ms())
}

/// Tells all windows about the timer and saves it.
pub fn focus_changed(app: &AppHandle) {
    app.state::<AppState>().save_focus();
    let _ = app.emit("focus", focus_state(app));
}

pub fn start_focus(app: &AppHandle, mode: FocusMode, label: &str) -> FocusState {
    let state = app.state::<AppState>();
    let settings = state.settings();
    lock(&state.focus).start(mode, label, &settings.focus, now_ms());
    focus_changed(app);
    focus_state(app)
}

/// Remembers the app the user works in, so the clipboard history can paste there. Clicks on the dock or a
/// panel do not count, and out of our own windows nothing may go to the app from before.
pub fn remember_foreground(app: &AppHandle) {
    if let Some(window) = noble_win::appwindows::working_window() {
        lock(&app.state::<AppState>().runtime).paste_target = window;
    }
}

fn clock(app: &AppHandle) {
    speak(app);
    let state = app.state::<AppState>();
    let settings = state.settings();
    let today = now_local().date().to_julian_day();
    let (change, minutes) = {
        let now = now_ms();
        let mut focus = lock(&state.focus);
        focus.set_day(today);
        // The next phase may have another length.
        let minutes = focus.state(now).total_ms / 60_000;
        (focus.tick(now), minutes)
    };
    if let Some(change) = change {
        focus_changed(app);
        if !change.missed {
            if change.from == FocusPhase::Work {
                rewards::focus_done(app, u32::try_from(minutes).unwrap_or(0));
            }
            let (title, body) = phase_text(change.to, crate::tray::is_german(&settings));
            notify(app, title, body, settings.focus.sound);
        }
    }
    if enabled(&settings, ModuleId::Guard) {
        guard(app, &settings);
    }
}

fn phase_text(phase: FocusPhase, german: bool) -> (&'static str, &'static str) {
    match (phase, german) {
        (FocusPhase::Work, true) => ("Weiter geht's", "Die Pause ist vorbei."),
        (FocusPhase::Work, false) => ("Back to it", "The break is over."),
        (FocusPhase::Break, true) => ("Pause", "Geschafft. Steh kurz auf."),
        (FocusPhase::Break, false) => ("Break", "Done. Get up for a moment."),
        (FocusPhase::LongBreak, true) => ("Lange Pause", "Alle Runden geschafft. Nimm dir Zeit."),
        (FocusPhase::LongBreak, false) => ("Long break", "All rounds done. Take your time."),
        (FocusPhase::Idle, true) => ("Fokus beendet", "Gut gemacht."),
        (FocusPhase::Idle, false) => ("Focus finished", "Well done."),
    }
}

fn guard(app: &AppHandle, settings: &Settings) {
    let state = app.state::<AppState>();
    let now = now_ms();
    let working = {
        let focus = lock(&state.focus).state(now);
        focus.running && focus.phase == FocusPhase::Work
    };
    let active = working || !settings.guard.only_during_focus;
    let window = active.then(noble_win::appwindows::foreground).flatten().map(|w| GuardWindow {
        hwnd: w.hwnd,
        title: w.title,
        process: w.process,
    });
    let step = lock(&state.guard).observe(window, &settings.guard, now);
    match step {
        GuardStep::None => {}
        GuardStep::Warn(warning) => {
            companion::tell(app, "guard:warn", warning);
        }
        GuardStep::Clear => {
            companion::tell_all(app, "guard:clear", ());
        }
        GuardStep::Act { hwnd, action, title } => {
            let result = match action {
                GuardAction::Nudge => Ok(()),
                GuardAction::CloseTab => noble_win::appwindows::send_ctrl_w(hwnd, &title).map(|_| ()),
                GuardAction::Minimize => noble_win::appwindows::minimize(hwnd),
            };
            if let Err(error) = result {
                log!("guard: {error}");
            }
            companion::tell_all(app, "guard:clear", ());
        }
    }
}

/// Like [`notify`] for a text that belongs to the user alone. Windows shows it on the screen for everybody,
/// so during discreet mode it only gets the neutral text, in German or English.
pub fn notify_private(app: &AppHandle, title: &str, body: &str, neutral: (&str, &str), sound: bool) {
    let german = crate::tray::is_german(&app.state::<AppState>().settings());
    let (title, body) = told(crate::discreet::wanted(), german, (title, body), neutral);
    notify(app, title, body, sound);
}

fn told<'a>(discreet: bool, german: bool, real: (&'a str, &'a str), neutral: (&'a str, &'a str)) -> (&'a str, &'a str) {
    match (discreet, german) {
        (false, _) => real,
        (true, true) => ("NobleDesktop", neutral.0),
        (true, false) => ("NobleDesktop", neutral.1),
    }
}

pub fn notify(app: &AppHandle, title: &str, body: &str, sound: bool) {
    let mut builder = app.notification().builder().title(title).body(body);
    if sound {
        builder = builder.sound("Default");
    }
    if let Err(error) = builder.show() {
        log!("notification: {error}");
    }
}

// Plan: reminders, looks by time, night light ------------------------------------

#[derive(Default)]
struct Plan {
    /// Run of the last rule that was applied, see `schedule::run_key`.
    run: Option<String>,
    ticks: u32,
}

impl Plan {
    fn step(&mut self, app: &AppHandle) {
        let settings = app.state::<AppState>().settings();
        if enabled(&settings, ModuleId::Reminders) {
            if let Err(error) = reminders(app) {
                log!("reminders: {error}");
            }
        }
        self.auto_look(app, &settings);
        if self.ticks.is_multiple_of(6) {
            worker::queue(app, apply_night_light);
        }
        if self.ticks.is_multiple_of(120) {
            prune_clips(app, &settings);
        }
        self.ticks = self.ticks.wrapping_add(1);
    }

    /// Applies a look when its rule starts. Later changes by hand stay until the next rule.
    fn auto_look(&mut self, app: &AppHandle, settings: &Settings) {
        if crate::games::profile::holds_look(app) {
            // A rule that starts now counts as soon as the game is over.
            return;
        }
        let now = now_wall();
        let minutes = u16::from(now.hour()) * 60 + u16::from(now.minute());
        let rule = noble_core::schedule::active_rule(&settings.auto_look, now.weekday().number_from_monday(), minutes);
        let run = rule
            .map(|r| noble_core::schedule::run_key(r, now.date(), minutes))
            .unwrap_or_default();
        let file = app.state::<AppState>().paths.auto_look_file();
        // The first time this is the run from before the app was restarted.
        let last = self.run.get_or_insert_with(|| std::fs::read_to_string(&file).unwrap_or_default());
        if *last == run {
            return;
        }
        if let Err(error) = std::fs::write(&file, &run) {
            log!("look by time: {error}");
        }
        *last = run;
        if let Some(rule) = rule.filter(|r| settings.active_look.as_deref() != Some(r.look_id.as_str())) {
            if let Err(error) = actions::apply_look(app, &rule.look_id, &[]) {
                log!("look by time: {error}");
            }
        }
    }
}

#[derive(Serialize, Clone)]
struct DueReminder {
    id: String,
    text: String,
}

fn reminders(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    let due = {
        let mut collection = lock(&state.items.reminders);
        let mut list = collection.list().to_vec();
        let due = noble_core::reminders::collect_due(&mut list, now_wall(), now_ms());
        // Repeating reminders can move on without being due.
        if list.as_slice() == collection.list() {
            return Ok(());
        }
        collection.replace_all(list)?;
        due
    };
    let _ = app.emit("items", crate::commands::items::Changed { kind: "reminders" });
    for reminder in due {
        let neutral = ("Eine Erinnerung ist fällig", "A reminder is due");
        notify_private(app, "NobleDesktop", &reminder.text, neutral, true);
        let due = DueReminder {
            id: reminder.id,
            text: reminder.text,
        };
        let _ = app.emit_to(ISLAND, "reminder:due", &due);
        companion::tell(app, "reminder:due", due);
    }
    Ok(())
}

/// Sets the screen colours for this moment, or gives them back.
pub fn apply_night_light(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let now = now_local();
    let pauses = lock(&state.runtime).true_colors;
    let kelvin = if enabled(&settings, ModuleId::NightLight) && settings.night_light.enabled && !pauses {
        noble_core::night::target_kelvin(&settings.night_light, &settings.weather, now_wall(), now.offset())
    } else {
        noble_core::night::NEUTRAL_KELVIN
    };
    let result = if kelvin >= noble_core::night::NEUTRAL_KELVIN {
        restore::undo(&state.journal, Change::NightLight)
    } else {
        restore::remember(&state.journal, Change::NightLight, "", serde_json::Value::Null)
            .and_then(|()| Ok(noble_win::display::set_gamma(Some(&noble_core::night::gamma_ramp(kelvin, 1.0)))?))
            .inspect(|()| crate::watchdog::start())
    };
    if let Err(error) = result {
        // Expected on displays without gamma support, for example over remote desktop.
        log!("night light: {error}");
    }
}

// Meters: system, audio, media ---------------------------------------------------

#[derive(Default)]
struct Meters {
    sampler: noble_win::stats::Sampler,
    ticks: u32,
    audio_hash: u64,
    /// Of the list in the view for a second screen.
    beside_hash: u64,
    media: Option<Playing>,
}

/// What the windows know about the player. They move the position on by themselves.
struct Playing {
    state: MediaState,
    told: Instant,
    /// Some players send the new title before the new cover, so the cover is only trusted
    /// after a while.
    since: Instant,
}

impl Playing {
    fn same_track(&self, now: &MediaState) -> bool {
        let old = &self.state;
        (&old.title, &old.artist, &old.album, &old.app) == (&now.title, &now.artist, &now.album, &now.app)
    }

    /// True when the windows would show something wrong without news.
    fn is_outdated_by(&self, now: &MediaState) -> bool {
        let old = &self.state;
        let passed = if old.playing { self.told.elapsed().as_millis() as u64 } else { 0 };
        !self.same_track(now)
            || (old.available, old.playing, old.duration_ms) != (now.available, now.playing, now.duration_ms)
            || old.art != now.art
            // Live streams have no length, and nobody shows a position for them.
            || (now.duration_ms > 0 && (old.position_ms + passed).abs_diff(now.position_ms) > 2000)
    }
}

impl Meters {
    fn step(&mut self, app: &AppHandle) -> Duration {
        let settings = app.state::<AppState>().settings();
        let visible = |label: &str| app.get_webview_window(label).is_some_and(|w| w.is_visible().unwrap_or(false));
        let shows = |kinds: &[&str]| {
            enabled(&settings, ModuleId::Widgets) && settings.appearance.widgets.iter().any(|w| kinds.contains(&w.kind.as_str()))
        };
        let hub = visible(HUB);
        if self.ticks.is_multiple_of(2) && (hub || shows(&["system", "network", "disks"])) {
            let _ = app.emit("stats", self.sampler.sample());
        }
        let panel = [ModuleId::Mixer, ModuleId::Quick].into_iter().any(|m| enabled(&settings, m)) && visible(FLYOUT);
        let mixer = panel || (enabled(&settings, ModuleId::Mixer) && shows(&["mixer"]));
        // The view for a second screen has a list of its own, without games.
        let for_view = |to: &EventTarget| matches!(to, EventTarget::WebviewWindow { label } if beside::is_view(label));
        if mixer || island::needs_audio(app, &settings) {
            if let Ok(audio) = noble_win::audio::state() {
                let hash = hash_json(&audio);
                if hash != self.audio_hash {
                    self.audio_hash = hash;
                    let _ = app.emit_filter("audio", audio, |to| !for_view(to));
                }
            }
        }
        if beside::shows_mixer(app) {
            if let Ok(audio) = beside::audio(app) {
                let hash = hash_json(&audio);
                if hash != self.beside_hash {
                    self.beside_hash = hash;
                    let _ = app.emit_filter("audio", audio, for_view);
                }
            }
        }
        if enabled(&settings, ModuleId::Media) {
            let settled = self.media.as_ref().filter(|p| p.since.elapsed() > Duration::from_secs(5));
            if let Ok(media) = noble_win::media::state(settled.map(|p| &p.state)) {
                let last = self.media.as_ref();
                if last.is_none_or(|p| p.is_outdated_by(&media)) {
                    let now = Instant::now();
                    let since = last.filter(|p| p.same_track(&media)).map_or(now, |p| p.since);
                    let _ = app.emit("media", &media);
                    self.media = Some(Playing {
                        state: media,
                        told: now,
                        since,
                    });
                }
            }
        }
        self.ticks = self.ticks.wrapping_add(1);
        Duration::from_secs(1)
    }
}

// Clipboard history --------------------------------------------------------------

fn clipboard(app: &AppHandle) {
    let handle = app.clone();
    match noble_win::clipboard::spawn_listener(move |event| {
        if let Err(error) = remember_clip(&handle, event) {
            log!("clipboard: {error}");
        }
    }) {
        // The listener lives as long as the app.
        Ok(listener) => {
            app.manage(listener);
        }
        Err(noble_win::WinError::Unsupported) => {}
        Err(error) => log!("clipboard: {error}"),
    }
}

/// Adds something to the history unless the settings exclude it.
pub(crate) fn remember_clip(app: &AppHandle, event: ClipEvent) -> Result<()> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    if !enabled(&settings, ModuleId::Clipboard) {
        return Ok(());
    }
    let mut stored = None;
    let content = match event.content {
        ClipContent::Text(text) => history::ClipContent::Text(text),
        ClipContent::Files(paths) => history::ClipContent::Files(paths),
        ClipContent::Image { png, width, height } => {
            if !settings.clipboard.capture_images {
                return Ok(());
            }
            let file = image_name(&png);
            let path = state.paths.clip_images().join(&file);
            if !path.exists() {
                std::fs::write(&path, noble_win::secret::protect(&png)?)?;
            }
            stored = Some(file.clone());
            history::ClipContent::Image { file, width, height }
        }
    };
    let removed = {
        let mut clips = lock(&state.clips);
        let clip = history::NewClip {
            content,
            source_app: event.source_app,
        };
        if clips.add(clip, &settings.clipboard, now_ms()).is_none() {
            // Not recorded, for example because the app is excluded.
            let unused: Vec<String> = stored.into_iter().filter(|file| !clips.uses_image(file)).collect();
            drop(clips);
            state.remove_clip_images(&unused);
            return Ok(());
        }
        clips.prune(&settings.clipboard, now_ms())
    };
    state.remove_clip_images(&removed);
    state.save_clips()?;
    let _ = app.emit("clipboard", ());
    Ok(())
}

/// The same picture gets the same name, so copying it twice stores it once.
fn image_name(png: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    png.hash(&mut hasher);
    format!("{:016x}-{:x}.bin", hasher.finish(), png.len())
}

fn prune_clips(app: &AppHandle, settings: &Settings) {
    let state = app.state::<AppState>();
    let before = lock(&state.clips).entries().len();
    let removed = lock(&state.clips).prune(&settings.clipboard, now_ms());
    if lock(&state.clips).entries().len() != before {
        state.remove_clip_images(&removed);
        if let Err(error) = state.save_clips() {
            log!("clipboard: {error}");
        }
        let _ = app.emit("clipboard", ());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_is_told_only_when_something_changed() {
        let state = MediaState {
            available: true,
            title: "Nachtzug".into(),
            playing: true,
            position_ms: 10_000,
            duration_ms: 200_000,
            ..Default::default()
        };
        let started = Instant::now().checked_sub(Duration::from_secs(4)).unwrap();
        let known = Playing {
            state: state.clone(),
            told: started,
            since: started,
        };
        let with = |change: fn(&mut MediaState)| {
            let mut now = MediaState {
                position_ms: 14_000,
                ..state.clone()
            };
            change(&mut now);
            known.is_outdated_by(&now)
        };
        assert!(!with(|_| {}), "the song just went on");
        assert!(with(|now| now.position_ms = 90_000), "the user jumped");
        assert!(with(|now| now.playing = false));
        assert!(with(|now| now.title = "Leise".into()));
        assert!(with(|now| now.art = "data:".into()));
    }

    #[test]
    fn others_see_only_the_neutral_text() {
        let (real, neutral) = (("Zahnarzt", "Um 15 Uhr"), ("Ein Termin", "An appointment"));
        assert_eq!(told(false, true, real, neutral), real);
        assert_eq!(told(true, true, real, neutral), ("NobleDesktop", "Ein Termin"));
        assert_eq!(told(true, false, real, neutral), ("NobleDesktop", "An appointment"));
    }

    #[test]
    fn hit_test_uses_all_regions() {
        let regions = [
            HitRect {
                x: 0.0,
                y: 0.0,
                w: 10.0,
                h: 10.0,
            },
            HitRect {
                x: 50.0,
                y: 50.0,
                w: 5.0,
                h: 5.0,
            },
        ];
        assert!(inside(&regions, 0.0, 0.0));
        assert!(inside(&regions, 52.0, 54.9));
        assert!(!inside(&regions, 10.0, 5.0));
        assert!(!inside(&[], 1.0, 1.0));
    }
}
