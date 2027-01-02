//! Start and end of the app.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, SystemTime};

use noble_core::model::Settings;
use tauri::{AppHandle, Manager, RunEvent, Window, WindowEvent};

use crate::cli::{self, Request};
use crate::commands::backup;
use crate::error::{AppError, Result};
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, AppState};
use crate::worker::Worker;
use crate::{
    actions, commands, crashes, discreet, downloads, games, gone, guests, hotkeys, media, messages, screenshot, services, sync, tray,
    update, windows, worker,
};

pub const IDENTIFIER: &str = "io.github.onenoblesoul.nobledesktop";

/// Folder for settings and data. Also needed without a running app, so it is not taken from Tauri.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("NOBLEDESKTOP_DATA").filter(|_| cfg!(debug_assertions)) {
        return dir.into();
    }
    let base = noble_win::folders::path(noble_win::folders::Folder::RoamingAppData)
        .ok()
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| std::env::home_dir().map(|home| home.join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join(if cfg!(windows) { "NobleDesktop" } else { IDENTIFIER })
}

/// Ends the app when it is running and waits until it has cleaned up. False when it does not react.
pub fn end_running() -> bool {
    noble_win::instance::end_running(IDENTIFIER, Duration::from_secs(10))
}

pub fn run(request: Request) -> tauri::Result<()> {
    let first = request.clone();
    let mut app = tauri::Builder::default()
        // Has to be the first plugin: a second process ends inside of it.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            match cli::parse(args.get(1..).unwrap_or_default()) {
                Ok(request) => actions::run(app, request),
                Err(error) => log!("{error}"),
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .register_asynchronous_uri_scheme_protocol(media::SCHEME, media::serve)
        .register_asynchronous_uri_scheme_protocol(guests::SCHEME, guests::serve)
        .invoke_handler(commands::handler())
        .setup(move |app| {
            if first == Request::Quit {
                // Nothing was running, so there is nothing to end.
                std::process::exit(0);
            }
            setup(app.handle(), first)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == windows::HUB {
                    close_soon(window);
                } else if windows::is_shot(window.label()) && !screenshot::closes(window) {
                    api.prevent_close();
                }
            }
            if matches!(event, WindowEvent::Destroyed) {
                let state = window.state::<AppState>();
                lock(&state.hits).remove(window.label());
                lock(&state.titles).remove(window.label());
                screenshot::closed(window.app_handle(), window.label());
                crate::companion::set_ready(window.app_handle(), window.label(), false);
                if window.label() == windows::HUB {
                    // It may have closed in the middle of recording a hotkey.
                    hotkeys::register(window.app_handle(), &state.settings());
                }
            }
        })
        .build(tauri::generate_context!())?;
    app.wry_plugin(gone::Cleaner);
    app.run(|app, event| match event {
        // The app lives in the notification area, also without any window.
        RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
        // Also reached when Windows signs out or shuts down.
        RunEvent::Exit => leave(app),
        _ => {}
    });
    Ok(())
}

/// Goes up whenever the hub is asked to close, and whenever it answers that it stays.
static CLOSING: AtomicU32 = AtomicU32::new(0);
/// The hub has answered that it stays.
static STAYS: AtomicBool = AtomicBool::new(false);

/// The hub saves its open texts and then closes itself within two seconds, or answers with
/// [`hub_stays`]. A page that has crashed cannot do either, so this makes sure that the window goes away.
fn close_soon(window: &Window) {
    let number = CLOSING.fetch_add(1, Ordering::Relaxed) + 1;
    let app = window.app_handle().clone();
    let handle = |app: &AppHandle| app.get_webview_window(windows::HUB).map(|w| (windows::handle(&w), w));
    let Some((asked, _)) = handle(&app) else { return };
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        if CLOSING.load(Ordering::Relaxed) != number {
            return;
        }
        // Another handle means that the user has opened the hub again.
        if let Some((_, window)) = handle(&app).filter(|(now, _)| *now != 0 && *now == asked) {
            log!("the hub did not close by itself");
            let _ = window.destroy();
        }
    });
}

/// The hub asks the user something before it closes, so it has to be visible.
pub fn hub_stays(app: &AppHandle) {
    CLOSING.fetch_add(1, Ordering::Relaxed);
    STAYS.store(true, Ordering::Relaxed);
    windows::open_hub(app, None, None);
}

fn setup(app: &AppHandle, request: Request) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let data = data_dir();
    std::fs::create_dir_all(&data)?;
    crate::log::open(&data);
    crate::log::catch_panics();
    log!(
        "NobleDesktop {} starts on Windows build {}",
        env!("CARGO_PKG_VERSION"),
        noble_win::system::os_build()
    );
    crashes::begin(&data);
    // An import exchanges the files below, so it has to come before anything opens one of them.
    let imported = backup::finish_import(app, &data)?;
    let was_imported = imported.is_some();
    let opened = AppState::open(&data)?;
    *lock(&opened.imported) = imported;
    update::cleanup(&opened.paths);
    app.manage(opened);
    app.manage(Worker::start(app.clone()));
    let state = app.state::<AppState>();
    // Left over from a crash: these belong to a running session only.
    for change in [Change::PowerPlan, Change::Taskbar, Change::NightLight] {
        if let Err(error) = restore::undo(&state.journal, change) {
            log!("{}: {error}", change.id());
        }
    }
    games::volumes::settle(&state.journal);
    games::profile::settle(app, was_imported);
    sync::adopt_autostart(&state);
    let settings = state.settings();
    // Before the first window, which others could see otherwise.
    discreet::adopt(app);
    tray::create(app)?;
    sync::apply(app, None, &settings);
    services::start(app);
    messages::delete_marked(app);
    tauri::async_runtime::spawn_blocking(move || noble_backup::tidy(&data, SystemTime::now()));
    let handle = app.clone();
    // The installer waits for this, so there is no time to ask the user.
    noble_win::instance::announce(IDENTIFIER, move || {
        close_hub(&handle);
        handle.exit(0);
    });
    if was_imported {
        // The app was started again with the request from before the import, which is done already.
        windows::open_hub(app, Some("settings".into()), Some("restore".into()));
    } else if !starts_hidden(&request, &settings) {
        actions::run(app, request);
    }
    Ok(())
}

