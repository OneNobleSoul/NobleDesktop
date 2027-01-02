//! Setting up a workspace and the way back.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::{sleep, Builder};
use std::time::{Duration, Instant};

use noble_core::model::{Appearance, Settings};
use noble_core::store::write_atomic;
use noble_core::workspaces::{
    EntryKind, Setup, Step, Taken, WindowState, Workspace, WorkspaceEntry, WorkspaceOutcome, WorkspaceResult, WorkspaceState,
};
use noble_win::appwindows::{self, Placement};
use noble_win::{apps, WinError};
use tauri::{AppHandle, Emitter, Manager};

use super::desktop;
use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, now_ms, AppState, Paths};
use crate::windows::{self, HUB};
use crate::{actions, services, sync, tray};

const TICK: Duration = Duration::from_millis(250);
/// Time for the programs to move their windows back before they are looked at again.
const BACK_TICK: Duration = Duration::from_millis(400);
const BACK_TRIES: u32 = 5;

/// The workspace that is being set up, or was last.
#[derive(Default)]
pub struct Run {
    state: WorkspaceState,
    /// Windows are moved, for a start or for the way back.
    is_busy: bool,
    /// The windows every workspace had the last time.
    taken: HashMap<String, Vec<Taken>>,
    /// What the last start has changed.
    moved: Vec<Moved>,
    look: Option<LookChange>,
}

/// A window that was open before the start.
#[derive(Clone)]
struct Moved {
    /// 0 is the one in front.
    order: usize,
    hwnd: isize,
    before: Placement,
}

/// Appearance and active look.
type Face = (Appearance, Option<String>);

struct LookChange {
    before: Face,
    after: Face,
}

impl Run {
    /// Remembers which workspace was started last, for the quick settings.
    pub fn open(paths: &Paths) -> Self {
        let last = std::fs::read_to_string(last_file(paths)).unwrap_or_default();
        Self {
            state: WorkspaceState {
                last,
                ..WorkspaceState::default()
            },
            ..Self::default()
        }
    }
}

fn last_file(paths: &Paths) -> std::path::PathBuf {
    paths.data.join("workspace-last.txt")
}

pub fn state(app: &AppHandle) -> WorkspaceState {
    let state = app.state::<AppState>();
    let mut now = lock(&state.workspace_run).state.clone();
    // It may have been deleted, or the file is from another version.
    if !lock(&state.workspaces).list().iter().any(|workspace| workspace.id == now.last) {
        now.last.clear();
    }
    now
}

/// Changes the state and tells all windows.
fn change(app: &AppHandle, change: impl FnOnce(&mut Run)) {
    change(&mut lock(&app.state::<AppState>().workspace_run));
    let _ = app.emit("workspace:state", state(app));
}

/// Refuses a second job at the same time.
fn begin(run: &mut Run) -> Result<()> {
    if run.is_busy {
        return Err(AppError::msg("another workspace is being set up"));
    }
    run.is_busy = true;
    Ok(())
}

/// Starts a workspace the caller has checked, and returns at once.
pub fn start(app: &AppHandle, workspace: Workspace) -> Result<()> {
    let state = app.state::<AppState>();
    let before = {
        let mut run = lock(&state.workspace_run);
        begin(&mut run)?;
        run.moved.clear();
        run.look = None;
        run.state = WorkspaceState {
            running: workspace.id.clone(),
            last: workspace.id.clone(),
            ..WorkspaceState::default()
        };
        run.taken.get(&workspace.id).cloned().unwrap_or_default()
    };
    change(app, |_| {});
    let handle = app.clone();
    let spawned = Builder::new().name("workspace".into()).spawn(move || {
        let (id, name) = (workspace.id.clone(), workspace.name.clone());
        if let Err(error) = write_atomic(&last_file(&handle.state::<AppState>().paths), id.as_bytes()) {
            log!("workspace: the last one is not remembered: {error}");
        }
        let results = catch_unwind(AssertUnwindSafe(|| set_up(&handle, workspace, &before)));
        finish(&handle, &id, &name, results.unwrap_or_default());
    });
    if let Err(error) = spawned {
        change(app, |run| {
            run.is_busy = false;
            run.state.running.clear();
        });
        return Err(error.into());
    }
    Ok(())
}

