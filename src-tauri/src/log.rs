//! A small log file, because a windowed program has no console.
//! It contains errors only, never clipboard contents, notes or window titles.

use std::fmt::Arguments;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;

use crate::state::{lock, now_local};

const NAME: &str = "nobledesktop.log";
const MAX_BYTES: u64 = 1024 * 1024;

static FILE: Mutex<Option<File>> = Mutex::new(None);

/// Opens the log. A file that got too large becomes `nobledesktop.old.log`.
pub fn open(dir: &Path) {
    let path = dir.join(NAME);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, dir.join("nobledesktop.old.log"));
    }
    *lock(&FILE) = OpenOptions::new().create(true).append(true).open(path).ok();
}

pub fn write(message: Arguments<'_>) {
    eprintln!("{message}");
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
