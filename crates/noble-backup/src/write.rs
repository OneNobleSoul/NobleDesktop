//! Writes a backup.

use crate::{BackupError, BackupNote, BackupPart, BackupPartInfo, Here, Job, Result, Source};
use std::fs::File;

/// All parts that hold something, with number and size. Reads sizes of files, no content.
pub fn parts(source: &Source) -> Vec<BackupPartInfo> {
    let _ = source;
    Vec::new()
}

/// Writes the chosen parts as a zip file. `manifest.json` comes first. Paths in wallpapers, covers and
/// widgets become `backup:media/<name>`, known folders become their name in braces. Returns what was
/// left out. Errors: [`BackupError::NoParts`], [`BackupError::TooLarge`], [`BackupError::Cancelled`].
pub fn write(file: File, source: &Source, here: &Here, parts: &[BackupPart], job: &Job) -> Result<Vec<BackupNote>> {
    let _ = (file, source, here, job);
    if parts.is_empty() {
        return Err(BackupError::NoParts);
    }
    Err(noble_core::CoreError::not_available().into())
}
