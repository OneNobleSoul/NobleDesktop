//! Separate window for web pages whose pictures can go on a board.
//!
//! The page counts as hostile. It reaches no command, and the most it can cause is that a picture is
//! added: this window accepts downloads, looks into the finished file and limits how many there are.
//! `web.js` shows a button over pictures that starts such a download.

use std::collections::VecDeque;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use noble_core::boards::MAX_PICTURE_BYTES;
use serde_json::json;
use tauri::webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, PermissionKind, PermissionResponse};
use tauri::{AppHandle, Manager, Url, Webview, WebviewWindow};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::messages::remote_window;
use crate::state::{lock, AppState};
use crate::windows::bring_to_front;
use crate::{boards, crashes, discreet, tray, worker};

pub const WEB: &str = "web";

/// Title while nobody else may see which page is open.
const NEUTRAL: &str = "NobleDesktop Web";

const SCRIPT: &str = include_str!("web.js");

/// Opens a page, in the window that is already there if possible.
pub fn open(app: &AppHandle, address: &str) -> Result<()> {
    let url = complete(address).ok_or_else(|| AppError::msg("this is not a web address"))?;
    let (done, result) = channel();
    worker::queue(app, move |app| {
        let _ = done.send(match app.get_webview_window(WEB) {
            Some(window) => window.navigate(url).map_err(AppError::from).and_then(|()| bring_to_front(&window)),
            None => create(app, url).and_then(|window| bring_to_front(&window)),
        });
    });
    result
        .recv()
        .unwrap_or_else(|_| Err(AppError::msg("the window could not be opened")))
}

/// Turns what people type into an address, `example.org` as well as a complete one.
fn complete(address: &str) -> Option<Url> {
    let address = address.trim();
    let url: Url = if address.contains("://") {
        address.parse()
    } else {
        format!("https://{address}").parse()
    }
    .ok()?;
    let host = url.host_str()?;
    let is_name = host.contains(['.', ':']) || host == "localhost";
    (is_web(&url) && is_name && url.username().is_empty()).then_some(url)
}

/// Pages from the web, but none of the addresses below which the app serves its own content.
fn is_web(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|host| !host.ends_with(".localhost"))
}

/// Besides pages this lets through what a page has made itself, the pictures of our button too.
fn may_show(url: &Url) -> bool {
    is_web(url) || matches!(url.scheme(), "blob" | "about")
}

fn create(app: &AppHandle, url: Url) -> Result<WebviewWindow> {
    let state = app.state::<AppState>();
    let texts = if tray::is_german(&state.settings()) { &GERMAN } else { &ENGLISH };
    let button = json!({ "add": texts.add, "busy": texts.busy, "refused": texts.refused, "large": texts.failed });
    let same = app.clone();
    let downloads = Mutex::new(Downloads::default());
    let window = remote_window(app, WEB, url, state.paths.data.join(WEB))
        .title("NobleDesktop")
        .inner_size(1120.0, 780.0)
        .initialization_script(SCRIPT.replace("(TEXTS)", &format!("({button})")))
        .on_navigation(may_show)
        .on_new_window(move |target, _| {
            if let Some(window) = same.get_webview_window(WEB).filter(|_| is_web(&target)) {
                let _ = window.navigate(target);
            }
            NewWindowResponse::Deny
        })
        .on_permission_request(|_, kind| match kind {
            // Several pictures in a row. `Downloads` watches over the number.
            PermissionKind::AutomaticDownloads => PermissionResponse::Allow,
            _ => PermissionResponse::Deny,
        })
        .on_page_load(|window, page| match page.event() {
            PageLoadEvent::Started => show_title(&window, page.url(), ""),
            PageLoadEvent::Finished => discreet::page_loaded(&window),
        })
        .on_document_title_changed(|window, title| {
            if let Ok(url) = window.url() {
                show_title(&window, &url, &title);
            }
        })
        .on_download(move |webview, event| match event {
            DownloadEvent::Requested { url, destination } => {
                let idle = Duration::from_millis(noble_win::input::idle_ms());
                match lock(&downloads).begin(url.as_str(), destination, idle, Instant::now()) {
                    Ok(path) => {
                        *destination = path;
                        true
                    }
                    Err(refused) => {
                        tell(&webview, texts, refused);
                        false
                    }
                }
            }
            DownloadEvent::Finished { url, path, success } => {
                if let Some(path) = lock(&downloads).end(url.as_str(), path.as_deref()) {
                    tauri::async_runtime::spawn_blocking(move || {
                        let answer = if success { take(&webview, &path) } else { Answer::Failed };
                        let _ = std::fs::remove_file(&path);
                        tell(&webview, texts, answer);
                    });
                }
                true
            }
            _ => false,
        })
        .build()?;
    limit_size(&window);
    crashes::watch(&window);
    Ok(window)
}

