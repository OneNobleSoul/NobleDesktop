//! Icon in the notification area.

use noble_core::focus::FocusPhase;
use noble_core::model::{Language, LocalText, ModuleId, Settings};
use noble_core::workspaces::{self as spaces, TARGET_PREFIX};
use tauri::image::Image;
use tauri::menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::error::Result;
use crate::log::log;
use crate::state::{lock, AppState};
use crate::windows::enabled;
use crate::{actions, discreet, services, sync, update, windows, worker, workspaces};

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

/// Brings menu, tooltip and icon up to date: language, checked look, turbo, focus, discreet mode, the list of
/// workspaces and a new version.
pub fn rebuild(app: &AppHandle) {
    worker::queue(app, |app| {
        let result = menu(app).and_then(|menu| match app.tray_by_id(ID) {
            Some(tray) => {
                tray.set_menu(Some(menu))?;
                show_mode(app, &tray)
            }
            None => Ok(()),
        });
        if let Err(error) = result {
            log!("tray: {error}");
        }
    });
}

/// The tray shows discreet mode even when Windows leaves out all of our windows.
fn show_mode(app: &AppHandle, tray: &TrayIcon) -> Result<()> {
    let is_on = discreet::wanted();
    let tooltip = match (is_on, is_german(&app.state::<AppState>().settings())) {
        (false, _) => "NobleDesktop",
        (true, true) => "NobleDesktop, Diskret an",
        (true, false) => "NobleDesktop, discreet mode on",
    };
    tray.set_tooltip(Some(tooltip))?;
    if let Some(icon) = app.default_window_icon() {
        let icon = if is_on { with_dot(icon) } else { icon.clone() };
        tray.set_icon(Some(icon))?;
    }
    Ok(())
}

/// The icon with an orange dot in the lower right corner.
fn with_dot(icon: &Image) -> Image<'static> {
    const ORANGE: [u8; 4] = [0xff, 0x9f, 0x43, 0xff];
    /// Keeps the dot apart from the icon.
    const EDGE: [u8; 4] = [0x0c, 0x0e, 0x1a, 0xff];
    let (width, height) = (icon.width(), icon.height());
    let radius = f64::from(width.min(height)) * 0.24;
    let (x0, y0) = (f64::from(width) - radius, f64::from(height) - radius);
    let mut pixels = icon.rgba().to_vec();
    for (index, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (index as u32 % width, index as u32 / width);
        let distance = (f64::from(x) + 0.5 - x0).hypot(f64::from(y) + 0.5 - y0);
        if distance <= radius * 0.75 {
            *pixel = ORANGE;
        } else if distance <= radius {
            *pixel = EDGE;
        }
    }
    Image::new_owned(pixels, width, height)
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
    let discreet = CheckMenuItemBuilder::with_id("discreet", t("Diskret", "Discreet"))
        .checked(discreet::wanted())
        .build(app)?;
    let taskbar = MenuItemBuilder::with_id("taskbar", t("Taskleiste zurückholen", "Bring the taskbar back"))
        .enabled(settings.dock.hide_taskbar)
        .build(app)?;

    let mut menu = MenuBuilder::new(app);
    let version = update::state(app).version;
    if !version.is_empty() {
        let text = if german {
            format!("Update auf {version}")
        } else {
            format!("Update to {version}")
        };
        menu = menu.text("update", text).separator();
    }
    menu = menu
        .text("hub", t("NobleDesktop öffnen", "Open NobleDesktop"))
        .item(&looks.build()?);
    let list = workspaces::list(app);
    if enabled(&settings, ModuleId::Workspaces) && !list.is_empty() {
        let mut submenu = SubmenuBuilder::new(app, t("Arbeitsbereiche", "Workspaces"));
        for workspace in list {
            submenu = submenu.text(format!("{TARGET_PREFIX}{}", workspace.id), workspace.name);
        }
        menu = menu.item(&submenu.build()?);
    }
    Ok(menu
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
        .text("screenshot", t("Bildschirmfoto machen", "Take a screenshot"))
        .text("screenText", t("Text vom Bildschirm kopieren", "Copy text from the screen"))
        .separator()
        .item(&discreet)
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
        "update" => windows::open_hub(app, Some("about".into()), None),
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
        "screenshot" => actions::take_screenshot(app),
        "screenText" => actions::copy_text(app),
        "discreet" => {
            actions::toggle_discreet(app);
            // The menu has changed its check mark by itself, also when the mode stays as it was.
            rebuild(app);
        }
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
            if let Some(id) = spaces::id_of(other) {
                actions::start_workspace(app, id);
            } else if let Some(look) = other.strip_prefix(LOOK) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dot_covers_one_corner_of_the_icon() {
        for (width, height) in [(16, 16), (32, 32), (32, 24)] {
            let plain = Image::new_owned([1, 2, 3, 0].repeat((width * height) as usize), width, height);
            let marked = with_dot(&plain);
            assert_eq!((marked.width(), marked.height()), (width, height));
            let pixel = |x: u32, y: u32| marked.rgba()[((y * width + x) * 4) as usize..][..4].to_vec();
            assert_eq!(pixel(width - width / 5, height - height / 5), [0xff, 0x9f, 0x43, 0xff]);
            for (x, y) in [(0, 0), (width / 2 - 1, height / 2 - 1), (0, height - 1), (width - 1, 0)] {
                assert_eq!(pixel(x, y), [1, 2, 3, 0], "{x} {y}");
            }
        }
    }
}
