//! The focus timer: work and break phases that follow each other.
//!
//! The timer only knows the wall clock, because it has to survive restarts of the app. It
//! therefore deals with clocks that are set back and with a PC that slept through a phase.

use crate::model::{FocusMode, FocusSettings};
use crate::sanitize::sanitize_focus;
use serde::{Deserialize, Serialize};

const MINUTE_MS: i64 = 60_000;
/// The longest phase [`sanitize_focus`] allows.
const MAX_PHASE_MS: i64 = 480 * MINUTE_MS;
/// A phase that ended longer ago was slept through or happened while the app was closed.
const MISSED_AFTER_MS: i64 = 5 * MINUTE_MS;
const MAX_LABEL: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum FocusPhase {
    #[default]
    Idle,
    Work,
    Break,
    LongBreak,
}

/// What the UI shows. Mirror of `FocusState` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusState {
    pub mode: FocusMode,
    pub phase: FocusPhase,
    pub running: bool,
    /// Unix time in ms, 0 while the timer does not run.
    pub ends_at: i64,
    pub remaining_ms: i64,
    pub total_ms: i64,
    pub round: u32,
    pub rounds: u32,
    pub completed_today: u32,
    pub label: String,
}

/// Returned by [`FocusTimer::tick`] when a phase is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseChange {
    pub from: FocusPhase,
    pub to: FocusPhase,
    /// The phase ended while the PC slept or the app was closed. The next one waits for the user
    /// and the work phase does not count as completed.
    pub missed: bool,
}

/// Can be stored as JSON. Pass a stored timer through [`FocusTimer::restore`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FocusTimer {
    settings: FocusSettings,
    mode: FocusMode,
    label: String,
    phase: FocusPhase,
    running: bool,
    /// Valid while the timer runs.
    ends_at: i64,
    /// Valid while the timer is paused.
    remaining_ms: i64,
    total_ms: i64,
    /// Counts work phases from 1 up to the long break.
    round: u32,
    completed_today: u32,
    /// Day `completed_today` belongs to.
    day: i32,
    /// Last time the clock was looked at.
    seen_at: i64,
}

impl FocusTimer {
    pub fn new() -> Self {
        Self {
            round: 1,
            ..Self::default()
        }
    }

    /// Repairs a timer that was read from a file.
    pub fn restore(mut self) -> Self {
        sanitize_focus(&mut self.settings);
        self.label = clean_label(&self.label);
        self.running &= self.phase != FocusPhase::Idle;
        self.total_ms = self.total_ms.clamp(0, MAX_PHASE_MS);
        self.remaining_ms = self.remaining_ms.clamp(0, self.total_ms);
        self.round = self.round.clamp(1, self.rounds());
        self
    }

    /// Uses changed lengths from the next phase on.
    pub fn configure(&mut self, settings: &FocusSettings) {
        self.settings = settings.clone();
        sanitize_focus(&mut self.settings);
        self.round = self.round.clamp(1, self.rounds());
    }

    /// Tells the timer the local day, as any number that changes at midnight. A new day starts
    /// counting completed phases from zero.
    pub fn set_day(&mut self, day: i32) {
        if self.day != day {
            self.day = day;
            self.completed_today = 0;
        }
    }

    /// Starts with a work phase, no matter what ran before.
    pub fn start(&mut self, mode: FocusMode, label: &str, settings: &FocusSettings, now_ms: i64) {
        self.mode = mode;
        self.label = clean_label(label);
        self.round = 1;
        self.configure(settings);
        self.enter(FocusPhase::Work, now_ms);
    }

    /// Pauses or continues. An idle timer starts again with the last mode and label.
    pub fn toggle(&mut self, now_ms: i64) {
        self.follow_clock(now_ms);
        if self.phase == FocusPhase::Idle {
            self.enter(FocusPhase::Work, now_ms);
        } else if self.running {
            self.remaining_ms = self.remaining(now_ms);
            self.running = false;
        } else {
            self.ends_at = now_ms.saturating_add(self.remaining_ms);
            self.running = true;
        }
    }

    /// Starts the next phase now. A skipped work phase does not count as completed.
    pub fn skip(&mut self, now_ms: i64) {
        if self.phase != FocusPhase::Idle {
            self.advance(now_ms);
        }
    }

    pub fn stop(&mut self) {
        self.phase = FocusPhase::Idle;
        self.running = false;
        self.remaining_ms = 0;
        self.total_ms = 0;
        self.round = 1;
    }

