//! The list of downloads. Each one runs in a thread of its own, also while the hub is closed.
//! Without downloads nothing happens here.

mod run;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use noble_core::downloads::{
    check_url, clean_title, Download, DownloadInfo, DownloadQuality, DownloadStatus, DownloadTools, Order, Queue, Speed, Unfinished,
};
use noble_core::model::{ModuleId, Settings};
use noble_core::store::{new_id, read_json, renew_backup, write_json};
use noble_win::folders::{path, Folder};
use noble_win::tools::{has_winget, show_in_console, winget_install, Group};
use tauri::{AppHandle, Emitter, Listener, Manager};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::services::notify_private;
use crate::state::{lock, now_ms, AppState};
use crate::windows::{enabled, is_focused, HUB};
use run::{fetch, has_ffmpeg, probe, remove_leftovers, Failure, Programs, Step, Task};

/// Pause between two reports of progress.
const REPORT: Duration = Duration::from_millis(250);

struct Job {
    order: Order,
    folder: PathBuf,
    group: Arc<Group>,
}

static QUEUE: Mutex<Queue<Job>> = Mutex::new(Queue::new());
/// What the file of the unfinished downloads holds.
static SAVED: Mutex<Vec<Unfinished>> = Mutex::new(Vec::new());
/// Threads that still have a folder with an unfinished file.
static WORKING: AtomicUsize = AtomicUsize::new(0);
/// The link that is looked at right now. Only the last one matters.
static LOOKING: Mutex<Option<Arc<Group>>> = Mutex::new(None);

pub fn start(app: &AppHandle) {
    let started_at = SystemTime::now();
    let handle = app.clone();
    app.listen_any("settings", move |_| {
        if !is_on(&handle.state::<AppState>().settings()) {
            if let Some(looking) = lock(&LOOKING).take() {
                looking.end();
            }
            stop(&handle, None);
        }
    });
    let mut folders = restore(app);
    folders.extend(folder(&app.state::<AppState>().settings()).ok());
    folders.push(std::env::temp_dir());
    std::thread::spawn(move || {
        for folder in folders {
            remove_leftovers(&folder, started_at);
        }
    });
}

