//! Cleaner for temporary files and caches. This is the only code of the app that deletes files
//! it did not create, so it prefers to leave something behind over deleting too much:
//!
//! * Only fixed folders below the given [`CleanupRoots`] are emptied, the folders themselves stay.
//! * A root that could contain anything else is refused, see `refusal`.
//! * Symlinks, junctions and other reparse points are neither followed nor removed.
//! * On Windows every folder is held open while it is worked on, so nobody can swap it for a
//!   junction between the check and the deletion.
//! * Files in use and files in temp folders that are younger than a day stay.

use crate::model::LocalText;
use crate::{CoreError, Result};
use serde::Serialize;
use std::fs::{self, DirEntry, Metadata, ReadDir};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Installers and open documents keep things in temp folders that are only safe to delete later.
const TEMP_MIN_AGE_MS: i64 = 24 * 60 * 60 * 1000;

const RECYCLE_BIN: &str = "recycleBin";

/// Folders the cleaner may look at. Filled by `noble_win::folders::cleanup_roots`.
///
/// Without `home` and `windows_dir` nothing is ever deleted, because the safety check depends on them.
#[derive(Debug, Clone, Default)]
pub struct CleanupRoots {
    pub user_temp: Option<PathBuf>,
    pub windows_temp: Option<PathBuf>,
    /// `%LOCALAPPDATA%`
    pub local_app_data: Option<PathBuf>,
    /// `%APPDATA%`
    pub roaming_app_data: Option<PathBuf>,
    /// Never touched as a whole, used by the safety check.
    pub home: Option<PathBuf>,
    pub windows_dir: Option<PathBuf>,
}

/// One line of the cleanup page. Mirror of `CleanupCategory` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupCategory {
    pub id: String,
    pub name: LocalText,
    pub detail: LocalText,
    pub bytes: u64,
    pub files: u64,
    /// Selected by default.
    pub recommended: bool,
    pub needs_admin: bool,
}

/// What a cleanup did. Mirror of `CleanupResult` in `types.ts`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupResult {
    pub freed_bytes: u64,
    /// Number of deleted files.
    pub removed: u64,
    /// Entries that are in use, protected or links.
    pub skipped: u64,
}

/// The recycle bin is a shell object and not a plain folder, so the platform crate provides it.
pub trait RecycleBin {
    /// Bytes and number of items, `None` when the bin cannot be read.
    fn info(&self) -> Option<(u64, u64)>;
    /// Deletes everything in the bin and returns whether that worked.
    fn empty(&self) -> bool;
}

struct Definition {
    id: &'static str,
    /// German and English.
    name: (&'static str, &'static str),
    detail: (&'static str, &'static str),
    recommended: bool,
    needs_admin: bool,
    targets: fn(&CleanupRoots) -> Result<Vec<Target>>,
}

const DEFINITIONS: [Definition; 7] = [
    Definition {
        id: "userTemp",
        name: ("Temporäre Dateien", "Temporary files"),
        detail: ("Älter als 24 Stunden", "Older than 24 hours"),
        recommended: true,
        needs_admin: false,
        targets: |roots| temp_targets(roots.user_temp.as_deref(), roots),
    },
    Definition {
        id: "windowsTemp",
        name: ("Temporäre Dateien von Windows", "Temporary Windows files"),
        detail: ("Älter als 24 Stunden", "Older than 24 hours"),
        recommended: false,
        needs_admin: true,
        targets: |roots| temp_targets(roots.windows_temp.as_deref(), roots),
    },
    Definition {
        id: "browserCache",
        name: ("Browser-Cache", "Browser cache"),
        detail: ("Anmeldungen und Verlauf bleiben", "Sign-ins and history stay"),
        recommended: true,
        needs_admin: false,
        targets: |roots| app_data_targets(roots, browser_caches, Rule::Everything),
    },
    Definition {
        id: "thumbnails",
        name: ("Miniaturansichten", "Thumbnails"),
        detail: ("Windows legt sie neu an", "Windows creates them again"),
        recommended: true,
        needs_admin: false,
        targets: |roots| app_data_targets(roots, thumbnail_folder, Rule::Thumbnails),
    },
    Definition {
        id: "crashDumps",
        name: ("Absturzberichte", "Crash reports"),
        detail: ("Nur für die Fehlersuche nützlich", "Only useful for troubleshooting"),
        recommended: true,
        needs_admin: false,
        targets: |roots| app_data_targets(roots, crash_folders, Rule::Everything),
    },
    Definition {
        id: "shaderCache",
        name: ("Shader-Cache", "Shader cache"),
        detail: ("Spiele starten danach einmal langsamer", "Games start slower once afterwards"),
        recommended: false,
        needs_admin: false,
        targets: |roots| app_data_targets(roots, shader_folders, Rule::Everything),
    },
    Definition {
        id: RECYCLE_BIN,
        name: ("Papierkorb", "Recycle Bin"),
        detail: ("Endgültig löschen", "Delete for good"),
        recommended: false,
        needs_admin: false,
        targets: |_| Ok(Vec::new()),
    },
];

impl Definition {
    fn category(&self, bytes: u64, files: u64) -> CleanupCategory {
        let text = |(de, en): (&str, &str)| LocalText::Localized {
            de: de.into(),
            en: en.into(),
        };
        CleanupCategory {
            id: self.id.into(),
            name: text(self.name),
            detail: text(self.detail),
            bytes,
            files,
            recommended: self.recommended,
            needs_admin: self.needs_admin,
        }
    }
}

/// Categories that exist on this PC, without sizes. Fast enough to fill the page before the scan ends.
/// The recycle bin is not part of it, only [`scan`] knows whether there is one.
pub fn categories(roots: &CleanupRoots) -> Vec<CleanupCategory> {
    available(roots).map(|(definition, _)| definition.category(0, 0)).collect()
}

