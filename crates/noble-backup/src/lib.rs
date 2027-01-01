//! Backups of NobleDesktop: one zip file with everything the user made.
//!
//! Writing takes copies of the data from memory. Importing happens in two steps: the running app checks
//! the file and unpacks it next to the data, and the next start puts it in place before anything else
//! opens a file. What was there before stays in `undo` for 30 days.
//!
//! A backup may come from anybody. Every name has to match an own grammar, every size is counted while
//! reading, and every thing goes through the checks it would go through as a single file.

mod filter;
mod finish;
mod merge;
mod model;
mod names;
mod read;
mod swap;
#[cfg(test)]
mod testing;
mod write;

pub use finish::{drop_undo, finish, forget, plan_undo, tidy, undo_info, Finished};
pub use model::{
    BackupCreated, BackupNote, BackupPart, BackupPartInfo, BackupPreview, BackupProgress, BackupResult, BackupStage, BackupState,
    BackupUndo, Here, ImportMode, Job, NoteId, Source,
};
pub use read::Opened;
pub use swap::rename;
pub use write::{parts, write};

/// Version of the file format. A higher number is refused.
pub const FORMAT: u32 = 1;
pub const EXTENSION: &str = "zip";
/// Fits on a stick with FAT32.
pub const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024 - 16 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 20_000;
/// Of everything but pictures, videos and widgets.
const MAX_TEXT_BYTES: u64 = 512 * 1024 * 1024;
/// Entries of one list.
const MAX_LIST: usize = 100_000;
/// Days the state before an import is kept.
pub const UNDO_DAYS: u64 = 30;

/// Errors of a backup. The text is shown to the user.
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("this is not a backup of NobleDesktop")]
    NotABackup,
    #[error("the backup comes from a newer version")]
    Newer,
    #[error("the backup is damaged")]
    Damaged,
    #[error("the backup is too large")]
    TooLarge,
    #[error("choose at least one part")]
    NoParts,
    #[error("cancelled")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Core(#[from] noble_core::CoreError),
}

pub type Result<T> = std::result::Result<T, BackupError>;
