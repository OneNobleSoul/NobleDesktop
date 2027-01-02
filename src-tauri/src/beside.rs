//! The view for a second screen: clock, music, volume, messages and playtime beside a game. This is the
//! only place that knows on which monitor it is open.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use noble_core::games;
use noble_core::model::{BesideSettings, BesideTile, ModuleId, Settings};
use noble_win::audio::AudioState;
use noble_win::monitors::Rect;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::error::Result;
use crate::log::log;
use crate::state::{lock, AppState};
use crate::windows::{self, enabled, handle};
use crate::worker;

/// A game that has just filled the screen still loads, and a new web view would take time from it.
const CALM: Duration = Duration::from_secs(3);
/// It takes a moment until the window is there.
const FRESH: Duration = Duration::from_secs(5);
/// The hub made room for the view and comes back when that closes.
static HUB_WAITS: AtomicBool = AtomicBool::new(false);

/// Where the view is, and why. Lives in `Runtime`.
#[derive(Debug, Default)]
pub struct Beside {
    at: Option<usize>,
    /// Since when it is there.
    since: Option<Instant>,
    /// Monitor from the settings at the last check.
    wished: usize,
    /// The user has opened it, so it stays without a game.
    by_hand: bool,
    /// It has to come in front of the programs once, because the user wants to see it now.
    lift: bool,
    /// The user has closed it, so it stays away until the next game.
    closed: bool,
    /// Since when a game runs that has filled a screen. It stays through Alt+Tab.
    filled: Option<Instant>,
    /// Id of the game at the last check.
    played: Option<String>,
    /// What the windows know.
    told: BesideState,
}

/// Payload of the `beside` event.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BesideState {
    /// Where it is open.
    pub monitor: Option<usize>,
    pub by_hand: bool,
}

impl Beside {
    fn show(&mut self, on: bool, lift: bool) {
        (self.by_hand, self.closed, self.lift) = (on, !on, on && lift);
    }

    /// `game` is the id of the one that runs. `full` has one entry per monitor and is true where a fullscreen
    /// program runs.
    fn decide(&mut self, wish: &BesideSettings, game: Option<&str>, full: &[bool], now: Instant) {
        let plays = game.is_some();
        if game != self.played.as_deref() {
            (self.played, self.closed, self.filled) = (game.map(str::to_owned), false, None);
            self.by_hand &= plays;
        }
        self.lift &= self.by_hand;
        let starts = plays && self.filled.is_none() && full.contains(&true);
        if starts {
            self.filled = Some(now);
        }
        let is_calm = self.filled.is_some_and(|since| now.duration_since(since) >= CALM);
        let by_itself = wish.auto && is_calm && !self.closed && full.len() > 1;
        let wished = wish.monitor as usize;
        let chosen_anew = std::mem::replace(&mut self.wished, wished) != wished;
        let before = self.at;
        self.at = (self.by_hand || by_itself)
            .then(|| {
                let at = before.filter(|at| *at < full.len());
                // A video may cover it later. Only for a game it looks for another place, when that starts there
                // or has moved there from the other monitor.
                let is_only_one = full.iter().filter(|full| **full).count() == 1;
                let stays = at.filter(|at| !chosen_anew && !(full[*at] && (starts || plays && is_only_one)));
                let mut places = [Some(wished), at].into_iter().flatten().chain(0..full.len());
                stays.or_else(|| places.find(|index| full.get(*index) == Some(&false))).or(at)
            })
            .flatten();
        if self.at != before {
            self.since = self.at.map(|_| now);
        }
    }

    fn state(&self) -> BesideState {
        BesideState {
            monitor: self.at,
            by_hand: self.by_hand,
        }
    }
}

pub fn label(monitor: usize) -> String {
    format!("beside-{monitor}")
}

pub fn is_view(label: &str) -> bool {
    label.starts_with("beside-")
}

pub fn state(app: &AppHandle) -> BesideState {
    lock(&app.state::<AppState>().runtime).beside.state()
}

/// The monitor with the view.
pub fn at(app: &AppHandle) -> Option<usize> {
    state(app).monitor
}

