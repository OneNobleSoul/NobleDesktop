//! Which monitor the companion is on. Every monitor has an overlay of its own, and a den when the animal
//! lives behind the programs, so it is handed from one window to the next. This is the only place that knows
//! which one has it. A second animal has no state of its own: [`second_at`] tells where it is.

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

/// One of the two animals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Who {
    #[default]
    First,
    Second,
}

/// How the animal gets onto a monitor, in CSS pixels of that one. The numbers only count for [`Side::Hand`].
/// `who` was in the hand, or is the second one that goes alone.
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
    #[serde(default)]
    who: Who,
}

impl Arrival {
    fn through(side: Side) -> Self {
        Self {
            side,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            who: Who::First,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Place {
    monitor: usize,
    arrival: Option<Arrival>,
    /// The second animal lives apart and was just put down.
    second: Option<Arrival>,
    /// See [`Whereabouts::guest`].
    guest: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    x: f64,
    y: f64,
    #[serde(default)]
    who: Who,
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
    /// A fullscreen program runs at home, and the animal has to come back after it.
    home_taken: bool,
    /// The second animal lives apart and was put down by hand.
    second: Option<(Arrival, Instant)>,
    /// A fullscreen program runs where the second animal lives, so it is with the first one until that ends.
    guest: bool,
    /// The guest was asked to go home.
    leaving: Option<(usize, Instant)>,
    /// Labels of the overlays and dens that are loaded.
    ready: BTreeSet<String>,
}

impl Whereabouts {
    fn arrive(&mut self, at: usize, arrival: Arrival, now: Instant) {
        self.at = at;
        self.arrival = Some((arrival, now));
        self.asked = None;
        self.sent = None;
        self.napping = false;
        self.leaving = None;
        self.ignored = self.mouse.map(|(monitor, _)| monitor).filter(|monitor| *monitor != at);
    }

    /// A second animal that lives apart gets a new home.
    fn put_down(&mut self, arrival: Arrival, now: Instant) {
        self.second = Some((arrival, now));
        self.guest = false;
        self.leaving = None;
    }

    /// The user has put it to bed, or it was woken. In bed it forgets where it was told to go.
    fn nap(&mut self, on: bool) {
        self.napping = on;
        if on {
            self.sent = None;
        }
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
        let taken = settings.companion.awake && full.get(home) == Some(&true);
        if std::mem::replace(&mut self.home_taken, taken) && !taken && !self.napping {
            if settings.appearance.companion.behavior == CompanionBehavior::FollowMouse {
                self.ignored = None;
            } else {
                self.sent = Some(home);
            }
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
        let can_walk = self.ready.contains(&stage(settings, self.at)) && full.get(self.at) == Some(&false);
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

    /// The same for a second animal that lives apart. It is a guest or not, and walks home from a visit.
    fn host(&mut self, settings: &Settings, full: &[bool], now: Instant) -> Step {
        if is_guest(settings, full, self.at) {
            let was_leaving = self.leaving.take().is_some();
            return match std::mem::replace(&mut self.guest, true) {
                false => Step::Move(self.at),
                true if was_leaving => Step::Ask(self.at),
                true => Step::Stay,
            };
        }
        if !self.guest {
            return Step::Stay;
        }
        let home = second_home(settings, full.len()).unwrap_or(self.at);
        let is_seen = self.ready.contains(&stage(settings, self.at)) && full.get(self.at) == Some(&false);
        if home != self.at && is_seen && !full[home] {
            match self.leaving {
                _ if self.napping => return Step::Stay,
                Some((to, since)) if to == home => {
                    if now.duration_since(since) < PATIENCE {
                        return Step::Stay;
                    }
                }
                _ => {
                    self.leaving = Some((home, now));
                    return Step::Ask(home);
                }
            }
        }
        (self.guest, self.leaving) = (false, None);
        Step::Move(home)
    }

    fn goal(&self, settings: &Settings, home: usize, full: &[bool], mouse: Option<usize>) -> usize {
        let is_free = |index: &usize| full.get(*index) == Some(&false);
        let at = if self.at < full.len() { self.at } else { home };
        if !settings.companion.everywhere {
            if !settings.companion.awake {
                // A guest waits for the end of a game at home.
                return if is_free(&home) { home } else { at };
            }
            // It goes on beside a game, and comes home after it or when it has slept enough.
            let first = if self.napping && self.sent.is_none() { at } else { home };
            let mut places = [first, home, at].into_iter().chain(0..full.len());
            return places.find(is_free).unwrap_or(at);
        }
        if let Some(sent) = self.sent.filter(is_free) {
            return sent;
        }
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

/// The monitor of a second animal that lives apart. `None` while that is not connected.
fn second_home(settings: &Settings, monitors: usize) -> Option<usize> {
    let second = &settings.companion.second;
    Some(second.monitor as usize).filter(|index| second.enabled && second.apart && *index < monitors)
}

/// Where the second animal is, if there is one. `at` is the monitor of the first. The same rule as `secondAt`
/// in ui/src/views/overlay/homes.ts.
fn second_at(settings: &Settings, monitors: usize, at: usize, guest: bool) -> Option<usize> {
    settings
        .companion
        .second
        .enabled
        .then(|| second_home(settings, monitors).filter(|_| !guest).unwrap_or(at))
}

/// True when the second animal has to leave its own screen to a game. It follows the same wishes as the first one,
/// and only goes where it can be seen.
fn is_guest(settings: &Settings, full: &[bool], at: usize) -> bool {
    let may_go = settings.companion.everywhere || settings.companion.awake;
    may_go && full.get(at) == Some(&false) && second_home(settings, full.len()).is_some_and(|home| full[home])
}

/// True when this monitor needs an overlay for an animal or for what the app has to say.
pub fn needs_overlay(settings: &Settings, index: usize, monitors: usize) -> bool {
    if enabled(settings, ModuleId::Companion) {
        settings.companion.everywhere || index == home(settings, monitors) || second_home(settings, monitors) == Some(index)
    } else {
        index == 0 && (enabled(settings, ModuleId::Guard) || enabled(settings, ModuleId::Reminders))
    }
}

/// True when the animals live behind the programs and one of them may be on this monitor.
pub fn needs_den(settings: &Settings, index: usize, monitors: usize) -> bool {
    settings.companion.behind && enabled(settings, ModuleId::Companion) && needs_overlay(settings, index, monitors)
}

/// Everything in the settings that decides about windows for the animals.
pub fn placement(settings: &Settings) -> impl PartialEq + use<> {
    let companion = &settings.companion;
    let apart = companion.second.enabled && companion.second.apart;
    (
        companion.monitor,
        companion.everywhere,
        companion.behind,
        apart,
        companion.second.monitor,
    )
}

/// True when an animal may walk on the windows. One that sleeps stays in its corner and needs no window
/// edges, and neither does one behind them.
pub fn climbs(settings: &Settings) -> bool {
    let companion = &settings.companion;
    let second = companion.second.enabled.then_some(&companion.second.look);
    let mut animals = [&settings.appearance.companion].into_iter().chain(second);
    enabled(settings, ModuleId::Companion)
        && companion.climb
        && !companion.behind
        && animals.any(|animal| animal.behavior != CompanionBehavior::Sleep)
}

/// Explorer has taken an animal along.
pub fn is_lost(app: &AppHandle, settings: &Settings) -> bool {
    let is_gone = |monitor: &usize| app.get_webview_window(&stage(settings, *monitor)).is_none();
    settings.companion.behind && enabled(settings, ModuleId::Companion) && places(app).iter().any(is_gone)
}

/// The monitor with the first animal. Bubbles appear on the main one when there is none.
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

/// The monitor of the second animal, if there is one.
fn second_monitor(app: &AppHandle) -> Option<usize> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let at = monitor(app);
    let guest = lock(&state.runtime).companion.guest;
    second_at(&settings, windows::system_monitors(app).len(), at, guest).filter(|_| enabled(&settings, ModuleId::Companion))
}

/// Every monitor with an animal, the one of the first animal at the front.
pub fn places(app: &AppHandle) -> Vec<usize> {
    let first = monitor(app);
    let second = second_monitor(app).filter(|index| *index != first);
    [first].into_iter().chain(second).collect()
}

/// True for the window that has one of the animals.
fn has_animal(app: &AppHandle, settings: &Settings, window: &str) -> bool {
    places(app).iter().any(|monitor| window == stage(settings, *monitor))
}

/// The overlay of a monitor. It speaks for the animal wherever that lives.
pub fn label(monitor: usize) -> String {
    format!("overlay-{monitor}")
}

/// The window with the animal on this monitor: above all programs, or behind them on the desktop.
pub fn stage(settings: &Settings, monitor: usize) -> String {
    if settings.companion.behind {
        format!("den-{monitor}")
    } else {
        label(monitor)
    }
}

/// True for the windows the animal can be in.
pub fn is_stage(label: &str) -> bool {
    label.starts_with("overlay-") || label.starts_with("den-")
}

/// Sends an event to the overlay that speaks.
pub fn tell<T: Serialize + Clone>(app: &AppHandle, event: &str, payload: T) {
    let _ = app.emit_to(label(monitor(app)), event, payload);
}

/// Sends an event to all overlays and dens.
pub fn tell_all<T: Serialize + Clone>(app: &AppHandle, event: &str, payload: T) {
    for name in app.webview_windows().into_keys().filter(|name| is_stage(name)) {
        let _ = app.emit_to(name, event, payload.clone());
    }
}

/// The overlay or den is loaded, or it is gone. An overlay can show speech bubbles then.
pub fn set_ready(app: &AppHandle, label: &str, on: bool) {
    if !is_stage(label) {
        return;
    }
    let state = app.state::<AppState>();
    let place = &mut lock(&state.runtime).companion;
    if on {
        place.ready.insert(label.to_owned());
    } else {
        place.ready.remove(label);
        if windows::monitor_index(label) == Some(place.at) {
            // Nobody is left who knows that the animal was asked to go.
            place.asked = None;
        }
    }
}

pub fn can_speak(app: &AppHandle) -> bool {
    let monitor = monitor(app);
    lock(&app.state::<AppState>().runtime).companion.ready.contains(&label(monitor))
}

/// For an overlay that has just been loaded.
pub fn place(app: &AppHandle) -> Place {
    let state = app.state::<AppState>();
    // The overlay does not ask again when the companion is switched on.
    let monitor = at(app, &state.settings());
    let runtime = lock(&state.runtime);
    let fresh = |arrival: Option<(Arrival, Instant)>| arrival.filter(|(_, since)| since.elapsed() < FRESH).map(|(arrival, _)| arrival);
    Place {
        monitor,
        arrival: fresh(runtime.companion.arrival),
        second: fresh(runtime.companion.second),
        guest: runtime.companion.guest,
    }
}

/// Sends the animals to another monitor when they have to leave their own one.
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
            let _ = app.emit_to(stage(&settings, from), "companion:call", json!({ "to": to }));
        }
        Step::Move(to) => {
            let middle = |index: usize| monitors.get(index).map_or(0, |m| m.x + m.width / 2);
            let side = if middle(from) < middle(to) { Side::Left } else { Side::Right };
            arrive(app, to, Arrival::through(side));
        }
    }
    let step = lock(&state.runtime).companion.host(&settings, full, Instant::now());
    match step {
        Step::Stay => {}
        Step::Ask(to) => {
            let call = json!({ "to": to, "who": Who::Second });
            let _ = app.emit_to(stage(&settings, monitor(app)), "companion:call", call);
        }
        Step::Move(_) => tell_all(app, "companion:here", place(app)),
    }
}

fn arrive(app: &AppHandle, monitor: usize, arrival: Arrival) {
    lock(&app.state::<AppState>().runtime)
        .companion
        .arrive(monitor, arrival, Instant::now());
    tell_all(app, "companion:here", place(app));
    // The overlay it has left may not be needed any more.
    windows::reconcile(app);
}

fn monitor_at(monitors: &[Monitor], (x, y): (i32, i32)) -> Option<usize> {
    monitors.iter().position(|m| m.bounds().contains(&Rect::new(x, y, 1, 1)))
}

/// The animals have left the monitor of `overlay`, or only the second one because it lives apart. Returns false when
/// that is not possible and they have to stay.
pub fn go(app: &AppHandle, overlay: &str, to: usize, arrival: Arrival) -> Result<bool> {
    let settings = app.state::<AppState>().settings();
    let monitors = windows::system_monitors(app);
    let by_hand = arrival.side == Side::Hand;
    // Together they go everywhere together, whoever was in the hand. Apart it only goes where the user wants it.
    let apart = arrival.who == Who::Second && second_home(&settings, monitors.len()).is_some();
    let may = by_hand || apart || settings.companion.everywhere || to == home(&settings, monitors.len());
    let Some(goal) = monitors.get(to).filter(|_| may) else {
        return Ok(false);
    };
    let from = if apart { second_monitor(app) } else { Some(monitor(app)) };
    let is_there = from.is_some_and(|from| overlay == stage(&settings, from));
    if !is_there || noble_win::appwindows::is_fullscreen(goal) {
        return Ok(false);
    }
    if apart {
        lock(&app.state::<AppState>().runtime).companion.put_down(arrival, Instant::now());
        // The window there has to know how it arrives before the settings say that it lives there.
        tell_all(app, "companion:here", place(app));
        sync::update(app, |store| {
            store.patch(json!({ "companion": { "second": { "monitor": to } } })).map(|_| ())
        })?;
        return Ok(true);
    }
    if by_hand && settings.companion.monitor as usize != to {
        // Where the user puts it down, it is at home. Known before it arrives, or it would be sent back.
        sync::update(app, |store| store.patch(json!({ "companion": { "monitor": to } })).map(|_| ()))?;
    }
    arrive(app, to, arrival);
    Ok(true)
}

/// Shows an animal on another monitor while it is carried over the border. `None` ends that.
pub fn carry(app: &AppHandle, overlay: &str, to: usize, at: Option<Spot>) {
    let settings = app.state::<AppState>().settings();
    if has_animal(app, &settings, overlay) {
        // The other monitor may have no den, and in the hand the animal is in front of everything.
        let _ = app.emit_to(label(to), "companion:carry", at);
    }
}

/// Nothing but a game gets it out of bed.
pub fn nap(app: &AppHandle, overlay: &str, on: bool) {
    let settings = app.state::<AppState>().settings();
    if overlay == stage(&settings, monitor(app)) {
        lock(&app.state::<AppState>().runtime).companion.nap(on);
    }
}

pub fn play(app: &AppHandle, act: Act) -> Result<()> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    if !enabled(&settings, ModuleId::Companion) {
        return Err(AppError::msg("the companion is switched off"));
    }
    let overlay = stage(&settings, monitor(app));
    if lock(&state.runtime).resting.get(&overlay) == Some(&true) {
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
            ready: (0..3).map(label).collect(),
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
        animal.ready.insert(label(0));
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
    fn awake_it_goes_on_beside_a_game_and_comes_home() {
        let now = Instant::now();
        let mut awake = settings(0, false);
        awake.companion.awake = true;
        let game = [true, false, false];
        let mut animal = animal(0);
        assert_eq!(animal.decide(&awake, &FREE, Some(2), now), Step::Stay);
        assert_eq!(animal.decide(&awake, &game, None, now), Step::Move(1));
        animal.arrive(1, Arrival::through(Side::Left), now);
        assert_eq!(animal.decide(&awake, &game, Some(2), now + FOLLOW), Step::Stay);
        assert_eq!(animal.decide(&awake, &[true, true, false], None, now), Step::Move(2));
        assert_eq!(animal.decide(&awake, &[true; 3], None, now), Step::Stay, "no place is better");
        assert_eq!(animal.decide(&awake, &FREE, None, now), Step::Ask(0));
    }

    #[test]
    fn it_comes_home_after_a_game_also_when_it_may_be_anywhere() {
        let now = Instant::now();
        let mut awake = settings(0, true);
        let game = [true, false, false];
        let mut visitor = animal(0);
        assert_eq!(visitor.decide(&awake, &game, None, now), Step::Move(1));
        visitor.arrive(1, Arrival::through(Side::Left), now);
        assert_eq!(visitor.decide(&awake, &FREE, None, now), Step::Stay, "nobody has asked for that");

        awake.companion.awake = true;
        assert_eq!(visitor.decide(&awake, &game, None, now), Step::Stay);
        assert_eq!(visitor.decide(&awake, &FREE, None, now), Step::Ask(0));
        visitor.arrive(0, Arrival::through(Side::Right), now);
        assert_eq!(visitor.decide(&awake, &FREE, None, now), Step::Stay);

        // One that follows the mouse goes where that is, also when it was there during the game.
        awake.appearance.companion.behavior = CompanionBehavior::FollowMouse;
        let mut follower = animal(0);
        assert_eq!(follower.decide(&awake, &game, Some(0), now), Step::Move(1));
        follower.arrive(1, Arrival::through(Side::Left), now);
        let later = now + FOLLOW;
        assert_eq!(follower.decide(&awake, &game, Some(0), later), Step::Stay);
        assert_eq!(follower.decide(&awake, &FREE, Some(0), later), Step::Ask(0));
    }

    #[test]
    fn a_game_that_ends_does_not_wake_it() {
        let now = Instant::now();
        let game = [true, false, false];
        for everywhere in [false, true] {
            let mut awake = settings(0, everywhere);
            awake.companion.awake = true;
            let mut animal = animal(0);
            assert_eq!(animal.decide(&awake, &game, None, now), Step::Move(1));
            animal.arrive(1, Arrival::through(Side::Left), now);
            assert_eq!(animal.decide(&awake, &game, None, now), Step::Stay);
            animal.napping = true;
            assert_eq!(animal.decide(&awake, &FREE, None, now), Step::Stay);
            awake.companion.monitor = 2;
            assert_eq!(animal.decide(&awake, &FREE, None, now), Step::Ask(2), "the user wants it there");
        }
    }

    #[test]
    fn it_can_be_put_to_bed_on_its_way_home() {
        let now = Instant::now();
        for everywhere in [false, true] {
            let mut awake = settings(0, everywhere);
            awake.companion.awake = true;
            let mut animal = animal(1);
            animal.home = Some(0);
            assert_eq!(animal.decide(&awake, &[true, false, false], None, now), Step::Stay);
            assert_eq!(animal.decide(&awake, &FREE, None, now), Step::Ask(0));
            animal.nap(true);
            assert_eq!(animal.decide(&awake, &FREE, None, now), Step::Ask(1), "it stops");
            assert_eq!(animal.decide(&awake, &FREE, None, now + PATIENCE), Step::Stay);
        }
    }

    #[test]
    fn a_guest_waits_until_the_game_at_home_is_over() {
        let now = Instant::now();
        let mut guest = animal(1);
        guest.home = Some(0);
        assert_eq!(guest.decide(&settings(0, false), &[true, false, false], None, now), Step::Stay);
        assert_eq!(guest.decide(&settings(0, false), &FREE, None, now), Step::Ask(0));
    }

    #[test]
    fn behind_the_windows_it_walks_as_soon_as_its_den_is_loaded() {
        let now = Instant::now();
        let mut behind = settings(1, false);
        behind.companion.behind = true;
        assert_eq!(
            animal(0).decide(&behind, &FREE, None, now),
            Step::Move(1),
            "only the overlays are there"
        );
        let mut animal = animal(0);
        animal.ready.insert("den-0".into());
        assert_eq!(animal.decide(&behind, &FREE, None, now), Step::Ask(1));
        assert!(needs_den(&behind, 1, 3) && !needs_den(&behind, 0, 3) && !needs_den(&settings(1, false), 1, 3));
        behind.companion.everywhere = true;
        assert!(needs_den(&behind, 0, 3));
        behind.modules.insert(ModuleId::Companion, false);
        assert!(!needs_den(&behind, 0, 3));
        assert!(is_stage("den-2") && is_stage("overlay-0") && !is_stage("desk-0"));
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

    /// Enabled, apart, monitor.
    fn second(enabled: bool, apart: bool, monitor: u32) -> Settings {
        let mut settings = settings(0, false);
        let second = &mut settings.companion.second;
        (second.enabled, second.apart, second.monitor) = (enabled, apart, monitor);
        settings
    }

    #[test]
    fn the_second_one_is_with_the_first_or_at_home() {
        // The same table as in ui/src/views/overlay/homes.test.ts: settings, monitors, first at, guest, second at.
        let table = [
            ((false, false, 1), 2, 0, false, None),
            ((false, true, 1), 2, 0, false, None),
            ((true, false, 1), 2, 0, false, Some(0)),
            ((true, false, 0), 3, 2, false, Some(2)),
            ((true, true, 1), 2, 0, false, Some(1)),
            ((true, true, 1), 2, 1, false, Some(1)),
            ((true, true, 1), 1, 0, false, Some(0)),
            ((true, true, 1), 2, 0, true, Some(0)),
            ((true, true, 7), 3, 2, false, Some(2)),
            ((true, false, 1), 2, 0, true, Some(0)),
        ];
        for ((enabled, apart, monitor), monitors, at, guest, expected) in table {
            let settings = second(enabled, apart, monitor);
            assert_eq!(
                second_at(&settings, monitors, at, guest),
                expected,
                "{enabled} {apart} {monitor}, {monitors} monitors, first at {at}, {guest}"
            );
        }
    }

    #[test]
    fn a_second_one_apart_needs_its_own_windows() {
        let needs =
            |settings: &Settings, of: fn(&Settings, usize, usize) -> bool| (0..3).filter(|i| of(settings, *i, 3)).collect::<Vec<_>>();
        assert_eq!(needs(&second(true, false, 2), needs_overlay), [0]);
        let mut apart = second(true, true, 2);
        assert_eq!(needs(&apart, needs_overlay), [0, 2]);
        assert_eq!(needs(&apart, needs_den), [0usize; 0]);
        apart.companion.behind = true;
        assert_eq!(needs(&apart, needs_den), [0, 2]);
        assert_eq!(needs(&second(true, true, 9), needs_overlay), [0], "that monitor is not connected");
        apart.modules.insert(ModuleId::Companion, false);
        assert_eq!(needs(&apart, needs_overlay), [0]);
        assert_eq!(needs(&apart, needs_den), [0usize; 0]);
    }

    #[test]
    fn a_second_one_apart_leaves_its_screen_to_a_game_like_the_first() {
        let mut settings = second(true, true, 1);
        let game = [false, true];
        assert!(!is_guest(&settings, &game, 0), "it rests, as the first one would");
        settings.companion.awake = true;
        assert!(is_guest(&settings, &game, 0));
        assert!(!is_guest(&settings, &[false, false], 0), "the game is over");
        assert!(
            !is_guest(&settings, &[true, true], 0) && !is_guest(&settings, &game, 1),
            "nobody would see it there"
        );
        assert!(
            !is_guest(&settings, &[false], 0) && !is_guest(&settings, &[], 0),
            "its monitor is gone"
        );
        settings.companion.awake = false;
        settings.companion.everywhere = true;
        assert!(is_guest(&settings, &game, 0));
        settings.companion.second.apart = false;
        assert!(!is_guest(&settings, &game, 0), "it is with the first one anyway");
    }

    #[test]
    fn a_guest_walks_home_after_the_game() {
        let now = Instant::now();
        let mut settings = second(true, true, 1);
        settings.companion.awake = true;
        let (game, free) = ([false, true, false], [false; 3]);
        let guest = || {
            let mut animal = animal(0);
            assert_eq!(animal.host(&settings, &game, now), Step::Move(0));
            assert_eq!(animal.host(&settings, &game, now), Step::Stay);
            animal
        };

        let mut walks = guest();
        assert_eq!(walks.host(&settings, &free, now), Step::Ask(1));
        assert_eq!(
            (walks.host(&settings, &free, now), walks.guest),
            (Step::Stay, true),
            "it is on the way"
        );
        walks.put_down(Arrival::through(Side::Left), now);
        assert_eq!((walks.host(&settings, &free, now), walks.guest), (Step::Stay, false));

        let mut called_back = guest();
        assert_eq!(called_back.host(&settings, &free, now), Step::Ask(1));
        assert_eq!(called_back.host(&settings, &game, now), Step::Ask(0), "back in the game");
        assert_eq!(called_back.host(&settings, &game, now), Step::Stay);
        assert_eq!(called_back.host(&settings, &free, now), Step::Ask(1), "asked anew");
        assert_eq!(
            (called_back.host(&settings, &free, now + PATIENCE), called_back.guest),
            (Step::Move(1), false)
        );

        let mut moves = guest();
        assert_eq!(moves.host(&settings, &free, now), Step::Ask(1));
        let mut elsewhere = settings.clone();
        elsewhere.companion.second.monitor = 2;
        assert_eq!(moves.host(&elsewhere, &free, now), Step::Ask(2), "the user wants it there");

        let mut sleeps = guest();
        sleeps.nap(true);
        assert_eq!((sleeps.host(&settings, &free, now), sleeps.guest), (Step::Stay, true));
        sleeps.nap(false);
        assert_eq!(sleeps.host(&settings, &free, now), Step::Ask(1));

        // Nobody would see it walk.
        for hidden in [[true, false, false], [true, true, false]] {
            assert_eq!(guest().host(&settings, &hidden, now), Step::Move(1), "{hidden:?}");
        }
        let mut reloads = guest();
        reloads.ready.clear();
        assert_eq!(reloads.host(&settings, &free, now), Step::Move(1));
        settings.companion.second.apart = false;
        let mut together = animal(0);
        together.guest = true;
        assert_eq!((together.host(&settings, &free, now), together.guest), (Step::Move(0), false));
    }

    #[test]
    fn an_arrival_may_be_silent_about_who_it_is() {
        let arrival: Arrival = serde_json::from_value(json!({ "side": "left" })).unwrap();
        assert_eq!(arrival, Arrival::through(Side::Left));
        let arrival: Arrival = serde_json::from_value(json!({ "side": "hand", "x": 4, "y": 5, "who": "second" })).unwrap();
        assert_eq!((arrival.who, arrival.x), (Who::Second, 4.0));
        let spot: Spot = serde_json::from_value(json!({ "x": 1, "y": 2 })).unwrap();
        assert_eq!(spot.who, Who::First);
    }

    #[test]
    fn only_some_settings_decide_about_windows() {
        let before = settings(0, false);
        let differs = |change: &dyn Fn(&mut Settings)| {
            let mut after = before.clone();
            change(&mut after);
            placement(&before) != placement(&after)
        };
        assert!(!differs(&|s| s.companion.second.look.name = "Tom".into()));
        assert!(!differs(&|s| s.companion.climb = false) && !differs(&|s| s.companion.second.apart = true));
        assert!(differs(&|s| s.companion.monitor = 1) && differs(&|s| s.companion.everywhere = true));
        assert!(differs(&|s| s.companion.behind = true) && differs(&|s| s.companion.second.monitor = 2));
        assert!(differs(&|s| (s.companion.second.enabled, s.companion.second.apart) = (true, true)));
    }

    #[test]
    fn it_climbs_unless_all_sleep() {
        let mut settings = settings(0, false);
        assert!(climbs(&settings));
        settings.appearance.companion.behavior = CompanionBehavior::Sleep;
        assert!(!climbs(&settings));
        settings.companion.second.enabled = true;
        assert!(climbs(&settings), "the second one is awake");
        settings.companion.behind = true;
        assert!(!climbs(&settings));
        (settings.companion.behind, settings.companion.climb) = (false, false);
        assert!(!climbs(&settings));
        settings.companion.climb = true;
        settings.modules.insert(ModuleId::Companion, false);
        assert!(!climbs(&settings));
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
