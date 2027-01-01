//! Known folders. The locations come from Windows itself. Environment variables are
//! only used for the temporary folder, because Windows defines it through them.

use crate::Result;
use noble_core::cleanup::CleanupRoots;
use std::path::{Path, PathBuf};

/// Folders NobleDesktop works with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    Home,
    Desktop,
    /// What lies here is on the desktop of every user.
    PublicDesktop,
    Documents,
    Downloads,
    Pictures,
    Music,
    Videos,
    LocalAppData,
    RoamingAppData,
    ProgramData,
    StartMenu,
    CommonStartMenu,
}

/// Current location of a known folder. It does not have to exist.
pub fn path(folder: Folder) -> Result<PathBuf> {
    imp::path(folder)
}

/// Where people keep their files, also when the folders were moved, for example into OneDrive.
/// Some of them may not exist.
pub fn personal() -> Vec<PathBuf> {
    use Folder::*;
    let mut folders = Vec::new();
    for folder in [Desktop, Documents, Downloads, Pictures, Music, Videos] {
        // Two of them can share one place.
        if let Some(path) = path(folder).ok().filter(|path| !folders.contains(path)) {
            folders.push(path);
        }
    }
    folders
}

/// `C:\Windows`, also in a remote desktop session where each user has a private one.
pub fn windows_dir() -> Result<PathBuf> {
    imp::windows_dir()
}

/// `C:\Windows\System32`.
pub fn system_dir() -> Result<PathBuf> {
    imp::system_dir()
}

/// Temporary folder of the current user, without 8.3 short names.
pub fn temp() -> PathBuf {
    // Collecting the components drops the trailing backslash.
    imp::long_path(std::env::temp_dir()).components().collect()
}

/// Folders the cleaner may look at. Folders Windows does not report stay `None`.
pub fn cleanup_roots() -> CleanupRoots {
    let local_app_data = path(Folder::LocalAppData).ok();
    CleanupRoots {
        user_temp: safe_temp(temp(), local_app_data.as_deref()),
        windows_temp: windows_dir().ok().map(|dir| dir.join("Temp")),
        local_app_data,
        roaming_app_data: path(Folder::RoamingAppData).ok(),
        home: path(Folder::Home).ok(),
        windows_dir: windows_dir().ok(),
    }
}

/// `TEMP` is set by the user and may point to a folder with real files. Only a folder that is
/// called temp or tmp is cleaned (`Temp\2` in remote sessions), otherwise the Windows default.
fn safe_temp(temp: PathBuf, local_app_data: Option<&Path>) -> Option<PathBuf> {
    let named_temp = temp
        .ancestors()
        .take(2)
        .filter_map(Path::file_name)
        .any(|name| name.eq_ignore_ascii_case("temp") || name.eq_ignore_ascii_case("tmp"));
    if named_temp {
        Some(temp)
    } else {
        local_app_data.map(|dir| dir.join("Temp"))
    }
}

#[cfg(windows)]
pub(crate) use imp::take_task_string;

#[cfg(windows)]
mod imp {
    use super::Folder;
    use crate::{Result, WinError};
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use windows::core::{GUID, HSTRING, PWSTR};
    use windows::Win32::Storage::FileSystem::GetLongPathNameW;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::System::SystemInformation::{GetSystemDirectoryW, GetSystemWindowsDirectoryW};
    use windows::Win32::UI::Shell::{
        FOLDERID_CommonStartMenu, FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_LocalAppData, FOLDERID_Music,
        FOLDERID_Pictures, FOLDERID_Profile, FOLDERID_ProgramData, FOLDERID_PublicDesktop, FOLDERID_RoamingAppData, FOLDERID_StartMenu,
        FOLDERID_Videos, SHGetKnownFolderPath, KF_FLAG_DONT_VERIFY,
    };

    /// Longest path Windows supports, in UTF-16 units.
    const MAX_LONG_PATH: usize = 32_768;

    fn folder_id(folder: Folder) -> GUID {
        match folder {
            Folder::Home => FOLDERID_Profile,
            Folder::Desktop => FOLDERID_Desktop,
            Folder::PublicDesktop => FOLDERID_PublicDesktop,
            Folder::Documents => FOLDERID_Documents,
            Folder::Downloads => FOLDERID_Downloads,
            Folder::Pictures => FOLDERID_Pictures,
            Folder::Music => FOLDERID_Music,
            Folder::Videos => FOLDERID_Videos,
            Folder::LocalAppData => FOLDERID_LocalAppData,
            Folder::RoamingAppData => FOLDERID_RoamingAppData,
            Folder::ProgramData => FOLDERID_ProgramData,
            Folder::StartMenu => FOLDERID_StartMenu,
            Folder::CommonStartMenu => FOLDERID_CommonStartMenu,
        }
    }

    pub fn path(folder: Folder) -> Result<PathBuf> {
        // SAFETY: the id lives for the whole call. The returned string is owned by us.
        let raw = unsafe { SHGetKnownFolderPath(&folder_id(folder), KF_FLAG_DONT_VERIFY, None) }
            .map_err(WinError::api("SHGetKnownFolderPath"))?;
        // SAFETY: SHGetKnownFolderPath returns a string from the COM allocator.
        Ok(unsafe { take_task_string(raw) }.into())
    }

