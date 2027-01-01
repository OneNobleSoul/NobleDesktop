//! Error type of all commands. The UI shows the text, so it has to be readable.

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Core(#[from] noble_core::CoreError),
    #[error(transparent)]
    Image(#[from] noble_image::ImageError),
    #[error(transparent)]
    Win(#[from] noble_win::WinError),
    #[error(transparent)]
    Backup(#[from] noble_backup::BackupError),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Message(String),
}

impl AppError {
    pub fn msg(text: impl Into<String>) -> Self {
        Self::Message(text.into())
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
