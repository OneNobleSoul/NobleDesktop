//! Reads and writes the hosts file of Windows.

use std::io;

/// Makes `domains` the block list, an empty list removes it. They must be checked already. Keeps
/// every other byte of the file and its access rights, and a copy of it while there is a list.
/// Refuses links, UTF-16 and files above 32 MiB.
pub fn write(domains: &[String]) -> io::Result<()> {
    imp::write(domains)
}

/// Domains that are blocked right now, empty without a file. Needs no special rights, and refuses
/// the same files as [`write`], so that Windows does not ask for a change that cannot work.
pub fn blocked_domains() -> io::Result<Vec<String>> {
    imp::blocked_domains()
}

/// Applies `change` to the text of a hosts file and keeps all other bytes. Old files are often
/// not UTF-8. Their bytes are mapped to the characters 0..=255 and back, which loses nothing.
#[cfg(any(windows, test))]
fn change_text(old: &[u8], change: impl FnOnce(&str) -> String) -> io::Result<Vec<u8>> {
    if let Ok(text) = std::str::from_utf8(old) {
        return Ok(change(text).into_bytes());
    }
    let text: String = old.iter().copied().map(char::from).collect();
    let changed = change(&text).chars().map(u8::try_from).collect::<Result<_, _>>();
    changed.map_err(|_| refused("the block list has unsupported characters"))
}

/// Reads a hosts file. Public block lists have a few megabytes, anything beyond is something else.
#[cfg(any(windows, test))]
fn read(file: impl io::Read) -> io::Result<Vec<u8>> {
    use io::Read;
    const MAX_BYTES: u64 = 32 * 1024 * 1024;
    let mut content = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut content)?;
    if content.len() as u64 > MAX_BYTES {
        return Err(refused("the hosts file is too large"));
    }
    if content.starts_with(&[0xFF, 0xFE]) || content.starts_with(&[0xFE, 0xFF]) {
        return Err(refused("the hosts file is stored as UTF-16, which Windows cannot read"));
    }
    Ok(content)
}

