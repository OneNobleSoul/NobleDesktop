//! The problem report and errors of our own pages.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use noble_core::model::{Companion, LocalText, SecondCompanion};
use noble_core::report::{sections, Facts, MonitorFacts, Numbers};
use noble_core::store::{Collection, Item};
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use super::{blocking, only_hub};
use crate::error::{AppError, Result};
use crate::log::log;
use crate::restore::Change;
use crate::state::{lock, now_ms, AppState};
use crate::{boards, calendar, crashes, tray, windows};

const MAX_TEXT: usize = 200_000;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// Collects the facts and renders them with the end of the log. Never fails, what is missing becomes
/// `unknown`. `renderer` comes from a page: only printable ASCII, at most 200 characters.
#[tauri::command]
pub async fn report_build(app: AppHandle, window: WebviewWindow, renderer: String) -> Result<String> {
    only_hub(&window)?;
    blocking(move || {
        let log = crate::log::tail(&app.state::<AppState>().paths.data);
        Ok(facts(&app, &renderer).render(&log, &names(&app)))
    })
    .await
}

fn facts(app: &AppHandle, renderer: &str) -> Facts {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let build = noble_win::system::os_build();
    let monitors = windows::system_monitors(app).into_iter().map(|m| MonitorFacts {
        index: m.index,
        x: m.x,
        y: m.y,
        width: m.width,
        height: m.height,
        scale: m.scale,
        primary: m.primary,
    });
    Facts {
        version: env!("CARGO_PKG_VERSION").into(),
        windows: if build > 0 { format!("10.0.{build}") } else { String::new() },
        webview: tauri::webview_version().unwrap_or_default(),
        language: if tray::is_german(&settings) { "de" } else { "en" }.into(),
        minutes_running: crashes::minutes_running(),
        crashed_before: crashes::has_crashed_before(),
        monitors: monitors.collect(),
        graphics: noble_win::system::gpus().into_iter().map(|gpu| (gpu.name, gpu.driver)).collect(),
        renderer: printable(renderer),
        sections: sections(&settings, &numbers(app, &state)),
    }
}

fn printable(renderer: &str) -> String {
    renderer.chars().filter(|c| matches!(c, ' '..='~')).take(200).collect()
}

fn numbers(app: &AppHandle, state: &AppState) -> Numbers {
    let settings = state.settings();
    let now = now_ms();
    let changes = lock(&state.journal).entries().into_iter().map(|entry| {
        let change = Change::ALL.iter().find(|change| change.id() == entry.id);
        let days = now.saturating_sub(entry.changed_at).max(0) / DAY_MS;
        (change.map_or("other", |change| change.id()), days)
    });
    let changes = changes.collect();
    // In steps, because a lock inside of the list below would be held until its end.
    let clips = lock(&state.clips).entries().len();
    let boards = boards::store_of(app).list().map_or(0, |boards| boards.len());
    let looks = lock(&state.looks).list().iter().filter(|look| !look.builtin).count();
    let widgets = lock(&state.guests).list().len();
    let taken_hotkeys = lock(&state.runtime).taken_hotkeys.clone();
    Numbers {
        counts: vec![
            ("tasks", count(&state.items.tasks)),
            ("notes", count(&state.items.notes)),
            ("habits", count(&state.items.habits)),
            ("reminders", count(&state.items.reminders)),
            ("reading", count(&state.items.reading)),
            ("shelf", count(&state.items.shelf)),
            ("snippets", count(&state.items.snippets)),
            ("clipboard", clips),
            ("boards", boards),
            ("own looks", looks),
            ("own widgets", widgets),
            ("workspaces", count(&state.workspaces)),
            ("calendars", calendar::list(app).len()),
            ("message services", settings.messages.len()),
            ("pinned apps", settings.dock.pinned.len()),
            ("blocked sites", settings.blocker.domains.len()),
        ],
        changes,
        taken_hotkeys,
    }
}

fn count<T: Item>(items: &Mutex<Collection<T>>) -> usize {
    lock(items).list().len()
}

