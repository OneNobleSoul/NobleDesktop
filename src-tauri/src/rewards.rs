//! Treats for focus, water and habits, kept in `rewards.json`.

use std::path::Path;
use std::sync::Mutex;

use noble_core::model::ModuleId;
use noble_core::rewards::{fresh, Rewards, Unlock, UNLOCKS};
use noble_core::store::{read_with, write_atomic};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use time::Date;

use crate::log::log;
use crate::state::{lock, now_local, AppState, Paths};
use crate::windows::enabled;

/// Payload of the `rewards` event.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardsState {
    pub total: u32,
    pub unlocks: &'static [Unlock],
    /// Only in the event: new treats, and ids of what they have brought.
    pub gained: u32,
    pub fresh: Vec<&'static str>,
}

impl RewardsState {
    fn new(before: u32, total: u32) -> Self {
        Self {
            total,
            unlocks: &UNLOCKS,
            gained: total - before,
            fresh: fresh(before, total),
        }
    }
}

pub fn open(paths: &Paths) -> Rewards {
    let read = |bytes: &[u8]| serde_json::from_slice::<Rewards>(bytes).ok();
    read_with(&paths.rewards_file(), read).value.unwrap_or_default().repaired()
}

pub fn state(app: &AppHandle) -> RewardsState {
    let total = lock(&app.state::<AppState>().rewards).total;
    RewardsState::new(total, total)
}

/// A phase of work came to its end.
pub fn focus_done(app: &AppHandle, minutes: u32) {
    earn(app, |rewards, today| rewards.focus(&today.to_string(), minutes));
}

/// A habit was saved. Looks at today and yesterday, for those who tick off in the morning.
pub fn habits_changed(app: &AppHandle) {
    let habits = lock(&app.state::<AppState>().items.habits).list().to_vec();
    earn(app, |rewards, today| rewards.habits(&last_days(today), &habits));
}

fn last_days(today: Date) -> Vec<String> {
    [Some(today), today.previous_day()]
        .into_iter()
        .flatten()
        .map(|day| day.to_string())
        .collect()
}

fn earn(app: &AppHandle, change: impl FnOnce(&mut Rewards, Date) -> u32) {
    let state = app.state::<AppState>();
    let settings = state.settings();
    if !settings.companion.rewards || !enabled(&settings, ModuleId::Companion) {
        return;
    }
    let today = now_local().date();
    let earned = add(&state.rewards, &state.paths.rewards_file(), |rewards| change(rewards, today));
    if let Some(earned) = earned {
        let _ = app.emit("rewards", earned);
    }
}

/// Answers only when there are new treats. Minutes that are not enough for one are saved as well.
fn add(rewards: &Mutex<Rewards>, file: &Path, change: impl FnOnce(&mut Rewards) -> u32) -> Option<RewardsState> {
    // Held while writing, so that an older file never comes last.
    let mut rewards = lock(rewards);
    let before = rewards.clone();
    let gained = change(&mut rewards);
    if *rewards != before {
        let json = serde_json::to_vec(&*rewards).unwrap_or_default();
        if let Err(error) = write_atomic(file, &json) {
            log!("treats not saved: {error}");
        }
    }
    (gained > 0).then(|| RewardsState::new(before.total, rewards.total))
}

#[cfg(test)]
mod tests {
    use super::*;
    use noble_core::model::Habit;
    use serde_json::json;
    use time::macros::date;

    const TODAY: &str = "2027-01-02";

    fn folder(name: &str) -> Paths {
        let data = std::env::temp_dir().join(format!("nobledesktop-rewards-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        Paths { data }
    }

    #[test]
    fn what_was_earned_is_there_after_a_start() {
        let paths = folder("start");
        let file = paths.rewards_file();
        let rewards = Mutex::new(open(&paths));
        assert!(add(&rewards, &file, |rewards| rewards.focus(TODAY, 0)).is_none());
        assert!(!file.exists(), "nothing to save");

        assert!(add(&rewards, &file, |rewards| rewards.focus(TODAY, 9)).is_none());
        assert_eq!(open(&paths).days[TODAY].focus_min, 9, "minutes without a treat are kept");

        let earned = add(&rewards, &file, |rewards| rewards.focus(TODAY, 41)).unwrap();
        assert_eq!(
            serde_json::to_value(&earned).unwrap(),
            json!({ "total": 5, "gained": 5, "fresh": ["beret"], "unlocks": UNLOCKS })
        );
        assert_eq!(open(&paths), *lock(&rewards));

        std::fs::write(&file, b"{ broken").unwrap();
        assert_eq!(open(&paths).days[TODAY].focus_min, 9, "the copy from before");
        std::fs::remove_dir_all(paths.data).unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_written_takes_nothing_away() {
        let rewards = Mutex::new(Rewards::default());
        let file = std::env::temp_dir()
            .join("nobledesktop-no-such-folder")
            .join("deep")
            .join("rewards.json");
        let earned = add(&rewards, &file, |rewards| rewards.focus(TODAY, 25)).unwrap();
        assert_eq!((earned.total, lock(&rewards).total), (2, 2));
    }

    #[test]
    fn a_habit_may_be_ticked_off_the_day_after() {
        assert_eq!(last_days(date!(2027 - 01 - 01)), ["2027-01-01", "2026-12-31"]);
        let log = ["2026-12-30", "2026-12-31", "2027-01-01"].map(|day| (day.to_owned(), 1));
        let habit = Habit {
            id: "h1".into(),
            goal: 1,
            log: log.into(),
            ..Habit::default()
        };
        let mut rewards = Rewards::default();
        assert_eq!(rewards.habits(&last_days(date!(2027 - 01 - 01)), &[habit]), 2);
    }
}
