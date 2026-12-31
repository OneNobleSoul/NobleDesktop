//! Mouse pointers of the current user.

use crate::{Result, WinError};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// Pointers Windows knows, by their registry name.
const POINTERS: [&str; 17] = [
    "Arrow",
    "Help",
    "AppStarting",
    "Wait",
    "Crosshair",
    "IBeam",
    "NWPen",
    "No",
    "SizeNS",
    "SizeWE",
    "SizeNWSE",
    "SizeNESW",
    "SizeAll",
    "UpArrow",
    "Hand",
    "Pin",
    "Person",
];
/// The unnamed value holds the name of the pointer scheme.
const SCHEME: &str = "";
/// 0 no scheme, 1 scheme of the user, 2 scheme of Windows.
const SCHEME_SOURCE: &str = "Scheme Source";
/// Pointer size in pixels at 100 % display scale.
const BASE_SIZE: &str = "CursorBaseSize";
const MIN_BASE_SIZE: u32 = 32;
const MAX_BASE_SIZE: u32 = 256;

/// Everything [`apply`] and [`set_base_size`] change, for [`restore`]. A pointer without
/// a value is recorded as `null`, because restoring it means to remove the value again.
pub fn current() -> Result<Value> {
    imp::current()
}

/// Uses the given `.cur` and `.ani` files, as pairs of registry name and full path. Other
/// pointers stay as they are. When it fails, the old pointers are back.
pub fn apply(files: &[(&str, PathBuf)]) -> Result<()> {
    let files = files
        .iter()
        .map(|(name, path)| Ok((*name, checked_file(name, path)?)))
        .collect::<Result<Vec<_>>>()?;
    imp::apply(&files)
}

/// Sets the pointer size, limited to 32..=256 pixels. Windows picks the closest image
/// of each pointer file and scales it.
pub fn set_base_size(pixels: u32) -> Result<()> {
    imp::set_base_size(pixels.clamp(MIN_BASE_SIZE, MAX_BASE_SIZE))
}

/// Puts a snapshot from [`current`] back. A snapshot with unexpected content is refused as a whole.
pub fn restore(snapshot: &Value) -> Result<()> {
    imp::restore(checked_snapshot(snapshot)?)
}

fn invalid(message: impl Into<String>) -> WinError {
    WinError::Invalid(message.into())
}

/// Windows falls back to its default pointer without any message when a file is wrong.
fn checked_file<'a>(name: &str, path: &'a Path) -> Result<&'a str> {
    if !POINTERS.contains(&name) {
        return Err(invalid(format!("unknown pointer: {name}")));
    }
    let extension = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cur") || ext.eq_ignore_ascii_case("ani"));
    if !path.is_absolute() || !extension || !path.is_file() {
        return Err(invalid(format!("not a pointer file: {}", path.display())));
    }
    // A percent sign would be read as an environment variable.
    path.to_str()
        .filter(|text| !text.contains('%'))
        .ok_or_else(|| invalid(format!("unsupported file name: {}", path.display())))
}

/// The snapshot comes from a file, so nothing but the known values may reach the registry.
fn checked_snapshot(snapshot: &Value) -> Result<&Map<String, Value>> {
    const MAX_TEXT: usize = 1024;
    let values = snapshot.as_object().ok_or_else(|| invalid("the saved pointers are damaged"))?;
    for (name, value) in values {
        let text = || value.as_str().is_some_and(|text| text.len() <= MAX_TEXT && !text.contains('\0'));
        let number_in = |range: std::ops::RangeInclusive<u64>| value.as_u64().is_some_and(|number| range.contains(&number));
        let valid = match name.as_str() {
            _ if value.is_null() => is_known(name),
            SCHEME_SOURCE => number_in(0..=2),
            BASE_SIZE => number_in(MIN_BASE_SIZE.into()..=MAX_BASE_SIZE.into()),
            _ => is_known(name) && text(),
        };
        if !valid {
            return Err(invalid(format!("the saved pointers are damaged: {name}")));
        }
    }
    Ok(values)
}

fn is_known(name: &str) -> bool {
    [SCHEME, SCHEME_SOURCE, BASE_SIZE].contains(&name) || POINTERS.contains(&name)
}

