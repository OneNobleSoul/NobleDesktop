//! Discreet mode: our windows are missing in screenshots, recordings and shared screens. A window that
//! Windows would still show stays hidden while the mode is on.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use noble_core::model::{DiscreetReason, DiscreetSettings, DiscreetState, DiscreetStatus, ScreenPicture};
use noble_core::store::new_id;
use noble_win::label::{self, Tone};
use noble_win::monitors::Rect;
use noble_win::{desktop, screen, WinError};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::commands::data_url;
use crate::error::{AppError, Result};
use crate::log::log;
use crate::messages::is_remote_window;
use crate::services::every;
use crate::state::{lock, AppState};
use crate::windows::{self, handle, HUB, RECORDER};
use crate::{island, sync, tray, worker};

/// The mode is on, by hand, for a call or for a game. A plain flag, because nobody may hold a lock near a window.
static WANTED: AtomicBool = AtomicBool::new(false);

/// A call that lost its connection comes back within this time.
const AFTER_CALL: Duration = Duration::from_secs(15);

/// Widest picture of [`preview`] in pixels.
const PREVIEW_WIDTH: u32 = 1280;

/// Everything but the settings that decides about the mode, and what came of it.
#[derive(Default)]
pub struct Mode {
    /// Program whose call is going on, `None` without one or while nobody looks for calls.
    call: Option<String>,
    /// Since when nobody uses the microphone any more.
    silent: Option<Instant>,
    /// Switched off by hand, so it stays off until the next call.
    paused: bool,
    /// Name of the game whose profile wants the mode.
    game: Option<String>,
    /// Switched off by hand, so it stays off until the next game.
    game_paused: bool,
    /// Labels of windows that Windows would still show to others.
    refused: BTreeSet<String>,
    /// What windows, tray and label were told last.
    told: Option<DiscreetState>,
    /// The pages know that the mode is on.
    is_quiet: bool,
}

impl Mode {
    /// Takes in which program uses the microphone. Returns whether that may change the mode.
    fn observe(&mut self, program: Option<&str>, now: Instant) -> bool {
        if let Some(program) = program {
            self.silent = None;
            return self.call.replace(program.to_owned()).as_deref() != Some(program);
        }
        if self.call.is_none() || now.duration_since(*self.silent.get_or_insert(now)) < AFTER_CALL {
            return false;
        }
        self.forget_call();
        true
    }

    /// The next call starts from the beginning. Returns whether there was one.
    fn forget_call(&mut self) -> bool {
        (self.silent, self.paused) = (None, false);
        self.call.take().is_some()
    }

    /// The user has decided. Off also counts for the call and the game that are going on.
    fn decide(&mut self, on: bool) {
        self.paused = !on && self.call.is_some();
        self.game_paused = !on && self.game.is_some();
    }

    /// A game starts or ends. Returns whether that may change the mode.
    fn play(&mut self, game: Option<&str>) -> bool {
        self.game_paused = false;
        std::mem::replace(&mut self.game, game.map(str::to_owned)).as_deref() != game
    }
}

/// The title a remote page has given its window. It may hold the name of a person.
#[derive(Clone)]
pub struct Title {
    real: String,
    neutral: String,
}

impl Title {
    fn shown(&self) -> &str {
        if wanted() {
            &self.neutral
        } else {
            &self.real
        }
    }
}

/// Whether our windows have to be left out. Also read before a text goes to a notification of Windows.
pub fn wanted() -> bool {
    WANTED.load(Ordering::Relaxed)
}

/// Why the mode is on. What the user has set wins over a call, and a call over a game.
fn reason(settings: &DiscreetSettings, mode: &Mode) -> Option<DiscreetReason> {
    if settings.enabled {
        Some(DiscreetReason::Manual)
    } else if settings.auto && !mode.paused && mode.call.is_some() {
        Some(DiscreetReason::Call)
    } else if !mode.game_paused && mode.game.is_some() {
        Some(DiscreetReason::Game)
    } else {
        None
    }
}

