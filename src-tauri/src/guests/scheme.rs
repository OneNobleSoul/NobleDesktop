//! The scheme `widget`. The widget in slot 3 lives at `http://widget.w3.localhost/<id>/`.
//!
//! An address of its own gives each widget its own process. Tauri only takes `http://widget.localhost`
//! for one of our pages, so these are foreign to it and can call no command.

use noble_core::guests::{mime, GuestStore, SLOTS};
use serde_json::json;
use tauri::http::header::{
    ACCESS_CONTROL_ALLOW_ORIGIN, CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
    X_DNS_PREFETCH_CONTROL,
};
use tauri::http::{Method, Request, Response, StatusCode, Uri};
use tauri::{Emitter, Manager, Runtime, UriSchemeContext, UriSchemeResponder};

use super::flood::{self, Verdict};
use super::{is_supported, webview};
use crate::log::log;
use crate::media::failure;
use crate::state::{lock, AppState};

pub const SCHEME: &str = "widget";

/// Lets a page connect to its own address and nowhere else. The policy below does not cover everything:
/// without this header WebRTC and links with `preconnect` still reach other computers.
pub(super) const ALLOWLIST: (&str, &str) = ("connection-allowlist", "(response-origin)");

/// What every page loads to talk to the desk.
const SCRIPT_PATH: &str = "/noble-1.js";
const SCRIPT: &str = include_str!("../../../ui/src/lib/widgets/guest/noble-1.js");

/// Where our own pages come from, the only ones that may frame a widget.
const fn own_pages(is_dev: bool) -> &'static str {
    if is_dev {
        "http://tauri.localhost http://localhost:1420"
    } else {
        "http://tauri.localhost"
    }
}

pub fn is_desk(label: &str) -> bool {
    label.starts_with("desk-")
}

/// Answers the pages of widgets. 403 unless the window is a desk and [`is_supported`], 404 for everything that
/// is not a file of the widget in this slot. Above 300 requests of a window and slot in 10 seconds it answers
/// 429 and sends `guest:flood` once to that window. Never writes a path into the log.
pub fn serve<R: Runtime>(context: UriSchemeContext<'_, R>, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let label = context.webview_label().to_owned();
    if !may_ask(&label, webview(), cfg!(windows)) {
        return responder.respond(failure(StatusCode::FORBIDDEN));
    }
    let Some(slot) = slot(request.uri()) else {
        return responder.respond(failure(StatusCode::NOT_FOUND));
    };
    let app = context.app_handle().clone();
    match flood::count(&label, slot) {
        // The widgets may be busy with the disk, and this is the thread of our windows.
        Verdict::Serve => {
            tauri::async_runtime::spawn_blocking(move || {
                let response = answer(&lock(&app.state::<AppState>().guests), slot, &request);
                responder.respond(response);
            });
        }
        Verdict::Stop => {
            responder.respond(failure(StatusCode::TOO_MANY_REQUESTS));
            tauri::async_runtime::spawn_blocking(move || {
                let id = lock(&app.state::<AppState>().guests).id_in(slot).map(str::to_owned);
                // A page may outlive its widget for a moment, and then there is nothing to halt.
                let Some(id) = id else { return };
                if let Err(error) = app.emit_to(label, "guest:flood", json!({ "id": id })) {
                    log!("guest:flood: {error}");
                }
            });
        }
        Verdict::Refuse => responder.respond(failure(StatusCode::TOO_MANY_REQUESTS)),
    }
}

/// Only desks show widgets. Every other window would give them more than they need.
fn may_ask(label: &str, webview: &str, is_windows: bool) -> bool {
    is_desk(label) && is_supported(webview, is_windows)
}

/// The number in `w3.localhost`. The library takes the name of the scheme off.
pub(super) fn slot(uri: &Uri) -> Option<u32> {
    let host = uri.host()?;
    let slot = host.strip_prefix('w')?.strip_suffix(".localhost")?.parse().ok()?;
    // There is exactly one way to write each address.
    (slot < SLOTS && host == format!("w{slot}.localhost") && uri.port().is_none()).then_some(slot)
}