/// Stops everything because the app ends. The next start shows it in the list again.
pub fn leave(app: &AppHandle, limit: Duration) {
    let groups: Vec<_> = lock(&QUEUE).interrupt().into_iter().map(|job| job.group.clone()).collect();
    save(app);
    for group in &groups {
        group.end();
    }
    // Each thread removes its folder.
    let deadline = Instant::now() + limit;
    while WORKING.load(Ordering::Relaxed) > 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn unfinished_file(app: &AppHandle) -> PathBuf {
    app.state::<AppState>().paths.data.join("downloads.json")
}

/// Puts what the last run did not finish into the list and returns the folders it was working in.
fn restore(app: &AppHandle) -> Vec<PathBuf> {
    let list: Vec<Unfinished> = match read_json(&unfinished_file(app)) {
        Ok(list) => list.unwrap_or_default(),
        Err(error) => {
            log!("downloads: {error}");
            return vec![];
        }
    };
    let folders = list.iter().map(|old| old.folder.clone()).collect();
    lock(&SAVED).clone_from(&list);
    for old in list {
        // It never runs, another attempt is a new download.
        let job = Group::new().map(|group| Job {
            order: Order::default(),
            folder: old.folder.clone(),
            group: Arc::new(group),
        });
        match job {
            Ok(job) => lock(&QUEUE).restore(old, job),
            Err(error) => log!("downloads: {error}"),
        }
    }
    folders
}

/// Remembers the unfinished downloads, because the app can end at any time.
fn save(app: &AppHandle) {
    // Held until the file is written, so that an older list never comes last.
    let mut saved = lock(&SAVED);
    let now = lock(&QUEUE).unfinished(|job| job.folder.clone());
    if *saved == now {
        return;
    }
    let file = unfinished_file(app);
    if let Err(error) = write_json(&file, &now) {
        log!("downloads: {error}");
        return;
    }
    // The backup must not remember links the user has removed.
    renew_backup(&file);
    *saved = now;
}

fn is_on(settings: &Settings) -> bool {
    enabled(settings, ModuleId::Downloads)
}

fn folder(settings: &Settings) -> Result<PathBuf> {
    Ok(match settings.downloads.folder.as_str() {
        "" => path(Folder::Videos)?.join("NobleDesktop"),
        chosen => chosen.into(),
    })
}

fn code(problem: impl Into<String>) -> AppError {
    AppError::msg(problem)
}

pub fn tools() -> Result<DownloadTools> {
    let version = match Programs::ready() {
        Ok(programs) => programs.tools.version,
        Err(problem) if problem == "tool" => String::new(),
        Err(problem) => return Err(code(problem)),
    };
    Ok(DownloadTools {
        ytdlp: version,
        ffmpeg: has_ffmpeg(),
        winget: has_winget(),
    })
}

/// Installs what is missing. With everything in place it looks for a newer yt-dlp. Returns when
/// the user has closed the console window.
pub fn install() -> Result<()> {
    /// Brings ffmpeg along.
    const YTDLP: &str = "yt-dlp.yt-dlp";
    const FFMPEG: &str = "yt-dlp.FFmpeg";
    static RUNNING: Mutex<()> = Mutex::new(());
    let Ok(_running) = RUNNING.try_lock() else {
        return Err(code("installing"));
    };
    let ytdlp = Programs::find().map(|programs| programs.ytdlp);
    let has_ffmpeg = has_ffmpeg();
    // Other package managers and a copy from the web page know how to update themselves.
    let is_from_winget = |path: &Path| path.to_string_lossy().to_lowercase().contains(r"\winget\");
    if let Some(ytdlp) = ytdlp.as_deref().filter(|path| has_ffmpeg && !is_from_winget(path)) {
        return Ok(show_in_console(ytdlp, "--update")?);
    }
    if !has_winget() {
        return Err(code("winget"));
    }
    let package = if ytdlp.is_some() && !has_ffmpeg { FFMPEG } else { YTDLP };
    Ok(winget_install(package)?)
}

pub fn look_at(app: &AppHandle, url: &str) -> Result<DownloadInfo> {
    if !is_on(&app.state::<AppState>().settings()) {
        return Err(code("off"));
    }
    let url = check_url(url).ok_or_else(|| code("link"))?;
    let group = Arc::new(Group::new()?);
    if let Some(before) = lock(&LOOKING).replace(group.clone()) {
        before.end();
    }
    Programs::ready().and_then(|programs| probe(&programs, &group, url)).map_err(code)
}

pub fn add(app: &AppHandle, info: DownloadInfo, quality: DownloadQuality) -> Result<Download> {
    let settings = app.state::<AppState>().settings();
    if !is_on(&settings) {
        return Err(code("off"));
    }
    let url = check_url(&info.url).ok_or_else(|| code("link"))?.to_owned();
    if info.live {
        return Err(code("live"));
    }
    if Programs::find().is_none() {
        return Err(code("tool"));
    }
    let job = Job {
        order: Order {
            url: url.clone(),
            quality,
            compatible: settings.downloads.compatible,
        },
        folder: folder(&settings)?,
        group: Arc::new(Group::new()?),
    };
    let download = Download {
        id: new_id(),
        title: Some(clean_title(&info.title))
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| url.clone()),
        url,
        quality,
        started_at: now_ms(),
        ..Default::default()
    };
    let download = lock(&QUEUE).add(download, job);
    start_waiting(app);
    tell(app, true);
    Ok(download)
}

/// Cancels one download, or all of them.
pub fn stop(app: &AppHandle, id: Option<&str>) {
    let groups: Vec<_> = lock(&QUEUE).cancel(id).into_iter().map(|job| job.group.clone()).collect();
    for group in &groups {
        group.end();
    }
    if !groups.is_empty() {
        tell(app, true);
        start_waiting(app);
    }
}

pub fn list() -> Vec<Download> {
    lock(&QUEUE).list()
}

pub fn clear(app: &AppHandle) {
    lock(&QUEUE).clear();
    tell(app, true);
}

/// Sends the list to the windows. Progress alone is held back when the last report is recent.
fn tell(app: &AppHandle, is_important: bool) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if is_important {
        save(app);
    }
    // Held until the event is on its way, so that an older list never arrives last.
    let mut last = lock(&LAST);
    if !is_important && last.is_some_and(|at| at.elapsed() < REPORT) {
        return;
    }
    let _ = app.emit("downloads", list());
    *last = Some(Instant::now());
}

