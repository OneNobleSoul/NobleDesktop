//! The distraction guard: recognises windows the user wants to stay away from and counts down
//! before something happens to them.

use crate::model::{GuardAction, GuardSettings};
use serde::Serialize;

/// Without extension, see [`process_key`].
const BROWSERS: [&str; 22] = [
    "arc",
    "brave",
    "chrome",
    "chromium",
    "comet",
    "duckduckgo",
    "firefox",
    "floorp",
    "helium",
    "iexplore",
    "iridium",
    "librewolf",
    "maxthon",
    "msedge",
    "opera",
    "palemoon",
    "thorium",
    "ungoogled-chromium",
    "vivaldi",
    "waterfox",
    "yandex",
    "zen",
];

/// `C:\Apps\Chrome.EXE`, `chrome.exe` and `chrome` all mean the same program.
fn process_key(process: &str) -> String {
    let file = process.trim().rsplit(['\\', '/']).next().unwrap_or_default().to_lowercase();
    match file.strip_suffix(".exe") {
        Some(name) => name.to_owned(),
        None => file,
    }
}

/// The entry of a user maintained list that names this process.
pub(crate) fn find_process<'a>(list: &'a [String], process: &str) -> Option<&'a String> {
    let key = process_key(process);
    list.iter().find(|entry| !key.is_empty() && process_key(entry) == key)
}

pub fn is_browser(process: &str) -> bool {
    BROWSERS.contains(&process_key(process).as_str())
}

/// Returns the configured process or keyword a window matches.
///
/// Keywords match whole words only: `X` is found in `Home / X` but not in `Excel`.
pub fn match_window(title: &str, process: &str, settings: &GuardSettings) -> Option<String> {
    let title = fold(title);
    find_process(&settings.processes, process)
        .or_else(|| settings.keywords.iter().find(|keyword| contains_words(&title, &fold(keyword))))
        .cloned()
}

/// Lowercase, single spaces and without the invisible characters some browsers put into titles.
fn fold(text: &str) -> String {
    let visible: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}'))
        .collect();
    visible.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Whether `needle` occurs without a letter or digit directly attached to it. That only matters
/// where the needle itself ends in a letter or digit, so `c++` is found in `c++20`.
fn contains_words(text: &str, needle: &str) -> bool {
    let is_word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let (word_start, word_end) = (is_word(needle.chars().next()), is_word(needle.chars().next_back()));
    !needle.is_empty()
        && text.char_indices().any(|(start, _)| {
            text[start..].strip_prefix(needle).is_some_and(|rest| {
                let attached_before = word_start && is_word(text[..start].chars().next_back());
                let attached_after = word_end && is_word(rest.chars().next());
                !attached_before && !attached_after
            })
        })
}

/// The window in the foreground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardWindow {
    pub hwnd: isize,
    pub title: String,
    pub process: String,
}

/// Payload of the `guard:warn` event. Mirror of `GuardWarning` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardWarning {
    pub title: String,
    pub process: String,
    #[serde(rename = "match")]
    pub matched: String,
    pub grace_sec: u32,
    pub action: GuardAction,
}

/// What the caller has to do after [`GuardState::observe`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardStep {
    None,
    /// The countdown starts.
    Warn(GuardWarning),
    /// The countdown is over. `title` lets the caller check that it still acts on the same page.
    Act {
        hwnd: isize,
        title: String,
        action: GuardAction,
    },
    /// The distraction is gone.
    Clear,
}

/// Time a closed tab or minimised window gets to disappear before it counts as a new distraction.
const SETTLE_MS: i64 = 2_000;
/// After a longer gap between two observations the PC was asleep.
const MAX_GAP_MS: i64 = 10_000;
const MINUTE_MS: i64 = 60_000;

#[derive(Debug, Clone, Default)]
enum Watch {
    #[default]
    Quiet,
    Counting {
        hwnd: isize,
        matched: String,
        since: i64,
    },
    Acted {
        hwnd: isize,
        matched: String,
        action: GuardAction,
        since: i64,
    },
}

/// The countdown between seeing a distraction and acting on it.
#[derive(Debug, Clone, Default)]
pub struct GuardState {
    watch: Watch,
    quiet_until: i64,
    seen_at: i64,
}

