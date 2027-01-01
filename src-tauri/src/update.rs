//! New versions: asks GitHub, tells the user, and installs a signed setup when they want that.
//!
//! The key for signatures is `update-key.pub` next to `Cargo.toml`. Without one the app only shows the page.

use std::fs::File;
use std::path::Path;
use std::time::Duration;

use noble_core::store::{read_json, write_json};
use noble_core::update::{self as core, Memory, Release, UpdateState, UpdateStep, Version};
use noble_win::http::{self, HttpError, Reply, Request};
use noble_win::setup::LockedSetup;
use tauri::{AppHandle, Emitter, Manager};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::services::{self, every};
use crate::state::{lock, now_ms, AppState, Paths};
use crate::{app as life, tray, windows};

const KEY: &str = include_str!("../update-key.pub");

const ANSWER_TIME: Duration = Duration::from_secs(30);
/// Enough for the setup on a slow line.
const SETUP_TIME: Duration = Duration::from_secs(30 * 60);

/// What the app knows about new versions.
#[derive(Default)]
pub struct Updates {
    memory: Memory,
    step: UpdateStep,
}

impl Updates {
    /// Reads what the last run has found out. A file that cannot be read only means asking again.
    pub fn open(paths: &Paths) -> Self {
        Self {
            memory: read_json(&paths.update_file()).ok().flatten().unwrap_or_default(),
            step: UpdateStep::Idle,
        }
    }
}

/// Version of this app. Nothing is newer than one that is not made of three numbers, a build for tests.
fn current() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version(u32::MAX, 0, 0))
}

/// Starts the service, which looks every 15 minutes. It waits a minute first, because everything else
/// starts at the same time.
pub fn start(app: &AppHandle) {
    let mut is_first = true;
    every(app, "updates", move |app| {
        if std::mem::take(&mut is_first) {
            return Duration::from_secs(60);
        }
        cleanup_when_idle(app);
        step(app);
        Duration::from_secs(15 * 60)
    });
}

/// One question a day, see `noble_core::update::is_due`, only when the user has finished the introduction
/// and switched it on. Tells about each new version once and rebuilds the menu of the tray. Errors stay in
/// the log.
fn step(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings();
    if !settings.onboarded || !settings.startup.check_updates || cfg!(debug_assertions) {
        return;
    }
    if core::is_due(now_ms(), &lock(&state.updates).memory) {
        let Some(_running) = Running::begin(app, UpdateStep::Checking) else {
            return;
        };
        if let Err(error) = ask(app) {
            log!("updates: {error}");
        }
    }
    announce(app);
}

/// Once for each version, also when the app ended right after it had found out.
fn announce(app: &AppHandle) {
    let state = app.state::<AppState>();
    let version = {
        let updates = lock(&state.updates);
        let version = updates.memory.newer(current()).map(|version| version.to_string());
        version.filter(|version| updates.memory.announced != *version)
    };
    let Some(version) = version else { return };
    let (title, body) = if tray::is_german(&state.settings()) {
        (
            format!("NobleDesktop {version} ist da"),
            "Du findest das Update unter „Über NobleDesktop“.",
        )
    } else {
        (
            format!("NobleDesktop {version} is available"),
            "You find the update under “About NobleDesktop”.",
        )
    };
    remember(&state, |memory| memory.announced = version);
    services::notify(app, &title, body, false);
}

/// Deletes setups of earlier updates. Called before anything else uses the folder.
pub fn cleanup(paths: &Paths) {
    let dir = paths.update_dir();
    match std::fs::remove_dir_all(&dir) {
        Err(error) if dir.exists() => log!("updates: the old setup stays: {error}"),
        _ => {}
    }
}

/// The setup that has started this app can still be running when the app cleans up, and then its file stays.
fn cleanup_when_idle(app: &AppHandle) {
    let state = app.state::<AppState>();
    // Held meanwhile, so that no installation begins in the folder.
    let updates = lock(&state.updates);
    if updates.step == UpdateStep::Idle {
        cleanup(&state.paths);
    }
}

