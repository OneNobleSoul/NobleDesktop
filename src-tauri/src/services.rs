//! Background threads. Each one sleeps most of the time and does nothing
//! while no window needs its result.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Duration;

use noble_core::clipboard as history;
use noble_core::focus::{FocusPhase, FocusState};
use noble_core::guard::{GuardStep, GuardWindow};
use noble_core::model::{CompanionBehavior, FocusMode, GuardAction, ModuleId, Settings};
use noble_win::clipboard::{ClipContent, ClipEvent};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::error::Result;
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, now_local, now_ms, now_wall, AppState, HitRect};
use crate::windows::{self, enabled, handle, monitor_index, FLYOUT, HUB};
use crate::{actions, sync, worker};

/// Runs `step` until the app ends. `step` returns the pause before the next run.
fn every(app: &AppHandle, name: &str, mut step: impl FnMut(&AppHandle) -> Duration + Send + 'static) {
    let app = app.clone();
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || loop {
        let pause = step(&app);
        std::thread::sleep(pause);
    });
    if let Err(error) = spawned {
        log!("service {name}: {error}");
    }
}

pub fn start(app: &AppHandle) {
    let mut pointer = Pointer::default();
    every(app, "pointer", move |app| pointer.step(app));
    let mut desktop = Desktop::default();
    every(app, "desktop", move |app| desktop.step(app));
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
}

// Pointer ---------------------------------------------------------------------

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
struct PointerEvent {
    x: f64,
    y: f64,
    idle_ms: u64,
}

/// Follows the mouse, because click-through windows do not get mouse events.
#[derive(Default)]
struct Pointer {
    last: (i32, i32),
    still: u32,
}

impl Pointer {
    fn step(&mut self, app: &AppHandle) -> Duration {
        let layers: Vec<_> = app
            .webview_windows()
            .into_iter()
            .filter(|(label, _)| {
                ["desk-", "overlay-", "wallpaper-"].iter().any(|p| label.starts_with(p))
                    || [windows::DOCK, windows::FLYOUT].contains(&label.as_str())
            })
            .collect();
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
        for (label, window) in layers {
            let (Ok(origin), Ok(size), Ok(scale)) = (window.inner_position(), window.inner_size(), window.scale_factor()) else {
                continue;
            };
            let x = f64::from(position.0 - origin.x) / scale;
            let y = f64::from(position.1 - origin.y) / scale;
            if !label.starts_with("wallpaper-") {
                update_click_through(&state, &label, handle(&window), x, y);
            }
            let near = x >= -64.0 && y >= -64.0 && x <= f64::from(size.width) / scale + 64.0 && y <= f64::from(size.height) / scale + 64.0;
            let follows = label.starts_with("overlay-") || label.starts_with("wallpaper-");
            if tell && near && follows {
                let _ = app.emit_to(
                    label.as_str(),
                    "pointer",
                    PointerEvent {
                        x,
                        y,
                        idle_ms: noble_win::input::idle_ms(),
                    },
                );
            }
        }
        // 30 Hz while the mouse moves, slower when it rests.
        Duration::from_millis(if self.still < 60 { 33 } else { 66 })
    }
}

fn update_click_through(state: &AppState, label: &str, hwnd: isize, x: f64, y: f64) {
    let everywhere = label.starts_with("desk-") && lock(&state.runtime).edit_mode;
    let mut hits = lock(&state.hits);
    let hit = hits.entry(label.to_owned()).or_default();
    let through = !everywhere && !inside(&hit.regions, x, y);
    if hit.through != Some(through) && noble_win::desktop::set_click_through(hwnd, through).is_ok() {
        hit.through = Some(through);
    }
}

fn inside(regions: &[HitRect], x: f64, y: f64) -> bool {
    regions.iter().any(|r| x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h)
}

// Desktop: open windows, pauses, fullscreen -------------------------------------

