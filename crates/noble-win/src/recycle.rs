//! Recycle Bin of all drives.

use crate::Result;

/// Size in bytes and number of items.
pub fn info() -> Result<(u64, u64)> {
    imp::info()
}

/// Empties the Recycle Bin without asking. The caller has to ask the user first.
pub fn empty() -> Result<()> {
    imp::empty()
}

#[cfg(windows)]
mod imp {
    use crate::{Result, WinError};
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHQueryRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHQUERYRBINFO,
    };

    pub fn info() -> Result<(u64, u64)> {
        let mut info = SHQUERYRBINFO {
            cbSize: size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: cbSize is set. A null path means all drives.
        unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }.map_err(WinError::api("SHQueryRecycleBinW"))?;
        Ok((info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64))
    }

    pub fn empty() -> Result<()> {
        // Windows reports an error when there is nothing to delete.
        if info()?.1 == 0 {
            return Ok(());
        }
        // SAFETY: no window and no path are needed.
        unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) }
            .map_err(WinError::api("SHEmptyRecycleBinW"))
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};

    pub fn info() -> Result<(u64, u64)> {
        Err(WinError::Unsupported)
    }

    pub fn empty() -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn info_is_available() {
        info().unwrap();
    }

    #[test]
    #[ignore = "deletes the real Recycle Bin of the machine, run it in Wine"]
    fn emptying_twice_works() {
        empty().unwrap();
        assert_eq!(info().unwrap(), (0, 0));
        empty().unwrap();
    }
}