pub(super) fn answer(guests: &GuestStore, slot: u32, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let uri = request.uri();
    let page = || {
        // Something after a question mark could tell one widget what another one has asked for.
        if request.method() != Method::GET || uri.query().is_some() {
            return None;
        }
        if uri.path() == SCRIPT_PATH {
            let id = guests.id_in(slot)?;
            return Some((mime(SCRIPT_PATH)?, id, SCRIPT.as_bytes()));
        }
        let (id, path) = uri.path().strip_prefix('/')?.split_once('/')?;
        Some((mime(path)?, id, guests.read(slot, id, path)?))
    };
    page().map_or_else(
        || failure(StatusCode::NOT_FOUND),
        |(kind, id, content)| success(kind, slot, id, content),
    )
}

fn success(kind: &str, slot: u32, id: &str, content: &[u8]) -> Response<Vec<u8>> {
    Response::builder()
        .header(CONTENT_TYPE, kind)
        .header(CONTENT_SECURITY_POLICY, policy(slot, id, tauri::is_dev()))
        .header(ALLOWLIST.0, ALLOWLIST.1)
        .header(X_DNS_PREFETCH_CONTROL, "off")
        .header(REFERRER_POLICY, "no-referrer")
        .header(X_CONTENT_TYPE_OPTIONS, "nosniff")
        // The sandbox takes its origin from the page, and then its own fonts and modules count as foreign.
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        // After an update the same address has another content.
        .header(CACHE_CONTROL, "no-store")
        .body(content.to_vec())
        .unwrap_or_else(|_| failure(StatusCode::INTERNAL_SERVER_ERROR))
}