/// Takes the mode over from settings and call, without touching a window. Never on where Windows cannot
/// leave windows out, because all of them would be gone then.
pub fn adopt(app: &AppHandle) {
    WANTED.store(is_due(app), Ordering::Relaxed);
}

fn is_due(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let settings = state.settings().discreet;
    let has_reason = reason(&settings, &lock(&state.discreet)).is_some();
    has_reason && screen::can_hide_from_capture()
}

/// A part of the desktop, which others may see. Windows only leaves out windows of their own.
fn is_scenery(label: &str) -> bool {
    label.starts_with("wallpaper-")
}

/// Every window of ours passes here before it is shown. An error means that others would see it, so it
/// has to stay hidden. Costs nothing when the window is right already.
pub fn guard(window: &WebviewWindow) -> Result<()> {
    let label = window.label();
    if is_scenery(label) {
        return Ok(());
    }
    let hwnd = handle(window);
    // Over Remote Desktop the user could not see the recorder either.
    let stays_out = label == RECORDER && !screen::is_remote();
    let Some(on) = change(wanted(), stays_out, screen::is_hidden_from_capture(hwnd)) else {
        if wanted() {
            note(window, false);
        }
        return Ok(());
    };
    if on && !screen::is_hiding_proven() {
        // Has to run on the thread of the window, and before the toolkit shows it.
        let _ = window.run_on_main_thread(move || screen::keep_hidden_from_capture(hwnd));
    }
    let result = screen::hide_from_capture(hwnd, on);
    if on {
        note(window, result.is_err());
    }
    let Err(error) = result else { return Ok(()) };
    static FAILED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    if lock(&FAILED).insert(label.to_owned()) {
        // The rest of the label may be the id of an own message service.
        log!("discreet mode, {}: {error}", label.split('-').next().unwrap_or_default());
    }
    // A window that is still missing in captures harms nobody.
    if on {
        Err(error.into())
    } else {
        Ok(())
    }
}

/// Windows that are missing in captures until this is dropped.
pub struct LeftOut(Vec<WebviewWindow>);

impl Drop for LeftOut {
    fn drop(&mut self) {
        for window in &self.0 {
            // The mode may have begun or ended meanwhile.
            let _ = guard(window);
        }
    }
}

/// Leaves the visible windows with these labels out of a picture of the screen, without the whole mode.
/// Does nothing where Windows cannot do that. Nobody may hold a lock here, the windows are asked.
pub fn leave_out(app: &AppHandle, which: impl Fn(&str) -> bool) -> LeftOut {
    let mut left = LeftOut(Vec::new());
    if !screen::can_hide_from_capture() {
        return left;
    }
    for (label, window) in app.webview_windows() {
        let hwnd = handle(&window);
        if which(&label) && desktop::is_visible(hwnd) && !screen::is_hidden_from_capture(hwnd) {
            // One that refuses is on the picture, where the user sees it before selecting an area.
            let _ = screen::hide_from_capture(hwnd, true);
            left.0.push(window);
        }
    }
    if !left.0.is_empty() {
        screen::wait_for_screen();
    }
    left
}

/// Remembers whether Windows would still show this window.
fn note(window: &WebviewWindow, is_refused: bool) {
    let state = window.state::<AppState>();
    let refused = &mut lock(&state.discreet).refused;
    if is_refused {
        refused.insert(window.label().to_owned());
    } else {
        refused.remove(window.label());
    }
}

/// What has to change at a window before it is shown. The recorder is never part of a recording.
fn change(wanted: bool, is_recorder: bool, is_hidden: bool) -> Option<bool> {
    match (wanted, is_hidden) {
        (true, false) => Some(true),
        (false, true) if !is_recorder => Some(false),
        _ => None,
    }
}

