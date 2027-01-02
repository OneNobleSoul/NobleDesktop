//! Everything the running app keeps in memory.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use noble_backup::BackupResult;
use noble_core::clipboard::ClipHistory;
use noble_core::focus::FocusTimer;
use noble_core::games::Playtime;
use noble_core::guard::GuardState;
use noble_core::guests::GuestStore;
use noble_core::journal::Journal;
use noble_core::looks::LookStore;
use noble_core::model::{Appearance, ClipEntry, GameProfile, Habit, Note, ReadingItem, Reminder, Settings, ShelfItem, Task, TextSnippet};
use noble_core::ocr::ScreenTextResult;
use noble_core::rewards::Rewards;
use noble_core::store::{read_with, renew_backup, write_atomic, Collection, Loaded, SettingsStore};
use noble_core::workspaces::Workspace;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::calendar::Calendars;
use crate::commands::backup::BackupJob;
use crate::error::{AppError, Result};
use crate::guests::Offer;
use crate::log::log;
use crate::screenshot::Shot;
use crate::update::Updates;
use crate::{discreet, workspaces};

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

/// Content for a file with private data, encrypted for the current Windows user.
pub fn seal<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>> {
    let json = serde_json::to_vec(value).map_err(|error| AppError::msg(error.to_string()))?;
    Ok(noble_win::secret::protect(&json)?)
}

/// Reads a file with content from [`seal`], or the version before when it is damaged. Empty for another
/// Windows user, for example after copying the folder to another PC.
pub fn read_sealed<T: DeserializeOwned>(path: &Path) -> Loaded<T> {
    read_with(path, |sealed| {
        serde_json::from_slice(&noble_win::secret::unprotect(sealed).ok()?).ok()
    })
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
    pub fn playtime_file(&self) -> PathBuf {
        self.data.join("playtime.json")
    }
    /// The look from before a game, while the game has one of its own.
    pub fn game_profile_file(&self) -> PathBuf {
        self.data.join("game-profile.json")
    }
    pub fn rewards_file(&self) -> PathBuf {
        self.data.join("rewards.json")
    }
    /// Which look by time was applied last.
    pub fn auto_look_file(&self) -> PathBuf {
        self.data.join("auto-look.txt")
    }
    /// Browser profile of one message service, separate from the app itself.
    pub fn message_profile(&self, id: &str) -> PathBuf {
        self.data.join("messages").join(id)
    }
    /// Widgets from other people with what they have stored.
    pub fn guests(&self) -> PathBuf {
        self.data.join("widgets")
    }
    /// The calendars with their links, sealed.
    pub fn calendars_file(&self) -> PathBuf {
        self.data.join("calendars.bin")
    }
    /// What is known about new versions.
    pub fn update_file(&self) -> PathBuf {
        self.data.join("update.json")
    }
    /// Setups of new versions while they are downloaded and started.
    pub fn update_dir(&self) -> PathBuf {
        self.data.join("update")
    }
    /// True while `noble_backup` holds files for the next start or for going back. Nothing that looks
    /// unused may be deleted then.
    pub fn holds_backup(&self) -> bool {
        ["import", "undo"].iter().any(|name| self.data.join(name).exists())
    }
}

