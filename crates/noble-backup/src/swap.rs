//! Exchanges files by renaming them along a list that is on the disk before the first one moves.
//!
//! ```text
//! import/files      unpacked from the backup
//! import/plan.json  what to do with them, written last
//! import/new        files that had to be put together from both sides
//! import/swap.json  the list. From now on the exchange is completed or taken back
//! import/old        what was there before
//! undo              `import` after the exchange, with swap.json and old
//! ```
//!
//! Every state between two steps can be told from the files alone, so after a crash the same calls simply
//! go on. A step that Windows keeps refusing takes all earlier ones back.

use crate::write::files;
use noble_core::store::retry;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The steps that change the disk. In a test, each of them can be the last one before a crash.
pub trait Disk {
    /// Creates the folder of `to` when it is missing.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// The content is on the disk afterwards.
    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    /// A file or a folder with everything in it. No error when there is none.
    fn remove(&self, path: &Path) -> io::Result<()>;
}

/// Waits about five seconds for a file somebody has open. Virus scanners look at new files.
pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 0..25 {
        match retry(|| fs::rename(from, to)) {
            Err(error) if error.kind() != ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(100)),
            result => return result,
        }
    }
    fs::rename(from, to)
}

pub struct RealDisk;

impl Disk for RealDisk {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        if let Some(folder) = to.parent() {
            fs::create_dir_all(folder)?;
        }
        rename(from, to)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut file = File::create(path)?;
        file.write_all(bytes)?;
        file.sync_all()
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        let remove = || match fs::symlink_metadata(path) {
            Ok(found) if found.is_dir() => fs::remove_dir_all(path),
            Ok(_) => fs::remove_file(path),
            Err(error) => Err(error),
        };
        match retry(remove) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

/// Where a new file comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Origin {
    Files,
    New,
    /// The state before the last import.
    Undo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exchange {
    /// Below the data folder, with `/`.
    pub path: String,
    /// `None` only takes the file away. Such a file was there when the list was written.
    pub new: Option<Origin>,
}

/// The folders of an import below the data folder.
pub struct Places {
    pub data: PathBuf,
    pub import: PathBuf,
    pub undo: PathBuf,
}

impl Places {
    pub fn new(data: &Path) -> Self {
        Self {
            data: data.into(),
            import: data.join("import"),
            undo: data.join("undo"),
        }
    }

    pub fn plan(&self) -> PathBuf {
        self.import.join("plan.json")
    }

    pub fn list(&self) -> PathBuf {
        self.import.join("swap.json")
    }

    pub fn origin(&self, origin: Origin) -> PathBuf {
        match origin {
            Origin::Files => self.import.join("files"),
            Origin::New => self.import.join("new"),
            Origin::Undo => self.undo.join("old"),
        }
    }

    fn old(&self, file: &Exchange) -> PathBuf {
        self.import.join("old").join(&file.path)
    }

    fn new_one(&self, file: &Exchange) -> Option<PathBuf> {
        Some(self.origin(file.new?).join(&file.path))
    }
}

/// Puts every new file in place and the one before into `old`. What is done already is skipped, also
/// when the app has been running since.
pub fn exchange(disk: &dyn Disk, places: &Places, list: &[Exchange]) -> io::Result<()> {
    for file in list {
        let (current, old, new) = (places.data.join(&file.path), places.old(file), places.new_one(file));
        let is_waiting = new.as_ref().map_or(Ok(true), |new| new.try_exists())?;
        if is_waiting && current.try_exists()? && !old.try_exists()? {
            disk.rename(&current, &old)?;
        }
        if let Some(new) = new.filter(|_| is_waiting) {
            disk.rename(&new, &current)?;
        }
    }
    Ok(())
}

/// Takes back what [`exchange`] has done so far. The new files are where they were as well.
pub fn take_back(disk: &dyn Disk, places: &Places, list: &[Exchange]) -> io::Result<()> {
    for file in list.iter().rev() {
        let (current, old) = (places.data.join(&file.path), places.old(file));
        if let Some(new) = places.new_one(file) {
            if !new.try_exists()? && current.try_exists()? {
                disk.rename(&current, &new)?;
            }
        }
        if old.try_exists()? {
            disk.rename(&old, &current)?;
        }
    }
    Ok(())
}

/// After a completed exchange: `import` becomes the new `undo`, and the one before is deleted.
pub fn settle(disk: &dyn Disk, places: &Places) -> io::Result<()> {
    let gone = places.import.join("gone");
    if places.undo.try_exists()? {
        disk.remove(&gone)?;
        disk.rename(&places.undo, &gone)?;
    }
    for left in [gone, places.origin(Origin::Files), places.origin(Origin::New), places.plan()] {
        // Only costs space until the folder is deleted as a whole.
        let _ = disk.remove(&left);
    }
    disk.rename(&places.import, &places.undo)
}

/// Deletes what was prepared. An exchange in there is complete when the app runs, so it is settled first.
pub fn discard(disk: &dyn Disk, places: &Places) -> io::Result<()> {
    if places.list().try_exists()? {
        settle(disk, places)?;
    }
    // First the file that makes the rest count.
    disk.remove(&places.plan())?;
    disk.remove(&places.import)
}

/// The list when its file is damaged: everything that was moved away, to be taken back.
pub fn list_from_old(places: &Places) -> Vec<Exchange> {
    let old = places.import.join("old");
    let folders = ["", "looks/", "boards/", "boards/images/", "media/", "widgets/"];
    let found = folders.iter().flat_map(|folder| {
        files(&old.join(folder)).into_iter().map(move |(name, _)| Exchange {
            path: format!("{folder}{name}"),
            new: Some(Origin::New),
        })
    });
    found.collect()
}
