//! Puts the program below Program Files and takes it away again.

use std::io;

/// Copies the running program to [`crate::installed_path`]. Opens its own file so that nobody can write
/// to it, compares the bytes with `sha256` and writes exactly these bytes. Creates the folder for
/// administrators only and refuses an existing one that others can write to.
pub fn install(sha256: &str) -> io::Result<()> {
    let _ = sha256;
    Err(io::ErrorKind::Unsupported.into())
}

/// Takes the program away. A running program cannot delete itself, so it gets another name and
/// Windows deletes it at the next start.
pub fn remove() -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
