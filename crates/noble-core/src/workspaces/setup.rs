//! What happens while a workspace is set up: which window belongs to which entry, what has to be
//! started, where windows go and when to give up. Nothing here touches Windows. The caller shows the
//! desktop a few times per second and carries out the steps.
//!
//! The process that was started says little. Browsers, store apps and programs that run only once
//! show their window in another process, and some programs open through a launcher. So a window
//! counts by its program, and only what nobody else claims is given to an entry that is still
//! waiting. What such a window belongs to is learned for the next time.

use super::place::{area_for, is_in_place, Area, Screen};
use super::{EntryKind, WindowState, WorkspaceEntry, WorkspaceOutcome, WorkspaceResult};
use std::collections::{HashMap, HashSet};

const APPS_FOLDER: &str = r"shell:appsfolder\";

/// How long a program may take until its window is there. Development tools need this long after the
/// PC was switched on.
const PATIENCE_MS: u64 = 30_000;
/// Explorer is always running.
const FOLDER_PATIENCE_MS: u64 = 10_000;
/// Nobody waits longer for a window in total, however many entries wait for each other.
const LIMIT_MS: u64 = 120_000;
/// Starting takes as long as the user thinks about the question of Windows, which goes away by itself
/// after two minutes. What is still not back then hangs.
const START_LIMIT_MS: u64 = 180_000;
/// A window that might belong to an entry has to stand this long, a better one may still come.
const DOUBT_MS: u64 = 1_500;
/// Time for a program to react before its window is looked at again.
const CHECK_MS: u64 = 300;
/// Programs like to restore their own position shortly after their window is there.
const NEW_MS: u64 = 2_000;
/// A window without a border to drag may be a sign-in or an updater that gives way to the real one.
const FIXED_MS: u64 = 8_000;
/// A window that was seen once may be missing for a moment, for example while its title is empty.
const GONE_MS: u64 = 750;
const MAX_TRIES: u32 = 4;

/// A window of another program.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    pub hwnd: isize,
    pub pid: u32,
    /// App id of a store app, otherwise empty.
    pub app_id: String,
    pub exe: String,
    pub title: String,
    /// What a window of Explorer shows, one folder for each tab.
    pub folders: Vec<String>,
    pub focused: bool,
    pub state: WindowState,
    /// The visible frame, or for a maximized or minimized window the place it goes back to.
    pub area: Area,
    /// Where it is on the screen now.
    pub shown: Area,
    pub resizable: bool,
    /// Without a border and a title bar, such as a splash screen.
    pub bare: bool,
}

impl Seen {
    /// What `WorkspaceEntry::identity` holds for the program of this window.
    fn identity(&self) -> &str {
        if self.app_id.is_empty() {
            &self.exe
        } else {
            &self.app_id
        }
    }
}