/// Nothing may stay blocked, whatever happened before.
fn finish(app: &AppHandle, id: &str, name: &str, results: Vec<WorkspaceResult>) {
    change(app, |run| {
        run.is_busy = false;
        run.state.running.clear();
        run.state.can_undo = !run.moved.is_empty() || run.look.is_some();
    });
    let count = |wanted: WorkspaceOutcome| results.iter().filter(|result| result.outcome == wanted).count();
    let (late, denied, failed) = (
        count(WorkspaceOutcome::NoWindow),
        count(WorkspaceOutcome::Denied),
        count(WorkspaceOutcome::Failed),
    );
    if late + denied + failed > 0 {
        log!(
            "workspace {id}: {} entries, {late} without a window, {denied} denied, {failed} failed",
            results.len()
        );
    }
    let is_hub_in_front = app.get_webview_window(HUB).is_some_and(|hub| windows::is_focused(&hub));
    let german = tray::is_german(&app.state::<AppState>().settings());
    if let Some(text) = problem(name, &results, german).filter(|_| !is_hub_in_front) {
        services::say(app, text);
    }
}

/// What the user has to know when the page of the workspaces is not open.
fn problem(workspace: &str, results: &[WorkspaceResult], german: bool) -> Option<String> {
    use WorkspaceOutcome::{Denied, Failed, NoWindow};
    let problems: Vec<_> = results
        .iter()
        .filter(|result| matches!(result.outcome, Denied | Failed | NoWindow))
        .collect();
    let (first, others) = problems.split_first()?;
    let name = &first.name;
    Some(match (others.len(), first.outcome, german) {
        (0, NoWindow, true) => format!("{name} läuft, aber sein Fenster kam nicht rechtzeitig."),
        (0, NoWindow, false) => format!("{name} is running, but its window did not appear in time."),
        (0, Denied, true) => format!("{name} läuft als Administrator. Windows lässt es nicht verschieben."),
        (0, Denied, false) => format!("{name} runs as administrator. Windows does not allow moving it."),
        (0, _, true) => format!("{name} ließ sich nicht starten."),
        (0, _, false) => format!("{name} could not be started."),
        (more, _, true) => format!("{workspace}: Bei {} Programmen hat es nicht geklappt.", more + 1),
        (more, _, false) => format!("{workspace}: {} programs did not work.", more + 1),
    })
}

fn set_up(app: &AppHandle, workspace: Workspace, before: &[Taken]) -> Vec<WorkspaceResult> {
    change_look(app, &workspace.look);
    let clock = Instant::now();
    let now = || clock.elapsed().as_millis() as u64;
    let with_folders = workspace.entries.iter().any(|entry| entry.kind == EntryKind::Folder);
    let look = || {
        let windows = desktop::windows(with_folders);
        let placements: Vec<(isize, Placement)> = windows.iter().map(|(window, placement, _)| (window.hwnd, *placement)).collect();
        (windows.into_iter().map(desktop::seen).collect::<Vec<_>>(), placements)
    };
    let origins = workspace.entries.iter().map(|entry| (entry.clone(), origin(entry))).collect();
    let (windows, known) = look();
    let mut setup = Setup::new(origins, before, &windows, &desktop::screens(), now());
    let (orders, answers) = launcher(workspace.entries.clone());

    let mut reported = Vec::new();
    loop {
        for (index, is_running) in answers.try_iter() {
            setup.started(index, now(), is_running);
        }
        for step in setup.step(now(), &look().0, &desktop::screens()) {
            match step {
                Step::Start(index) => {
                    if orders.send(index).is_err() {
                        setup.started(index, now(), false);
                    }
                }
                Step::Place { entry, hwnd, state, area } => {
                    remember(app, hwnd, &known);
                    // Any other error means that the window is gone, and the next look will show it.
                    if let Err(WinError::Denied) = appwindows::place(hwnd, state, desktop::rect(area)) {
                        setup.denied(entry);
                    }
                }
            }
        }
        let results = setup.results();
        if results != reported {
            reported.clone_from(&results);
            change(app, |run| run.state.results = results);
        }
        if setup.is_done() {
            break;
        }
        sleep(TICK);
    }
    let state = app.state::<AppState>();
    lock(&state.workspace_run).taken.insert(workspace.id.clone(), setup.taken());
    learn(&state, &workspace, &setup.learned());
    reported
}

/// The program whose windows an entry will get, as far as it can be known before.
fn origin(entry: &WorkspaceEntry) -> String {
    match entry.kind {
        EntryKind::App => apps::program_behind(&apps::newest_version(&entry.target)).unwrap_or_default(),
        EntryKind::Folder | EntryKind::Url => String::new(),
    }
}

/// Starts programs one after the other beside the windows, because the question for the rights of an
/// administrator blocks until it is answered. Ends together with the sender.
fn launcher(entries: Vec<WorkspaceEntry>) -> (Sender<usize>, Receiver<(usize, bool)>) {
    let (orders, todo) = channel::<usize>();
    let (done, answers) = channel();
    let spawned = Builder::new().name("workspace-start".into()).spawn(move || {
        for index in todo {
            let result = catch_unwind(AssertUnwindSafe(|| launch(&entries[index])));
            if done.send((index, result.unwrap_or(false))).is_err() {
                break;
            }
        }
    });
    if let Err(error) = spawned {
        log!("workspace: no thread to start programs: {error}");
    }
    (orders, answers)
}