    /// Copies a string that was allocated by COM and frees the original.
    ///
    /// # Safety
    /// `raw` must be null or a NUL terminated string from `CoTaskMemAlloc` that nobody else frees.
    pub(crate) unsafe fn take_task_string(raw: PWSTR) -> OsString {
        if raw.is_null() {
            return OsString::new();
        }
        // SAFETY: guaranteed by the caller.
        unsafe {
            let text = OsString::from_wide(raw.as_wide());
            CoTaskMemFree(Some(raw.as_ptr().cast()));
            text
        }
    }

    pub fn windows_dir() -> Result<PathBuf> {
        // SAFETY: the buffer is passed as a slice, so the function knows its length.
        read_path("GetSystemWindowsDirectoryW", |buffer| unsafe {
            GetSystemWindowsDirectoryW(Some(buffer))
        })
    }

    pub fn system_dir() -> Result<PathBuf> {
        // SAFETY: as above.
        read_path("GetSystemDirectoryW", |buffer| unsafe { GetSystemDirectoryW(Some(buffer)) })
    }

    /// Expands short names like `C:\Users\NOBLES~1`. Safety checks compare paths and
    /// would not notice that both mean the same folder.
    pub fn long_path(path: PathBuf) -> PathBuf {
        let source = HSTRING::from(path.as_os_str());
        // SAFETY: as above, and `source` outlives the call.
        read_path("GetLongPathNameW", |buffer| unsafe { GetLongPathNameW(&source, Some(buffer)) }).unwrap_or(path)
    }

    /// Runs a function that writes a path into a buffer and returns its length, 0 on failure.
    fn read_path(what: &'static str, read: impl Fn(&mut [u16]) -> u32) -> Result<PathBuf> {
        let mut buffer = vec![0; MAX_LONG_PATH];
        let length = read(&mut buffer) as usize;
        // A length beyond the buffer means that the path did not fit.
        if length == 0 || length >= MAX_LONG_PATH {
            return Err(WinError::api(what)(windows::core::Error::from_thread()));
        }
        Ok(OsString::from_wide(&buffer[..length]).into())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Folder;
    use crate::{Result, WinError};
    use std::path::PathBuf;

    pub fn path(_folder: Folder) -> Result<PathBuf> {
        Err(WinError::Unsupported)
    }

    pub fn windows_dir() -> Result<PathBuf> {
        Err(WinError::Unsupported)
    }

    pub fn system_dir() -> Result<PathBuf> {
        Err(WinError::Unsupported)
    }

    pub fn long_path(path: PathBuf) -> PathBuf {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_folders_called_temp_are_cleaned() {
        let local = Path::new("local");
        let base = Path::new("base");
        assert_eq!(safe_temp(base.join("Temp"), Some(local)), Some(base.join("Temp")));
        assert_eq!(safe_temp(base.join("TMP"), Some(local)), Some(base.join("TMP")));
        assert_eq!(
            safe_temp(base.join("Temp").join("2"), Some(local)),
            Some(base.join("Temp").join("2"))
        );
        assert_eq!(safe_temp(base.join("Documents"), Some(local)), Some(local.join("Temp")));
        assert_eq!(
            safe_temp(base.join("Temp").join("a").join("b"), Some(local)),
            Some(local.join("Temp"))
        );
        assert_eq!(safe_temp(base.join("Documents"), None), None);
    }

    #[cfg(windows)]
    #[test]
    fn known_folders_are_absolute() {
        use Folder::*;
        for folder in [
            Home,
            Desktop,
            PublicDesktop,
            Documents,
            Downloads,
            Pictures,
            Music,
            Videos,
            LocalAppData,
            RoamingAppData,
            ProgramData,
            StartMenu,
            CommonStartMenu,
        ] {
            let path = path(folder).unwrap();
            assert!(path.is_absolute(), "{folder:?}: {}", path.display());
        }
        assert!(system_dir().unwrap().starts_with(windows_dir().unwrap()));
        assert!(personal().contains(&path(Music).unwrap()));
    }

    #[cfg(windows)]
    #[test]
    fn short_names_are_expanded() {
        let dir = temp().join(format!("noble long folder name {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let short = short_path(&dir);
        let long = imp::long_path(short.clone());
        std::fs::remove_dir(&dir).unwrap();
        // Volumes can have short names switched off, then both paths are equal anyway.
        assert_eq!(long, dir, "from {}", short.display());
    }

    #[cfg(windows)]
    fn short_path(path: &Path) -> PathBuf {
        use std::os::windows::ffi::OsStringExt;
        use windows::{core::HSTRING, Win32::Storage::FileSystem::GetShortPathNameW};
        let mut buffer = [0; 1024];
        // SAFETY: the buffer is passed as a slice and the source outlives the call.
        let length = unsafe { GetShortPathNameW(&HSTRING::from(path.as_os_str()), Some(&mut buffer)) };
        std::ffi::OsString::from_wide(&buffer[..length as usize]).into()
    }

    #[cfg(windows)]
    #[test]
    fn cleanup_roots_are_complete() {
        let roots = cleanup_roots();
        assert!(roots.user_temp.is_some());
        assert!(roots.windows_temp.unwrap().starts_with(roots.windows_dir.unwrap()));
        assert!(roots.local_app_data.unwrap().starts_with(roots.home.unwrap()));
        assert!(roots.roaming_app_data.is_some());
    }

    #[cfg(not(windows))]
    #[test]
    fn other_systems_report_unsupported() {
        assert!(matches!(path(Folder::Home), Err(crate::WinError::Unsupported)));
        assert!(cleanup_roots().local_app_data.is_none());
    }
}
