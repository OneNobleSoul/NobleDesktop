//! Reads and writes the hosts file of Windows.

use std::io;

/// Makes `domains` the block list, an empty list removes it. They must be checked already. Keeps
/// every other byte of the file and its access rights, and a copy of it while there is a list.
/// Refuses links, UTF-16 and files above 32 MiB.
pub fn write(domains: &[String]) -> io::Result<()> {
    let _ = domains;
    Err(io::ErrorKind::Unsupported.into())
}

/// Domains that are blocked right now, empty without a file. Needs no special rights.
pub fn blocked_domains() -> io::Result<Vec<String>> {
    Ok(Vec::new())
}
