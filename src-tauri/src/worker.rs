//! One background thread for changes in Windows. They run in order and never block the UI.

use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::log::log;
use crate::state::lock;

type Job = Box<dyn FnOnce(&AppHandle) + Send>;

/// Empty once the app ends.
pub struct Worker(Mutex<Option<Sender<Job>>>);

impl Worker {
    pub fn start(app: AppHandle) -> Self {
        let (sender, receiver) = channel::<Job>();
        std::thread::Builder::new()
            .name("system-changes".into())
            .spawn(move || {
                for job in receiver {
                    // A failing change must not stop the ones after it.
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&app))).is_err() {
                        log!("a system change panicked");
                    }
                }
            })
            .expect("the system refuses to start a thread");
        Self(Mutex::new(Some(sender)))
    }
}

/// Queues work behind everything already waiting.
pub fn queue(app: &AppHandle, job: impl FnOnce(&AppHandle) + Send + 'static) {
    if let Some(jobs) = &*lock(&app.state::<Worker>().0) {
        let _ = jobs.send(Box::new(job));
    }
}

/// Waits until everything queued so far is done, at most `limit`.
pub fn drain(app: &AppHandle, limit: Duration) {
    let jobs = lock(&app.state::<Worker>().0).clone();
    wait(jobs, limit);
}

/// Like `drain`, but for good. The watching threads run until the process ends, and a change they
/// ask for now would take away again what the app gives back.
pub fn finish(app: &AppHandle, limit: Duration) {
    let jobs = lock(&app.state::<Worker>().0).take();
    wait(jobs, limit);
}

fn wait(jobs: Option<Sender<Job>>, limit: Duration) {
    let (done, wait) = channel();
    if let Some(jobs) = jobs {
        let _ = jobs.send(Box::new(move |_| {
            let _ = done.send(());
        }));
        let _ = wait.recv_timeout(limit);
    }
}