/// There is no address bar, so the title says where the page comes from.
fn show_title(window: &WebviewWindow, url: &Url, title: &str) {
    discreet::set_title(window, &title_of(url, title), NEUTRAL);
}

fn title_of(url: &Url, title: &str) -> String {
    // The origin also knows the site behind a `blob:` address.
    let origin = url.origin().ascii_serialization();
    let Some((scheme, host)) = origin.split_once("://") else {
        return "NobleDesktop".into();
    };
    let warning = if scheme == "https" { "" } else { "http://" };
    let site = format!("{warning}{}", end_of(host));
    match title.trim() {
        "" => site,
        title => format!("{site} · {}", title.chars().take(120).collect::<String>()),
    }
}

/// Windows cuts long titles off at the end, but the end of a host says whose page it is.
fn end_of(host: &str) -> String {
    const MAX: usize = 40;
    // Written in ASCII, so every place is one between two characters.
    let Some(from) = host.len().checked_sub(MAX).filter(|from| *from > 0) else {
        return host.into();
    };
    let end = &host[from..];
    // Starts with a whole part of the name if possible.
    let end = end
        .split_once('.')
        .map(|(_, rest)| rest)
        .filter(|rest| rest.contains('.'))
        .unwrap_or(end);
    format!("…{end}")
}

// Downloads -------------------------------------------------------------------

/// Extensions of pictures the board can read. The content is checked later all the same.
const PICTURES: [&str; 8] = ["png", "jpg", "jpeg", "jpe", "jfif", "webp", "gif", "bmp"];

/// Most downloads within a time. Enough for quick collecting, too few to flood the board.
const LIMITS: [(usize, Duration); 2] = [(15, Duration::from_secs(60)), (240, Duration::from_secs(3600))];

const MAX_AT_ONCE: usize = 4;

/// A download that takes longer no longer blocks the next ones.
const PATIENCE: Duration = Duration::from_secs(300);

/// Whoever clicks on pictures has just used the mouse. A page that is left alone gets nothing through.
const MAX_IDLE: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Added,
    NoPicture,
    Unreadable,
    TooMany,
    Failed,
    Full,
}

struct Running {
    url: String,
    path: PathBuf,
    begun: Instant,
}

#[derive(Default)]
struct Downloads {
    running: Vec<Running>,
    begun: VecDeque<Instant>,
}

impl Downloads {
    /// Returns where the file goes, or why it is refused.
    fn begin(&mut self, url: &str, suggested: &Path, idle: Duration, now: Instant) -> std::result::Result<PathBuf, Answer> {
        let extension = suggested
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !PICTURES.contains(&extension.as_str()) {
            return Err(match extension.as_str() {
                "avif" | "svg" | "ico" | "tif" | "tiff" | "heic" | "jxl" => Answer::Unreadable,
                _ => Answer::NoPicture,
            });
        }
        let [_, (_, longest)] = LIMITS;
        self.begun.retain(|at| now.duration_since(*at) < longest);
        let within = |time: Duration| self.begun.iter().filter(|at| now.duration_since(**at) < time).count();
        let busy = self.running.iter().filter(|r| now.duration_since(r.begun) < PATIENCE).count();
        if busy >= MAX_AT_ONCE || idle > MAX_IDLE || LIMITS.iter().any(|(most, time)| within(*time) >= *most) {
            return Err(Answer::TooMany);
        }
        self.begun.push_back(now);
        let name = format!("nobledesktop-{}.{extension}", noble_core::store::new_id());
        let path = std::env::temp_dir().join(name);
        self.running.push(Running {
            url: url.to_owned(),
            path: path.clone(),
            begun: now,
        });
        Ok(path)
    }