/// What is known already. Never asks the network.
pub fn state(app: &AppHandle) -> UpdateState {
    let state = app.state::<AppState>();
    let updates = lock(&state.updates);
    updates.memory.state(current(), KEY, updates.step)
}

/// Something that goes on and that the UI shows. Only one at a time. It ends when this goes, whatever the
/// reason is.
struct Running(AppHandle);

impl Running {
    /// `None` while something else goes on.
    fn begin(app: &AppHandle, step: UpdateStep) -> Option<Self> {
        let begun = {
            let state = app.state::<AppState>();
            let mut updates = lock(&state.updates);
            let is_idle = updates.step == UpdateStep::Idle;
            if is_idle {
                updates.step = step;
            }
            is_idle
        };
        begun.then(|| {
            tell(app);
            Self(app.clone())
        })
    }

    fn go(&self, step: UpdateStep) {
        lock(&self.0.state::<AppState>().updates).step = step;
        tell(&self.0);
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.go(UpdateStep::Idle);
        tray::rebuild(&self.0);
    }
}

fn tell(app: &AppHandle) {
    if let Err(error) = app.emit("update:state", state(app)) {
        log!("updates: {error}");
    }
}

/// Changes what is known and saves it. Without the file the app would only ask again after the next start.
fn remember(state: &AppState, change: impl FnOnce(&mut Memory)) {
    let mut updates = lock(&state.updates);
    change(&mut updates.memory);
    if let Err(error) = write_json(&state.paths.update_file(), &updates.memory) {
        log!("updates: {error}");
    }
}

/// Asks GitHub now, also when the setting is off. Sends `update:state`. While something is running it
/// only returns the state. Errors: `GitHub cannot be reached`, `no release has been published yet`,
/// `GitHub asks to try again later`.
pub fn check(app: &AppHandle) -> Result<UpdateState> {
    if let Some(_running) = Running::begin(app, UpdateStep::Checking) {
        ask(app)?;
        // The user is looking at the answer.
        remember(&app.state::<AppState>(), |memory| memory.announced = memory.version.clone());
    }
    Ok(state(app))
}

fn ask(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    // Before the question, so that an app that crashes on the answer does not ask again and again.
    remember(&state, |memory| memory.asked_at = now_ms());
    let reply = http::get(&request(
        &core::api_url(),
        "application/vnd.github+json",
        core::MAX_ANSWER,
        ANSWER_TIME,
    ));
    let reply = reply.map_err(|error| not_reached(&error))?;
    let release = read_answer(&reply);
    remember(&state, |memory| {
        let now = now_ms();
        memory.answered_at = now;
        match &release {
            Ok(release) => memory.learn(*release, current(), now),
            // What was there has been taken back.
            Err(_) if matches!(reply.status, 200 | 404) => memory.version.clear(),
            Err(_) => {}
        }
    });
    release.map(|_| ())
}

fn request<'a>(url: &'a str, accept: &'a str, max_bytes: u64, timeout: Duration) -> Request<'a> {
    Request {
        url,
        accept,
        etag: "",
        last_modified: "",
        max_bytes,
        timeout,
        allow_plain: false,
        may_follow: &core::may_follow,
    }
}

fn not_reached(error: &HttpError) -> AppError {
    log!("updates: {error}");
    AppError::msg("GitHub cannot be reached")
}

fn read_answer(reply: &Reply) -> Result<Release> {
    match reply.status {
        200 => Ok(core::read_release(&reply.body)?),
        404 => Err(AppError::msg("no release has been published yet")),
        403 | 429 => Err(AppError::msg("GitHub asks to try again later")),
        status => {
            log!("updates: GitHub answers with {status}");
            Err(AppError::msg("GitHub cannot be reached"))
        }
    }
}