/// Whether the start shows no window of its own accord.
fn starts_hidden(request: &Request, settings: &Settings) -> bool {
    match request {
        Request::Autostart => true,
        Request::Open(None) => settings.onboarded && settings.startup.start_hidden,
        _ => false,
    }
}

/// Ends the app as soon as the hub has saved its open work. When something would be lost, the hub or the
/// editor with the picture asks the user instead and the app goes on.
pub fn quit(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        // First, because the hub would be gone when the editor says no.
        if !screenshot::has_unsaved(&app) && close_hub(&app) {
            app.exit(0);
        }
    });
}

/// Whether something runs that would be lost when the app ends. Errors: `a recording is running`, `another
/// backup is running`, `a picture is not saved`.
pub fn nothing_runs(app: &AppHandle) -> Result<()> {
    if !lock(&app.state::<AppState>().recordings).is_empty() {
        return Err(AppError::msg("a recording is running"));
    }
    if backup::is_writing(app) {
        return Err(AppError::msg("another backup is running"));
    }
    if lock(&app.state::<AppState>().shots).values().any(|shot| shot.unsaved) {
        return Err(AppError::msg("a picture is not saved"));
    }
    Ok(())
}

/// Makes sure that nothing gets lost when the app ends now. Closes the hub. Errors: those of
/// [`nothing_runs`], `the hub has unsaved work`.
pub fn ready_to_restart(app: &AppHandle) -> Result<()> {
    nothing_runs(app)?;
    if !close_hub(app) {
        return Err(AppError::msg("the hub has unsaved work"));
    }
    Ok(())
}

/// Does the last thing before the app ends, for example starting a setup, once the hub has closed. Errors
/// are those of [`ready_to_restart`] and of `step`. When `step` fails, nobody is left to show the error, so
/// the companion tells about it and the hub opens again. Must not run on the main thread.
pub fn close_for(app: &AppHandle, step: impl FnOnce() -> Result<()>) -> Result<()> {
    ready_to_restart(app)?;
    step().inspect_err(|error| {
        log!("not restarted: {error}");
        let text = if tray::is_german(&app.state::<AppState>().settings()) {
            "Das hat nicht geklappt. Es bleibt alles, wie es war."
        } else {
            "That did not work. Everything stays as it was."
        };
        services::say(app, text.into());
        windows::open_hub(app, None, None);
    })
}

/// Starts the app again after [`close_for`].
pub fn restart_after(app: &AppHandle, step: impl FnOnce() -> Result<()>) -> Result<()> {
    close_for(app, step)?;
    app.request_restart();
    Ok(())
}

/// Closes the hub like its button does. Returns false when it stays because of [`hub_stays`].
fn close_hub(app: &AppHandle) -> bool {
    let Some(hub) = app.get_webview_window(windows::HUB) else {
        return true;
    };
    let (closed, wait) = channel();
    hub.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let _ = closed.send(());
        }
    });
    STAYS.store(false, Ordering::Relaxed);
    // The page takes two seconds at most.
    let is_closed = hub.close().is_ok() && wait.recv_timeout(Duration::from_millis(2500)).is_ok();
    is_closed || !STAYS.load(Ordering::Relaxed)
}

/// Gives back what only makes sense while the app runs. Pointer and autostart stay.
fn leave(app: &AppHandle) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    backup::stop(app);
    games::profile::leave(app);
    worker::finish(app, Duration::from_secs(3));
    let state = app.state::<AppState>();
    for (_, dock) in app.webview_windows().iter().filter(|(label, _)| windows::is_dock(label)) {
        noble_win::taskbar::appbar_unregister(windows::handle(dock));
    }
    for change in [Change::Taskbar, Change::DesktopIcons, Change::PowerPlan, Change::NightLight] {
        if let Err(error) = restore::undo(&state.journal, change) {
            log!("{}: {error}", change.id());
        }
    }
    crate::mute::settle(&state.journal);
    games::volumes::settle(&state.journal);
    for (label, window) in app.webview_windows() {
        windows::uncover(&label, &window);
    }
    state.save_focus();
    if let Err(error) = state.save_clips() {
        log!("clipboard: {error}");
    }
    log!("NobleDesktop ends");
    crashes::end(&state.paths.data);
    // Last, because Windows waits only a few seconds when it shuts down.
    downloads::leave(app, Duration::from_secs(2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_start_can_be_hidden() {
        let mut settings = Settings::default();
        settings.startup.start_hidden = true;
        assert!(!starts_hidden(&Request::Open(None), &settings), "the introduction comes first");
        settings.onboarded = true;
        assert!(starts_hidden(&Request::Open(None), &settings));
        assert!(!starts_hidden(&Request::Open(Some("about".into())), &settings));
        assert!(!starts_hidden(&Request::NextLook, &settings));
        settings.startup.start_hidden = false;
        assert!(!starts_hidden(&Request::Open(None), &settings));
        assert!(starts_hidden(&Request::Autostart, &settings));
    }
}
