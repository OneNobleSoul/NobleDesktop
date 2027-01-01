//! The only program of NobleDesktop that ever runs with administrator rights. It writes the block
//! list to the hosts file and nothing else.
//!
//! It lies below Program Files, where no program of the user can exchange it. Everybody may call
//! it with anything, so its command line is treated as hostile.

pub mod hosts_file;
pub mod install;
mod rights;

pub use install::{check_installed, installed_path};
#[cfg(windows)]
pub use rights::final_path;
pub use rights::only_admins_can_write;

use noble_core::hosts::validate_domain;
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::io::{self, Read};

/// Counts up when a newer program has to replace the installed one.
pub const REVISION: u32 = 1;
/// Exit code of `--revision` is this number plus [`REVISION`].
pub const REVISION_BASE: u32 = 1000;
/// `ERROR_INVALID_DATA`, the exit code for a refused command line or hosts file.
pub const REFUSED: u32 = 13;
/// `ERROR_INVALID_IMAGE_HASH`, the exit code when the program is not the one that was asked for.
pub const CHANGED: u32 = 577;
/// `ERROR_ELEVATION_REQUIRED`, the exit code without administrator rights.
pub const NOT_ELEVATED: u32 = 740;
/// Exit code when others than administrators can write to the folder.
pub const UNSAFE_FOLDER: u32 = 0x2000_0001;

/// What the command line asks for. `--write` and `--remove` never change, because an installed
/// program may be older than the app that calls it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    /// `--write [domain..]`: these domains are the block list, none clears it. Only the installed
    /// program does this.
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

/// Reads the arguments after the program name. Every domain has to be exactly what
/// `noble_core::hosts::validate_domain` makes of it, and a single bad one refuses all.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Job, Refused> {
    let args: Vec<String> = args
        .into_iter()
        .map(OsString::into_string)
        .collect::<Result<_, _>>()
        .map_err(|_| Refused)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["--revision"] => Ok(Job::Revision),
        ["--remove"] => Ok(Job::Remove),
        ["--write", ref domains @ ..] => Ok(Job::Write(checked(domains)?)),
        ["--install", sha256, ref domains @ ..] if is_sha256(sha256) => Ok(Job::Install {
            sha256: sha256.to_owned(),
            domains: checked(domains)?,
        }),
        _ => Err(Refused),
    }
}

fn checked(domains: &[&str]) -> Result<Vec<String>, Refused> {
    let same = |domain: &&str| validate_domain(domain).ok().filter(|checked| checked == domain);
    domains.iter().map(|domain| same(domain).ok_or(Refused)).collect()
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Content of a program when its SHA-256 is `sha256`, 64 lowercase hex digits. `None` when it is another one.
pub fn verified(program: impl Read, sha256: &str) -> io::Result<Option<Vec<u8>>> {
    // Ours has less than one megabyte. A longer one is cut off here and has another checksum.
    const MAX_BYTES: u64 = 64 * 1024 * 1024;
    let mut content = Vec::new();
    program.take(MAX_BYTES).read_to_end(&mut content)?;
    let found: String = Sha256::digest(&content).iter().map(|byte| format!("{byte:02x}")).collect();
    Ok((found == sha256).then_some(content))
}

/// Virus scanners hold files open for a moment, and a program that just ended is still locked.
/// Tries again for two seconds.
#[cfg(windows)]
pub(crate) fn patiently<T>(mut work: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION};
    const RETRIES: u32 = 20;
    for _ in 0..RETRIES {
        match work() {
            Err(error)
                if [ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION]
                    .iter()
                    .any(|code| error.raw_os_error() == Some(code.0 as i32)) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            result => return result,
        }
    }
    work()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUM: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn job(args: &[&str]) -> Result<Job, Refused> {
        parse(args.iter().map(OsString::from))
    }

    fn list(domains: &[&str]) -> Vec<String> {
        domains.iter().map(|d| d.to_string()).collect()
    }

    #[test]
    fn every_job_has_one_command_line() {
        assert_eq!(job(&["--revision"]), Ok(Job::Revision));
        assert_eq!(job(&["--remove"]), Ok(Job::Remove));
        assert_eq!(job(&["--write"]), Ok(Job::Write(vec![])));
        assert_eq!(
            job(&["--write", "example.com", "a.b.org"]),
            Ok(Job::Write(list(&["example.com", "a.b.org"])))
        );
        let install = |domains: &[&str]| Job::Install {
            sha256: SUM.into(),
            domains: list(domains),
        };
        assert_eq!(job(&["--install", SUM]), Ok(install(&[])));
        assert_eq!(job(&["--install", SUM, "example.com"]), Ok(install(&["example.com"])));
        let many: Vec<String> = (0..2000).map(|i| format!("a{i}.example.com")).collect();
        let args = std::iter::once("--write".to_owned()).chain(many.clone());
        assert_eq!(parse(args.map(OsString::from)), Ok(Job::Write(many)));
    }

    #[test]
    fn unknown_command_lines_are_refused() {
        let upper = SUM.to_uppercase();
        for bad in [
            &[][..],
            &[""],
            &["--help"],
            &["example.com"],
            &["--revision", "example.com"],
            &["--remove", "example.com"],
            &["--remove", ""],
            &["--Write", "example.com"],
            &["--write-hosts", "example.com"],
            &["--install"],
            &["--install", "example.com"],
            &["--install", &SUM[1..], "example.com"],
            &["--install", &upper],
            &["example.com", "--write"],
        ] {
            assert_eq!(job(bad), Err(Refused), "{bad:?}");
        }
    }

    #[test]
    fn one_bad_domain_refuses_all() {
        for bad in [
            r"C:\Windows\System32\drivers\etc\hosts",
            "0.0.0.0 example.com",
            "example.com\r\n1.2.3.4 bank.example",
            "--path=C:\\x",
            "--remove",
            "",
            "*",
            "localhost",
            "127.0.0.1",
            // The app sends the bare domain, so these come from somebody else.
            "https://example.com/",
            "www.example.com",
            "Example.com",
            "example.com ",
        ] {
            assert_eq!(job(&["--write", bad]), Err(Refused), "{bad}");
            assert_eq!(job(&["--write", "example.com", bad]), Err(Refused), "{bad}");
            assert_eq!(job(&["--install", SUM, "example.com", bad]), Err(Refused), "{bad}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn broken_text_is_refused() {
        use std::os::unix::ffi::OsStringExt;
        assert_eq!(parse(["--write".into(), OsString::from_vec(vec![0xFF])]), Err(Refused));
    }

    #[test]
    fn programs_are_told_apart_by_their_content() {
        assert_eq!(verified(&b"abc"[..], SUM).unwrap(), Some(b"abc".to_vec()));
        assert_eq!(verified(&b"abd"[..], SUM).unwrap(), None);
        // A build without a helper has no checksum.
        assert_eq!(verified(&b""[..], "").unwrap(), None);
        assert_eq!(verified(io::repeat(0), SUM).unwrap(), None);
    }
}
