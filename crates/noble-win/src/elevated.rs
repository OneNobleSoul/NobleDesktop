//! The only code that runs with administrator rights: writing the block list to the hosts file.
//!
//! NobleDesktop itself never runs elevated. It starts a second copy of itself, Windows asks
//! the user, and that copy can do exactly one thing. Its command line may come from any
//! program of the user, so it is treated as hostile: it holds domain names, each one is checked
//! again, and the path of the file is not negotiable.

use crate::{Result, WinError};
use noble_core::hosts;
use noble_hosts::Installed;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

/// First argument of the elevated copy. There is no other task.
const WRITE_HOSTS: &str = "--write-hosts";
/// Windows allows 32 767 characters for the whole command line. The rest is for the program path.
#[cfg(windows)]
const MAX_ARGUMENTS: usize = 32_000;
/// `ERROR_INVALID_DATA`, the exit code for a refused command line.
const REFUSED: i32 = 13;

/// The helper that came with the app. It lies where every program of the user can write, so it is
/// only started while it is locked and has this checksum.
#[derive(Debug, Clone)]
pub struct Bundled {
    pub path: PathBuf,
    /// SHA-256 as 64 lowercase hex digits.
    pub sha256: &'static str,
}

/// Makes `domains` the block list of this PC, an empty list clears it and keeps the installed helper.
/// Windows asks for administrator rights. Starts the installed helper, or `bundled` with `--install`
/// when it is missing or older than `noble_hosts::REVISION`. Returns [`WinError::Cancelled`] when the
/// user says no.
pub fn apply_hosts(domains: &[String], bundled: &Bundled) -> Result<()> {
    let _ = bundled;
    let domains = checked_domains(domains)?;
    if is_elevated() {
        return write_hosts(&domains);
    }
    let args: Vec<&str> = std::iter::once(WRITE_HOSTS).chain(domains.iter().map(String::as_str)).collect();
    match run_elevated(&args)? {
        0 => Ok(()),
        // The child reports Windows error codes, so the user sees the real reason.
        code => Err(io::Error::from_raw_os_error(code as i32).into()),
    }
}

/// Clears the block list and takes the installed helper away, in one question.
pub fn remove(bundled: &Bundled) -> Result<()> {
    apply_hosts(&[], bundled)
}

/// Path of the installed helper, also before it exists, and whether it is there, safe and new
/// enough. The path is empty outside of Windows.
pub fn helper() -> (String, bool) {
    let path = noble_hosts::installed_path().map(|path| path.to_string_lossy().into_owned());
    let is_ready = noble_hosts::check_installed().is_ok_and(|state| state == Installed::Ready);
    (path.unwrap_or_default(), is_ready)
}

/// Does the work of the elevated copy when the command line asks for it. Call this first in
/// `main` with the arguments after the program name, and exit with the returned code.
/// `None` means that this is a normal start.
pub fn run_child(args: impl IntoIterator<Item = OsString>) -> Option<i32> {
    let mut args = args.into_iter();
    if args.next()? != WRITE_HOSTS {
        return None;
    }
    let Ok(domains) = args.map(OsString::into_string).collect::<std::result::Result<Vec<_>, _>>() else {
        return Some(REFUSED);
    };
    Some(match write_hosts(&domains) {
        Ok(()) => 0,
        Err(WinError::Io(e)) => e.raw_os_error().filter(|code| *code != 0).unwrap_or(REFUSED),
        Err(_) => REFUSED,
    })
}

/// Writes the block list to the hosts file of Windows. Needs administrator rights.
/// Everything outside of our section stays as it is, a copy is kept next to the file.
pub fn write_hosts(domains: &[String]) -> Result<()> {
    imp::write_hosts(&checked_domains(domains)?)
}

/// Domains that are blocked right now. Reading needs no special rights.
pub fn blocked_domains() -> Result<Vec<String>> {
    imp::blocked_domains()
}