impl GuardState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the foreground window, or `None` when there is none or the guard is off. Call it when
    /// the foreground changes and about once a second in between.
    ///
    /// Another title does not restart the countdown, the next video is still the same distraction.
    /// A nudge happens once per visit. After the other actions a window that is still there, or the
    /// next tab of the same kind, starts a new countdown.
    pub fn observe(&mut self, window: Option<GuardWindow>, settings: &GuardSettings, now_ms: i64) -> GuardStep {
        self.follow_clock(now_ms);
        let hit = window
            .filter(|_| now_ms >= self.quiet_until)
            .and_then(|window| Some((match_window(&window.title, &window.process, settings)?, window)));
        let Some((matched, window)) = hit else {
            return self.leave();
        };
        match &self.watch {
            Watch::Counting {
                hwnd,
                matched: before,
                since,
            } if *hwnd == window.hwnd && *before == matched => {
                if now_ms.saturating_sub(*since) < i64::from(settings.grace_sec) * 1000 {
                    GuardStep::None
                } else {
                    self.act(window, matched, settings, now_ms)
                }
            }
            Watch::Acted {
                hwnd,
                matched: before,
                action,
                since,
            } if *hwnd == window.hwnd
                && *before == matched
                && (*action == GuardAction::Nudge || now_ms.saturating_sub(*since) < SETTLE_MS) =>
            {
                GuardStep::None
            }
            _ => self.warn(window, matched, settings, now_ms),
        }
    }

    /// Leaves the user alone for 1 to 720 minutes. Ends the current countdown without a `Clear`.
    pub fn dismiss(&mut self, minutes: u32, now_ms: i64) {
        self.seen_at = now_ms;
        self.watch = Watch::Quiet;
        self.quiet_until = now_ms.saturating_add(i64::from(minutes.clamp(1, 720)) * MINUTE_MS);
    }

    fn warn(&mut self, window: GuardWindow, matched: String, settings: &GuardSettings, now_ms: i64) -> GuardStep {
        self.watch = Watch::Counting {
            hwnd: window.hwnd,
            matched: matched.clone(),
            since: now_ms,
        };
        GuardStep::Warn(GuardWarning {
            action: action_for(&window.process, settings),
            title: window.title,
            process: window.process,
            matched,
            grace_sec: settings.grace_sec,
        })
    }

    fn act(&mut self, window: GuardWindow, matched: String, settings: &GuardSettings, now_ms: i64) -> GuardStep {
        let action = action_for(&window.process, settings);
        self.watch = Watch::Acted {
            hwnd: window.hwnd,
            matched,
            action,
            since: now_ms,
        };
        GuardStep::Act {
            hwnd: window.hwnd,
            title: window.title,
            action,
        }
    }

    fn leave(&mut self) -> GuardStep {
        match std::mem::take(&mut self.watch) {
            Watch::Quiet => GuardStep::None,
            Watch::Counting { .. } | Watch::Acted { .. } => GuardStep::Clear,
        }
    }

    /// Moves all stored times when the clock was set back. Drops a countdown nobody could see,
    /// because closing a tab right after waking up would come without a warning.
    fn follow_clock(&mut self, now_ms: i64) {
        let set_back = self.seen_at.saturating_sub(now_ms).max(0);
        self.quiet_until = self.quiet_until.saturating_sub(set_back);
        let slept = now_ms.saturating_sub(self.seen_at) > MAX_GAP_MS;
        match &mut self.watch {
            Watch::Counting { .. } if slept => self.watch = Watch::Quiet,
            Watch::Counting { since, .. } | Watch::Acted { since, .. } => *since = since.saturating_sub(set_back),
            Watch::Quiet => {}
        }
        self.seen_at = now_ms;
    }
}

