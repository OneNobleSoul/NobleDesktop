//! What tray, hotkeys, command line and commands have in common.

use noble_core::focus::FocusPhase;
use noble_core::model::{AppearancePart, FocusMode, Settings};
use tauri::{AppHandle, Emitter, Manager};

use crate::cli::Request;
use crate::error::{AppError, Result};
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::{lock, now_ms, AppState};
use crate::{services, sync, windows, worker};

/// Looks that can be undone, newest last.
const UNDO_STEPS: usize = 20;

pub fn hotkey(app: &AppHandle, action: &str) {
    match action {
        "palette" => windows::toggle_flyout(app, "palette"),
        "clipboard" => windows::toggle_flyout(app, "clipboard"),
        "shelf" => windows::toggle_flyout(app, "shelf"),
        "mixer" => windows::toggle_flyout(app, "mixer"),
        "focus" => toggle_focus(app),
        "quick" => windows::toggle_flyout(app, "quick"),
        "board" => windows::open_hub(app, Some("board".into()), None),
        "nextLook" => report("next look", next_look(app)),
        "hideAll" => toggle_hidden(app),
        _ => {}
    }
}

fn report<T>(what: &str, result: Result<T>) {
    if let Err(error) = result {
        log!("{what}: {error}");
    }
}

/// Runs a request from the command line of a second process, or from the first start.
pub fn run(app: &AppHandle, request: Request) {
    match request {
        Request::Open(page) => windows::open_hub(app, page.filter(|p| crate::commands::shell::is_page(p)), None),
        Request::Look(id) => report("look", apply_look(app, &id, &[])),
        Request::NextLook => report("next look", next_look(app)),
        Request::Focus(mode) => {
            services::start_focus(app, mode, "");
        }
        Request::Turbo(on) => set_turbo(app, on, false),
        Request::Flyout(id) => windows::toggle_flyout(app, id),
        Request::Quit => crate::app::quit(app),
        // The others end before the app starts.
        _ => {}
    }
}

pub fn apply_look(app: &AppHandle, id: &str, keep: &[AppearancePart]) -> Result<Settings> {
    let state = app.state::<AppState>();
    let look = lock(&state.looks)
        .get(id)
        .cloned()
        .ok_or_else(|| noble_core::CoreError::NotFound(id.to_owned()))?;
    let settings = sync::update(app, |store| {
        let mut next = store.get().clone();
        let before = (next.appearance.clone(), next.active_look.clone());
        noble_core::looks::apply(&mut next, &look, keep);
        store.replace(next)?;
        let mut undo = lock(&state.undo);
        undo.push(before);
        if undo.len() > UNDO_STEPS {
            undo.remove(0);
        }
        Ok(())
    })?;
    Ok(settings)
}

pub fn undo_look(app: &AppHandle) -> Result<Settings> {
    let state = app.state::<AppState>();
    let (appearance, active_look) = lock(&state.undo).pop().ok_or_else(|| AppError::msg("nothing to undo"))?;
    sync::update(app, |store| {
        let next = Settings {
            appearance,
            active_look,
            ..store.get().clone()
        };
        store.replace(next).map(|_| ())
    })
}

fn next_look(app: &AppHandle) -> Result<Settings> {
    let state = app.state::<AppState>();
    let active = state.settings().active_look;
    let ids: Vec<String> = lock(&state.looks).list().into_iter().map(|l| l.id).collect();
    let next = active
        .and_then(|id| ids.iter().position(|x| *x == id))
        .map_or(0, |i| (i + 1) % ids.len().max(1));
    let id = ids.get(next).cloned().ok_or_else(|| AppError::msg("no looks found"))?;
    apply_look(app, &id, &[])
}

pub fn toggle_focus(app: &AppHandle) {
    let state = app.state::<AppState>();
    let idle = services::focus_state(app).phase == FocusPhase::Idle;
    if idle {
        services::start_focus(app, FocusMode::Pomodoro, "");
    } else {
        lock(&state.focus).toggle(now_ms());
        services::focus_changed(app);
    }
}

/// Hides or shows every layer at once, for a screenshot or a presentation.
pub fn toggle_hidden(app: &AppHandle) {
    let state = app.state::<AppState>();
    {
        let mut runtime = lock(&state.runtime);
        runtime.hidden = !runtime.hidden;
    }
    windows::reconcile(app);
    worker::queue(app, sync::apply_taskbar);
    worker::queue(app, sync::apply_icons);
}

/// `auto` marks turbo that a fullscreen app switched on, it ends together with that app.
pub fn set_turbo(app: &AppHandle, on: bool, auto: bool) {
    let state = app.state::<AppState>();
    {
        let mut runtime = lock(&state.runtime);
        if runtime.turbo == on {
            return;
        }
        runtime.turbo = on;
        runtime.turbo_auto = on && auto;
    }
    worker::queue(app, move |app| {
        let state = app.state::<AppState>();
        let settings = state.settings();
        let result = if on {
            turbo_on(&state, &settings)
        } else {
            restore::undo(&state.journal, Change::PowerPlan)
        };
        report("turbo mode", result);
        let _ = app.emit("turbo", turbo_state(app));
        crate::tray::rebuild(app);
    });
}

fn turbo_on(state: &AppState, settings: &Settings) -> Result<()> {
    if !settings.turbo.close_apps.is_empty() {
        noble_win::processes::close_politely(&settings.turbo.close_apps);
    }
    if !settings.turbo.high_performance_plan {
        return Ok(());
    }
    // Devices with modern standby have no such plan. The rest of turbo mode still works.
    let Some(fast) = noble_win::power::high_performance_guid() else {
        return Ok(());
    };
    let (guid, name) = noble_win::power::active_scheme()?;
    if guid != fast {
        restore::remember(&state.journal, Change::PowerPlan, &name, guid.into())?;
        noble_win::power::set_scheme(&fast)?;
        crate::watchdog::start();
    }
    Ok(())
}

#[derive(serde::Serialize, Clone)]
pub struct TurboState {
    pub on: bool,
    pub plan: String,
}

pub fn turbo_state(app: &AppHandle) -> TurboState {
    let on = lock(&app.state::<AppState>().runtime).turbo;
    TurboState {
        on,
        plan: noble_win::power::active_scheme().map(|(_, name)| name).unwrap_or_default(),
    }
}
