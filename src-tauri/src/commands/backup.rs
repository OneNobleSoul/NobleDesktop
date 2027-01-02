//! Backups. One at a time, only from the hub. Sends `backup:progress` to it, at most ten times a second.
//!
//! An import is only prepared here. `noble_backup::finish` puts it in place at the next start.

use std::cell::Cell;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use noble_backup::{
    BackupCreated, BackupError, BackupNote, BackupPart, BackupPreview, BackupProgress, BackupResult, BackupState, Here, ImportMode, Job,
    Opened, Source, EXTENSION,
};
use noble_core::model::{Language, Settings};
use noble_core::store::{read_json, write_json, Collection, Item};
use noble_win::folders::{self, Folder};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow, WindowEvent};
use tauri_plugin_dialog::DialogExt;

use super::{blocking, only_hub};
use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, now_ms, now_wall, AppState};
use crate::{app, calendar, games, services, tray, windows};

const ALL_BUT_MEDIA: [BackupPart; 8] = [
    BackupPart::Settings,
    BackupPart::Looks,
    BackupPart::Notes,
    BackupPart::Lists,
    BackupPart::Snippets,
    BackupPart::Boards,
    BackupPart::Widgets,
    BackupPart::Workspaces,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Create,
    Import,
}

/// The backup that is being made or read.
#[derive(Default)]
pub struct BackupJob {
    /// The file the user has chosen for an import. Locked for as long as it is read.
    open: Arc<Mutex<Option<Opened>>>,
    /// Stops what is running.
    cancel: Arc<AtomicBool>,
    running: Option<Kind>,
}

/// Held while a job runs, so there is never a second one.
struct Turn {
    app: AppHandle,
    cancel: Arc<AtomicBool>,
}

impl Turn {
    fn take(app: &AppHandle, kind: Kind) -> Result<Self> {
        let state = app.state::<AppState>();
        let mut job = lock(&state.backup);
        if job.running.is_some() {
            return Err(AppError::msg("another backup is running"));
        }
        job.running = Some(kind);
        // A new one, because a late click on cancel belongs to the job before.
        job.cancel = Arc::default();
        Ok(Self {
            app: app.clone(),
            cancel: job.cancel.clone(),
        })
    }

    /// Does a step that can be watched and stopped.
    fn run<T>(&self, step: impl FnOnce(&Job) -> noble_backup::Result<T>) -> Result<T> {
        let last: Cell<Option<(BackupProgress, Instant)>> = Cell::new(None);
        let progress = |now: BackupProgress| {
            let is_news = last.get().is_none_or(|(before, at)| {
                before.stage != now.stage || now.done == now.total || at.elapsed() >= Duration::from_millis(100)
            });
            if is_news {
                last.set(Some((now, Instant::now())));
                let _ = self.app.emit_to(windows::HUB, "backup:progress", now);
            }
        };
        Ok(step(&Job {
            cancel: &self.cancel,
            progress: &progress,
        })?)
    }

    fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        lock(&self.app.state::<AppState>().backup).running = None;
    }
}

fn open_file(app: &AppHandle) -> Arc<Mutex<Option<Opened>>> {
    lock(&app.state::<AppState>().backup).open.clone()
}

/// A backup is being written.
pub fn is_writing(app: &AppHandle) -> bool {
    lock(&app.state::<AppState>().backup).running == Some(Kind::Create)
}

fn cancel(app: &AppHandle, only: Option<Kind>) {
    let state = app.state::<AppState>();
    let job = lock(&state.backup);
    if only.is_none() || job.running == only {
        job.cancel.store(true, Ordering::Relaxed);
    }
}

