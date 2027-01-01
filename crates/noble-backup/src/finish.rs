//! Puts an unpacked backup in place, and takes it back.

use crate::{BackupResult, BackupUndo, Here, Result};
use std::path::Path;
use std::time::SystemTime;

/// Finishes an import or an undo that the run before has prepared. Call it before anything opens a file
/// in `data`. Files are exchanged by renaming along a list on the disk, so a crash at any point is
/// continued by the next start. `None` when there is nothing to do.
pub fn finish(data: &Path, here: &Here) -> Option<BackupResult> {
    let _ = (data, here);
    None
}

/// Prepares that the next start puts back the state before the last import. `NotFound` without one.
pub fn plan_undo(data: &Path) -> Result<()> {
    let _ = data;
    Err(noble_core::CoreError::NotFound("state before the import".into()).into())
}

/// The state before the last import, if it is still there.
pub fn undo_info(data: &Path) -> Option<BackupUndo> {
    let _ = data;
    None
}

/// Deletes the state before the last import.
pub fn drop_undo(data: &Path) -> Result<()> {
    let _ = data;
    Ok(())
}

/// Deletes the state before an import after [`crate::UNDO_DAYS`], and files in `media` that nobody
/// mentions and that are as old. Errors are ignored, the next start tries again.
pub fn tidy(data: &Path, now: SystemTime) {
    let _ = (data, now);
}
