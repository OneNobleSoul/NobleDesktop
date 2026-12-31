//! Facts about Windows and other processes the shell needs.

/// Build number of Windows, for example 26100 for Windows 11 24H2. 0 on other systems.
pub fn os_build() -> u32 {
    imp::os_build().unwrap_or(0)
}

/// Blocks until the process has ended. Returns at once when there is no such process.
pub fn wait_for_exit(pid: u32) {
    imp::wait_for_exit(pid);
}

/// Runs long work on this thread without getting in the way of other programs, neither on the
/// processor nor on the disk.
pub fn quietly<T>(work: impl FnOnce() -> T) -> T {
    imp::set_quiet(true);
    let result = work();
    imp::set_quiet(false);
    result
}

#[cfg(windows)]
mod imp {
    use windows::core::Owned;
    use windows::Win32::System::Threading::{
        GetCurrentThread, OpenProcess, SetThreadPriority, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE, THREAD_MODE_BACKGROUND_BEGIN,
        THREAD_MODE_BACKGROUND_END,
    };

    pub fn set_quiet(on: bool) {
        let mode = if on {
            THREAD_MODE_BACKGROUND_BEGIN
        } else {
            THREAD_MODE_BACKGROUND_END
        };
        // SAFETY: the handle of the own thread is always valid. If it fails the work runs as usual.
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), mode) };
    }

    /// `GetVersionEx` lies to programs without a matching manifest, the registry does not.
    pub fn os_build() -> Option<u32> {
        let key = windows_registry::LOCAL_MACHINE
            .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .ok()?;
        key.get_string("CurrentBuildNumber").ok()?.parse().ok()
    }

    pub fn wait_for_exit(pid: u32) {
        // SAFETY: the handle is valid until `Owned` closes it at the end of the function.
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                let process = Owned::new(process);
                WaitForSingleObject(*process, INFINITE);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn os_build() -> Option<u32> {
        None
    }

    pub fn wait_for_exit(_pid: u32) {}

    pub fn set_quiet(_on: bool) {}
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn knows_the_build() {
        assert!(os_build() > 7000);
    }

    #[test]
    fn waits_for_a_process() {
        let mut child = std::process::Command::new("cmd").args(["/c", "exit"]).spawn().unwrap();
        let pid = child.id();
        wait_for_exit(pid);
        assert!(child.try_wait().unwrap().is_some());
        wait_for_exit(u32::MAX - 3);
    }
}