    /// Where the file went. `None` for a download that was refused. The path is only known when the
    /// download has succeeded, the address alone may belong to several.
    fn end(&mut self, url: &str, path: Option<&Path>) -> Option<PathBuf> {
        let find = |matches: &dyn Fn(&Running) -> bool| self.running.iter().position(matches);
        let index = find(&|r| Some(r.path.as_path()) == path).or_else(|| find(&|r| r.url == url))?;
        Some(self.running.swap_remove(index).path)
    }
}

/// Hands a finished file to the boards if it is a picture.
fn take(webview: &Webview, path: &Path) -> Answer {
    let bytes = match read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            log!("web window: {error}");
            return Answer::Failed;
        }
    };
    if bytes.len() > MAX_PICTURE_BYTES {
        return Answer::Failed;
    }
    if let Some(problem) = problem_of(&bytes) {
        return problem;
    }
    // Asked from Windows and not from the page, which could claim anything.
    let page = webview.url().map(source).unwrap_or_default();
    match boards::receive(webview.app_handle(), &bytes, &page) {
        Ok(()) => Answer::Added,
        Err(AppError::Core(noble_core::CoreError::Refused(_))) => Answer::Full,
        Err(error) => {
            log!("web window: {error}");
            Answer::Failed
        }
    }
}

/// A tiny file can hold a huge empty picture, which would fill the memory each time the board is open.
fn problem_of(bytes: &[u8]) -> Option<Answer> {
    match noble_image::probe(bytes) {
        Ok(info) if u64::from(info.width) * u64::from(info.height) <= noble_image::MAX_PIXELS => None,
        Ok(_) | Err(noble_image::ImageError::TooLarge) => Some(Answer::Failed),
        Err(_) => Some(Answer::Unreadable),
    }
}

/// Reads at most one byte more than allowed.
fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_PICTURE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Address that is kept with the picture. Endless parameters are cut off.
fn source(mut page: Url) -> String {
    const MAX: usize = 1000;
    if !is_web(&page) {
        return String::new();
    }
    let _ = page.set_username("");
    let _ = page.set_password(None);
    if page.as_str().len() > MAX {
        page.set_query(None);
        page.set_fragment(None);
    }
    Some(page.to_string()).filter(|text| text.len() <= MAX).unwrap_or_default()
}

/// The finished file is measured as well, but an endless one would have filled the disk by then.
#[cfg(windows)]
fn limit_size(window: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_4;
    use webview2_com::{BytesReceivedChangedEventHandler, DownloadStartingEventHandler};
    use windows::core::Interface;

    let limit = MAX_PICTURE_BYTES as i64;
    let watch = move |controller: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller| {
        // SAFETY: called on the thread of the window with interfaces it owns. The out parameters
        // are valid, and the browser holds on to the handlers.
        unsafe {
            controller.CoreWebView2()?.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
                &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    args.DownloadOperation()?.add_BytesReceivedChanged(
                        &BytesReceivedChangedEventHandler::create(Box::new(move |download, _| {
                            let Some(download) = download else { return Ok(()) };
                            let (mut received, mut total) = (0, 0);
                            download.BytesReceived(&mut received)?;
                            download.TotalBytesToReceive(&mut total)?;
                            if received.max(total) > limit {
                                download.Cancel()?;
                            }
                            Ok(())
                        })),
                        &mut 0,
                    )
                })),
                &mut 0,
            )
        }
    };
    let result = window.with_webview(move |webview| {
        if let Err(error) = watch(webview.controller()) {
            log!("web window: {error}");
        }
    });
    if let Err(error) = result {
        log!("web window: {error}");
    }
}

#[cfg(not(windows))]
fn limit_size(_window: &WebviewWindow) {}

// Texts -----------------------------------------------------------------------

struct Texts {
    add: &'static str,
    busy: &'static str,
    /// The site does not hand out the picture.
    refused: &'static str,
    added: &'static str,
    no_picture: &'static str,
    unreadable: &'static str,
    too_many: &'static str,
    failed: &'static str,
    full: &'static str,
}

