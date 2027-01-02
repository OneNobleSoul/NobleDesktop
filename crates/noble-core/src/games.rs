//! Which programs are games, and how long they ran. All of it comes from the list of running programs,
//! a game itself is never touched.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::model::{GameProfile, GamesSettings};
use crate::reminders::is_date;

/// Id of the profile for every game without one of its own.
pub const ANY: &str = "any";

/// Different games on one day.
const MAX_PER_DAY: usize = 50;
const DAY_SECONDS: u32 = 24 * 60 * 60;

/// Id, name and the programs of a game. Launchers are left out, they often run all day.
const KNOWN: &[(&str, &str, &[&str])] = &[
    ("valorant", "VALORANT", &["valorant-win64-shipping.exe"]),
    ("cs2", "Counter-Strike 2", &["cs2.exe"]),
    ("lol", "League of Legends", &["league of legends.exe"]),
    ("roblox", "Roblox", &["robloxplayerbeta.exe"]),
    ("fortnite", "Fortnite", &["fortniteclient-win64-shipping.exe"]),
    ("apex", "Apex Legends", &["r5apex.exe", "r5apex_dx12.exe"]),
    ("overwatch", "Overwatch 2", &["overwatch.exe"]),
    (
        "siege",
        "Rainbow Six Siege",
        &["rainbowsix.exe", "rainbowsix_vulkan.exe", "rainbowsix_dx12.exe"],
    ),
    ("rivals", "Marvel Rivals", &["marvel-win64-shipping.exe"]),
    ("cod", "Call of Duty", &["cod.exe"]),
    ("pubg", "PUBG", &["tslgame.exe"]),
    ("rocketleague", "Rocket League", &["rocketleague.exe"]),
    ("dota2", "Dota 2", &["dota2.exe"]),
    ("gta", "Grand Theft Auto V", &["gta5.exe", "gta5_enhanced.exe"]),
    ("minecraft", "Minecraft", &["minecraft.windows.exe"]),
    ("fc", "EA SPORTS FC", &["fc24.exe", "fc25.exe", "fc26.exe"]),
    ("rust", "Rust", &["rustclient.exe"]),
    (
        "dbd",
        "Dead by Daylight",
        &["deadbydaylight-win64-shipping.exe", "deadbydaylight-egs-shipping.exe"],
    ),
    ("genshin", "Genshin Impact", &["genshinimpact.exe"]),
    ("eldenring", "Elden Ring", &["eldenring.exe"]),
    ("terraria", "Terraria", &["terraria.exe"]),
    ("stardew", "Stardew Valley", &["stardew valley.exe"]),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Game {
    /// Such as `valorant`, or the file name for one the user has added.
    pub id: String,
    pub name: String,
}

pub fn known() -> Vec<Game> {
    KNOWN
        .iter()
        .map(|(id, name, _)| Game {
            id: (*id).into(),
            name: (*name).into(),
        })
        .collect()
}

/// True for the file of a game that is recognized without any setting.
pub fn is_known(file: &str) -> bool {
    KNOWN.iter().any(|(_, _, files)| files.contains(&file))
}

/// The name of a game with this id, also of one that is no longer in the settings.
pub fn name(id: &str) -> String {
    match KNOWN.iter().find(|(known, ..)| *known == id) {
        Some((_, name, _)) => (*name).into(),
        None => id.strip_suffix(".exe").unwrap_or(id).into(),
    }
}

/// The game that runs. `programs` are file names in lower case. With more than one, `before` goes on.
pub fn running(programs: &HashSet<String>, settings: &GamesSettings, before: Option<&str>) -> Option<Game> {
    let known = KNOWN
        .iter()
        .filter(|(id, _, files)| !settings.skip.iter().any(|skip| skip == id) && files.iter().any(|file| programs.contains(*file)))
        .map(|(id, ..)| (*id).to_owned());
    let extra = settings.extra.iter().filter(|file| programs.contains(*file)).cloned();
    let all: Vec<String> = known.chain(extra).collect();
    let id = all.iter().find(|id| Some(id.as_str()) == before).or(all.first())?;
    Some(Game {
        id: id.clone(),
        name: name(id),
    })
}

/// True for the file of any game, also one the user has taken off the list. In lower case.
pub fn is_game(program: &str, settings: &GamesSettings) -> bool {
    is_known(program) || settings.extra.iter().any(|extra| extra == program)
}

/// True while any game runs, see [`is_game`].
pub fn any_running(programs: &HashSet<String>, settings: &GamesSettings) -> bool {
    programs.iter().any(|program| is_game(program, settings))
}

/// The profile of this game, or the one for every game.
pub fn profile_for<'a>(settings: &'a GamesSettings, id: &str) -> Option<&'a GameProfile> {
    let of = |wanted: &str| settings.profiles.iter().find(|profile| profile.game == wanted);
    of(id).or_else(|| of(ANY))
}