    /// Moves on when the current phase is over. Call it about once a second.
    ///
    /// The next phase starts now and not when the last one ended, so a night in standby is one
    /// change and not twenty.
    pub fn tick(&mut self, now_ms: i64) -> Option<PhaseChange> {
        self.follow_clock(now_ms);
        if !self.running || now_ms < self.ends_at {
            return None;
        }
        let missed = now_ms.saturating_sub(self.ends_at) > MISSED_AFTER_MS;
        let from = self.phase;
        if from == FocusPhase::Work && !missed {
            self.completed_today = self.completed_today.saturating_add(1);
        }
        self.advance(now_ms);
        self.running = !missed;
        Some(PhaseChange {
            from,
            to: self.phase,
            missed,
        })
    }

    pub fn state(&self, now_ms: i64) -> FocusState {
        let remaining_ms = self.remaining(now_ms);
        FocusState {
            mode: self.mode,
            phase: self.phase,
            running: self.running,
            ends_at: if self.running { now_ms.saturating_add(remaining_ms) } else { 0 },
            remaining_ms,
            total_ms: self.total_ms,
            round: self.round,
            rounds: self.rounds(),
            completed_today: self.completed_today,
            label: self.label.clone(),
        }
    }

    fn remaining(&self, now_ms: i64) -> i64 {
        if self.running {
            self.ends_at.saturating_sub(now_ms).min(self.total_ms).max(0)
        } else {
            self.remaining_ms
        }
    }

    /// When the clock was set back, the end of the phase moves with it. No phase can end later
    /// than its full length from now, whatever a stored file says.
    fn follow_clock(&mut self, now_ms: i64) {
        let set_back = self.seen_at.saturating_sub(now_ms).max(0);
        self.ends_at = self.ends_at.saturating_sub(set_back).min(now_ms.saturating_add(self.total_ms));
        self.seen_at = now_ms;
    }

    /// Work phases before a long break. A deep phase is long enough to earn one every time.
    fn rounds(&self) -> u32 {
        match self.mode {
            FocusMode::Deep => 1,
            FocusMode::Pomodoro | FocusMode::Sprint => self.settings.rounds,
        }
    }

    fn advance(&mut self, now_ms: i64) {
        let last_round = self.round >= self.rounds();
        let next = match self.phase {
            FocusPhase::Work if last_round && self.mode != FocusMode::Sprint => FocusPhase::LongBreak,
            FocusPhase::Work => FocusPhase::Break,
            FocusPhase::Idle | FocusPhase::Break | FocusPhase::LongBreak => {
                self.round = if last_round { 1 } else { self.round + 1 };
                FocusPhase::Work
            }
        };
        self.enter(next, now_ms);
    }

    fn enter(&mut self, phase: FocusPhase, now_ms: i64) {
        self.phase = phase;
        self.running = true;
        self.total_ms = i64::from(self.minutes(phase)) * MINUTE_MS;
        self.remaining_ms = self.total_ms;
        self.ends_at = now_ms.saturating_add(self.total_ms);
        self.seen_at = now_ms;
    }

    fn minutes(&self, phase: FocusPhase) -> u32 {
        let settings = &self.settings;
        match (phase, self.mode) {
            (FocusPhase::Idle, _) => 0,
            (FocusPhase::Work, FocusMode::Pomodoro) => settings.work_min,
            (FocusPhase::Work, FocusMode::Sprint) => settings.sprint_min,
            (FocusPhase::Work, FocusMode::Deep) => settings.deep_min,
            (FocusPhase::Break, FocusMode::Sprint) => settings.sprint_break_min,
            (FocusPhase::Break, _) => settings.break_min,
            (FocusPhase::LongBreak, _) => settings.long_break_min,
        }
    }
}

