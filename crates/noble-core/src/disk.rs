//! Disk usage: which folders and files take the most space.
//!
//! A drive can hold millions of files. Only folders become nodes of the tree, and each of them
//! remembers its largest files by name and all others as a sum.

use crate::{CoreError, Result};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs;
use std::io;
use std::ops::AddAssign;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

const LARGEST_FILES: usize = 50;
const MAX_CHILDREN: usize = 500;
const MAX_WORKERS: usize = 8;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// State of a running scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub files: u64,
    pub bytes: u64,
    /// Folder that was finished last.
    pub current: String,
}

/// A folder or file with its size. Mirror of `DiskNode` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskNode {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub files: u64,
    pub is_dir: bool,
    pub children: Vec<DiskNode>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Totals {
    bytes: u64,
    files: u64,
}

impl AddAssign for Totals {
    fn add_assign(&mut self, other: Self) {
        self.bytes += other.bytes;
        self.files += other.files;
    }
}

#[derive(Debug)]
struct Folder {
    name: Box<str>,
    /// Index of the parent, always smaller than the own one. The root points to itself.
    parent: usize,
    children: Vec<usize>,
    largest_files: Vec<(u64, Box<str>)>,
    other_files: Totals,
    /// Own files while scanning, the whole subtree afterwards.
    total: Totals,
}

impl Folder {
    fn new(name: Box<str>, parent: usize) -> Self {
        Self {
            name,
            parent,
            children: Vec::new(),
            largest_files: Vec::new(),
            other_files: Totals::default(),
            total: Totals::default(),
        }
    }
}

/// Result of a scan.
#[derive(Debug)]
pub struct Tree {
    root: PathBuf,
    /// The first one is the root.
    folders: Vec<Folder>,
    unreadable: u64,
}

/// Measures everything below `root`. Returns `None` when `cancel` was set.
///
/// `progress` runs on the calling thread about ten times per second and once at the end.
/// Symlinks and junctions are not followed, so nothing is counted twice and there are no loops.
/// Sizes are file sizes: compression and hard links make the real usage smaller.
pub fn scan(root: &Path, cancel: &AtomicBool, mut progress: impl FnMut(Progress)) -> Result<Option<Tree>> {
    if !root.is_absolute() {
        return Err(CoreError::Invalid(format!("{}: not an absolute path", root.display())));
    }
    // Folders further down may be unreadable, but without the first one there is nothing to show.
    fs::read_dir(root).map_err(|e| CoreError::io(root, e))?;

    let scanner = Scanner::new(root, cancel);
    thread::scope(|scope| {
        let wanted = thread::available_parallelism().map_or(2, usize::from).min(MAX_WORKERS);
        let mut workers = Vec::with_capacity(wanted);
        for _ in 0..wanted {
            match thread::Builder::new()
                .name("disk-scan".into())
                .spawn_scoped(scope, || scanner.work())
            {
                Ok(worker) => workers.push(worker),
                Err(e) if workers.is_empty() => return Err(CoreError::io(root, e)),
                Err(_) => break,
            }
        }
        while !workers.iter().all(|w| w.is_finished()) {
            thread::sleep(PROGRESS_INTERVAL);
            progress(scanner.progress());
        }
        Ok(())
    })?;
    if cancel.load(Relaxed) {
        return Ok(None);
    }
    progress(scanner.progress());
    Ok(Some(scanner.finish(root)))
}

/// Shared state of the worker threads.
struct Scanner<'a> {
    cancel: &'a AtomicBool,
    state: Mutex<State>,
    changed: Condvar,
    files: AtomicU64,
    bytes: AtomicU64,
    unreadable: AtomicU64,
}

struct State {
    folders: Vec<Folder>,
    /// Folders that still have to be listed. The newest goes first, which keeps this list short.
    open: Vec<(usize, PathBuf)>,
    /// Number of workers that may still add to `open`.
    busy: usize,
    current: PathBuf,
}