/// Stops what is running when the app ends and waits a moment for it, so that no half file is left.
pub fn stop(app: &AppHandle) {
    cancel(app, None);
    for _ in 0..20 {
        if lock(&app.state::<AppState>().backup).running.is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Tells `noble_backup` about this PC. Also works before there is an [`AppState`].
fn with_here<T>(app: &AppHandle, work: impl FnOnce(&Here) -> T) -> T {
    let known = [
        ("home", folders::path(Folder::Home).ok()),
        ("appdata", folders::path(Folder::RoamingAppData).ok()),
        ("localappdata", folders::path(Folder::LocalAppData).ok()),
        ("programdata", folders::path(Folder::ProgramData).ok()),
        ("programs", variable("ProgramFiles")),
        ("programs86", variable("ProgramFiles(x86)")),
        ("windows", variable("SystemRoot")),
    ];
    let folders: Vec<(&'static str, PathBuf)> = known.into_iter().filter_map(|(name, path)| Some((name, path?))).collect();
    work(&Here {
        folders: &folders,
        // Not `monitors()`, which needs the settings.
        monitors: windows::system_monitors(app).len(),
        exists: &Path::exists,
        now_ms: now_ms(),
        now_local: now_wall(),
    })
}

fn variable(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

/// Extension of a picture, by its content.
fn probe(bytes: &[u8]) -> Option<&'static str> {
    noble_image::probe(bytes).ok().map(|info| info.extension)
}

/// Finishes an import of the run before. Has to come before [`AppState`], which opens the files. After an
/// error the files are a mix of both states, so the app must not start. Nothing is lost, and the next start
/// goes on.
pub fn finish_import(app: &AppHandle, data: &Path) -> Result<Option<BackupResult>> {
    let started = Instant::now();
    let finished = with_here(app, |here| noble_backup::finish(data, here)).inspect_err(|error| {
        log!("the import could not be finished: {error}");
        let text = if tray::is_german(&Settings::default()) {
            "Eine Sicherung ließ sich nicht zu Ende einspielen. Deine Daten sind noch da. Starte den PC neu und öffne NobleDesktop dann noch einmal."
        } else {
            "A backup could not be imported to the end. Your data is still there. Restart the PC and then open NobleDesktop again."
        };
        noble_win::alert::show("NobleDesktop", text);
    })?;
    let Some(finished) = finished else { return Ok(None) };
    if let Some(problem) = finished.problem {
        log!("import: {problem}");
    }
    let result = finished.result;
    let parts: Vec<String> = result.parts.iter().map(|part| format!("{:?} {}", part.id, part.items)).collect();
    let notes: Vec<String> = result.notes.iter().map(|note| format!("{:?} {}", note.id, note.count)).collect();
    log!(
        "import: done {}, undone {}, again {}, {} ms, parts [{}], notes [{}]",
        result.ok,
        result.undone,
        result.pending,
        started.elapsed().as_millis(),
        parts.join(", "),
        notes.join(", ")
    );
    Ok(Some(result))
}

/// Copies of everything that is only in memory, one short lock after the other.
fn source(app: &AppHandle) -> Source {
    fn copy<T: Item>(list: &Mutex<Collection<T>>) -> Vec<T> {
        lock(list).list().to_vec()
    }
    let state = app.state::<AppState>();
    let looks = lock(&state.looks).list();
    let rewards = lock(&state.rewards).clone();
    Source {
        version: env!("CARGO_PKG_VERSION"),
        settings: games::profile::own_settings(app),
        looks: looks.into_iter().filter(|look| !look.builtin).collect(),
        notes: copy(&state.items.notes),
        tasks: copy(&state.items.tasks),
        habits: copy(&state.items.habits),
        reminders: copy(&state.items.reminders),
        reading: copy(&state.items.reading),
        rewards,
        snippets: copy(&state.items.snippets),
        workspaces: copy(&state.workspaces),
        calendars: calendar::list(app).len() as u32,
        data: state.paths.data.clone(),
    }
}

/// `backup.json`.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Record {
    last_at: i64,
}

fn record_file(app: &AppHandle) -> PathBuf {
    app.state::<AppState>().paths.data.join("backup.json")
}

/// Numbers from memory and sizes of files, so it is quick enough for opening a page.
#[tauri::command]
pub async fn backup_state(app: AppHandle) -> Result<BackupState> {
    blocking(move || {
        let record: Option<Record> = read_json(&record_file(&app))?;
        let state = app.state::<AppState>();
        let result = lock(&state.imported).clone();
        Ok(BackupState {
            parts: noble_backup::parts(&source(&app)),
            last_at: record.unwrap_or_default().last_at,
            undo: noble_backup::undo_info(&state.paths.data),
            result,
        })
    })
    .await
}

/// `--backup <file>` of the command line: every part but the media, without a question and without the hub.
/// Writes `<name>.part` first, so an existing file is only replaced by a complete one. The companion says
/// how it went, and an error also goes into the log without the path.
pub fn to_file(app: &AppHandle, path: &Path) -> Result<()> {
    let saved = Turn::take(app, Kind::Create).and_then(|turn| save(&turn, path, &ALL_BUT_MEDIA));
    say_saved(app, saved.is_ok());
    saved.map(|_| ())
}

fn say_saved(app: &AppHandle, worked: bool) {
    let german = tray::is_german(&app.state::<AppState>().settings());
    let text = match (worked, german) {
        (true, true) => "Die Sicherung ist gespeichert.",
        (true, false) => "The backup is saved.",
        (false, true) => "Die Sicherung hat nicht geklappt.",
        (false, false) => "The backup did not work.",
    };
    services::say(app, text.into());
}

/// Returns the size and what is not in the file.
fn save(turn: &Turn, path: &Path, parts: &[BackupPart]) -> Result<(u64, Vec<BackupNote>)> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".part");
    let temp = PathBuf::from(temp);
    let source = source(&turn.app);
    let write = || -> Result<_> {
        let file = File::create(&temp)?;
        let left_out = with_here(&turn.app, |here| {
            turn.run(|job| noble_backup::write(file, &source, here, parts, job))
        })?;
        let bytes = fs::metadata(&temp)?.len();
        noble_backup::rename(&temp, path)?;
        Ok((bytes, left_out))
    };
    let saved = write().inspect_err(|_| {
        // The error that led here matters more.
        let _ = fs::remove_file(&temp);
    })?;
    if let Err(error) = write_json(&record_file(&turn.app), &Record { last_at: now_ms() }) {
        log!("the time of the backup was not saved: {error}");
    }
    Ok(saved)
}

