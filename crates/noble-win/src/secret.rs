//! Encryption for local files that hold private data, for example the clipboard history.
//! DPAPI derives the key from the Windows account, so there is no key to store. Another
//! account or a stolen disk cannot read the files. Programs of the same user still can.

use crate::Result;

/// Encrypts `plain` for the current Windows user.
pub fn protect(plain: &[u8]) -> Result<Vec<u8>> {
    imp::protect(plain)
}

/// Decrypts data from [`protect`]. Fails for damaged data and for data of another user.
pub fn unprotect(sealed: &[u8]) -> Result<Vec<u8>> {
    imp::unprotect(sealed)
}

#[cfg(windows)]
mod imp {
    use crate::{Result, WinError};
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};

    /// Mixed into the key, so a generic DPAPI call without it cannot open our data.
    const ENTROPY: &[u8] = b"NobleDesktop/secret/v1";

    /// Output buffer of DPAPI. Wiped before it is freed, because it can hold the plain text.
    struct Output(CRYPT_INTEGER_BLOB);

    impl Output {
        fn empty() -> Self {
            Self(CRYPT_INTEGER_BLOB::default())
        }

        fn to_vec(&self) -> Vec<u8> {
            if self.0.pbData.is_null() {
                return Vec::new();
            }
            // SAFETY: DPAPI filled in pointer and length of one allocation.
            unsafe { std::slice::from_raw_parts(self.0.pbData, self.0.cbData as usize) }.to_vec()
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            if self.0.pbData.is_null() {
                return;
            }
            for offset in 0..self.0.cbData as usize {
                // SAFETY: stays inside of the allocation. Volatile, so the wipe is not optimised away.
                unsafe { self.0.pbData.add(offset).write_volatile(0) };
            }
            // SAFETY: DPAPI allocates with LocalAlloc and hands over ownership.
            unsafe { LocalFree(Some(HLOCAL(self.0.pbData.cast()))) };
        }
    }

    /// Input for DPAPI. The data is only read, the mutable pointer is a quirk of the API.
    fn input(bytes: &[u8]) -> Result<CRYPT_INTEGER_BLOB> {
        let length = u32::try_from(bytes.len()).map_err(|_| WinError::Invalid("too much data to encrypt".into()))?;
        Ok(CRYPT_INTEGER_BLOB {
            cbData: length,
            pbData: bytes.as_ptr().cast_mut(),
        })
    }

    pub fn protect(plain: &[u8]) -> Result<Vec<u8>> {
        let (data, entropy, mut output) = (input(plain)?, input(ENTROPY)?, Output::empty());
        // SAFETY: all blobs point to live memory of the given length for the whole call.
        unsafe {
            CryptProtectData(
                &data,
                PCWSTR::null(),
                Some(&entropy),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output.0,
            )
        }
        .map_err(WinError::api("CryptProtectData"))?;
        Ok(output.to_vec())
    }

    pub fn unprotect(sealed: &[u8]) -> Result<Vec<u8>> {
        let (data, entropy, mut output) = (input(sealed)?, input(ENTROPY)?, Output::empty());
        // SAFETY: as in `protect`.
        unsafe { CryptUnprotectData(&data, None, Some(&entropy), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output.0) }
            .map_err(WinError::api("CryptUnprotectData"))?;
        Ok(output.to_vec())
    }
}

/// There is no DPAPI here. Debug builds mark the data instead of encrypting it, so the rest
/// of the app can be developed. Release builds refuse to pretend.
#[cfg(not(windows))]
mod imp {
    use crate::{Result, WinError};

    const MARKER: &[u8] = b"INSECURE-DEVELOPMENT-DATA\n";

    pub fn protect(plain: &[u8]) -> Result<Vec<u8>> {
        if !cfg!(debug_assertions) {
            return Err(WinError::Unsupported);
        }
        Ok([MARKER, plain].concat())
    }

    pub fn unprotect(sealed: &[u8]) -> Result<Vec<u8>> {
        if !cfg!(debug_assertions) {
            return Err(WinError::Unsupported);
        }
        sealed
            .strip_prefix(MARKER)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| WinError::Invalid("not a protected file".into()))
    }
}

#[cfg(all(test, any(windows, debug_assertions)))]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for plain in [&b"clipboard"[..], b"", &[0, 255, 0, 10], &[7; 300_000]] {
            let sealed = protect(plain).unwrap();
            assert_ne!(sealed, plain);
            assert_eq!(unprotect(&sealed).unwrap(), plain);
        }
    }

    #[test]
    fn foreign_data_is_rejected() {
        assert!(unprotect(b"").is_err());
        assert!(unprotect(b"plain text that was never protected").is_err());
    }

    #[cfg(windows)]
    #[test]
    fn damaged_data_is_rejected() {
        let mut sealed = protect(b"clipboard").unwrap();
        assert!(!sealed.windows(9).any(|part| part == b"clipboard"));
        let last = sealed.len() - 1;
        sealed[last] ^= 1;
        assert!(unprotect(&sealed).is_err());
    }
}
