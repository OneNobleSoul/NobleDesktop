#![allow(dead_code)] // stub: P2
//! Volumes of other programs while a game runs. The journal has the ones from before.

use std::sync::Mutex;

use noble_core::journal::Journal;

use crate::error::Result;

/// Gives back what waits from a game that is over. Called at the start and at the end of the app.
pub fn settle(_journal: &Mutex<Journal>) {}

/// For `restore`. What cannot be reached stays in the journal.
/// Errors: `a program with a changed volume is not running`.
pub fn undo(_journal: &Mutex<Journal>) -> Result<()> {
    Ok(())
}
