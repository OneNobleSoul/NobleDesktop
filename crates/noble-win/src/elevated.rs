//! Asks Windows to start the helper of the site blocker with administrator rights.
//!
//! NobleDesktop itself never runs elevated. The helper (crate `noble-hosts`) can do exactly one thing:
//! write the block list to the hosts file. It comes with the app and copies itself below Program Files
//! the first time. From then on only that copy is started, because no program of the user can exchange it.

use crate::{Result, WinError};
use noble_core::hosts;
use noble_hosts::{hosts_file, Installed};
use std::io;
use std::path::PathBuf;

/// Windows allows 32 767 characters for the whole command line. The rest is for the program path.
const MAX_ARGUMENTS: usize = 32_000;

const CHANGED: &str = "the helper of the site blocker was changed";
const UNSAFE_FOLDER: &str = "the folder of the site blocker is not safe";
const NO_RIGHTS: &str = "Windows did not grant administrator rights";

/// The helper that came with the app. It lies where every program of the user can write, so it is
/// only started while it is locked and has this checksum.
#[derive(Debug, Clone)]
pub struct Bundled {
    pub path: PathBuf,
    /// SHA-256 as 64 lowercase hex digits.
    pub sha256: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Task {
    Block,
    /// Clears the list and keeps the installed helper, so that the next list needs no new one.
    Clear,
    /// Clears the list and takes the helper away.
    Remove,
}

/// Which program does the work, with its first argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    Nothing,
    Installed(&'static str),
    Bundled(&'static str),
}

/// Makes `domains` the block list of this PC, an empty list clears it and keeps the installed helper.
/// Windows asks for administrator rights. Starts the installed helper, or `bundled` with `--install`
/// when it is missing or older than `noble_hosts::REVISION`. Returns [`WinError::Cancelled`] when the
/// user says no.
pub fn apply_hosts(domains: &[String], bundled: &Bundled) -> Result<()> {
    let task = if domains.is_empty() { Task::Clear } else { Task::Block };
    perform(task, &checked_domains(domains)?, bundled)
}

/// Clears the block list and takes the installed helper away, in one question.
pub fn remove(bundled: &Bundled) -> Result<()> {
    perform(Task::Remove, &[], bundled)
}

/// Path of the installed helper, also before it exists, and whether it is there, safe and new
/// enough. The path is empty outside of Windows.
pub fn helper() -> (String, bool) {
    let path = noble_hosts::installed_path().map(|path| path.to_string_lossy().into_owned());
    let is_ready = noble_hosts::check_installed().is_ok_and(|state| state == Installed::Ready) && is_new_enough();
    (path.unwrap_or_default(), is_ready)
}

/// Domains that are blocked right now. Reading needs no special rights.
pub fn blocked_domains() -> Result<Vec<String>> {
    hosts_file::blocked_domains().map_err(unsupported)
}

/// True while there is a block list or an installed helper, so something is left to undo.
pub fn has_traces() -> Result<bool> {
    if cfg!(not(windows)) {
        return Ok(false);
    }
    Ok(noble_hosts::check_installed()? != Installed::Missing || !blocked_domains()?.is_empty())
}

fn perform(task: Task, domains: &[String], bundled: &Bundled) -> Result<()> {
    let installed = noble_hosts::check_installed().map_err(unsupported)?;
    let is_blocking = match blocked_domains() {
        // The helper goes away also when the hosts file cannot be read. Everything else would fail after
        // the question of Windows.
        Err(_) if task == Task::Remove && installed != Installed::Missing => true,
        list => !list?.is_empty(),
    };
    let code = match plan(task, installed, is_blocking, is_new_enough)? {
        Start::Nothing => return Ok(()),
        Start::Installed(mode) => {
            let program = noble_hosts::installed_path()?;
            imp::run(&program, &arguments(mode, None, domains)?, true)?
        }
        Start::Bundled(mode) => {
            let sha256 = (task == Task::Block).then_some(bundled.sha256);
            let arguments = arguments(mode, sha256, domains)?;
            // Stays locked until the helper has ended.
            let program = imp::lock(bundled)?;
            imp::run(&program.path, &arguments, true)?
        }
    };
    outcome(code)
}

fn plan(task: Task, installed: Installed, is_blocking: bool, is_new_enough: impl FnOnce() -> bool) -> Result<Start> {
    Ok(match (task, installed) {
        (Task::Block, Installed::Unsafe) => return Err(WinError::Invalid(UNSAFE_FOLDER.into())),
        (Task::Block, Installed::Ready) if is_new_enough() => Start::Installed("--write"),
        (Task::Block, _) => Start::Bundled("--install"),
        (Task::Remove, Installed::Ready) => Start::Installed("--remove"),
        // It may be another program by now, so the one that came with the app takes it away.
        (Task::Remove, Installed::Unsafe) => Start::Bundled("--remove"),
        _ if !is_blocking => Start::Nothing,
        (Task::Clear, Installed::Ready) => Start::Installed("--write"),
        _ => Start::Bundled("--remove"),
    })
}

/// A single bad domain refuses the whole list, because it did not come from our UI.
fn checked_domains(domains: &[String]) -> Result<Vec<String>> {
    Ok(domains
        .iter()
        .map(|domain| hosts::validate_domain(domain))
        .collect::<noble_core::Result<_>>()?)
}

/// None of these parts has a space or a quote, so they need no quoting.
fn arguments(mode: &str, sha256: Option<&str>, domains: &[String]) -> Result<String> {
    let parts: Vec<&str> = [mode].into_iter().chain(sha256).chain(domains.iter().map(String::as_str)).collect();
    let line = parts.join(" ");
    if line.len() > MAX_ARGUMENTS {
        return Err(WinError::Invalid("the block list is too long".into()));
    }
    Ok(line)
}

/// The helper answers with Windows error codes, so the user sees the real reason.
fn outcome(code: u32) -> Result<()> {
    match code {
        0 => Ok(()),
        noble_hosts::UNSAFE_FOLDER => Err(WinError::Invalid(UNSAFE_FOLDER.into())),
        noble_hosts::CHANGED => Err(WinError::Invalid(CHANGED.into())),
        noble_hosts::NOT_ELEVATED => Err(WinError::Invalid(NO_RIGHTS.into())),
        code => Err(io::Error::from_raw_os_error(code as i32).into()),
    }
}

/// Error of the start itself. The user has no rights to give, or a rule of the PC forbids it.
#[cfg(any(windows, test))]
fn start_error(error: WinError) -> WinError {
    // ERROR_ACCESS_DENIED, ERROR_ELEVATION_REQUIRED, and three ways of a policy to say no.
    const REFUSALS: [u32; 5] = [5, 740, 786, 1260, 4551];
    match error {
        WinError::Api { code, .. } if REFUSALS.iter().any(|refusal| code as u32 == 0x8007_0000 | refusal) => {
            WinError::Invalid(NO_RIGHTS.into())
        }
        error => error,
    }
}

/// Asks the installed helper for its revision. Needs no special rights.
fn is_new_enough() -> bool {
    let code = noble_hosts::installed_path()
        .map_err(WinError::from)
        .and_then(|path| imp::run(&path, "--revision", false));
    code.is_ok_and(is_current)
}

/// Higher codes come from a program that crashed or did not find a DLL.
fn is_current(code: u32) -> bool {
    const LAST: u32 = noble_hosts::REVISION_BASE + 1000;
    (noble_hosts::REVISION_BASE + noble_hosts::REVISION..LAST).contains(&code)
}

fn unsupported(error: io::Error) -> WinError {
    match error.kind() {
        io::ErrorKind::Unsupported => WinError::Unsupported,
        _ => error.into(),
    }
}

#[cfg(windows)]
mod imp {
    use super::{start_error, Bundled, CHANGED};
    use crate::processes::shell_start;
    use crate::{Result, WinError};
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use windows::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    const MISSING: &str = "the helper of the site blocker is missing";
    /// The question of Windows is answered before the helper starts, its work takes a second.
    const TIMEOUT_MS: u32 = 60_000;

    /// A checked program that nobody can write to, rename or delete while this exists.
    pub struct Locked {
        pub path: PathBuf,
        _file: File,
    }

    pub fn lock(bundled: &Bundled) -> Result<Locked> {
        let opened = OpenOptions::new().read(true).share_mode(FILE_SHARE_READ.0).open(&bundled.path);
        let file = opened.map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => WinError::Invalid(MISSING.into()),
            _ => error.into(),
        })?;
        if noble_hosts::verified(&file, bundled.sha256)?.is_none() {
            return Err(WinError::Invalid(CHANGED.into()));
        }
        // A folder on the way could be a link that leads to another program a moment later.
        let path = noble_hosts::final_path(&file)?;
        Ok(Locked { path, _file: file })
    }