/// Gives a window with a remote page its title, or `neutral` while the mode is on.
pub fn set_title(window: &WebviewWindow, real: &str, neutral: &str) {
    let title = Title {
        real: real.to_owned(),
        neutral: neutral.to_owned(),
    };
    // Kept first, so that a mode that begins right now finds it.
    lock(&window.state::<AppState>().titles).insert(window.label().to_owned(), title.clone());
    let _ = window.set_title(title.shown());
}

/// Called on the main thread for every window whenever its page has loaded. Runs `quiet.js` there while
/// the mode is on, for remote pages without the mark for own ones.
pub fn page_loaded(window: &WebviewWindow) {
    if wanted() {
        quiet(window, true);
    }
}

fn quiet(window: &WebviewWindow, on: bool) {
    /// Only known here, so no page can end it.
    static ENDING: OnceLock<String> = OnceLock::new();
    let is_own = !is_remote_window(window.label());
    let values = json!([on, is_own, ENDING.get_or_init(new_id)]);
    let script = include_str!("quiet.js").replace("(ON, OWN, ENDING)", &format!("(...{values})"));
    if let Err(error) = window.eval(script) {
        log!("discreet mode, page: {error}");
    }
}

/// Starts the service for the automatic mode, which looks every two seconds.
pub fn start(app: &AppHandle) {
    every(app, "discreet", |app| {
        step(app);
        Duration::from_secs(2)
    });
}

/// On while another program listens to a microphone, off 15 seconds after the last one has stopped.
/// Switched off by hand it waits for the next call.
fn step(app: &AppHandle) {
    let state = app.state::<AppState>();
    let is_changed = if state.settings().discreet.auto {
        let call = match island::look(app) {
            Ok(call) => call,
            Err(error) => {
                // The same one comes back every two seconds.
                static FAILED: AtomicBool = AtomicBool::new(false);
                if !FAILED.swap(true, Ordering::Relaxed) {
                    log!("discreet mode, call: {error}");
                }
                return;
            }
        };
        let program = if call.name.is_empty() { &call.exe } else { &call.name };
        lock(&state.discreet).observe(call.active.then_some(program), Instant::now())
    } else {
        lock(&state.discreet).forget_call()
    };
    if is_changed {
        adopt(app);
        worker::queue(app, refresh);
    }
}

/// `name` is the game whose profile wants the mode, `None` once it is over. The settings stay as they are.
pub fn set_game(app: &AppHandle, name: Option<&str>) {
    if lock(&app.state::<AppState>().discreet).play(name) {
        adopt(app);
        worker::queue(app, refresh);
    }
}

/// Saves `discreet.enabled` and lets the worker apply it. Errors: `discreet mode needs Windows 10 version
/// 2004`, `discreet mode does not work over Remote Desktop`.
pub fn set(app: &AppHandle, on: bool) -> Result<()> {
    if on && screen::is_remote() {
        return Err(AppError::msg("discreet mode does not work over Remote Desktop"));
    }
    if on && !screen::can_hide_from_capture() {
        return Err(AppError::msg("discreet mode needs Windows 10 version 2004"));
    }
    lock(&app.state::<AppState>().discreet).decide(on);
    sync::update(app, |store| store.patch(json!({ "discreet": { "enabled": on } })).map(|_| ()))?;
    // A window that opens now already gets it right.
    adopt(app);
    // The settings stay the same when only the mode for a call or a game ends.
    worker::queue(app, refresh);
    Ok(())
}

/// Like [`set`] from a place that cannot show errors, for example a hotkey. Nobody may think that the mode is
/// on when it is not.
pub fn request(app: &AppHandle, on: bool) {
    let Err(error) = set(app, on) else { return };
    log!("discreet mode: {error}");
    if on {
        worker::queue(app, |app| {
            // Over Remote Desktop the mode counts as off.
            let why = if screen::is_remote() {
                DiscreetStatus::Unsupported
            } else {
                state(app).status
            };
            let german = tray::is_german(&app.state::<AppState>().settings());
            if let Some((text, tone)) = news(None, DiscreetStatus::Unsupported, true, german) {
                show(app, text, detail(why, german), tone);
            }
        });
    }
}

