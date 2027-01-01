//! Keeps the index of file names fresh. It only lives in memory.
//!
//! One thread scans the folders: a little after the start, when the palette opens, and now and
//! then on days the palette is used. In between it sleeps.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use noble_core::files::{scan, FileHit, FileIndexState, FileKind, Index};
use noble_core::model::ModuleId;
use tauri::{AppHandle, Emitter, Listener, Manager};

use crate::log::log;
use crate::state::{lock, now_local, now_ms, AppState};
use crate::windows::enabled;

/// The start of Windows is busy enough.
const FIRST_SCAN: Duration = Duration::from_secs(20);
/// Pause between two scans nobody waits for.
const REFRESH: Duration = Duration::from_secs(10 * 60);

static SEARCH: Mutex<Search> = Mutex::new(Search::new());

struct Search {
    /// Folders to search according to the settings. `None` while the module is off.
    wanted: Option<Vec<PathBuf>>,
    index: Option<Arc<Index>>,
    scanned_at: i64,
    /// Time the last scan needed.
    took: Duration,
    /// Stops the running scan.
    running: Option<Arc<AtomicBool>>,
    /// Day the palette was opened last.
    used: Option<time::Date>,
    /// Wakes the thread for a scan.
    thread: Option<Sender<()>>,
}

impl Search {
    const fn new() -> Self {
        Self {
            wanted: None,
            index: None,
            scanned_at: 0,
            took: Duration::ZERO,
            running: None,
            used: None,
            thread: None,
        }
    }

    /// Scans as soon as possible. A running scan is as good as a new one.
    fn wake(&self) {
        if let Some(thread) = self.thread.as_ref().filter(|_| self.running.is_none()) {
            let _ = thread.send(());
        }
    }

    /// A fast scan may happen more often. At the latest after a minute the index is old.
    fn is_old(&self) -> bool {
        let fresh = (self.took * 20).clamp(Duration::from_secs(10), Duration::from_secs(60));
        !(0..fresh.as_millis() as i64).contains(&(now_ms() - self.scanned_at))
    }
}

pub fn start(app: &AppHandle) {
    let (thread, wakes) = channel();
    {
        let wanted = wanted(app);
        let mut search = lock(&SEARCH);
        search.wanted = wanted;
        search.thread = Some(thread);
    }
    let handle = app.clone();
    app.listen_any("settings", move |_| settings_changed(&handle));
    app.listen_any("flyout:show", |event| {
        if event.payload() == r#""palette""# {
            let mut search = lock(&SEARCH);
            search.used = Some(now_local().date());
            if search.is_old() {
                search.wake();
            }
        }
    });
    let app = app.clone();
    if let Err(error) = std::thread::Builder::new().name("files".into()).spawn(move || run(&app, &wakes)) {
        log!("file search: {error}");
    }
}

fn wanted(app: &AppHandle) -> Option<Vec<PathBuf>> {
    let settings = app.state::<AppState>().settings();
    if !enabled(&settings, ModuleId::Files) {
        return None;
    }
    let chosen = settings.files.folders;
    Some(if chosen.is_empty() {
        noble_win::folders::personal()
    } else {
        chosen.into_iter().map(PathBuf::from).collect()
    })
}

fn settings_changed(app: &AppHandle) {
    let wanted = wanted(app);
    let mut search = lock(&SEARCH);
    if search.wanted == wanted {
        return;
    }
    search.wanted = wanted;
    if let Some(running) = search.running.take() {
        running.store(true, Relaxed);
    }
    search.wake();
}

fn run(app: &AppHandle, wakes: &Receiver<()>) {
    let mut pause = FIRST_SCAN;
    loop {
        let asked = match wakes.recv_timeout(pause) {
            Ok(()) => true,
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        // Several reasons at once need one scan.
        while wakes.try_recv().is_ok() {}
        let is_first = std::mem::replace(&mut pause, REFRESH) == FIRST_SCAN;
        if asked || is_first || is_worthwhile(app) {
            update(app, asked);
        }
    }
}

/// Whether a scan nobody asked for makes sense right now.
fn is_worthwhile(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let saving = state.settings().performance.pause_on_battery && noble_win::power::on_battery();
    let used_today = lock(&SEARCH).used == Some(now_local().date());
    let turbo = lock(&state.runtime).turbo;
    used_today && !saving && !turbo && u128::from(noble_win::input::idle_ms()) < REFRESH.as_millis()
}

fn update(app: &AppHandle, asked: bool) {
    let cancel = Arc::new(AtomicBool::new(false));
    let folders = {
        let mut search = lock(&SEARCH);
        match search.wanted.clone() {
            Some(_) => search.running = Some(cancel.clone()),
            None => search.index = None,
        }
        search.wanted.clone()
    };
    tell(app);
    let Some(folders) = folders else { return };

    let start = Instant::now();
    let work = || scan(&folders, &cancel);
    let index = if asked { work() } else { noble_win::system::quietly(work) };
    {
        let mut search = lock(&SEARCH);
        // Other folders are wanted by now, and the next scan already waits.
        if cancel.load(Relaxed) {
            return;
        }
        search.running = None;
        search.index = index.map(Arc::new);
        search.took = start.elapsed();
        search.scanned_at = now_ms();
    }
    tell(app);
}

fn tell(app: &AppHandle) {
    let _ = app.emit("files", state());
}

pub fn state() -> FileIndexState {
    let search = lock(&SEARCH);
    let index = search.index.as_deref();
    let scanning = search.running.is_some();
    FileIndexState {
        ready: index.is_some(),
        scanning,
        full: index.is_some_and(Index::is_full),
        count: index.map_or(0, Index::len),
        scanned_at: search.scanned_at,
        folders: match index {
            Some(index) if !scanning => index.folders().to_vec(),
            _ => search.wanted.clone().unwrap_or_default(),
        },
    }
}

/// Empty while the module is off or before the first scan.
pub fn search(query: &str, kind: Option<FileKind>, limit: usize) -> Vec<FileHit> {
    let index = {
        let search = lock(&SEARCH);
        search.index.clone().filter(|_| search.wanted.is_some())
    };
    index.map_or_else(Vec::new, |index| index.search(query, kind, limit, now_ms()))
}

pub fn rescan() {
    lock(&SEARCH).wake();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scanned(ago: i64, took: u64) -> Search {
        Search {
            scanned_at: now_ms() - ago * 1000,
            took: Duration::from_millis(took),
            ..Search::new()
        }
    }

    #[test]
    fn the_index_ages_with_the_effort_of_a_scan() {
        assert!(Search::new().is_old());
        assert!(!scanned(5, 1).is_old());
        assert!(scanned(15, 1).is_old());
        assert!(!scanned(35, 2_000).is_old());
        assert!(scanned(65, 60_000).is_old());
        // The clock was set back.
        assert!(scanned(-3600, 1).is_old());
    }

    #[test]
    fn a_running_scan_is_not_started_again() {
        let (thread, wakes) = channel();
        let mut search = Search {
            thread: Some(thread),
            ..Search::new()
        };
        search.wake();
        assert!(wakes.try_recv().is_ok());
        search.running = Some(Arc::default());
        search.wake();
        assert!(wakes.try_recv().is_err());
    }
}
