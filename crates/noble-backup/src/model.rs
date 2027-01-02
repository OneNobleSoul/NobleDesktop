//! Types of the backup. Those with `Serialize` are mirrored in `ui/src/lib/types.ts`.

use noble_core::model::{Habit, Look, Note, ReadingItem, Reminder, Settings, Task, TextSnippet};
use noble_core::rewards::Rewards;
use noble_core::workspaces::Workspace;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use time::PrimitiveDateTime;

/// What a backup can hold. The user chooses among these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BackupPart {
    /// Settings and the look of the moment.
    Settings,
    Looks,
    Notes,
    /// Tasks, habits, reminders, the reading list and the treats of the companion.
    Lists,
    Snippets,
    /// Boards with their pictures.
    Boards,
    /// Own wallpapers, covers of notes and photos.
    Media,
    /// Installed widgets with what they have stored.
    Widgets,
    Workspaces,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportMode {
    /// What is here stays. Of notes, snippets and boards the newer version wins.
    Add,
    /// The chosen parts are exchanged.
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPartInfo {
    pub id: BackupPart,
    /// Number of things.
    pub items: u32,
    /// Before compression.
    pub bytes: u64,
}

/// Something the user should know. The UI has a sentence for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NoteId {
    /// Left out: pictures and videos that could not be read.
    MediaMissing,
    /// Left out: calendars, because their links are like passwords.
    Calendars,
    /// Preview: message services that do not exist here, as `Name (host)`.
    Services,
    /// Preview: modules that would be switched on, as their ids.
    ModulesOn,
    /// Preview: weather would be asked.
    WeatherOn,
    /// Preview: programs Turbo would close.
    TurboApps,
    /// Preview: the guard would close tabs.
    GuardCloses,
    /// Preview: the clipboard would keep passwords.
    SecretsRecorded,
    /// Preview: the taskbar would be hidden.
    TaskbarHidden,
    /// Preview: the icons on the desktop would be hidden.
    IconsHidden,
    /// Preview: Windows would get another mouse pointer.
    PointerChanged,
    /// Preview: widgets with author and version.
    Widgets,
    /// Preview: workspaces that ask before their first start.
    Workspaces,
    /// Preview: parts from a newer version.
    UnknownParts,
    /// Things that failed a check.
    Damaged,
    /// Result: programs and folders that do not exist here.
    Paths,
    /// Result: hotkeys that got their default back.
    Hotkeys,
    /// Result: widgets that moved to the main monitor.
    Monitors,
    /// Result: pictures that are missing.
    Pictures,
    /// Result: things here that were as new or newer.
    Kept,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupNote {
    pub id: NoteId,
    pub count: u32,
    /// At most 20 with 80 characters each, without control and direction characters.
    #[serde(default)]
    pub items: Vec<String>,
}

/// What an import or its undo has done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    /// False when nothing was changed.
    pub ok: bool,
    /// An import was taken back.
    pub undone: bool,
    /// The next start tries again, because a file was in use.
    pub pending: bool,
    pub parts: Vec<BackupPartInfo>,
    pub notes: Vec<BackupNote>,
}

/// The state before the last import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupUndo {
    pub imported_at: i64,
    /// That import was taken back at that time, so this is the state from before that.
    pub undone: bool,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BackupState {
    pub parts: Vec<BackupPartInfo>,
    /// Last backup, 0 for never.
    pub last_at: i64,
    pub undo: Option<BackupUndo>,
    /// Outcome of the import at this start.
    pub result: Option<BackupResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCreated {
    pub path: String,
    pub bytes: u64,
    pub left_out: Vec<BackupNote>,
}

/// What a file holds and what importing it would change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPreview {
    pub created_at: i64,
    /// Version of the app that wrote it.
    pub version: String,
    /// Counted from the content, not taken from the file.
    pub parts: Vec<BackupPartInfo>,
    pub left_out: Vec<BackupNote>,
    pub remarks: Vec<BackupNote>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BackupStage {
    Collect,
    Write,
    Check,
    Unpack,
}

/// In bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupProgress {
    pub stage: BackupStage,
    pub done: u64,
    pub total: u64,
}

/// Lets a long step be watched and stopped. It ends with [`crate::BackupError::Cancelled`].
pub struct Job<'a> {
    pub cancel: &'a AtomicBool,
    pub progress: &'a dyn Fn(BackupProgress),
}

/// Copies of everything that is only in memory. Boards, pictures and widgets are read from `data`.
pub struct Source {
    pub version: &'static str,
    pub settings: Settings,
    pub looks: Vec<Look>,
    pub notes: Vec<Note>,
    pub tasks: Vec<Task>,
    pub habits: Vec<Habit>,
    pub reminders: Vec<Reminder>,
    pub reading: Vec<ReadingItem>,
    pub rewards: Rewards,
    pub snippets: Vec<TextSnippet>,
    pub workspaces: Vec<Workspace>,
    /// Only for the note that they are not in the file.
    pub calendars: u32,
    pub data: PathBuf,
}

/// What a backup has to know about this PC.
pub struct Here<'a> {
    /// Known folders by name, such as `localappdata`. In a file they stand as `{localappdata}`.
    pub folders: &'a [(&'static str, PathBuf)],
    pub monitors: usize,
    /// Only asked for paths with a drive letter, because a path on a network would contact it.
    pub exists: &'a dyn Fn(&Path) -> bool,
    pub now_ms: i64,
    pub now_local: PrimitiveDateTime,
}