/// Asks for a place and writes `<name>.part` first. `None` when the dialog is closed. Errors:
/// `choose at least one part`, `the backup is too large`, `another backup is running`, `cancelled`.
#[tauri::command]
pub async fn backup_create(app: AppHandle, window: WebviewWindow, parts: Vec<BackupPart>) -> Result<Option<BackupCreated>> {
    only_hub(&window)?;
    blocking(move || {
        if parts.is_empty() {
            return Err(BackupError::NoParts.into());
        }
        let turn = Turn::take(&app, Kind::Create)?;
        let dialog = app
            .dialog()
            .file()
            // Nothing else can be clicked in the hub meanwhile.
            .set_parent(&window)
            .add_filter("NobleDesktop", &[EXTENSION])
            .set_file_name(format!("NobleDesktop {}.{EXTENSION}", now_wall().date()));
        let Some(path) = dialog.blocking_save_file().and_then(|path| path.into_path().ok()) else {
            return Ok(None);
        };
        let saved = save(&turn, &path, &parts);
        // A backup goes on when the user closes the hub, and then nobody else tells how it went.
        if app.get_webview_window(windows::HUB).is_none() && !turn.is_cancelled() {
            say_saved(&app, saved.is_ok());
        }
        let (bytes, left_out) = saved?;
        Ok(Some(BackupCreated {
            path: path.display().to_string(),
            bytes,
            left_out,
        }))
    })
    .await
}

