//! Blocked websites: the list in the hosts file and the small program that may write it.

use std::io::ErrorKind;
use std::sync::Mutex;

use noble_win::elevated::{self, Bundled};
use noble_win::WinError;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::error::Result;
use crate::restore::{self, Change};
use crate::state::{lock, AppState};

/// Two clicks must not lead to two questions of Windows at once. Nothing else is locked meanwhile.
static ASKING: Mutex<()> = Mutex::new(());

/// Mirrors `BlockerState` in `ui/src/lib/types.ts`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockerState {
    active: Vec<String>,
    needs_apply: bool,
    /// The helper below Program Files is there, safe and new enough.
    ready: bool,
    /// Path of the installed helper, also before it exists. Empty outside of Windows.
    helper: String,
}

/// The helper as `tauri.windows.conf.json` places it next to the app.
fn bundled() -> Result<Bundled> {
    Ok(Bundled {
        path: std::env::current_exe()?.with_file_name("helper").join("nobledesktop-hosts.exe"),
        // Written by build.rs.
        sha256: env!("NOBLE_HOSTS_SHA256"),
    })
}

/// What is blocked now and whether it differs from the settings. Needs no administrator rights.
pub fn state(app: &AppHandle) -> Result<BlockerState> {
    let active = elevated::blocked_domains()?;
    let mut wanted: Vec<String> = app
        .state::<AppState>()
        .settings()
        .blocker
        .domains
        .iter()
        .filter_map(|d| noble_core::hosts::validate_domain(d).ok())
        .collect();
    let mut current = active.clone();
    wanted.sort_unstable();
    wanted.dedup();
    current.sort_unstable();
    let (helper, ready) = elevated::helper();
    Ok(BlockerState {
        active,
        needs_apply: wanted != current,
        ready,
        helper,
    })
}

/// Makes `domains` the block list, an empty list clears it. Windows asks for administrator rights. The
/// journal has an entry from before the change until neither a list nor the installed helper is left.
pub fn apply(app: &AppHandle, domains: &[String]) -> Result<BlockerState> {
    let asking = lock(&ASKING);
    let bundled = bundled()?;
    let journal = &app.state::<AppState>().journal;
    let remember = || restore::remember(journal, Change::Hosts, "", serde_json::Value::Null);
    remember()?;
    let result = elevated::apply_hosts(domains, &bundled);
    // A slow helper may still finish its work after we have stopped waiting.
    let is_over = !matches!(&result, Err(WinError::Io(error)) if error.kind() == ErrorKind::TimedOut);
    if is_over && matches!(elevated::has_traces(), Ok(false)) {
        lock(journal).forget(Change::Hosts.id())?;
    } else {
        // "Put everything back" may have removed the entry while Windows was asking.
        remember()?;
    }
    result?;
    drop(asking);
    state(app)
}

/// Clears the list and takes the helper away, in one question of Windows.
pub fn remove() -> Result<()> {
    let _asking = lock(&ASKING);
    Ok(elevated::remove(&bundled()?)?)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// The file that goes into the setup, with the checksum that goes into the app.
    fn shipped() -> Bundled {
        Bundled {
            path: Path::new(env!("CARGO_MANIFEST_DIR")).join("gen/helper/nobledesktop-hosts.exe"),
            sha256: env!("NOBLE_HOSTS_SHA256"),
        }
    }

    fn hosts() -> PathBuf {
        noble_win::folders::system_dir().unwrap().join(r"drivers\etc\hosts")
    }

    fn blocked(domains: &[&str]) -> bool {
        elevated::blocked_domains().unwrap() == domains
    }

    /// The whole way through the question of Windows. The account of the CI gets it answered with yes.
    #[test]
    #[ignore = "installs a program with administrator rights and changes the hosts file"]
    fn the_helper_blocks_and_releases_on_real_windows() {
        let before = fs::read(hosts()).unwrap();
        let helper = shipped();
        elevated::remove(&helper).unwrap();
        assert!(!elevated::has_traces().unwrap());

        let changed = std::env::temp_dir().join("noble-changed-helper.exe");
        fs::write(&changed, [fs::read(&helper.path).unwrap(), vec![0]].concat()).unwrap();
        let other = Bundled {
            path: changed.clone(),
            ..helper.clone()
        };
        let error = elevated::apply_hosts(&["example.com".into()], &other).unwrap_err();
        fs::remove_file(&changed).unwrap();
        assert_eq!(error.to_string(), "the helper of the site blocker was changed");
        assert!(!elevated::has_traces().unwrap());

        elevated::apply_hosts(&["example.com".into(), "example.org".into()], &helper).unwrap();
        assert!(blocked(&["example.com", "example.org"]));
        let (path, is_ready) = elevated::helper();
        assert!(is_ready, "{path}");

        // From now on only the installed program is needed.
        let missing = Bundled {
            path: changed,
            ..helper.clone()
        };
        elevated::apply_hosts(&["example.net".into()], &missing).unwrap();
        assert!(blocked(&["example.net"]));
        elevated::apply_hosts(&[], &missing).unwrap();
        assert!(blocked(&[]) && elevated::helper().1 && elevated::has_traces().unwrap());
        assert_eq!(fs::read(hosts()).unwrap(), before);

        elevated::apply_hosts(&["example.com".into()], &missing).unwrap();
        elevated::remove(&missing).unwrap();
        assert!(!elevated::has_traces().unwrap());
        assert_eq!(fs::read(hosts()).unwrap(), before);
    }
}
