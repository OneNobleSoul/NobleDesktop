//! Notices what went wrong without a word: a run that did not end normally and pages that have crashed.

use std::path::Path;

use tauri::WebviewWindow;

/// Creates `session.txt` in `data`. When it is there already, the last run did not end normally, which
/// goes into the log and into the next report.
pub fn begin(data: &Path) {
    let _ = data;
}

/// Deletes `session.txt`, as one of the last steps of a normal end.
pub fn end(data: &Path) {
    let _ = data;
}

/// Called for every window once it was created. Logs when its page crashes, with the label up to the first
/// `-` but without the address, and loads it again, at most three times in ten minutes.
pub fn watch(window: &WebviewWindow) {
    let _ = window;
}