#[derive(Default)]
struct Desktop {
    windows_hash: u64,
    platforms_hash: u64,
    paused: HashMap<String, bool>,
    fullscreen: Vec<bool>,
    ticks: u32,
    monitors_hash: u64,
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
        // A sleeping companion stays in its corner and needs no window edges.
        let roams = enabled(&settings, ModuleId::Companion) && settings.appearance.companion.behavior != CompanionBehavior::Sleep;
        if roams {
            self.platforms(app);
        }
        // Everything else is checked about twice a second.
        if !roams || self.ticks.is_multiple_of(5) {
            if enabled(&settings, ModuleId::Dock) {
                self.windows(app);
            }
            self.pauses(app, &settings);
            self.health(app, &settings);
        }
        Duration::from_millis(if roams { 100 } else { 500 })
    }

    fn platforms(&mut self, app: &AppHandle) {
        let Some(monitor) = windows::monitors(app).into_iter().next() else {
            return;
        };
        let platforms = noble_win::appwindows::platforms(&monitor);
        let hash = hash_json(&platforms);
        // Repeated every two seconds, because the overlay forgets them when it reloads.
        if hash != self.platforms_hash || self.ticks.is_multiple_of(20) {
            self.platforms_hash = hash;
            let _ = app.emit_to("overlay-0", "platforms", platforms);
        }
    }

    fn windows(&mut self, app: &AppHandle) {
        let list = noble_win::appwindows::list();
        let hash = hash_json(&list);
        if hash != self.windows_hash {
            self.windows_hash = hash;
            let _ = app.emit_to(windows::DOCK, "windows", list);
        }
    }

    /// Stops animations nobody sees and leaves the screen to fullscreen apps.
    fn pauses(&mut self, app: &AppHandle, settings: &Settings) {
        let monitors = windows::monitors(app);
        let state = app.state::<AppState>();
        let battery = noble_win::power::battery();
        let saving = settings.performance.pause_on_battery && battery.present && !battery.charging;
        let (turbo, turbo_auto) = {
            let runtime = lock(&state.runtime);
            (runtime.turbo, runtime.turbo_auto)
        };
        let fullscreen: Vec<bool> = monitors.iter().map(noble_win::appwindows::is_fullscreen).collect();
        for (label, window) in app.webview_windows() {
            let index = match label.as_str() {
                windows::DOCK => 0,
                other => match monitor_index(other) {
                    Some(index) if !other.starts_with("message-") => index,
                    _ => continue,
                },
            };
            let full = fullscreen.get(index).copied().unwrap_or(false);
            let was_full = self.fullscreen.get(index).copied().unwrap_or(false);
            let on_top = label == windows::DOCK || label.starts_with("overlay-");
            if on_top && full != was_full {
                // A window above a game would cost it the direct path to the screen.
                let _ = if full { window.hide() } else { window.show() };
            }
            let covered =
                !on_top && settings.performance.pause_when_covered && monitors.get(index).is_some_and(noble_win::appwindows::is_covered);
            let paused = saving || covered || (turbo && settings.turbo.pause_visuals) || (full && settings.performance.pause_on_fullscreen);
            if self.paused.insert(label.clone(), paused) != Some(paused) {
                let _ = app.emit_to(label.as_str(), "visuals:paused", paused);
            }
        }
        let any_full = fullscreen.iter().any(|f| *f);
        if settings.turbo.auto_fullscreen && any_full && !turbo {
            actions::set_turbo(app, true, true);
        } else if turbo_auto && !any_full {
            actions::set_turbo(app, false, true);
        }
        self.fullscreen = fullscreen;
    }

    /// Notices new monitors, a restarted Explorer and a taskbar that came back on its own.
    fn health(&mut self, app: &AppHandle, settings: &Settings) {
        let hash = hash_json(&windows::monitors(app));
        let monitors_changed = std::mem::replace(&mut self.monitors_hash, hash) != hash;
        let detached = app
            .webview_windows()
            .iter()
            .any(|(label, w)| label.starts_with("wallpaper-") && handle(w) != 0 && !noble_win::desktop::is_attached(handle(w)));
        // When Explorer ends it takes its child windows along.
        let missing = cfg!(windows)
            && enabled(settings, ModuleId::Wallpaper)
            && !lock(&app.state::<AppState>().runtime).hidden
            && app.get_webview_window("wallpaper-0").is_none();
        if monitors_changed || detached || missing {
            windows::reconcile(app);
            crate::dock::layout(app);
        }
        if settings.dock.hide_taskbar
            && enabled(settings, ModuleId::Dock)
            && self.ticks.is_multiple_of(20)
            && noble_win::taskbar::is_visible()
        {
            worker::queue(app, sync::apply_taskbar);
        }
    }
}