/// Asks for a file, checks it and keeps it open. `None` when the dialog is closed. Errors: `this is not a
/// backup of NobleDesktop`, `the backup comes from a newer version`, `the backup is damaged`, `cancelled`.
#[tauri::command]
pub async fn backup_open(app: AppHandle, window: WebviewWindow) -> Result<Option<BackupPreview>> {
    only_hub(&window)?;
    blocking(move || {
        let turn = Turn::take(&app, Kind::Import)?;
        let open = open_file(&app);
        *lock(&open) = None;
        // Nobody can start the import any more, and the app must not restart behind the back of the user.
        let closed = app.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                cancel(&closed, Some(Kind::Import));
                let open = open_file(&closed);
                // Waits for a job that has the file, which must not happen on the main thread.
                std::thread::spawn(move || *lock(&open) = None);
            }
        });
        let dialog = app.dialog().file().set_parent(&window).add_filter("NobleDesktop", &[EXTENSION]);
        let Some(path) = dialog.blocking_pick_file().and_then(|path| path.into_path().ok()) else {
            return Ok(None);
        };
        let mut opened = Opened::open(File::open(path)?)?;
        let mut settings = app.state::<AppState>().settings();
        // Widgets are named in the language of the user.
        settings.language = if tray::is_german(&settings) { Language::De } else { Language::En };
        let preview = with_here(&app, |here| turn.run(|job| opened.preview(here, &settings, &probe, job)))?;
        let mut open = lock(&open);
        if turn.is_cancelled() {
            return Err(BackupError::Cancelled.into());
        }
        *open = Some(opened);
        Ok(Some(preview))
    })
    .await
}

/// Unpacks parts of the open file next to the data and calls [`app::restart_after`]. Unpacking comes first,
/// because it may take minutes that the hub has to show. After an error nothing has changed, also when the
/// hub stays open. Errors: `no backup is open`, `choose at least one part`, `a recording is running`,
/// `the hub has unsaved work`, `the backup is damaged`, `cancelled`.
#[tauri::command]
pub async fn backup_import(app: AppHandle, window: WebviewWindow, parts: Vec<BackupPart>, mode: ImportMode) -> Result<()> {
    only_hub(&window)?;
    blocking(move || {
        let turn = Turn::take(&app, Kind::Import)?;
        let state = app.state::<AppState>();
        let data = &state.paths.data;
        {
            let open = open_file(&app);
            let mut open = lock(&open);
            let opened = open.as_mut().ok_or_else(|| AppError::msg("no backup is open"))?;
            app::nothing_runs(&app)?;
            turn.run(|job| opened.stage(data, &parts, mode, &probe, job))?;
        }
        let restarted = if turn.is_cancelled() {
            Err(BackupError::Cancelled.into())
        } else {
            app::restart_after(&app, || Ok(()))
        };
        restarted.inspect_err(|_| {
            if let Err(error) = noble_backup::forget(data) {
                log!("the prepared import could not be deleted: {error}");
            }
        })
    })
    .await
}

/// Forgets the open file and an import that waits for the next start.
#[tauri::command]
pub async fn backup_close(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    blocking(move || {
        let Ok(_turn) = Turn::take(&app, Kind::Import) else {
            cancel(&app, Some(Kind::Import));
            return Ok(());
        };
        *lock(&open_file(&app)) = None;
        let state = app.state::<AppState>();
        noble_backup::forget(&state.paths.data)?;
        lock(&state.imported).take_if(|result| result.pending);
        Ok(())
    })
    .await
}

/// Stops what is running. No error when nothing is.
#[tauri::command]
pub async fn backup_cancel(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    cancel(&app, None);
    Ok(())
}

/// Goes back to the state before the last import and starts the app again. Errors: `there is nothing to
/// undo`, `a recording is running`, `the hub has unsaved work`.
#[tauri::command]
pub async fn backup_undo(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    blocking(move || {
        let _turn = Turn::take(&app, Kind::Import)?;
        let data = app.state::<AppState>().paths.data.clone();
        if noble_backup::undo_info(&data).is_none() {
            return Err(AppError::msg("there is nothing to undo"));
        }
        app::restart_after(&app, || Ok(noble_backup::plan_undo(&data)?))
    })
    .await
}

/// Deletes the state before the last import.
#[tauri::command]
pub async fn backup_undo_delete(app: AppHandle, window: WebviewWindow) -> Result<()> {
    only_hub(&window)?;
    blocking(move || {
        let _turn = Turn::take(&app, Kind::Import)?;
        Ok(noble_backup::drop_undo(&app.state::<AppState>().paths.data)?)
    })
    .await
}
