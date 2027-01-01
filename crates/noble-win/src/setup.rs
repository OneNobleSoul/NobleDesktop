//! Starts a setup so that it is exactly the file that was checked before.

use crate::Result;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Child;

/// A file that nobody can write to, rename or delete as long as this exists, and neither can anybody
/// rename a folder above it. Read it to check it.
pub struct LockedSetup {
    file: File,
    path: PathBuf,
}

impl LockedSetup {
    /// Fails when somebody has the file open for writing.
    pub fn open(path: &Path) -> Result<Self> {
        let (file, path) = imp::lock(path)?;
        Ok(Self { file, path })
    }

    pub fn size(&self) -> Result<u64> {
        Ok(self.file.metadata()?.len())
    }

    /// Starts the file, with the rights of the user and without a shell in between. Keep `self` until the
    /// setup has ended.
    pub fn start(&self, args: &[&str]) -> Result<Child> {
        imp::start(&self.path, args)
    }
}

impl Read for LockedSetup {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.file.read(out)
    }
}

#[cfg(windows)]
mod imp {
    use crate::{Result, WinError};
    use std::ffi::OsString;
    use std::fs::{File, OpenOptions};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{GetFinalPathNameByHandleW, FILE_SHARE_READ, VOLUME_NAME_DOS};

    /// Longest path Windows supports, in UTF-16 units.
    const MAX_LONG_PATH: usize = 32_768;

    pub fn lock(path: &Path) -> Result<(File, PathBuf)> {
        // A virus scanner often looks at a program right after it was written.
        let file = noble_core::store::retry(|| OpenOptions::new().read(true).share_mode(FILE_SHARE_READ.0).open(path))?;
        let path = final_path(&file)?;
        Ok((file, path))
    }

    /// Where the file really is. The given path could lead through a link that points elsewhere by the
    /// time the file is started.
    fn final_path(file: &File) -> Result<PathBuf> {
        let mut buffer = vec![0u16; MAX_LONG_PATH];
        // SAFETY: the handle is open and the buffer is valid for the call.
        let length = unsafe { GetFinalPathNameByHandleW(HANDLE(file.as_raw_handle()), &mut buffer, VOLUME_NAME_DOS) } as usize;
        if length == 0 {
            return Err(WinError::api("GetFinalPathNameByHandle")(windows::core::Error::from_thread()));
        }
        let path = buffer
            .get(..length)
            .ok_or_else(|| WinError::Invalid("the path is too long".into()))?;
        Ok(without_prefix(OsString::from_wide(path)))
    }

    /// Setups cannot be started from `\\?\C:\...`, they look for themselves under this name.
    fn without_prefix(path: OsString) -> PathBuf {
        let wide: Vec<u16> = path.encode_wide().collect();
        let after = |prefix: &str| {
            let prefix: Vec<u16> = prefix.encode_utf16().collect();
            wide.strip_prefix(prefix.as_slice())
        };
        if let Some(rest) = after(r"\\?\UNC\") {
            let mut share = OsString::from(r"\\");
            share.push(OsString::from_wide(rest));
            return share.into();
        }
        after(r"\\?\").map(OsString::from_wide).unwrap_or(path).into()
    }

    pub fn start(path: &Path, args: &[&str]) -> Result<Child> {
        // Not the folder of the setup: that one would be searched for libraries.
        let folder = crate::folders::system_dir()?;
        Ok(Command::new(path).args(args).current_dir(folder).spawn()?)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_prefix_goes() {
            for (path, plain) in [
                (r"\\?\C:\a\b.exe", r"C:\a\b.exe"),
                (r"\\?\UNC\nas\share\b.exe", r"\\nas\share\b.exe"),
                (r"C:\a\b.exe", r"C:\a\b.exe"),
            ] {
                assert_eq!(without_prefix(path.into()), PathBuf::from(plain));
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};
    use std::fs::File;
    use std::path::{Path, PathBuf};
    use std::process::Child;

    pub fn lock(path: &Path) -> Result<(File, PathBuf)> {
        Ok((File::open(path)?, path.to_owned()))
    }

    pub fn start(_path: &Path, _args: &[&str]) -> Result<Child> {
        Err(WinError::Unsupported)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::fs;

    /// A folder below the temporary one, with a copy of a program inside. Gone at the end of the test.
    struct Scene(PathBuf);

    impl Scene {
        fn new(name: &str) -> Self {
            let root = crate::folders::temp().join(format!("noble-setup-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("update")).unwrap();
            let program = crate::folders::system_dir().unwrap().join("whoami.exe");
            fs::copy(program, root.join(r"update\setup.exe")).unwrap();
            Self(root)
        }
        fn at(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Scene {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_locked_setup_stays_what_it_is() {
        let scene = Scene::new("lock");
        let path = scene.at(r"update\setup.exe");
        let before = fs::read(&path).unwrap();
        let mut setup = LockedSetup::open(&path).unwrap();

        assert!(fs::OpenOptions::new().write(true).open(&path).is_err(), "written to");
        assert!(fs::write(&path, "other").is_err(), "replaced");
        assert!(fs::remove_file(&path).is_err(), "deleted");
        assert!(fs::rename(&path, scene.at(r"update\old.exe")).is_err(), "renamed");
        fs::write(scene.at("other.exe"), "other").unwrap();
        assert!(fs::rename(scene.at("other.exe"), &path).is_err(), "covered by another file");
        assert!(fs::rename(scene.at("update"), scene.at("old")).is_err(), "folder renamed");

        let mut read = Vec::new();
        setup.read_to_end(&mut read).unwrap();
        assert_eq!(read, before);
        let mut child = setup.start(&[]).unwrap();
        assert!(child.wait().unwrap().success());

        drop(setup);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_setup_somebody_writes_to_is_refused() {
        let scene = Scene::new("writer");
        let path = scene.at(r"update\setup.exe");
        let writer = fs::OpenOptions::new().append(true).open(&path).unwrap();
        assert!(LockedSetup::open(&path).is_err());
        drop(writer);
        assert!(LockedSetup::open(&path).is_ok());
        assert!(LockedSetup::open(&scene.at("nothing.exe")).is_err());
    }

    /// The folder could be a link that leads somewhere else after the check.
    #[test]
    fn a_link_in_the_path_is_resolved() {
        let scene = Scene::new("link");
        let link = scene.at("link");
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&link, &scene.at("update")])
            .output()
            .unwrap();
        assert!(made.status.success());
        let setup = LockedSetup::open(&link.join("setup.exe")).unwrap();
        let wanted = fs::canonicalize(scene.at(r"update\setup.exe")).unwrap();
        assert_eq!(wanted.to_string_lossy().trim_start_matches(r"\\?\"), setup.path.to_string_lossy());
        fs::remove_dir(&link).unwrap();
        assert!(setup.start(&[]).unwrap().wait().unwrap().success());
    }
}
