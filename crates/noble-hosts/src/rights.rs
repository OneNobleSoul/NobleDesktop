//! Who may write to a file or folder, and whether it really lies where its path says.

/// Administrators, the system and the installer of Windows, which owns Program Files.
const TRUSTED: [&str; 3] = ["BA", "SY", "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464"];
/// Every right that changes nothing: read, run, look at attributes and rights, wait.
const HARMLESS: u32 = 0xA012_00A9;
/// The same as Windows abbreviates it. Other abbreviations count as a right to write.
const HARMLESS_CODES: [&[u8]; 4] = [b"FR", b"FX", b"GR", b"GX"];

/// True when a security descriptor in text form gives write access to administrators, the system
/// and the installer of Windows only. Unknown entries, a missing list and another owner say no.
pub fn only_admins_can_write(sddl: &str) -> bool {
    entries(sddl).is_some_and(|mut entries| entries.all(is_harmless))
}

/// The entries of the access list when the owner is trusted. An owner can always change the list.
fn entries(sddl: &str) -> Option<std::str::Split<'_, &'static str>> {
    let (owner, rest) = sddl.strip_prefix("O:")?.split_once(':')?;
    let (owner, list) = match owner.strip_suffix('D') {
        Some(owner) => (owner, rest),
        None => (owner.strip_suffix('G')?, rest.split_once("D:")?.1),
    };
    let (flags, entries) = list.split_at(list.find('(')?);
    // Without a list anybody may do anything, which Windows writes as NO_ACCESS_CONTROL.
    let is_list = flags.bytes().all(|flag| b"PARI".contains(&flag));
    let entries = entries.strip_prefix('(')?.strip_suffix(')')?;
    (is_list && TRUSTED.contains(&owner)).then(|| entries.split(")("))
}

fn is_harmless(entry: &str) -> bool {
    let fields: Vec<&str> = entry.split(';').collect();
    let [kind, flags, rights, "", "", who] = fields[..] else {
        return false;
    };
    match kind {
        "D" => true,
        "A" => TRUSTED.contains(&who) || is_for_children_only(flags) || is_harmless_right(rights),
        _ => false,
    }
}

/// Such an entry counts for new files in a folder, and only administrators can make one there.
fn is_for_children_only(flags: &str) -> bool {
    flags.as_bytes().chunks(2).any(|flag| flag == b"IO")
}

fn is_harmless_right(rights: &str) -> bool {
    match rights.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).is_ok_and(|mask| mask & !HARMLESS == 0),
        None => rights.as_bytes().chunks(2).all(|code| HARMLESS_CODES.contains(&code)),
    }
}

/// Takes the prefix off that Windows puts in front of a resolved path. Not every program can read it.
#[cfg(any(windows, test))]
fn plain_path(path: &str) -> String {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_owned(),
    }
}

#[cfg(windows)]
pub use imp::final_path;
#[cfg(windows)]
pub(crate) use imp::{create_with, is_protected, open, windows_error};

