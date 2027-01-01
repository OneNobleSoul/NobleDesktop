//! The only program of NobleDesktop that ever runs with administrator rights. It writes the block
//! list to the hosts file and nothing else.
//!
//! It lies below Program Files, where no program of the user can exchange it. Everybody may call
//! it with anything, so its command line is treated as hostile.

pub mod hosts_file;
pub mod install;

use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

/// Counts up when a newer program has to replace the installed one.
pub const REVISION: u32 = 1;
/// Exit code of `--revision` is this number plus [`REVISION`].
pub const REVISION_BASE: u32 = 1000;
/// `ERROR_INVALID_DATA`, the exit code for a refused command line.
pub const REFUSED: u32 = 13;
/// Exit code when others than administrators can write to the folder.
pub const UNSAFE_FOLDER: u32 = 0x2000_0001;

/// What the command line asks for. `--write` and `--remove` never change, because an installed
/// program may be older than the app that calls it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    /// `--write [domain..]`: these domains are the block list, none clears it.
    Write(Vec<String>),
    /// `--install <sha256> [domain..]`: copies itself below Program Files, then writes.
    Install { sha256: String, domains: Vec<String> },
    /// `--remove`: clears the list and deletes the copy of the hosts file and this program.
    Remove,
    /// `--revision`: answers with its revision. Needs no special rights.
    Revision,
}

/// The command line was not understood, or one of its domains is not allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused;

/// State of the program below Program Files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Installed {
    Missing,
    /// There, but others than administrators can change it or its folder.
    Unsafe,
    Ready,
}

/// Reads the arguments after the program name. Every domain goes through
/// `noble_core::hosts::validate_domain`, and a single bad one refuses all.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Job, Refused> {
    let mut args = args.into_iter();
    match args.next().as_deref().and_then(|mode| mode.to_str()) {
        Some("--revision") if args.next().is_none() => Ok(Job::Revision),
        _ => Err(Refused),
    }
}

/// True when a security descriptor in text form gives write access to administrators, the system
/// and the installer of Windows only. Unknown entries, a missing list and another owner say no.
pub fn only_admins_can_write(sddl: &str) -> bool {
    let _ = sddl;
    false
}

/// Path of the installed program, also before it exists. The folder comes from Windows, never from
/// an environment variable. `Unsupported` on other systems.
pub fn installed_path() -> io::Result<PathBuf> {
    Err(io::ErrorKind::Unsupported.into())
}

/// Looks at Program Files, the folder and the program: rights with [`only_admins_can_write`], and no
/// link on the way to them. `Unsupported` on other systems.
pub fn check_installed() -> io::Result<Installed> {
    Ok(Installed::Missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(args: &[&str]) -> Result<Job, Refused> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn unknown_command_lines_are_refused() {
        assert_eq!(job(&["--revision"]), Ok(Job::Revision));
        for bad in [&[][..], &["--help"], &["example.com"], &["--revision", "example.com"]] {
            assert_eq!(job(bad), Err(Refused), "{bad:?}");
        }
    }
}