fn clean_label(label: &str) -> String {
    label.trim().chars().filter(|c| !c.is_control()).take(MAX_LABEL).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use FocusPhase::*;

    const T0: i64 = 1_767_225_600_000;
    const MIN: i64 = MINUTE_MS;

    fn started(mode: FocusMode) -> FocusTimer {
        let mut timer = FocusTimer::new();
        timer.start(mode, "Schreiben", &FocusSettings::default(), T0);
        timer
    }

    fn change(from: FocusPhase, to: FocusPhase) -> Option<PhaseChange> {
        Some(PhaseChange { from, to, missed: false })
    }

    /// Lets phases run out on time and lists phase, round and minutes of each following one.
    fn run(timer: &mut FocusTimer, phases: usize) -> Vec<(FocusPhase, u32, i64)> {
        let mut now = T0;
        (0..phases)
            .map(|_| {
                now += timer.state(now).remaining_ms;
                assert!(timer.tick(now - 1).is_none());
                assert!(timer.tick(now).is_some());
                let state = timer.state(now);
                (state.phase, state.round, state.total_ms / MIN)
            })
            .collect()
    }

    #[test]
    fn idle_at_first() {
        let mut timer = FocusTimer::new();
        assert_eq!(timer.tick(T0), None);
        timer.skip(T0);
        let state = timer.state(T0);
        assert_eq!((state.phase, state.running, state.ends_at, state.remaining_ms), (Idle, false, 0, 0));
        assert_eq!((state.round, state.rounds), (1, 4));
    }

    #[test]
    fn json_matches_types_ts() {
        let state = started(FocusMode::Pomodoro).state(T0 + 1000);
        assert_eq!(
            serde_json::to_value(state).unwrap(),
            json!({
                "mode": "pomodoro", "phase": "work", "running": true, "endsAt": T0 + 25 * MIN,
                "remainingMs": 25 * MIN - 1000, "totalMs": 25 * MIN, "round": 1, "rounds": 4,
                "completedToday": 0, "label": "Schreiben",
            })
        );
        assert_eq!(serde_json::to_value(LongBreak).unwrap(), "longBreak");
    }

    #[test]
    fn pomodoro_cycle() {
        let mut timer = started(FocusMode::Pomodoro);
        let expected = [
            (Break, 1, 5),
            (Work, 2, 25),
            (Break, 2, 5),
            (Work, 3, 25),
            (Break, 3, 5),
            (Work, 4, 25),
            (LongBreak, 4, 15),
            (Work, 1, 25),
        ];
        assert_eq!(run(&mut timer, 8), expected);
        assert_eq!(timer.state(T0).completed_today, 4);
    }

    #[test]
    fn sprints_have_short_breaks_only() {
        let phases = run(&mut started(FocusMode::Sprint), 10);
        assert!(phases.iter().all(|(phase, ..)| *phase != LongBreak));
        assert_eq!(phases[..2], [(Break, 1, 3), (Work, 2, 10)]);
        assert_eq!(phases[7], (Work, 1, 10));
    }

    #[test]
    fn deep_work_earns_a_long_break_every_time() {
        assert_eq!(
            run(&mut started(FocusMode::Deep), 3),
            [(LongBreak, 1, 15), (Work, 1, 90), (LongBreak, 1, 15)]
        );
    }

    #[test]
    fn pause_keeps_the_remaining_time() {
        let mut timer = started(FocusMode::Pomodoro);
        timer.toggle(T0 + 10 * MIN);
        let state = timer.state(T0 + 500 * MIN);
        assert_eq!((state.running, state.remaining_ms, state.ends_at), (false, 15 * MIN, 0));
        assert_eq!(timer.tick(T0 + 500 * MIN), None);

        timer.toggle(T0 + 500 * MIN);
        assert_eq!(timer.state(T0 + 501 * MIN).remaining_ms, 14 * MIN);
        assert_eq!(timer.tick(T0 + 515 * MIN), change(Work, Break));
    }

    #[test]
    fn toggle_restarts_an_idle_timer() {
        let mut timer = started(FocusMode::Sprint);
        timer.stop();
        assert_eq!(
            (timer.state(T0).phase, timer.state(T0).total_ms, timer.state(T0).running),
            (Idle, 0, false)
        );
        timer.toggle(T0 + MIN);
        let state = timer.state(T0 + MIN);
        assert_eq!((state.phase, state.mode, state.remaining_ms), (Work, FocusMode::Sprint, 10 * MIN));
        assert_eq!(state.label, "Schreiben");
    }

    #[test]
    fn skipping_does_not_count() {
        let mut timer = started(FocusMode::Pomodoro);
        timer.toggle(T0 + MIN);
        timer.skip(T0 + 2 * MIN);
        let state = timer.state(T0 + 2 * MIN);
        assert_eq!(
            (state.phase, state.running, state.remaining_ms, state.completed_today),
            (Break, true, 5 * MIN, 0)
        );
        timer.skip(T0 + 3 * MIN);
        assert_eq!((timer.state(T0).phase, timer.state(T0).round), (Work, 2));
    }

    #[test]
    fn a_slightly_late_tick_is_normal() {
        let mut timer = started(FocusMode::Pomodoro);
        let now = T0 + 25 * MIN + 1500;
        assert_eq!(timer.tick(now), change(Work, Break));
        assert_eq!(timer.state(now).remaining_ms, 5 * MIN, "the break is not cut short");
        assert_eq!(timer.state(now).completed_today, 1);
    }

    #[test]
    fn a_night_in_standby_is_one_change() {
        let mut timer = started(FocusMode::Pomodoro);
        let morning = T0 + 9 * 60 * MIN;
        let expected = PhaseChange {
            from: Work,
            to: Break,
            missed: true,
        };
        assert_eq!(timer.tick(morning), Some(expected));
        assert_eq!(timer.tick(morning + 60 * MIN), None, "the next phase waits");
        let state = timer.state(morning + 60 * MIN);
        assert_eq!((state.running, state.remaining_ms, state.completed_today), (false, 5 * MIN, 0));
        timer.toggle(morning + 60 * MIN);
        assert_eq!(timer.tick(morning + 65 * MIN), change(Break, Work));
    }

    #[test]
    fn standby_within_a_phase_goes_on() {
        let mut timer = started(FocusMode::Deep);
        timer.tick(T0 + MIN);
        assert_eq!(timer.tick(T0 + 60 * MIN), None);
        assert_eq!(timer.state(T0 + 60 * MIN).remaining_ms, 30 * MIN);
    }

    #[test]
    fn a_clock_set_back_does_not_make_the_phase_longer() {
        let mut timer = started(FocusMode::Pomodoro);
        timer.tick(T0 + 10 * MIN);
        let earlier = T0 - 100 * 60 * MIN;
        assert_eq!(timer.tick(earlier), None);
        assert_eq!(timer.state(earlier).remaining_ms, 15 * MIN);
        assert_eq!(timer.tick(earlier + 15 * MIN), change(Work, Break));
    }

    #[test]
    fn a_clock_set_back_while_paused_changes_nothing() {
        let mut timer = started(FocusMode::Pomodoro);
        timer.toggle(T0 + 10 * MIN);
        timer.toggle(T0 - 60 * MIN);
        assert_eq!(timer.state(T0 - 60 * MIN).remaining_ms, 15 * MIN);
    }

    #[test]
    fn a_new_day_counts_from_zero() {
        let mut timer = started(FocusMode::Pomodoro);
        timer.set_day(100);
        timer.tick(T0 + 25 * MIN);
        timer.set_day(100);
        assert_eq!(timer.state(T0).completed_today, 1);
        timer.set_day(101);
        assert_eq!(timer.state(T0).completed_today, 0);
        assert_eq!(timer.state(T0).phase, Break, "the running phase goes on over midnight");
    }

    #[test]
    fn changed_lengths_apply_from_the_next_phase_on() {
        let mut timer = started(FocusMode::Pomodoro);
        timer.configure(&FocusSettings {
            work_min: 0,
            break_min: 7,
            rounds: 2,
            ..Default::default()
        });
        assert_eq!(timer.state(T0).total_ms, 25 * MIN);
        assert_eq!(run(&mut timer, 3), [(Break, 1, 7), (Work, 2, 1), (LongBreak, 2, 15)]);
    }

    #[test]
    fn fewer_rounds_than_already_done() {
        let mut timer = started(FocusMode::Pomodoro);
        run(&mut timer, 4);
        timer.configure(&FocusSettings {
            rounds: 1,
            ..Default::default()
        });
        let state = timer.state(T0);
        assert_eq!((state.round, state.rounds), (1, 1));
    }

    #[test]
    fn labels_are_cleaned() {
        let mut timer = FocusTimer::new();
        timer.start(
            FocusMode::Deep,
            &format!("  a\nb{} ", "ü".repeat(200)),
            &FocusSettings::default(),
            T0,
        );
        let label = timer.state(T0).label;
        assert!(label.starts_with("abü"));
        assert_eq!(label.chars().count(), MAX_LABEL);
    }

    #[test]
    fn survives_a_restart() {
        let mut timer = started(FocusMode::Pomodoro);
        timer.set_day(7);
        let json = serde_json::to_string(&timer).unwrap();
        let restored = serde_json::from_str::<FocusTimer>(&json).unwrap().restore();
        assert_eq!(restored, timer);
        assert_eq!(restored.state(T0 + MIN).remaining_ms, 24 * MIN);
    }

    #[test]
    fn hostile_files_are_repaired() {
        for file in [
            json!({}),
            json!({"phase": "idle", "running": true, "endsAt": 5}),
            json!({"phase": "work", "running": true, "endsAt": i64::MAX, "totalMs": i64::MAX, "round": 0}),
            json!({"phase": "work", "running": true, "endsAt": i64::MIN, "totalMs": -5, "seenAt": i64::MAX}),
            json!({"phase": "break", "remainingMs": i64::MAX, "totalMs": 60_000, "round": u32::MAX, "completedToday": u32::MAX}),
            json!({"phase": "work", "running": true, "settings": {"workMin": 0, "breakMin": 0, "rounds": 0}, "seenAt": i64::MIN}),
        ] {
            let raw: FocusTimer = serde_json::from_value(file.clone()).unwrap();
            raw.state(T0);
            let mut timer = raw.restore();
            for now in [T0, T0 + 1000, 0, i64::MAX, T0] {
                timer.tick(now);
                let state = timer.state(now);
                assert!((0..=MAX_PHASE_MS).contains(&state.total_ms), "{file}");
                assert!((0..=state.total_ms).contains(&state.remaining_ms), "{file}");
                assert!((1..=state.rounds).contains(&state.round), "{file}");
                assert!(!state.running || state.phase != Idle, "{file}");
            }
            timer.skip(T0);
            timer.toggle(T0);
        }
    }
}
