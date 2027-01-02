//! Treats for focus, water and habits. They add up and bring new things to wear and to play with.
//! Nothing is ever taken away.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::Habit;
use crate::reminders::is_date;
use crate::sanitize::is_id;

/// Something the animal gets with this many treats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Unlock {
    /// Value of `HeadWear`, `NeckWear` or `CompanionToy`.
    pub id: &'static str,
    pub at: u32,
}

pub const UNLOCKS: [Unlock; 7] = [
    Unlock { id: "beret", at: 5 },
    Unlock { id: "tennis", at: 15 },
    Unlock { id: "propeller", at: 30 },
    Unlock { id: "pirate", at: 50 },
    Unlock { id: "mouse", at: 75 },
    Unlock { id: "medal", at: 105 },
    Unlock { id: "graduate", at: 140 },
];

const MINUTES_PER_TREAT: u32 = 10;
/// Most treats of one day for focus and for habits.
const MAX_FOCUS: u32 = 12;
const MAX_HABITS: u32 = 8;
/// Id of the habit of drinking water. Its goal is several times a day, so it counts twice.
const WATER: &str = "water";
const DAY_MINUTES: u32 = 24 * 60;
/// Habits that are remembered for a day. Far more than bring a treat.
const MAX_IDS: usize = 50;
const MAX_DAYS: usize = 90;
const MAX_TOTAL: u32 = 1_000_000;

/// What was done on a day. It tells what has been counted already.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RewardDay {
    pub focus_min: u32,
    /// Ids of the habits that reached their goal.
    pub habits: BTreeSet<String>,
}

