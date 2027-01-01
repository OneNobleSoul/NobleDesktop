//! Which monitor the companion is on. Every monitor has an overlay of its own, so the animal is handed
//! from one window to the next. This is the only place that knows which one has it.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use noble_core::model::{CompanionBehavior, ModuleId, Settings};
use noble_win::monitors::{Monitor, Rect};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

use crate::error::{AppError, Result};
use crate::state::{lock, AppState};
use crate::sync;
use crate::windows::{self, enabled};

/// The mouse has to stay on another monitor for this long before the animal comes after it.
const FOLLOW: Duration = Duration::from_millis(1200);
/// Time to run off the screen, enough for a small animal on a wide one. An overlay that does not play along
/// loses the animal after it.
const PATIENCE: Duration = Duration::from_secs(60);
/// An overlay that loads this long after the move still shows how the animal comes in.
const FRESH: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Left,
    Right,
    /// The user carried it there and let go.
    Hand,
}

/// How the animal gets onto a monitor, in CSS pixels of that one. The numbers only count for [`Side::Hand`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Arrival {
    side: Side,
    #[serde(default)]
    x: f64,
    #[serde(default)]
    y: f64,
    #[serde(default)]
    vx: f64,
    #[serde(default)]
    vy: f64,
}

impl Arrival {
    fn through(side: Side) -> Self {
        Self {
            side,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Place {
    monitor: usize,
    arrival: Option<Arrival>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    x: f64,
    y: f64,
}

/// Something the user can do with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Act {
    Ball,
    /// Takes the ball off the screen.
    PutAway,
    Treat,
    Laser,
    Nap,
}

#[derive(Debug, PartialEq)]
enum Step {
    Stay,
    /// It gets there by itself, or stays when it is there already.
    Ask(usize),
    Move(usize),
}

#[derive(Debug, Default)]
pub struct Whereabouts {
    at: usize,
    /// Home at the last check. `None` before the first one.
    home: Option<usize>,
    /// The user has chosen another home, and it is on the way there.
    sent: Option<usize>,
    asked: Option<(usize, Instant)>,
    arrival: Option<(Arrival, Instant)>,
    mouse: Option<(usize, Instant)>,
    /// The animal was sent away from the mouse on this monitor and does not come after it.
    ignored: Option<usize>,
    /// The user has put it to bed.
    napping: bool,
    /// Overlays that are loaded.
    ready: BTreeSet<usize>,
}

impl Whereabouts {
    fn arrive(&mut self, at: usize, arrival: Arrival, now: Instant) {
        self.at = at;
        self.arrival = Some((arrival, now));
        self.asked = None;
        self.sent = None;
        self.napping = false;
        self.ignored = self.mouse.map(|(monitor, _)| monitor).filter(|monitor| *monitor != at);
    }

    /// `full` has one entry per monitor and is true where a fullscreen program runs.
    fn decide(&mut self, settings: &Settings, full: &[bool], mouse: Option<usize>, now: Instant) -> Step {
        let home = home(settings, full.len());
        if self.home.replace(home).is_some_and(|before| before != home) {
            self.sent = Some(home);
        }
        if self.mouse.map(|(monitor, _)| monitor) != mouse {
            self.mouse = mouse.map(|monitor| (monitor, now));
            self.ignored = None;
        }
        let mouse = self
            .mouse
            .filter(|(_, since)| now.duration_since(*since) >= FOLLOW)
            .map(|(monitor, _)| monitor);
        let to = self.goal(settings, home, full, mouse);
        if to == self.at {
            self.sent = None;
            // It may be on its way out.
            return self.asked.take().map_or(Step::Stay, |_| Step::Ask(to));
        }
        // Nobody sees it walk while its overlay is hidden or not there.
        let can_walk = self.ready.contains(&self.at) && full.get(self.at) == Some(&false);
        match self.asked {
            _ if !can_walk => Step::Move(to),
            Some((asked, since)) if asked == to => {
                if now.duration_since(since) < PATIENCE {
                    Step::Stay
                } else {
                    Step::Move(to)
                }
            }
            _ => {
                self.asked = Some((to, now));
                Step::Ask(to)
            }
        }
    }

    fn goal(&self, settings: &Settings, home: usize, full: &[bool], mouse: Option<usize>) -> usize {
        if !settings.companion.everywhere {
            return home;
        }
        let is_free = |index: &usize| full.get(*index) == Some(&false);
        if let Some(sent) = self.sent.filter(is_free) {
            return sent;
        }
        let at = if self.at < full.len() { self.at } else { home };
        let follows = settings.appearance.companion.behavior == CompanionBehavior::FollowMouse && !self.napping;
        if let Some(mouse) = mouse.filter(|index| follows && self.ignored != Some(*index) && is_free(index)) {
            return mouse;
        }
        if is_free(&at) {
            return at;
        }
        // It leaves the screen to a game.
        let others = mouse.into_iter().chain([home]).chain(0..full.len());
        others.into_iter().find(is_free).unwrap_or(at)
    }
}

/// The monitor from the settings, or the main one while that is not connected.
fn home(settings: &Settings, monitors: usize) -> usize {
    Some(settings.companion.monitor as usize)
        .filter(|index| *index < monitors)
        .unwrap_or(0)
}

/// True when this monitor needs an overlay for the animal or for what the app has to say.
pub fn needs_overlay(settings: &Settings, index: usize, monitors: usize) -> bool {
    if enabled(settings, ModuleId::Companion) {
        settings.companion.everywhere || index == home(settings, monitors)
    } else {
        index == 0 && (enabled(settings, ModuleId::Guard) || enabled(settings, ModuleId::Reminders))
    }
}

/// The monitor with the animal. Bubbles appear on the first one when there is none.
pub fn monitor(app: &AppHandle) -> usize {
    let settings = app.state::<AppState>().settings();
    if enabled(&settings, ModuleId::Companion) {
        at(app, &settings)
    } else {
        0
    }
}

/// Where the animal is, or will be as soon as it is switched on.
fn at(app: &AppHandle, settings: &Settings) -> usize {
    let state = app.state::<AppState>();
    let mut runtime = lock(&state.runtime);
    let place = &mut runtime.companion;
    if place.home.is_none() {
        place.at = home(settings, windows::system_monitors(app).len());
        place.home = Some(place.at);
    }
    place.at
}

fn label(monitor: usize) -> String {
    format!("overlay-{monitor}")
}

/// Sends an event to the overlay that speaks.
pub fn tell<T: Serialize + Clone>(app: &AppHandle, event: &str, payload: T) {
    let _ = app.emit_to(label(monitor(app)), event, payload);
}

/// Sends an event to all overlays.
pub fn tell_all<T: Serialize + Clone>(app: &AppHandle, event: &str, payload: T) {
    for name in app.webview_windows().into_keys().filter(|name| name.starts_with("overlay-")) {
        let _ = app.emit_to(name, event, payload.clone());
    }
}

/// The overlay is loaded and can show speech bubbles, or it is gone.
pub fn set_ready(app: &AppHandle, label: &str, on: bool) {
    let Some(index) = windows::monitor_index(label).filter(|_| label.starts_with("overlay-")) else {
        return;
    };
    let state = app.state::<AppState>();
    let ready = &mut lock(&state.runtime).companion.ready;
    if on {
        ready.insert(index);
    } else {
        ready.remove(&index);
    }
}

pub fn can_speak(app: &AppHandle) -> bool {
    let monitor = monitor(app);
    lock(&app.state::<AppState>().runtime).companion.ready.contains(&monitor)
}

/// For an overlay that has just been loaded.
pub fn place(app: &AppHandle) -> Place {
    let state = app.state::<AppState>();
    // The overlay does not ask again when the companion is switched on.
    let monitor = at(app, &state.settings());
    let arrival = lock(&state.runtime).companion.arrival;
    Place {
        monitor,
        arrival: arrival.filter(|(_, since)| since.elapsed() < FRESH).map(|(arrival, _)| arrival),
    }
}

/// Sends the animal to another monitor when it has to leave its own one.
pub fn check(app: &AppHandle, full: &[bool]) {
    let state = app.state::<AppState>();
    if !enabled(&state.settings(), ModuleId::Companion) || full.is_empty() {
        return;
    }
    let monitors = windows::system_monitors(app);
    let mouse = monitor_at(&monitors, noble_win::input::cursor_pos());
    let from = monitor(app);
    // Read at the last moment. The user may have put the animal down on another monitor just now.
    let settings = state.settings();
    let step = {
        let mut runtime = lock(&state.runtime);
        if runtime.hidden {
            return;
        }
        runtime.companion.decide(&settings, full, mouse, Instant::now())
    };
    match step {
        Step::Stay => {}
        Step::Ask(to) => {
            let _ = app.emit_to(label(from), "companion:call", json!({ "to": to }));
        }
        Step::Move(to) => {
            let middle = |index: usize| monitors.get(index).map_or(0, |m| m.x + m.width / 2);
            let side = if middle(from) < middle(to) { Side::Left } else { Side::Right };
            arrive(app, to, Arrival::through(side));
        }
    }
}

fn arrive(app: &AppHandle, monitor: usize, arrival: Arrival) {
    lock(&app.state::<AppState>().runtime)
        .companion
        .arrive(monitor, arrival, Instant::now());
    let arrival = Some(arrival);
    tell_all(app, "companion:here", Place { monitor, arrival });
    // The overlay it has left may not be needed any more.
    windows::reconcile(app);
}

fn monitor_at(monitors: &[Monitor], (x, y): (i32, i32)) -> Option<usize> {
    monitors.iter().position(|m| m.bounds().contains(&Rect::new(x, y, 1, 1)))
}

/// The animal has left the monitor of `overlay`. Returns false when it cannot go there and has to stay.
pub fn go(app: &AppHandle, overlay: &str, to: usize, arrival: Arrival) -> Result<bool> {
    let settings = app.state::<AppState>().settings();
    let monitors = windows::system_monitors(app);
    let by_hand = arrival.side == Side::Hand;
    let may = by_hand || settings.companion.everywhere || to == home(&settings, monitors.len());
    let Some(goal) = monitors.get(to).filter(|_| may) else {
        return Ok(false);
    };
    if overlay != label(monitor(app)) || noble_win::appwindows::is_fullscreen(goal) {
        return Ok(false);
    }
    if by_hand && settings.companion.monitor as usize != to {
        // Where the user puts it down, it is at home. Known before it arrives, or it would be sent back.
        sync::update(app, |store| store.patch(json!({ "companion": { "monitor": to } })).map(|_| ()))?;
    }
    arrive(app, to, arrival);
    Ok(true)
}

/// Shows the animal on another monitor while it is carried over the border. `None` ends that.
pub fn carry(app: &AppHandle, overlay: &str, to: usize, at: Option<Spot>) {
    if overlay == label(monitor(app)) {
        let _ = app.emit_to(label(to), "companion:carry", at);
    }
}

/// Nothing but a game gets it out of bed.
pub fn nap(app: &AppHandle, overlay: &str, on: bool) {
    if overlay == label(monitor(app)) {
        lock(&app.state::<AppState>().runtime).companion.napping = on;
    }
}

pub fn play(app: &AppHandle, act: Act) -> Result<()> {
    let state = app.state::<AppState>();
    if !enabled(&state.settings(), ModuleId::Companion) {
        return Err(AppError::msg("the companion is switched off"));
    }
    let overlay = label(monitor(app));
    if lock(&state.runtime).paused.get(&overlay) == Some(&true) {
        return Err(AppError::msg("the companion is resting"));
    }
    let _ = app.emit_to(overlay, "companion:do", act);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: [bool; 3] = [false; 3];

    fn settings(monitor: u32, everywhere: bool) -> Settings {
        let mut settings = Settings::default();
        settings.companion.monitor = monitor;
        settings.companion.everywhere = everywhere;
        settings
    }

    /// Lives on `at`, and all overlays are loaded.
    fn animal(at: usize) -> Whereabouts {
        Whereabouts {
            at,
            home: Some(at),
            ready: (0..3).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn it_lives_where_the_user_wants_it() {
        let now = Instant::now();
        let mut animal = animal(0);
        assert_eq!(animal.decide(&settings(0, false), &FREE, Some(2), now), Step::Stay);
        assert_eq!(animal.decide(&settings(2, false), &FREE, None, now), Step::Ask(2));
        assert_eq!(animal.decide(&settings(2, false), &FREE, None, now), Step::Stay, "it is on the way");
        assert_eq!(animal.decide(&settings(2, false), &FREE, None, now + PATIENCE), Step::Move(2));
        animal.arrive(2, Arrival::through(Side::Left), now);
        assert_eq!(animal.decide(&settings(2, false), &FREE, None, now), Step::Stay);
    }

    #[test]
    fn it_comes_back_when_its_monitor_is_gone() {
        let now = Instant::now();
        let mut animal = animal(2);
        assert_eq!(animal.decide(&settings(2, false), &[false], None, now), Step::Move(0));
        animal.arrive(0, Arrival::through(Side::Right), now);
        animal.ready.insert(0);
        assert_eq!(animal.decide(&settings(2, false), &[false], None, now), Step::Stay);
        assert_eq!(
            animal.decide(&settings(2, false), &FREE, None, now),
            Step::Ask(2),
            "and goes home again"
        );
    }

    #[test]
    fn it_leaves_the_screen_to_a_game() {
        let now = Instant::now();
        let game = [true, false, false];
        assert_eq!(
            animal(0).decide(&settings(0, false), &game, None, now),
            Step::Stay,
            "it has no other place"
        );
        assert_eq!(animal(0).decide(&settings(0, true), &game, None, now), Step::Move(1));
        assert_eq!(animal(1).decide(&settings(1, true), &game, None, now), Step::Stay);
        assert_eq!(animal(0).decide(&settings(0, true), &[true; 3], None, now), Step::Stay);
    }

    #[test]
    fn it_wanders_and_stays_where_it_is() {
        let now = Instant::now();
        let mut animal = animal(0);
        animal.arrive(1, Arrival::through(Side::Left), now);
        assert_eq!(animal.decide(&settings(0, true), &FREE, Some(0), now + FOLLOW), Step::Stay);
        assert_eq!(
            animal.decide(&settings(2, true), &FREE, None, now),
            Step::Ask(2),
            "a new home calls it"
        );
        assert_eq!(animal.decide(&settings(2, true), &FREE, None, now), Step::Stay);
        assert_eq!(animal.asked.map(|(to, _)| to), Some(2), "and it does not forget that on the way");
    }

    #[test]
    fn a_wish_of_the_user_counts_more_than_the_mouse() {
        let now = Instant::now();
        let follow = |home| {
            let mut settings = settings(home, true);
            settings.appearance.companion.behavior = CompanionBehavior::FollowMouse;
            settings
        };
        let mut animal = animal(0);
        assert_eq!(animal.decide(&follow(0), &FREE, Some(0), now), Step::Stay);
        assert_eq!(animal.decide(&follow(1), &FREE, Some(0), now + FOLLOW), Step::Ask(1), "sent away");
        animal.arrive(1, Arrival::through(Side::Left), now);
        let later = now + 3 * FOLLOW;
        assert_eq!(animal.decide(&follow(1), &FREE, Some(0), later), Step::Stay);
        assert_eq!(
            animal.decide(&follow(1), &FREE, Some(2), later),
            Step::Stay,
            "the mouse has moved on"
        );
        animal.napping = true;
        assert_eq!(animal.decide(&follow(1), &FREE, Some(2), later + FOLLOW), Step::Stay);
        animal.napping = false;
        assert_eq!(animal.decide(&follow(1), &FREE, Some(2), later + FOLLOW), Step::Ask(2));
    }

    #[test]
    fn it_can_be_called_back_on_the_way() {
        let now = Instant::now();
        let mut animal = animal(0);
        assert_eq!(animal.decide(&settings(1, true), &FREE, None, now), Step::Ask(1));
        assert_eq!(
            animal.decide(&settings(0, true), &FREE, None, now),
            Step::Ask(0),
            "its overlay has to know"
        );
        assert_eq!(animal.decide(&settings(0, true), &FREE, None, now), Step::Stay);
    }

    #[test]
    fn it_follows_the_mouse_after_a_moment() {
        let now = Instant::now();
        let mut follows = settings(0, true);
        follows.appearance.companion.behavior = CompanionBehavior::FollowMouse;
        let mut animal = animal(0);
        assert_eq!(
            animal.decide(&follows, &FREE, Some(1), now),
            Step::Stay,
            "the mouse may only pass by"
        );
        assert_eq!(animal.decide(&follows, &FREE, Some(1), now + FOLLOW), Step::Ask(1));
        follows.companion.everywhere = false;
        assert_eq!(
            animal.decide(&follows, &FREE, Some(1), now + FOLLOW),
            Step::Ask(0),
            "it turns around"
        );
        assert_eq!(animal.decide(&follows, &FREE, Some(1), now + FOLLOW), Step::Stay);
    }

    #[test]
    fn overlays_exist_where_it_can_be() {
        let needs = |settings: &Settings| (0..3).filter(|i| needs_overlay(settings, *i, 3)).collect::<Vec<_>>();
        assert_eq!(needs(&settings(0, false)), [0]);
        assert_eq!(needs(&settings(1, false)), [1]);
        assert_eq!(needs(&settings(7, false)), [0], "that monitor is not connected");
        assert_eq!(needs(&settings(1, true)), [0, 1, 2]);
        let mut without = settings(1, true);
        without.modules.insert(ModuleId::Companion, false);
        assert_eq!(needs(&without), [0], "reminders need a place for their bubble");
    }

    #[test]
    fn a_point_belongs_to_one_monitor() {
        let screen = |x| Monitor {
            index: 0,
            name: String::new(),
            x,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
            primary: x == 0,
            work_x: x,
            work_y: 0,
            work_width: 1920,
            work_height: 1040,
        };
        let monitors = [screen(0), screen(-1920)];
        assert_eq!(monitor_at(&monitors, (0, 0)), Some(0));
        assert_eq!(monitor_at(&monitors, (-1, 1079)), Some(1));
        assert_eq!(monitor_at(&monitors, (1920, 5)), None);
    }
}
