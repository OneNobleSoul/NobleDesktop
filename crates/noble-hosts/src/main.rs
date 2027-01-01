#![cfg_attr(windows, windows_subsystem = "windows")]

use noble_hosts::{
    check_installed, hosts_file, install, parse, Installed, Job, NOT_ELEVATED, REFUSED, REVISION, REVISION_BASE, UNSAFE_FOLDER,
};
use std::io;

fn main() {
    imp::only_system_dlls();
    let code = match parse(std::env::args_os().skip(1)) {
        // The caller reads Windows error codes, so the user sees the real reason.
        Ok(job) => run(&job).unwrap_or_else(|error| error.raw_os_error().filter(|code| *code != 0).map_or(REFUSED, |code| code as u32)),
        Err(_) => REFUSED,
    };
    std::process::exit(code as i32);
}

fn run(job: &Job) -> io::Result<u32> {
    if *job == Job::Revision {
        return Ok(REVISION_BASE + REVISION);
    }
    if !imp::is_elevated()? {
        return Ok(NOT_ELEVATED);
    }
    match job {
        Job::Revision => {}
        Job::Write(_) if check_installed()? != Installed::Ready => return Ok(UNSAFE_FOLDER),
        Job::Write(domains) => hosts_file::write(domains)?,
        Job::Install { sha256, domains } => {
            install::install(sha256)?;
            hosts_file::write(domains)?;
        }
        Job::Remove => {
            let cleared = hosts_file::write(&[]);
            install::remove()?;
            cleared?;
        }
    }
    Ok(0)
}

#[cfg(windows)]
mod imp {
    use std::io;
    use windows::core::Owned;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use windows::Win32::System::LibraryLoader::{SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    /// The program may lie next to files of anybody. DLLs that are needed before this call are covered
    /// by the linker, see build.rs.
    pub fn only_system_dlls() {
        // SAFETY: no thread loads anything yet. It cannot fail with this flag on any supported Windows.
        let _ = unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) };
    }

    pub fn is_elevated() -> io::Result<bool> {
        let mut token = HANDLE::default();
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = size_of::<TOKEN_ELEVATION>() as u32;
        // SAFETY: the token is closed by the guard, `size` is the size of the struct.
        unsafe {
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
            let token = Owned::new(token);
            GetTokenInformation(*token, TokenElevation, Some((&raw mut elevation).cast()), size, &mut size)?;
        }
        Ok(elevation.TokenIsElevated != 0)
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io;

    pub fn only_system_dlls() {}

    pub fn is_elevated() -> io::Result<bool> {
        Err(io::ErrorKind::Unsupported.into())
    }
}