impl<'a> Scanner<'a> {
    fn new(root: &Path, cancel: &'a AtomicBool) -> Self {
        let name = root.file_name().unwrap_or(root.as_os_str()).to_string_lossy();
        Self {
            cancel,
            state: Mutex::new(State {
                folders: vec![Folder::new(name.into(), 0)],
                open: vec![(0, root.to_owned())],
                busy: 0,
                current: root.to_owned(),
            }),
            changed: Condvar::new(),
            files: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            unreadable: AtomicU64::new(0),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn work(&self) {
        while let Some((index, path)) = self.next_folder() {
            let listing = self.list(&path);
            let mut state = self.lock();
            state.busy -= 1;
            state.store(index, path, listing);
            drop(state);
            self.changed.notify_all();
        }
    }

    /// Waits for a folder to list. `None` means that the scan is over.
    fn next_folder(&self) -> Option<(usize, PathBuf)> {
        let mut state = self.lock();
        loop {
            if self.cancel.load(Relaxed) {
                return None;
            }
            if let Some(next) = state.open.pop() {
                state.busy += 1;
                return Some(next);
            }
            if state.busy == 0 {
                return None;
            }
            // The timeout is for `cancel`, which nobody announces.
            let woken = self.changed.wait_timeout(state, PROGRESS_INTERVAL);
            state = woken.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    fn list(&self, path: &Path) -> Listing {
        let mut listing = Listing::default();
        let mut read = || -> io::Result<()> {
            for entry in fs::read_dir(path)? {
                if self.cancel.load(Relaxed) {
                    break;
                }
                let entry = entry?;
                let Ok(metadata) = entry.metadata() else {
                    self.unreadable.fetch_add(1, Relaxed);
                    continue;
                };
                let name = || entry.file_name().to_string_lossy().into();
                if metadata.is_dir() {
                    listing.folders.push(name());
                } else if metadata.is_file() {
                    self.files.fetch_add(1, Relaxed);
                    self.bytes.fetch_add(metadata.len(), Relaxed);
                    listing.add_file(metadata.len(), name);
                }
            }
            Ok(())
        };
        if read().is_err() {
            self.unreadable.fetch_add(1, Relaxed);
        }
        listing
    }

    fn progress(&self) -> Progress {
        Progress {
            files: self.files.load(Relaxed),
            bytes: self.bytes.load(Relaxed),
            current: self.lock().current.to_string_lossy().into_owned(),
        }
    }

    /// Adds the size of every folder to its parent.
    fn finish(self, root: &Path) -> Tree {
        let mut folders = self.state.into_inner().unwrap_or_else(PoisonError::into_inner).folders;
        for index in (1..folders.len()).rev() {
            let (total, parent) = (folders[index].total, folders[index].parent);
            folders[parent].total += total;
        }
        Tree {
            root: root.to_owned(),
            folders,
            unreadable: self.unreadable.into_inner(),
        }
    }
}

impl State {
    fn store(&mut self, index: usize, path: PathBuf, listing: Listing) {
        for name in listing.folders {
            let child = self.folders.len();
            self.open.push((child, path.join(&*name)));
            self.folders.push(Folder::new(name, index));
            self.folders[index].children.push(child);
        }
        let folder = &mut self.folders[index];
        folder.total = listing.other_files;
        folder.other_files = listing.other_files;
        folder.largest_files = listing.largest_files.into_iter().map(|Reverse(file)| file).collect();
        for (bytes, _) in &folder.largest_files {
            folder.total += Totals { bytes: *bytes, files: 1 };
        }
        self.current = path;
    }
}

/// Contents of one folder.
#[derive(Default)]
struct Listing {
    folders: Vec<Box<str>>,
    /// The smallest one is at the top, ready to be replaced.
    largest_files: BinaryHeap<Reverse<(u64, Box<str>)>>,
    other_files: Totals,
}

impl Listing {
    fn add_file(&mut self, bytes: u64, name: impl FnOnce() -> Box<str>) {
        if self.largest_files.len() < LARGEST_FILES {
            self.largest_files.push(Reverse((bytes, name())));
            return;
        }
        let mut smaller = bytes;
        if let Some(mut smallest) = self.largest_files.peek_mut().filter(|smallest| smallest.0 .0 < bytes) {
            smaller = smallest.0 .0;
            *smallest = Reverse((bytes, name()));
        }
        self.other_files += Totals { bytes: smaller, files: 1 };
    }
}

impl Tree {
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Folders and files that could not be read, usually because of missing rights.
    pub fn unreadable(&self) -> u64 {
        self.unreadable
    }

    /// One folder with its `limit` (1..=500) largest entries, largest first.
    /// Everything else is summed up in a last entry called `…`.
    ///
    /// `path` is the path of the root or of a folder from an earlier call.
    pub fn node(&self, path: &str, limit: usize) -> Result<DiskNode> {
        let folder = self.find(Path::new(path)).ok_or_else(|| CoreError::NotFound(path.to_owned()))?;
        let entry = |name: &str, total: Totals, is_dir: bool| DiskNode {
            name: name.to_owned(),
            path: Path::new(path).join(name).to_string_lossy().into_owned(),
            bytes: total.bytes,
            files: total.files,
            is_dir,
            children: Vec::new(),
        };
        let folders = folder.children.iter().map(|child| &self.folders[*child]);
        let files = folder
            .largest_files
            .iter()
            .map(|(bytes, name)| (&**name, Totals { bytes: *bytes, files: 1 }, false));
        let mut entries: Vec<_> = folders.map(|f| (&*f.name, f.total, true)).chain(files).collect();
        entries.sort_unstable_by(|a, b| b.1.bytes.cmp(&a.1.bytes).then_with(|| a.0.cmp(b.0)));

        let shown = limit.clamp(1, MAX_CHILDREN).min(entries.len());
        let mut rest = folder.other_files;
        entries[shown..].iter().for_each(|(_, total, _)| rest += *total);
        let mut children: Vec<_> = entries[..shown]
            .iter()
            .map(|(name, total, is_dir)| entry(name, *total, *is_dir))
            .collect();
        if rest.files > 0 {
            children.push(entry("…", rest, false));
        }
        Ok(DiskNode {
            name: folder.name.to_string(),
            path: path.to_owned(),
            bytes: folder.total.bytes,
            files: folder.total.files,
            is_dir: true,
            children,
        })
    }

    fn find(&self, path: &Path) -> Option<&Folder> {
        let mut folder = &self.folders[0];
        for component in path.strip_prefix(&self.root).ok()?.components() {
            let Component::Normal(name) = component else { return None };
            let name = name.to_string_lossy();
            folder = folder
                .children
                .iter()
                .map(|child| &self.folders[*child])
                .find(|child| *child.name == *name)?;
        }
        Some(folder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn put(dir: &TempDir, path: &str, bytes: usize) {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0; bytes]).unwrap();
    }

    fn scan_all(path: &Path) -> Tree {
        scan(path, &AtomicBool::new(false), |_| {}).unwrap().unwrap()
    }

    fn text(path: &Path) -> &str {
        path.to_str().unwrap()
    }

    fn summary(node: &DiskNode) -> Vec<(&str, u64, u64, bool)> {
        node.children
            .iter()
            .map(|c| (c.name.as_str(), c.bytes, c.files, c.is_dir))
            .collect()
    }

    #[test]
    fn adds_up_all_levels() {
        let dir = tempfile::tempdir().unwrap();
        put(&dir, "a/one", 10);
        put(&dir, "a/b/two", 20);
        put(&dir, "a/b/c/three", 30);
        put(&dir, "d/four", 5);
        put(&dir, "five", 7);
        fs::create_dir(dir.path().join("empty")).unwrap();
        let tree = scan_all(dir.path());
        let root = tree.node(text(dir.path()), 10).unwrap();
        assert_eq!((root.bytes, root.files, root.is_dir), (72, 5, true));
        assert_eq!(root.name, dir.path().file_name().unwrap().to_str().unwrap());
        assert_eq!(
            summary(&root),
            [("a", 60, 3, true), ("five", 7, 1, false), ("d", 5, 1, true), ("empty", 0, 0, true)]
        );

        let b = root.children[0].path.clone() + std::path::MAIN_SEPARATOR_STR + "b";
        let node = tree.node(&b, 10).unwrap();
        assert_eq!((node.name.as_str(), node.path.as_str(), node.bytes), ("b", b.as_str(), 50));
        assert_eq!(summary(&node), [("c", 30, 1, true), ("two", 20, 1, false)]);
        assert_eq!(tree.unreadable(), 0);
        assert_eq!(tree.root(), dir.path());
    }

    #[test]
    fn small_entries_end_up_in_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        for i in 1..=200 {
            put(&dir, &format!("f{i:03}"), i);
        }
        put(&dir, "sub/x", 1000);
        let tree = scan_all(dir.path());
        let total: u64 = (1..=200).sum::<u64>() + 1000;

        let node = tree.node(text(dir.path()), 3).unwrap();
        let rest = total - 1000 - 200 - 199;
        assert_eq!(
            summary(&node),
            [
                ("sub", 1000, 1, true),
                ("f200", 200, 1, false),
                ("f199", 199, 1, false),
                ("…", rest, 198, false)
            ]
        );

        let all = tree.node(text(dir.path()), 400).unwrap();
        assert_eq!(all.children.len(), 1 + LARGEST_FILES + 1);
        assert_eq!(all.children[LARGEST_FILES].name, "f151");
        for limit in [0, 1, 7, 51, 52, usize::MAX] {
            let node = tree.node(text(dir.path()), limit).unwrap();
            assert_eq!(node.children.iter().map(|c| c.bytes).sum::<u64>(), total, "limit {limit}");
            assert_eq!(node.children.iter().map(|c| c.files).sum::<u64>(), 201, "limit {limit}");
        }
    }

    #[test]
    fn unknown_paths_are_an_error() {
        let dir = tempfile::tempdir().unwrap();
        put(&dir, "a/x", 1);
        let tree = scan_all(dir.path());
        let root = text(dir.path());
        for path in [
            String::new(),
            "/".into(),
            "a".into(),
            format!("{root}/b"),
            format!("{root}/a/x"),
            format!("{root}/a/../a"),
            format!("{root}/…"),
        ] {
            assert!(matches!(tree.node(&path, 5), Err(CoreError::NotFound(_))), "{path}");
        }
    }

    #[test]
    fn refuses_roots_that_cannot_be_listed() {
        let dir = tempfile::tempdir().unwrap();
        put(&dir, "file", 1);
        let cancel = AtomicBool::new(false);
        for path in [
            Path::new("relative"),
            Path::new(""),
            &dir.path().join("missing"),
            &dir.path().join("file"),
        ] {
            assert!(scan(path, &cancel, |_| {}).is_err(), "{}", path.display());
        }
    }

    #[test]
    fn can_be_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..300 {
            put(&dir, &format!("{i}/{i}/x"), 1);
        }
        assert!(scan(dir.path(), &AtomicBool::new(true), |_| {}).unwrap().is_none());
    }

    #[test]
    fn the_last_progress_has_the_final_numbers() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..500 {
            put(&dir, &format!("{}/{i}", i % 30), 3);
        }
        let mut reports = Vec::new();
        let tree = scan(dir.path(), &AtomicBool::new(false), |p| reports.push(p)).unwrap().unwrap();
        let last = reports.last().unwrap();
        assert_eq!((last.files, last.bytes), (500, 1500));
        assert!(last.current.starts_with(text(dir.path())));
        assert!(reports.windows(2).all(|w| w[0].files <= w[1].files));
        assert_eq!(tree.node(text(dir.path()), 5).unwrap().bytes, 1500);
    }

    #[test]
    fn json_matches_the_ui_type() {
        let dir = tempfile::tempdir().unwrap();
        put(&dir, "x", 4);
        let root = text(dir.path());
        let node = serde_json::to_value(scan_all(dir.path()).node(root, 5).unwrap()).unwrap();
        let file = dir.path().join("x");
        assert_eq!(
            node,
            serde_json::json!({
                "name": dir.path().file_name().unwrap().to_str(), "path": root, "bytes": 4, "files": 1, "isDir": true,
                "children": [{ "name": "x", "path": text(&file), "bytes": 4, "files": 1, "isDir": false, "children": [] }]
            })
        );
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        put(&outside, "big", 9000);
        put(&dir, "a/x", 1);
        std::os::unix::fs::symlink(outside.path(), dir.path().join("link")).unwrap();
        std::os::unix::fs::symlink(outside.path().join("big"), dir.path().join("file")).unwrap();
        std::os::unix::fs::symlink(dir.path(), dir.path().join("a").join("loop")).unwrap();
        let node = scan_all(dir.path()).node(text(dir.path()), 10).unwrap();
        assert_eq!(summary(&node), [("a", 1, 1, true)]);
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_folders_are_counted() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        put(&dir, "closed/x", 1);
        put(&dir, "open/y", 2);
        let closed = dir.path().join("closed");
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
        // Administrators can read everything, so there is nothing to test for them.
        let readable = fs::read_dir(&closed).is_ok();
        let tree = scan_all(dir.path());
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(tree.unreadable(), u64::from(!readable));
        assert_eq!(tree.node(text(dir.path()), 5).unwrap().bytes, if readable { 3 } else { 2 });
    }
}
