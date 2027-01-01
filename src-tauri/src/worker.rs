//! One background thread for changes in Windows. They run in order and never block the UI.

use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;

use tauri::{AppHandle, Manager};

use crate::log::log;
use crate::state::lock;

type Job = Box<dyn FnOnce(&AppHandle) + Send>;

pub struct Worker(Mutex<Sender<Job>>);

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
        Self(Mutex::new(sender))
    }
}

/// Queues work behind everything already waiting.
pub fn queue(app: &AppHandle, job: impl FnOnce(&AppHandle) + Send + 'static) {
    let _ = lock(&app.state::<Worker>().0).send(Box::new(job));
}

/// Waits until everything queued so far is done, at most `limit`.
pub fn drain(app: &AppHandle, limit: std::time::Duration) {
    let (done, wait) = channel();
    queue(app, move |_| {
        let _ = done.send(());
    });
    let _ = wait.recv_timeout(limit);
}