/// Brings all windows, titles and the tray in line with settings and call, sends `discreet` and shows
/// the label when the status has changed. Runs in the worker. A visible window Windows would still show is
/// hidden with `windows::set_visible`, and comes back after the mode.
pub fn refresh(app: &AppHandle) {
    adopt(app);
    cover(app);
    let on = wanted();
    let state = app.state::<AppState>();
    if std::mem::replace(&mut lock(&state.discreet).is_quiet, on) != on {
        app.webview_windows().values().for_each(|window| quiet(window, on));
        let titles = lock(&state.titles).clone();
        for (label, title) in titles {
            if let Some(window) = app.get_webview_window(&label) {
                let _ = window.set_title(title.shown());
            }
        }
    }
    if on {
        // Some window may have opened with the old state in the meantime.
        cover(app);
    } else {
        let hidden = std::mem::take(&mut lock(&state.discreet).refused);
        bring_back(app, &hidden);
    }
    screen::wait_for_screen();
    tell(app);
}

/// Hides a visible window that others would still see.
fn cover(app: &AppHandle) {
    for window in app.webview_windows().values() {
        if desktop::is_visible(handle(window)) && guard(window).is_err() {
            let _ = windows::set_visible(window, false);
        }
    }
}

fn bring_back(app: &AppHandle, labels: &BTreeSet<String>) {
    if labels.is_empty() {
        return;
    }
    windows::reconcile(app);
    // The layers come with `reconcile`, and a panel only opens when the user wants it.
    let comes_back = |label: &str| [HUB, RECORDER].contains(&label) || windows::is_shot(label) || is_remote_window(label);
    for label in labels.iter().filter(|label| comes_back(label)) {
        if let Some(window) = app.get_webview_window(label) {
            if let Err(error) = windows::set_visible(&window, true) {
                log!("after discreet mode: {error}");
            }
        }
    }
}

/// Tells windows, tray and user when something is different from before.
fn tell(app: &AppHandle) {
    let now = self::state(app);
    let (before, is_playing) = {
        let state = app.state::<AppState>();
        let mut mode = lock(&state.discreet);
        (mode.told.replace(now.clone()), mode.game.is_some())
    };
    if before.as_ref() == Some(&now) {
        return;
    }
    let _ = app.emit("discreet", &now);
    if before.as_ref().map(|state| state.status) != Some(now.status) {
        tray::rebuild(app);
        if !is_for_game(before.as_ref().and_then(|state| state.reason), now.reason, is_playing) {
            announce(app, before.map(|state| state.status), now.status, now.reason.is_some());
        }
    }
}

/// A game has switched the mode, and the label would lie above it. The user hears about what they do by hand.
fn is_for_game(before: Option<DiscreetReason>, now: Option<DiscreetReason>, is_playing: bool) -> bool {
    let game = Some(DiscreetReason::Game);
    now == game || before == game && now.is_none() && !is_playing
}

fn announce(app: &AppHandle, before: Option<DiscreetStatus>, now: DiscreetStatus, has_reason: bool) {
    let german = tray::is_german(&app.state::<AppState>().settings());
    if let Some((text, tone)) = news(before, now, has_reason, german) {
        show(app, text, detail(now, german), tone);
    }
}

/// The second line of the label.
fn detail(now: DiscreetStatus, german: bool) -> &'static str {
    match (now, german) {
        (DiscreetStatus::Unsupported, true) if !screen::is_remote() => "Der Modus braucht Windows 10 ab Version 2004.",
        (DiscreetStatus::Unsupported, false) if !screen::is_remote() => "It needs Windows 10 version 2004 or later.",
        (DiscreetStatus::Partly, true) => "Manche Fenster bleiben verborgen, bis du Diskret ausschaltest.",
        (DiscreetStatus::Partly, false) => "Some windows stay hidden until you switch discreet mode off.",
        (DiscreetStatus::Unsupported, true) => "Über Remotedesktop geht es nicht.",
        (DiscreetStatus::Unsupported, false) => "It does not work over Remote Desktop.",
        _ => "",
    }
}