#[cfg(windows)]
mod imp {
    use super::{BASE_SIZE, MIN_BASE_SIZE, POINTERS, SCHEME, SCHEME_SOURCE};
    use crate::{Result, WinError};
    use serde_json::{Map, Value};
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETCURSORS, SYSTEM_PARAMETERS_INFO_ACTION,
    };
    use windows_registry::{Key, CURRENT_USER};

    const CURSORS: &str = r"Control Panel\Cursors";
    /// Sets the pointer size at once. Undocumented, but the only way without signing out.
    /// Versions that do not know it pick the size up from the registry at the next sign-in.
    const SPI_SETCURSORBASESIZE: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0x2029);

    pub fn current() -> Result<Value> {
        Ok(Value::Object(snapshot(&open()?)))
    }

    pub fn apply(files: &[(&str, &str)]) -> Result<()> {
        replace(&open()?, files, reload)
    }

    fn replace(key: &Key, files: &[(&str, &str)], reload: impl Fn() -> Result<()>) -> Result<()> {
        let before = snapshot(key);
        write_files(key, files).and_then(|()| reload()).inspect_err(|_| {
            let _ = write_snapshot(key, &before).and_then(|()| reload());
        })
    }

    pub fn set_base_size(pixels: u32) -> Result<()> {
        let key = open()?;
        use_base_size(pixels);
        key.set_u32(BASE_SIZE, pixels).map_err(write_error)?;
        reload()
    }

    pub fn restore(values: &Map<String, Value>) -> Result<()> {
        let key = open()?;
        let size = |value: Option<u64>| value.unwrap_or(MIN_BASE_SIZE.into()) as u32;
        let (old, now) = (
            size(values.get(BASE_SIZE).and_then(Value::as_u64)),
            size(key.get_u64(BASE_SIZE).ok()),
        );
        // Also writes the registry, so it has to come before the snapshot.
        if old != now {
            use_base_size(old);
        }
        write_snapshot(&key, values)?;
        reload()
    }

    fn open() -> Result<Key> {
        CURRENT_USER.create(CURSORS).map_err(WinError::api("opening the pointer settings"))
    }

    fn write_error(error: windows::core::Error) -> WinError {
        WinError::api("writing the pointer settings")(error)
    }

    fn snapshot(key: &Key) -> Map<String, Value> {
        let text = |name: &str| (name.to_owned(), key.get_string(name).map_or(Value::Null, Value::from));
        let number = |name: &str| (name.to_owned(), key.get_u32(name).map_or(Value::Null, Value::from));
        POINTERS
            .into_iter()
            .chain([SCHEME])
            .map(text)
            .chain([SCHEME_SOURCE, BASE_SIZE].map(number))
            .collect()
    }

    /// The pointers no longer belong to a scheme, so its name is cleared.
    fn write_files(key: &Key, files: &[(&str, &str)]) -> Result<()> {
        for (name, path) in files {
            key.set_expand_string(name, path).map_err(write_error)?;
        }
        key.set_string(SCHEME, "").map_err(write_error)?;
        key.set_u32(SCHEME_SOURCE, 0).map_err(write_error)
    }

    /// Writes checked values. What the snapshot does not contain did not exist back then.
    fn write_snapshot(key: &Key, values: &Map<String, Value>) -> Result<()> {
        for name in POINTERS.into_iter().chain([SCHEME, SCHEME_SOURCE, BASE_SIZE]) {
            let result = match values.get(name) {
                Some(Value::String(text)) if name == SCHEME => key.set_string(name, text),
                Some(Value::String(text)) => key.set_expand_string(name, text),
                Some(Value::Number(number)) => key.set_u32(name, number.as_u64().unwrap_or_default() as u32),
                _ => remove_value(key, name),
            };
            result.map_err(write_error)?;
        }
        Ok(())
    }

    fn remove_value(key: &Key, name: &str) -> windows::core::Result<()> {
        match key.remove_value(name) {
            Err(e) if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() => Ok(()),
            result => result,
        }
    }

    /// Resizes the pointers of all running programs. A failure only means that the size
    /// from the registry counts from the next sign-in on.
    fn use_base_size(pixels: u32) {
        // SAFETY: the size is passed by value in place of the pointer.
        let _ = unsafe { SystemParametersInfoW(SPI_SETCURSORBASESIZE, 0, Some(pixels as usize as *mut _), SPIF_UPDATEINIFILE) };
    }

    /// Makes all programs use the files from the registry.
    fn reload() -> Result<()> {
        // SAFETY: takes no data.
        unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE) }.map_err(WinError::api("reloading the pointers"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use serde_json::json;
        use std::path::PathBuf;

        /// Registry key of its own, so tests never touch the real pointers. Removed afterwards.
        struct Scratch {
            path: String,
            key: Key,
        }

        impl Scratch {
            fn new(name: &str) -> Self {
                let path = format!(r"Software\NobleDesktop-Test-cursors-{name}-{}", std::process::id());
                let key = CURRENT_USER.create(&path).unwrap();
                Self { path, key }
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = CURRENT_USER.remove_tree(&self.path);
            }
        }

        #[test]
        fn snapshot_and_restore() {
            let scratch = Scratch::new("restore");
            let key = &scratch.key;
            key.set_string(SCHEME, "Windows Default").unwrap();
            key.set_u32(SCHEME_SOURCE, 2).unwrap();
            key.set_expand_string("Arrow", r"%SystemRoot%\cursors\aero_arrow.cur").unwrap();
            key.set_expand_string("IBeam", "").unwrap();

            let before = Value::Object(snapshot(key));
            assert_eq!(before["Arrow"], r"%SystemRoot%\cursors\aero_arrow.cur");
            assert_eq!(before[SCHEME], "Windows Default");
            assert_eq!(before["IBeam"], "");
            assert_eq!(before["Hand"], Value::Null);
            assert_eq!(before[BASE_SIZE], Value::Null);

            write_files(key, &[("Arrow", r"C:\noble\arrow.cur"), ("Hand", r"C:\noble\hand.cur")]).unwrap();
            key.set_u32(BASE_SIZE, 64).unwrap();
            assert_eq!(key.get_string("Hand").unwrap(), r"C:\noble\hand.cur");
            assert_eq!(key.get_string(SCHEME).unwrap(), "");
            assert_eq!(key.get_u32(SCHEME_SOURCE).unwrap(), 0);

            // The journal stores the snapshot as text.
            let stored: Value = serde_json::from_str(&before.to_string()).unwrap();
            write_snapshot(key, super::super::checked_snapshot(&stored).unwrap()).unwrap();
            assert_eq!(Value::Object(snapshot(key)), before);
            assert!(key.get_value("Hand").is_err());
            assert!(key.get_value(BASE_SIZE).is_err());
        }

        #[test]
        fn restoring_twice_is_fine() {
            let scratch = Scratch::new("twice");
            let empty = snapshot(&scratch.key);
            write_snapshot(&scratch.key, &empty).unwrap();
            write_snapshot(&scratch.key, &empty).unwrap();
            assert_eq!(snapshot(&scratch.key), empty);
        }

        #[test]
        fn a_failure_brings_the_old_pointers_back() {
            let scratch = Scratch::new("rollback");
            scratch.key.set_expand_string("Arrow", "old.cur").unwrap();
            let before = snapshot(&scratch.key);
            let files = [("Arrow", "new.cur"), ("Hand", "new.cur")];
            assert!(replace(&scratch.key, &files, || Err(WinError::Unsupported)).is_err());
            assert_eq!(snapshot(&scratch.key), before);
            replace(&scratch.key, &files, || Ok(())).unwrap();
            assert_ne!(snapshot(&scratch.key), before);
        }

        #[test]
        #[ignore = "changes the real pointers for a moment, which Wine does not support"]
        fn apply_and_restore_the_real_pointers() {
            let file = crate::folders::temp().join(format!("noble-pointer-{}.cur", std::process::id()));
            std::fs::write(&file, one_pixel_pointer()).unwrap();
            let before = super::super::current().unwrap();
            super::super::apply(&[("Arrow", PathBuf::from(&file))]).unwrap();
            assert_eq!(super::super::current().unwrap()["Arrow"], file.to_str().unwrap());
            super::super::set_base_size(1000).unwrap();
            assert_eq!(super::super::current().unwrap()[BASE_SIZE], json!(256));
            super::super::restore(&before).unwrap();
            assert_eq!(super::super::current().unwrap(), before);
            std::fs::remove_file(&file).unwrap();
        }

        /// Smallest valid `.cur`: one opaque white pixel.
        fn one_pixel_pointer() -> Vec<u8> {
            let mut file = vec![0, 0, 2, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 22, 0, 0, 0];
            for number in [40, 1, 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0, 0xFFFF_FFFF, 0_u32] {
                file.extend(number.to_le_bytes());
            }
            file
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};
    use serde_json::{Map, Value};

    pub fn current() -> Result<Value> {
        Err(WinError::Unsupported)
    }

    pub fn apply(_files: &[(&str, &str)]) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn set_base_size(_pixels: u32) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn restore(_values: &Map<String, Value>) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_known_values_are_restored() {
        assert!(checked_snapshot(&json!({ "": "Name", "Arrow": "a.cur", "Hand": null, "Scheme Source": 1, "CursorBaseSize": 48 })).is_ok());
        for bad in [
            json!(null),
            json!([]),
            json!("Arrow"),
            json!({ "Other": "a.cur" }),
            json!({ "Other": null }),
            json!({ "Arrow": 1 }),
            json!({ "Arrow": "a\0b" }),
            json!({ "Arrow": "a".repeat(1025) }),
            json!({ "Scheme Source": 3 }),
            json!({ "Scheme Source": "2" }),
            json!({ "CursorBaseSize": 0 }),
            json!({ "CursorBaseSize": 100_000 }),
            json!({ "CursorBaseSize": -32 }),
        ] {
            assert!(checked_snapshot(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_pointer_files_are_applied() {
        let dir = std::env::temp_dir().join(format!("noble-cursors-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str| {
            let path = dir.join(name);
            std::fs::write(&path, b"x").unwrap();
            path
        };
        let good = file("arrow.CUR");
        assert!(checked_file("Arrow", &good).is_ok());
        assert!(checked_file("Arrow", &file("wait.ani")).is_ok());
        assert!(checked_file("arrow2", &good).is_err());
        assert!(checked_file("Arrow", &file("arrow.exe")).is_err());
        assert!(checked_file("Arrow", &file("%TEMP%.cur")).is_err());
        assert!(checked_file("Arrow", &dir.join("missing.cur")).is_err());
        assert!(checked_file("Arrow", Path::new("arrow.cur")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