/// Whether turbo belongs to a game with this profile. Only one of its own decides that alone.
pub fn wants_turbo(settings: &GamesSettings, profile: Option<&GameProfile>) -> bool {
    match profile {
        Some(profile) if profile.game != ANY => profile.turbo,
        _ => settings.turbo,
    }
}

/// Seconds per day and game.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Playtime(BTreeMap<String, BTreeMap<String, u32>>);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Played {
    #[serde(flatten)]
    pub game: Game,
    pub seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayedDay {
    /// `YYYY-MM-DD`
    pub date: String,
    /// The longest first.
    pub games: Vec<Played>,
}

impl Playtime {
    /// Drops what a damaged or changed file may contain.
    pub fn repaired(mut self) -> Self {
        self.0.retain(|date, games| {
            games.retain(|id, seconds| !id.is_empty() && id.len() <= 260 && (1..=DAY_SECONDS).contains(seconds));
            is_date(date) && !games.is_empty()
        });
        self
    }

    pub fn add(&mut self, date: &str, id: &str, seconds: u32) {
        if seconds == 0 {
            return;
        }
        let games = self.0.entry(date.to_owned()).or_default();
        if games.len() >= MAX_PER_DAY && !games.contains_key(id) {
            return;
        }
        let total = games.entry(id.to_owned()).or_default();
        *total = total.saturating_add(seconds).min(DAY_SECONDS);
    }

    /// Drops the days before `since`.
    pub fn keep_from(&mut self, since: &str) {
        self.0 = self.0.split_off(since);
    }

    pub fn on(&self, date: &str, id: &str) -> u32 {
        self.0.get(date).and_then(|games| games.get(id)).copied().unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The days from `since` on, the oldest first.
    pub fn since(&self, since: &str) -> Vec<PlayedDay> {
        self.0
            .range(since.to_owned()..)
            .map(|(date, games)| {
                let mut games: Vec<Played> = games
                    .iter()
                    .map(|(id, seconds)| Played {
                        game: Game {
                            id: id.clone(),
                            name: name(id),
                        },
                        seconds: *seconds,
                    })
                    .collect();
                games.sort_by_key(|played| std::cmp::Reverse(played.seconds));
                PlayedDay { date: date.clone(), games }
            })
            .collect()
    }
}

/// Reminds of a break after a long time without one.
#[derive(Debug, Default)]
pub struct BreakTimer {
    played: u32,
    rested: u32,
}

impl BreakTimer {
    /// So long without a game counts as a break.
    const REST: u32 = 10 * 60;

    /// `seconds` have passed since the last call.
    pub fn pass(&mut self, seconds: u32, is_playing: bool) {
        if is_playing {
            self.played = self.played.saturating_add(seconds);
            self.rested = 0;
        } else {
            self.rested = self.rested.saturating_add(seconds);
            if self.rested >= Self::REST {
                self.played = 0;
            }
        }
    }

