#![cfg_attr(windows, windows_subsystem = "windows")]

use noble_hosts::{hosts_file, install, parse, Job, REFUSED, REVISION, REVISION_BASE};
use std::io;

fn main() {
    let code = match parse(std::env::args_os().skip(1)) {
        Ok(job) => run(&job).unwrap_or_else(|error| error.raw_os_error().filter(|code| *code != 0).map_or(1, |code| code as u32)),
        Err(_) => REFUSED,
    };
    std::process::exit(code as i32);
}

/// The caller reads Windows error codes, so the user sees the real reason.
fn run(job: &Job) -> io::Result<u32> {
    match job {
        Job::Revision => return Ok(REVISION_BASE + REVISION),
        Job::Write(domains) => hosts_file::write(domains)?,
        Job::Install { sha256, domains } => {
            install::install(sha256)?;
            hosts_file::write(domains)?;
        }
        Job::Remove => {
            hosts_file::write(&[])?;
            install::remove()?;
        }
    }
    Ok(0)
}