/// Measures what [`run`] would delete. Categories with a missing or refused folder are left out.
pub fn scan(roots: &CleanupRoots, bin: Option<&dyn RecycleBin>, now_ms: i64) -> Vec<CleanupCategory> {
    let mut found: Vec<_> = available(roots)
        .map(|(definition, targets)| {
            let result = Sweep::new(false, now_ms).run(&targets);
            definition.category(result.freed_bytes, result.removed)
        })
        .collect();
    let bin = bin.and_then(|bin| bin.info());
    let definition = DEFINITIONS.iter().find(|d| d.id == RECYCLE_BIN);
    found.extend(definition.zip(bin).map(|(d, (bytes, items))| d.category(bytes, items)));
    found
}

/// Deletes the contents of the chosen categories.
///
/// An unknown id or a refused folder is an error, and in that case nothing at all is deleted.
pub fn run(roots: &CleanupRoots, ids: &[String], bin: Option<&dyn RecycleBin>, now_ms: i64) -> Result<CleanupResult> {
    if let Some(unknown) = ids.iter().find(|id| !DEFINITIONS.iter().any(|d| d.id == *id)) {
        return Err(CoreError::NotFound(format!("cleanup category {unknown}")));
    }
    let chosen = |id: &str| ids.iter().any(|i| i == id);
    let mut targets = Vec::new();
    for definition in DEFINITIONS.iter().filter(|d| chosen(d.id)) {
        targets.extend((definition.targets)(roots)?);
    }
    let mut result = Sweep::new(true, now_ms).run(&targets);
    if let Some(bin) = bin.filter(|_| chosen(RECYCLE_BIN)) {
        let (bytes, items) = bin.info().unwrap_or_default();
        if bin.empty() {
            result.freed_bytes += bytes;
            result.removed += items;
        } else {
            result.skipped += items;
        }
    }
    Ok(result)
}

fn available(roots: &CleanupRoots) -> impl Iterator<Item = (&'static Definition, Vec<Target>)> + '_ {
    DEFINITIONS.iter().filter_map(|definition| {
        let targets = (definition.targets)(roots).ok()?;
        (!targets.is_empty()).then_some((definition, targets))
    })
}

// Which folders ---------------------------------------------------------------

/// A folder whose contents may be deleted.
#[derive(Debug, Clone, PartialEq)]
struct Target {
    folder: PathBuf,
    rule: Rule,
}

/// Which files in a target may be deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    Everything,
    /// Only what nobody touched for a day.
    Temp,
    /// Only the thumbnail databases directly in the folder. Explorer keeps other settings next to them.
    Thumbnails,
}

fn temp_targets(folder: Option<&Path>, roots: &CleanupRoots) -> Result<Vec<Target>> {
    let Some(folder) = folder else { return Ok(Vec::new()) };
    if !is_temp_name(&names(folder)) {
        return Err(refused(folder, "not a temp folder"));
    }
    let checked = checked_folder(folder, roots)?;
    Ok(checked.map(|folder| Target { folder, rule: Rule::Temp }).into_iter().collect())
}

/// `...\Temp`, or `...\Temp\2` as Windows creates it for remote sessions.
///
/// The variable `TEMP` can point anywhere. If somebody set it to the documents folder,
/// "older than 24 hours" would describe all documents.
fn is_temp_name(names: &[String]) -> bool {
    let is_temp = |name: Option<&String>| name.is_some_and(|n| n == "temp" || n == "tmp");
    let is_session = names.last().is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
    is_temp(names.last()) || (is_session && is_temp(names.iter().rev().nth(1)))
}

fn app_data_targets(roots: &CleanupRoots, find: fn(&Path) -> Vec<PathBuf>, rule: Rule) -> Result<Vec<Target>> {
    let Some(base) = &roots.local_app_data else { return Ok(Vec::new()) };
    let Some(base) = existing_folder(base)? else {
        return Ok(Vec::new());
    };
    let mut targets = Vec::new();
    for folder in find(&base) {
        if let Some(folder) = checked_folder(&folder, roots)? {
            targets.push(Target { folder, rule });
        }
    }
    Ok(targets)
}

/// Cache folders of all profiles of the known browsers. History, cookies and passwords live next to
/// them, so only these exact names count.
fn browser_caches(local_app_data: &Path) -> Vec<PathBuf> {
    const CHROMIUM: [&[&str]; 6] = [
        &["Google", "Chrome", "User Data"],
        &["Microsoft", "Edge", "User Data"],
        &["BraveSoftware", "Brave-Browser", "User Data"],
        &["Vivaldi", "User Data"],
        &["Opera Software", "Opera Stable"],
        &["Opera Software", "Opera GX Stable"],
    ];
    const FIREFOX: &[&str] = &["Mozilla", "Firefox", "Profiles"];

    let mut caches = Vec::new();
    for browser in CHROMIUM {
        let Some(data) = descend(local_app_data, browser) else { continue };
        // Opera keeps its first profile in the data folder itself.
        for profile in std::iter::once(data.clone()).chain(subfolders(&data)) {
            caches.extend(
                ["Cache", "Code Cache", "GPUCache"]
                    .iter()
                    .filter_map(|name| descend(&profile, &[name])),
            );
        }
    }
    let firefox = descend(local_app_data, FIREFOX).map(|p| subfolders(&p)).unwrap_or_default();
    caches.extend(firefox.iter().filter_map(|profile| descend(profile, &["cache2"])));
    caches
}

fn thumbnail_folder(local_app_data: &Path) -> Vec<PathBuf> {
    descend(local_app_data, &["Microsoft", "Windows", "Explorer"]).into_iter().collect()
}

