//! Everything the running app keeps in memory.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use noble_core::clipboard::ClipHistory;
use noble_core::focus::FocusTimer;
use noble_core::guard::GuardState;
use noble_core::journal::Journal;
use noble_core::looks::LookStore;
use noble_core::model::{Appearance, ClipEntry, Habit, Note, ReadingItem, Reminder, Settings, ShelfItem, Task};
use noble_core::store::{read_with, renew_backup, Collection, SettingsStore};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::error::Result;
use crate::log::log;

/// Locks a mutex even after a panic in another thread. The data are plain values,
/// a half finished change is better than an app that no longer reacts.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn now_ms() -> i64 {
    (OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

/// Local wall clock time. Falls back to UTC when the system does not tell the offset.
pub fn now_local() -> OffsetDateTime {
    OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc())
}

pub fn now_wall() -> PrimitiveDateTime {
    let now = now_local();
    PrimitiveDateTime::new(now.date(), now.time())
}

#[derive(Debug, Clone)]
pub struct Paths {
    pub data: PathBuf,
}

impl Paths {
    pub fn clip_file(&self) -> PathBuf {
        self.data.join("clipboard.bin")
    }
    pub fn clip_images(&self) -> PathBuf {
        self.data.join("clipboard")
    }
    pub fn cursors(&self) -> PathBuf {
        self.data.join("cursors")
    }
    pub fn focus_file(&self) -> PathBuf {
        self.data.join("focus.json")
    }
    /// Which look by time was applied last.
    pub fn auto_look_file(&self) -> PathBuf {
        self.data.join("auto-look.txt")
    }
    /// Browser profile of one message service, separate from the app itself.
    pub fn message_profile(&self, id: &str) -> PathBuf {
        self.data.join("messages").join(id)
    }
}

