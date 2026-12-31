//! Index of file names for the search in the palette.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum FileKind {
    Folder,
    Image,
    Video,
    Audio,
    Document,
    #[default]
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileHit {
    pub name: String,
    pub path: PathBuf,
    pub kind: FileKind,
    pub size: u64,
    pub modified_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FileIndexState {
    pub ready: bool,
    pub scanning: bool,
    pub count: usize,
    pub scanned_at: i64,
    pub folders: Vec<PathBuf>,
}
