//! Puts the program below Program Files and takes it away again.

use crate::Installed;
use std::io;
use std::path::PathBuf;

/// Path of the installed program, also before it exists. The folder comes from Windows, never from
/// an environment variable. `Unsupported` on other systems.
pub fn installed_path() -> io::Result<PathBuf> {
    imp::installed_path()
}

/// Looks at Program Files, the folder and the program: only administrators can write, and no link
/// is on the way to them. `Unsupported` on other systems.
pub fn check_installed() -> io::Result<Installed> {
    imp::check_installed()
}

/// Copies the running program to [`installed_path`]. Opens its own file so that nobody can write
/// to it, compares the bytes with `sha256` and writes exactly these bytes. Creates the folder for
/// administrators only and refuses an existing one that others can write to.
pub fn install(sha256: &str) -> io::Result<()> {
    imp::install(sha256)
}

/// Takes the program away. A running program cannot delete itself, so it gets another name and
/// Windows deletes it at the next start.
pub fn remove() -> io::Result<()> {
    imp::remove()
}

#[cfg(windows)]
mod imp {
    use crate::rights::{create_with, final_path, is_protected, open, windows_error};
    use crate::{patiently, verified, Installed, CHANGED, UNSAFE_FOLDER};
    use std::ffi::OsString;
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Write};
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::FromRawHandle;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::Foundation::GENERIC_WRITE;
    use windows::Win32::Storage::FileSystem::{
        CreateDirectoryW, CreateFileW, MoveFileExW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_NONE, FILE_SHARE_READ,
        MOVEFILE_DELAY_UNTIL_REBOOT,
    };
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_ProgramFiles, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

    const FOLDER: &str = "NobleDesktop";
    const PROGRAM: &str = "nobledesktop-hosts.exe";
    /// Start of the name of files that are not needed any more or not ready yet.
    const SPARE: &str = "nobledesktop-hosts-";
    /// Owned by administrators. They and the system may do everything, users may read and run.
    /// Nothing comes from the folder above.
    const FOLDER_RIGHTS: PCWSTR = w!("O:BAG:BAD:PAI(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)");
    const FILE_RIGHTS: PCWSTR = w!("O:BAG:BAD:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;0x1200a9;;;BU)");

    pub fn installed_path() -> io::Result<PathBuf> {
        // SAFETY: the id lives for the whole call. The returned string is ours and is freed once.
        let base = unsafe {
            let path = SHGetKnownFolderPath(&FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, None).map_err(windows_error)?;
            let base = OsString::from_wide(path.as_wide());
            CoTaskMemFree(Some(path.as_ptr().cast()));
            base
        };
        Ok(PathBuf::from(base).join(FOLDER).join(PROGRAM))
    }

    pub fn check_installed() -> io::Result<Installed> {
        state_of(&installed_path()?)
    }

    pub(super) fn state_of(program: &Path) -> io::Result<Installed> {
        // Without a program there is nothing to take away, whoever can write to the folder.
        if matches!(fs::symlink_metadata(program), Err(error) if error.kind() == io::ErrorKind::NotFound) {
            return Ok(Installed::Missing);
        }
        let folder = folder_of(program);
        for path in [folder_of(folder), folder, program] {
            if !is_protected(path)? {
                return Ok(Installed::Unsafe);
            }
        }
        Ok(Installed::Ready)
    }

    pub fn install(sha256: &str) -> io::Result<()> {
        let program = own_program(sha256)?;
        let target = installed_path()?;
        let folder = folder_of(&target);
        require_protected(folder_of(folder))?;
        create_folder(folder)?;
        require_protected(folder)?;
        let new = spare_name(folder);
        let result = write_new(&new, &program).and_then(|()| patiently(|| fs::rename(&new, &target)));
        if result.is_err() {
            let _ = fs::remove_file(&new);
        }
        result?;
        sweep(folder);
        require_protected(&target)
    }

    pub fn remove() -> io::Result<()> {
        let program = installed_path()?;
        let folder = folder_of(&program);
        match open(folder).and_then(|folder| final_path(&folder)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            // Whatever a link leads to is not ours.
            Ok(real) if !real.as_os_str().eq_ignore_ascii_case(folder) => return Err(unsafe_folder()),
            result => drop(result?),
        }
        if let Err(error) = fs::remove_file(&program) {
            if error.kind() != io::ErrorKind::NotFound {
                let old = spare_name(folder);
                patiently(|| fs::rename(&program, &old))?;
                delete_at_next_start(&old)?;
            }
        }
        sweep(folder);
        // Only when it is empty, now or at the next start.
        fs::remove_dir(folder).or_else(|_| delete_at_next_start(folder))
    }

    fn folder_of(path: &Path) -> &Path {
        path.parent().unwrap_or(path)
    }

    fn unsafe_folder() -> io::Error {
        io::Error::from_raw_os_error(UNSAFE_FOLDER as i32)
    }

    fn require_protected(path: &Path) -> io::Result<()> {
        is_protected(path)?.then_some(()).ok_or_else(unsafe_folder)
    }

    /// The bytes of the running program. Its file may lie where every program of the user can write, so
    /// only what was compared is used afterwards.
    fn own_program(sha256: &str) -> io::Result<Vec<u8>> {
        let file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ.0)
            .open(std::env::current_exe()?)?;
        verified(file, sha256)?.ok_or_else(|| io::Error::from_raw_os_error(CHANGED as i32))
    }

    fn create_folder(path: &Path) -> io::Result<()> {
        // SAFETY: the path and the rights live for the whole call.
        let result = create_with(FOLDER_RIGHTS, |rights| unsafe {
            CreateDirectoryW(&HSTRING::from(path), Some(rights))
        });
        match result {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            result => result,
        }
    }

    fn write_new(path: &Path, content: &[u8]) -> io::Result<()> {
        // SAFETY: the path and the rights live for the whole call. The new handle has no other owner.
        let mut file = unsafe {
            let handle = create_with(FILE_RIGHTS, |rights| {
                CreateFileW(
                    &HSTRING::from(path),
                    GENERIC_WRITE.0,
                    FILE_SHARE_NONE,
                    Some(rights),
                    CREATE_NEW,
                    FILE_ATTRIBUTE_NORMAL,
                    None,
                )
            })?;
            File::from_raw_handle(handle.0)
        };
        file.write_all(content)?;
        file.sync_all()
    }

    fn spare_name(folder: &Path) -> PathBuf {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        folder.join(format!("{SPARE}{:x}-{:x}.tmp", now.as_nanos(), std::process::id()))
    }

    /// Deletes what earlier runs left behind. A program that still runs goes at the next start of Windows.
    fn sweep(folder: &Path) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name();
            if name.to_str().is_some_and(|name| name.starts_with(SPARE) && name.ends_with(".tmp")) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    fn delete_at_next_start(path: &Path) -> io::Result<()> {
        // SAFETY: the path lives for the whole call.
        unsafe { MoveFileExW(&HSTRING::from(path), None, MOVEFILE_DELAY_UNTIL_REBOOT) }.map_err(windows_error)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::imp::state_of;
    use crate::Installed;

    #[test]
    fn a_folder_of_the_user_is_not_safe() {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("helper.exe");
        assert_eq!(state_of(&program).unwrap(), Installed::Missing);
        assert_eq!(state_of(&dir.path().join(r"none\helper.exe")).unwrap(), Installed::Missing);
        std::fs::write(&program, "program").unwrap();
        assert_eq!(state_of(&program).unwrap(), Installed::Unsafe);
    }

    #[test]
    #[ignore = "Wine has other owners"]
    fn windows_itself_is_safe_on_real_windows() {
        // Owned by the installer of Windows, like the folder above.
        let program = std::path::Path::new(&std::env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe");
        assert_eq!(state_of(&program).unwrap(), Installed::Ready);
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::Installed;
    use std::io;
    use std::path::PathBuf;

    pub fn installed_path() -> io::Result<PathBuf> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn check_installed() -> io::Result<Installed> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn install(_sha256: &str) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn remove() -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}