/// Only browsers have tabs. In other programs Ctrl+W may close a document, so they are minimised.
fn action_for(process: &str, settings: &GuardSettings) -> GuardAction {
    match settings.action {
        GuardAction::CloseTab if !is_browser(process) => GuardAction::Minimize,
        action => action,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const T0: i64 = 1_767_225_600_000;

    fn settings(keywords: &[&str], processes: &[&str]) -> GuardSettings {
        let list = |entries: &[&str]| entries.iter().map(|e| e.to_string()).collect();
        GuardSettings {
            keywords: list(keywords),
            processes: list(processes),
            action: GuardAction::CloseTab,
            grace_sec: 10,
            only_during_focus: true,
        }
    }

    fn window(hwnd: isize, title: &str, process: &str) -> Option<GuardWindow> {
        Some(GuardWindow {
            hwnd,
            title: title.into(),
            process: process.into(),
        })
    }

    fn youtube() -> Option<GuardWindow> {
        window(1, "Katzen - YouTube - Google Chrome", "chrome.exe")
    }

    fn is_warning(step: &GuardStep) -> bool {
        matches!(step, GuardStep::Warn(_))
    }

    #[test]
    fn keywords_match_whole_words() {
        let hit = |title: &str, keyword: &str| match_window(title, "app.exe", &settings(&[keyword], &[])).is_some();
        for (title, keyword) in [
            ("Home / X", "X"),
            ("X", "X"),
            ("(3) x.com", "X"),
            ("Katzen - YouTube — Mozilla Firefox", "youtube"),
            ("YOUTUBE", "YouTube"),
            ("C++20 lernen", "C++"),
            ("Prime\u{a0}Video", "prime video"),
            ("You\u{200b}Tube", "YouTube"),
            ("ax x x", "x x"),
            ("Übersicht - ÄRZTE", "ärzte"),
            ("9GAG: lustig", "9gag"),
        ] {
            assert!(hit(title, keyword), "{keyword} in {title}");
        }
        for (title, keyword) in [
            ("Excel", "X"),
            ("Mappe1 - Excel", "X"),
            ("YouTuber werden", "YouTube"),
            ("Musik für Ärzte", "rzte"),
            ("", "X"),
            ("Alles", ""),
            ("Alles", " \u{200b} "),
        ] {
            assert!(!hit(title, keyword), "{keyword} in {title}");
        }
    }

    #[test]
    fn processes_match_by_name() {
        let s = settings(&[], &["Steam", "discord.exe", r"C:\Games\Launcher.exe", ""]);
        let hit = |process: &str| match_window("Titel", process, &s);
        assert_eq!(hit("steam.exe").as_deref(), Some("Steam"), "returns the entry as the user wrote it");
        assert_eq!(hit(r"C:\Users\Demo\Discord.EXE").as_deref(), Some("discord.exe"));
        assert_eq!(hit("launcher.exe").as_deref(), Some(r"C:\Games\Launcher.exe"));
        assert_eq!(hit("steamwebhelper.exe"), None);
        assert_eq!(hit(""), None, "an unknown process matches nothing, not even an empty entry");
    }

    #[test]
    fn browsers() {
        for process in ["chrome.exe", "MSEDGE.EXE", "firefox", r"C:\Program Files\Vivaldi\vivaldi.exe"] {
            assert!(is_browser(process), "{process}");
        }
        for process in ["", "code.exe", "chrome_proxy.exe", "chrome.exe.bak"] {
            assert!(!is_browser(process), "{process}");
        }
        assert!(BROWSERS.iter().all(|name| process_key(name) == *name));
    }

    #[test]
    fn warning_matches_types_ts() {
        let GuardStep::Warn(warning) = GuardState::new().observe(youtube(), &settings(&["YouTube"], &[]), T0) else {
            panic!("expected a warning");
        };
        assert_eq!(
            serde_json::to_value(warning).unwrap(),
            json!({
                "title": "Katzen - YouTube - Google Chrome", "process": "chrome.exe", "match": "YouTube",
                "graceSec": 10, "action": "closeTab",
            })
        );
    }

    #[test]
    fn counts_down_then_acts() {
        let s = settings(&["YouTube"], &[]);
        let mut guard = GuardState::new();
        assert_eq!(guard.observe(window(2, "model.rs", "code.exe"), &s, T0), GuardStep::None);
        assert!(is_warning(&guard.observe(youtube(), &s, T0)));
        assert_eq!(guard.observe(youtube(), &s, T0 + 5_000), GuardStep::None);
        let next_video = window(1, "Hunde - YouTube - Google Chrome", "chrome.exe");
        assert_eq!(guard.observe(next_video.clone(), &s, T0 + 9_999), GuardStep::None);
        assert_eq!(
            guard.observe(next_video, &s, T0 + 10_000),
            GuardStep::Act {
                hwnd: 1,
                title: "Hunde - YouTube - Google Chrome".into(),
                action: GuardAction::CloseTab
            }
        );
        assert_eq!(
            guard.observe(window(1, "Neuer Tab", "chrome.exe"), &s, T0 + 10_500),
            GuardStep::Clear
        );
        assert_eq!(
            guard.observe(window(1, "Neuer Tab", "chrome.exe"), &s, T0 + 11_000),
            GuardStep::None
        );
    }

    #[test]
    fn leaving_in_time_clears_the_warning() {
        let s = settings(&["YouTube"], &[]);
        let mut guard = GuardState::new();
        guard.observe(youtube(), &s, T0);
        assert_eq!(guard.observe(None, &s, T0 + 3_000), GuardStep::Clear);
        assert_eq!(guard.observe(None, &s, T0 + 4_000), GuardStep::None);
        assert!(is_warning(&guard.observe(youtube(), &s, T0 + 5_000)));
        assert_eq!(
            guard.observe(youtube(), &s, T0 + 14_000),
            GuardStep::None,
            "the countdown starts from the beginning"
        );
    }

    #[test]
    fn another_distraction_gets_its_own_warning() {
        let s = settings(&["YouTube", "Reddit"], &[]);
        let mut guard = GuardState::new();
        guard.observe(youtube(), &s, T0);
        assert!(is_warning(&guard.observe(window(1, "Reddit", "chrome.exe"), &s, T0 + 5_000)));
        assert!(is_warning(&guard.observe(window(2, "Reddit", "firefox.exe"), &s, T0 + 6_000)));
    }

    #[test]
    fn the_next_tab_of_the_same_kind_is_warned_about_again() {
        let s = settings(&["YouTube"], &[]);
        let mut guard = GuardState::new();
        guard.observe(youtube(), &s, T0);
        guard.observe(youtube(), &s, T0 + 9_000);
        assert!(matches!(guard.observe(youtube(), &s, T0 + 10_000), GuardStep::Act { .. }));
        assert_eq!(
            guard.observe(youtube(), &s, T0 + 10_500),
            GuardStep::None,
            "the tab gets time to close"
        );
        assert!(is_warning(&guard.observe(youtube(), &s, T0 + 12_000)));
    }

    #[test]
    fn a_nudge_happens_once_per_visit() {
        let s = GuardSettings {
            action: GuardAction::Nudge,
            ..settings(&["YouTube"], &[])
        };
        let mut guard = GuardState::new();
        let steps: Vec<_> = (0..300)
            .map(|second| guard.observe(youtube(), &s, T0 + second * 1000))
            .filter(|step| *step != GuardStep::None)
            .collect();
        assert_eq!(steps.len(), 2, "one warning, one nudge");
        assert!(matches!(
            steps[1],
            GuardStep::Act {
                action: GuardAction::Nudge,
                ..
            }
        ));
        assert_eq!(guard.observe(None, &s, T0 + 300_000), GuardStep::Clear);
    }

    #[test]
    fn ctrl_w_is_only_for_browsers() {
        let s = settings(&[], &["steam"]);
        let steam = || window(1, "Steam", "steam.exe");
        let mut guard = GuardState::new();
        let GuardStep::Warn(warning) = guard.observe(steam(), &s, T0) else {
            panic!("expected a warning");
        };
        assert_eq!(warning.action, GuardAction::Minimize);
        guard.observe(steam(), &s, T0 + 5_000);
        assert!(matches!(
            guard.observe(steam(), &s, T0 + 10_000),
            GuardStep::Act {
                action: GuardAction::Minimize,
                ..
            }
        ));
    }

    #[test]
    fn dismiss_keeps_quiet_for_a_while() {
        let s = settings(&["YouTube"], &[]);
        let mut guard = GuardState::new();
        guard.observe(youtube(), &s, T0);
        guard.dismiss(5, T0 + 1_000);
        assert_eq!(guard.observe(youtube(), &s, T0 + 2_000), GuardStep::None);
        assert_eq!(guard.observe(youtube(), &s, T0 + 300_999), GuardStep::None);
        assert!(is_warning(&guard.observe(youtube(), &s, T0 + 301_000)));
    }

    #[test]
    fn dismiss_limits_the_minutes() {
        let s = settings(&["YouTube"], &[]);
        let mut guard = GuardState::new();
        guard.dismiss(0, T0);
        assert_eq!(guard.observe(youtube(), &s, T0 + 59_000), GuardStep::None);
        assert!(is_warning(&guard.observe(youtube(), &s, T0 + 60_000)));
        guard.dismiss(u32::MAX, T0);
        assert!(is_warning(&guard.observe(youtube(), &s, T0 + 720 * MINUTE_MS)));
    }

    #[test]
    fn standby_during_the_countdown_warns_again() {
        let s = settings(&["YouTube"], &[]);
        let mut guard = GuardState::new();
        guard.observe(youtube(), &s, T0);
        assert!(
            is_warning(&guard.observe(youtube(), &s, T0 + 3_600_000)),
            "no action without a warning"
        );
    }

    #[test]
    fn a_clock_set_back_keeps_countdown_and_pause() {
        let s = settings(&["YouTube"], &[]);
        let mut guard = GuardState::new();
        guard.observe(youtube(), &s, T0);
        guard.observe(youtube(), &s, T0 + 4_000);
        let earlier = T0 - 3_600_000;
        assert_eq!(guard.observe(youtube(), &s, earlier), GuardStep::None);
        assert_eq!(guard.observe(youtube(), &s, earlier + 5_999), GuardStep::None);
        assert!(matches!(guard.observe(youtube(), &s, earlier + 6_000), GuardStep::Act { .. }));

        guard.dismiss(5, T0);
        assert_eq!(guard.observe(youtube(), &s, earlier), GuardStep::None);
        assert!(
            is_warning(&guard.observe(youtube(), &s, earlier + 300_000)),
            "the pause does not last an hour longer"
        );
    }
}