/// Downloads the setup, checks its size and signature through a handle nobody else can write to, and
/// starts it inside of `app::close_for`. Errors: those of [`check`] and of `close_for`, `there is no update
/// to install`, `this update no longer exists`, `the update has no valid signature`, `the update could not
/// be started`.
pub fn install(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    let Some((version, size)) = installable(&lock(&state.updates).memory) else {
        return Err(AppError::msg("there is no update to install"));
    };
    // Known before the download already, which may take minutes.
    life::nothing_runs(app)?;
    let Some(running) = Running::begin(app, UpdateStep::Downloading) else {
        return Ok(());
    };
    let paths = state.paths.clone();
    let result = fetch(&paths, version, size).and_then(|setup| {
        running.go(UpdateStep::Starting);
        let mut child = None;
        // The setup asks this app to end and starts the new one afterwards.
        life::close_for(app, || {
            child = Some(setup.start(&["/P", "/UPDATE", "/R"]).map_err(not_started)?);
            Ok(())
        })?;
        Ok((setup, child))
    });
    let (setup, child) = result.inspect_err(|_| cleanup(&paths))?;
    let app = app.clone();
    std::thread::spawn(move || {
        let status = child.map(|mut child| child.wait());
        // When all goes well, this app has ended long before the setup.
        log!("updates: the setup gave up: {status:?}");
        drop(setup);
        cleanup(&paths);
        drop(running);
        let german = tray::is_german(&app.state::<AppState>().settings());
        let text = if german {
            "Das Update ließ sich nicht installieren. Es bleibt alles, wie es war."
        } else {
            "The update could not be installed. Everything stays as it was."
        };
        services::say(&app, text.into());
        windows::open_hub(&app, Some("about".into()), None);
    });
    Ok(())
}

/// Version and size of the setup, when there is one this app may install.
fn installable(memory: &Memory) -> Option<(Version, u64)> {
    let can_install = memory.state(current(), KEY, UpdateStep::Idle).can_install;
    memory
        .newer(current())
        .filter(|_| can_install)
        .map(|version| (version, memory.size))
}

/// Loads the setup into a new folder and returns it once it is checked.
fn fetch(paths: &Paths, version: Version, size: u64) -> Result<LockedSetup> {
    cleanup(paths);
    let dir = paths.update_dir();
    // Fails when something is left in there. Windows loads libraries from the folder of a program.
    std::fs::create_dir(&dir).map_err(not_started)?;
    let path = dir.join(core::setup_name(version));
    let url = core::setup_url(version);
    let signature = http::get(&request(&format!("{url}.sig"), "", core::MAX_SIGNATURE, ANSWER_TIME));
    let signature = String::from_utf8(loaded(signature)?.body).map_err(|_| unsigned())?;
    let mut file = File::create_new(&path).map_err(not_started)?;
    loaded(http::download(&request(&url, "", size, SETUP_TIME), &mut file))?;
    // Nobody may hold it for writing when it is checked.
    drop(file);
    checked(&path, size, &signature, version, KEY)
}

fn loaded(answer: std::result::Result<Reply, HttpError>) -> Result<Reply> {
    match answer {
        Ok(reply) if reply.status == 404 => Err(AppError::msg("this update no longer exists")),
        Ok(reply) if reply.status == 200 => Ok(reply),
        Ok(reply) => {
            log!("updates: GitHub answers with {}", reply.status);
            Err(AppError::msg(if matches!(reply.status, 403 | 429) {
                "GitHub asks to try again later"
            } else {
                "GitHub cannot be reached"
            }))
        }
        // Larger than announced, so it is another file.
        Err(HttpError::TooLarge) => Err(unsigned()),
        // `ERROR_DISK_FULL`, from writing the file.
        Err(HttpError::Other(112)) => Err(std::io::Error::from_raw_os_error(112).into()),
        Err(error) => Err(not_reached(&error)),
    }
}

