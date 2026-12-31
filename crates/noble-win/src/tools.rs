//! Command line programs the user has installed: finding them, running them without a window and
//! ending them together with everything they started.

use crate::{Result, WinError};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Mutex, PoisonError};

/// Folders Windows searches for programs. They are read anew each time, because this process
/// keeps the search path it was started with, and an installation changes it.
pub fn folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    for folder in imp::folders() {
        if folder.is_absolute() && !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

/// Full path of a program. `name` has no extension, scripts are not found.
pub fn find(name: &str, folders: &[PathBuf]) -> Option<PathBuf> {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    folders.iter().map(|folder| folder.join(&name)).find(|path| path.is_file())
}

/// Whether the package manager of Windows is there.
pub fn has_winget() -> bool {
    imp::has_winget()
}

/// Installs a package with winget in a console window the user can see and answer. Returns when
/// the window is closed. After a failure it stays open, so that the reason can be read.
pub fn winget_install(package: &str) -> Result<()> {
    if package.is_empty() || !package.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') {
        return Err(WinError::Invalid("this is no package".into()));
    }
    imp::console(&format!(
        r#""%LOCALAPPDATA%\Microsoft\WindowsApps\winget.exe" install --id {package} --exact --source winget || pause"#
    ))
}

/// Runs a program in a console window that stays open until the user has read it.
pub fn show_in_console(program: &Path, option: &str) -> Result<()> {
    // Both characters keep their meaning for the console inside of quotes.
    let path = program.to_str().filter(|path| !path.contains(['"', '%']));
    let path = path.ok_or_else(|| WinError::Invalid("the console cannot start this path".into()))?;
    imp::console(&format!(r#""{path}" {option} & pause"#))
}

/// Programs that end together. Nothing of them is left behind when this is dropped or the app
/// ends in any way.
pub struct Group {
    /// Set by [`Group::end`]. Locked while a program starts, so that none slips through.
    ended: Mutex<bool>,
    job: imp::Job,
}

impl Group {
    pub fn new() -> Result<Self> {
        Ok(Self {
            ended: Mutex::new(false),
            job: imp::Job::new()?,
        })
    }

    /// Starts a program without a window and with low priority. [`WinError::Cancelled`] after
    /// [`Group::end`].
    pub fn spawn(&self, command: &mut Command) -> Result<Child> {
        let ended = self.ended.lock().unwrap_or_else(PoisonError::into_inner);
        if *ended {
            return Err(WinError::Cancelled);
        }
        imp::hide(command);
        let mut child = command.spawn()?;
        if let Err(error) = self.job.add(&child) {
            // A program that is already done cannot join any more.
            if child.try_wait()?.is_none() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        }
        Ok(child)
    }

    /// Ends all programs and lets no new one start.
    pub fn end(&self) {
        *self.ended.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.job.end();
    }
}

#[cfg(windows)]
mod imp {
    use crate::folders::{path, system_dir, Folder};
    use crate::processes::shell_start;
    use crate::uninstall::expand;
    use crate::{Result, WinError};
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Child, Command};
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows::Win32::System::Threading::{WaitForSingleObject, BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW, INFINITE};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows_registry::{Key, CURRENT_USER, LOCAL_MACHINE};

    const MACHINE: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
    const USER: &str = "Environment";

    pub fn folders() -> Vec<PathBuf> {
        let stored = |root: &Key, key: &str| root.open(key).and_then(|key| key.get_string("Path")).unwrap_or_default();
        let own = std::env::var("PATH").unwrap_or_default();
        let mut folders: Vec<PathBuf> = [stored(LOCAL_MACHINE, MACHINE), stored(CURRENT_USER, USER), own]
            .iter()
            .flat_map(|list| std::env::split_paths(&expand(list)).collect::<Vec<_>>())
            .collect();
        // Links of winget, for the case that its entry in the search path is missing.
        folders.extend(path(Folder::LocalAppData).ok().map(|dir| dir.join(r"Microsoft\WinGet\Links")));
        folders.extend(std::env::var_os("ProgramFiles").map(|dir| PathBuf::from(dir).join(r"WinGet\Links")));
        folders
    }

    /// The entry is an alias for an app from the store, which cannot be opened like a file.
    pub fn has_winget() -> bool {
        path(Folder::LocalAppData).is_ok_and(|dir| dir.join(r"Microsoft\WindowsApps\winget.exe").symlink_metadata().is_ok())
    }

    pub fn console(line: &str) -> Result<()> {
        let cmd = system_dir()?.join("cmd.exe");
        // `/s` removes the outer quotes and leaves everything between them as it is.
        let process = shell_start(&cmd, &format!(r#"/d /s /c "{line}""#), false, SW_SHOWNORMAL)?;
        // SAFETY: the handle is open until the end of the function.
        unsafe { WaitForSingleObject(*process, INFINITE) };
        Ok(())
    }

    pub fn hide(command: &mut Command) {
        command.creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0);
    }

    pub struct Job(OwnedHandle);

    impl Job {
        pub fn new() -> Result<Self> {
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            // SAFETY: the new handle has no other owner, and the size belongs to the structure.
            unsafe {
                let handle = CreateJobObjectW(None, None).map_err(WinError::api("CreateJobObject"))?;
                let job = Self(OwnedHandle::from_raw_handle(handle.0));
                SetInformationJobObject(
                    job.handle(),
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of_val(&limits) as u32,
                )
                .map_err(WinError::api("SetInformationJobObject"))?;
                Ok(job)
            }
        }

        fn handle(&self) -> HANDLE {
            HANDLE(self.0.as_raw_handle())
        }

        pub fn add(&self, child: &Child) -> Result<()> {
            // SAFETY: both handles are open during the call.
            unsafe { AssignProcessToJobObject(self.handle(), HANDLE(child.as_raw_handle())) }
                .map_err(WinError::api("AssignProcessToJobObject"))
        }

        pub fn end(&self) {
            // SAFETY: the handle is open. It fails only when it is not allowed to end jobs.
            let _ = unsafe { TerminateJobObject(self.handle(), 1) };
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::sync::{Mutex, PoisonError};

    pub fn folders() -> Vec<PathBuf> {
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect()
    }

    pub fn has_winget() -> bool {
        false
    }

    pub fn console(_: &str) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn hide(command: &mut Command) {
        std::os::unix::process::CommandExt::process_group(command, 0);
    }

    #[derive(Default)]
    pub struct Job(Mutex<Vec<u32>>);

    impl Job {
        pub fn new() -> Result<Self> {
            Ok(Self::default())
        }

        pub fn add(&self, child: &Child) -> Result<()> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner).push(child.id());
            Ok(())
        }

        pub fn end(&self) {
            for id in self.0.lock().unwrap_or_else(PoisonError::into_inner).drain(..) {
                let _ = Command::new("kill")
                    .args(["-KILL", "--", &format!("-{id}")])
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            self.end();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    /// A shell that starts a second program which would run for a minute.
    fn long_running() -> Command {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("cmd");
            command.args(["/c", "echo ready& ping -n 60 127.0.0.1"]);
            command
        } else {
            let mut command = Command::new("sh");
            command.args(["-c", "echo ready; sleep 60; true"]);
            command
        };
        command.stdin(Stdio::null()).stdout(Stdio::piped());
        command
    }

    #[test]
    fn ending_a_group_reaches_the_programs_of_programs() {
        let group = Group::new().unwrap();
        let mut child = group.spawn(&mut long_running()).unwrap();
        let mut output = child.stdout.take().unwrap();
        output.read_exact(&mut [0; 5]).unwrap();
        let start = Instant::now();
        group.end();
        // The pipe closes only when the last program that holds it is gone.
        output.read_to_end(&mut Vec::new()).unwrap();
        assert!(!child.wait().unwrap().success());
        assert!(start.elapsed() < Duration::from_secs(20));
        assert!(matches!(group.spawn(&mut long_running()), Err(WinError::Cancelled)));
    }

    #[test]
    fn finds_programs_by_their_full_name_only() {
        let shell = if cfg!(windows) { "cmd" } else { "sh" };
        let folders = folders();
        assert!(folders.iter().all(|folder| folder.is_absolute()));
        assert!(find(shell, &folders).is_some_and(|path| path.is_absolute()));
        assert_eq!(find(shell, &[]), None);
        assert_eq!(find("noble-does-not-exist", &folders), None);
    }

    #[test]
    fn only_harmless_text_reaches_the_console() {
        for package in ["", "a b", "a&calc", "a|b", "%PATH%", "\"x\""] {
            assert!(matches!(winget_install(package), Err(WinError::Invalid(_))), "{package}");
        }
        for path in ["C:\\100%\\x.exe", "C:\\a\"b.exe"] {
            assert!(
                matches!(show_in_console(Path::new(path), "-U"), Err(WinError::Invalid(_))),
                "{path}"
            );
        }
    }
}