/// Opens or closes the view. `full` has one entry per monitor and is true where a fullscreen program runs.
pub fn check(app: &AppHandle, full: &[bool]) {
    if full.is_empty() {
        return;
    }
    let state = app.state::<AppState>();
    let wish = lock(&state.settings).get().games.beside.clone();
    let (before, now, lift) = {
        let mut runtime = lock(&state.runtime);
        let game = runtime.game.as_ref().map(|running| running.game.id.clone());
        let hidden = runtime.hidden;
        let beside = &mut runtime.beside;
        beside.decide(&wish, game.as_deref(), full, Instant::now());
        let now = beside.state();
        // Until it can be seen nobody has to make room for it.
        let lift = !hidden && now.monitor.is_some() && std::mem::take(&mut beside.lift);
        (std::mem::replace(&mut beside.told, now.clone()), now, lift)
    };
    if before.monitor != now.monitor {
        windows::reconcile(app);
    }
    if let Some(at) = now.monitor.filter(|_| lift) {
        worker::queue(app, move |app| lift_over_programs(app, at));
    }
    if before != now {
        let _ = app.emit("beside", now);
    }
}

fn lift_over_programs(app: &AppHandle, at: usize) {
    let view = app.get_webview_window(&label(at));
    if !view.is_some_and(|view| noble_win::desktop::is_visible(handle(&view))) {
        return;
    }
    if let Some(hub) = app.get_webview_window(windows::HUB).filter(|hub| lies_on(hub, at)) {
        match hub.minimize() {
            Ok(()) => HUB_WAITS.store(true, Ordering::Relaxed),
            Err(error) => log!("hub: {error}"),
        }
    }
    // An animal behind the programs walks in front of the view.
    for label in [label(at), format!("den-{at}")] {
        let Some(window) = app.get_webview_window(&label) else { continue };
        if let Err(error) = noble_win::desktop::lift(handle(&window)) {
            log!("window {label}: {error}");
        }
    }
}

/// True when the middle of a window that is open lies on this monitor.
fn lies_on(window: &WebviewWindow, monitor: usize) -> bool {
    let monitors = windows::system_monitors(window.app_handle());
    let is_open = window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false);
    let (true, Some(monitor), Ok(at), Ok(size)) = (is_open, monitors.get(monitor), window.outer_position(), window.outer_size()) else {
        return false;
    };
    let middle = (at.x + size.width as i32 / 2, at.y + size.height as i32 / 2);
    monitor.bounds().contains(&Rect::new(middle.0, middle.1, 1, 1))
}

/// True when the view lies in front of a program on this monitor, because the user wanted to see it.
pub fn is_lifted(app: &AppHandle, monitor: usize) -> bool {
    app.get_webview_window(&label(monitor)).is_some_and(|view| {
        let view = handle(&view);
        // A new window lies in front as well, until it gets its place.
        noble_win::desktop::is_visible(view) && noble_win::desktop::is_desk_window(view) && noble_win::appwindows::is_above_programs(view)
    })
}

/// The user opens or closes it. The next look at the desktop acts.
pub fn show(app: &AppHandle, on: bool) {
    lock(&app.state::<AppState>().runtime).beside.show(on, false);
}

/// Opens it in front of the programs, until the user turns to one of them. The hub makes room if it has to.
pub fn show_in_front(app: &AppHandle) {
    HUB_WAITS.store(false, Ordering::Relaxed);
    lock(&app.state::<AppState>().runtime).beside.show(true, true);
}

/// True once after the hub made room for the view.
pub fn hub_waited() -> bool {
    HUB_WAITS.swap(false, Ordering::Relaxed)
}

/// Explorer has taken the window along.
pub fn is_lost(app: &AppHandle) -> bool {
    let place = {
        let state = app.state::<AppState>();
        let beside = &lock(&state.runtime).beside;
        beside.at.filter(|_| beside.since.is_some_and(|since| since.elapsed() > FRESH))
    };
    place.is_some_and(|at| app.get_webview_window(&label(at)).is_none())
}

/// True when the view lies over the desktop of this monitor.
pub fn covers(app: &AppHandle, monitor: usize) -> bool {
    at(app) == Some(monitor)
}

/// True when the view shows the volume of programs and somebody can see it.
pub fn shows_mixer(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let is_seen = {
        let runtime = lock(&state.runtime);
        let is_paused = |at| runtime.paused.get(&label(at)) == Some(&true);
        !runtime.hidden && runtime.beside.at.is_some_and(|at| !is_paused(at))
    };
    is_seen && has_mixer(lock(&state.settings).get())
}

fn has_mixer(settings: &Settings) -> bool {
    enabled(settings, ModuleId::Mixer) && settings.games.beside.tiles.contains(&BesideTile::Mixer)
}

