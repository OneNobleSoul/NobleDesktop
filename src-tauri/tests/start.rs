//! Starts the real program once with an empty data folder and ends it. Needs a display and a session bus:
//! `xvfb-run -a dbus-run-session -- cargo test -p nobledesktop --test start -- --ignored`

// On Windows `tools/smoke.ps1` does this with the installed app.
#![cfg(not(windows))]

use std::fs::{create_dir_all, read_to_string, remove_dir_all};
use std::path::Path;
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Ends the program also when the test fails.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn program(data: &Path, argument: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_nobledesktop"));
    command.arg(argument).env("NOBLEDESKTOP_DATA", data);
    command
}

fn wait_for(seconds: u64, mut is_done: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(seconds) {
        if is_done() {
            return true;
        }
        sleep(Duration::from_millis(100));
    }
    false
}

#[test]
#[ignore = "needs a display"]
fn the_app_starts_with_an_empty_folder_and_ends() {
    let data = Path::new(env!("CARGO_TARGET_TMPDIR")).join("start");
    let _ = remove_dir_all(&data);
    create_dir_all(&data).unwrap();
    let log = || read_to_string(data.join("nobledesktop.log")).unwrap_or_default();

    let mut app = Running(program(&data, "--autostart").spawn().unwrap());
    // Written by one of the services, which start last.
    let is_up = wait_for(30, || log().contains("monitors:") || app.0.try_wait().unwrap().is_some());
    assert!(is_up && app.0.try_wait().unwrap().is_none(), "{}", log());

    assert!(program(&data, "--quit").status().unwrap().success());
    assert!(wait_for(15, || app.0.try_wait().unwrap().is_some()), "{}", log());
    assert!(app.0.wait().unwrap().success(), "{}", log());
    assert!(log().contains("NobleDesktop ends") && !log().contains("panic"), "{}", log());
}
