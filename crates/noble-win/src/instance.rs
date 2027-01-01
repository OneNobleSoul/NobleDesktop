//! Lets a second process end the running app and wait until it is really gone.
//!
//! The app holds a mutex as long as it lives and waits for an event. Windows releases the mutex
//! with the process, so this also works when the app crashes on its way out.

use std::time::Duration;

/// Marks this process as the running app. `quit` is called once another process asks for its end.
pub fn announce(name: &str, quit: impl FnOnce() + Send + 'static) {
    imp::announce(name, Box::new(quit));
}

/// Asks the app announced under this name to end and waits for it. Returns whether it is gone,
/// which is also true when none was running.
pub fn end_running(name: &str, limit: Duration) -> bool {
    imp::end_running(name, limit)
}

#[cfg(not(windows))]
mod imp {
    pub fn announce(_: &str, _: Box<dyn FnOnce() + Send>) {}

    pub fn end_running(_: &str, _: std::time::Duration) -> bool {
        true
    }
}

#[cfg(windows)]
mod imp {
    use std::time::Duration;
    use windows::core::{Owned, HSTRING};
    use windows::Win32::Foundation::{HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{
        CreateEventW, CreateMutexW, OpenEventW, OpenMutexW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE, INFINITE,
        SYNCHRONIZATION_SYNCHRONIZE,
    };

    /// Names of the event and the mutex. `Local` keeps the sessions of several users apart.
    fn names(name: &str) -> [HSTRING; 2] {
        [format!("Local\\{name}.quit").into(), format!("Local\\{name}.running").into()]
    }

    fn wait(handle: HANDLE, ms: u32) -> bool {
        // SAFETY: the callers own the handle and keep it open during the call.
        let result = unsafe { WaitForSingleObject(handle, ms) };
        // Abandoned means that the owner ended without letting go, which is the normal case here.
        result == WAIT_OBJECT_0 || result == WAIT_ABANDONED
    }

    pub fn announce(name: &str, quit: Box<dyn FnOnce() + Send>) {
        let [event, mutex] = names(name);
        // A mutex belongs to the thread that took it, so this thread has to stay.
        let _ = std::thread::Builder::new().name("instance".into()).spawn(move || {
            // SAFETY: the names are valid strings. Both handles live as long as the process.
            let (event, mutex) = unsafe {
                let Ok(event) = CreateEventW(None, false, false, &event) else {
                    return;
                };
                // Taken at once, so nobody can mistake a starting app for a closed one.
                let Ok(mutex) = CreateMutexW(None, true, &mutex) else { return };
                (event, mutex)
            };
            if wait(mutex, INFINITE) && wait(event, INFINITE) {
                quit();
            }
            loop {
                std::thread::park();
            }
        });
    }

    pub fn end_running(name: &str, limit: Duration) -> bool {
        let [event, mutex] = names(name);
        // SAFETY: the names are valid strings and `Owned` closes the handles.
        unsafe {
            let Ok(running) = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &mutex) else {
                return true;
            };
            let running = Owned::new(running);
            if let Ok(quit) = OpenEventW(EVENT_MODIFY_STATE, false, &event) {
                let quit = Owned::new(quit);
                let _ = SetEvent(*quit);
            }
            if !wait(*running, limit.as_millis().try_into().unwrap_or(INFINITE - 1)) {
                return false;
            }
        }
        // The mutex is free a moment before the process and its watcher have let go of their files.
        std::thread::sleep(Duration::from_millis(700));
        true
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn nothing_to_end() {
        assert!(end_running("NobleDesktop.test.none", Duration::from_secs(1)));
    }

    #[test]
    fn asks_and_waits_for_the_end() {
        let name = "NobleDesktop.test.running";
        let (asked, was_asked) = mpsc::channel();
        announce(name, move || asked.send(()).unwrap());
        // The other thread needs a moment to take the mutex.
        std::thread::sleep(Duration::from_millis(200));
        assert!(!end_running(name, Duration::from_millis(200)), "this process still lives");
        was_asked.recv_timeout(Duration::from_secs(20)).unwrap();
    }
}