fn crash_folders(local_app_data: &Path) -> Vec<PathBuf> {
    const FOLDERS: [&[&str]; 3] = [
        &["CrashDumps"],
        &["Microsoft", "Windows", "WER", "ReportArchive"],
        &["Microsoft", "Windows", "WER", "ReportQueue"],
    ];
    FOLDERS.iter().filter_map(|path| descend(local_app_data, path)).collect()
}

fn shader_folders(local_app_data: &Path) -> Vec<PathBuf> {
    const FOLDERS: [&[&str]; 8] = [
        &["D3DSCache"],
        &["NVIDIA", "DXCache"],
        &["NVIDIA", "GLCache"],
        &["AMD", "DxCache"],
        &["AMD", "DxcCache"],
        &["AMD", "GLCache"],
        &["AMD", "VkCache"],
        &["Intel", "ShaderCache"],
    ];
    FOLDERS.iter().filter_map(|path| descend(local_app_data, path)).collect()
}

/// Goes down step by step and gives up at the first step that is missing or a link.
fn descend(base: &Path, steps: &[&str]) -> Option<PathBuf> {
    let mut folder = base.to_owned();
    for step in steps {
        folder.push(step);
        let metadata = fs::symlink_metadata(&folder).ok()?;
        if !metadata.is_dir() || is_link(&metadata) {
            return None;
        }
    }
    Some(folder)
}

/// Direct subfolders without links.
fn subfolders(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    let is_folder = |entry: &DirEntry| entry.metadata().is_ok_and(|m| m.is_dir() && !is_link(&m));
    entries.flatten().filter(is_folder).map(|entry| entry.path()).collect()
}

/// Symlinks, junctions, mount points and cloud placeholders.
fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    metadata.file_type().is_symlink()
}

// Safety check ----------------------------------------------------------------

/// Checks a folder before anything in it gets deleted and returns its real path.
/// `None` means that the folder does not exist.
fn checked_folder(folder: &Path, roots: &CleanupRoots) -> Result<Option<PathBuf>> {
    let (Some(home), Some(windows)) = (&roots.home, &roots.windows_dir) else {
        return Err(refused(folder, "the home and Windows folders are unknown"));
    };
    let others = [&roots.local_app_data, &roots.roaming_app_data];
    let protected: Vec<_> = others.into_iter().flatten().chain([home]).flat_map(|p| spellings(p)).collect();
    let windows = spellings(windows);
    let check = |path: &Path| match refusal(&names(path), &protected, &windows) {
        Some(why) => Err(refused(folder, why)),
        None => Ok(()),
    };
    if !folder.is_absolute() {
        return Err(refused(folder, "not an absolute path"));
    }
    check(folder)?;
    let Some(real) = existing_folder(folder)? else { return Ok(None) };
    // Short names such as `PROGRA~1` and links further up only show their target now.
    check(&real)?;
    Ok(Some(real))
}

/// Resolves a folder to its real path. A link in its place is refused, a missing folder is `None`.
fn existing_folder(folder: &Path) -> Result<Option<PathBuf>> {
    let real = fs::symlink_metadata(folder).and_then(|metadata| {
        let usable = metadata.is_dir() && !is_link(&metadata);
        usable.then(|| fs::canonicalize(folder)).transpose()
    });
    match real {
        Ok(Some(real)) => Ok(Some(real)),
        Ok(None) => Err(refused(folder, "a link or not a folder")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(CoreError::io(folder, e)),
    }
}

/// Why the contents of a folder must never be deleted, `None` when it is fine.
/// All paths come from [`names`].
fn refusal(folder: &[String], protected: &[Vec<String>], windows: &[Vec<String>]) -> Option<&'static str> {
    const PROGRAMS: [&str; 5] = ["program files", "program files (x86)", "programdata", "windowsapps", "system32"];
    if folder.iter().any(|name| name == "..") {
        return Some("the path contains ..");
    }
    if folder.len() < 3 {
        return Some("too close to the root of the drive");
    }
    if folder.iter().any(|name| PROGRAMS.contains(&name.as_str())) {
        return Some("a folder for programs");
    }
    if protected.iter().chain(windows).any(|p| p.starts_with(folder)) {
        return Some("contains personal or system files");
    }
    let is_windows_temp = |p: &Vec<String>| matches!(&folder[p.len()..], [name] if name == "temp");
    if windows.iter().any(|p| folder.starts_with(p) && !is_windows_temp(p)) {
        return Some("a folder of Windows");
    }
    None
}

fn refused(folder: &Path, why: &str) -> CoreError {
    CoreError::Refused(format!("{} ({why})", folder.display()))
}

/// A path as given and with all links and short names resolved.
fn spellings(path: &Path) -> Vec<Vec<String>> {
    let real = fs::canonicalize(path).ok();
    std::iter::once(names(path)).chain(real.map(|p| names(&p))).collect()
}