const GERMAN: Texts = Texts {
    add: "Auf die Pinnwand",
    busy: "Wird geholt",
    refused: "Diese Seite gibt das Bild nicht direkt heraus. Klick es mit rechts an und wähle „Bild speichern unter“, dann landet es auch auf der Pinnwand.",
    added: "Das Bild liegt für deine Pinnwand bereit.",
    no_picture: "Hier kommen nur Bilder an. Andere Dateien lädst du mit deinem Browser.",
    unreadable: "Dieses Bildformat kann die Pinnwand nicht lesen.",
    too_many: "Das waren viele Bilder auf einmal. Warte kurz und versuch es noch mal.",
    failed: "Das Bild ließ sich nicht laden. Mehr als 40 MB oder 64 Megapixel sind zu viel.",
    full: "Hier warten schon viele Bilder. Öffne zuerst deine Pinnwand.",
};

const ENGLISH: Texts = Texts {
    add: "Add to board",
    busy: "Fetching",
    refused:
        "This site does not hand out the picture directly. Right-click it and choose \"Save image as\", then it goes to your board as well.",
    added: "The picture is ready for your board.",
    no_picture: "Only pictures arrive here. Use your browser for other files.",
    unreadable: "The board cannot read this kind of picture.",
    too_many: "That was a lot of pictures at once. Wait a moment and try again.",
    failed: "The picture could not be loaded. More than 40 MB or 64 megapixels are too much.",
    full: "Many pictures are waiting already. Open your board first.",
};