#[cfg(any(windows, test))]
fn refused(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

#[cfg(windows)]
mod imp {
    use super::{change_text, read, refused};
    use crate::patiently;
    use noble_core::hosts;
    use std::ffi::OsString;
    use std::fs::{self, File, Metadata, OpenOptions};
    use std::io::{self, Seek, Write};
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::path::{Path, PathBuf};
    use windows::core::{s, w, Owned};
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
    use windows::Win32::System::SystemInformation::GetSystemDirectoryW;

    const BACKUP_NAME: &str = "hosts.nobledesktop.bak";

    pub fn write(domains: &[String]) -> io::Result<()> {
        let path = hosts_file()?;
        update(&path, |text| hosts::apply_block(text, domains))?;
        if domains.is_empty() {
            // The copy would tell which websites were blocked, and only an administrator could delete it.
            remove_file(&path.with_file_name(BACKUP_NAME))?;
        }
        flush_dns();
        Ok(())
    }

    pub fn blocked_domains() -> io::Result<Vec<String>> {
        let path = hosts_file()?;
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            metadata => check(&metadata?)?,
        }
        let content = read(File::open(&path)?)?;
        Ok(hosts::blocked_domains(&String::from_utf8_lossy(&content)))
    }

    /// The path comes from Windows itself. `%SystemRoot%` belongs to the user who started us.
    fn hosts_file() -> io::Result<PathBuf> {
        let mut buffer = [0; 1024];
        // SAFETY: the buffer is passed as a slice, so the function knows its length.
        let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
        // A length beyond the buffer means that the path did not fit.
        if length == 0 || length >= buffer.len() {
            return Err(io::Error::last_os_error());
        }
        Ok(PathBuf::from(OsString::from_wide(&buffer[..length])).join(r"drivers\etc\hosts"))
    }

    /// Changes the file in place, because a replaced file would lose its access rights.
    /// If writing fails half way, the old content is written back.
    fn update(path: &Path, change: impl FnOnce(&str) -> String) -> io::Result<()> {
        let _writable = WritableGuard::new(path)?;
        let mut file = open_exclusive(path)?;
        let old = read(&mut file)?;
        let new = change_text(&old, change)?;
        if new == old {
            return Ok(());
        }
        let backup = path.with_file_name(BACKUP_NAME);
        // Always a new file. An old one could be another name of a file that must not change.
        remove_file(&backup)?;
        let mut copy = OpenOptions::new().write(true).create_new(true).open(&backup)?;
        copy.write_all(&old)?;
        copy.sync_all()?;
        overwrite(&mut file, &new).inspect_err(|_| {
            let _ = overwrite(&mut file, &old);
        })
    }

    fn remove_file(path: &Path) -> io::Result<()> {
        match patiently(|| fs::remove_file(path)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn overwrite(file: &mut File, content: &[u8]) -> io::Result<()> {
        file.rewind()?;
        file.write_all(content)?;
        file.set_len(content.len() as u64)?;
        file.sync_all()
    }

    /// Opens a file, or creates it, so that nobody else can write to it. Links are refused.
    fn open_exclusive(path: &Path) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        options.share_mode(FILE_SHARE_READ.0).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0);
        let file = patiently(|| options.open(path))?;
        check(&file.metadata()?)?;
        Ok(file)
    }

    fn check(metadata: &Metadata) -> io::Result<()> {
        if metadata.is_file() && metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 {
            return Ok(());
        }
        Err(refused("the hosts file is a link and was left alone"))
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
        use std::time::Duration;
        use tempfile::TempDir;

        struct Scratch(TempDir);

        impl Scratch {
            fn new() -> Self {
                Self(tempfile::tempdir().unwrap())
            }

            fn with(content: &str) -> Self {
                let scratch = Self::new();
                fs::write(scratch.file(), content).unwrap();
                scratch
            }

            fn file(&self) -> PathBuf {
                self.0.path().join("hosts")
            }

            fn backup(&self) -> PathBuf {
                self.0.path().join(BACKUP_NAME)
            }
        }

        #[test]
        fn update_keeps_a_backup() {
            let scratch = Scratch::with("127.0.0.1 localhost\r\n");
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
        fn a_planted_backup_leads_nowhere() {
            let scratch = Scratch::with("old");
            let other = scratch.0.path().join("other");
            fs::write(&other, "precious").unwrap();
            fs::hard_link(&other, scratch.backup()).unwrap();
            update(&scratch.file(), |_| "new".into()).unwrap();
            assert_eq!(fs::read_to_string(&other).unwrap(), "precious");
            assert_eq!(fs::read_to_string(scratch.backup()).unwrap(), "old");
        }

        #[test]
        fn unchanged_files_are_not_touched() {
            let scratch = Scratch::with("x");
            update(&scratch.file(), str::to_owned).unwrap();
            assert!(!scratch.backup().exists());
        }

        #[test]
        fn a_missing_file_is_created() {
            let scratch = Scratch::new();
            update(&scratch.file(), |text| format!("{text}new")).unwrap();
            assert_eq!(fs::read_to_string(scratch.file()).unwrap(), "new");
        }

        #[test]
        fn read_only_files_stay_read_only() {
            let scratch = Scratch::with("old");
            set_read_only(&scratch.file(), true).unwrap();
            update(&scratch.file(), |_| "new".into()).unwrap();
            assert_eq!(fs::read_to_string(scratch.file()).unwrap(), "new");
            assert!(fs::metadata(scratch.file()).unwrap().permissions().readonly());
            set_read_only(&scratch.file(), false).unwrap();
        }

        #[test]
        fn a_short_lock_is_waited_for() {
            let scratch = Scratch::with("old");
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
        fn links_and_folders_are_refused() {
            let scratch = Scratch::new();
            let target = scratch.0.path().join("target");
            fs::write(&target, "secret").unwrap();
            // Normal users may not create links, and Wine only pretends to.
            let _ = std::os::windows::fs::symlink_file(&target, scratch.file());
            if fs::symlink_metadata(scratch.file()).is_ok_and(|metadata| metadata.is_symlink()) {
                assert!(update(&scratch.file(), |_| "new".into()).is_err());
            }
            assert_eq!(fs::read_to_string(&target).unwrap(), "secret");
            let folder = scratch.0.path().join("folder");
            fs::create_dir(&folder).unwrap();
            assert!(update(&folder, |_| "new".into()).is_err());
        }

        #[test]
        #[ignore = "changes the hosts file of this PC and needs administrator rights"]
        fn writes_and_cleans_up_on_real_windows() {
            let path = hosts_file().unwrap();
            let before = fs::read(&path).unwrap();
            super::super::write(&["example.com".into()]).unwrap();
            assert!(fs::read_to_string(&path).unwrap().contains("0.0.0.0 example.com"));
            assert!(path.with_file_name(BACKUP_NAME).exists());
            assert_eq!(super::super::blocked_domains().unwrap(), ["example.com"]);
            super::super::write(&[]).unwrap();
            assert_eq!(super::super::blocked_domains().unwrap(), [""; 0]);
            assert!(!path.with_file_name(BACKUP_NAME).exists());
            assert_eq!(fs::read(&path).unwrap(), before);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io;

    pub fn write(_domains: &[String]) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn blocked_domains() -> io::Result<Vec<String>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noble_core::hosts;

    #[test]
    fn files_keep_their_bytes() {
        let add = |text: &str| format!("{text}\r\n0.0.0.0 example.com");
        assert_eq!(change_text(b"# a", add).unwrap(), b"# a\r\n0.0.0.0 example.com");
        assert_eq!(
            change_text("\u{feff}# ü".as_bytes(), add).unwrap(),
            "\u{feff}# ü\r\n0.0.0.0 example.com".as_bytes()
        );
        // Windows-1252, as written by old German editors.
        assert_eq!(change_text(b"# f\xFCr \x80", add).unwrap(), b"# f\xFCr \x80\r\n0.0.0.0 example.com");
    }

    #[test]
    fn a_list_comes_and_goes_without_a_trace() {
        for original in [&b""[..], b"# f\xFCr\r\n127.0.0.1 nas", b"\xEF\xBB\xBF# a\n", b"\0\xFF\r\r\n"] {
            let blocked = change_text(original, |text| hosts::apply_block(text, &["example.com".into()])).unwrap();
            assert!(blocked.starts_with(original) && blocked.len() > original.len());
            let released = change_text(&blocked, |text| hosts::apply_block(text, &[])).unwrap();
            assert_eq!(released, original);
        }
    }

    #[test]
    fn strange_files_are_refused() {
        assert_eq!(read(&b"127.0.0.1 a"[..]).unwrap(), b"127.0.0.1 a");
        for utf16 in [&b"\xFF\xFE#\0"[..], b"\xFE\xFF\0#"] {
            assert!(read(utf16).unwrap_err().to_string().contains("UTF-16"));
        }
        assert_eq!(read(io::repeat(b'#')).unwrap_err().to_string(), "the hosts file is too large");
    }
}
