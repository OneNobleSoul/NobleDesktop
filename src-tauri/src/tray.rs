//! Icon in the notification area.

use noble_core::focus::FocusPhase;
use noble_core::model::{Language, LocalText, Settings};
use tauri::menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::error::Result;
use crate::log::log;
use crate::state::{lock, AppState};
use crate::{actions, services, sync, windows, worker};

const ID: &str = "main";
const LOOK: &str = "look:";

pub fn is_german(settings: &Settings) -> bool {
    match settings.language {
        Language::De => true,
        Language::En => false,
        Language::Auto => sys_locale::get_locale().is_some_and(|l| l.to_lowercase().starts_with("de")),
    }
}

pub fn create(app: &AppHandle) -> Result<()> {
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("NobleDesktop")
        .menu(&menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| clicked(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::open_hub(tray.app_handle(), None, None);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Updates language, checked look and state of turbo and focus.
pub fn rebuild(app: &AppHandle) {
    worker::queue(app, |app| {
        let result = menu(app).and_then(|menu| match app.tray_by_id(ID) {
            Some(tray) => Ok(tray.set_menu(Some(menu))?),
            None => Ok(()),
        });
        if let Err(error) = result {
            log!("tray: {error}");
        }
    });
}

fn menu(app: &AppHandle) -> Result<Menu<tauri::Wry>> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let german = is_german(&settings);
    let t = |de: &'static str, en: &'static str| if german { de } else { en };

    let mut looks = SubmenuBuilder::new(app, "Looks")
        .text("nextLook", t("Nächster Look", "Next look"))
        .separator();
    // Bound first: every menu item waits for the main thread, and that one may want the lock.
    let list = lock(&state.looks).list();
    for look in list {
        let name = match &look.name {
            LocalText::Plain(name) => name.clone(),
            LocalText::Localized { de, en } => (if german { de } else { en }).clone(),
        };
        let item = CheckMenuItemBuilder::with_id(format!("{LOOK}{}", look.id), name)
            .checked(settings.active_look.as_deref() == Some(look.id.as_str()))
            .build(app)?;
        looks = looks.item(&item);
    }

    let focusing = services::focus_state(app).phase != FocusPhase::Idle;
    let (turbo, hidden) = {
        let runtime = lock(&state.runtime);
        (runtime.turbo, runtime.hidden)
    };
    let turbo = CheckMenuItemBuilder::with_id("turbo", t("Turbo für Spiele", "Turbo for games"))
        .checked(turbo)
        .build(app)?;
    let taskbar = MenuItemBuilder::with_id("taskbar", t("Taskleiste zurückholen", "Bring the taskbar back"))
        .enabled(settings.dock.hide_taskbar)
        .build(app)?;

    Ok(MenuBuilder::new(app)
        .text("hub", t("NobleDesktop öffnen", "Open NobleDesktop"))
        .item(&looks.build()?)
        .separator()
        .text(
            "focus",
            if focusing {
                t("Fokus beenden", "Stop focus")
            } else {
                t("Fokus starten", "Start focus")
            },
        )
        .item(&turbo)
        .text("edit", t("Widgets anordnen", "Arrange widgets"))
        .text("record", t("Bildschirm aufnehmen", "Record the screen"))
        .separator()
        .text(
            "hidden",
            if hidden {
                t("Alles einblenden", "Show everything")
            } else {
                t("Alles ausblenden", "Hide everything")
            },
        )
        .item(&taskbar)
        .separator()
        .text("quit", t("Beenden", "Quit"))
        .build()?)
}

fn clicked(app: &AppHandle, id: &str) {
    match id {
        "hub" => windows::open_hub(app, None, None),
        "nextLook" => actions::hotkey(app, "nextLook"),
        "focus" => {
            if services::focus_state(app).phase == FocusPhase::Idle {
                actions::toggle_focus(app);
            } else {
                lock(&app.state::<AppState>().focus).stop();
                services::focus_changed(app);
            }
            rebuild(app);
        }
        "turbo" => {
            let on = lock(&app.state::<AppState>().runtime).turbo;
            actions::set_turbo(app, !on, false);
        }
        "edit" => set_edit_mode(app, true),
        "record" => windows::open_recorder(app),
        "hidden" => {
            actions::toggle_hidden(app);
            rebuild(app);
        }
        "taskbar" => {
            let result = sync::update(app, |store| {
                let mut next = store.get().clone();
                next.dock.hide_taskbar = false;
                store.replace(next).map(|_| ())
            });
            if let Err(error) = result {
                log!("taskbar: {error}");
            }
        }
        "quit" => crate::app::quit(app),
        other => {
            if let Some(look) = other.strip_prefix(LOOK) {
                if let Err(error) = actions::apply_look(app, look, &[]) {
                    log!("look: {error}");
                }
            }
        }
    }
}

/// Tells the desks, which then take the mouse everywhere, see `set_hit_regions`.
pub fn set_edit_mode(app: &AppHandle, on: bool) {
    let _ = app.emit("edit:mode", on);
    if on {
        // Escape and the arrow keys only reach a window with the focus.
        windows::focus_desk(app, "desk-0");
    }
}