    /// Starts a program without a window, waits, and returns its exit code.
    pub fn run(program: &Path, arguments: &str, as_admin: bool) -> Result<u32> {
        let process = shell_start(program, arguments, as_admin, SW_HIDE).map_err(start_error)?;
        // SAFETY: the handle stays open until the end of the function.
        unsafe {
            match WaitForSingleObject(*process, TIMEOUT_MS) {
                WAIT_OBJECT_0 => {}
                WAIT_TIMEOUT => return Err(io::Error::from(io::ErrorKind::TimedOut).into()),
                _ => return Err(WinError::api("WaitForSingleObject")(windows::core::Error::from_thread())),
            }
            let mut code = 0;
            GetExitCodeProcess(*process, &mut code).map_err(WinError::api("GetExitCodeProcess"))?;
            Ok(code)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::fs;

        struct Scratch(PathBuf);

        impl Scratch {
            /// A folder with a copy of the command prompt as the helper.
            fn new(name: &str) -> Self {
                let dir = crate::folders::temp().join(format!("noble-elevated-{name}-{}", std::process::id()));
                fs::create_dir_all(dir.join("app")).unwrap();
                fs::copy(crate::folders::system_dir().unwrap().join("cmd.exe"), dir.join(r"app\helper.exe")).unwrap();
                Self(dir)
            }

            fn bundled(&self, sha256: &'static str) -> Bundled {
                Bundled {
                    path: self.0.join(r"app\helper.exe"),
                    sha256,
                }
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        fn checksum(path: &Path) -> &'static str {
            use sha2::Digest;
            let sum = sha2::Sha256::digest(fs::read(path).unwrap());
            sum.iter().map(|byte| format!("{byte:02x}")).collect::<String>().leak()
        }

        #[test]
        fn a_locked_helper_cannot_be_exchanged() {
            let scratch = Scratch::new("lock");
            let bundled = scratch.bundled("");
            let path = &bundled.path;
            let locked = lock(&scratch.bundled(checksum(path))).unwrap();
            assert!(OpenOptions::new().write(true).open(path).is_err());
            assert!(fs::rename(path, path.with_extension("old")).is_err());
            assert!(fs::remove_file(path).is_err());
            // Windows can still start it.
            assert_eq!(run(&locked.path, "/d /c exit 7", false).unwrap(), 7);
            drop(locked);
            fs::remove_file(path).unwrap();
        }

        #[test]
        fn only_the_known_helper_is_started() {
            let scratch = Scratch::new("check");
            let sum = checksum(&scratch.bundled("").path);
            let error = |bundled: &Bundled| lock(bundled).err().unwrap().to_string();
            assert_eq!(error(&scratch.bundled("")), CHANGED);
            fs::write(&scratch.bundled("").path, "another program").unwrap();
            assert_eq!(error(&scratch.bundled(sum)), CHANGED);
            fs::remove_file(&scratch.bundled("").path).unwrap();
            assert_eq!(error(&scratch.bundled(sum)), MISSING);
        }

        #[test]
        #[ignore = "Wine has no junctions and lets folders with open files be renamed"]
        fn nobody_leads_the_start_elsewhere_on_real_windows() {
            let scratch = Scratch::new("junction");
            let sum = checksum(&scratch.bundled("").path);
            let link = scratch.0.join("link");
            let made = std::process::Command::new("cmd")
                .args(["/d", "/c", "mklink", "/J"])
                .args([&link, &scratch.0.join("app")])
                .output();
            assert!(made.unwrap().status.success());
            let bundled = Bundled {
                path: link.join("helper.exe"),
                sha256: sum,
            };
            let locked = lock(&bundled).unwrap();
            assert_eq!(locked.path, scratch.bundled("").path);
            assert!(fs::rename(scratch.0.join("app"), scratch.0.join("other")).is_err());
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Bundled;
    use crate::{Result, WinError};
    use std::path::{Path, PathBuf};

    pub struct Locked {
        pub path: PathBuf,
    }

    pub fn lock(_bundled: &Bundled) -> Result<Locked> {
        Err(WinError::Unsupported)
    }

    pub fn run(_program: &Path, _arguments: &str, _as_admin: bool) -> Result<u32> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUNDLED: Bundled = Bundled {
        path: PathBuf::new(),
        sha256: "",
    };

    fn planned(task: Task, installed: Installed, is_blocking: bool) -> Start {
        plan(task, installed, is_blocking, || true).unwrap()
    }

    #[test]
    fn a_list_goes_through_the_installed_helper() {
        for is_blocking in [false, true] {
            assert_eq!(planned(Task::Block, Installed::Ready, is_blocking), Start::Installed("--write"));
            assert_eq!(planned(Task::Block, Installed::Missing, is_blocking), Start::Bundled("--install"));
            let old = plan(Task::Block, Installed::Ready, is_blocking, || false).unwrap();
            assert_eq!(old, Start::Bundled("--install"));
            let error = plan(Task::Block, Installed::Unsafe, is_blocking, || true).unwrap_err();
            assert_eq!(error.to_string(), UNSAFE_FOLDER);
        }
    }

    #[test]
    fn clearing_keeps_the_helper_and_asks_only_when_needed() {
        assert_eq!(planned(Task::Clear, Installed::Ready, true), Start::Installed("--write"));
        for installed in [Installed::Missing, Installed::Unsafe] {
            assert_eq!(planned(Task::Clear, installed, true), Start::Bundled("--remove"));
        }
        for installed in [Installed::Missing, Installed::Unsafe, Installed::Ready] {
            assert_eq!(planned(Task::Clear, installed, false), Start::Nothing);
        }
    }

    #[test]
    fn removing_leaves_nothing_behind() {
        for is_blocking in [false, true] {
            assert_eq!(planned(Task::Remove, Installed::Ready, is_blocking), Start::Installed("--remove"));
            assert_eq!(planned(Task::Remove, Installed::Unsafe, is_blocking), Start::Bundled("--remove"));
        }
        assert_eq!(planned(Task::Remove, Installed::Missing, true), Start::Bundled("--remove"));
        assert_eq!(planned(Task::Remove, Installed::Missing, false), Start::Nothing);
    }

    #[test]
    fn one_bad_domain_refuses_the_list() {
        for bad in [
            "0.0.0.0 example.com",
            "example.com\r\n1.2.3.4 bank.example",
            "--remove",
            "",
            "localhost",
        ] {
            let list = ["example.com".to_owned(), bad.to_owned()];
            assert!(matches!(apply_hosts(&list, &BUNDLED), Err(WinError::Core(_))), "{bad}");
        }
    }

    #[test]
    fn arguments_fit_into_a_command_line() {
        let sum = "a".repeat(64);
        let list = ["example.com".to_owned(), "a.org".to_owned()];
        assert_eq!(arguments("--write", None, &list).unwrap(), "--write example.com a.org");
        assert_eq!(arguments("--write", None, &[]).unwrap(), "--write");
        assert_eq!(
            arguments("--install", Some(&sum), &list).unwrap(),
            format!("--install {sum} example.com a.org")
        );
        let long = vec!["abcdefghijkl.com".to_owned(); 2000];
        assert_eq!(
            arguments("--write", None, &long).unwrap_err().to_string(),
            "the block list is too long"
        );
    }

    #[test]
    fn exit_codes_become_readable() {
        assert!(outcome(0).is_ok());
        let text = |code| outcome(code).unwrap_err().to_string();
        assert_eq!(text(noble_hosts::UNSAFE_FOLDER), UNSAFE_FOLDER);
        assert_eq!(text(noble_hosts::CHANGED), CHANGED);
        assert_eq!(text(noble_hosts::NOT_ELEVATED), NO_RIGHTS);
        // The helper had the rights, but something else guards the hosts file.
        assert!(matches!(outcome(5), Err(WinError::Io(error)) if error.raw_os_error() == Some(5)));
    }

    #[test]
    fn a_refused_start_is_told_apart() {
        let start = |code: u32| {
            start_error(WinError::Api {
                what: "starting the program",
                code: code as i32,
            })
        };
        for code in [0x8007_0005, 0x8007_04EC, 0x8007_02E4, 0x8007_11C7] {
            assert_eq!(start(code).to_string(), NO_RIGHTS, "{code:x}");
        }
        for code in [0x8007_0002, 5, 0x8004_0005] {
            assert!(matches!(start(code), WinError::Api { .. }), "{code:x}");
        }
        assert!(matches!(start_error(WinError::Cancelled), WinError::Cancelled));
    }

    #[test]
    fn old_and_broken_helpers_are_not_current() {
        assert!(is_current(noble_hosts::REVISION_BASE + noble_hosts::REVISION));
        assert!(is_current(noble_hosts::REVISION_BASE + noble_hosts::REVISION + 1));
        for code in [0, 1, noble_hosts::REFUSED, noble_hosts::REVISION_BASE, 0xC000_0135] {
            assert!(!is_current(code), "{code:x}");
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn other_systems_report_unsupported() {
        assert!(matches!(apply_hosts(&["example.com".into()], &BUNDLED), Err(WinError::Unsupported)));
        assert!(matches!(remove(&BUNDLED), Err(WinError::Unsupported)));
        assert!(matches!(blocked_domains(), Err(WinError::Unsupported)));
        assert_eq!(helper(), (String::new(), false));
        assert!(!has_traces().unwrap());
    }
}
