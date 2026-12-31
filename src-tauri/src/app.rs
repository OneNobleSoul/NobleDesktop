//! Start and end of the app.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager, RunEvent, Window, WindowEvent};

use crate::cli::{self, Request};
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, AppState};
use crate::worker::Worker;
use crate::{actions, commands, hotkeys, media, messages, services, sync, tray, windows, worker};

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
    let app = tauri::Builder::default()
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
            if matches!(event, WindowEvent::CloseRequested { .. }) && window.label() == windows::HUB {
                close_soon(window);
            }
            if matches!(event, WindowEvent::Destroyed) {
                let state = window.state::<AppState>();
                lock(&state.hits).remove(window.label());
                if window.label() == "overlay-0" {
                    lock(&state.runtime).can_speak = false;
                }
                if window.label() == windows::HUB {
                    // It may have closed in the middle of recording a hotkey.
                    hotkeys::register(window.app_handle(), &state.settings());
                }
            }
        })
        .build(tauri::generate_context!())?;
    app.run(|app, event| match event {
        // The app lives in the notification area, also without any window.
        RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
        // Also reached when Windows signs out or shuts down.
        RunEvent::Exit => leave(app),
        _ => {}
    });
    Ok(())
}

/// The hub saves its open texts and then closes itself within two seconds. A page that has
/// crashed cannot do that, so this makes sure that the window goes away.
fn close_soon(window: &Window) {
    let app = window.app_handle().clone();
    let handle = |app: &AppHandle| app.get_webview_window(windows::HUB).map(|w| (windows::handle(&w), w));
    let Some((asked, _)) = handle(&app) else { return };
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        // Another handle means that the user has opened the hub again.
        if let Some((_, window)) = handle(&app).filter(|(now, _)| *now != 0 && *now == asked) {
            log!("the hub did not close by itself");
            let _ = window.destroy();
        }
    });
}

fn setup(app: &AppHandle, request: Request) -> Result<(), Box<dyn std::error::Error>> {
    let data = data_dir();
    std::fs::create_dir_all(&data)?;
    crate::log::open(&data);
    crate::log::catch_panics();
    app.manage(AppState::open(&data)?);
    app.manage(Worker::start(app.clone()));
    let state = app.state::<AppState>();
    // Left over from a crash: these belong to a running session only.
    for change in [Change::PowerPlan, Change::Taskbar, Change::NightLight] {
        if let Err(error) = restore::undo(&state.journal, change) {
            log!("{}: {error}", change.id());
        }
    }
    sync::adopt_autostart(&state);
    let settings = state.settings();
    tray::create(app)?;
    sync::apply(app, None, &settings);
    services::start(app);
    messages::delete_marked(app);
    let handle = app.clone();
    noble_win::instance::announce(IDENTIFIER, move || quit(&handle));
    match request {
        Request::Autostart => {}
        Request::Open(None) if settings.onboarded && settings.startup.start_hidden => {}
        other => actions::run(app, other),
    }
    Ok(())
}

pub fn quit(app: &AppHandle) {
    app.exit(0);
}

/// Gives back what only makes sense while the app runs. Pointer and autostart stay.
fn leave(app: &AppHandle) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    worker::drain(app, Duration::from_secs(3));
    let state = app.state::<AppState>();
    if let Some(dock) = app.get_webview_window(windows::DOCK) {
        noble_win::taskbar::appbar_unregister(windows::handle(&dock));
    }
    for change in [Change::Taskbar, Change::PowerPlan, Change::NightLight] {
        if let Err(error) = restore::undo(&state.journal, change) {
            log!("{}: {error}", change.id());
        }
    }
    for (label, window) in app.webview_windows() {
        windows::uncover(&label, &window);
    }
    state.save_focus();
    if let Err(error) = state.save_clips() {
        log!("clipboard: {error}");
    }
}