#[cfg(windows)]
mod imp {
    use super::{only_admins_can_write, plain_path};
    use std::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};
    use windows::core::{Error, Owned, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{HANDLE, HLOCAL, WIN32_ERROR};
    use windows::Win32::Security::Authorization::{
        ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo,
        SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows::Win32::Security::{DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows::Win32::Storage::FileSystem::{GetFinalPathNameByHandleW, FILE_FLAG_BACKUP_SEMANTICS, FILE_NAME_NORMALIZED, READ_CONTROL};

    /// Longest path Windows supports, in UTF-16 units.
    const MAX_LONG_PATH: usize = 32_768;

    /// Keeps the code that Windows itself uses, because it becomes the exit code.
    pub(crate) fn windows_error(error: Error) -> io::Error {
        io::Error::from_raw_os_error(WIN32_ERROR::from_error(&error).map_or(error.code().0, |code| code.0 as i32))
    }

    /// Opens a file or folder only to look at it.
    pub(crate) fn open(path: &Path) -> io::Result<File> {
        let mut options = OpenOptions::new();
        // Folders can only be opened with this flag.
        options.access_mode(READ_CONTROL.0).custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0);
        options.open(path)
    }

    /// True when only administrators can change the file or folder and no link leads to another place.
    pub(crate) fn is_protected(path: &Path) -> io::Result<bool> {
        let file = match open(path) {
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return Ok(false),
            file => file?,
        };
        let is_here = final_path(&file)?.as_os_str().eq_ignore_ascii_case(path);
        Ok(is_here && only_admins_can_write(&descriptor(&file)?))
    }

    /// Where an open file really lies, without links on the way.
    pub fn final_path(file: &File) -> io::Result<PathBuf> {
        let mut buffer = vec![0; MAX_LONG_PATH];
        // SAFETY: the handle is open, and the buffer is passed as a slice.
        let length = unsafe { GetFinalPathNameByHandleW(HANDLE(file.as_raw_handle()), &mut buffer, FILE_NAME_NORMALIZED) } as usize;
        // A length beyond the buffer means that the path did not fit.
        if length == 0 || length >= MAX_LONG_PATH {
            return Err(io::Error::last_os_error());
        }
        let path = String::from_utf16(&buffer[..length]).map_err(|_| io::ErrorKind::InvalidFilename)?;
        Ok(plain_path(&path).into())
    }

    /// Owner and access list in text form.
    fn descriptor(file: &File) -> io::Result<String> {
        let what = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        let mut text = PWSTR::null();
        // SAFETY: the handle is open. Windows hands both buffers over to us, and the guards free them.
        unsafe {
            GetSecurityInfo(
                HANDLE(file.as_raw_handle()),
                SE_FILE_OBJECT,
                what,
                None,
                None,
                None,
                None,
                Some(&mut descriptor),
            )
            .ok()
            .map_err(windows_error)?;
            let _descriptor = Owned::new(HLOCAL(descriptor.0));
            ConvertSecurityDescriptorToStringSecurityDescriptorW(descriptor, SDDL_REVISION_1, what, &mut text, None)
                .map_err(windows_error)?;
            let _text = Owned::new(HLOCAL(text.0.cast::<c_void>()));
            text.to_string().map_err(|_| io::ErrorKind::InvalidData.into())
        }
    }

    /// Runs `create` with the access rights for something new.
    pub(crate) fn create_with<T>(rights: PCWSTR, create: impl FnOnce(&SECURITY_ATTRIBUTES) -> windows::core::Result<T>) -> io::Result<T> {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: the text is a constant. Windows hands the buffer over to us, and the guard frees it.
        let _descriptor = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(rights, SDDL_REVISION_1, &mut descriptor, None).map_err(windows_error)?;
            Owned::new(HLOCAL(descriptor.0))
        };
        create(&SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: false.into(),
        })
        .map_err(windows_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSTALLER: &str = TRUSTED[2];

    #[test]
    fn program_files_of_windows_is_fine() {
        let sddl = format!(
            "O:{INSTALLER}G:{INSTALLER}D:PAI(A;;FA;;;{INSTALLER})(A;CIIO;GA;;;{INSTALLER})(A;;0x1301bf;;;SY)(A;OICIIO;GA;;;SY)\
             (A;;0x1301bf;;;BA)(A;OICIIO;GA;;;BA)(A;;0x1200a9;;;BU)(A;OICIIO;GXGR;;;BU)(A;OICIIO;GA;;;CO)(A;;0x1200a9;;;AC)\
             (A;OICIIO;GXGR;;;AC)(A;;0x1200a9;;;S-1-15-2-2)(A;OICIIO;GXGR;;;S-1-15-2-2)"
        );
        assert!(only_admins_can_write(&sddl));
    }

    #[test]
    fn readers_and_denials_are_fine() {
        for list in [
            "(A;;FA;;;BA)",
            "(A;;FA;;;SY)(A;;0x1200a9;;;BU)",
            "(A;;FR;;;WD)(A;;FRFX;;;AU)",
            "(D;;FA;;;WD)(A;;GXGR;;;BU)",
            "(A;CIIO;FA;;;S-1-5-21-1-2-3-1001)",
        ] {
            for head in [
                "O:BAD:",
                "O:SYD:P",
                "O:BAG:BAD:PAI",
                "O:BAG:S-1-5-21-1-2-3-513D:AI",
                "O:BAG:RDD:PARAI",
            ] {
                assert!(only_admins_can_write(&format!("{head}{list}")), "{head}{list}");
            }
        }
    }

    #[test]
    fn everything_else_is_refused() {
        for bad in [
            "",
            "O:",
            "O:BA",
            "O:BAD:",
            "O:BAD:P",
            "O:BAD:NO_ACCESS_CONTROL",
            "O:BAG:BAD:NO_ACCESS_CONTROL",
            "D:(A;;FA;;;BA)",
            // Another owner.
            "O:S-1-5-21-1-2-3-1001D:PAI(A;;FA;;;BA)",
            "O:BUG:BAD:PAI(A;;FA;;;BA)",
            "O:G:BAD:(A;;FA;;;BA)",
            // Others may write, delete, or change the rights.
            "O:BAD:(A;;FA;;;BU)",
            "O:BAD:(A;;0x1301bf;;;AU)",
            "O:BAD:(A;;0x1200ab;;;BU)",
            "O:BAD:(A;;LC;;;AU)",
            "O:BAD:(A;;FW;;;BU)",
            "O:BAD:(A;;FRWD;;;BU)",
            "O:BAD:(A;;GA;;;WD)",
            "O:BAD:(A;;SDGXGWGR;;;AU)",
            "O:BAD:(A;;FA;;;BA)(A;ID;FA;;;S-1-5-21-1-2-3-1001)",
            // The letters IO, but not as one flag.
            "O:BAD:(A;CIOI;FA;;;BU)",
            // Entries nobody here knows.
            "O:BAD:(OA;;FA;;;BU)",
            "O:BAD:(XA;;FR;;;BU;(a==1))",
            "O:BAD:(A;;FR;1;;BU)",
            "O:BAD:(A;;FR;;BU)",
            "O:BAD:(A;;0x;;;BU)",
            "O:BAD:(A;;0x1ffffffff;;;BU)",
            "O:BAD:(A;;FR;;;BU",
            "O:BAD:(A;;FR;;;BU) ",
            "O:BAD:(A;;FA;;;BA)S:(ML;;NW;;;LW)",
            "o:bad:(a;;fa;;;ba)",
        ] {
            assert!(!only_admins_can_write(bad), "{bad}");
        }
    }

    #[test]
    fn resolved_paths_lose_their_prefix() {
        assert_eq!(plain_path(r"\\?\C:\Program Files\a.exe"), r"C:\Program Files\a.exe");
        assert_eq!(plain_path(r"\\?\UNC\server\share\a.exe"), r"\\server\share\a.exe");
        assert_eq!(plain_path(r"C:\a.exe"), r"C:\a.exe");
    }

    #[cfg(windows)]
    #[test]
    fn a_link_leads_to_another_path() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        std::fs::write(&file, "x").unwrap();
        let real = final_path(&std::fs::File::open(&file).unwrap()).unwrap();
        assert!(real.is_absolute() && real.ends_with("a.txt"), "{real:?}");
        // Files of a user are never protected, and a missing one is an error.
        assert!(!is_protected(&real).unwrap());
        assert_eq!(
            is_protected(&dir.path().join("missing")).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
    }
}