fn show(app: &AppHandle, text: &str, detail: &str, tone: Tone) {
    let on_click: Option<label::OnClick> = (tone == Tone::Warning).then(|| {
        let app = app.clone();
        Box::new(move || windows::open_hub(&app, Some("settings".into()), Some("privacy".into()))) as _
    });
    match label::show(text, detail, None, tone, on_click) {
        Ok(()) | Err(WinError::Unsupported) => {}
        Err(error) => log!("label: {error}"),
    }
}

/// What the label says about a change. Nothing at the start, unless the mode is wanted and something is wrong.
fn news(before: Option<DiscreetStatus>, now: DiscreetStatus, has_reason: bool, german: bool) -> Option<(&'static str, Tone)> {
    use DiscreetStatus::{Off, On, Partly, Unsupported};
    let was_on = matches!(before, Some(On | Partly));
    let (de, en, tone) = match now {
        Partly => ("Nicht alles ist ausgeblendet", "Not everything is left out", Tone::Warning),
        On if before.is_some() => ("Diskret ist an", "Discreet mode is on", Tone::Normal),
        Off if was_on => (
            "Diskret ist aus. Andere sehen deine Fenster wieder.",
            "Discreet mode is off. Others can see your windows again.",
            Tone::Normal,
        ),
        // The user relies on it and has not switched it off.
        Unsupported if was_on || (before.is_none() && has_reason) => (
            "Diskret ist aus. Andere sehen deine Fenster.",
            "Discreet mode is off. Others can see your windows.",
            Tone::Warning,
        ),
        _ => return None,
    };
    Some((if german { de } else { en }, tone))
}

/// Reads back twice a second whether Windows still leaves out every visible window.
pub fn check(app: &AppHandle) {
    static QUEUED: AtomicBool = AtomicBool::new(false);
    // First of all, because it takes the same lock.
    let now = state(app);
    let is_right = is_due(app) == wanted() && lock(&app.state::<AppState>().discreet).told.as_ref() == Some(&now);
    if !is_right && !QUEUED.swap(true, Ordering::Relaxed) {
        worker::queue(app, |app| {
            QUEUED.store(false, Ordering::Relaxed);
            refresh(app);
        });
    }
}

/// `On` only when every visible window was read back as left out.
pub fn state(app: &AppHandle) -> DiscreetState {
    let windows = app.webview_windows();
    let is_seen = |(label, window): (&String, &WebviewWindow)| {
        let hwnd = handle(window);
        !is_scenery(label) && desktop::is_visible(hwnd) && !screen::is_hidden_from_capture(hwnd)
    };
    // Asked before the lock, because windows may have to answer.
    let someone_sees = wanted() && windows.iter().any(is_seen);
    let state = app.state::<AppState>();
    let settings = state.settings().discreet;
    let mode = lock(&state.discreet);
    let hidden: Vec<String> = mode.refused.iter().filter(|label| windows.contains_key(*label)).cloned().collect();
    let reason = reason(&settings, &mode);
    let app = match reason {
        Some(DiscreetReason::Game) => &mode.game,
        _ => &mode.call,
    };
    DiscreetState {
        status: if !screen::can_hide_from_capture() {
            DiscreetStatus::Unsupported
        } else if !wanted() {
            DiscreetStatus::Off
        } else if someone_sees || !hidden.is_empty() {
            DiscreetStatus::Partly
        } else {
            DiscreetStatus::On
        },
        reason,
        app: app.clone().unwrap_or_default(),
        hidden,
        proven: screen::is_hiding_proven(),
    }
}

