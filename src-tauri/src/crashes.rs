//! Notices what went wrong without a word: a run that did not end normally and pages that have crashed.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

use tauri::WebviewWindow;

use crate::log::log;
use crate::state::now_local;

const SESSION: &str = "session.txt";

static STARTED: OnceLock<Instant> = OnceLock::new();
static HAS_CRASHED: AtomicBool = AtomicBool::new(false);

/// Creates `session.txt` in `data`. When it is there already, the last run did not end normally, which
/// goes into the log and into the next report.
pub fn begin(data: &Path) {
    STARTED.get_or_init(Instant::now);
    let now = now_local();
    let line = format!(
        "{} {:02}:{:02}:{:02} with {}",
        now.date(),
        now.hour(),
        now.minute(),
        now.second(),
        env!("CARGO_PKG_VERSION")
    );
    if let Some(last) = exchange(&data.join(SESSION), &line) {
        HAS_CRASHED.store(true, Ordering::Relaxed);
        log!("the last run did not end normally, it began {last}");
    }
}

/// Writes the line and returns what was there before, one line of it.
fn exchange(path: &Path, line: &str) -> Option<String> {
    let last = match std::fs::read(path) {
        Ok(bytes) => Some(
            String::from_utf8_lossy(&bytes)
                .chars()
                .take_while(|c| *c != '\n')
                .take(60)
                .collect(),
        ),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        // There is something, whatever it is.
        Err(_) => Some("at an unknown time".into()),
    };
    if let Err(error) = std::fs::write(path, line) {
        log!("{SESSION}: {error}");
    }
    last
}

/// Deletes `session.txt`, as one of the last steps of a normal end.
pub fn end(data: &Path) {
    if let Err(error) = std::fs::remove_file(data.join(SESSION)) {
        log!("{SESSION}: {error}");
    }
}

pub fn has_crashed_before() -> bool {
    HAS_CRASHED.load(Ordering::Relaxed)
}

pub fn minutes_running() -> u64 {
    STARTED.get().map_or(0, |start| start.elapsed().as_secs() / 60)
}

/// How often a page was loaded again. One that always crashes would never stop.
#[cfg(any(windows, test))]
#[derive(Default)]
struct Reloads(Vec<Instant>);

#[cfg(any(windows, test))]
impl Reloads {
    /// Three times in ten minutes.
    fn may_try(&mut self, now: Instant) -> bool {
        self.0.retain(|at| now.saturating_duration_since(*at).as_secs() < 600);
        let may_try = self.0.len() < 3;
        if may_try {
            self.0.push(now);
        }
        may_try
    }
}

/// Called for every window once it was created. Logs when its page crashes, with the label up to the first
/// `-` but without the address, and loads it again, at most three times in ten minutes.
pub fn watch(window: &WebviewWindow) {
    // The rest of the label can be the id of a message service.
    let view = window.label().split('-').next().unwrap_or_default().to_owned();
    imp::watch(window, view);
}

#[cfg(windows)]
mod imp {
    use std::time::Instant;

    use tauri::WebviewWindow;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, ICoreWebView2ProcessFailedEventArgs, ICoreWebView2ProcessFailedEventArgs2, COREWEBVIEW2_PROCESS_FAILED_KIND,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED, COREWEBVIEW2_PROCESS_FAILED_REASON,
    };
    use webview2_com::ProcessFailedEventHandler;
    use windows::core::{Interface, Result};

    use super::Reloads;
    use crate::log::log;

    /// In the order of WebView2.
    const KINDS: [&str; 9] = [
        "the browser has ended",
        "the page has crashed",
        "the page does not react",
        "a frame has crashed",
        "a helper has ended",
        "the sandbox has ended",
        "the graphics process has ended",
        "a plugin has ended",
        "a plugin broker has ended",
    ];
    const REASONS: [&str; 7] = [
        "unexpected",
        "unresponsive",
        "terminated",
        "crashed",
        "launch failed",
        "out of memory",
        "profile deleted",
    ];

    fn named<'a>(names: &[&'a str], number: i32) -> &'a str {
        usize::try_from(number)
            .ok()
            .and_then(|at| names.get(at))
            .copied()
            .unwrap_or("unknown")
    }

    pub fn watch(window: &WebviewWindow, view: String) {
        let label = view.clone();
        let result = window.with_webview(move |webview| {
            let mut reloads = Reloads::default();
            let handler = ProcessFailedEventHandler::create(Box::new(move |page, args| {
                let (Some(page), Some(args)) = (page, args) else { return Ok(()) };
                if let Err(error) = failed(&view, &page, &args, &mut reloads) {
                    log!("crash in {view}: {error}");
                }
                Ok(())
            }));
            // SAFETY: called on the thread of the window with interfaces it owns. The browser holds on to
            // the handler.
            let added = unsafe {
                webview
                    .controller()
                    .CoreWebView2()
                    .and_then(|page| page.add_ProcessFailed(&handler, &mut 0))
            };
            if let Err(error) = added {
                log!("crashes of {label}: {error}");
            }
        });
        if let Err(error) = result {
            log!("crashes: {error}");
        }
    }

    fn failed(view: &str, page: &ICoreWebView2, args: &ICoreWebView2ProcessFailedEventArgs, reloads: &mut Reloads) -> Result<()> {
        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
        let mut reason = COREWEBVIEW2_PROCESS_FAILED_REASON::default();
        let mut code = 0;
        // SAFETY: called on the thread of the window while the event lasts. The out parameters are valid.
        unsafe {
            args.ProcessFailedKind(&mut kind)?;
            // Missing in older versions of WebView2. Then the kind alone has to do.
            if let Ok(more) = args.cast::<ICoreWebView2ProcessFailedEventArgs2>() {
                more.Reason(&mut reason)?;
                more.ExitCode(&mut code)?;
            }
        }
        log!(
            "crash in {view}: {}, {} (0x{code:08X})",
            named(&KINDS, kind.0),
            named(&REASONS, reason.0)
        );
        if kind != COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
            return Ok(());
        }
        if !reloads.may_try(Instant::now()) {
            log!("crash in {view}: the page is not loaded again");
            return Ok(());
        }
        // SAFETY: as above.
        unsafe { page.Reload() }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn watch(_window: &tauri::WebviewWindow, _view: String) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_run_without_an_end_is_noticed() {
        let dir = std::env::temp_dir().join(format!("noble-session-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(SESSION);
        assert_eq!(exchange(&path, "first"), None);
        assert_eq!(exchange(&path, "second").as_deref(), Some("first"));
        end(&dir);
        assert!(!path.exists());
        assert_eq!(exchange(&path, "third"), None);
        // Whatever is in there, the line in the log stays short.
        std::fs::write(&path, [b"a\xff".repeat(4000), b"\nmore".to_vec()].concat()).unwrap();
        assert_eq!(exchange(&path, "fourth").unwrap().chars().count(), 60);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_page_gets_three_tries_in_ten_minutes() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut reloads = Reloads::default();
        assert!(reloads.may_try(at(0)) && reloads.may_try(at(10)) && reloads.may_try(at(300)));
        assert!(!reloads.may_try(at(301)) && !reloads.may_try(at(599)));
        assert!(reloads.may_try(at(600)), "the first one is ten minutes ago");
        assert!(!reloads.may_try(at(605)));
    }
}