/// The volumes for the view. Games are missing there, and nobody asks Windows about them.
pub fn audio(app: &AppHandle) -> Result<AudioState> {
    let settings = lock(&app.state::<AppState>().settings).get().games.clone();
    Ok(noble_win::audio::state_without(|program| games::is_game(program, &settings))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: Option<&str> = Some("valorant");
    const NEXT_GAME: Option<&str> = Some("minecraft");
    const IDLE: Option<&str> = None;

    /// Calls `decide` like the service, twice a second.
    struct Desk {
        beside: Beside,
        wish: BesideSettings,
        now: Instant,
    }

    impl Desk {
        fn new(auto: bool, monitor: u32) -> Self {
            Self {
                beside: Beside::default(),
                wish: BesideSettings {
                    auto,
                    monitor,
                    ..BesideSettings::default()
                },
                now: Instant::now(),
            }
        }

        fn step(&mut self, game: Option<&str>, full: &[bool]) -> Option<usize> {
            self.now += Duration::from_millis(500);
            self.beside.decide(&self.wish, game, full, self.now);
            self.beside.at
        }

        /// Long enough for everything that waits.
        fn stay(&mut self, game: Option<&str>, full: &[bool]) -> Option<usize> {
            for _ in 0..8 {
                self.step(game, full);
            }
            self.beside.at
        }
    }

    #[test]
    fn it_opens_beside_a_game_and_goes_with_it() {
        let mut desk = Desk::new(true, 1);
        assert_eq!(desk.stay(IDLE, &[true, false]), None, "a video is no game");
        assert_eq!(desk.stay(GAME, &[false, false]), None, "a game in a window fills nothing");
        assert_eq!(desk.step(GAME, &[true, false]), None, "the game still loads");
        assert_eq!(desk.stay(GAME, &[true, false]), Some(1));
        assert_eq!(desk.stay(GAME, &[false, false]), Some(1), "Alt+Tab");
        assert_eq!(desk.stay(GAME, &[true, true]), Some(1), "a video covers it");
        assert_eq!(desk.step(IDLE, &[false, false]), None);
        assert_eq!(desk.stay(IDLE, &[false, false]), None);
    }

    #[test]
    fn without_the_wish_or_with_one_monitor_it_stays_closed() {
        assert_eq!(Desk::new(false, 1).stay(GAME, &[true, false]), None);
        assert_eq!(Desk::new(true, 1).stay(GAME, &[true]), None);
        assert_eq!(Desk::new(true, 0).stay(GAME, &[true]), None);
        assert_eq!(Desk::new(true, 1).stay(GAME, &[true, true]), None, "no place is free");
    }

    #[test]
    fn it_never_takes_the_monitor_of_the_game() {
        assert_eq!(Desk::new(true, 1).stay(GAME, &[false, true]), Some(0));
        assert_eq!(Desk::new(true, 0).stay(GAME, &[true, false, false]), Some(1));
        assert_eq!(
            Desk::new(true, 7).stay(GAME, &[true, false]),
            Some(1),
            "the chosen one is not connected"
        );
    }

    #[test]
    fn closed_by_hand_it_waits_for_the_next_game() {
        let mut desk = Desk::new(true, 1);
        assert_eq!(desk.stay(GAME, &[true, false]), Some(1));
        desk.beside.show(false, false);
        assert_eq!(desk.step(GAME, &[true, false]), None);
        assert_eq!(desk.stay(GAME, &[true, false]), None);
        desk.step(IDLE, &[false, false]);
        assert_eq!(desk.stay(GAME, &[true, false]), Some(1));
    }

    #[test]
    fn closing_it_before_a_game_does_not_count_for_the_game() {
        let mut desk = Desk::new(true, 1);
        desk.beside.show(true, false);
        assert_eq!(desk.step(IDLE, &[false, false]), Some(1));
        desk.beside.show(false, false);
        assert_eq!(desk.step(IDLE, &[false, false]), None);
        assert_eq!(desk.stay(GAME, &[true, false]), Some(1));
    }

    #[test]
    fn by_hand_it_opens_at_once_and_with_one_monitor() {
        let mut desk = Desk::new(false, 1);
        desk.beside.show(true, true);
        assert_eq!(desk.step(IDLE, &[false]), Some(0));
        assert!(desk.beside.state().by_hand);
        assert_eq!(
            desk.stay(GAME, &[true]),
            Some(0),
            "there is no other place, it lies behind the game"
        );
        assert_eq!(desk.step(IDLE, &[false]), None, "the end of a game closes it too");
        assert_eq!(desk.beside.state(), BesideState::default());
    }

    #[test]
    fn by_hand_it_waits_for_a_free_monitor() {
        let mut desk = Desk::new(false, 1);
        desk.beside.show(true, true);
        assert_eq!(desk.step(IDLE, &[true]), None);
        assert_eq!(desk.step(IDLE, &[false]), Some(0));
    }

    #[test]
    fn a_game_that_starts_over_it_sends_it_away() {
        let mut desk = Desk::new(false, 1);
        desk.beside.show(true, false);
        assert_eq!(desk.step(IDLE, &[false, false]), Some(1));
        assert_eq!(desk.step(IDLE, &[false, true]), Some(1), "a video does not");
        assert_eq!(desk.step(GAME, &[false, false]), Some(1));
        assert_eq!(desk.step(GAME, &[false, true]), Some(0));
        assert_eq!(desk.stay(GAME, &[false, false]), Some(0), "it does not jump back with Alt+Tab");
    }

    #[test]
    fn a_game_that_moves_to_its_monitor_sends_it_to_the_other_one() {
        let mut desk = Desk::new(true, 1);
        assert_eq!(desk.stay(GAME, &[true, false]), Some(1));
        assert_eq!(desk.step(GAME, &[false, true]), Some(0));
        assert_eq!(desk.stay(GAME, &[false, false]), Some(0), "Alt+Tab");
        assert_eq!(desk.stay(GAME, &[true, true]), Some(0), "no place is better");
        assert_eq!(desk.step(GAME, &[true, false]), Some(1), "the game has moved back");
    }

    #[test]
    fn a_game_right_after_another_one_starts_anew() {
        let mut desk = Desk::new(true, 1);
        assert_eq!(desk.stay(GAME, &[true, false]), Some(1));
        desk.beside.show(false, false);
        assert_eq!(desk.stay(GAME, &[true, false]), None);
        assert_eq!(desk.stay(NEXT_GAME, &[false, false]), None, "the next game has filled nothing yet");
        assert_eq!(desk.stay(NEXT_GAME, &[true, false]), Some(1));
        desk.beside.show(true, false);
        assert_eq!(desk.stay(GAME, &[true, false]), Some(1));
        assert!(desk.beside.state().by_hand, "only the end of all games closes it");
    }

    #[test]
    fn the_wish_to_see_it_ends_with_the_view() {
        let mut desk = Desk::new(false, 1);
        desk.beside.show(true, true);
        assert_eq!(desk.stay(GAME, &[true]), None);
        assert!(desk.beside.lift, "it still waits for a place");
        desk.step(IDLE, &[false]);
        assert!(!desk.beside.lift && desk.beside.at.is_none());
    }

    #[test]
    fn it_follows_the_monitors_and_the_choice() {
        let mut desk = Desk::new(true, 2);
        assert_eq!(desk.stay(GAME, &[true, false, false]), Some(2));
        assert_eq!(desk.step(GAME, &[true, false]), Some(1), "unplugged");
        assert_eq!(desk.step(GAME, &[true]), None);
        assert_eq!(desk.step(GAME, &[true, false, false]), Some(2), "and back");
        desk.wish.monitor = 1;
        assert_eq!(desk.step(GAME, &[true, false, false]), Some(1));
        desk.wish.monitor = 0;
        assert_eq!(desk.step(GAME, &[true, false, false]), Some(1), "the game is there");
        desk.wish.auto = false;
        assert_eq!(desk.step(GAME, &[true, false, false]), None);
    }

    #[test]
    fn the_moment_it_moved_is_known() {
        let mut desk = Desk::new(false, 1);
        desk.beside.show(true, false);
        desk.step(IDLE, &[false, false]);
        let opened = desk.beside.since;
        assert_eq!(opened, Some(desk.now));
        desk.step(IDLE, &[false, false]);
        assert_eq!(desk.beside.since, opened);
        desk.step(IDLE, &[false]);
        assert_eq!(desk.beside.since, Some(desk.now));
        desk.beside.show(false, false);
        desk.step(IDLE, &[false]);
        assert_eq!(desk.beside.since, None);
    }

    #[test]
    fn the_mixer_needs_its_module_and_its_tile() {
        let mut settings = Settings::default();
        settings.modules.insert(ModuleId::Mixer, true);
        assert!(has_mixer(&settings));
        settings.modules.insert(ModuleId::Mixer, false);
        assert!(!has_mixer(&settings));
        settings.modules.insert(ModuleId::Mixer, true);
        settings.games.beside.tiles = vec![BesideTile::Clock];
        assert!(!has_mixer(&settings));
    }
}
