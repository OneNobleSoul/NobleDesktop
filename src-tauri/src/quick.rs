//! Watches the notifications of Windows while a window needs them, and lets the hidden taskbar out
//! for a while.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use noble_core::model::{ModuleId, Settings};
use noble_win::notifications::{self, NotificationState};
use noble_win::taskbar::{self, Contact};
use tauri::{AppHandle, Emitter, Manager};

use crate::error::Result;
use crate::log::log;
use crate::restore::{self, Change};
use crate::services::every;
use crate::state::{lock, AppState};
use crate::windows::{enabled, handle, FLYOUT, ISLAND};
use crate::{sync, worker};

pub fn start(app: &AppHandle) {
    let mut watch = Watch::default();
    every(app, "notifications", move |app| watch.step(app));
}

// Notifications ---------------------------------------------------------------

#[derive(Default)]
struct Watch {
    /// Hash of what the windows know, so no copy of the texts stays in memory.
    told: Option<u64>,
    /// The same error comes back at every look and is only worth one line in the log.
    failed: bool,
}

impl Watch {
    fn step(&mut self, app: &AppHandle) -> Duration {
        const IDLE: Duration = Duration::from_secs(1);
        const PAUSE: Duration = Duration::from_millis(2500);
        let settings = app.state::<AppState>().settings();
        if !enabled(&settings, ModuleId::Notifications) || !is_shown(app, &settings) {
            // A window reads the list itself when it opens.
            self.told = None;
            return IDLE;
        }
        match notifications::state() {
            Ok(state) => {
                self.failed = false;
                let print = fingerprint(&state);
                if self.told.replace(print) != Some(print) {
                    tell(app, &state);
                }
            }
            Err(error) => {
                if !std::mem::replace(&mut self.failed, true) {
                    log!("notifications: {error}");
                }
            }
        }
        PAUSE
    }
}

/// True while a window that lists the notifications is on the screen.
fn is_shown(app: &AppHandle, settings: &Settings) -> bool {
    let window = |label: &str| app.get_webview_window(label);
    let island = || {
        enabled(settings, ModuleId::Island)
            && window(ISLAND).is_some_and(|w| match handle(&w) {
                0 => w.is_visible().unwrap_or(false),
                hwnd => noble_win::desktop::is_visible(hwnd),
            })
    };
    let panel = || window(FLYOUT).is_some_and(|w| w.is_visible().unwrap_or(false) && w.title().is_ok_and(|id| id == "quick"));
    island() || panel()
}

fn fingerprint(state: &NotificationState) -> u64 {
    let mut hasher = DefaultHasher::new();
    (state.access as u8).hash(&mut hasher);
    for item in &state.items {
        (item.id, item.at, &item.app, &item.title, &item.text).hash(&mut hasher);
    }
    hasher.finish()
}

/// Only the windows that show them get the texts.
fn tell(app: &AppHandle, state: &NotificationState) {
    for label in [FLYOUT, ISLAND] {
        let _ = app.emit_to(label, "notifications", state);
    }
}

/// Reads the list for a window. The list stays empty while the user keeps the module off.
pub fn notifications(app: &AppHandle) -> Result<NotificationState> {
    if enabled(&app.state::<AppState>().settings(), ModuleId::Notifications) {
        return Ok(notifications::state()?);
    }
    Ok(NotificationState {
        access: notifications::access()?,
        items: Vec::new(),
    })
}

/// Shows the question of Windows and tells all windows the answer.
pub fn request_notifications(app: &AppHandle) -> Result<NotificationState> {
    notifications::request()?;
    let state = notifications(app)?;
    tell(app, &state);
    Ok(state)
}

pub fn clear_notifications(app: &AppHandle, ids: Option<&[u32]>) -> Result<()> {
    notifications::clear(ids)?;
    tell(app, &notifications(app)?);
    Ok(())
}

// Taskbar -----------------------------------------------------------------------

const PEEK: Duration = Duration::from_secs(8);
/// The way back to a taskbar the pointer slipped off.
const AFTER_USE: Duration = Duration::from_secs(2);
/// Time for a menu that opened after a click.
const AFTER_PRESS: Duration = Duration::from_secs(10);

/// Until when the taskbar stays out. `None` while it is hidden.
static PEEK_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