/// Picture of the monitor with this window, at most 1280 pixels wide. Never written to a file. Error
/// `the last picture is less than a second old`.
pub fn preview(window: &WebviewWindow) -> Result<ScreenPicture> {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    {
        let mut last = lock(&LAST);
        if last.is_some_and(|at| at.elapsed() < Duration::from_secs(1)) {
            return Err(AppError::msg("the last picture is less than a second old"));
        }
        *last = Some(Instant::now());
    }
    let monitors = windows::monitors(window.app_handle());
    let middle = desktop::client_area(handle(window)).map(|(area, _)| (area.x + area.w / 2, area.y + area.h / 2));
    let monitor = middle
        .and_then(|(x, y)| monitors.iter().find(|m| m.bounds().contains(&Rect::new(x, y, 1, 1))))
        .or(monitors.first())
        .ok_or_else(|| AppError::msg("no monitor found"))?;
    screen::wait_for_screen();
    let picture = screen::grab(monitor.bounds())?;
    let (width, height, png) = noble_image::small_png(picture.width, picture.height, picture.bgra, PREVIEW_WIDTH)?;
    Ok(ScreenPicture {
        image: data_url("image/png", &png),
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_changes_only_when_it_has_to() {
        assert_eq!(change(true, false, false), Some(true));
        assert_eq!(change(true, false, true), None, "right already");
        assert_eq!(change(false, false, false), None, "the mode was never on");
        assert_eq!(change(false, false, true), Some(false), "the mode is over");
        assert_eq!(change(false, true, true), None, "the recorder stays out of its own recording");
        assert_eq!(change(true, true, false), Some(true));
    }

    const AUTO: DiscreetSettings = DiscreetSettings {
        enabled: false,
        auto: true,
    };

    fn is_on(mode: &Mode) -> bool {
        reason(&AUTO, mode).is_some()
    }

    #[test]
    fn the_user_wins_over_a_call() {
        let settings = |enabled, auto| DiscreetSettings { enabled, auto };
        let mode = |call: Option<&str>, paused| Mode {
            call: call.map(str::to_owned),
            paused,
            ..Mode::default()
        };
        let call = Some("teams.exe");
        assert_eq!(reason(&settings(false, false), &mode(call, false)), None);
        assert_eq!(reason(&settings(false, true), &mode(None, false)), None);
        assert_eq!(reason(&settings(false, true), &mode(call, false)), Some(DiscreetReason::Call));
        assert_eq!(reason(&settings(false, true), &mode(call, true)), None);
        assert_eq!(reason(&settings(true, true), &mode(call, true)), Some(DiscreetReason::Manual));
    }

    #[test]
    fn the_mode_follows_a_call_and_outlives_short_breaks() {
        let (mut mode, start) = (Mode::default(), Instant::now());
        let at = |seconds| start + Duration::from_secs(seconds);
        assert!(!mode.observe(None, at(0)) && !is_on(&mode));
        assert!(mode.observe(Some("Teams"), at(2)) && is_on(&mode));
        assert!(!mode.observe(Some("Teams"), at(4)), "nothing new");
        assert!(mode.observe(Some("Zoom"), at(6)), "another program, and the windows show its name");
        assert!(!mode.observe(None, at(8)) && is_on(&mode));
        assert!(!mode.observe(None, at(22)) && is_on(&mode));
        assert!(!mode.observe(Some("Zoom"), at(22)), "the connection is back");
        assert!(!mode.observe(None, at(24)) && !mode.observe(None, at(38)), "the time starts again");
        assert!(mode.observe(None, at(39)) && !is_on(&mode));
        assert!(!mode.observe(None, at(41)));
    }

    #[test]
    fn switched_off_by_hand_it_waits_for_the_next_call() {
        let (mut mode, start) = (Mode::default(), Instant::now());
        let at = |seconds| start + Duration::from_secs(seconds);
        mode.observe(Some("Teams"), at(0));
        mode.decide(false);
        assert!(!is_on(&mode));
        mode.observe(None, at(2));
        mode.observe(Some("Zoom"), at(10));
        assert!(!is_on(&mode), "still the same conversation");
        mode.observe(None, at(12));
        assert!(mode.observe(None, at(27)));
        assert!(mode.observe(Some("Zoom"), at(40)) && is_on(&mode), "a new one");
        mode.decide(false);
        mode.decide(true);
        assert!(is_on(&mode), "wanted again");
        mode.decide(false);
        assert!(mode.forget_call() && !mode.forget_call(), "the automatic mode was switched off");
        mode.decide(false);
        assert!(!mode.paused, "without a call there is nothing to wait for");
    }

    #[test]
    fn a_game_comes_after_the_user_and_a_call() {
        let mut mode = Mode::default();
        let why = |mode: &Mode, enabled, auto| reason(&DiscreetSettings { enabled, auto }, mode);
        assert!(!mode.play(None), "nothing new");
        assert!(mode.play(Some("VALORANT")));
        assert_eq!(why(&mode, false, false), Some(DiscreetReason::Game));
        assert_eq!(why(&mode, true, false), Some(DiscreetReason::Manual));
        mode.observe(Some("Discord"), Instant::now());
        assert_eq!(why(&mode, false, true), Some(DiscreetReason::Call));
        assert_eq!(why(&mode, false, false), Some(DiscreetReason::Game));

        mode.decide(false);
        assert_eq!(why(&mode, false, true), None, "off means off");
        mode.forget_call();
        assert_eq!(why(&mode, false, true), None, "still the same game");
        assert!(mode.play(None));
        assert_eq!(why(&mode, false, true), None);
        assert!(mode.play(Some("VALORANT")));
        assert_eq!(why(&mode, false, true), Some(DiscreetReason::Game), "the next one");
        mode.decide(false);
        assert!(mode.play(Some("Counter-Strike 2")));
        assert_eq!(why(&mode, false, false), Some(DiscreetReason::Game), "another one right after it");
        mode.play(None);
        mode.decide(false);
        mode.play(Some("VALORANT"));
        assert!(!mode.game_paused, "without a game there is nothing to wait for");
    }

    #[test]
    fn no_label_lies_above_a_game() {
        use DiscreetReason::{Call, Game, Manual};
        assert!(is_for_game(None, Some(Game), true), "it starts");
        assert!(is_for_game(Some(Game), None, false), "it ends");
        assert!(!is_for_game(Some(Game), None, true), "switched off by hand");
        assert!(!is_for_game(None, Some(Manual), true), "switched on by hand");
        assert!(!is_for_game(Some(Game), Some(Call), false));
        assert!(!is_for_game(Some(Manual), None, false) && !is_for_game(Some(Call), None, false));
    }

    #[test]
    fn the_label_only_tells_news() {
        use DiscreetStatus::{Off, On, Partly, Unsupported};
        let told = |before, now| news(before, now, false, false).map(|(text, tone)| (&text[..3], tone));
        assert_eq!(told(None, Off), None, "the app starts");
        assert_eq!(told(None, On), None);
        assert_eq!(told(None, Unsupported), None);
        assert!(news(None, Unsupported, true, false).is_some(), "the user relies on it");
        assert_eq!(told(None, Partly), Some(("Not", Tone::Warning)));
        assert_eq!(told(Some(Off), On), Some(("Dis", Tone::Normal)));
        assert_eq!(told(Some(Partly), On), Some(("Dis", Tone::Normal)));
        assert_eq!(told(Some(On), Off), Some(("Dis", Tone::Normal)));
        assert_eq!(told(Some(On), Unsupported), Some(("Dis", Tone::Warning)));
        assert_eq!(told(Some(Unsupported), Off), None);
        assert_eq!(news(Some(Off), On, true, true).unwrap().0, "Diskret ist an");
    }
}