/// Shows a message inside the page, `web.js` listens for it.
fn tell(webview: &Webview, texts: &Texts, answer: Answer) {
    let text = match answer {
        Answer::Added => texts.added,
        Answer::NoPicture => texts.no_picture,
        Answer::Unreadable => texts.unreadable,
        Answer::TooMany => texts.too_many,
        Answer::Failed => texts.failed,
        Answer::Full => texts.full,
    };
    let detail = json!({ "text": text, "bad": answer != Answer::Added });
    let _ = webview.eval(format!(
        "document.dispatchEvent(new CustomEvent('nobledesktop', {{ detail: {detail} }}))"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        text.parse().unwrap()
    }

    #[test]
    fn typed_addresses_are_completed() {
        for (typed, opened) in [
            (" example.org ", "https://example.org/"),
            ("example.org/bilder?q=a b", "https://example.org/bilder?q=a%20b"),
            ("http://example.org", "http://example.org/"),
            ("localhost:3000", "https://localhost:3000/"),
            ("http://192.168.0.2/", "http://192.168.0.2/"),
        ] {
            assert_eq!(complete(typed).map(String::from).as_deref(), Some(opened), "{typed}");
        }
        for bad in [
            "",
            "katzen",
            "zwei worte",
            "file:///C:/Windows/win.ini",
            "javascript:alert(1)",
            "data:text/html,x",
            "mailto:a@example.org",
            "https://bank.example@evil.example/",
            "http://media.localhost/1",
            "http://tauri.localhost/",
            "http://ipc.localhost/get_settings",
        ] {
            assert_eq!(complete(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_page_stays_on_the_web_and_shows_where_it_is_from() {
        assert!(may_show(&url("https://example.org/")));
        assert!(may_show(&url("blob:https://example.org/1")));
        for bad in [
            "http://media.localhost/1",
            "file:///C:/x.html",
            "ms-settings:display",
            "data:text/html,x",
        ] {
            assert!(!may_show(&url(bad)), "{bad}");
        }
        let title = |address: &str, title: &str| title_of(&url(address), title);
        assert_eq!(title("https://example.org/a", " Katzen "), "example.org · Katzen");
        assert_eq!(title("https://example.org/a", ""), "example.org");
        assert_eq!(title("blob:https://evil.example/1", "example.org"), "evil.example · example.org");
        assert_eq!(title("about:blank", "example.org"), "NobleDesktop");
    }

    #[test]
    fn the_title_never_hides_whose_page_it_is() {
        let title = |address: &str| title_of(&url(address), "Anmelden");
        assert_eq!(title("http://example.org/"), "http://example.org · Anmelden");
        let long = format!(
            "https://accounts.google.com.signin.v2.{}.evil.example/",
            ["identifier"; 12].join(".")
        );
        assert_eq!(title(&long), "…identifier.identifier.evil.example · Anmelden");
        let endless = format!("https://{}.example:8443/", "a".repeat(60));
        assert_eq!(title(&endless), format!("…{}.example:8443 · Anmelden", "a".repeat(27)));
        let fits = "https://bilder.archiv.museum-beispiel.example/";
        assert_eq!(title(fits), "bilder.archiv.museum-beispiel.example · Anmelden");
    }

    #[test]
    fn huge_pictures_are_refused() {
        // The header of a bitmap is enough to know its size.
        let bitmap = |side: u32| {
            let mut bytes = b"BM\0\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0".to_vec();
            bytes.extend([side.to_le_bytes(), side.to_le_bytes()].concat());
            bytes.extend([1, 0, 24, 0]);
            bytes.resize(54, 0);
            bytes
        };
        assert_eq!(problem_of(&bitmap(8_000)), None);
        assert_eq!(problem_of(&bitmap(8_001)), Some(Answer::Failed));
        assert_eq!(problem_of(&bitmap(17_000)), Some(Answer::Failed));
        assert_eq!(problem_of(b"<svg></svg>"), Some(Answer::Unreadable));
    }

    #[test]
    fn only_pictures_get_a_place_and_an_end() {
        let mut downloads = Downloads::default();
        let mut begin = |name: &str| downloads.begin(&format!("https://x/{name}"), Path::new(name), Duration::ZERO, Instant::now());
        for bad in ["setup.exe", "a.png.exe", "page.html", "noextension", "", "a.png "] {
            assert_eq!(begin(bad), Err(Answer::NoPicture), "{bad}");
        }
        assert_eq!(begin("a.avif"), Err(Answer::Unreadable));
        let path = begin(r"C:\Users\x\Downloads\Foto.JPG").unwrap();
        assert_eq!(path.parent(), Some(std::env::temp_dir().as_path()));
        assert_eq!(path.extension().unwrap(), "jpg");
        let again = begin(r"C:\Users\x\Downloads\Foto.JPG").unwrap();
        let address = r"https://x/C:\Users\x\Downloads\Foto.JPG";
        assert_eq!(downloads.end("https://x/setup.exe", None), None);
        assert_eq!(downloads.end(address, Some(&again)), Some(again));
        assert_eq!(downloads.end(address, None), Some(path));
        assert!(downloads.running.is_empty());
    }

    #[test]
    fn a_page_cannot_flood_the_board() {
        let (start, file) = (Instant::now(), Path::new("a.png"));
        let mut downloads = Downloads::default();
        let mut added = 0;
        // Ten attempts in every second for two hours.
        for tick in 0..72_000u64 {
            let now = start + Duration::from_millis(tick * 100);
            if downloads.begin("blob:x", file, Duration::ZERO, now).is_ok() {
                added += 1;
                downloads.end("blob:x", None).unwrap();
            }
        }
        assert_eq!(added, 2 * LIMITS[1].0);
        let later = start + Duration::from_secs(20_000);
        assert_eq!(
            downloads.begin("blob:x", file, Duration::from_secs(300), later),
            Err(Answer::TooMany),
            "nobody is there"
        );
        for _ in 0..MAX_AT_ONCE {
            assert!(downloads.begin("blob:x", file, Duration::ZERO, later).is_ok());
        }
        assert_eq!(downloads.begin("blob:x", file, Duration::ZERO, later), Err(Answer::TooMany));
        let much_later = later + PATIENCE;
        assert!(
            downloads.begin("blob:x", file, Duration::ZERO, much_later).is_ok(),
            "none came to an end"
        );
    }

    #[test]
    fn the_source_is_a_plain_address() {
        assert_eq!(source(url("https://me:secret@example.org/a?b=1#c")), "https://example.org/a?b=1#c");
        assert_eq!(
            source(url(&format!("https://example.org/a?b={}", "x".repeat(2000)))),
            "https://example.org/a"
        );
        assert_eq!(source(url(&format!("https://example.org/{}", "x".repeat(2000)))), "");
        assert_eq!(source(url("about:blank")), "");
    }

    #[test]
    fn the_script_takes_its_texts() {
        assert_eq!(SCRIPT.matches("(TEXTS)").count(), 1);
        assert!(SCRIPT.trim_end().ends_with("(TEXTS);"));
    }
}