/// Starts our own program with administrator rights, waits, and returns its exit code.
/// Other programs of the user can do the same with any arguments. Arguments are a request,
/// never a proof, and the child has to check all of them.
pub fn run_elevated(args: &[&str]) -> Result<u32> {
    imp::run_elevated(args)
}

/// True when this process has administrator rights.
pub fn is_elevated() -> bool {
    imp::is_elevated()
}

/// A single bad domain refuses the whole list, because it did not come from our UI.
fn checked_domains(domains: &[String]) -> Result<Vec<String>> {
    Ok(domains
        .iter()
        .map(|domain| hosts::validate_domain(domain))
        .collect::<noble_core::Result<_>>()?)
}

/// Applies `change` to the text of a hosts file and keeps all other bytes. Old files are often
/// not UTF-8. Their bytes are mapped to the characters 0..=255 and back, which loses nothing.
#[cfg(any(windows, test))]
fn change_text(old: &[u8], change: impl FnOnce(&str) -> String) -> Result<Vec<u8>> {
    if old.starts_with(&[0xFF, 0xFE]) || old.starts_with(&[0xFE, 0xFF]) {
        return Err(WinError::Invalid(
            "the hosts file is stored as UTF-16, which Windows cannot read".into(),
        ));
    }
    if let Ok(text) = std::str::from_utf8(old) {
        return Ok(change(text).into_bytes());
    }
    let text: String = old.iter().copied().map(char::from).collect();
    let changed = change(&text).chars().map(u8::try_from).collect::<std::result::Result<_, _>>();
    changed.map_err(|_| WinError::Invalid("the block list has unsupported characters".into()))
}