/// The page may use its own files and nothing else. `sandbox` also holds when it is not in our frame.
fn policy(slot: u32, id: &str, is_dev: bool) -> String {
    let origin = format!("http://{SCHEME}.w{slot}.localhost");
    let own = format!("{origin}/{id}/");
    format!(
        "sandbox allow-scripts; default-src 'none'; script-src {own} {origin}{SCRIPT_PATH} 'unsafe-inline'; \
         style-src {own} 'unsafe-inline'; img-src {own} data: blob:; font-src {own} data:; connect-src 'none'; \
         worker-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'; frame-ancestors {}",
        own_pages(is_dev)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use noble_core::guests::Package;
    use noble_core::store::new_id;
    use std::path::Path;

    /// Both test widgets, the loop in slot 0 and the probe in slot 1.
    fn store() -> GuestStore {
        let data = std::env::temp_dir().join(format!("nobledesktop-guests-{}", new_id()));
        let mut store = GuestStore::open(&data);
        for name in ["guest-loop", "guest-probe"] {
            let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools").join(name);
            store.install(&Package::from_folder(&folder).unwrap(), false).unwrap();
        }
        // From now on it answers from memory.
        std::fs::remove_dir_all(data).unwrap();
        store
    }

    fn ask(store: &GuestStore, address: &str) -> Response<Vec<u8>> {
        let request = Request::builder().uri(address).body(Vec::new()).unwrap();
        slot(request.uri()).map_or_else(|| failure(StatusCode::NOT_FOUND), |slot| answer(store, slot, &request))
    }

    #[test]
    fn only_desks_may_ask() {
        assert!(may_ask("desk-0", "152.0.1.1", true));
        for label in [
            "hub",
            "dock-0",
            "wallpaper-0",
            "overlay-0",
            "message-whatsapp",
            "web",
            "mydesk-0",
            "",
        ] {
            assert!(!may_ask(label, "152.0.1.1", true), "{label}");
        }
        assert!(!may_ask("desk-0", "151.0.1.1", true));
        assert!(!may_ask("desk-0", "152.0.1.1", false));
    }

    #[test]
    fn a_page_gets_its_files_and_every_header() {
        let store = store();
        let page = ask(&store, "widget://w1.localhost/noble-probe/index.html");
        assert_eq!(page.status(), StatusCode::OK);
        assert_eq!(page.body(), &store.read(1, "noble-probe", "index.html").unwrap());
        let headers: Vec<(&str, &str)> = page
            .headers()
            .iter()
            .map(|(name, value)| (name.as_str(), value.to_str().unwrap()))
            .collect();
        let policy = policy(1, "noble-probe", true);
        assert_eq!(
            headers,
            [
                ("content-type", "text/html; charset=utf-8"),
                ("content-security-policy", policy.as_str()),
                ("connection-allowlist", "(response-origin)"),
                ("x-dns-prefetch-control", "off"),
                ("referrer-policy", "no-referrer"),
                ("x-content-type-options", "nosniff"),
                ("access-control-allow-origin", "*"),
                ("cache-control", "no-store"),
            ]
        );
        for address in ["widget://w1.localhost/noble-1.js", "widget://w0.localhost/noble-1.js"] {
            let script = ask(&store, address);
            assert_eq!((script.status(), script.body().as_slice()), (StatusCode::OK, SCRIPT.as_bytes()));
            assert!(script.headers().contains_key(ALLOWLIST.0));
        }
    }

    #[test]
    fn the_policy_names_only_the_own_address() {
        assert_eq!(
            policy(3, "uhr", false),
            "sandbox allow-scripts; default-src 'none'; \
             script-src http://widget.w3.localhost/uhr/ http://widget.w3.localhost/noble-1.js 'unsafe-inline'; \
             style-src http://widget.w3.localhost/uhr/ 'unsafe-inline'; \
             img-src http://widget.w3.localhost/uhr/ data: blob:; \
             font-src http://widget.w3.localhost/uhr/ data:; \
             connect-src 'none'; worker-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'; \
             frame-ancestors http://tauri.localhost"
        );
    }

    #[test]
    fn everything_else_does_not_exist() {
        let store = store();
        for address in [
            "widget://w1.localhost/noble-probe/index.html?1",
            "widget://w1.localhost/noble-probe/index.html?",
            "widget://w1.localhost/noble-probe/missing.js",
            "widget://w1.localhost/noble-probe/",
            "widget://w1.localhost/noble-probe",
            "widget://w1.localhost/",
            "widget://w1.localhost/noble-probe/../noble-loop/index.html",
            "widget://w1.localhost/noble-probe/%69ndex.html",
            "widget://w1.localhost/noble-loop/index.html",
            "widget://w0.localhost/noble-probe/index.html",
            "widget://w1.localhost/noble-1.js?x",
            "widget://w2.localhost/noble-1.js",
            "widget://w32.localhost/noble-1.js",
            "widget://w01.localhost/noble-1.js",
            "widget://w+1.localhost/noble-1.js",
            "widget://w1.localhost:80/noble-1.js",
            "widget://w1.example.com/noble-1.js",
            "widget://x.w1.localhost/noble-1.js",
            "widget://localhost/noble-1.js",
        ] {
            assert_eq!(ask(&store, address).status(), StatusCode::NOT_FOUND, "{address}");
        }
        let address = "widget://w1.localhost/noble-probe/index.html";
        let post = Request::builder().method(Method::POST).uri(address).body(Vec::new()).unwrap();
        assert_eq!(answer(&store, 1, &post).status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn our_pages_may_frame_exactly_the_slots() {
        let config: serde_json::Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        let frames = config["app"]["security"]["csp"]["frame-src"].as_str().unwrap();
        let slots: Vec<String> = (0..SLOTS).map(|slot| format!("http://{SCHEME}.w{slot}.localhost")).collect();
        assert_eq!(frames.split(' ').collect::<Vec<_>>(), slots);
    }

    #[test]
    fn no_foreign_page_gets_rights() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities");
        for file in std::fs::read_dir(folder).unwrap() {
            let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
            let capability: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert!(capability.get("remote").is_none());
        }
    }
}
