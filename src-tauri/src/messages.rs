//! Windows for WhatsApp, Telegram and other web messengers.
//!
//! They load remote pages, so they are kept apart from the app: an own browser profile,
//! no capability and therefore no access to any command.

use noble_core::model::{MessageService, ModuleId};
use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WindowEvent};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, AppState, Unread};
use crate::windows::enabled;
use crate::worker;

const PREFIX: &str = "message-";

/// Closes windows of removed services and opens known ones in the background, so that
/// unread messages are counted. A service the user never opened is not contacted.
pub fn reconcile(app: &AppHandle) {
    worker::queue(app, |app| {
        let state = app.state::<AppState>();
        let settings = state.settings();
        let services: Vec<MessageService> = if enabled(&settings, ModuleId::Messages) {
            settings.messages.into_iter().filter(|s| s.enabled).collect()
        } else {
            vec![]
        };
        for (label, window) in app.webview_windows() {
            if label.strip_prefix(PREFIX).is_some_and(|id| !services.iter().any(|s| s.id == id)) {
                let _ = window.destroy();
            }
        }
        {
            let mut runtime = lock(&state.runtime);
            let counts = std::mem::take(&mut runtime.unread);
            runtime.unread = services
                .iter()
                .map(|s| Unread {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    count: counts.iter().find(|u| u.id == s.id).map_or(0, |u| u.count),
                })
                .collect();
        }
        emit_unread(app);
        for service in &services {
            let known = state.paths.message_profile(&service.id).exists();
            if known && app.get_webview_window(&label(&service.id)).is_none() {
                if let Err(error) = create(app, service, false) {
                    log!("{}: {error}", service.name);
                }
            }
        }
    });
}

fn label(id: &str) -> String {
    format!("{PREFIX}{id}")
}

pub fn open(app: &AppHandle, id: &str) -> Result<()> {
    let settings = app.state::<AppState>().settings();
    let service = settings
        .messages
        .into_iter()
        .find(|s| s.id == id && s.enabled)
        .ok_or_else(|| AppError::msg("unknown message service"))?;
    worker::queue(app, move |app| {
        let result = match app.get_webview_window(&label(&service.id)) {
            Some(window) => window
                .show()
                .and_then(|()| window.unminimize())
                .and_then(|()| window.set_focus())
                .map_err(AppError::from),
            None => create(app, &service, true),
        };
        if let Err(error) = result {
            log!("{}: {error}", service.name);
        }
    });
    Ok(())
}

fn create(app: &AppHandle, service: &MessageService, visible: bool) -> Result<()> {
    let url: Url = service
        .url
        .parse()
        .map_err(|_| AppError::msg("invalid address of the message service"))?;
    if url.scheme() != "https" {
        return Err(AppError::msg("message services need https"));
    }
    let home = url.clone();
    let id = service.id.clone();
    let window = WebviewWindowBuilder::new(app, label(&service.id), WebviewUrl::External(url))
        .title(&service.name)
        .inner_size(1000.0, 720.0)
        .min_inner_size(420.0, 480.0)
        .center()
        .visible(visible)
        .focused(visible)
        .data_directory(app.state::<AppState>().paths.message_profile(&service.id))
        // The page brings its own drop area for files.
        .disable_drag_drop_handler()
        .on_navigation(move |target| {
            let stay = same_service(&home, target);
            if !stay {
                open_outside(target);
            }
            stay
        })
        .on_new_window(|target, _| {
            open_outside(&target);
            NewWindowResponse::Deny
        })
        .on_document_title_changed(move |window, title| {
            let _ = window.set_title(&title);
            count_unread(window.app_handle(), &id, unread_in_title(&title));
        })
        .build()?;
    let hide = window.clone();
    window.on_window_event(move |event| {
        // Closing only hides, otherwise no new messages could be counted.
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = hide.hide();
        }
    });
    Ok(())
}

/// Links in chats belong into the normal browser.
fn open_outside(url: &Url) {
    if let Err(error) = noble_win::apps::open_url(url.as_str()) {
        log!("link: {error}");
    }
}

/// True for the service itself, its subdomains and its siblings below the same site.
fn same_service(home: &Url, target: &Url) -> bool {
    if matches!(target.scheme(), "blob" | "about") {
        return true;
    }
    let (Some(home), Some(host)) = (home.host_str(), target.host_str()) else {
        return false;
    };
    if target.scheme() != "https" {
        return false;
    }
    let site = home
        .split_once('.')
        .map_or(home, |(_, rest)| if rest.contains('.') { rest } else { home });
    host == home || host == site || host.ends_with(&format!(".{site}"))
}

/// Messengers put the number of unread chats in front of their title: `(3) WhatsApp`.
fn unread_in_title(title: &str) -> u32 {
    title
        .trim_start()
        .strip_prefix('(')
        .and_then(|rest| rest.split_once(')'))
        .and_then(|(n, _)| n.trim_end_matches('+').parse().ok())
        .unwrap_or(0)
}

fn count_unread(app: &AppHandle, id: &str, count: u32) {
    let changed = {
        let state = app.state::<AppState>();
        let mut runtime = lock(&state.runtime);
        match runtime.unread.iter_mut().find(|u| u.id == id) {
            Some(entry) if entry.count != count => {
                entry.count = count;
                true
            }
            _ => false,
        }
    };
    if changed {
        emit_unread(app);
    }
}

fn emit_unread(app: &AppHandle) {
    let unread = lock(&app.state::<AppState>().runtime).unread.clone();
    let _ = app.emit("messages:unread", unread);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        text.parse().unwrap()
    }

    #[test]
    fn reads_the_number_of_unread_chats() {
        assert_eq!(unread_in_title("(3) WhatsApp"), 3);
        assert_eq!(unread_in_title("(99+) Chat"), 99);
        assert_eq!(unread_in_title("WhatsApp"), 0);
        assert_eq!(unread_in_title("(new) x"), 0);
        assert_eq!(unread_in_title("(3"), 0);
    }

    #[test]
    fn only_the_service_stays_in_the_window() {
        let home = url("https://web.whatsapp.com/");
        assert!(same_service(&home, &url("https://web.whatsapp.com/chat")));
        assert!(same_service(&home, &url("https://static.whatsapp.com/x")));
        assert!(!same_service(&home, &url("http://web.whatsapp.com/")));
        assert!(!same_service(&home, &url("https://whatsapp.com.evil.example/")));
        assert!(!same_service(&home, &url("https://evilwhatsapp.com/")));
        assert!(!same_service(&home, &url("file:///C:/Windows/win.ini")));
        assert!(!same_service(&home, &url("javascript:alert(1)")));
        let short = url("https://example.com/");
        assert!(!same_service(&short, &url("https://other.com/")), "a top level domain is no site");
    }
}
