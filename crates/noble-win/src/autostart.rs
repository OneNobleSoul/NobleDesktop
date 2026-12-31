//! Start with Windows through the `Run` key of the current user. No administrator rights,
//! no service, and visible in the task manager where the user can switch it off as well.

use crate::Result;
use std::path::Path;

/// Starts `exe` with `args` at every sign-in.
///
/// This also lifts a block the user set in the task manager. Call it only when the user
/// switches the option on, not on every start of the app.
pub fn enable(exe: &Path, args: &[&str]) -> Result<()> {
    imp::enable(exe, args)
}

/// Removes the entry. Does nothing when there is none.
pub fn disable() -> Result<()> {
    imp::disable()
}

/// True when the entry exists and was not switched off in the task manager.
pub fn is_enabled() -> bool {
    imp::is_enabled()
}

/// True when the user switched the entry off in the task manager.
pub fn is_blocked() -> bool {
    imp::is_blocked()
}

#[cfg(windows)]
mod imp {
    use crate::processes::quote_arg;
    use crate::{Result, WinError};
    use std::path::Path;
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows_registry::{Key, CURRENT_USER};

    const CURRENT_VERSION: &str = r"Software\Microsoft\Windows\CurrentVersion";
    const RUN: &str = "Run";
    /// Where the task manager keeps its own switch for entries of the `Run` key.
    const APPROVED: &str = r"Explorer\StartupApproved\Run";
    const NAME: &str = "NobleDesktop";
    /// Windows ignores longer entries.
    const MAX_COMMAND: usize = 260;

    pub fn enable(exe: &Path, args: &[&str]) -> Result<()> {
        enable_in(&open()?, exe, args)
    }

    pub fn disable() -> Result<()> {
        disable_in(&open()?)
    }

    pub fn is_enabled() -> bool {
        CURRENT_USER.open(CURRENT_VERSION).is_ok_and(|root| is_enabled_in(&root))
    }

    pub fn is_blocked() -> bool {
        CURRENT_USER.open(CURRENT_VERSION).is_ok_and(|root| is_blocked_in(&root))
    }

    fn open() -> Result<Key> {
        CURRENT_USER.create(CURRENT_VERSION).map_err(WinError::api("opening the registry"))
    }

    fn enable_in(root: &Key, exe: &Path, args: &[&str]) -> Result<()> {
        let command = command_line(exe, args)?;
        root.create(RUN)
            .and_then(|key| key.set_string(NAME, command))
            .map_err(WinError::api("writing the autostart entry"))?;
        remove_value(root, APPROVED)
    }

    fn disable_in(root: &Key) -> Result<()> {
        remove_value(root, RUN)?;
        remove_value(root, APPROVED)
    }

    fn is_enabled_in(root: &Key) -> bool {
        let exists = root
            .open(RUN)
            .and_then(|key| key.get_string(NAME))
            .is_ok_and(|command| !command.is_empty());
        exists && !is_blocked_in(root)
    }

    /// The lowest bit of the first byte is set when the user switched the entry off.
    fn is_blocked_in(root: &Key) -> bool {
        let state = root.open(APPROVED).and_then(|key| key.get_value(NAME));
        state.is_ok_and(|value| value.first().is_some_and(|flags| flags & 1 == 1))
    }

    /// Deletes our value from a key. A missing key or value is fine.
    fn remove_value(root: &Key, path: &str) -> Result<()> {
        let result = root.options().read().write().open(path).and_then(|key| key.remove_value(NAME));
        match result {
            Err(e) if e.code() != ERROR_FILE_NOT_FOUND.to_hresult() => Err(WinError::api("removing the autostart entry")(e)),
            _ => Ok(()),
        }
    }

    fn command_line(exe: &Path, args: &[&str]) -> Result<String> {
        let exe = exe
            .to_str()
            .filter(|text| !text.contains(['"', '\0']))
            .filter(|_| exe.is_absolute());
        let exe = exe.ok_or_else(|| WinError::Invalid("autostart needs the full path of the program".into()))?;
        // Always quoted, otherwise `C:\Program.exe` would be tried for `C:\Program Files\...`.
        let mut command = format!("\"{exe}\"");
        for arg in args {
            command.push(' ');
            command.push_str(&quote_arg(arg));
        }
        if command.contains('\0') || command.encode_utf16().count() > MAX_COMMAND {
            return Err(WinError::Invalid("the path of the program is too long for autostart".into()));
        }
        Ok(command)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::path::PathBuf;

        /// Registry key of its own, so tests never touch the real autostart. Removed afterwards.
        struct Scratch {
            path: String,
            key: Key,
        }

        impl Scratch {
            fn new(name: &str) -> Self {
                let path = format!(r"Software\NobleDesktop-Test-autostart-{name}-{}", std::process::id());
                let key = CURRENT_USER.create(&path).unwrap();
                Self { path, key }
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = CURRENT_USER.remove_tree(&self.path);
            }
        }

        fn exe() -> PathBuf {
            PathBuf::from(r"C:\Program Files\NobleDesktop\noble.exe")
        }

        #[test]
        fn enable_and_disable() {
            let scratch = Scratch::new("toggle");
            assert!(!is_enabled_in(&scratch.key));
            disable_in(&scratch.key).unwrap();

            enable_in(&scratch.key, &exe(), &["--hidden"]).unwrap();
            assert!(is_enabled_in(&scratch.key));
            let command = scratch.key.open(RUN).unwrap().get_string(NAME).unwrap();
            assert_eq!(command, r#""C:\Program Files\NobleDesktop\noble.exe" --hidden"#);

            disable_in(&scratch.key).unwrap();
            assert!(!is_enabled_in(&scratch.key));
            disable_in(&scratch.key).unwrap();
        }

        #[test]
        fn respects_the_task_manager() {
            let scratch = Scratch::new("approved");
            enable_in(&scratch.key, &exe(), &[]).unwrap();
            let approved = scratch.key.create(APPROVED).unwrap();
            let mut state = [0; 12];
            for (flags, enabled) in [(2, true), (3, false), (6, true), (7, false)] {
                state[0] = flags;
                approved.set_value(NAME, &state.into()).unwrap();
                assert_eq!(is_enabled_in(&scratch.key), enabled, "flags {flags}");
            }
            enable_in(&scratch.key, &exe(), &[]).unwrap();
            assert!(is_enabled_in(&scratch.key));
        }

        #[test]
        fn rejects_paths_windows_would_misread() {
            assert!(command_line(Path::new("noble.exe"), &[]).is_err());
            assert!(command_line(Path::new("C:\\a\".exe"), &[]).is_err());
            assert!(command_line(Path::new("C:\\a\0.exe"), &[]).is_err());
            assert!(command_line(&exe(), &["a\0b"]).is_err());
            assert!(command_line(&PathBuf::from(format!(r"C:\{}.exe", "a".repeat(260))), &[]).is_err());
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};
    use std::path::Path;

    pub fn enable(_exe: &Path, _args: &[&str]) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn disable() -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn is_enabled() -> bool {
        false
    }

    pub fn is_blocked() -> bool {
        false
    }
}