/// Lower case components of a path, drive or first Unix folder included, so that paths can be compared.
///
/// Splits by hand instead of using `Path::components`, because then the check for Windows paths
/// can be tested on every system.
fn names(path: &Path) -> Vec<String> {
    let text = path.to_string_lossy().to_lowercase();
    let text = text.strip_prefix(r"\\?\unc\").or(text.strip_prefix(r"\\?\")).unwrap_or(&text);
    // Windows ignores dots and spaces at the end of a name.
    let clean = |name: &str| {
        if name == ".." {
            name.to_owned()
        } else {
            name.trim_end_matches(['.', ' ']).to_owned()
        }
    };
    let names = text.split(['/', '\\']).map(clean).filter(|name| !name.is_empty());
    let root = text.starts_with('/').then(|| "/".to_owned());
    root.into_iter().chain(names).collect()
}

// Deleting --------------------------------------------------------------------

/// Walks through the targets. Measuring and deleting share all decisions, so the numbers
/// before a cleanup match what it does.
struct Sweep {
    delete: bool,
    /// Files in temp folders have to be older than this.
    cutoff: SystemTime,
    result: CleanupResult,
}

/// A folder that is being worked on.
struct Folder {
    path: PathBuf,
    entries: ReadDir,
    /// Whether the folder may go when it ends up empty.
    removable: bool,
    _pin: Pin,
}

impl Folder {
    fn open(path: PathBuf, removable: bool) -> io::Result<Self> {
        let pin = Pin::new(&path)?;
        Ok(Self {
            entries: fs::read_dir(&path)?,
            path,
            removable,
            _pin: pin,
        })
    }
}

impl Sweep {
    fn new(delete: bool, now_ms: i64) -> Self {
        let cutoff_ms = u64::try_from(now_ms.saturating_sub(TEMP_MIN_AGE_MS)).unwrap_or(0);
        Self {
            delete,
            cutoff: UNIX_EPOCH + Duration::from_millis(cutoff_ms),
            result: CleanupResult::default(),
        }
    }

    fn run(mut self, targets: &[Target]) -> CleanupResult {
        for target in targets {
            self.sweep(target);
        }
        self.result
    }

    /// Uses its own stack, because folders can be nested deeper than recursion could go.
    fn sweep(&mut self, target: &Target) {
        let mut stack = Vec::new();
        stack.extend(self.enter(target.folder.clone(), false));
        while let Some(folder) = stack.last_mut() {
            match folder.entries.next() {
                Some(Ok(entry)) => stack.extend(self.visit(&entry, target.rule)),
                end => {
                    self.result.skipped += u64::from(end.is_some());
                    if let Some(done) = stack.pop() {
                        self.leave(done);
                    }
                }
            }
        }
    }

    fn enter(&mut self, path: PathBuf, removable: bool) -> Option<Folder> {
        self.count_errors(Folder::open(path, removable))
    }

    fn leave(&self, folder: Folder) {
        let Folder {
            path,
            entries,
            removable,
            _pin: pin,
        } = folder;
        if self.delete && removable {
            drop((entries, pin));
            // Fails when something is left inside, which is exactly right.
            let _ = fs::remove_dir(path);
        }
    }

    /// Deletes or counts one entry. Returns a folder that has to be visited as well.
    fn visit(&mut self, entry: &DirEntry, rule: Rule) -> Option<Folder> {
        let path = entry.path();
        // The folder listing can be out of date, which is good enough for counting only.
        let metadata = if self.delete {
            fs::symlink_metadata(&path)
        } else {
            entry.metadata()
        };
        let metadata = self.count_errors(metadata)?;
        if is_link(&metadata) {
            self.result.skipped += 1;
            return None;
        }
        let old_enough = rule != Rule::Temp || last_change(&metadata).is_some_and(|t| t <= self.cutoff);
        if metadata.is_dir() {
            return if rule == Rule::Thumbnails {
                None
            } else {
                self.enter(path, old_enough)
            };
        }
        if !metadata.is_file() || !old_enough || (rule == Rule::Thumbnails && !is_thumbnail_database(&path)) {
            return None;
        }
        if self.delete {
            self.count_errors(remove_file(&path, &metadata))?;
        }
        self.result.removed += 1;
        self.result.freed_bytes += metadata.len();
        None
    }

    /// Something that vanished in the meantime is no problem, everything else counts as skipped.
    fn count_errors<T>(&mut self, result: io::Result<T>) -> Option<T> {
        if let Err(e) = &result {
            self.result.skipped += u64::from(e.kind() != ErrorKind::NotFound);
        }
        result.ok()
    }
}

/// Unpacked files keep the date from the archive, so the time of creation counts as well.
fn last_change(metadata: &Metadata) -> Option<SystemTime> {
    let modified = metadata.modified().ok()?;
    Some(metadata.created().map_or(modified, |created| created.max(modified)))
}

fn is_thumbnail_database(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    name.starts_with("thumbcache_") && name.ends_with(".db")
}

/// Keeps a folder in place while its contents are deleted.
struct Pin {
    #[cfg(windows)]
    _handle: fs::File,
}

impl Pin {
    /// Opens the folder itself, never the target of a link, and refuses links.
    /// Without `FILE_SHARE_DELETE` nobody can rename or replace it while the handle is open.
    #[cfg(windows)]
    fn new(path: &Path) -> io::Result<Self> {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 0x1;
        const FILE_SHARE_WRITE: u32 = 0x2;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        let handle = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        refuse_link(&handle.metadata()?)?;
        Ok(Self { _handle: handle })
    }

    /// There is no such lock on other systems, which only run this code in tests.
    #[cfg(not(windows))]
    fn new(path: &Path) -> io::Result<Self> {
        refuse_link(&fs::symlink_metadata(path)?)?;
        Ok(Self {})
    }
}

fn refuse_link(folder: &Metadata) -> io::Result<()> {
    if is_link(folder) || !folder.is_dir() {
        return Err(ErrorKind::NotADirectory.into());
    }
    Ok(())
}

/// Windows refuses to delete read-only files, which are common in unpacked archives and repositories.
#[cfg(windows)]
#[expect(clippy::permissions_set_readonly_false, reason = "the lint is about Unix")]
fn remove_file(path: &Path, metadata: &Metadata) -> io::Result<()> {
    let mut permissions = metadata.permissions();
    match fs::remove_file(path) {
        Err(e) if e.kind() == ErrorKind::PermissionDenied && permissions.readonly() => {}
        result => return result,
    }
    permissions.set_readonly(false);
    fs::set_permissions(path, permissions.clone())?;
    fs::remove_file(path).inspect_err(|_| {
        permissions.set_readonly(true);
        let _ = fs::set_permissions(path, permissions);
    })
}

#[cfg(not(windows))]
fn remove_file(path: &Path, _metadata: &Metadata) -> io::Result<()> {
    fs::remove_file(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::fs::File;
    use tempfile::TempDir;

    /// A user profile and a Windows folder. The clock runs two days ahead, so new files count as old.
    struct Pc {
        _dir: TempDir,
        base: PathBuf,
        roots: CleanupRoots,
        now_ms: i64,
    }

    impl Pc {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let base = dir.path().canonicalize().unwrap();
            let home = base.join("Users").join("me");
            let local = home.join("AppData").join("Local");
            let windows = base.join("Win");
            let roots = CleanupRoots {
                user_temp: Some(local.join("Temp")),
                windows_temp: Some(windows.join("Temp")),
                roaming_app_data: Some(home.join("AppData").join("Roaming")),
                local_app_data: Some(local),
                home: Some(home),
                windows_dir: Some(windows),
            };
            for folder in [&roots.user_temp, &roots.windows_temp, &roots.roaming_app_data]
                .into_iter()
                .flatten()
            {
                fs::create_dir_all(folder).unwrap();
            }
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
            Self {
                _dir: dir,
                base,
                roots,
                now_ms: now + 2 * TEMP_MIN_AGE_MS,
            }
        }

        fn temp(&self) -> PathBuf {
            self.roots.user_temp.clone().unwrap()
        }

        /// Creates a file with ten bytes below `%LOCALAPPDATA%`.
        fn local(&self, path: &str) -> PathBuf {
            put(&path
                .split('/')
                .fold(self.roots.local_app_data.clone().unwrap(), |p, name| p.join(name)))
        }

        fn run(&self, ids: &[&str]) -> CleanupResult {
            let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
            run(&self.roots, &ids, None, self.now_ms).unwrap()
        }

        fn scan(&self, id: &str) -> Option<CleanupCategory> {
            scan(&self.roots, None, self.now_ms).into_iter().find(|c| c.id == id)
        }

        fn time(&self, before_now_ms: i64) -> SystemTime {
            UNIX_EPOCH + Duration::from_millis((self.now_ms - before_now_ms) as u64)
        }
    }

    /// Creates a file with ten bytes.
    fn put(path: &Path) -> PathBuf {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"0123456789").unwrap();
        path.to_owned()
    }

    fn result(removed: u64, skipped: u64) -> CleanupResult {
        CleanupResult {
            freed_bytes: removed * 10,
            removed,
            skipped,
        }
    }

    #[test]
    fn empties_temp_but_keeps_the_folder() {
        let pc = Pc::new();
        put(&pc.temp().join("a.tmp"));
        put(&pc.temp().join("deep").join("er").join("b.tmp"));
        let before = pc.scan("userTemp").unwrap();
        assert_eq!((before.bytes, before.files), (20, 2));
        assert!(pc.temp().join("a.tmp").exists(), "scanning deletes nothing");
        assert_eq!(pc.run(&["userTemp"]), result(2, 0));
        assert_eq!(fs::read_dir(pc.temp()).unwrap().count(), 0);
        assert_eq!(pc.run(&["userTemp"]), result(0, 0));
    }

    #[test]
    fn keeps_recent_files_and_folders_in_temp() {
        let pc = Pc::new();
        let old = put(&pc.temp().join("mixed").join("old"));
        let fresh = put(&pc.temp().join("mixed").join("fresh"));
        let future = put(&pc.temp().join("future"));
        File::options()
            .write(true)
            .open(&fresh)
            .unwrap()
            .set_modified(pc.time(TEMP_MIN_AGE_MS - 60_000))
            .unwrap();
        File::options()
            .write(true)
            .open(&future)
            .unwrap()
            .set_modified(pc.time(-TEMP_MIN_AGE_MS))
            .unwrap();
        assert_eq!(pc.scan("userTemp").unwrap().files, 1);
        assert_eq!(pc.run(&["userTemp"]), result(1, 0));
        assert!(!old.exists() && fresh.exists() && future.exists());
    }

    /// Fails under Wine, which reports the date of the last change as the date of creation.
    #[test]
    fn a_file_with_an_old_date_that_was_just_created_is_recent() {
        let mut pc = Pc::new();
        let unpacked = put(&pc.temp().join("unpacked"));
        fs::create_dir(pc.temp().join("empty")).unwrap();
        let long_ago = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        File::options().write(true).open(&unpacked).unwrap().set_modified(long_ago).unwrap();
        pc.now_ms -= 2 * TEMP_MIN_AGE_MS;
        assert_eq!(pc.run(&["userTemp"]), result(0, 0));
        assert!(unpacked.exists() && pc.temp().join("empty").exists());
    }

    #[test]
    fn a_clock_before_1970_deletes_nothing() {
        let mut pc = Pc::new();
        put(&pc.temp().join("a"));
        for now_ms in [0, -1, i64::MIN] {
            pc.now_ms = now_ms;
            assert_eq!(pc.run(&["userTemp"]), result(0, 0));
        }
    }

    #[test]
    fn deletes_read_only_files() {
        let pc = Pc::new();
        let file = put(&pc.temp().join("repo").join("object"));
        let mut permissions = fs::metadata(&file).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&file, permissions).unwrap();
        assert_eq!(pc.run(&["userTemp"]), result(1, 0));
        assert!(!pc.temp().join("repo").exists());
    }

    #[test]
    fn follows_deeply_nested_folders() {
        let pc = Pc::new();
        let bottom = (0..700).fold(pc.temp(), |path, _| path.join("d"));
        put(&bottom.join("x"));
        assert_eq!(pc.run(&["userTemp"]), result(1, 0));
        assert_eq!(fs::read_dir(pc.temp()).unwrap().count(), 0);
    }

    #[test]
    fn finds_only_cache_folders_of_browsers() {
        let pc = Pc::new();
        let caches = [
            "Google/Chrome/User Data/Default/Cache/Cache_Data/f_1",
            "Google/Chrome/User Data/Profile 2/Code Cache/js/x",
            "Google/Chrome/User Data/Default/GPUCache/data_0",
            "Microsoft/Edge/User Data/Default/Cache/x",
            "BraveSoftware/Brave-Browser/User Data/Default/Cache/x",
            "Vivaldi/User Data/Default/Cache/x",
            "Opera Software/Opera Stable/Cache/x",
            "Opera Software/Opera GX Stable/Default/Cache/x",
            "Mozilla/Firefox/Profiles/abc.default/cache2/entries/x",
        ]
        .map(|p| pc.local(p));
        let personal = [
            "Google/Chrome/User Data/Local State",
            "Google/Chrome/User Data/Default/Cookies",
            "Google/Chrome/User Data/Default/History",
            "Google/Chrome/User Data/Default/IndexedDB/Cache/x",
            "Google/Chrome/Cache/x",
            "Mozilla/Firefox/Profiles/abc.default/startupCache/x",
            "Unknown/User Data/Default/Cache/x",
        ]
        .map(|p| pc.local(p));
        assert_eq!(pc.scan("browserCache").unwrap().files, caches.len() as u64);
        assert_eq!(pc.run(&["browserCache"]), result(caches.len() as u64, 0));
        assert!(caches.iter().all(|p| !p.exists()));
        assert!(personal.iter().all(|p| p.exists()));
        assert!(pc.roots.local_app_data.unwrap().join("Vivaldi/User Data/Default/Cache").is_dir());
    }

    #[test]
    fn other_categories_touch_only_their_files() {
        let pc = Pc::new();
        let thumbnails = ["thumbcache_96.db", "ThumbCache_idx.db"].map(|f| pc.local(&format!("Microsoft/Windows/Explorer/{f}")));
        let kept =
            ["iconcache_16.db", "thumbcache_1.txt", "sub/thumbcache_1.db"].map(|f| pc.local(&format!("Microsoft/Windows/Explorer/{f}")));
        let dump = pc.local("CrashDumps/app.exe.123.dmp");
        let report = pc.local("Microsoft/Windows/WER/ReportArchive/AppCrash_x/Report.wer");
        let shader = pc.local("NVIDIA/DXCache/abc.bin");
        assert_eq!(pc.run(&["thumbnails"]), result(2, 0));
        assert!(thumbnails.iter().all(|p| !p.exists()) && kept.iter().all(|p| p.exists()));
        assert!(dump.exists() && report.exists() && shader.exists());
        assert_eq!(pc.run(&["crashDumps", "shaderCache", "crashDumps"]), result(3, 0));
        assert!(!dump.exists() && !report.exists() && !shader.exists());
    }

    #[test]
    fn lists_only_what_exists() {
        let pc = Pc::new();
        let ids = |list: Vec<CleanupCategory>| list.into_iter().map(|c| c.id).collect::<Vec<_>>();
        assert_eq!(ids(categories(&pc.roots)), ["userTemp", "windowsTemp"]);
        pc.local("D3DSCache/x");
        assert_eq!(ids(categories(&pc.roots)), ["userTemp", "windowsTemp", "shaderCache"]);
        assert_eq!(ids(scan(&pc.roots, None, pc.now_ms)), ["userTemp", "windowsTemp", "shaderCache"]);
        assert!(categories(&CleanupRoots::default()).is_empty());
        fs::remove_dir(pc.temp()).unwrap();
        assert_eq!(pc.run(&["userTemp", "browserCache"]), result(0, 0));
    }

    #[test]
    fn unknown_ids_stop_everything() {
        let pc = Pc::new();
        let file = put(&pc.temp().join("a"));
        let ids = ["userTemp".to_owned(), "..\\Documents".to_owned()];
        assert!(matches!(run(&pc.roots, &ids, None, pc.now_ms), Err(CoreError::NotFound(_))));
        assert!(file.exists());
    }

    #[test]
    fn a_refused_folder_stops_everything() {
        let mut pc = Pc::new();
        let shader = pc.local("D3DSCache/x");
        let document = put(&pc.base.join("Users").join("me").join("Documents").join("thesis.docx"));
        pc.roots.user_temp = document.parent().map(Path::to_owned);
        let ids = ["shaderCache".to_owned(), "userTemp".to_owned()];
        assert!(matches!(run(&pc.roots, &ids, None, pc.now_ms), Err(CoreError::Refused(_))));
        assert!(document.exists() && shader.exists());
        assert!(pc.scan("userTemp").is_none());
    }

    #[test]
    fn nothing_happens_while_the_protected_folders_are_unknown() {
        for forget in [|r: &mut CleanupRoots| r.home = None, |r: &mut CleanupRoots| r.windows_dir = None] {
            let mut pc = Pc::new();
            let file = put(&pc.temp().join("a"));
            forget(&mut pc.roots);
            assert!(run(&pc.roots, &["userTemp".to_owned()], None, pc.now_ms).is_err());
            assert!(categories(&pc.roots).is_empty() && file.exists());
        }
    }

    #[test]
    fn dangerous_folders_are_refused() {
        let n = |path: &str| names(Path::new(path));
        let protected = [r"C:\Users\me", r"C:\Users\me\AppData\Local", r"D:\Roaming\me\AppData"].map(n);
        let windows = [n(r"C:\Windows")];
        let refusal = |path: &str| refusal(&n(path), &protected, &windows);
        for path in [
            "",
            r"C:\",
            "C:",
            r"\\?\C:\",
            r"D:\Temp",
            r"C:\Users",
            r"C:\Users\me",
            r"c:\users\ME\",
            r"\\?\C:\Users\Me",
            r"C:\Users\me.",
            r"C:/Users/me/AppData",
            r"C:\Users\me\AppData\Local",
            r"D:\Roaming\me",
            r"C:\Windows",
            r"C:\Windows\System32",
            r"C:\Windows\Installer\Temp",
            r"C:\Windows\Temp\sub",
            r"C:\Program Files\App\Temp",
            r"D:\Program Files (x86)\App\Temp",
            r"C:\ProgramData\App\Temp",
            r"C:\Users\me\AppData\Local\Temp\..\..\..\Documents",
            r"\\server\share",
            "/",
            "/tmp",
        ] {
            assert!(refusal(path).is_some(), "{path}");
        }
        for path in [
            r"C:\Users\me\AppData\Local\Temp",
            r"\\?\C:\Users\me\AppData\Local\Temp",
            r"C:\Windows\Temp",
            r"C:\Windows2\x\Temp",
            r"D:\System\Temp",
        ] {
            assert_eq!(refusal(path), None, "{path}");
        }
    }

    #[test]
    fn temp_folders_have_to_be_called_temp() {
        let check = |path: &str| is_temp_name(&names(Path::new(path)));
        for path in [r"C:\Users\me\AppData\Local\Temp", r"C:\Users\me\AppData\Local\TEMP\2", r"D:\a\tmp\"] {
            assert!(check(path), "{path}");
        }
        for path in [
            r"C:\Users\me\Documents",
            r"C:\Users\me\Temporary",
            r"C:\Temp\projects",
            r"D:\2024",
            "",
        ] {
            assert!(!check(path), "{path}");
        }
    }

    #[test]
    fn relative_and_missing_folders() {
        let mut pc = Pc::new();
        pc.roots.user_temp = Some("some/relative/temp".into());
        assert!(matches!(
            run(&pc.roots, &["userTemp".to_owned()], None, pc.now_ms),
            Err(CoreError::Refused(_))
        ));
        pc.roots.user_temp = Some(pc.base.join("missing").join("temp"));
        assert_eq!(pc.run(&["userTemp"]), result(0, 0));
        pc.roots.user_temp = Some(put(&pc.base.join("file").join("temp")));
        assert!(run(&pc.roots, &["userTemp".to_owned()], None, pc.now_ms).is_err());
        assert!(pc.base.join("file").join("temp").exists());
    }

    /// Two cleanups at once constantly pull files and folders away from each other.
    #[test]
    fn vanishing_files_are_no_problem() {
        let pc = Pc::new();
        for i in 0..2000 {
            put(&pc
                .temp()
                .join(format!("dir{}", i % 40))
                .join(format!("sub{}", i % 7))
                .join(i.to_string()));
        }
        let results: Vec<_> = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..4).map(|_| scope.spawn(|| pc.run(&["userTemp"]))).collect();
            workers.into_iter().map(|w| w.join().unwrap()).collect()
        });
        // On Windows the workers block each other and can count a file twice, only the outcome is certain.
        if cfg!(not(windows)) {
            assert_eq!(results.iter().map(|r| r.removed).sum::<u64>(), 2000);
            assert_eq!(results.iter().map(|r| r.skipped).sum::<u64>(), 0);
        }
        pc.run(&["userTemp"]);
        assert_eq!(fs::read_dir(pc.temp()).unwrap().count(), 0);
    }

    struct FakeBin {
        works: bool,
        emptied: Cell<bool>,
    }

    impl RecycleBin for FakeBin {
        fn info(&self) -> Option<(u64, u64)> {
            Some((500, 3))
        }
        fn empty(&self) -> bool {
            self.emptied.set(self.works);
            self.works
        }
    }

    #[test]
    fn the_recycle_bin_comes_from_the_platform() {
        let pc = Pc::new();
        let bin = |works| FakeBin {
            works,
            emptied: Cell::new(false),
        };
        let run_with = |bin: &FakeBin, id: &str| run(&pc.roots, &[id.to_owned()], Some(bin), pc.now_ms).unwrap();
        let good = bin(true);
        let listed = scan(&pc.roots, Some(&good), pc.now_ms).pop().unwrap();
        assert_eq!(
            (listed.id.as_str(), listed.bytes, listed.files, listed.recommended),
            ("recycleBin", 500, 3, false)
        );
        run_with(&good, "userTemp");
        assert!(!good.emptied.get());
        let expected = CleanupResult {
            freed_bytes: 500,
            removed: 3,
            skipped: 0,
        };
        assert_eq!(run_with(&good, "recycleBin"), expected);
        assert!(good.emptied.get());
        assert_eq!(run_with(&bin(false), "recycleBin"), result(0, 3));
        assert_eq!(pc.run(&["recycleBin"]), result(0, 0));
    }

    #[test]
    fn json_matches_the_ui_types() {
        let category = serde_json::to_value(DEFINITIONS[1].category(1, 2)).unwrap();
        assert_eq!(
            category,
            serde_json::json!({
                "id": "windowsTemp",
                "name": { "de": "Temporäre Dateien von Windows", "en": "Temporary Windows files" },
                "detail": { "de": "Älter als 24 Stunden", "en": "Older than 24 hours" },
                "bytes": 1, "files": 2, "recommended": false, "needsAdmin": true
            })
        );
        assert_eq!(
            serde_json::to_value(result(1, 2)).unwrap(),
            serde_json::json!({ "freedBytes": 10, "removed": 1, "skipped": 2 })
        );
    }

    #[cfg(unix)]
    mod links {
        use super::*;
        use std::os::unix::fs::symlink;

        #[test]
        fn links_are_never_followed_or_removed() {
            let pc = Pc::new();
            let outside = put(&pc.base.join("outside").join("nested").join("important"));
            let folder = pc.base.join("outside");
            let links = [
                pc.temp().join("to_file"),
                pc.temp().join("to_folder"),
                pc.temp().join("a").join("b").join("nested"),
            ];
            fs::create_dir_all(pc.temp().join("a").join("b")).unwrap();
            symlink(&outside, &links[0]).unwrap();
            symlink(&folder, &links[1]).unwrap();
            symlink(&folder, &links[2]).unwrap();
            symlink("/", pc.temp().join("a").join("root")).unwrap();
            symlink("missing", pc.temp().join("dangling")).unwrap();
            symlink(pc.temp(), pc.temp().join("loop")).unwrap();
            put(&pc.temp().join("a").join("b").join("junk"));

            assert_eq!(pc.scan("userTemp").unwrap().files, 1);
            assert_eq!(pc.run(&["userTemp"]), result(1, 6));
            assert_eq!(fs::read(&outside).unwrap().len(), 10);
            assert!(links.iter().all(|l| l.symlink_metadata().is_ok()));
        }

        #[test]
        fn a_root_that_is_a_link_is_refused() {
            let pc = Pc::new();
            let documents = put(&pc.base.join("Users").join("me").join("Documents").join("thesis"));
            fs::remove_dir(pc.temp()).unwrap();
            symlink(documents.parent().unwrap(), pc.temp()).unwrap();
            assert!(matches!(
                run(&pc.roots, &["userTemp".to_owned()], None, pc.now_ms),
                Err(CoreError::Refused(_))
            ));
            assert!(documents.exists());
        }

        #[test]
        fn a_link_further_up_cannot_hide_a_protected_folder() {
            let mut pc = Pc::new();
            let local = pc.base.join("Users").join("me").join("AppData").join("Local");
            let file = put(&pc.temp().join("a"));
            symlink(&local, pc.base.join("harmless")).unwrap();
            // The real path is fine, so this is allowed.
            pc.roots.user_temp = Some(pc.base.join("harmless").join("Temp"));
            assert_eq!(pc.run(&["userTemp"]), result(1, 0));
            assert!(!file.exists());

            let system = put(&pc.base.join("Win").join("System").join("Temp").join("x"));
            symlink(pc.base.join("Win").join("System"), pc.base.join("innocent")).unwrap();
            pc.roots.user_temp = Some(pc.base.join("innocent").join("Temp"));
            assert!(run(&pc.roots, &["userTemp".to_owned()], None, pc.now_ms).is_err());
            assert!(system.exists());
        }

        #[test]
        fn browser_folders_behind_links_are_left_alone() {
            let pc = Pc::new();
            let elsewhere = put(&pc.base.join("elsewhere").join("Default").join("Cache").join("x"));
            let local = pc.roots.local_app_data.clone().unwrap();
            fs::create_dir_all(local.join("Vivaldi")).unwrap();
            symlink(pc.base.join("elsewhere"), local.join("Vivaldi").join("User Data")).unwrap();
            fs::create_dir_all(local.join("Google/Chrome/User Data/Default")).unwrap();
            symlink(elsewhere.parent().unwrap(), local.join("Google/Chrome/User Data/Default/Cache")).unwrap();
            symlink(pc.base.join("elsewhere/Default"), local.join("Google/Chrome/User Data/Profile 1")).unwrap();
            assert!(pc.scan("browserCache").is_none());
            assert_eq!(pc.run(&["browserCache"]), result(0, 0));
            assert!(elsewhere.exists());
        }

        #[test]
        fn a_folder_swapped_for_a_link_is_not_opened() {
            let pc = Pc::new();
            let link = pc.temp().join("link");
            symlink(&pc.base, &link).unwrap();
            assert!(Folder::open(link, true).is_err());
            assert!(Folder::open(put(&pc.temp().join("file")), true).is_err());
        }

        #[test]
        fn sockets_and_the_like_stay() {
            let pc = Pc::new();
            let socket = pc.temp().join("s");
            let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
            assert_eq!(pc.run(&["userTemp"]), result(0, 0));
            assert!(socket.symlink_metadata().is_ok());
        }
    }

    #[cfg(windows)]
    mod windows {
        use super::*;
        use std::os::windows::fs::OpenOptionsExt;
        use std::process::Command;

        #[test]
        fn files_in_use_are_skipped() {
            let pc = Pc::new();
            let locked = put(&pc.temp().join("sub").join("locked"));
            put(&pc.temp().join("sub").join("free"));
            let handle = File::options().read(true).share_mode(0).open(&locked).unwrap();
            assert_eq!(pc.run(&["userTemp"]), result(1, 1));
            drop(handle);
            assert!(locked.exists());
        }

        #[test]
        fn a_folder_cannot_be_swapped_while_it_is_open() {
            let pc = Pc::new();
            let folder = pc.temp().join("sub");
            put(&folder.join("x"));
            let open = Folder::open(folder.clone(), true).unwrap();
            assert!(fs::rename(&folder, pc.temp().join("moved")).is_err());
            drop(open);
            assert!(fs::rename(&folder, pc.temp().join("moved")).is_ok());
        }

        /// `mklink /J` needs no administrator rights. Wine cannot create junctions, so this test fails there.
        #[test]
        fn junctions_are_never_followed() {
            let pc = Pc::new();
            let outside = put(&pc.base.join("outside").join("important"));
            let junction = pc.temp().join("sub").join("junction");
            put(&pc.temp().join("sub").join("junk"));
            // The command does not understand the verbatim form.
            let plain = |path: &Path| path.to_string_lossy().trim_start_matches(r"\\?\").to_owned();
            let link = [plain(&junction), plain(outside.parent().unwrap())];
            let status = Command::new("cmd").args(["/c", "mklink", "/J"]).args(link).status().unwrap();
            assert!(status.success() && junction.exists());
            assert_eq!(pc.run(&["userTemp"]), result(1, 1));
            assert!(outside.exists() && junction.exists());
            assert!(Folder::open(junction, true).is_err());
        }
    }
}