/// The health check leaves the taskbar alone during that time.
pub fn is_peeking() -> bool {
    lock(&PEEK_UNTIL).is_some()
}

/// Lets the hidden taskbar out for a while, or longer when it is out already. The journal keeps
/// saying that the taskbar has to be restored, so a crash in this time does not hide it for good.
pub fn peek(app: &AppHandle) -> Result<()> {
    if !restore::is_changed(&app.state::<AppState>().journal, Change::Taskbar) {
        return Ok(());
    }
    if lock(&PEEK_UNTIL).replace(Instant::now() + PEEK).is_some() {
        return Ok(());
    }
    let app = app.clone();
    let shown = taskbar::reveal().map_err(Into::into).and_then(|covers_apps| {
        if !covers_apps {
            log!("taskbar: it did not slide out, so the windows make room for it");
        }
        let app = app.clone();
        // It may have taken a while to appear.
        *lock(&PEEK_UNTIL) = Some(Instant::now() + PEEK);
        Ok(std::thread::Builder::new().name("taskbar-peek".into()).spawn(move || {
            loop {
                // Often enough to notice a click.
                std::thread::sleep(Duration::from_millis(50));
                let stay = match taskbar::contact() {
                    Contact::None => None,
                    Contact::Over => Some(AFTER_USE),
                    Contact::Press => Some(AFTER_PRESS),
                };
                if is_over(&mut lock(&PEEK_UNTIL), Instant::now(), stay) {
                    break;
                }
            }
            worker::queue(&app, sync::apply_taskbar);
        })?)
    });
    if shown.is_err() {
        *lock(&PEEK_UNTIL) = None;
        worker::queue(&app, sync::apply_taskbar);
    }
    shown.map(|_| ())
}

/// Moves the end while the taskbar is in use and clears it once it has come. `stay` is how long it
/// is needed from now on.
fn is_over(until: &mut Option<Instant>, now: Instant, stay: Option<Duration>) -> bool {
    *until = (*until).max(stay.map(|time| now + time));
    if until.is_some_and(|end| now < end) {
        return false;
    }
    *until = None;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use noble_win::notifications::{Access, AppNotification};

    #[test]
    fn the_taskbar_stays_while_it_is_used() {
        let start = Instant::now();
        let after = |seconds| start + Duration::from_secs(seconds);
        let mut until = Some(start + PEEK);
        assert!(!is_over(&mut until, after(3), Some(AFTER_USE)));
        assert_eq!(until, Some(after(8)), "a short visit does not end it sooner");
        assert!(!is_over(&mut until, after(7), Some(AFTER_USE)));
        assert_eq!(until, Some(after(9)));
        assert!(!is_over(&mut until, after(8), None));
        assert!(is_over(&mut until, after(9), None));
        assert_eq!(until, None, "the next click starts a new visit");
        assert!(is_over(&mut until, after(10), None));
    }

    #[test]
    fn a_click_leaves_time_for_the_menu_it_opens() {
        let start = Instant::now();
        let after = |seconds| start + Duration::from_secs(seconds);
        let mut until = Some(start + PEEK);
        assert!(!is_over(&mut until, after(6), Some(AFTER_PRESS)));
        assert!(!is_over(&mut until, after(7), Some(AFTER_USE)));
        assert!(!is_over(&mut until, after(15), None), "the pointer is in a menu of another program");
        assert!(is_over(&mut until, after(16), None));
    }

    #[test]
    fn only_real_changes_are_told() {
        let item = |id, text: &str| AppNotification {
            id,
            text: text.into(),
            ..Default::default()
        };
        let print = |access, items: &[AppNotification]| {
            fingerprint(&NotificationState {
                access,
                items: items.to_vec(),
            })
        };
        let before = print(Access::Allowed, &[item(1, "a"), item(2, "b")]);
        assert_eq!(before, print(Access::Allowed, &[item(1, "a"), item(2, "b")]));
        assert_ne!(before, print(Access::Allowed, &[item(1, "a")]), "dismissed");
        assert_ne!(before, print(Access::Allowed, &[item(1, "a"), item(2, "c")]), "updated in place");
        assert_ne!(print(Access::Allowed, &[]), print(Access::Denied, &[]));
    }
}