/// Every name that could stand in an error: of the user, of the PC and of what the user has named.
fn names(app: &AppHandle) -> Vec<String> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let mut names = crate::log::names().to_vec();
    names.push(settings.weather.label);
    names.extend(settings.messages.into_iter().map(|service| service.name));
    // The names they come with are also part of our own.
    let own = [Companion::default().name, SecondCompanion::default().look.name];
    names.extend([settings.appearance.companion.name, settings.companion.second.look.name]);
    names.retain(|name| !own.contains(name));
    let looks = lock(&state.looks).list();
    for look in looks.into_iter().filter(|look| !look.builtin) {
        match look.name {
            LocalText::Plain(name) => names.push(name),
            LocalText::Localized { de, en } => names.extend([de, en]),
        }
    }
    names.extend(lock(&state.workspaces).list().iter().map(|workspace| workspace.name.clone()));
    names.extend(calendar::list(app).into_iter().map(|calendar| calendar.name));
    let boards = boards::store_of(app).list().unwrap_or_default();
    names.extend(boards.into_iter().map(|board| board.name));
    names
}

/// Asks for a place, `NobleDesktop problem report.txt`, and writes the text there. `None` when cancelled.
/// Error `the text is too long` above 200000 bytes.
#[tauri::command]
pub async fn report_save(app: AppHandle, window: WebviewWindow, text: String) -> Result<Option<String>> {
    only_hub(&window)?;
    if text.len() > MAX_TEXT {
        return Err(AppError::msg("the text is too long"));
    }
    blocking(move || {
        let dialog = app
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("Text", &["txt"])
            .set_file_name("NobleDesktop problem report.txt");
        let Some(path) = dialog.blocking_save_file().and_then(|path| path.into_path().ok()) else {
            return Ok(None);
        };
        // Not `write_atomic`: that would put its backup next to files of the user.
        std::fs::write(&path, text)?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

/// Logs `script in <view>: <message>`, at most 20 per minute. The view is `[a-z0-9-]` up to 32 characters,
/// the message one line up to 200.
#[tauri::command]
pub async fn ui_error(view: String, message: String) -> Result<()> {
    static RECENT: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
    if has_room(&mut lock(&RECENT), Instant::now()) {
        log!("{}", script_error(&view, &message));
    }
    Ok(())
}

fn script_error(view: &str, message: &str) -> String {
    let is_known = |c: &char| matches!(c, 'a'..='z' | '0'..='9' | '-');
    let view: String = view.chars().filter(is_known).take(32).collect();
    let message: String = message.chars().map(|c| if c.is_control() { ' ' } else { c }).take(200).collect();
    format!("script in {view}: {message}")
}

fn has_room(recent: &mut Vec<Instant>, now: Instant) -> bool {
    recent.retain(|at| now.saturating_duration_since(*at) < Duration::from_secs(60));
    let has_room = recent.len() < 20;
    if has_room {
        recent.push(now);
    }
    has_room
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_cannot_fill_the_log() {
        let start = Instant::now();
        let mut recent = Vec::new();
        let written = (0..1000).filter(|ms| has_room(&mut recent, start + Duration::from_millis(*ms)));
        assert_eq!(written.count(), 20);
        assert!(!has_room(&mut recent, start + Duration::from_secs(59)));
        assert!(has_room(&mut recent, start + Duration::from_secs(61)));
    }

    #[test]
    fn a_page_writes_one_short_line() {
        assert_eq!(
            script_error("hub\n2026 panic", "TypeError:\r\nx is\u{0} null"),
            "script in hub2026panic: TypeError:  x is  null"
        );
        let long = script_error(&"a".repeat(1000), &"ü".repeat(1000));
        assert_eq!(long.chars().count(), "script in : ".len() + 32 + 200);
    }

    #[test]
    fn the_renderer_is_plain_text() {
        assert_eq!(printable("ANGLE (NVIDIA)\n\nLog\u{202e}\u{fc}"), "ANGLE (NVIDIA)Log");
        assert_eq!(printable(&"x".repeat(5000)).len(), 200);
    }
}
