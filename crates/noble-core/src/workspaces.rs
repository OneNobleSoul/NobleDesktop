//! Workspaces: a set of programs with the places of their windows, started with one click.
//!
//! A workspace starts programs with parameters, so one from a file never runs before the user has
//! seen what it starts, see [`from_outside`].

use crate::sanitize::{clean_text, is_absolute_path, is_accelerator, is_launch_target, is_look_id, is_web_url, unique_id};
use crate::store::Item;
use crate::{CoreError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

mod place;
mod setup;

pub use place::{area_for, place_of, screens, Area, Screen};
pub use setup::{Seen, Setup, Step, Taken};

/// `PinnedApp::target` of a workspace in the dock is this plus its id.
pub const TARGET_PREFIX: &str = "workspace:";
pub const MAX_WORKSPACES: usize = 20;
pub const MAX_ENTRIES: usize = 30;
pub const MAX_NAME: usize = 60;
/// Characters of the parameters of a program.
pub const MAX_ARGS: usize = 1000;
const MAX_ENTRY_NAME: usize = 100;
/// Longest address that is opened, see `noble_win::apps::open_url`.
const MAX_URL: usize = 2048;
/// Smallest width and height of a place. A window nobody finds again helps nobody.
const MIN_SIDE: f64 = 0.05;

/// The id in `workspace:<id>`, `None` for every other target.
pub fn id_of(target: &str) -> Option<&str> {
    target.strip_prefix(TARGET_PREFIX).filter(|id| crate::sanitize::is_id(id))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum WindowState {
    #[default]
    Normal,
    Maximized,
    Minimized,
}

/// Enough to find a monitor again after others were added or removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkspaceMonitor {
    pub name: String,
    /// Place among the monitors with the same name.
    pub nth: u32,
    pub index: u32,
    pub primary: bool,
}

/// Place of a window as fractions of the work area, 0.0..=1.0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkspaceWindow {
    pub monitor: WorkspaceMonitor,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub state: WindowState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    #[default]
    App,
    Folder,
    Url,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkspaceEntry {
    pub id: String,
    pub kind: EntryKind,
    pub name: String,
    /// What `PinnedApp::target` may hold, a folder on a drive, or an `http(s)` address.
    pub target: String,
    /// Parameters, only for an `.exe`.
    pub args: String,
    /// App id or path of the program its window belongs to. Empty until it is known.
    pub identity: String,
    /// `None` only opens it. Always so for a web page.
    pub window: Option<WorkspaceWindow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub entries: Vec<WorkspaceEntry>,
    /// Look to switch to, or empty.
    pub look: String,
    /// Accelerator, or empty. Only works once the workspace is confirmed.
    pub hotkey: String,
    /// The user has made it here or has seen all its targets. The UI cannot set it.
    pub confirmed: bool,
}

/// A window on the screen right now, offered for a new workspace.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceDraftEntry {
    #[serde(flatten)]
    pub entry: WorkspaceEntry,
    /// Helps to tell windows apart. Never stored.
    pub title: String,
    pub minimized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkspaceOutcome {
    /// Its window was open and is in its place.
    Moved,
    /// Started, and its window is in its place.
    Started,
    /// Started without a place to go to.
    Opened,
    /// Started, but no window came in time.
    NoWindow,
    /// Windows does not let us move a window of an administrator.
    Denied,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceResult {
    pub entry: String,
    pub name: String,
    pub outcome: WorkspaceOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceState {
    /// Id of the one that is being set up, or empty.
    pub running: String,
    /// Id of the one started last, or empty.
    pub last: String,
    pub can_undo: bool,
    pub results: Vec<WorkspaceResult>,
}

/// `workspaces.json` is a [`crate::store::Collection`]. Its generic `save` does not know which fields
/// the UI must not set, so changes go through [`checked`] first.
impl Item for Workspace {
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, _previous: Option<&Self>, _now_ms: i64) {}
    /// The limits of [`checked`] for a single workspace.
    fn validate(&self) -> Result<()> {
        check_name(&self.name)?;
        check_count(self.entries.len())?;
        self.entries.iter().try_for_each(check_entry)?;
        check_hotkey(&self.hotkey)
    }
}

/// Checks a workspace from the UI. `stored` is the version before, whose `confirmed` and `identity`
/// stay. A new one is confirmed, because the user made it here.
///
/// Errors: a name without 1 to [`MAX_NAME`] characters, more than [`MAX_ENTRIES`] entries, a target
/// that does not fit its kind (`sanitize::is_launch_target`, a folder on a drive, `is_web_url`),
/// parameters without an `.exe`, longer than [`MAX_ARGS`] or with control characters, and a hotkey
/// that is no accelerator. Places are brought into the work area, at least 0.05 wide and high.
pub fn checked(mut workspace: Workspace, stored: Option<&Workspace>) -> Result<Workspace> {
    clean_text(&mut workspace.name, usize::MAX);
    workspace.name = workspace.name.trim().to_owned();
    workspace.hotkey = workspace.hotkey.trim().to_owned();
    if !is_look_id(&workspace.look) {
        workspace.look.clear();
    }
    workspace.confirmed = stored.is_none_or(|stored| stored.confirmed);
    check_count(workspace.entries.len())?;
    let mut ids = HashSet::new();
    for entry in &mut workspace.entries {
        entry.id = unique_id(&mut ids, &entry.id, "entry");
        tidy(entry);
        // What was learned about another target says nothing about this one.
        let before = stored.and_then(|stored| stored.entries.iter().find(|old| old.id == entry.id && old.target == entry.target));
        entry.identity = before.map(|old| old.identity.clone()).unwrap_or_default();
    }
    workspace.validate()?;
    Ok(workspace)
}

/// An entry in the form [`checked`] stores, or `None` when it would refuse it.
pub fn admitted(mut entry: WorkspaceEntry) -> Option<WorkspaceEntry> {
    tidy(&mut entry);
    check_entry(&entry).is_ok().then_some(entry)
}

/// Brings what cannot be wrong, only odd, into the usual form.
fn tidy(entry: &mut WorkspaceEntry) {
    entry.args = entry.args.trim().to_owned();
    entry.target = entry.target.trim().to_owned();
    if entry.target.as_bytes().get(1) == Some(&b':') {
        entry.target = entry.target.replace('/', r"\");
    }
    clean_text(&mut entry.name, MAX_ENTRY_NAME);
    entry.name = entry.name.trim().to_owned();
    if entry.name.is_empty() {
        entry.name = name_of(entry);
    }
    if entry.kind == EntryKind::Url {
        entry.window = None;
    }
    if let Some(window) = &mut entry.window {
        clean_text(&mut window.monitor.name, MAX_ENTRY_NAME);
        // An infinite number would spoil the file, JSON cannot write it.
        let side = |size: f64| if size.is_finite() { size.clamp(MIN_SIDE, 1.0) } else { 1.0 };
        let start = |at: f64, size: f64| if at.is_finite() { at.clamp(0.0, 1.0 - size) } else { 0.0 };
        (window.w, window.h) = (side(window.w), side(window.h));
        (window.x, window.y) = (start(window.x, window.w), start(window.y, window.h));
    }
}

/// A name for an entry without one: the program, the folder or the host.
fn name_of(entry: &WorkspaceEntry) -> String {
    let target = entry.target.as_str();
    let name = match entry.kind {
        EntryKind::Url => target.split('/').nth(2).unwrap_or(target),
        EntryKind::Folder => target.trim_end_matches('\\').rsplit('\\').next().unwrap_or(target),
        EntryKind::App => {
            let file = target.rsplit('\\').next().unwrap_or(target);
            file.rsplit_once('.').map_or(file, |(stem, _)| stem)
        }
    };
    let mut name = name.to_owned();
    clean_text(&mut name, MAX_ENTRY_NAME);
    name
}

fn check_name(name: &str) -> Result<()> {
    if (1..=MAX_NAME).contains(&name.chars().count()) {
        Ok(())
    } else {
        Err(CoreError::Invalid(format!("the name must have 1 to {MAX_NAME} characters")))
    }
}

fn check_count(entries: usize) -> Result<()> {
    if entries <= MAX_ENTRIES {
        Ok(())
    } else {
        Err(CoreError::Invalid(format!("a workspace may have {MAX_ENTRIES} entries")))
    }
}

fn check_hotkey(keys: &str) -> Result<()> {
    if keys.is_empty() || is_accelerator(keys) {
        Ok(())
    } else {
        Err(CoreError::Invalid("this is not a hotkey".into()))
    }
}

fn check_entry(entry: &WorkspaceEntry) -> Result<()> {
    let target = entry.target.as_str();
    // Windows would sign in at a foreign computer just to look at the file.
    let on_network = target.starts_with(r"\\") || target.starts_with("//");
    let fits = match entry.kind {
        EntryKind::App => is_launch_target(target) && !on_network,
        EntryKind::Folder => is_absolute_path(target) && !on_network,
        EntryKind::Url => is_web_url(target) && target.len() <= MAX_URL && !target.contains(['"', '<', '>']),
    };
    if !fits {
        return Err(CoreError::Invalid("this cannot be started".into()));
    }
    if entry.args.is_empty() || (takes_args(entry) && entry.args.chars().count() <= MAX_ARGS && !entry.args.chars().any(char::is_control)) {
        Ok(())
    } else {
        Err(CoreError::Invalid("these start parameters do not work".into()))
    }
}

/// A link has parameters of its own, and a store app or a folder takes none.
fn takes_args(entry: &WorkspaceEntry) -> bool {
    entry.kind == EntryKind::App && is_absolute_path(&entry.target) && entry.target.to_ascii_lowercase().ends_with(".exe")
}

/// Takes over workspaces from a file of somebody else. Entries and workspaces that fail [`checked`]
/// are dropped, ids are made unique, and every one loses its hotkey and its confirmation, whatever
/// the file says.
pub fn from_outside(workspaces: Vec<Workspace>) -> Vec<Workspace> {
    let mut ids = HashSet::new();
    let admit = |mut workspace: Workspace| {
        workspace.hotkey.clear();
        let had_entries = !workspace.entries.is_empty();
        workspace.entries = workspace.entries.into_iter().filter_map(admitted).collect();
        if had_entries && workspace.entries.is_empty() {
            return None;
        }
        let workspace = checked(workspace, None).ok()?;
        Some(Workspace {
            id: unique_id(&mut ids, &workspace.id, "workspace"),
            confirmed: false,
            ..workspace
        })
    };
    workspaces.into_iter().filter_map(admit).take(MAX_WORKSPACES).collect()
}

/// Index of the monitor a window belongs on: same name and place among equal names, else the primary
/// one if it was the primary one, else the same index, else the primary one. `None` without monitors.
pub fn find_monitor(wanted: &WorkspaceMonitor, present: &[WorkspaceMonitor]) -> Option<usize> {
    let position = |fits: &dyn Fn(&WorkspaceMonitor) -> bool| present.iter().position(fits);
    let primary = || position(&|m| m.primary);
    position(&|m| !wanted.name.is_empty() && m.name == wanted.name && m.nth == wanted.nth)
        .or_else(|| primary().filter(|_| wanted.primary))
        .or_else(|| position(&|m| m.index == wanted.index))
        .or_else(primary)
        .or_else(|| (!present.is_empty()).then_some(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: EntryKind, target: &str) -> WorkspaceEntry {
        WorkspaceEntry {
            id: "e".into(),
            kind,
            name: "Entry".into(),
            target: target.into(),
            ..WorkspaceEntry::default()
        }
    }

    fn workspace(entries: Vec<WorkspaceEntry>) -> Workspace {
        Workspace {
            id: "00ff00ff00ff00ff".into(),
            name: "Work".into(),
            entries,
            ..Workspace::default()
        }
    }

    fn error(workspace: Workspace) -> String {
        checked(workspace, None).unwrap_err().to_string()
    }

    #[test]
    fn targets_in_the_dock_name_a_workspace() {
        assert_eq!(id_of("workspace:00ff00ff00ff00ff"), Some("00ff00ff00ff00ff"));
        for other in ["workspace:", "workspace:a b", "workspace:../x", r"C:\workspace:a.exe", "00ff"] {
            assert_eq!(id_of(other), None, "{other}");
        }
    }
    #[test]
    fn names_are_cleaned_and_limited() {
        let named = |name: &str| Workspace {
            name: name.into(),
            ..workspace(Vec::new())
        };
        assert_eq!(checked(named("  Coden\u{202e}\n "), None).unwrap().name, "Coden");
        assert!(checked(named(&"ü".repeat(60)), None).is_ok());
        for bad in ["", " \t ", "\u{202e}", &"a".repeat(61)] {
            assert_eq!(error(named(bad)), "the name must have 1 to 60 characters");
        }
    }

    #[test]
    fn targets_have_to_fit_their_kind() {
        let good = [
            (EntryKind::App, r"C:\Program Files\App\app.exe"),
            (EntryKind::App, r"C:\Menu\App.lnk"),
            (EntryKind::App, r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            (EntryKind::Folder, r"D:\"),
            (EntryKind::Url, "https://example.com/a?b=c#d"),
        ];
        for (kind, target) in good {
            assert_eq!(
                checked(workspace(vec![entry(kind, target)]), None).unwrap().entries[0].target,
                target
            );
        }
        let bad = [
            (EntryKind::App, ""),
            (EntryKind::App, "app.exe"),
            (EntryKind::App, r"C:\a.bat"),
            (EntryKind::App, r"\\server\share\app.exe"),
            (EntryKind::App, "//server/share/app.exe"),
            (EntryKind::App, r"C:\Work"),
            (EntryKind::Folder, r"\\server\share"),
            (EntryKind::Folder, "Work"),
            (EntryKind::Folder, "https://example.com/"),
            (EntryKind::Url, r"C:\Work"),
            (EntryKind::Url, "file:///C:/a.exe"),
            (EntryKind::Url, "https://user@example.com/"),
            (EntryKind::Url, "https://example.com/\"--flag"),
            (EntryKind::Url, &format!("https://example.com/{}", "a".repeat(MAX_URL))),
        ];
        for (kind, target) in bad {
            assert_eq!(error(workspace(vec![entry(kind, target)])), "this cannot be started", "{target}");
        }
        let slashes = checked(workspace(vec![entry(EntryKind::Folder, " C:/Work/a ")]), None).unwrap();
        assert_eq!(slashes.entries[0].target, r"C:\Work\a");
    }

    #[test]
    fn only_programs_take_parameters() {
        let with_args = |kind, target: &str, args: &str| {
            workspace(vec![WorkspaceEntry {
                args: args.into(),
                ..entry(kind, target)
            }])
        };
        let exe = r"C:\App\App.EXE";
        for args in ["", r#"--dir "C:\My Work" -v"#, &"ä".repeat(MAX_ARGS)] {
            assert_eq!(checked(with_args(EntryKind::App, exe, args), None).unwrap().entries[0].args, args);
        }
        let bad = [
            with_args(EntryKind::App, r"C:\App\App.lnk", "-v"),
            with_args(EntryKind::App, r"shell:AppsFolder\x.exe", "-v"),
            with_args(EntryKind::Folder, r"C:\App", "-v"),
            with_args(EntryKind::Url, "https://example.com/a.exe", "-v"),
            with_args(EntryKind::App, exe, "a\nb"),
            with_args(EntryKind::App, exe, "a\0b"),
            with_args(EntryKind::App, exe, &"a".repeat(MAX_ARGS + 1)),
        ];
        for workspace in bad {
            assert_eq!(error(workspace), "these start parameters do not work");
        }
    }

    #[test]
    fn entries_and_hotkeys_are_limited() {
        let many = |count| workspace(vec![entry(EntryKind::Folder, r"C:\Work"); count]);
        let full = checked(many(MAX_ENTRIES), None).unwrap();
        assert_eq!(
            full.entries.iter().map(|entry| &entry.id).collect::<HashSet<_>>().len(),
            MAX_ENTRIES
        );
        assert_eq!(error(many(MAX_ENTRIES + 1)), "a workspace may have 30 entries");
        let with_hotkey = |hotkey: &str| Workspace {
            hotkey: hotkey.into(),
            ..many(1)
        };
        assert_eq!(checked(with_hotkey(" Ctrl+Alt+1 "), None).unwrap().hotkey, "Ctrl+Alt+1");
        for bad in ["A", "Shift+A", "Ctrl + A"] {
            assert_eq!(error(with_hotkey(bad)), "this is not a hotkey");
        }
    }

    #[test]
    fn places_are_brought_into_the_work_area() {
        let place = |x, y, w, h| WorkspaceWindow {
            x,
            y,
            w,
            h,
            ..WorkspaceWindow::default()
        };
        let after = |kind, target: &str, window| {
            let entry = WorkspaceEntry {
                window: Some(window),
                ..entry(kind, target)
            };
            let window = checked(workspace(vec![entry]), None).unwrap().entries.remove(0).window;
            window.map(|window| (window.x, window.y, window.w, window.h))
        };
        let folder = |window| after(EntryKind::Folder, r"C:\Work", window);
        assert_eq!(folder(place(0.25, 0.0, 0.5, 1.0)), Some((0.25, 0.0, 0.5, 1.0)));
        assert_eq!(folder(place(0.9, -1.0, 0.5, 0.0)), Some((0.5, 0.0, 0.5, 0.05)));
        assert_eq!(folder(place(f64::NAN, f64::INFINITY, f64::NAN, 1e300)), Some((0.0, 0.0, 1.0, 1.0)));
        assert_eq!(after(EntryKind::Url, "https://example.com/", place(0.0, 0.0, 1.0, 1.0)), None);
    }

    #[test]
    fn entries_without_a_name_get_one() {
        let cases = [
            (EntryKind::App, r"C:\Program Files\App\My App.v2.exe", "My App.v2"),
            (EntryKind::Folder, r"C:\Work\Plans\", "Plans"),
            (EntryKind::Folder, r"C:\", "C:"),
            (EntryKind::Url, "https://www.example.com:80/a", "www.example.com:80"),
        ];
        for (kind, target, name) in cases {
            let unnamed = WorkspaceEntry {
                name: " ".into(),
                ..entry(kind, target)
            };
            assert_eq!(checked(workspace(vec![unnamed]), None).unwrap().entries[0].name, name);
        }
    }

    #[test]
    fn the_ui_can_neither_confirm_nor_say_what_was_learned() {
        let sent = Workspace {
            confirmed: false,
            ..workspace(vec![WorkspaceEntry {
                identity: "forged".into(),
                ..entry(EntryKind::App, r"C:\App\app.exe")
            }])
        };
        let new = checked(sent.clone(), None).unwrap();
        assert!(new.confirmed, "the user made it here");
        assert_eq!(new.entries[0].identity, "");

        let mut stored = Workspace { confirmed: false, ..new };
        stored.entries[0].identity = "learned".into();
        let claimed = Workspace { confirmed: true, ..sent };
        let changed = checked(claimed.clone(), Some(&stored)).unwrap();
        assert!(!changed.confirmed, "only looking at it confirms it");
        assert_eq!(changed.entries[0].identity, "learned");

        let mut other = claimed;
        other.entries[0].target = r"C:\App\other.exe".into();
        assert_eq!(checked(other, Some(&stored)).unwrap().entries[0].identity, "", "another program");
    }

    #[test]
    fn nothing_from_outside_starts_by_itself() {
        let from_file = Workspace {
            hotkey: "Ctrl+Alt+1".into(),
            look: "../evil".into(),
            confirmed: true,
            ..workspace(vec![
                WorkspaceEntry {
                    identity: "claimed".into(),
                    args: "-v".into(),
                    ..entry(EntryKind::App, r"C:\App\app.exe")
                },
                entry(EntryKind::App, r"\\server\share\evil.exe"),
                entry(EntryKind::Url, "javascript:alert(1)"),
            ])
        };
        let nothing_left = workspace(vec![entry(EntryKind::App, "evil")]);
        let unnamed = Workspace {
            name: String::new(),
            ..from_file.clone()
        };
        let odd_hotkey = Workspace {
            hotkey: "nonsense".into(),
            id: "../x".into(),
            ..from_file.clone()
        };
        let list = from_outside(vec![from_file.clone(), nothing_left, unnamed, from_file, odd_hotkey]);
        let ids: Vec<_> = list.iter().map(|workspace| workspace.id.as_str()).collect();
        assert_eq!(ids, ["00ff00ff00ff00ff", "00ff00ff00ff00ff-2", "workspace"]);
        for workspace in &list {
            assert!(!workspace.confirmed && workspace.hotkey.is_empty() && workspace.look.is_empty());
            assert_eq!(workspace.entries.len(), 1);
            assert_eq!(
                (workspace.entries[0].args.as_str(), workspace.entries[0].identity.as_str()),
                ("-v", "")
            );
            workspace.validate().unwrap();
        }
        assert_eq!(from_outside(vec![workspace(Vec::new()); 50]).len(), MAX_WORKSPACES);
    }

    #[test]
    fn a_monitor_is_found_again() {
        let monitor = |name: &str, nth, index, primary| WorkspaceMonitor {
            name: name.into(),
            nth,
            index,
            primary,
        };
        let present = [monitor("A", 0, 0, true), monitor("B", 0, 1, false), monitor("B", 1, 2, false)];
        let find = |wanted: WorkspaceMonitor| find_monitor(&wanted, &present);
        assert_eq!(find(monitor("B", 1, 1, false)), Some(2), "the name and the order");
        assert_eq!(find(monitor("C", 0, 1, true)), Some(0), "the primary one");
        assert_eq!(find(monitor("C", 0, 1, false)), Some(1), "the same index");
        assert_eq!(find(monitor("C", 0, 7, false)), Some(0), "nothing fits");
        assert_eq!(find(WorkspaceMonitor::default()), Some(0));
        assert_eq!(find_monitor(&monitor("A", 0, 0, true), &[]), None);
        assert_eq!(find_monitor(&monitor("A", 0, 9, false), &[monitor("B", 0, 0, false)]), Some(0));
    }
}