/// The file, when it has this size and signature. From then on it cannot change until it is started.
fn checked(path: &Path, size: u64, signature: &str, version: Version, key: &str) -> Result<LockedSetup> {
    let mut setup = LockedSetup::open(path).map_err(not_started)?;
    if setup.size().map_err(not_started)? != size {
        return Err(unsigned());
    }
    core::verify(&mut setup, signature, key, version)?;
    Ok(setup)
}

fn unsigned() -> AppError {
    AppError::msg("the update has no valid signature")
}

fn not_started(error: impl std::fmt::Display) -> AppError {
    log!("updates: {error}");
    AppError::msg("the update could not be started")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text<T>(result: Result<T>) -> String {
        result.err().map(|error| error.to_string()).unwrap_or_default()
    }

    /// A damaged key would silently end all updates.
    #[test]
    fn the_key_is_missing_or_complete() {
        assert!(KEY.trim().is_empty() || core::has_key(KEY));
        assert_ne!(current(), Version(u32::MAX, 0, 0), "the app has a version");
    }

    #[test]
    fn answers_become_readable_errors() {
        let reply = |status, body: &str| Reply {
            status,
            body: body.into(),
            ..Reply::default()
        };
        let good = reply(200, r#"{"tag_name":"v9.8.7","assets":[]}"#);
        assert_eq!(read_answer(&good).unwrap().version, Version(9, 8, 7));
        for (status, body, error) in [
            (200, "<html>Log in to the hotel</html>", "GitHub cannot be reached"),
            (404, "", "no release has been published yet"),
            (403, "", "GitHub asks to try again later"),
            (429, "", "GitHub asks to try again later"),
            (503, "", "GitHub cannot be reached"),
            (302, "", "GitHub cannot be reached"),
        ] {
            assert_eq!(text(read_answer(&reply(status, body))), error, "{status}");
        }

        assert_eq!(text(loaded(Ok(reply(200, "x")))), "");
        for (answer, error) in [
            (Ok(reply(404, "")), "this update no longer exists"),
            (Ok(reply(429, "")), "GitHub asks to try again later"),
            (Ok(reply(500, "")), "GitHub cannot be reached"),
            (Err(HttpError::TooLarge), "the update has no valid signature"),
            (Err(HttpError::Redirect), "GitHub cannot be reached"),
            (Err(HttpError::Offline), "GitHub cannot be reached"),
        ] {
            assert_eq!(text(loaded(answer)), error);
        }
        assert!(text(loaded(Err(HttpError::Other(112)))).ends_with("(os error 112)"));
    }

    #[test]
    fn without_a_key_nothing_is_installed() {
        let memory = Memory {
            version: "999.0.0".into(),
            size: 5,
            signed: true,
            ..Memory::default()
        };
        assert_eq!(installable(&memory).is_some(), core::has_key(KEY));
        for memory in [
            Memory {
                version: "0.0.1".into(),
                ..memory.clone()
            },
            Memory {
                signed: false,
                ..memory.clone()
            },
            Memory { size: 0, ..memory },
            Memory::default(),
        ] {
            assert_eq!(installable(&memory), None, "{memory:?}");
        }
    }

    #[test]
    fn another_file_is_never_started() {
        let path = std::env::temp_dir().join(format!("noble-update-{}.exe", std::process::id()));
        assert_eq!(
            text(checked(&path, 5, "", current(), KEY)),
            "the update could not be started",
            "there is no file"
        );
        std::fs::write(&path, "setup").unwrap();
        for (size, signature) in [(4, ""), (6, ""), (5, ""), (5, "bm90IGEgc2lnbmF0dXJl")] {
            assert_eq!(
                text(checked(&path, size, signature, current(), KEY)),
                "the update has no valid signature"
            );
        }
        std::fs::remove_file(&path).unwrap();
    }
}