/// The text of an error may hold a path, so only the code of Windows is logged.
fn launch(entry: &WorkspaceEntry) -> bool {
    let result = match entry.kind {
        EntryKind::App => apps::launch_with(&apps::newest_version(&entry.target), &entry.args),
        EntryKind::Folder => apps::open_folder(&entry.target),
        EntryKind::Url => apps::open_url(&entry.target),
    };
    if let Err(WinError::Api { what, code }) = &result {
        log!("workspace: {what} failed (0x{code:08X})");
    }
    result.is_ok()
}

/// Keeps where a window was, unless it came with this start.
fn remember(app: &AppHandle, hwnd: isize, known: &[(isize, Placement)]) {
    let Some(order) = known.iter().position(|(other, _)| *other == hwnd) else {
        return;
    };
    let state = app.state::<AppState>();
    let mut run = lock(&state.workspace_run);
    if !run.moved.iter().any(|moved| moved.hwnd == hwnd) {
        let before = known[order].1;
        run.moved.push(Moved { order, hwnd, before });
    }
}

/// Next time the windows of these entries are known from the start.
fn learn(state: &AppState, workspace: &Workspace, learned: &[(String, String)]) {
    if learned.is_empty() {
        return;
    }
    let mut all = lock(&state.workspaces);
    // The user may have changed or deleted it meanwhile.
    let Some(stored) = all.list().iter().find(|stored| stored.id == workspace.id) else {
        return;
    };
    let mut next = stored.clone();
    for (id, identity) in learned {
        let was = workspace.entries.iter().find(|entry| entry.id == *id);
        let now = next.entries.iter_mut().find(|entry| entry.id == *id);
        if let (Some(was), Some(now)) = (was, now) {
            if was.target == now.target {
                now.identity.clone_from(identity);
            }
        }
    }
    let saved = serde_json::to_value(next).map_err(|error| AppError::msg(error.to_string()));
    if let Err(error) = saved.and_then(|next| Ok(all.save(next, now_ms())?)) {
        log!("workspace: what was learned is not saved: {error}");
    }
}

fn face(settings: &Settings) -> Face {
    (settings.appearance.clone(), settings.active_look.clone())
}

fn change_look(app: &AppHandle, look: &str) {
    let state = app.state::<AppState>();
    let before = face(&state.settings());
    // Changes the user has made since then stay.
    if look.is_empty() || before.1.as_deref() == Some(look) {
        return;
    }
    match actions::apply_look(app, look, &[]) {
        Ok(settings) => {
            let after = face(&settings);
            lock(&state.workspace_run).look = Some(LookChange { before, after });
        }
        Err(error) => log!("workspace: the look stays: {error}"),
    }
}

/// For a look that was only there for a game: the way back must not lead to it.
pub fn mend_look(app: &AppHandle, mend: impl FnOnce(&mut Face)) {
    if let Some(look) = &mut lock(&app.state::<AppState>().workspace_run).look {
        mend(&mut look.before);
    }
}

/// Only takes back what still is as the workspace has left it.
fn undo_look(app: &AppHandle, LookChange { before, after }: LookChange) -> Result<()> {
    let state = app.state::<AppState>();
    if face(&state.settings()) != after {
        return Ok(());
    }
    {
        // Otherwise "undo" on the page of the looks would change nothing the next time.
        let mut undo = lock(&state.undo);
        if undo.last() == Some(&before) {
            undo.pop();
        }
    }
    sync::update(app, |store| {
        let (appearance, active_look) = before;
        let next = Settings {
            appearance,
            active_look,
            ..store.get().clone()
        };
        store.replace(next).map(|_| ())
    })?;
    Ok(())
}

/// Returns when the windows are back, which takes a moment.
pub fn undo(app: &AppHandle) -> Result<()> {
    let (moved, look) = {
        let state = app.state::<AppState>();
        let mut run = lock(&state.workspace_run);
        if !run.is_busy && !run.state.can_undo {
            return Err(AppError::msg("nothing to undo"));
        }
        begin(&mut run)?;
        run.state.can_undo = false;
        run.state.results.clear();
        (std::mem::take(&mut run.moved), run.look.take())
    };
    change(app, |_| {});
    let result = catch_unwind(AssertUnwindSafe(|| {
        move_back(moved);
        look.map_or(Ok(()), |look| undo_look(app, look))
    }));
    change(app, |run| run.is_busy = false);
    result.unwrap_or_else(|_| Err(AppError::msg("the windows could not be moved back")))
}

