//! Notices that a game runs, counts how long, and reminds of a break. It only reads the list of running
//! programs, never anything of the game itself.

pub mod profile;
pub mod volumes;

use std::time::{Duration, Instant};

use noble_core::games::{self, BreakTimer, Game, PlayedDay, Playtime};
use noble_core::model::{ModuleId, Settings};
use noble_core::store::{read_with, renew_backup, write_atomic};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use time::Duration as Days;

use crate::error::Result;
use crate::log::log;
use crate::state::{lock, now_local, now_ms, AppState, Paths};
use crate::windows::enabled;
use crate::{companion, services, tray};

const STEP: Duration = Duration::from_secs(5);
/// Playtime is saved, and told to the windows, this often.
const SAVE: Duration = Duration::from_secs(60);
/// Playtime is kept for this many days.
const DAYS: i64 = 90;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Running {
    #[serde(flatten)]
    pub game: Game,
    /// Unix milliseconds.
    pub since: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GamesState {
    pub running: Option<Running>,
    /// Key of the profile in force.
    pub profile: Option<String>,
    /// What is recognized without any setting.
    pub known: Vec<Game>,
    /// The last 90 days with games, the oldest first.
    pub days: Vec<PlayedDay>,
}

pub fn open(paths: &Paths) -> Playtime {
    let read = |bytes: &[u8]| serde_json::from_slice::<Playtime>(bytes).ok();
    read_with(&paths.playtime_file(), read).value.unwrap_or_default().repaired()
}

pub fn running(app: &AppHandle) -> Option<Running> {
    lock(&app.state::<AppState>().runtime).game.clone()
}

fn first_day() -> String {
    (now_local().date() - Days::days(DAYS - 1)).to_string()
}

pub fn state(app: &AppHandle) -> GamesState {
    let state = app.state::<AppState>();
    let (running, profile) = {
        let runtime = lock(&state.runtime);
        (runtime.game.clone(), runtime.profile.as_ref().map(|profile| profile.game.clone()))
    };
    let days = lock(&state.playtime).since(&first_day());
    GamesState {
        running,
        profile,
        known: games::known(),
        days,
    }
}

/// Programs with a window, to pick a game from that is not known yet.
pub fn programs() -> Vec<String> {
    let mut list: Vec<String> = noble_win::appwindows::list()
        .into_iter()
        .map(|window| window.process.to_lowercase())
        .filter(|name| name.ends_with(".exe") && name != "explorer.exe" && !games::is_known(name))
        .collect();
    list.sort();
    list.dedup();
    list
}

/// Deletes the playtime of all games.
pub fn forget(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    {
        let file = state.paths.playtime_file();
        let mut playtime = lock(&state.playtime);
        write_atomic(&file, b"{}")?;
        // No copy of it stays behind, and no damaged version either.
        renew_backup(&file);
        let _ = std::fs::remove_file(file.with_extension("json.corrupt"));
        *playtime = Playtime::default();
    }
    tell(app);
    Ok(())
}

fn tell(app: &AppHandle) {
    let _ = app.emit("games", state(app));
}

fn save(app: &AppHandle) {
    let state = app.state::<AppState>();
    // Held while writing, so that a file from before `forget` does not come after it.
    let mut playtime = lock(&state.playtime);
    playtime.keep_from(&first_day());
    let json = serde_json::to_vec(&*playtime).unwrap_or_default();
    if let Err(error) = write_atomic(&state.paths.playtime_file(), &json) {
        log!("playtime not saved: {error}");
    }
}

pub fn start(app: &AppHandle) {
    // Old days go even when no game is played any more.
    if app.state::<AppState>().paths.playtime_file().exists() {
        save(app);
    }
    let mut watch = Watch::default();
    services::every(app, "games", move |app| {
        watch.step(app);
        STEP
    });
}

#[derive(Default)]
struct Watch {
    last: Option<Instant>,
    saved: Option<Instant>,
    breaks: BreakTimer,
}

impl Watch {
    fn step(&mut self, app: &AppHandle) {
        let state = app.state::<AppState>();
        let settings = state.settings();
        let before = running(app);
        let found = enabled(&settings, ModuleId::Games)
            .then(|| {
                games::running(
                    &noble_win::processes::running(),
                    &settings.games,
                    before.as_ref().map(|r| r.game.id.as_str()),
                )
            })
            .flatten();
        let (seconds, gap) = self.passed();
        if let Some(Running { game, .. }) = &before {
            lock(&state.playtime).add(&now_local().date().to_string(), &game.id, seconds);
        }
        self.breaks.pass(gap, false);
        self.breaks.pass(seconds, before.is_some());

        let changed = found != before.as_ref().map(|r| r.game.clone());
        let mut switch = None;
        if changed {
            let profile = found
                .as_ref()
                .and_then(|game| games::profile_for(&settings.games, &game.id))
                .cloned();
            let name = found.as_ref().map(|game| game.name.clone()).unwrap_or_default();
            let mut runtime = lock(&state.runtime);
            runtime.game = found.map(|game| Running { game, since: now_ms() });
            // Together, so that nobody sees a game with the turbo of another one.
            let old = std::mem::replace(&mut runtime.profile, profile.clone());
            switch = Some((old, profile, name));
        }
        let is_due = self.saved.is_none_or(|at| at.elapsed() >= SAVE);
        if changed || before.is_some() && is_due {
            self.saved = Some(Instant::now());
            save(app);
            tell(app);
        }
        match switch {
            Some((old, new, name)) => {
                if old.is_some() {
                    profile::end(app);
                }
                if let Some(new) = new {
                    profile::begin(app, &new, &name);
                }
            }
            None => profile::follow(app),
        }
        self.remind(app, &settings);
    }

    /// Whole seconds since the last step, and those the PC has slept instead.
    fn passed(&mut self) -> (u32, u32) {
        let now = Instant::now();
        let Some(last) = self.last else {
            self.last = Some(now);
            return (0, 0);
        };
        let passed = now.duration_since(last);
        if passed > 4 * STEP {
            self.last = Some(now);
            return (0, u32::try_from(passed.as_secs()).unwrap_or(u32::MAX));
        }
        let whole = Duration::from_secs(passed.as_secs());
        // The rest counts next time.
        self.last = Some(last + whole);
        (passed.as_secs() as u32, 0)
    }

    /// The companion speaks as soon as it is not in the way: on another monitor, or when the game is left.
    fn remind(&mut self, app: &AppHandle, settings: &Settings) {
        let monitor = companion::monitor(app);
        let in_the_way = lock(&app.state::<AppState>().runtime).immersed.get(monitor) == Some(&true);
        if settings.games.break_min == 0 || in_the_way {
            return;
        }
        if let Some(seconds) = self.breaks.due(settings.games.break_min) {
            services::say(app, break_text(seconds, tray::is_german(settings)));
        }
    }
}

fn break_text(seconds: u32, german: bool) -> String {
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    let time = match (hours, minutes) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    };
    if german {
        format!("Du spielst seit {time}. Kurz strecken und was trinken?")
    } else {
        format!("You have been playing for {time}. Time to stretch and drink something?")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reminder_names_the_time() {
        assert!(break_text(7200, true).contains("seit 2 h. "));
        assert!(break_text(7860, false).contains("for 2 h 11 min. "));
        assert!(break_text(45 * 60, true).contains("seit 45 min. "));
    }

    #[test]
    fn seconds_are_not_lost_and_sleep_is_a_break() {
        let mut watch = Watch::default();
        assert_eq!(watch.passed(), (0, 0));
        let start = Instant::now();
        let before = |ms: u64| start.checked_sub(Duration::from_millis(ms));
        // Shortly after the start of the system there is no time before.
        let (Some(short), Some(long)) = (before(5900), before(60_000)) else {
            return;
        };
        watch.last = Some(short);
        assert_eq!(watch.passed(), (5, 0));
        assert!(watch.last.unwrap().elapsed() >= Duration::from_millis(900));
        watch.last = Some(long);
        assert_eq!(watch.passed(), (0, 60));
    }
}