    /// The seconds without a break when it is time for one. Starts again after that. 0 minutes switch it off.
    pub fn due(&mut self, after_minutes: u32) -> Option<u32> {
        let is_due = after_minutes > 0 && self.played >= after_minutes * 60;
        is_due.then(|| std::mem::take(&mut self.played))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn programs(names: &[&str]) -> HashSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn known_programs_are_in_lower_case_and_belong_to_one_game() {
        let mut seen = HashSet::new();
        for (id, _, files) in KNOWN {
            assert!(!files.is_empty());
            for name in files.iter().chain([id]) {
                assert_eq!(*name, name.to_lowercase());
                assert!(seen.insert(*name), "{name} twice");
            }
        }
    }

    #[test]
    fn a_launcher_is_no_game() {
        assert!(is_known("valorant-win64-shipping.exe") && !is_known("riotclientservices.exe"));
        let settings = GamesSettings::default();
        let list = programs(&["riotclientservices.exe", "steam.exe", "explorer.exe", "valorant.exe"]);
        assert_eq!(running(&list, &settings, None), None);
        let game = running(&programs(&["valorant-win64-shipping.exe"]), &settings, None).unwrap();
        assert_eq!((game.id.as_str(), game.name.as_str()), ("valorant", "VALORANT"));
    }

    #[test]
    fn own_games_count_and_known_ones_can_be_left_out() {
        let settings = GamesSettings {
            extra: vec!["my game.exe".into()],
            skip: vec!["roblox".into()],
            ..GamesSettings::default()
        };
        assert_eq!(running(&programs(&["robloxplayerbeta.exe"]), &settings, None), None);
        let game = running(&programs(&["robloxplayerbeta.exe", "my game.exe"]), &settings, None).unwrap();
        assert_eq!((game.id.as_str(), game.name.as_str()), ("my game.exe", "my game"));
    }

    #[test]
    fn with_two_games_the_first_one_goes_on() {
        let settings = GamesSettings::default();
        let list = programs(&["cs2.exe", "valorant-win64-shipping.exe"]);
        assert_eq!(running(&list, &settings, Some("cs2")).unwrap().id, "cs2");
        assert_eq!(running(&list, &settings, Some("roblox")).unwrap().id, "valorant");
    }

    #[test]
    fn a_game_that_was_taken_off_the_list_is_still_a_game() {
        let settings = GamesSettings {
            extra: vec!["my game.exe".into()],
            skip: vec!["roblox".into()],
            ..GamesSettings::default()
        };
        assert!(any_running(&programs(&["explorer.exe", "robloxplayerbeta.exe"]), &settings));
        assert!(any_running(&programs(&["my game.exe"]), &settings));
        assert!(!any_running(&programs(&["explorer.exe", "steam.exe", ""]), &settings));
        assert!(!any_running(&HashSet::new(), &settings));
        assert!(is_game("cs2.exe", &settings) && is_game("my game.exe", &settings));
        assert!(!is_game("discord.exe", &settings) && !is_game("", &settings));
    }

    #[test]
    fn a_game_has_its_own_profile_or_the_one_for_all() {
        let profile = |game: &str, turbo| GameProfile {
            game: game.into(),
            turbo,
            ..GameProfile::default()
        };
        let mut settings = GamesSettings {
            profiles: vec![profile("valorant", false), profile(ANY, true)],
            turbo: true,
            ..GamesSettings::default()
        };
        assert_eq!(profile_for(&settings, "valorant"), Some(&settings.profiles[0]));
        assert_eq!(profile_for(&settings, "my game.exe"), Some(&settings.profiles[1]));
        assert!(
            !wants_turbo(&settings, profile_for(&settings, "valorant")),
            "its own profile decides"
        );
        assert!(wants_turbo(&settings, profile_for(&settings, "cs2")));
        settings.turbo = false;
        assert!(
            !wants_turbo(&settings, profile_for(&settings, "cs2")),
            "the profile for all has no say in it"
        );
        settings.profiles = vec![profile("cs2", true)];
        assert_eq!(profile_for(&settings, "valorant"), None);
        assert!(!wants_turbo(&settings, None) && wants_turbo(&settings, profile_for(&settings, "cs2")));
    }

    #[test]
    fn playtime_adds_up_per_day() {
        let mut playtime = Playtime::default();
        playtime.add("2026-12-30", "cs2", 60);
        playtime.add("2026-12-31", "cs2", 30);
        playtime.add("2026-12-31", "valorant", 90);
        playtime.add("2026-12-31", "cs2", 30);
        playtime.add("2026-12-31", "cs2", 0);
        assert_eq!(playtime.on("2026-12-31", "cs2"), 60);
        let days = playtime.since("2026-12-31");
        assert_eq!(days.len(), 1);
        let games: Vec<_> = days[0]
            .games
            .iter()
            .map(|played| (played.game.name.as_str(), played.seconds))
            .collect();
        assert_eq!(games, [("VALORANT", 90), ("Counter-Strike 2", 60)]);
        playtime.add("2026-12-31", "cs2", u32::MAX);
        assert_eq!(playtime.on("2026-12-31", "cs2"), DAY_SECONDS);
    }

    #[test]
    fn old_days_and_damaged_entries_go() {
        let mut playtime = Playtime::default();
        for date in ["2026-09-30", "2026-10-02", "2026-12-31"] {
            playtime.add(date, "cs2", 1);
        }
        playtime.keep_from("2026-10-01");
        assert_eq!(
            playtime.since("").iter().map(|day| day.date.as_str()).collect::<Vec<_>>(),
            ["2026-10-02", "2026-12-31"]
        );
        let damaged = r#"{"gestern":{"cs2":5},"2026-12-31":{"":5,"cs2":0,"lol":99999999},"2026-12-30":{"lol":5}}"#;
        let repaired = serde_json::from_str::<Playtime>(damaged).unwrap().repaired();
        assert_eq!(serde_json::to_string(&repaired).unwrap(), r#"{"2026-12-30":{"lol":5}}"#);
    }

    #[test]
    fn a_break_is_due_once_and_a_rest_starts_over() {
        let mut timer = BreakTimer::default();
        timer.pass(119 * 60, true);
        assert_eq!(timer.due(120), None);
        // A short look at the desktop is no break.
        timer.pass(60, false);
        timer.pass(60, true);
        assert_eq!(timer.due(0), None);
        assert_eq!(timer.due(120), Some(120 * 60));
        assert_eq!(timer.due(120), None);
        timer.pass(119 * 60, true);
        timer.pass(600, false);
        timer.pass(60, true);
        assert_eq!(timer.due(120), None);
    }
}
