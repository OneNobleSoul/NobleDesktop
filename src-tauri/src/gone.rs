//! The toolkit learns from a window itself that it is gone. Explorer takes the wallpaper along when it ends,
//! and Windows tells the child of a foreign window nothing about that. The toolkit would keep the dead window
//! for good, and with it the name that the next one needs.

use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, EventLoopMessage};
use tauri_runtime::window::WindowEvent;
use tauri_runtime::RunEvent;
use tauri_runtime_wry::tao::event::Event;
use tauri_runtime_wry::tao::event_loop::{ControlFlow, EventLoopProxy, EventLoopWindowTarget};
use tauri_runtime_wry::{Context, EventLoopIterationContext, Message, Plugin, PluginBuilder, WebContextStore};

use crate::error::{AppError, Result};
use crate::state::lock;

/// Labels of the dead windows that the toolkit still knows.
static DEAD: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Does the work of [`forget`] on the main thread. Belongs into `App::wry_plugin`.
pub struct Cleaner;

impl PluginBuilder<EventLoopMessage> for Cleaner {
    type Plugin = Self;

    fn build(self, _: Context<EventLoopMessage>) -> Self {
        self
    }
}

impl Plugin<EventLoopMessage> for Cleaner {
    fn on_event(
        &mut self,
        _: &Event<Message<EventLoopMessage>>,
        _: &EventLoopWindowTarget<Message<EventLoopMessage>>,
        _: &EventLoopProxy<Message<EventLoopMessage>>,
        _: &mut ControlFlow,
        context: EventLoopIterationContext<'_, EventLoopMessage>,
        _: &WebContextStore,
    ) -> bool {
        for label in std::mem::take(&mut *lock(&DEAD)) {
            let id = context
                .windows
                .0
                .borrow()
                .iter()
                .find(|(_, w)| w.label() == label)
                .map(|(id, _)| *id);
            let Some(id) = id else { continue };
            // The same two steps as for a window that reports its end.
            let event = WindowEvent::Destroyed;
            (context.callback)(RunEvent::WindowEvent { label, event });
            let window = context.windows.0.borrow_mut().remove(&id);
            // Closes the page as well, and that may look at the other windows.
            drop(window);
        }
        false
    }
}

/// Makes the name of a dead window free again. Must not be called on the main thread.
pub fn forget(app: &AppHandle, label: &str) -> Result<()> {
    lock(&DEAD).push(label.to_owned());
    let (done, wait) = channel();
    // The cleaner sees the event for this task before the task runs.
    app.run_on_main_thread(move || {
        let _ = done.send(());
    })?;
    wait.recv_timeout(Duration::from_secs(5))
        .map_err(|_| AppError::msg("the dead window is still registered"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
    use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

    const LABEL: &str = "wallpaper-0";

    fn open(app: &AppHandle) -> tauri::Result<WebviewWindow> {
        let page = WebviewUrl::External("about:blank".parse().unwrap());
        let data = std::env::temp_dir().join("nobledesktop-gone");
        WebviewWindowBuilder::new(app, LABEL, page)
            .data_directory(data)
            .visible(false)
            .build()
    }

    /// Runs the check beside an app without any of our own windows and services.
    fn beside_an_app(check: fn(&AppHandle)) {
        let mut app = tauri::Builder::default()
            .any_thread()
            .build(tauri::generate_context!(test = true))
            .unwrap();
        app.wry_plugin(Cleaner);
        let handle = app.handle().clone();
        let checks = std::thread::spawn(move || {
            let result = catch_unwind(AssertUnwindSafe(|| check(&handle)));
            handle.exit(0);
            result
        });
        app.run_return(|_, event| {
            if let tauri::RunEvent::ExitRequested { api, code: None, .. } = event {
                api.prevent_exit();
            }
        });
        if let Err(panic) = checks.join().unwrap() {
            resume_unwind(panic);
        }
    }

    #[cfg(not(windows))]
    #[test]
    #[ignore = "needs a display"]
    fn a_forgotten_window_leaves_its_name_with_a_display() {
        beside_an_app(|app| {
            open(app).unwrap();
            assert!(open(app).is_err(), "the name is taken");
            for _ in 0..3 {
                forget(app, LABEL).unwrap();
                assert!(app.get_webview_window(LABEL).is_none());
                open(app).unwrap();
                assert!(app.get_webview_window(LABEL).unwrap().title().is_ok(), "the new one answers");
            }
            forget(app, "never-there").unwrap();
            assert!(app.get_webview_window(LABEL).is_some());
        });
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "ends Explorer"]
    fn the_wallpaper_can_follow_explorer_on_real_windows() {
        use crate::windows::{handle, is_dead};
        use noble_win::desktop::{attach_wallpaper, is_attached};
        use noble_win::monitors::Rect;
        use std::process::{Command, Stdio};
        use std::thread::sleep;

        fn wait(seconds: u32, mut is_done: impl FnMut() -> bool) -> bool {
            (0..4 * seconds).any(|_| {
                sleep(Duration::from_millis(250));
                is_done()
            })
        }
        /// The tests after this one need Explorer, also when this one fails.
        struct Shell;
        impl Drop for Shell {
            fn drop(&mut self) {
                let is_back = |seconds| wait(seconds, || noble_win::taskbar::id() != 0);
                // A second one beside the one that Windows starts would only open a folder.
                if !is_back(15) {
                    let mut start = Command::new("cmd");
                    start.args(["/c", "start", "explorer.exe"]);
                    let _ = start.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
                    is_back(30);
                }
            }
        }
        /// Like `Desktop::health()`, in case the desktop is not ready at once.
        fn attach(window: &WebviewWindow, seconds: u32) -> bool {
            wait(seconds, || {
                let _ = attach_wallpaper(handle(window), &Rect::new(0, 0, 200, 200));
                is_attached(handle(window))
            })
        }

        beside_an_app(|app| {
            let first = open(app).unwrap();
            assert!(attach(&first, 20), "behind the icons");
            assert!(!is_dead(&first));

            let shell = Shell;
            // After `taskkill` Windows might not start it again.
            let end = ["-NoProfile", "-Command", "Stop-Process -Name explorer -Force"];
            println!("Explorer ends: {}", Command::new("pwsh").args(end).status().unwrap());
            assert!(wait(10, || is_dead(&first)), "Explorer takes it along");
            sleep(Duration::from_secs(2));
            println!("the toolkit still knows it: {}", app.get_webview_window(LABEL).is_some());

            forget(app, LABEL).unwrap();
            let second = open(app).unwrap();
            drop(shell);
            assert!(attach(&second, 60), "behind the new icons");
            assert!(!is_dead(&second));
        });
    }
}