pub struct Items {
    pub tasks: Mutex<Collection<Task>>,
    pub notes: Mutex<Collection<Note>>,
    pub reminders: Mutex<Collection<Reminder>>,
    pub reading: Mutex<Collection<ReadingItem>>,
    pub shelf: Mutex<Collection<ShelfItem>>,
    pub habits: Mutex<Collection<Habit>>,
    pub snippets: Mutex<Collection<TextSnippet>>,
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
    /// Window that had the focus before a flyout opened, target of "paste". 0 after one of ours.
    pub paste_target: isize,
    pub unread: Vec<Unread>,
    /// Hotkeys another program holds.
    pub taken_hotkeys: Vec<String>,
    /// Per monitor: the user is in a game or video that fills it, and nothing of ours may lie above it.
    pub immersed: Vec<bool>,
    /// Windows that were told to stand still, or not to, by label.
    pub paused: HashMap<String, bool>,
    /// The same for the companion in these windows, which may be awake while the rest stands still.
    pub resting: HashMap<String, bool>,
    pub companion: crate::companion::Whereabouts,
    /// The game that runs.
    pub game: Option<crate::games::Running>,
    /// The profile in force, as it was when the game started.
    pub profile: Option<GameProfile>,
    /// The night light pauses for a game.
    pub true_colors: bool,
    pub beside: crate::beside::Beside,
    /// Texts that wait until an overlay can show them.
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
    /// Pictures of the editor windows by label.
    pub shots: Mutex<HashMap<String, Shot>>,
    pub playtime: Mutex<Playtime>,
    pub rewards: Mutex<Rewards>,
    pub workspaces: Mutex<Collection<Workspace>>,
    /// The workspace that is being set up and the way back.
    pub workspace_run: Mutex<workspaces::Run>,
    pub calendars: Mutex<Calendars>,
    pub guests: Mutex<GuestStore>,
    /// The package the user was asked about last.
    pub guest_offer: Mutex<Option<Offer>>,
    /// Folders of the widgets that were installed from one in this run, by id.
    pub guest_folders: Mutex<HashMap<String, PathBuf>>,
    pub discreet: Mutex<discreet::Mode>,
    /// Real titles of the windows with remote pages, by label.
    pub titles: Mutex<HashMap<String, discreet::Title>>,
    /// Last text from the screen.
    pub screen_text: Mutex<Option<ScreenTextResult>>,
    pub updates: Mutex<Updates>,
    pub backup: Mutex<BackupJob>,
    /// What the import at this start has done.
    pub imported: Mutex<Option<BackupResult>>,
    /// Held while a file without an own lock is written, so an older version never comes last.
    saving: Mutex<()>,
}

impl AppState {
    pub fn open(data: &Path) -> Result<Self> {
        let paths = Paths { data: data.to_owned() };
        for dir in [data.to_owned(), paths.clip_images(), paths.cursors(), paths.guests()] {
            std::fs::create_dir_all(dir)?;
        }
        let stored = read_sealed::<Vec<ClipEntry>>(&paths.clip_file());
        let clips = ClipHistory::new(stored.value.unwrap_or_default());
        if stored.complete {
            remove_orphans(&paths, &clips);
        } else {
            log!("the clipboard history could not be read completely");
        }
        let workspaces = Collection::<Workspace>::open(data, "workspaces")?;
        let taken: Vec<_> = workspaces.list().iter().map(|workspace| workspace.hotkey.as_str()).collect();
        Ok(Self {
            settings: Mutex::new(SettingsStore::open_beside(data, &taken)?),
            items: Items {
                tasks: Mutex::new(Collection::open(data, "tasks")?),
                notes: Mutex::new(Collection::open(data, "notes")?),
                reminders: Mutex::new(Collection::open(data, "reminders")?),
                reading: Mutex::new(Collection::open(data, "reading")?),
                shelf: Mutex::new(Collection::open(data, "shelf")?),
                habits: Mutex::new(Collection::open(data, "habits")?),
                snippets: Mutex::new(Collection::open(data, "snippets")?),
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
            shots: Mutex::default(),
            playtime: Mutex::new(crate::games::open(&paths)),
            rewards: Mutex::new(crate::rewards::open(&paths)),
            workspaces: Mutex::new(workspaces),
            workspace_run: Mutex::new(workspaces::Run::open(&paths)),
            calendars: Mutex::new(Calendars::open(&paths)),
            guests: Mutex::new(GuestStore::open(data)),
            guest_offer: Mutex::default(),
            guest_folders: Mutex::default(),
            discreet: Mutex::default(),
            titles: Mutex::default(),
            screen_text: Mutex::default(),
            updates: Mutex::new(Updates::open(&paths)),
            backup: Mutex::default(),
            imported: Mutex::default(),
            saving: Mutex::default(),
            paths,
        })
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).get().clone()
    }

    pub fn save_clips(&self) -> Result<()> {
        let _order = lock(&self.saving);
        let sealed = seal(lock(&self.clips).entries())?;
        Ok(write_atomic(&self.paths.clip_file(), &sealed)?)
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
        if let Err(error) = write_atomic(&self.paths.focus_file(), &json) {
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
