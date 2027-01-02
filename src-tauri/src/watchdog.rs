//! Brings back the taskbar, the edge of the screen under a dock, the desktop icons, the screen colours, the
//! power plan and the volumes of programs when the app dies, for example when it is ended in the Task Manager.
//! A second, tiny process waits for that moment.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use noble_core::journal::Journal;

use crate::restore::{self, Change};

pub const WATCH_FLAG: &str = "--watch";

static RUNNING: AtomicBool = AtomicBool::new(false);

/// Starts the watching process once per run.
pub fn start() {
    if cfg!(not(windows)) || RUNNING.swap(true, Ordering::Relaxed) {
        return;
    }
    let started = std::env::current_exe().and_then(|exe| {
        std::process::Command::new(exe)
            .args([WATCH_FLAG, &std::process::id().to_string()])
            .spawn()
    });
    if let Err(error) = started {
        RUNNING.store(false, Ordering::Relaxed);
        eprintln!("watchdog: {error}");
    }
}

/// Runs in the second process until the app with this id has ended.
pub fn run(pid: u32, data: &Path) -> i32 {
    noble_win::system::wait_for_exit(pid);
    let Ok(journal) = Journal::open(data).map(Mutex::new) else {
        return 1;
    };
    // After a normal exit the journal no longer mentions any of these.
    for change in [
        Change::DockEdge,
        Change::Taskbar,
        Change::DesktopIcons,
        Change::NightLight,
        Change::PowerPlan,
        Change::Volumes,
    ] {
        if let Err(error) = restore::undo(&journal, change) {
            eprintln!("{error}");
        }
    }
    0
}