pub struct Items {
    pub tasks: Mutex<Collection<Task>>,
    pub notes: Mutex<Collection<Note>>,
    pub reminders: Mutex<Collection<Reminder>>,
    pub reading: Mutex<Collection<ReadingItem>>,
    pub shelf: Mutex<Collection<ShelfItem>>,
    pub habits: Mutex<Collection<Habit>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HitRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Mouse areas of a window that is click-through everywhere else.
#[derive(Debug, Clone, Default)]
pub struct Hit {
    pub regions: Vec<HitRect>,
    /// Last state given to Windows. `None` forces the next check to set it.
    pub through: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Unread {
    pub id: String,
    pub name: String,
    pub count: u32,
}

/// Short-lived state that no file remembers.
#[derive(Debug, Default)]
pub struct Runtime {
    pub turbo: bool,
    /// Turbo was switched on by a fullscreen app and ends with it.
    pub turbo_auto: bool,
    /// Everything was hidden with the hotkey.
    pub hidden: bool,
    /// Window that had the focus before a flyout opened, target of "paste".
    pub paste_target: isize,
    pub unread: Vec<Unread>,
    /// Hotkeys another program holds.
    pub taken_hotkeys: Vec<String>,
    /// The overlay is loaded and can show speech bubbles.
    pub can_speak: bool,
    /// Texts that wait until then.
    pub speech: Vec<String>,
}

pub struct DiskJob {
    pub id: String,
    pub cancel: Arc<std::sync::atomic::AtomicBool>,
    pub tree: Option<noble_core::disk::Tree>,
}

pub struct Recording {
    pub path: PathBuf,
    pub file: std::fs::File,
}

pub struct AppState {
    pub paths: Paths,
    pub settings: Mutex<SettingsStore>,
    pub items: Items,
    pub clips: Mutex<ClipHistory>,
    pub focus: Mutex<FocusTimer>,
    pub guard: Mutex<GuardState>,
    pub journal: Mutex<Journal>,
    pub looks: Mutex<LookStore>,
    pub undo: Mutex<Vec<(Appearance, Option<String>)>>,
    pub hits: Mutex<HashMap<String, Hit>>,
    pub runtime: Mutex<Runtime>,
    pub disk: Mutex<Option<DiskJob>>,
    pub recordings: Mutex<HashMap<String, Recording>>,
    /// Pictures and videos the windows may load, see `media`.
    pub files: Mutex<HashMap<String, PathBuf>>,
    /// Held while a file without an own lock is written, so an older version never comes last.
    saving: Mutex<()>,
}

impl AppState {
    pub fn open(data: &Path) -> Result<Self> {
        let paths = Paths { data: data.to_owned() };
        for dir in [data.to_owned(), paths.clip_images(), paths.cursors()] {
            std::fs::create_dir_all(dir)?;
        }
        // The history is encrypted for the current Windows user. If it cannot be read,
        // for example after copying the folder to another PC, it starts empty.
        let stored = read_with(&paths.clip_file(), |sealed| {
            let json = noble_win::secret::unprotect(sealed).ok()?;
            serde_json::from_slice::<Vec<ClipEntry>>(&json).ok()
        });
        let clips = ClipHistory::new(stored.value.unwrap_or_default());
        if stored.complete {
            remove_orphans(&paths, &clips);
        } else {
            log!("the clipboard history could not be read completely");
        }
        Ok(Self {
            settings: Mutex::new(SettingsStore::open(data)?),
            items: Items {
                tasks: Mutex::new(Collection::open(data, "tasks")?),
                notes: Mutex::new(Collection::open(data, "notes")?),
                reminders: Mutex::new(Collection::open(data, "reminders")?),
                reading: Mutex::new(Collection::open(data, "reading")?),
                shelf: Mutex::new(Collection::open(data, "shelf")?),
                habits: Mutex::new(Collection::open(data, "habits")?),
            },
            clips: Mutex::new(clips),
            focus: Mutex::new(
                noble_core::store::read_json::<FocusTimer>(&paths.focus_file())?
                    .unwrap_or_default()
                    .restore(),
            ),
            guard: Mutex::new(GuardState::default()),
            journal: Mutex::new(Journal::open(data)?),
            looks: Mutex::new(LookStore::open(&data.join("looks"))?),
            undo: Mutex::default(),
            hits: Mutex::default(),
            runtime: Mutex::default(),
            disk: Mutex::default(),
            recordings: Mutex::default(),
            files: Mutex::default(),
            saving: Mutex::default(),
            paths,
        })
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).get().clone()
    }

    pub fn save_clips(&self) -> Result<()> {
        let _order = lock(&self.saving);
        let json = serde_json::to_vec(lock(&self.clips).entries()).map_err(|e| crate::error::AppError::msg(e.to_string()))?;
        noble_core::store::write_atomic(&self.paths.clip_file(), &noble_win::secret::protect(&json)?)?;
        Ok(())
    }

    /// Saves after the user deleted something, and leaves no copy of it behind.
    pub fn save_clips_for_good(&self) -> Result<()> {
        self.save_clips()?;
        renew_backup(&self.paths.clip_file());
        Ok(())
    }

    pub fn save_focus(&self) {
        let _order = lock(&self.saving);
        let json = serde_json::to_vec(&*lock(&self.focus)).unwrap_or_default();
        if let Err(error) = noble_core::store::write_atomic(&self.paths.focus_file(), &json) {
            log!("focus timer not saved: {error}");
        }
    }

    pub fn remove_clip_images(&self, names: &[String]) {
        for name in names {
            // Names are generated by the app; a separator would mean a damaged file.
            if !name.contains(['/', '\\']) {
                let _ = std::fs::remove_file(self.paths.clip_images().join(name));
            }
        }
    }
}

/// Pictures stay behind when the app ends between storing one and saving the history.
fn remove_orphans(paths: &Paths, clips: &ClipHistory) {
    let Ok(files) = std::fs::read_dir(paths.clip_images()) else {
        return;
    };
    for file in files.flatten() {
        if !clips.uses_image(&file.file_name().to_string_lossy()) {
            let _ = std::fs::remove_file(file.path());
        }
    }
}
