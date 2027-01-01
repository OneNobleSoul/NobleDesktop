//! A small log file, because a windowed program has no console.
//!
//! It tells when the app starts and ends, when the monitors change, and what went wrong. Every line goes
//! through `noble_core::report::redact` first, because errors of Windows and of libraries can quote paths
//! and texts. Callers still leave out what is private: a title without quotes looks like any other word.

use std::fmt::Arguments;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use noble_core::report::redact;
use noble_win::folders::{self, Folder};

use crate::state::{lock, now_local};

const NAME: &str = "nobledesktop.log";
const OLD_NAME: &str = "nobledesktop.old.log";
const MAX_BYTES: u64 = 1024 * 1024;
/// Read from the end of each file for a report.
const MAX_TAIL: u64 = 128 * 1024;

static FILE: Mutex<Option<File>> = Mutex::new(None);

/// Opens the log. A file that got too large becomes `nobledesktop.old.log`.
pub fn open(dir: &Path) {
    let path = dir.join(NAME);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, dir.join(OLD_NAME));
    }
    *lock(&FILE) = OpenOptions::new().create(true).append(true).open(path).ok();
}

/// Names of the user and of this PC, which never stay in a line.
pub fn names() -> &'static [String] {
    static NAMES: OnceLock<Vec<String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        // With a Microsoft account the folder has another name than the user.
        let home = folders::path(Folder::Home).ok();
        let home = home.and_then(|home| Some(home.file_name()?.to_string_lossy().into_owned()));
        let names = [noble_win::system::user_name(), noble_win::system::computer_name()];
        names.into_iter().chain(home).filter(|name| !name.is_empty()).collect()
    })
}

/// The last lines of both files, oldest first. Empty when there are none.
pub fn tail(dir: &Path) -> String {
    [OLD_NAME, NAME]
        .iter()
        .map(|name| end_of(&dir.join(name)).unwrap_or_default())
        .collect()
}

fn end_of(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let skipped = file.metadata()?.len().saturating_sub(MAX_TAIL);
    file.seek(SeekFrom::Start(skipped))?;
    let mut bytes = Vec::new();
    file.take(MAX_TAIL).read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(match text.split_once('\n') {
        // The rest of a line could be the end of a path that nobody recognises any more.
        Some((_, rest)) if skipped > 0 => rest.to_owned(),
        None if skipped > 0 => String::new(),
        _ => text.into_owned(),
    })
}

/// Some services try again every few seconds. The same error is written once in ten minutes.
fn is_repeated(message: &str) -> bool {
    const PAUSE: Duration = Duration::from_secs(600);
    static RECENT: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());
    let mut recent = lock(&RECENT);
    recent.retain(|(_, at)| at.elapsed() < PAUSE);
    if recent.iter().any(|(text, _)| text == message) {
        return true;
    }
    if recent.len() < 100 {
        recent.push((message.to_owned(), Instant::now()));
    }
    false
}

pub fn write(message: Arguments<'_>) {
    let message = message.to_string();
    if is_repeated(&message) {
        return;
    }
    eprintln!("{message}");
    let message = redact(&message, names());
    if let Some(file) = lock(&FILE).as_mut() {
        let now = now_local();
        let _ = writeln!(
            file,
            "{} {:02}:{:02}:{:02} {message}",
            now.date(),
            now.hour(),
            now.minute(),
            now.second()
        );
    }
}

/// Writes one line to the log file.
macro_rules! log {
    ($($part:tt)*) => { $crate::log::write(format_args!($($part)*)) };
}
pub(crate) use log;

/// Records panics as well.
pub fn catch_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        write(format_args!("panic: {info}"));
        default(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tail_starts_with_a_whole_line() {
        let dir = std::env::temp_dir().join(format!("noble-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(tail(&dir), "");
        std::fs::write(dir.join(NAME), "new 1\nnew 2\n").unwrap();
        assert_eq!(tail(&dir), "new 1\nnew 2\n");
        // One byte more than is read, so the first line loses its start.
        let line = "0123456789abcde\n";
        std::fs::write(dir.join(OLD_NAME), format!("x{}", line.repeat(MAX_TAIL as usize / line.len()))).unwrap();
        let text = tail(&dir);
        assert!(text.ends_with("\nnew 1\nnew 2\n"));
        assert_eq!(text.lines().count() as u64, MAX_TAIL / line.len() as u64 - 1 + 2);
        assert!(text.starts_with(line));
        std::fs::write(dir.join(OLD_NAME), "y".repeat(MAX_TAIL as usize + 1)).unwrap();
        assert_eq!(tail(&dir), "new 1\nnew 2\n", "a line without an end");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