/// Something the caller has to do now.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Start the entry with this index, then call [`Setup::started`].
    Start(usize),
    Place {
        entry: usize,
        hwnd: isize,
        state: WindowState,
        area: Area,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum Progress {
    Queued,
    /// The caller is starting it.
    Starting {
        since: u64,
    },
    /// It runs, but there is no window yet.
    Waiting {
        since: u64,
    },
    /// It has a window, which goes to its place and is watched for a moment.
    Placed(Placed),
    Done(WorkspaceOutcome),
}

#[derive(Debug, Clone, PartialEq)]
struct Placed {
    since: u64,
    tried_at: u64,
    tries: u32,
    missing_since: Option<u64>,
    /// When the program was started, unless the window was there before.
    started: Option<u64>,
}

struct Slot {
    entry: WorkspaceEntry,
    /// Path of the program behind the target, as far as it is known.
    origin: String,
    /// Names of files and folders in the parameters.
    words: Vec<String>,
    progress: Progress,
    /// Window and process, also after it is finished. Nobody else gets this window.
    window: Option<(isize, u32)>,
    /// The program of its window, when the entry does not name it yet.
    learned: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fit {
    Exact,
    /// From the folder of the program, or from anywhere when the folder says nothing.
    Doubtful,
}

impl Slot {
    /// `started` is the moment the program was started, unless its window was there before.
    fn take(&mut self, seen: &Seen, now: u64, started: Option<u64>) {
        // A folder and a target that is the program itself say enough.
        let (target, identity) = (self.store_id().unwrap_or(&self.entry.target), seen.identity());
        let is_clear = self.entry.kind == EntryKind::Folder || [target, &self.entry.identity].iter().any(|known| is_same(known, identity));
        self.learned = (!is_clear).then(|| identity.to_owned());
        self.window = Some((seen.hwnd, seen.pid));
        self.progress = Progress::Placed(Placed {
            since: now,
            tried_at: now,
            tries: 0,
            missing_since: None,
            started,
        });
    }

    /// An entry that only opens something has no place, and no state either.
    fn wanted_state(&self) -> WindowState {
        self.entry.window.as_ref().map_or(WindowState::Normal, |window| window.state)
    }

    fn store_id(&self) -> Option<&str> {
        let target = self.entry.target.as_str();
        let id = target.get(APPS_FOLDER.len()..)?;
        // Classic programs in the start menu have no exclamation mark.
        (target[..APPS_FOLDER.len()].eq_ignore_ascii_case(APPS_FOLDER) && id.contains('!')).then_some(id)
    }

    fn fit(&self, seen: &Seen) -> Option<Fit> {
        if self.entry.kind == EntryKind::Folder {
            let folder = without_end(&self.entry.target);
            return seen
                .folders
                .iter()
                .any(|shown| is_same(without_end(shown), folder))
                .then_some(Fit::Exact);
        }
        if self.entry.kind == EntryKind::Url || seen.identity().is_empty() {
            return None;
        }
        if let Some(id) = self.store_id() {
            let package = |id: &str| id.split('!').next().unwrap_or_default().to_lowercase();
            return if is_same(id, &seen.app_id) {
                Some(Fit::Exact)
            } else {
                // Another app of the same package.
                (package(id) == package(&seen.app_id)).then_some(Fit::Doubtful)
            };
        }
        let is_known = [&self.origin, &self.entry.identity]
            .iter()
            .any(|known| !known.is_empty() && (is_same(known, &seen.exe) || is_same(known, &seen.app_id)));
        if is_known {
            return Some(Fit::Exact);
        }
        (self.is_blind() || is_below(&seen.exe, folder_of(&self.origin))).then_some(Fit::Doubtful)
    }

    /// Nothing says where the window of this entry will come from: its program is unknown, or it is one of
    /// Windows, such as the command prompt, whose window belongs to a terminal.
    fn is_blind(&self) -> bool {
        self.store_id().is_none() && (self.origin.is_empty() || is_shared(&self.origin))
    }

    /// The title names a file or folder from the parameters.
    fn shows(&self, seen: &Seen) -> bool {
        let title = seen.title.to_lowercase();
        self.words.iter().any(|word| title.contains(word))
    }

    /// Their new windows could not be told apart.
    fn is_like(&self, other: &Self) -> bool {
        let program = |slot: &Self| match slot.entry.kind {
            EntryKind::Folder => "explorer.exe".to_owned(),
            _ if slot.origin.to_lowercase().ends_with(r"\explorer.exe") => "explorer.exe".to_owned(),
            _ => slot.store_id().unwrap_or(&slot.origin).to_lowercase(),
        };
        let both_folders = self.entry.kind == EntryKind::Folder && other.entry.kind == EntryKind::Folder;
        (self.is_blind() && other.is_blind() && !both_folders) || (program(self) == program(other) && !both_folders)
    }

    fn patience(&self) -> u64 {
        if self.entry.kind == EntryKind::Folder {
            FOLDER_PATIENCE_MS
        } else {
            PATIENCE_MS
        }
    }
}

fn is_same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn without_end(folder: &str) -> &str {
    folder.trim_end_matches(['\\', '/'])
}

/// With the backslash at its end.
fn folder_of(path: &str) -> &str {
    path.rfind('\\').map_or("", |end| &path[..=end])
}

fn is_below(path: &str, folder: &str) -> bool {
    !folder.is_empty() && path.to_lowercase().starts_with(&folder.to_lowercase())
}

/// Folders with many programs that have nothing to do with each other.
fn is_shared(path: &str) -> bool {
    let folder = folder_of(path).to_lowercase();
    let below_drive = folder.get(3..).unwrap_or_default();
    below_drive.is_empty()
        || ["windows\\", "program files\\windowsapps\\"]
            .iter()
            .any(|shared| below_drive.starts_with(shared))
        || ["program files\\", "program files (x86)\\"].contains(&below_drive)
        || folder.ends_with(r"\microsoft\windowsapps\")
}

/// Names of files and folders in the parameters, in lower case and without extension. Programs show them in
/// the title, which tells the window of one project from that of another.
fn words_in(args: &str) -> Vec<String> {
    let mut is_quoted = false;
    let parts = args.split(|c: char| {
        is_quoted ^= c == '"';
        c == '"' || (!is_quoted && (c.is_whitespace() || c == '='))
    });
    let word = |part: &str| {
        let drive = part
            .find(':')
            .filter(|colon| *colon > 0 && part[..*colon].ends_with(|c: char| c.is_ascii_alphabetic()))?;
        let rest = &part[drive + 1..];
        // `https://` has two of them.
        let is_path = rest.starts_with('\\') || (rest.starts_with('/') && !rest.starts_with("//"));
        let name = without_end(rest).rsplit(['\\', '/']).next()?;
        let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
        // Shorter names are in every second title.
        let is_long = |name: &&str| name.chars().count() >= 3;
        [stem, name].into_iter().find(is_long).filter(|_| is_path).map(str::to_lowercase)
    };
    parts.filter_map(word).collect()
}

/// One start of a workspace.
pub struct Setup {
    slots: Vec<Slot>,
    begin: u64,
    /// The windows that were there at the beginning, and the one that had the focus.
    known: HashSet<isize>,
    focused: Option<isize>,
    /// When every other window was seen for the first time.
    first_seen: HashMap<isize, u64>,
}

/// Why a window belongs to an entry.
type Reason<'a> = &'a dyn Fn(&Slot, &Seen) -> bool;

/// A window an entry got: id of the entry, window and process.
pub type Taken = (String, isize, u32);

impl Setup {
    /// `entries` come with the path of the program behind each target, or an empty text. `before` holds
    /// the windows of the last start. `now` are milliseconds of any clock.
    pub fn new(entries: Vec<(WorkspaceEntry, String)>, before: &[Taken], windows: &[Seen], screens: &[Screen], now: u64) -> Self {
        let slot = |(entry, origin): (WorkspaceEntry, String)| Slot {
            words: words_in(&entry.args),
            entry,
            origin,
            progress: Progress::Queued,
            window: None,
            learned: None,
        };
        let mut setup = Self {
            slots: entries.into_iter().map(slot).collect(),
            begin: now,
            known: windows.iter().map(|seen| seen.hwnd).collect(),
            focused: windows.iter().find(|seen| seen.focused).map(|seen| seen.hwnd),
            first_seen: HashMap::new(),
        };
        setup.claim_open(before, windows, screens, now);
        setup
    }

    /// Gives the windows that are open to the entries they fit, each one only once. The best reasons
    /// come first: had it the last time, is in the right place, shows the right file, is further in front.
    fn claim_open(&mut self, before: &[Taken], windows: &[Seen], screens: &[Screen], now: u64) {
        let had = |slot: &Slot, seen: &Seen| {
            let is_it = |(id, hwnd, pid): &Taken| *id == slot.entry.id && (*hwnd, *pid) == (seen.hwnd, seen.pid);
            before.iter().any(is_it)
        };
        let stands = |slot: &Slot, seen: &Seen| {
            let place = slot.entry.window.as_ref().and_then(|window| area_for(window, screens));
            slot.words.is_empty() && place.is_some_and(|(screen, area)| is_in_place(slot.wanted_state(), &area, screen, seen))
        };
        let shows = |slot: &Slot, seen: &Seen| slot.shows(seen);
        // With another file it is not what the user wants to see.
        let any = |slot: &Slot, _: &Seen| slot.words.is_empty();
        let reasons: [Reason; 4] = [&had, &stands, &shows, &any];
        // A folder is exact, while Explorer as a program takes any of its windows.
        let (folders, others): (Vec<_>, Vec<_>) =
            (0..self.slots.len()).partition(|index| self.slots[*index].entry.kind == EntryKind::Folder);
        for order in [folders, others] {
            for reason in reasons {
                for &index in &order {
                    let slot = &self.slots[index];
                    if slot.window.is_some() || slot.entry.window.is_none() {
                        continue;
                    }
                    let fits = |seen: &&Seen| slot.fit(seen) == Some(Fit::Exact) && reason(slot, seen);
                    if let Some(seen) = self.free(windows).into_iter().find(fits) {
                        self.slots[index].take(seen, now, None);
                    }
                }
            }
        }
        for slot in &mut self.slots {
            // There is nothing to move, so it is enough that the program is there.
            let is_open = |seen: &Seen| slot.fit(seen) == Some(Fit::Exact) && (slot.words.is_empty() || slot.shows(seen));
            if slot.entry.window.is_none() && windows.iter().any(is_open) {
                slot.progress = Progress::Done(WorkspaceOutcome::Opened);
            }
        }
    }

    /// Looks at the desktop and says what to do next.
    pub fn step(&mut self, now: u64, windows: &[Seen], screens: &[Screen]) -> Vec<Step> {
        for seen in windows.iter().filter(|seen| !self.known.contains(&seen.hwnd)) {
            self.first_seen.entry(seen.hwnd).or_insert(now);
        }
        for index in 0..self.slots.len() {
            self.find_window(index, now, windows);
        }
        let mut steps = Vec::new();
        // Entries are ordered from front to back, so the first one is placed and started last.
        for index in (0..self.slots.len()).rev() {
            steps.extend(self.check_place(index, now, windows, screens));
        }
        for index in (0..self.slots.len()).rev() {
            if self.slots[index].progress == Progress::Queued && self.may_start(index, now) {
                self.slots[index].progress = Progress::Starting { since: now };
                steps.push(Step::Start(index));
            }
        }
        steps
    }

    /// Two entries whose windows could be mixed up start one after the other.
    fn may_start(&self, index: usize, now: u64) -> bool {
        let slot = &self.slots[index];
        let is_under_way = |other: &Slot| matches!(other.progress, Progress::Starting { .. } | Progress::Waiting { .. });
        let waits_for = |other: &Slot| other.entry.window.is_some() && is_under_way(other) && slot.is_like(other);
        now >= self.begin + LIMIT_MS || slot.entry.window.is_none() || !self.slots.iter().any(waits_for)
    }

    /// The answer to [`Step::Start`].
    pub fn started(&mut self, index: usize, now: u64, is_running: bool) {
        let slot = &mut self.slots[index];
        if matches!(slot.progress, Progress::Starting { .. }) {
            slot.progress = match (is_running, &slot.entry.window) {
                (false, _) => Progress::Done(WorkspaceOutcome::Failed),
                (true, None) => Progress::Done(WorkspaceOutcome::Opened),
                (true, Some(_)) => Progress::Waiting { since: now },
            };
        }
    }

    /// Windows refused [`Step::Place`], because the window belongs to an administrator.
    pub fn denied(&mut self, index: usize) {
        self.slots[index].progress = Progress::Done(WorkspaceOutcome::Denied);
    }

    fn find_window(&mut self, index: usize, now: u64, windows: &[Seen]) {
        let slot = &self.slots[index];
        let (since, is_over) = match slot.progress {
            Progress::Starting { since } if now >= since + START_LIMIT_MS => {
                self.slots[index].progress = Progress::Done(WorkspaceOutcome::Failed);
                return;
            }
            Progress::Starting { since } => (since, false),
            Progress::Waiting { since } => (since, now >= (since + slot.patience()).min(self.begin + LIMIT_MS)),
            _ => return,
        };
        if slot.entry.window.is_none() {
            return;
        }
        let is_new = |seen: &Seen| !self.known.contains(&seen.hwnd);
        let is_exact = |seen: &Seen| slot.fit(seen) == Some(Fit::Exact);
        // Explorer may show a folder in a new tab of a window that was there.
        let is_folder = slot.entry.kind == EntryKind::Folder;
        let free = self.free(windows);
        let first = |fits: &dyn Fn(&Seen) -> bool| free.iter().copied().find(|seen| fits(seen));
        let found = first(&|seen| is_exact(seen) && (is_folder || is_new(seen)) && !seen.bare)
            .or_else(|| first(&|seen| is_new(seen) && !seen.bare && self.may_belong(slot, seen, now)))
            // Better the splash screen than nothing, and some programs have no other window.
            .or_else(|| first(&|seen| is_over && is_new(seen) && is_exact(seen)))
            .or_else(|| first(&|seen| !is_new(seen) && self.came_to_front(slot, seen, now.saturating_sub(since), is_over)));
        if let Some(seen) = found {
            self.slots[index].take(seen, now, Some(since));
        } else if is_folder && windows.iter().any(is_exact) {
            // The new tab lies in a window that belongs to another entry.
            self.slots[index].progress = Progress::Done(WorkspaceOutcome::Opened);
        } else if is_over {
            self.slots[index].progress = Progress::Done(WorkspaceOutcome::NoWindow);
        }
    }

    /// A new window that fits nobody exactly and has been there for a while.
    fn may_belong(&self, slot: &Slot, seen: &Seen, now: u64) -> bool {
        let stands = self.first_seen.get(&seen.hwnd).is_some_and(|since| now >= since + DOUBT_MS);
        stands && slot.fit(seen) == Some(Fit::Doubtful) && !self.slots.iter().any(|other| other.fit(seen) == Some(Fit::Exact))
    }

    /// A program that runs only once shows the window it has already instead of a new one.
    fn came_to_front(&self, slot: &Slot, seen: &Seen, waited: u64, is_over: bool) -> bool {
        let got_focus = seen.focused && self.focused != Some(seen.hwnd) && waited >= DOUBT_MS;
        match slot.fit(seen) {
            Some(Fit::Exact) => got_focus || is_over,
            // Any program could be in front here, so its folder has to fit.
            Some(Fit::Doubtful) => got_focus && !slot.is_blind(),
            None => false,
        }
    }

    fn check_place(&mut self, index: usize, now: u64, windows: &[Seen], screens: &[Screen]) -> Option<Step> {
        let slot = &mut self.slots[index];
        let state = slot.wanted_state();
        let Progress::Placed(placed) = &mut slot.progress else {
            return None;
        };
        let Some(seen) = windows.iter().find(|seen| Some((seen.hwnd, seen.pid)) == slot.window) else {
            let missing = *placed.missing_since.get_or_insert(now);
            if now >= missing + GONE_MS {
                slot.progress = match placed.started {
                    // A sign-in or an updater made way for the real window.
                    Some(since) => Progress::Waiting { since },
                    None => Progress::Done(WorkspaceOutcome::NoWindow),
                };
                (slot.window, slot.learned) = (None, None);
            }
            return None;
        };
        placed.missing_since = None;
        // Without a monitor there is nothing to do but to wait for one.
        let (screen, mut area) = area_for(slot.entry.window.as_ref()?, screens)?;
        if !seen.resizable {
            (area.w, area.h) = (seen.area.w, seen.area.h);
        }
        if placed.tries > 0 && now < placed.tried_at + CHECK_MS {
            return None;
        }
        // A window that is in its place already still has to come to the front.
        if placed.tries == 0 || (placed.tries < MAX_TRIES && !is_in_place(state, &area, screen, seen)) {
            placed.tries += 1;
            placed.tried_at = now;
            return Some(Step::Place {
                entry: index,
                hwnd: seen.hwnd,
                state,
                area,
            });
        }
        let was_open = self.known.contains(&seen.hwnd);
        let watched = match (was_open, seen.resizable) {
            (true, _) => 0,
            (false, true) => NEW_MS,
            (false, false) => FIXED_MS,
        };
        if now >= placed.since + watched {
            slot.progress = Progress::Done(if was_open {
                WorkspaceOutcome::Moved
            } else {
                WorkspaceOutcome::Started
            });
        }
        None
    }

    /// The windows that belong to no entry yet.
    fn free<'a>(&self, windows: &'a [Seen]) -> Vec<&'a Seen> {
        let is_taken = |seen: &Seen| self.slots.iter().any(|slot| slot.window.is_some_and(|(hwnd, _)| hwnd == seen.hwnd));
        windows.iter().filter(|seen| !is_taken(seen)).collect()
    }

    pub fn is_done(&self) -> bool {
        self.slots.iter().all(|slot| matches!(slot.progress, Progress::Done(_)))
    }

    /// What is finished, in the order of the entries.
    pub fn results(&self) -> Vec<WorkspaceResult> {
        let result = |slot: &Slot| match slot.progress {
            Progress::Done(outcome) => Some(WorkspaceResult {
                entry: slot.entry.id.clone(),
                name: slot.entry.name.clone(),
                outcome,
            }),
            _ => None,
        };
        self.slots.iter().filter_map(result).collect()
    }

    /// The windows of the entries, for the next start.
    pub fn taken(&self) -> Vec<Taken> {
        let taken = |slot: &Slot| slot.window.map(|(hwnd, pid)| (slot.entry.id.clone(), hwnd, pid));
        self.slots.iter().filter_map(taken).collect()
    }

    /// Id of an entry and the program its window belongs to, where the entry does not name it yet.
    pub fn learned(&self) -> Vec<(String, String)> {
        let learned = |slot: &Slot| Some((slot.entry.id.clone(), slot.learned.clone()?));
        self.slots.iter().filter_map(learned).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{screens, WorkspaceWindow};
    use super::*;
    use WorkspaceOutcome::{Denied, Failed, Moved, NoWindow, Opened, Started};

    const TICK: u64 = 250;
    const CHROME: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    const CODE: &str = r"C:\Users\a\AppData\Local\Programs\Microsoft VS Code\Code.exe";
    const WORD: &str = r"C:\Program Files\Microsoft Office\root\Office16\WINWORD.EXE";
    const EXCEL: &str = r"C:\Program Files\Microsoft Office\root\Office16\EXCEL.EXE";
    const CMD: &str = r"C:\Windows\System32\cmd.exe";
    const CALCULATOR: &str = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";

    fn window(hwnd: isize, exe: &str) -> Seen {
        let area = Area::new(300, 300, 640, 480);
        Seen {
            hwnd,
            pid: hwnd as u32 * 4,
            exe: exe.into(),
            title: format!("Window {hwnd}"),
            area,
            shown: area,
            resizable: true,
            ..Seen::default()
        }
    }

    /// The left or right half of the screen.
    fn half(x: f64) -> Option<WorkspaceWindow> {
        Some(WorkspaceWindow {
            x,
            w: 0.5,
            h: 1.0,
            ..WorkspaceWindow::default()
        })
    }

    fn app(id: &str, target: &str, window: Option<WorkspaceWindow>) -> WorkspaceEntry {
        WorkspaceEntry {
            id: id.into(),
            name: id.into(),
            target: target.into(),
            window,
            ..WorkspaceEntry::default()
        }
    }

    fn with_args(entry: WorkspaceEntry, args: &str) -> WorkspaceEntry {
        WorkspaceEntry {
            args: args.into(),
            ..entry
        }
    }

    fn folder(id: &str, target: &str) -> WorkspaceEntry {
        WorkspaceEntry {
            kind: EntryKind::Folder,
            ..app(id, target, half(0.0))
        }
    }

    type Event = Box<dyn Fn(&mut Vec<Seen>)>;

    /// A desktop where programs do what the test tells them.
    #[derive(Default)]
    struct Desktop {
        windows: Vec<Seen>,
        /// Index of the entry and what follows its start after some milliseconds.
        reactions: Vec<(usize, u64, Event)>,
        /// Entries that cannot be started, and entries whose window belongs to an administrator.
        broken: Vec<usize>,
        elevated: Vec<usize>,
        before: Vec<Taken>,
        starts: Vec<(u64, usize)>,
        places: Vec<(u64, usize, isize)>,
        took: u64,
    }

    impl Desktop {
        fn with(windows: impl IntoIterator<Item = Seen>) -> Self {
            Self {
                windows: windows.into_iter().collect(),
                ..Self::default()
            }
        }

        /// After the start of an entry a window shows up.
        fn shows(mut self, entry: usize, after: u64, window: Seen) -> Self {
            self.reactions
                .push((entry, after, Box::new(move |windows| windows.insert(0, window.clone()))));
            self
        }

        fn then(mut self, entry: usize, after: u64, event: impl Fn(&mut Vec<Seen>) + 'static) -> Self {
            self.reactions.push((entry, after, Box::new(event)));
            self
        }

        fn run(&mut self, entries: &[WorkspaceEntry]) -> Setup {
            // Programs are known by their path, links and entries of the start menu are not.
            let origin = |entry: &WorkspaceEntry| {
                if entry.target.ends_with(".lnk") {
                    String::new()
                } else {
                    entry.target.clone()
                }
            };
            self.run_from(entries.iter().map(|entry| (entry.clone(), origin(entry))).collect())
        }

        fn run_from(&mut self, entries: Vec<(WorkspaceEntry, String)>) -> Setup {
            let screens = screens([(String::new(), true, Area::new(0, 0, 2000, 1000), Area::new(0, 0, 2000, 1000))]);
            let mut setup = Setup::new(entries, &self.before, &self.windows, &screens, 0);
            let mut pending: Vec<(u64, usize)> = Vec::new();
            for now in (0..).step_by(TICK as usize) {
                assert!(now < 300_000, "it never ends");
                for (due, event) in std::mem::take(&mut pending) {
                    if due <= now {
                        self.reactions[event].2(&mut self.windows);
                    } else {
                        pending.push((due, event));
                    }
                }
                for step in setup.step(now, &self.windows, &screens) {
                    match step {
                        Step::Start(index) => {
                            self.starts.push((now, index));
                            setup.started(index, now, !self.broken.contains(&index));
                            let follows = self.reactions.iter().enumerate().filter(|(_, (entry, ..))| *entry == index);
                            pending.extend(follows.map(|(event, (_, after, _))| (now + after, event)));
                        }
                        Step::Place { entry, .. } if self.elevated.contains(&entry) => setup.denied(entry),
                        Step::Place { entry, hwnd, state, area } => {
                            self.places.push((now, entry, hwnd));
                            let window = self.windows.iter_mut().find(|window| window.hwnd == hwnd).unwrap();
                            (window.state, window.area, window.shown) = (state, area, area);
                        }
                    }
                }
                if setup.is_done() {
                    self.took = now;
                    return setup;
                }
            }
            unreachable!()
        }

        fn area(&self, hwnd: isize) -> Area {
            self.windows.iter().find(|window| window.hwnd == hwnd).unwrap().area
        }
    }

    fn outcomes(setup: &Setup) -> Vec<WorkspaceOutcome> {
        setup.results().into_iter().map(|result| result.outcome).collect()
    }

    const LEFT: Area = Area::new(0, 0, 1000, 1000);
    const RIGHT: Area = Area::new(1000, 0, 1000, 1000);

    #[test]
    fn open_windows_move_and_missing_programs_start() {
        let mut desktop = Desktop::with([window(1, CHROME), window(2, r"C:\Other\other.exe")]).shows(1, 900, window(3, CODE));
        let setup = desktop.run(&[app("a", CHROME, half(0.0)), app("b", CODE, half(0.5))]);
        assert_eq!(outcomes(&setup), [Moved, Started]);
        assert_eq!((desktop.area(1), desktop.area(3)), (LEFT, RIGHT));
        assert_eq!(desktop.area(2), window(2, "").area, "other windows stay where they are");
        assert_eq!(desktop.starts, [(0, 1)]);
        assert!(desktop.took < 4_000, "{}", desktop.took);
        assert!(setup.learned().is_empty());
    }

    #[test]
    fn a_second_start_starts_nothing_again() {
        let entries = [
            app("a", CHROME, half(0.0)),
            app("b", CHROME, half(0.5)),
            with_args(app("c", CMD, half(0.0)), r"/k C:\Tools\setup.bat"),
        ];
        let mut desktop = Desktop::default()
            .shows(0, 500, window(1, CHROME))
            .shows(1, 500, window(2, CHROME))
            .shows(2, 500, window(3, CMD));
        let first = desktop.run(&entries);
        assert_eq!(outcomes(&first), [Started; 3]);
        let places = [desktop.area(1), desktop.area(2)];
        desktop.before = first.taken();
        desktop.starts.clear();
        // The user has put the other window of the browser in front.
        desktop.windows.reverse();
        assert_eq!(outcomes(&desktop.run(&entries)), [Moved; 3]);
        assert!(desktop.starts.is_empty());
        assert_eq!([desktop.area(1), desktop.area(2)], places, "every entry keeps its window");
        // Without the memory of the last start the place decides.
        desktop.before.clear();
        assert_eq!(outcomes(&desktop.run(&entries[..2])), [Moved; 2]);
        assert_eq!([desktop.area(1), desktop.area(2)], places);
    }

    #[test]
    fn a_handle_that_was_used_again_is_not_remembered() {
        let mut desktop = Desktop::with([window(1, CHROME), window(2, CHROME)]);
        desktop.before = vec![("b".into(), 1, 999)];
        desktop.run(&[app("a", CHROME, half(0.0)), app("b", CHROME, half(0.5))]);
        assert_eq!((desktop.area(1), desktop.area(2)), (LEFT, RIGHT));
    }

    #[test]
    fn the_same_program_opens_one_window_after_the_other() {
        let entries = [
            with_args(app("a", CODE, half(0.0)), r"C:\Work\alpha"),
            with_args(app("b", CODE, half(0.5)), r#""C:\Work\beta""#),
        ];
        // The second one is faster, and both have a title that says nothing yet.
        let mut desktop = Desktop::default().shows(0, 2_000, window(1, CODE)).shows(1, 300, window(2, CODE));
        assert_eq!(outcomes(&desktop.run(&entries)), [Started, Started]);
        assert_eq!((desktop.area(1), desktop.area(2)), (LEFT, RIGHT));
        assert_eq!(
            desktop.starts.iter().map(|(_, entry)| *entry).collect::<Vec<_>>(),
            [1, 0],
            "the front one last"
        );
    }

    #[test]
    fn parameters_choose_the_window() {
        let titled = |hwnd, title: &str| Seen {
            title: title.into(),
            ..window(hwnd, CODE)
        };
        let entries = [with_args(app("a", CODE, half(0.5)), r"-n C:\Work\alpha\")];
        let mut desktop = Desktop::with([
            titled(1, "beta - Visual Studio Code"),
            titled(2, "main.rs - Alpha - Visual Studio Code"),
        ]);
        assert_eq!(outcomes(&desktop.run(&entries)), [Moved]);
        assert_eq!(desktop.area(2), RIGHT);
        // Only another project is open, so the right one is opened.
        let mut desktop = Desktop::with([titled(1, "beta - Visual Studio Code")]).shows(0, 700, titled(3, "alpha - Visual Studio Code"));
        assert_eq!(outcomes(&desktop.run(&entries)), [Started]);
        assert_eq!((desktop.area(1), desktop.area(3)), (window(1, "").area, RIGHT));
    }

    #[test]
    fn a_program_that_runs_only_once_shows_its_old_window() {
        let entries = [with_args(app("a", CODE, half(0.0)), r"C:\Work\alpha")];
        let mut desktop = Desktop::with([window(9, CHROME), window(1, CODE)]).then(0, 2_000, |windows| windows[1].focused = true);
        desktop.windows[0].focused = true;
        assert_eq!(outcomes(&desktop.run(&entries)), [Moved]);
        assert!(desktop.took < 4_000, "{}", desktop.took);
        // It stays in the back, so its window is only taken when nothing else came.
        let mut desktop = Desktop::with([window(1, CODE)]);
        assert_eq!(outcomes(&desktop.run(&entries)), [Moved]);
        assert!(desktop.took >= PATIENCE_MS);
    }

    #[test]
    fn a_late_window_is_still_placed_and_a_missing_one_reported() {
        let mut desktop = Desktop::default().shows(0, 28_000, window(1, CODE));
        assert_eq!(
            outcomes(&desktop.run(&[app("a", CODE, half(0.5)), app("b", CHROME, half(0.0))])),
            [Started, NoWindow]
        );
        assert_eq!(desktop.area(1), RIGHT);
        let mut desktop = Desktop::default();
        assert_eq!(outcomes(&desktop.run(&[app("a", CODE, half(0.5))])), [NoWindow]);
        assert_eq!(desktop.took, PATIENCE_MS);
    }

    #[test]
    fn many_programs_without_a_window_do_not_take_forever() {
        let entries: Vec<_> = (0..30).map(|n| app(&n.to_string(), r"C:\Links\a.lnk", half(0.0))).collect();
        let mut desktop = Desktop::default();
        assert_eq!(outcomes(&desktop.run(&entries)), [NoWindow; 30]);
        assert_eq!(desktop.starts.len(), 30, "every one is started all the same");
        assert!(desktop.took <= LIMIT_MS + 2 * TICK, "{}", desktop.took);
    }

    #[test]
    fn a_splash_screen_is_not_the_window() {
        let splash = Seen {
            bare: true,
            resizable: false,
            ..window(1, CODE)
        };
        let mut desktop = Desktop::default()
            .shows(0, 300, splash.clone())
            .then(0, 5_000, |windows| windows[0] = window(2, CODE));
        assert_eq!(outcomes(&desktop.run(&[app("a", CODE, half(0.5))])), [Started]);
        assert_eq!(desktop.area(2), RIGHT);
        // For a program with nothing else it is the window after all. Its size stays.
        let mut desktop = Desktop::default().shows(0, 300, splash);
        assert_eq!(outcomes(&desktop.run(&[app("a", CODE, half(0.5))])), [Started]);
        assert_eq!(desktop.area(1), Area::new(1000, 0, 640, 480));
    }

    #[test]
    fn a_sign_in_gives_way_to_the_real_window() {
        let sign_in = Seen {
            resizable: false,
            ..window(1, CODE)
        };
        let mut desktop = Desktop::default()
            .shows(0, 300, sign_in)
            .then(0, 6_000, |windows| windows.clear())
            .shows(0, 9_000, window(2, CODE));
        assert_eq!(outcomes(&desktop.run(&[app("a", CODE, half(0.5))])), [Started]);
        assert_eq!(desktop.area(2), RIGHT);
    }

    #[test]
    fn a_window_that_is_missing_for_a_moment_is_kept() {
        let mut desktop = Desktop::default()
            .shows(0, 300, window(1, CODE))
            .then(0, 800, |windows| windows.clear())
            .then(0, 1_300, |windows| windows.push(window(1, CODE)));
        assert_eq!(outcomes(&desktop.run(&[app("a", CODE, half(0.5))])), [Started]);
        assert_eq!(desktop.area(1), RIGHT);
        // Closed by the user while it was moved.
        let mut desktop = Desktop::with([window(1, CODE), window(2, CHROME)])
            .shows(1, 0, window(3, CMD))
            .then(1, 0, |windows| windows.retain(|w| w.hwnd != 1));
        assert_eq!(
            outcomes(&desktop.run(&[app("a", CODE, half(0.5)), app("b", CMD, half(0.0))]))[0],
            NoWindow
        );
    }

    #[test]
    fn a_program_that_moves_its_window_back_is_corrected() {
        let back = |windows: &mut Vec<Seen>| windows[0].area = Area::new(7, 7, 500, 500);
        let mut desktop = Desktop::default().shows(0, 250, window(1, CODE)).then(0, 1_250, back);
        desktop.run(&[app("a", CODE, half(0.5))]);
        assert_eq!(desktop.area(1), RIGHT);
        assert_eq!(desktop.places.len(), 2);
    }

    #[test]
    fn a_window_that_refuses_its_size_is_left_alone() {
        let mut desktop = Desktop::with([window(1, CODE)]);
        let entry = app("a", CODE, half(0.5));
        let screens = screens([(String::new(), true, Area::new(0, 0, 2000, 1000), Area::new(0, 0, 2000, 1000))]);
        let mut setup = Setup::new(vec![(entry, CODE.into())], &[], &desktop.windows, &screens, 0);
        let places = (0..20)
            .map(|tick| setup.step(tick * TICK, &desktop.windows, &screens).len())
            .sum::<usize>();
        assert_eq!(places, MAX_TRIES as usize);
        assert_eq!(outcomes(&setup), [Moved]);
        // A window in its place is only brought to the front.
        desktop.windows[0].area = RIGHT;
        desktop.run(&[app("a", CODE, half(0.5))]);
        assert_eq!(desktop.places.len(), 1);
    }

    #[test]
    fn a_launcher_is_recognised_by_its_folder_and_remembered() {
        let (launcher, real) = (
            r"C:\Users\a\AppData\Local\Discord\Update.exe",
            r"C:\Users\a\AppData\Local\Discord\app-1.0.9\Discord.exe",
        );
        let entry = app("a", r"C:\Menu\Discord.lnk", half(0.5));
        let mut desktop = Desktop::with([])
            .shows(0, 1_000, window(7, r"C:\Other\other.exe"))
            .shows(0, 2_000, window(1, real));
        let setup = desktop.run_from(vec![(entry.clone(), launcher.into())]);
        assert_eq!(outcomes(&setup), [Started]);
        assert_eq!(desktop.area(1), RIGHT);
        assert_eq!(setup.learned(), [("a".to_owned(), real.to_owned())]);
        // Now the open window is found.
        let known = WorkspaceEntry {
            identity: real.into(),
            ..entry.clone()
        };
        let mut desktop = Desktop::with([window(1, real)]);
        assert_eq!(outcomes(&desktop.run_from(vec![(known.clone(), launcher.into())])), [Moved]);
        // After an update it lives in another folder, which is learned anew.
        let newer = real.replace("1.0.9", "1.0.10");
        let mut desktop = Desktop::default().shows(0, 1_000, window(1, &newer));
        assert_eq!(
            desktop.run_from(vec![(known, launcher.into())]).learned(),
            [("a".to_owned(), newer)]
        );
        // Open already, but not known yet: the launcher brings it to the front.
        let mut desktop = Desktop::with([window(1, real)]).then(0, 1_000, |windows| windows[0].focused = true);
        let setup = desktop.run_from(vec![(entry, launcher.into())]);
        assert_eq!((outcomes(&setup), setup.learned().len()), (vec![Moved], 1));
    }

    #[test]
    fn a_program_from_the_start_menu_is_named_for_the_next_capture() {
        let classic = app("a", r"shell:AppsFolder\Microsoft.Office.WINWORD.EXE.15", half(0.5));
        let mut desktop = Desktop::with([window(1, WORD)]);
        let setup = desktop.run_from(vec![(classic.clone(), WORD.into())]);
        assert_eq!(
            (outcomes(&setup), setup.learned()),
            (vec![Moved], vec![("a".to_owned(), WORD.to_owned())])
        );
        let known = WorkspaceEntry {
            identity: WORD.into(),
            ..classic
        };
        assert!(desktop.run_from(vec![(known, WORD.into())]).learned().is_empty());
        // The id of a store app is its identity already.
        let store = app("a", &format!(r"shell:AppsFolder\{CALCULATOR}"), half(0.5));
        let calculator = Seen {
            app_id: CALCULATOR.into(),
            ..window(1, r"C:\Windows\System32\ApplicationFrameHost.exe")
        };
        let setup = Desktop::with([calculator]).run_from(vec![(store, String::new())]);
        assert_eq!((outcomes(&setup), setup.learned().len()), (vec![Moved], 0));
    }

    #[test]
    fn programs_in_one_folder_are_not_mixed_up() {
        let mut desktop = Desktop::with([window(1, EXCEL)]).shows(0, 3_000, window(2, WORD));
        assert_eq!(outcomes(&desktop.run(&[app("a", WORD, half(0.5))])), [Started]);
        assert_eq!((desktop.area(1), desktop.area(2)), (window(1, "").area, RIGHT));
        let mut desktop = Desktop::default().shows(0, 4_000, window(2, WORD)).shows(1, 500, window(1, EXCEL));
        assert_eq!(
            outcomes(&desktop.run(&[app("a", WORD, half(0.5)), app("b", EXCEL, half(0.0))])),
            [Started, Started]
        );
        assert_eq!((desktop.area(1), desktop.area(2)), (LEFT, RIGHT));
    }

    #[test]
    fn a_command_prompt_may_open_in_a_terminal() {
        let terminal = Seen {
            app_id: "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".into(),
            ..window(1, r"C:\Program Files\WindowsApps\Terminal\WindowsTerminal.exe")
        };
        let entries = [app("a", CMD, half(0.0)), app("b", CHROME, half(0.5))];
        let mut desktop = Desktop::default().shows(0, 500, terminal.clone()).shows(1, 250, window(2, CHROME));
        let setup = desktop.run(&entries);
        assert_eq!(outcomes(&setup), [Started, Started]);
        assert_eq!((desktop.area(1), desktop.area(2)), (LEFT, RIGHT));
        assert_eq!(setup.learned(), [("a".to_owned(), terminal.app_id.clone())]);
        // A window that was there already stays out of it, even in front.
        let mut desktop = Desktop::with([window(5, r"C:\Other\other.exe")]).then(0, 2_000, |windows| windows[0].focused = true);
        assert_eq!(outcomes(&desktop.run(&entries[..1])), [NoWindow]);
    }

    #[test]
    fn unknown_programs_start_one_after_the_other() {
        let (one, two) = (r"C:\One\one.exe", r"C:\Two\two.exe");
        let entries = [app("a", r"C:\Menu\one.lnk", half(0.0)), app("b", r"C:\Menu\two.lnk", half(0.5))];
        let mut desktop = Desktop::default().shows(0, 1_500, window(1, one)).shows(1, 500, window(2, two));
        let setup = desktop.run(&entries);
        assert_eq!(
            setup.learned(),
            [("a".to_owned(), one.to_owned()), ("b".to_owned(), two.to_owned())]
        );
        assert_eq!((desktop.area(1), desktop.area(2)), (LEFT, RIGHT));
    }

    #[test]
    fn store_apps_go_by_their_id() {
        let calculator = Seen {
            app_id: CALCULATOR.into(),
            ..window(1, r"C:\Program Files\WindowsApps\Calculator\CalculatorApp.exe")
        };
        let entry = app("a", &format!(r"shell:AppsFolder\{}", CALCULATOR.to_lowercase()), half(0.5));
        let mut desktop = Desktop::with([window(2, r"C:\Program Files\WindowsApps\Photos\Photos.exe"), calculator.clone()]);
        assert_eq!(outcomes(&desktop.run_from(vec![(entry.clone(), String::new())])), [Moved]);
        let mut desktop = Desktop::default()
            .shows(0, 250, window(3, r"C:\Other\other.exe"))
            .shows(0, 3_000, calculator);
        let setup = desktop.run_from(vec![(entry, String::new())]);
        assert_eq!((outcomes(&setup), desktop.area(1)), (vec![Started], RIGHT));
        assert!(setup.learned().is_empty());
    }

    #[test]
    fn folders_go_by_what_explorer_shows() {
        let explorer = r"C:\Windows\explorer.exe";
        let shows = |hwnd, folders: &[&str]| Seen {
            folders: folders.iter().map(|folder| folder.to_string()).collect(),
            ..window(hwnd, explorer)
        };
        let entries = [app("x", explorer, half(0.5)), folder("a", r"C:\Work\"), folder("b", r"D:\Music")];
        let mut desktop = Desktop::with([shows(1, &[r"c:\work"]), shows(2, &[])]).shows(2, 500, shows(3, &[r"D:\Music"]));
        assert_eq!(outcomes(&desktop.run(&entries)), [Moved, Moved, Started]);
        assert_eq!((desktop.area(1), desktop.area(2), desktop.area(3)), (LEFT, RIGHT, LEFT));
        // As a new tab in the window that is there.
        let mut desktop = Desktop::with([shows(1, &[r"C:\Work"])]).then(1, 500, |windows| windows[0].folders.push(r"D:\Music".into()));
        assert_eq!(outcomes(&desktop.run(&entries[1..])), [Moved, Opened]);
        let mut desktop = Desktop::with([shows(1, &[r"C:\Else"])]).then(0, 500, |windows| windows[0].folders.push(r"D:\Music".into()));
        assert_eq!(outcomes(&desktop.run(&entries[2..])), [Moved]);
    }

    #[test]
    fn what_has_no_place_is_only_opened() {
        let page = WorkspaceEntry {
            kind: EntryKind::Url,
            ..app("u", "https://example.com/", None)
        };
        let entries = [app("a", CHROME, None), app("b", CODE, None), page];
        let mut desktop = Desktop::with([window(1, CHROME)]);
        assert_eq!(outcomes(&desktop.run(&entries)), [Opened; 3]);
        assert_eq!(
            desktop.starts,
            [(0, 2), (0, 1)],
            "an open program is not started again, a page always"
        );
        assert!(desktop.places.is_empty());
        assert!(desktop.took < 1_000);
    }

    #[test]
    fn a_start_that_never_comes_back_ends() {
        let screens = screens([(String::new(), true, LEFT, LEFT)]);
        let entry = |id: &str, window| (app(id, CHROME, window), CHROME.to_owned());
        let mut setup = Setup::new(vec![entry("a", half(0.0)), entry("b", None)], &[], &[], &screens, 0);
        assert_eq!(setup.step(0, &[], &screens).len(), 2);
        setup.step(START_LIMIT_MS - 1, &[], &screens);
        assert!(!setup.is_done(), "the user may still be asked by Windows");
        setup.step(START_LIMIT_MS, &[], &screens);
        assert_eq!(outcomes(&setup), [Failed, Failed]);
        setup.started(0, START_LIMIT_MS, true);
        assert!(setup.is_done(), "too late");
    }

    #[test]
    fn administrators_and_broken_programs_are_reported() {
        let mut desktop = Desktop::with([window(1, CHROME)]);
        (desktop.elevated, desktop.broken) = (vec![0], vec![1]);
        let setup = desktop.run(&[app("a", CHROME, half(0.0)), app("b", CODE, half(0.5))]);
        assert_eq!(outcomes(&setup), [Denied, Failed]);
        assert!(desktop.took < 1_000);
    }

    #[test]
    fn an_empty_workspace_is_done_at_once() {
        let mut desktop = Desktop::with([window(1, CHROME)]);
        assert!(desktop.run(&[]).results().is_empty());
        assert_eq!(desktop.took, 0);
    }

    #[test]
    fn without_a_monitor_it_waits() {
        let entry = app("a", CODE, half(0.5));
        let windows = [window(1, CODE)];
        let mut setup = Setup::new(vec![(entry, CODE.into())], &[], &windows, &[], 0);
        assert!(setup.step(0, &windows, &[]).is_empty());
        assert!(setup.step(60_000, &windows, &[]).is_empty());
        let screens = screens([(String::new(), true, Area::new(0, 0, 2000, 1000), Area::new(0, 0, 2000, 1000))]);
        assert_eq!(setup.step(60_250, &windows, &screens).len(), 1);
    }

    #[test]
    fn words_come_from_paths_in_the_parameters() {
        assert_eq!(words_in(r#"--project-file="D:\My Lab\Ziel 1.burp" -v"#), ["ziel 1"]);
        assert_eq!(
            words_in(r#""C:\Projekte\Noble Desktop\" C:/work/notes.txt"#),
            ["noble desktop", "notes"]
        );
        assert_eq!(words_in(r"C:\Work\a.toml"), ["a.toml"]);
        for none in [
            "",
            "-n --new-window https://example.com/page",
            r"C:\",
            r"C:\ab",
            "--profile-directory=\"Profile 1\"",
            "x:y",
            ":\\",
            "\"",
        ] {
            assert!(words_in(none).is_empty(), "{none}");
        }
    }

    #[test]
    fn folders_with_many_programs_say_nothing() {
        for shared in [
            CMD,
            r"C:\tool.exe",
            r"c:\program files\tool.exe",
            r"C:\Program Files\WindowsApps\A\a.exe",
            r"C:\Users\a\AppData\Local\Microsoft\WindowsApps\wt.exe",
            "",
        ] {
            assert!(is_shared(shared), "{shared}");
        }
        for own in [CHROME, CODE, r"D:\Tools\Burp\burp.exe"] {
            assert!(!is_shared(own), "{own}");
        }
    }
}