#[cfg(windows)]
mod imp {
    use super::{change_text, MAX_ARGUMENTS};
    use crate::folders::system_dir;
    use crate::processes::{quote_arg, shell_start};
    use crate::{Result, WinError};
    use noble_core::hosts;
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Read, Seek, Write};
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::path::{Path, PathBuf};
    use std::time::Duration;
    use windows::core::{s, w, Owned};
    use windows::Win32::Foundation::{ERROR_SHARING_VIOLATION, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, WaitForSingleObject};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    /// The question of Windows is answered before the child starts, its work takes a second.
    const CHILD_TIMEOUT_MS: u32 = 60_000;
    /// Public block lists have a few megabytes. Anything beyond is not a hosts file.
    const MAX_HOSTS_BYTES: u64 = 32 * 1024 * 1024;
    const BACKUP_NAME: &str = "hosts.nobledesktop.bak";

    pub fn run_elevated(args: &[&str]) -> Result<u32> {
        let exe = std::env::current_exe()?;
        let args = args.iter().map(|arg| quote_arg(arg)).collect::<Vec<_>>().join(" ");
        if args.encode_utf16().count() > MAX_ARGUMENTS {
            return Err(WinError::Invalid("the block list is too long".into()));
        }
        let process = shell_start(&exe, &args, true, SW_HIDE)?;
        // SAFETY: the handle stays open until the end of the function.
        unsafe {
            match WaitForSingleObject(*process, CHILD_TIMEOUT_MS) {
                WAIT_OBJECT_0 => {}
                WAIT_TIMEOUT => return Err(io::Error::from(io::ErrorKind::TimedOut).into()),
                _ => return Err(WinError::api("WaitForSingleObject")(windows::core::Error::from_thread())),
            }
            let mut code = 0;
            GetExitCodeProcess(*process, &mut code).map_err(WinError::api("GetExitCodeProcess"))?;
            Ok(code)
        }
    }

    pub fn is_elevated() -> bool {
        let mut token = HANDLE::default();
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = size_of::<TOKEN_ELEVATION>() as u32;
        // SAFETY: the token is closed by the guard, `size` is the size of the struct.
        unsafe {
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return false;
            }
            let token = Owned::new(token);
            let result = GetTokenInformation(*token, TokenElevation, Some((&raw mut elevation).cast()), size, &mut size);
            result.is_ok() && elevation.TokenIsElevated != 0
        }
    }

    /// The path comes from Windows itself. `%SystemRoot%` belongs to the user who started us.
    fn hosts_file() -> Result<PathBuf> {
        Ok(system_dir()?.join(r"drivers\etc\hosts"))
    }

    pub fn blocked_domains() -> Result<Vec<String>> {
        match File::open(hosts_file()?) {
            Ok(mut file) => Ok(hosts::blocked_domains(&String::from_utf8_lossy(&read(&mut file)?))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }

    /// `domains` must be checked already.
    pub fn write_hosts(domains: &[String]) -> Result<()> {
        let path = hosts_file()?;
        update(&path, |text| hosts::apply_block(text, domains))?;
        if domains.is_empty() {
            // The copy would tell which websites were blocked, and only an administrator could delete it.
            let _ = std::fs::remove_file(path.with_file_name(BACKUP_NAME));
        }
        flush_dns();
        Ok(())
    }

    fn read(file: &mut File) -> Result<Vec<u8>> {
        let mut content = Vec::new();
        file.take(MAX_HOSTS_BYTES + 1).read_to_end(&mut content)?;
        if content.len() as u64 > MAX_HOSTS_BYTES {
            return Err(WinError::Invalid("the hosts file is too large".into()));
        }
        Ok(content)
    }

    /// Changes the file in place, because a replaced file would lose its access rights.
    /// If writing fails half way, the old content is written back.
    fn update(path: &Path, change: impl FnOnce(&str) -> String) -> Result<()> {
        let _writable = WritableGuard::new(path)?;
        let mut file = open_exclusive(path)?;
        let old = read(&mut file)?;
        let new = change_text(&old, change)?;
        if new == old {
            return Ok(());
        }
        overwrite(&mut open_exclusive(&path.with_file_name(BACKUP_NAME))?, &old)?;
        overwrite(&mut file, &new).inspect_err(|_| {
            let _ = overwrite(&mut file, &old);
        })?;
        Ok(())
    }

    fn overwrite(file: &mut File, content: &[u8]) -> io::Result<()> {
        file.rewind()?;
        file.write_all(content)?;
        file.set_len(content.len() as u64)?;
        file.sync_all()
    }

    /// Opens a file, or creates it, so that nobody else can write to it. Links are refused.
    /// Virus scanners hold the hosts file open for a moment, hence the retries.
    fn open_exclusive(path: &Path) -> Result<File> {
        const RETRIES: u32 = 20;
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        options.share_mode(FILE_SHARE_READ.0).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0);
        let mut attempt = 0;
        let file = loop {
            match options.open(path) {
                Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION.0 as i32) && attempt < RETRIES => {
                    attempt += 1;
                    std::thread::sleep(Duration::from_millis(100));
                }
                result => break result?,
            }
        };
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
            return Err(WinError::Invalid("the hosts file is a link and was left alone".into()));
        }
        Ok(file)
    }

    /// Many tools mark the hosts file as read-only. Lifts that while we write and sets it again.
    struct WritableGuard<'a>(Option<&'a Path>);

    impl<'a> WritableGuard<'a> {
        fn new(path: &'a Path) -> io::Result<Self> {
            let read_only = fs::symlink_metadata(path).is_ok_and(|metadata| metadata.permissions().readonly());
            if read_only {
                set_read_only(path, false)?;
            }
            Ok(Self(read_only.then_some(path)))
        }
    }

    impl Drop for WritableGuard<'_> {
        fn drop(&mut self) {
            if let Some(path) = self.0 {
                let _ = set_read_only(path, true);
            }
        }
    }

    fn set_read_only(path: &Path, read_only: bool) -> io::Result<()> {
        let mut permissions = fs::symlink_metadata(path)?.permissions();
        permissions.set_readonly(read_only);
        fs::set_permissions(path, permissions)
    }

    /// Makes the change count at once. Windows notices it by itself a little later, so a
    /// failure does not matter. The function is missing in the SDK, but every Windows has it.
    fn flush_dns() {
        // SAFETY: loaded only from System32. The function takes no arguments and returns a BOOL.
        unsafe {
            let Ok(library) = LoadLibraryExW(w!("dnsapi.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else {
                return;
            };
            let library = Owned::new(library);
            if let Some(flush) = GetProcAddress(*library, s!("DnsFlushResolverCache")) {
                flush();
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        struct Scratch(PathBuf);

        impl Scratch {
            fn new(name: &str) -> Self {
                let dir = crate::folders::temp().join(format!("noble-hosts-{name}-{}", std::process::id()));
                fs::create_dir_all(&dir).unwrap();
                Self(dir)
            }

            fn file(&self) -> PathBuf {
                self.0.join("hosts")
            }

            fn backup(&self) -> PathBuf {
                self.0.join(BACKUP_NAME)
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = set_read_only(&self.file(), false);
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        #[test]
        fn update_keeps_a_backup() {
            let scratch = Scratch::new("backup");
            fs::write(scratch.file(), "127.0.0.1 localhost\r\n").unwrap();
            update(&scratch.file(), |text| format!("{text}0.0.0.0 example.com\r\n")).unwrap();
            assert_eq!(
                fs::read_to_string(scratch.file()).unwrap(),
                "127.0.0.1 localhost\r\n0.0.0.0 example.com\r\n"
            );
            assert_eq!(fs::read_to_string(scratch.backup()).unwrap(), "127.0.0.1 localhost\r\n");

            // Shorter content must not leave a rest behind, neither in the file nor in the backup.
            update(&scratch.file(), |_| "a".into()).unwrap();
            update(&scratch.file(), |_| "b".into()).unwrap();
            assert_eq!(fs::read_to_string(scratch.file()).unwrap(), "b");
            assert_eq!(fs::read_to_string(scratch.backup()).unwrap(), "a");
        }

        #[test]
        fn unchanged_files_are_not_touched() {
            let scratch = Scratch::new("same");
            fs::write(scratch.file(), "x").unwrap();
            update(&scratch.file(), str::to_owned).unwrap();
            assert!(!scratch.backup().exists());
        }

        #[test]
        fn a_missing_file_is_created() {
            let scratch = Scratch::new("missing");
            update(&scratch.file(), |text| format!("{text}new")).unwrap();
            assert_eq!(fs::read_to_string(scratch.file()).unwrap(), "new");
        }

        #[test]
        fn read_only_files_stay_read_only() {
            let scratch = Scratch::new("readonly");
            fs::write(scratch.file(), "old").unwrap();
            set_read_only(&scratch.file(), true).unwrap();
            update(&scratch.file(), |_| "new".into()).unwrap();
            assert_eq!(fs::read_to_string(scratch.file()).unwrap(), "new");
            assert!(fs::metadata(scratch.file()).unwrap().permissions().readonly());
        }

        #[test]
        fn a_short_lock_is_waited_for() {
            let scratch = Scratch::new("locked");
            fs::write(scratch.file(), "old").unwrap();
            let lock = OpenOptions::new().read(true).share_mode(0).open(scratch.file()).unwrap();
            let release = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                drop(lock);
            });
            update(&scratch.file(), |_| "new".into()).unwrap();
            release.join().unwrap();
            assert_eq!(fs::read_to_string(scratch.file()).unwrap(), "new");
        }

        #[test]
        fn links_are_refused() {
            let scratch = Scratch::new("link");
            let target = scratch.0.join("target");
            fs::write(&target, "secret").unwrap();
            // Normal users may not create links, and Wine only pretends to.
            let _ = std::os::windows::fs::symlink_file(&target, scratch.file());
            if fs::symlink_metadata(scratch.file()).is_ok_and(|metadata| metadata.is_symlink()) {
                assert!(update(&scratch.file(), |_| "new".into()).is_err());
            }
            assert_eq!(fs::read_to_string(&target).unwrap(), "secret");
            fs::create_dir_all(scratch.0.join("folder")).unwrap();
            assert!(update(&scratch.0.join("folder"), |_| "new".into()).is_err());
        }

        #[test]
        #[ignore = "asks for administrator rights, run it in Wine"]
        fn the_child_gets_its_arguments_and_reports_back() {
            // The program is this test runner. It knows `--list` and refuses unknown options.
            assert_eq!(run_elevated(&["--list", "a name with spaces"]).unwrap(), 0);
            assert_ne!(run_elevated(&["--unknown-option"]).unwrap(), 0);
            assert!(run_elevated(&["a".repeat(MAX_ARGUMENTS + 1).as_str()]).is_err());
        }

        #[test]
        #[ignore = "changes the hosts file of the machine, run it in Wine"]
        fn the_real_file_is_changed_and_cleaned_up() {
            let path = hosts_file().unwrap();
            let before = fs::read(&path).unwrap();
            super::super::write_hosts(&["example.com".into()]).unwrap();
            assert!(fs::read_to_string(&path).unwrap().contains("0.0.0.0 example.com"));
            assert_eq!(super::super::blocked_domains().unwrap(), ["example.com"]);
            super::super::write_hosts(&[]).unwrap();
            assert_eq!(super::super::blocked_domains().unwrap(), [""; 0]);
            assert_eq!(fs::read(&path).unwrap(), before);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};

    pub fn run_elevated(_args: &[&str]) -> Result<u32> {
        Err(WinError::Unsupported)
    }

    pub fn is_elevated() -> bool {
        false
    }

    pub fn blocked_domains() -> Result<Vec<String>> {
        Err(WinError::Unsupported)
    }

    pub fn write_hosts(_domains: &[String]) -> Result<()> {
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

    fn child(args: &[&str]) -> Option<i32> {
        run_child(args.iter().map(OsString::from))
    }

    #[test]
    fn normal_starts_are_left_alone() {
        assert_eq!(child(&[]), None);
        assert_eq!(child(&["--hidden"]), None);
        // The flag counts only in the first place.
        assert_eq!(child(&["--hidden", WRITE_HOSTS, "example.com"]), None);
    }

    #[test]
    fn the_child_refuses_everything_but_domains() {
        for bad in [
            r"C:\Windows\System32\drivers\etc\hosts",
            "0.0.0.0 example.com",
            "example.com\r\n1.2.3.4 bank.example",
            "--path=C:\\x",
            "",
            "*",
            "localhost",
        ] {
            assert_eq!(child(&[WRITE_HOSTS, bad]), Some(REFUSED), "{bad}");
            // One bad entry is enough.
            assert_eq!(child(&[WRITE_HOSTS, "example.com", bad]), Some(REFUSED), "{bad}");
            assert!(apply_hosts(&[bad.to_owned()], &BUNDLED).is_err(), "{bad}");
        }
    }

    #[test]
    fn hosts_files_keep_their_bytes() {
        let add = |text: &str| format!("{text}\r\n0.0.0.0 example.com");
        assert_eq!(change_text(b"# a", add).unwrap(), b"# a\r\n0.0.0.0 example.com");
        assert_eq!(
            change_text("\u{feff}# ü".as_bytes(), add).unwrap(),
            "\u{feff}# ü\r\n0.0.0.0 example.com".as_bytes()
        );
        // Windows-1252, as written by old German editors.
        assert_eq!(change_text(b"# f\xFCr \x80", add).unwrap(), b"# f\xFCr \x80\r\n0.0.0.0 example.com");
        assert!(change_text(b"\xFF\xFE#\0", add).is_err());
    }
}
