//! Windows for WhatsApp, Telegram and other web messengers.
//!
//! They load remote pages, so they are kept apart from the app: an own browser profile,
//! no capability and therefore no access to any command. The window for web pages in `web.rs`
//! is built the same way.

use std::path::PathBuf;
use std::time::Duration;

use noble_core::model::{MessageService, ModuleId, Settings};
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewWindowBuilder};
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindow, WindowEvent};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, AppState, Unread};
use crate::web::WEB;
use crate::windows::{bring_to_front, enabled, opening};
use crate::{crashes, discreet, worker};

const PREFIX: &str = "message-";

/// Unlike in our own windows, the protection of Windows against dangerous pages stays on here.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI";

/// True for windows with remote pages. They get nothing from the app, neither events nor files.
pub fn is_remote_window(label: &str) -> bool {
    label.starts_with(PREFIX) || label == WEB
}

/// Base of a window with a remote page. It starts hidden, [`bring_to_front`] shows it.
pub fn remote_window<'a>(
    app: &'a AppHandle,
    label: &str,
    url: Url,
    profile: PathBuf,
    (width, height): (f64, f64),
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    /// The size is the one of the page, without the title bar of Windows.
    const TITLE_BAR: f64 = 32.0;
    let ((width, height), (x, y)) = opening(app, width, height + TITLE_BAR);
    WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
        .inner_size(width, height - TITLE_BAR)
        .min_inner_size(420.0, 480.0)
        .position(x, y)
        .additional_browser_args(BROWSER_ARGS)
        .data_directory(profile)
        .visible(false)
        .focused(false)
        // The page brings its own drop area for files.
        .disable_drag_drop_handler()
}

/// What the log calls a service. The names and ids of own ones are nobody's business.
fn log_name(id: &str) -> String {
    if Settings::default().messages.iter().any(|service| service.id == id) {
        id.to_owned()
    } else {
        "own service".into()
    }
}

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
                if let Err(error) = create(app, service) {
                    log!("messages, {}: {error}", log_name(&service.id));
                }
            }
        }
    });
}

/// Marks the browser profile of a removed service. The mark outlives the app, in case the profile
/// cannot be deleted right away.
const REMOVED: &str = "removed";

/// Deletes logins and chats of services the user removed. Queued after [`reconcile`], which closes
/// their windows.
pub fn forget(app: &AppHandle, ids: Vec<String>) {
    worker::queue(app, move |app| {
        let paths = &app.state::<AppState>().paths;
        for id in &ids {
            let profile = paths.message_profile(id);
            if !profile.exists() {
                continue;
            }
            if let Err(error) = std::fs::write(profile.with_extension(REMOVED), []) {
                log!("messages, {}: the profile stays: {error}", log_name(id));
            }
        }
        delete_marked(app);
    });
}

pub fn delete_marked(app: &AppHandle) {
    let folder = app.state::<AppState>().paths.message_profile("");
    let marks: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == REMOVED))
        .collect();
    if marks.is_empty() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        for mark in marks {
            let profile = mark.with_extension("");
            let is_back = || {
                let settings = app.state::<AppState>().settings();
                settings.messages.iter().any(|s| Some(s.id.as_ref()) == profile.file_name())
            };
            // The browser of a closed window lets go of its files a little later.
            for _ in 0..10 {
                if is_back() || !profile.exists() || std::fs::remove_dir_all(&profile).is_ok() {
                    let _ = std::fs::remove_file(&mark);
                    break;
                }
                std::thread::sleep(Duration::from_secs(1));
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
        let window = match app.get_webview_window(&label(&service.id)) {
            Some(window) => Ok(window),
            None => create(app, &service),
        };
        if let Err(error) = window.and_then(|window| bring_to_front(&window)) {
            log!("messages, {}: {error}", log_name(&service.id));
        }
    });
    Ok(())
}

fn create(app: &AppHandle, service: &MessageService) -> Result<WebviewWindow> {
    let url: Url = service
        .url
        .parse()
        .map_err(|_| AppError::msg("invalid address of the message service"))?;
    if url.scheme() != "https" {
        return Err(AppError::msg("message services need https"));
    }
    let home = url.clone();
    let (id, name) = (service.id.clone(), service.name.clone());
    let profile = app.state::<AppState>().paths.message_profile(&service.id);
    let window = remote_window(app, &label(&service.id), url, profile, (1000.0, 720.0))
        .title(&service.name)
        // Otherwise a new message could not make a sound.
        .additional_browser_args(&format!("{BROWSER_ARGS} --autoplay-policy=no-user-gesture-required"))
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
        .on_page_load(|window, page| {
            if page.event() == PageLoadEvent::Finished {
                discreet::page_loaded(&window);
            }
        })
        .on_document_title_changed(move |window, title| {
            // May hold the name of a chat.
            discreet::set_title(&window, &title, &name);
            count_unread(window.app_handle(), &id, unread_in_title(&title));
        })
        .build()?;
    crashes::watch(&window);
    let hide = window.clone();
    window.on_window_event(move |event| {
        // Closing only hides, otherwise no new messages could be counted.
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = hide.hide();
        }
    });
    Ok(window)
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
        .map(|(_, rest)| rest)
        .filter(|rest| rest.contains('.') && !belongs_to_many(rest))
        .unwrap_or(home);
    host == home || host == site || host.ends_with(&format!(".{site}"))
}

/// Domains below which everybody can register a name, such as `co.uk` or `github.io`. Not complete,
/// but it covers national domains and the large hosting services.
fn belongs_to_many(domain: &str) -> bool {
    const HOSTING: [&str; 16] = [
        "amazonaws.com",
        "azurewebsites.net",
        "blogspot.com",
        "cloudfront.net",
        "firebaseapp.com",
        "fly.dev",
        "github.io",
        "gitlab.io",
        "herokuapp.com",
        "netlify.app",
        "ngrok.io",
        "onrender.com",
        "pages.dev",
        "vercel.app",
        "web.app",
        "workers.dev",
    ];
    let national = domain
        .split_once('.')
        .is_some_and(|(second, top)| second.len() <= 3 && top.len() == 2);
    national || HOSTING.contains(&domain)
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
    fn the_log_knows_no_own_services() {
        assert_eq!(log_name("whatsapp"), "whatsapp");
        assert_eq!(log_name("chat-with-somebody"), "own service");
        assert_eq!(log_name(""), "own service");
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
        for (home, other) in [
            ("https://chat.co.uk/", "https://evil.co.uk/"),
            ("https://chat.example.co.uk/", "https://evil.co.uk/"),
            ("https://team.github.io/", "https://evil.github.io/"),
        ] {
            assert!(!same_service(&url(home), &url(other)), "{home} {other}");
        }
        assert!(same_service(
            &url("https://messages.google.com/"),
            &url("https://accounts.google.com/")
        ));
        assert!(same_service(
            &url("https://chat.example.co.uk/"),
            &url("https://login.example.co.uk/")
        ));
        let short = url("https://example.com/");
        assert!(!same_service(&short, &url("https://other.com/")), "a top level domain is no site");
    }
}