fn start_waiting(app: &AppHandle) {
    loop {
        let next = lock(&QUEUE)
            .start_next()
            .map(|(download, job)| (download, job.order.clone(), job.folder.clone(), job.group.clone()));
        let Some((download, order, folder, group)) = next else { return };
        let (app, id) = (app.clone(), download.id.clone());
        let work = move || {
            let task = Task {
                id: &download.id,
                title: &download.title,
                order: &order,
                folder: &folder,
                group: &group,
            };
            run_one(&app, &task);
            WORKING.fetch_sub(1, Ordering::Relaxed);
            start_waiting(&app);
            tell(&app, true);
        };
        WORKING.fetch_add(1, Ordering::Relaxed);
        if std::thread::Builder::new().name("download".into()).spawn(work).is_err() {
            WORKING.fetch_sub(1, Ordering::Relaxed);
            lock(&QUEUE).update(&id, |d| fail(d, "broken".into()));
        }
    }
}

fn run_one(app: &AppHandle, task: &Task) {
    let mut state = DownloadStatus::Running;
    let result = Programs::ready().map_err(Failure::from).and_then(|programs| {
        fetch(&programs, task, |step| {
            let (now, speed) = match step {
                Step::Load(speed) => (DownloadStatus::Running, speed),
                Step::Convert(speed) => (DownloadStatus::Converting, speed),
            };
            lock(&QUEUE).update(task.id, |download| show(download, now, speed));
            tell(app, std::mem::replace(&mut state, now) != now);
        })
    });
    let is_done = result.is_ok();
    let file = match &result {
        Ok(path) => Some(path.clone()),
        Err(failure) => failure.kept.clone(),
    };
    let was_wanted = lock(&QUEUE).update(task.id, |download| {
        download.path = file.as_ref().map(|path| path.display().to_string()).unwrap_or_default();
        match result {
            Ok(_) => show(
                download,
                DownloadStatus::Done,
                Speed {
                    progress: 1.0,
                    ..Default::default()
                },
            ),
            Err(failure) => fail(download, failure.problem),
        }
    });
    if was_wanted {
        tell_outside(app, task.title, is_done);
    } else if let Some(file) = file {
        // Cancelled at the last moment.
        let _ = std::fs::remove_file(file);
    }
}

fn show(download: &mut Download, state: DownloadStatus, speed: Speed) {
    download.state = state;
    download.progress = speed.progress;
    download.bytes_per_sec = speed.bytes_per_sec;
    download.eta_sec = speed.eta_sec;
}

fn fail(download: &mut Download, problem: String) {
    show(download, DownloadStatus::Failed, Speed::default());
    download.error = problem;
}

/// Tells everybody who is not looking at the hub that a download is over. The hub does it by itself.
fn tell_outside(app: &AppHandle, title: &str, is_done: bool) {
    if app.get_webview_window(HUB).is_some_and(|hub| is_focused(&hub)) {
        return;
    }
    let german = crate::tray::is_german(&app.state::<AppState>().settings());
    let heading = match (is_done, german) {
        (true, true) => "Download fertig",
        (true, false) => "Download finished",
        (false, true) => "Download hat nicht geklappt",
        (false, false) => "Download did not work",
    };
    let neutral = if is_done {
        ("Ein Download ist fertig", "A download is finished")
    } else {
        ("Ein Download hat nicht geklappt", "A download did not work")
    };
    notify_private(app, heading, title, neutral, false);
}