fn move_back(mut moved: Vec<Moved>) {
    // The one that was in front comes last.
    moved.sort_by_key(|window| std::cmp::Reverse(window.order));
    for _ in 0..BACK_TRIES {
        let mut is_done = true;
        for Moved { hwnd, before, .. } in &moved {
            // Closed in the meantime, or Windows has given its number to another window.
            let Some(now) = appwindows::placement(*hwnd).ok().filter(|now| now.pid == before.pid) else {
                continue;
            };
            is_done &= is_back(before, &now);
            // Nothing else can be done about a window that refuses.
            let _ = appwindows::place(*hwnd, before.state, goal(before));
        }
        if is_done {
            break;
        }
        sleep(BACK_TICK);
    }
}

/// A maximized window belongs to the monitor it was on, even if the place behind it lies on another one.
fn goal(before: &Placement) -> noble_win::monitors::Rect {
    let (rect, shown) = (before.rect, before.shown);
    let center = (rect.x.saturating_add(rect.w / 2), rect.y.saturating_add(rect.h / 2));
    let is_on_it = (shown.x..shown.right()).contains(&center.0) && (shown.y..shown.bottom()).contains(&center.1);
    if before.state == WindowState::Maximized && !is_on_it {
        shown
    } else {
        rect
    }
}

fn is_back(before: &Placement, now: &Placement) -> bool {
    let is_near = |a: i32, b: i32| a.abs_diff(b) <= 2;
    let (a, b) = (before.shown, now.shown);
    before.state == now.state
        && (now.state == WindowState::Minimized || (is_near(a.x, b.x) && is_near(a.y, b.y) && is_near(a.w, b.w) && is_near(a.h, b.h)))
}

/// Forgets a deleted workspace.
pub fn forget(app: &AppHandle, id: &str) {
    let state = app.state::<AppState>();
    let was_last = {
        let mut run = lock(&state.workspace_run);
        run.taken.remove(id);
        run.state.last == id
    };
    if was_last {
        if let Err(error) = std::fs::remove_file(last_file(&state.paths)) {
            log!("workspace: the last one is still remembered: {error}");
        }
        change(app, |run| {
            run.state.last.clear();
            run.state.results.clear();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noble_win::monitors::Rect;

    fn result(name: &str, outcome: WorkspaceOutcome) -> WorkspaceResult {
        WorkspaceResult {
            entry: name.to_lowercase(),
            name: name.into(),
            outcome,
        }
    }

    #[test]
    fn only_problems_are_told() {
        use WorkspaceOutcome::{Denied, Failed, Moved, NoWindow, Opened, Started};
        let good = [result("A", Moved), result("B", Started), result("C", Opened)];
        assert_eq!(problem("Coden", &good, true), None);
        assert_eq!(problem("Coden", &[], true), None);
        for (outcome, text) in [
            (NoWindow, "Burp läuft, aber sein Fenster kam nicht rechtzeitig."),
            (Denied, "Burp läuft als Administrator. Windows lässt es nicht verschieben."),
            (Failed, "Burp ließ sich nicht starten."),
        ] {
            let results = [result("A", Moved), result("Burp", outcome)];
            assert_eq!(problem("Coden", &results, true).as_deref(), Some(text));
        }
        let two = [result("A", Failed), result("B", Moved), result("C", NoWindow)];
        assert_eq!(problem("Coden", &two, false).as_deref(), Some("Coden: 2 programs did not work."));
    }

    #[test]
    fn one_job_at_a_time() {
        let mut run = Run::default();
        begin(&mut run).unwrap();
        assert_eq!(begin(&mut run).unwrap_err().to_string(), "another workspace is being set up");
    }

    #[test]
    fn a_maximized_window_goes_back_to_its_monitor() {
        let (left, right) = (Rect::new(0, 0, 1000, 800), Rect::new(1000, 0, 1000, 800));
        let placement = |state, rect, shown| Placement {
            state,
            rect,
            shown,
            resizable: true,
            bare: false,
            pid: 4,
        };
        let inside = Rect::new(100, 100, 300, 300);
        assert_eq!(goal(&placement(WindowState::Maximized, inside, left)), inside);
        assert_eq!(goal(&placement(WindowState::Maximized, inside, right)), right);
        assert_eq!(goal(&placement(WindowState::Normal, inside, inside)), inside);

        let before = placement(WindowState::Maximized, inside, right);
        assert!(!is_back(&before, &placement(WindowState::Maximized, inside, left)));
        assert!(!is_back(&before, &placement(WindowState::Normal, right, right)));
        // The place behind it cannot be seen.
        assert!(is_back(&before, &placement(WindowState::Maximized, left, right)));
        let minimized = placement(WindowState::Minimized, inside, inside);
        assert!(is_back(&minimized, &placement(WindowState::Minimized, left, left)));
    }
}