impl RewardDay {
    pub fn treats(&self) -> u32 {
        let focus = (self.focus_min / MINUTES_PER_TREAT).min(MAX_FOCUS);
        let habits: u32 = self.habits.iter().map(|id| if id == WATER { 2 } else { 1 }).sum();
        focus + habits.min(MAX_HABITS)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Rewards {
    pub total: u32,
    /// By `YYYY-MM-DD`.
    pub days: BTreeMap<String, RewardDay>,
}

impl Rewards {
    /// Drops what a damaged or changed file may contain.
    pub fn repaired(mut self) -> Self {
        self.total = self.total.min(MAX_TOTAL);
        self.days.retain(|date, day| {
            day.focus_min = day.focus_min.min(DAY_MINUTES);
            day.habits.retain(|id| is_id(id));
            while day.habits.len() > MAX_IDS {
                day.habits.pop_last();
            }
            is_date(date) && *day != RewardDay::default()
        });
        self.forget_old_days();
        self
    }

    /// Returns the number of new treats.
    pub fn focus(&mut self, date: &str, minutes: u32) -> u32 {
        if minutes == 0 {
            return 0;
        }
        self.change(date, |day| day.focus_min = day.focus_min.saturating_add(minutes).min(DAY_MINUTES))
    }

    /// Counts the habits that have reached their goal on one of these days. One that is ticked off once
    /// stays counted. Returns the number of new treats.
    pub fn habits(&mut self, dates: &[String], habits: &[Habit]) -> u32 {
        let mut gained = 0;
        for date in dates {
            let counted = self.days.get(date).map(|day| &day.habits);
            let is_done = |habit: &&Habit| habit.log.get(date).is_some_and(|count| *count >= habit.goal.max(1));
            let is_new = |id: &String| counted.is_none_or(|counted| !counted.contains(id));
            let room = MAX_IDS.saturating_sub(counted.map_or(0, BTreeSet::len));
            let new: Vec<String> = habits
                .iter()
                .filter(is_done)
                .map(|habit| habit.id.clone())
                .filter(is_new)
                .take(room)
                .collect();
            if !new.is_empty() {
                gained += self.change(date, |day| day.habits.extend(new));
            }
        }
        gained
    }

    /// Both together, without counting anything twice.
    pub fn merge(mut self, other: Self) -> Self {
        self.total = self.total.max(other.total);
        for (date, new) in other.days {
            let day = self.days.entry(date).or_default();
            day.focus_min = day.focus_min.max(new.focus_min);
            day.habits.extend(new.habits);
        }
        self.repaired()
    }

    fn change(&mut self, date: &str, change: impl FnOnce(&mut RewardDay)) -> u32 {
        // It would be forgotten at once and count again the next time.
        let is_too_old = self.days.len() >= MAX_DAYS && self.days.keys().next().is_some_and(|first| date < first.as_str());
        if is_too_old {
            return 0;
        }
        let day = self.days.entry(date.to_owned()).or_default();
        let before = day.treats();
        change(day);
        let gained = day.treats().saturating_sub(before).min(MAX_TOTAL.saturating_sub(self.total));
        self.total += gained;
        self.forget_old_days();
        gained
    }

    fn forget_old_days(&mut self) {
        while self.days.len() > MAX_DAYS {
            self.days.pop_first();
        }
    }
}

/// What these new treats have brought.
pub fn fresh(before: u32, after: u32) -> Vec<&'static str> {
    let is_new = |unlock: &&Unlock| before < unlock.at && unlock.at <= after;
    UNLOCKS.iter().filter(is_new).map(|unlock| unlock.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CompanionToy, HeadWear, NeckWear};
    use serde_json::json;

    const TODAY: &str = "2027-01-02";
    const YESTERDAY: &str = "2027-01-01";

    fn dates() -> [String; 2] {
        [TODAY.into(), YESTERDAY.into()]
    }

    fn habit(id: &str, goal: u32, log: &[(&str, u32)]) -> Habit {
        Habit {
            id: id.into(),
            goal,
            log: log.iter().map(|(day, count)| ((*day).to_owned(), *count)).collect(),
            ..Habit::default()
        }
    }

    #[test]
    fn minutes_add_up_before_they_count() {
        let mut rewards = Rewards::default();
        assert_eq!(rewards.focus(TODAY, 0), 0);
        assert!(rewards.days.is_empty(), "a day without anything has no entry");
        assert_eq!(rewards.focus(TODAY, 25), 2);
        assert_eq!(rewards.focus(TODAY, 25), 3);
        assert_eq!(rewards.total, 5);
        assert_eq!(rewards.focus(TODAY, 500), 7, "twelve on a day");
        assert_eq!(rewards.focus(TODAY, u32::MAX), 0);
        assert_eq!((rewards.total, rewards.days[TODAY].focus_min), (12, 1440));
        assert_eq!(rewards.focus("2027-01-03", 10), 1);
    }

    #[test]
    fn a_habit_counts_once_a_day() {
        let mut rewards = Rewards::default();
        let (done, open) = (habit("h1", 1, &[(TODAY, 1)]), habit("h1", 1, &[(TODAY, 0)]));
        assert_eq!(rewards.habits(&dates(), std::slice::from_ref(&open)), 0);
        assert!(rewards.days.is_empty());
        assert_eq!(rewards.habits(&dates(), std::slice::from_ref(&done)), 1);
        assert_eq!(rewards.habits(&dates(), &[open]), 0);
        assert_eq!(rewards.habits(&dates(), &[done]), 0);
        assert_eq!(rewards.total, 1);
    }

    #[test]
    fn water_counts_twice_when_the_goal_is_reached() {
        let mut rewards = Rewards::default();
        assert_eq!(rewards.habits(&dates(), &[habit(WATER, 8, &[(TODAY, 7)])]), 0);
        assert_eq!(rewards.habits(&dates(), &[habit(WATER, 8, &[(TODAY, 8)])]), 2);
        assert_eq!(rewards.habits(&dates(), &[habit(WATER, 12, &[(TODAY, 8)])]), 0);
        assert_eq!(rewards.total, 2, "a higher goal takes nothing away");
        assert_eq!(rewards.habits(&dates(), &[habit("odd", 0, &[(TODAY, 0)])]), 0);
    }

    #[test]
    fn a_long_list_of_habits_is_no_short_cut() {
        let many: Vec<Habit> = (0..70).map(|at| habit(&format!("h{at}"), 1, &[(TODAY, 1)])).collect();
        let mut rewards = Rewards::default();
        assert_eq!(rewards.habits(&dates(), &many[..20]), 8);
        assert_eq!(rewards.habits(&dates(), &many), 0);
        assert_eq!(rewards.days[TODAY].habits.len(), MAX_IDS);
    }

    #[test]
    fn only_the_given_days_are_looked_at() {
        let mut rewards = Rewards::default();
        let weeks = habit("h1", 1, &[(YESTERDAY, 1), ("2026-12-31", 1), ("2026-12-24", 1)]);
        assert_eq!(rewards.habits(&dates(), &[weeks]), 1);
        assert_eq!(rewards.days.keys().collect::<Vec<_>>(), [YESTERDAY]);
    }

    #[test]
    fn a_changed_clock_counts_nothing_twice() {
        let mut rewards = Rewards::default();
        let both = habit("h1", 1, &[(YESTERDAY, 1), (TODAY, 1)]);
        assert_eq!(rewards.habits(&dates(), std::slice::from_ref(&both)), 2);
        assert_eq!(
            rewards.habits(&[YESTERDAY.into(), "2026-12-31".into()], std::slice::from_ref(&both)),
            0
        );
        assert_eq!(rewards.habits(&dates(), &[both]), 0);

        // So many days later that the first ones are forgotten.
        for month in 2..=4 {
            for day in 1..=30 {
                rewards.focus(&format!("2027-{month:02}-{day:02}"), 10);
            }
        }
        assert_eq!(rewards.days.len(), MAX_DAYS);
        assert!(!rewards.days.contains_key(TODAY));
        let total = rewards.total;
        assert_eq!(rewards.habits(&dates(), &[habit("h1", 1, &[(TODAY, 1)])]), 0);
        assert_eq!(rewards.total, total);
    }

    #[test]
    fn a_damaged_file_is_repaired() {
        let mut stored = json!({ "total": 4_000_000_000_u32, "days": {
            "gestern": { "focusMin": 10 },
            "2027-02-30": { "focusMin": 10 },
            "2027-01-01": {},
            "2027-01-02": { "focusMin": 4_000_000_000_u32, "habits": ["water", "", "../x", "a".repeat(65)] },
            "2027-01-03": { "habits": (0..80).map(|at| format!("h{at}")).collect::<Vec<_>>() },
        } });
        for day in 1..=28 {
            for month in 3..=6 {
                stored["days"][format!("2027-{month:02}-{day:02}")] = json!({ "focusMin": 10 });
            }
        }
        let read = |value| serde_json::from_value::<Rewards>(value).unwrap();
        let repaired = read(stored.clone()).repaired();
        assert_eq!((repaired.total, repaired.days.len()), (MAX_TOTAL, MAX_DAYS));
        assert_eq!(repaired.days.keys().next().unwrap(), "2027-03-23", "the newest stay");
        assert_eq!(repaired.clone().repaired(), repaired);

        let days = stored["days"].as_object_mut().unwrap();
        days.retain(|date, _| !date.starts_with("2027-0") || date.starts_with("2027-01"));
        let repaired = read(stored).repaired();
        assert_eq!(repaired.days.keys().collect::<Vec<_>>(), ["2027-01-02", "2027-01-03"]);
        assert_eq!(repaired.days[TODAY].focus_min, 1440);
        assert_eq!(repaired.days[TODAY].habits.iter().collect::<Vec<_>>(), [WATER]);
        assert_eq!(repaired.days["2027-01-03"].habits.len(), MAX_IDS);
    }

    #[test]
    fn two_sides_add_nothing_up_twice() {
        let mut here = Rewards::default();
        here.focus(TODAY, 30);
        here.habits(&dates(), &[habit("h1", 1, &[(TODAY, 1)])]);
        assert_eq!(here.clone().merge(here.clone()), here);
        assert_eq!(here.clone().merge(Rewards::default()), here);
        assert_eq!(Rewards::default().merge(here.clone()), here);

        let mut there = Rewards::default();
        there.focus(TODAY, 50);
        there.focus(YESTERDAY, 20);
        there.habits(&dates(), &[habit("h2", 1, &[(TODAY, 1)])]);
        let both = here.clone().merge(there.clone());
        assert_eq!((both.total, both.days[TODAY].focus_min, both.days[TODAY].habits.len()), (8, 50, 2));
        assert_eq!(both.clone().merge(there), both, "a second time changes nothing");
    }

    #[test]
    fn treats_bring_something_new_on_the_way() {
        assert_eq!(fresh(0, 4), [""; 0]);
        assert_eq!(fresh(4, 5), ["beret"]);
        assert_eq!(fresh(5, 14), [""; 0]);
        assert_eq!(fresh(0, 30), ["beret", "tennis", "propeller"]);
        assert!(UNLOCKS.windows(2).all(|pair| pair[0].at < pair[1].at));
    }

    /// Nothing that could be worn before may be locked now.
    #[test]
    fn only_new_things_are_locked() {
        const BEFORE: [&str; 15] = [
            "none", "party", "santa", "witch", "crown", "topHat", "beanie", "flower", "headset", "collar", "bow", "scarf", "bandana",
            "yarn", "cushion",
        ];
        for unlock in UNLOCKS {
            let id = json!(unlock.id);
            let is_known = serde_json::from_value::<HeadWear>(id.clone()).is_ok()
                || serde_json::from_value::<NeckWear>(id.clone()).is_ok()
                || serde_json::from_value::<CompanionToy>(id).is_ok();
            assert!(is_known && !BEFORE.contains(&unlock.id), "{}", unlock.id);
        }
    }
}
