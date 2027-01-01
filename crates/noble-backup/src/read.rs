//! Opens, checks and unpacks a backup.

use crate::{BackupPart, BackupPreview, Here, ImportMode, Job, Result};
use noble_core::model::Settings;
use std::fs::File;
use std::path::Path;

/// A backup whose index was read and accepted.
#[derive(Debug)]
pub struct Opened {
    _file: File,
}

impl Opened {
    /// Reads the index with a limit for its size and refuses the whole file for links, encrypted,
    /// repeated or overlapping entries. Errors: [`crate::BackupError::NotABackup`] also for other zip
    /// files, `Newer`, `Damaged`, `TooLarge`.
    pub fn open(file: File) -> Result<Self> {
        let _ = file;
        Err(noble_core::CoreError::not_available().into())
    }

    /// Reads and checks all content, counts it and says what would change here. `current` are the
    /// settings of this PC.
    pub fn preview(&mut self, here: &Here, current: &Settings, job: &Job) -> Result<BackupPreview> {
        let _ = (here, current, job);
        Err(noble_core::CoreError::not_available().into())
    }

    /// Unpacks the chosen parts to `import/files` below `data` and writes `import/plan.json` last, so a
    /// plan means that everything is there. `probe` returns the extension that fits a picture.
    pub fn stage(
        &mut self,
        data: &Path,
        parts: &[BackupPart],
        mode: ImportMode,
        probe: &dyn Fn(&[u8]) -> Option<&'static str>,
        job: &Job,
    ) -> Result<()> {
        let _ = (data, parts, mode, probe, job);
        Err(noble_core::CoreError::not_available().into())
    }
}