/// Current pause state for a window that has just been loaded.
pub fn repeat_pause(app: &AppHandle, label: &str) {
    let settings = app.state::<AppState>().settings();
    let turbo = lock(&app.state::<AppState>().runtime).turbo;
    let battery = noble_win::power::battery();
    let paused = (settings.performance.pause_on_battery && battery.present && !battery.charging) || (turbo && settings.turbo.pause_visuals);
    let _ = app.emit_to(label, "visuals:paused", paused);
}

// Clock: focus timer and guard ------------------------------------------------

#[derive(Serialize, Clone)]
struct Say {
    text: String,
    ms: u32,
}

pub fn say(app: &AppHandle, text: String) {
    let _ = app.emit_to("overlay-0", "say", Say { text, ms: 6000 });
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

/// Remembers the app the user works in, so the clipboard history can paste there.
/// Clicks on the dock or a panel do not count.
pub fn remember_foreground(app: &AppHandle) {
    if let Some(window) = noble_win::appwindows::foreground().filter(|w| w.pid != std::process::id()) {
        lock(&app.state::<AppState>().runtime).paste_target = window.hwnd;
    }
}

fn clock(app: &AppHandle) {
    remember_foreground(app);
    let state = app.state::<AppState>();
    let settings = state.settings();
    let today = now_local().date().to_julian_day();
    let change = {
        let mut focus = lock(&state.focus);
        focus.set_day(today);
        focus.tick(now_ms())
    };
    if let Some(change) = change {
        focus_changed(app);
        if !change.missed {
            let (title, body) = phase_text(change.to, crate::tray::is_german(&settings));
            notify(app, title, body);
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
            let _ = app.emit_to("overlay-0", "guard:warn", warning);
        }
        GuardStep::Clear => {
            let _ = app.emit_to("overlay-0", "guard:clear", ());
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
            let _ = app.emit_to("overlay-0", "guard:clear", ());
        }
    }
}

pub fn notify(app: &AppHandle, title: &str, body: &str) {
    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        log!("notification: {error}");
    }
}

// Plan: reminders, looks by time, night light ------------------------------------

#[derive(Default)]
struct Plan {
    rule: Option<String>,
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
        let now = now_wall();
        let minutes = u16::from(now.hour()) * 60 + u16::from(now.minute());
        let rule = noble_core::schedule::active_rule(&settings.auto_look, now.weekday().number_from_monday(), minutes);
        let id = rule.map(|r| r.id.clone());
        if id == self.rule {
            return;
        }
        self.rule = id;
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
        notify(app, "NobleDesktop", &reminder.text);
        let _ = app.emit_to(
            "overlay-0",
            "reminder:due",
            DueReminder {
                id: reminder.id,
                text: reminder.text,
            },
        );
    }
    Ok(())
}

/// Sets the screen colours for this moment, or gives them back.
pub fn apply_night_light(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let now = now_local();
    let kelvin = if enabled(&settings, ModuleId::NightLight) && settings.night_light.enabled {
        noble_core::night::target_kelvin(&settings.night_light, &settings.weather, now_wall(), now.offset())
    } else {
        noble_core::night::NEUTRAL_KELVIN
    };
    let result = if kelvin >= noble_core::night::NEUTRAL_KELVIN {
        restore::undo(&state.journal, Change::NightLight)
    } else {
        restore::remember(&state.journal, Change::NightLight, "", serde_json::Value::Null)
            .and_then(|()| Ok(noble_win::display::set_gamma(Some(&noble_core::night::gamma_ramp(kelvin, 1.0)))?))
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
    media_hash: u64,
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
        if enabled(&settings, ModuleId::Mixer) && (visible(FLYOUT) || shows(&["mixer"])) {
            if let Ok(audio) = noble_win::audio::state() {
                let hash = hash_json(&audio);
                if hash != self.audio_hash {
                    self.audio_hash = hash;
                    let _ = app.emit("audio", audio);
                }
            }
        }
        if enabled(&settings, ModuleId::Media) {
            if let Ok(media) = noble_win::media::state() {
                let hash = hash_json(&media);
                if hash != self.media_hash {
                    self.media_hash = hash;
                    let _ = app.emit("media", media);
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

fn remember_clip(app: &AppHandle, event: ClipEvent) -> Result<()> {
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
